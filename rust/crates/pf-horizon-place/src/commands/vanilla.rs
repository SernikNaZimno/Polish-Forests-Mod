//! The `/polishforests` commands in the world type "Default + Polish Forests" (Java `PolishForestsCommands.hereVanilla`,
//! `findVanilla`, `findBiomeVanilla` and the vanilla branches of `findZone` and `findStand`; `VanillaTargets`,
//! `PointClimate`, `HabitatInfo.vanilla`, `FaunaSites`; R8b-2 of the port).
//!
//! - `here`: the level's biome at the player (`vanilla_here`), the temperature at the point (`vanilla_here_climate`,
//!   [`PointClimate`]) and, in a habitat biome of that world, the habitat line of its canonical code;
//! - `find <target>`: only the targets that are a vanilla biome there (sea, river, beach) by the surface code of the
//!   world's biome source, and the anthills of the plan on the surface codes; every other target `vanilla_no_target`;
//! - `find biome <id>`: a habitat biome of the world type by the surface code, any other `vanilla_absent`;
//! - `find zone` and `find stand`: `vanilla_no_zones` and `vanilla_no_stands`; `elevation` and `highest`:
//!   `not_poland` (Java `requireModel`); `list` as in a "Poland" world.
//!
//! The level's biome at a block comes from the game side as a [`LevelBiome`]; the searches run as those of a "Poland"
//! world ([`start`] answers at once, [`VanillaSearch::run`] may run on another thread).

use super::super::forest::ForestWorld;
use super::super::habitats::ChunkHabitats;
use super::super::vanilla_forests::{self as vf, Foreign, VanillaForestWorld};
use super::here::{palette_species, HabitatInfo};
use super::targets::{self, Kind, Target};
use super::text::fixed;
use super::{biome_name, grid_search, report, Command, Deadline, Msg, Outcome, Reply, GREEN, SEARCH_LIMIT_MS};
use pf_core::climate;
use pf_core::habitat::{Habitat, HabitatBiome, Mode};
use pf_core::stand::anthill_plan::{self, Anthill};
use pf_core::tree::{AgeClass, ForestStandMap, StandMap};
use std::sync::atomic::AtomicBool;
use std::time::Duration;

/// Cell of the search lattice (blocks), as `HabitatTargets.cell` in the gameplay scale (Java `VanillaTargets.CELL`).
pub const CELL: f64 = 384.0;
/// Phases of the lattice ([spacing, radius]): those of the gameplay scale, to 150 km (Java `VanillaTargets.PHASES`).
pub const PHASES: [[f64; 2]; 4] = [[8.0, 1_000.0], [24.0, 8_000.0], [64.0, 40_000.0], [192.0, 150_000.0]];

/// `ChatFormatting.AQUA` and `BLUE` (snow and rain of the climate line).
pub const AQUA: u32 = 0x55FFFF;
pub const BLUE: u32 = 0x5555FF;

/// The search radius (blocks), for the "not found" message (Java `VanillaTargets.radius`).
pub fn radius() -> f64 {
    PHASES[PHASES.len() - 1][1]
}

/// The level's biome at a block (Java `level.getBiome(pos)`): its name and its base temperature
/// (`Biome.getBaseTemperature`).
#[derive(Clone, Debug, PartialEq)]
pub struct LevelBiome {
    pub name: String,
    pub temperature: f32,
}

impl LevelBiome {
    /// The habitat biome of the mod this biome is (`polishforests:<habitat>`, Java `FaunaHabitat.of`), if any.
    pub fn habitat(&self) -> Option<HabitatBiome> {
        habitat_of(&self.name)
    }
}

/// The habitat biome of a biome name (`polishforests:<habitat>`), `None` for a biome that is not one of the mod.
pub fn habitat_of(name: &str) -> Option<HabitatBiome> {
    name.strip_prefix("polishforests:").and_then(HabitatBiome::by_id)
}

/// What a search tests on the surface code of a column (Java `VanillaTargets.biome` and `target`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CodeTest {
    /// A habitat biome of the world type.
    Biome(HabitatBiome),
    /// The foreign code of a vanilla biome kind (the sea, a river, a beach).
    Code(i32),
}

impl CodeTest {
    pub fn test(self, code: i32) -> bool {
        match self {
            CodeTest::Biome(b) => Habitat::biome(code) == b,
            CodeTest::Code(c) => code == c,
        }
    }
}

/// The test of a habitat biome, `None` when the biome does not grow in that world type.
pub fn biome_test(biome: HabitatBiome) -> Option<CodeTest> {
    vf::present(biome).then_some(CodeTest::Biome(biome))
}

/// The test of a target that is a vanilla biome in that world type (sea, river, beach), `None` for the others.
pub fn target_test(target: Target) -> Option<CodeTest> {
    let kind = match target {
        Target::SEA => Foreign::Sea,
        Target::RIVER => Foreign::River,
        Target::BEACH => Foreign::Beach,
        _ => return None,
    };
    Some(CodeTest::Code(vf::foreign_code(kind)))
}

/// Ids of the habitat biomes of that world type, for the messages (Java `presentIds`: the replacements in order,
/// without repeats).
pub fn present_ids() -> String {
    let mut ids: Vec<&str> = Vec::new();
    for (_, b) in vf::REPLACEMENTS {
        if !ids.contains(&b.id()) {
            ids.push(b.id());
        }
    }
    ids.join(", ")
}

/// The nearest column from (ox, oz) whose surface code passes the test, [x, z] (Java `VanillaTargets.locate`).
pub fn locate(world: &VanillaForestWorld, test: CodeTest, ox: f64, oz: f64, cancelled: &dyn Fn() -> bool) -> Option<[f64; 2]> {
    let probe = |x: f64, z: f64| test.test(world.surface_code(x.floor() as i32, z.floor() as i32)).then_some([x, z]);
    grid_search::nearest(CELL, &PHASES, 0.0, &probe, ox, oz, cancelled)
}

/// Java `FaunaSites.locate` in that world type: the nearest column of a habitat biome, `None` when it does not grow
/// there or none is in reach.
pub fn fauna_site(world: &VanillaForestWorld, biome: HabitatBiome, x: f64, z: f64) -> Option<[f64; 2]> {
    locate(world, biome_test(biome)?, x, z, &|| false)
}

// ------------------------------------------------------------------ anthills

/// Step FA8 in that world type: the site of the anthill plan on the surface codes of the world's biome source and
/// the stand map of the world type (Java `anthillSite(world::surfaceCode, world.standMap(seed))`).
pub struct AnthillSite<'a> {
    pub world: &'a VanillaForestWorld,
    pub stands: &'a ForestStandMap,
}

impl anthill_plan::Site for AnthillSite<'_> {
    fn code(&self, x: i32, z: i32) -> i32 {
        self.world.surface_code(x, z)
    }

    fn gap_depth(&self, x: i32, z: i32) -> f64 {
        self.stands.gap_depth(x, z)
    }

    fn light_stand(&self, x: i32, z: i32) -> bool {
        self.stands.age_class(x, z) != AgeClass::POLE_STAGE
    }
}

/// The `limit` nearest mounds of the plan within `radius` blocks, nearest first (the world type's `localScale` is the
/// k of its forest); `None` when cancelled or when the forest data does not load.
pub fn anthills(world: &VanillaForestWorld, ox: f64, oz: f64, radius: f64, limit: usize, cancelled: &dyn Fn() -> bool) -> Option<Vec<Anthill>> {
    let forest = world.forest().ok()?;
    let site = AnthillSite { world, stands: &forest.stands };
    anthill_plan::nearest(world.seed(), &site, forest.k, ox, oz, radius, limit, cancelled)
}

// ------------------------------------------------------------------ the climate of a point

/// Where the base temperature of a point comes from (Java `PointClimate.source`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClimateSource {
    /// The column climate of the chunk (the vanilla biome the forest replaced).
    Column,
    /// A habitat biome in a chunk without a column climate: the biome's own (here: a chunk not generated in this
    /// session, whose habitats the world no longer keeps).
    Own,
    /// A vanilla biome.
    Vanilla,
}

impl ClimateSource {
    pub fn id(self) -> &'static str {
        match self {
            ClimateSource::Column => "column",
            ClimateSource::Own => "own",
            ClimateSource::Vanilla => "vanilla",
        }
    }
}

/// Step C2 (Java `PointClimate`): the temperature at a point of that world type.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PointClimate {
    /// The base temperature of the column (the vanilla biome it had, or the biome's own).
    pub base: f32,
    pub source: ClimateSource,
    /// The temperature at the point without the season.
    pub temperature: f32,
    /// With the season's adjustment (equal with the built-in calendar).
    pub in_season: f32,
}

impl PointClimate {
    /// The temperature at block `pos` whose level biome is `biome` (Java `PointClimate.of`): a habitat biome (the tag
    /// `polishforests:polish_climate`) takes the column climate of its chunk, a vanilla biome its own base; then the
    /// vanilla height adjustment.
    pub fn of(world: &VanillaForestWorld, biome: &LevelBiome, pos: [i32; 3]) -> PointClimate {
        let [x, _, z] = pos;
        let (base, source) = if biome.habitat().is_some() {
            match world.chunk(x >> 4, z >> 4) {
                Some(c) => (c.bases[ChunkHabitats::index(x & 15, z & 15)], ClimateSource::Column),
                None => (biome.temperature, ClimateSource::Own),
            }
        } else {
            (biome.temperature, ClimateSource::Vanilla)
        };
        let temperature = world.temperature(base, pos);
        let in_season = super::super::season::calendar::temperature_in_season(temperature);
        PointClimate { base, source, temperature, in_season }
    }

    /// Whether it snows (and water freezes) at the point in this season.
    pub fn snow(&self) -> bool {
        self.in_season < climate::SNOW_THRESHOLD
    }

    /// The line of `here` (`polishforests.command.vanilla_here_climate`).
    pub fn line(&self) -> Msg {
        let (weather, color) = if self.snow() { ("snow", AQUA) } else { ("rain", BLUE) };
        Msg::tr(
            "polishforests.command.vanilla_here_climate",
            vec![
                Msg::lit(fixed(f64::from(self.temperature), 3)),
                Msg::lit(fixed(f64::from(self.in_season), 3)),
                Msg::key(format!("polishforests.command.vanilla_climate.{weather}")).colored(color),
                Msg::lit(fixed(f64::from(self.base), 3)),
                Msg::key(format!("polishforests.command.vanilla_climate.{}", self.source.id())),
            ],
        )
    }
}

/// Step W1 (`HabitatInfo.vanilla`): the habitat of a column of a habitat biome of that world type: its canonical code,
/// no groundwater model (DGW 0), O and P of that world, the temperature of the point ([`PointClimate`]).
pub fn habitat_info(world: &VanillaForestWorld, biome: &LevelBiome, code: i32, pos: [i32; 3]) -> HabitatInfo {
    let t = PointClimate::of(world, biome, pos).temperature;
    HabitatInfo {
        habitat: Habitat::of(code),
        dgw: 0.0,
        oceanicity: f64::from(vf::OCEANICITY),
        mountain: f64::from(vf::MOUNTAIN_INFLUENCE),
        celsius: climate::celsius(f64::from(t)),
        mode: Mode::NATURAL,
        trees: palette_species(code),
    }
}

/// The habitat code of a level biome (Java `VanillaForestWorld.code(Holder)`); only whether it is a forest of the
/// world matters here, so the vanilla kinds come from the path alone.
pub fn level_code(biome: &LevelBiome) -> i32 {
    vf::biome_code(&biome.name, false, false, false)
}

/// `here` in that world type (Java `hereVanilla`) at the player's position, whose level biome is `biome` (`None`: no
/// chunk there, the biome shows as `?`).
pub fn here(world: &VanillaForestWorld, pos: [f64; 3], biome: Option<&LevelBiome>) -> Vec<Reply> {
    let id = biome.map_or("?", |b| b.name.as_str());
    let mut out = vec![Reply::ok(Msg::tr("polishforests.command.vanilla_here", vec![Msg::lit(id).colored(GREEN)]))];
    let Some(biome) = biome else { return out };
    let block = [pos[0].floor() as i32, pos[1].floor() as i32, pos[2].floor() as i32];
    out.push(Reply::ok(PointClimate::of(world, biome, block).line()));
    let code = level_code(biome);
    if vf::forest(code) {
        out.push(Reply::ok(habitat_info(world, biome, code, block).line()));
    }
    out
}

/// Every key of the families this module emits (for the lang check).
pub fn keys() -> Vec<String> {
    ["snow", "rain", "column", "own", "vanilla"].iter().map(|k| format!("polishforests.command.vanilla_climate.{k}")).collect()
}

// ------------------------------------------------------------------ execution

/// What a search of that world type looks for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum VanillaJob {
    /// A surface code test.
    Code(CodeTest),
    /// Step FA8: the nearest mounds of the plan.
    Anthill,
}

/// A search of that world type started by [`start`] (as [`super::Search`]).
#[derive(Clone, Debug, PartialEq)]
pub struct VanillaSearch {
    pub job: VanillaJob,
    pub origin: [f64; 3],
    pub name: Msg,
    pub radius: f64,
}

/// The immediate answer of a command in that world type and the search it starts, if any.
#[derive(Debug)]
pub struct VanillaStarted {
    pub replies: Vec<Reply>,
    pub search: Option<VanillaSearch>,
}

/// The immediate half of a command in that world type; `biome` is the level's biome at the player.
pub fn start(world: &VanillaForestWorld, cmd: &Command, player: [f64; 3], biome: Option<&LevelBiome>) -> VanillaStarted {
    let done = |replies: Vec<Reply>| VanillaStarted { replies, search: None };
    let searching = |job: VanillaJob, name: Msg, radius: f64| VanillaStarted {
        replies: vec![Reply::ok(Msg::tr("polishforests.command.searching", vec![name.clone()]))],
        search: Some(VanillaSearch { job, origin: player, name, radius }),
    };
    match cmd {
        Command::List => done(super::list()),
        Command::Here => done(here(world, player, biome)),
        Command::Find { target } => {
            let arg = target.to_uppercase();
            let Some(target) = Target::from_name(&arg) else {
                return done(vec![Reply::fail(Msg::tr("polishforests.command.unknown_target", vec![Msg::lit(arg.to_lowercase())]))]);
            };
            if target.kind() == Kind::Anthill {
                return searching(VanillaJob::Anthill, target.display_name(), targets::ANTHILL_RADIUS);
            }
            match target_test(target) {
                Some(test) => searching(VanillaJob::Code(test), target.display_name(), radius()),
                None => done(vec![Reply::fail(Msg::tr("polishforests.command.vanilla_no_target", vec![target.display_name()]))]),
            }
        }
        Command::FindBiome { biome } => {
            let arg = biome.to_lowercase();
            let Some(biome) = HabitatBiome::by_id(&arg) else {
                return done(vec![Reply::fail(Msg::tr("polishforests.command.unknown_biome", vec![Msg::lit(arg)]))]);
            };
            let name = biome_name(biome);
            match biome_test(biome) {
                Some(test) => searching(VanillaJob::Code(test), name, radius()),
                None => done(vec![Reply::fail(Msg::tr("polishforests.command.vanilla_absent", vec![name, Msg::lit(present_ids())]))]),
            }
        }
        Command::FindZone { .. } => done(vec![Reply::fail(Msg::key("polishforests.command.vanilla_no_zones"))]),
        Command::FindStand { .. } => done(vec![Reply::fail(Msg::key("polishforests.command.vanilla_no_stands"))]),
        // Java `requireModel`: only in a "Poland" world.
        Command::Elevation { .. } | Command::Highest { .. } => done(vec![Reply::fail(Msg::key("polishforests.command.not_poland"))]),
    }
}

/// Runs a command of that world type to the end: [`start`], then the search, if any, on this thread.
pub fn run(world: &VanillaForestWorld, cmd: &Command, player: [f64; 3], biome: Option<&LevelBiome>, cancelled: &AtomicBool) -> Vec<Reply> {
    let mut s = start(world, cmd, player, biome);
    if let Some(search) = s.search.take() {
        s.replies.extend(search.run(world, cancelled));
    }
    s.replies
}

impl VanillaSearch {
    /// Runs the search with the time limit [`SEARCH_LIMIT_MS`] and the stop flag, and reports it.
    pub fn run(&self, world: &VanillaForestWorld, stopped: &AtomicBool) -> Vec<Reply> {
        let outcome = self.execute(world, &Deadline::new(Duration::from_millis(SEARCH_LIMIT_MS), stopped));
        self.report(world, &outcome)
    }

    /// The search itself.
    pub fn execute(&self, world: &VanillaForestWorld, deadline: &Deadline) -> Outcome {
        let cancelled = || deadline.check();
        let [ox, _, oz] = self.origin;
        let found = match self.job {
            VanillaJob::Code(test) => locate(world, test, ox, oz, &cancelled),
            VanillaJob::Anthill => {
                return match anthills(world, ox, oz, targets::ANTHILL_RADIUS, targets::ANTHILL_CHECKED, &cancelled) {
                    Some(list) => Outcome::Anthills(list),
                    None => Outcome::TimedOut,
                };
            }
        };
        match found {
            None if deadline.fired() => Outcome::TimedOut,
            None => Outcome::NotFound,
            Some(at) => Outcome::Found { at, elevation: None, unconfirmed: deadline.fired() },
        }
    }

    /// The report of an outcome; the teleport link's height is the vanilla generator's surface when the bundle bound
    /// it ([`VanillaForestWorld::base_height`]).
    pub fn report(&self, world: &VanillaForestWorld, outcome: &Outcome) -> Vec<Reply> {
        report(&self.name, self.radius, self.origin, outcome, &|x, z| world.base_height(x, z))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    /// A world whose surface code is a forest of `biome` east of x = 1000 and the open land elsewhere; the sea south
    /// of z = 3000.
    fn world() -> VanillaForestWorld {
        let forest = vf::code(HabitatBiome::OAK_HORNBEAM_FOREST).unwrap();
        let land = vf::foreign_code(Foreign::Land);
        let sea = vf::foreign_code(Foreign::Sea);
        let w = VanillaForestWorld::new(
            7,
            63,
            Arc::new(move |x, z| if z > 3000 { sea } else if x > 1000 { forest } else { land }),
            Box::new(|base, [_, y, _]| if y > 80 { base - 0.5 } else { base }),
        );
        w.set_base_height(Box::new(|_, _| 70));
        w
    }

    fn key(r: &Reply) -> &str {
        match &r.msg {
            Msg::Translate { key, .. } => key,
            _ => "",
        }
    }

    #[test]
    fn find_biome_searches_the_surface_codes_and_names_the_absent_ones() {
        let w = world();
        let cmd = super::super::parse("polishforests find biome oak_hornbeam_forest").unwrap();
        let replies = run(&w, &cmd, [0.5, 70.0, 0.5], None, &AtomicBool::new(false));
        assert_eq!(key(&replies[0]), "polishforests.command.searching");
        assert_eq!(key(&replies[1]), "polishforests.command.found", "{replies:?}");
        let Msg::Translate { args, .. } = &replies[1].msg else { panic!() };
        let Msg::Teleport { x, y, z } = args[2] else { panic!("{args:?}") };
        assert!(x > 1000 && x < 1010, "{x}");
        assert!(y == Some(70) && z.abs() <= 8, "{y:?} {z}");
        let cmd = super::super::parse("polishforests find biome raised_bog").unwrap();
        let replies = run(&w, &cmd, [0.5, 70.0, 0.5], None, &AtomicBool::new(false));
        assert_eq!(replies.len(), 1);
        assert!(replies[0].failure);
        assert_eq!(key(&replies[0]), "polishforests.command.vanilla_absent");
        assert!(present_ids().starts_with("oak_hornbeam_forest, mixed_forest, lowland_beech_forest"), "{}", present_ids());
    }

    #[test]
    fn targets_zones_stands_and_the_landscape_answer_as_java() {
        let w = world();
        let at = [0.5, 70.0, 0.5];
        let one = |line: &str| run(&w, &super::super::parse(line).unwrap(), at, None, &AtomicBool::new(false));
        let r = one("polishforests find sea");
        assert_eq!(key(&r[1]), "polishforests.command.found", "{r:?}");
        let r = one("polishforests find lake");
        assert_eq!((r.len(), r[0].failure, key(&r[0])), (1, true, "polishforests.command.vanilla_no_target"));
        let r = one("polishforests find volcano");
        assert_eq!(key(&r[0]), "polishforests.command.unknown_target");
        assert_eq!(key(&one("polishforests find zone montane")[0]), "polishforests.command.vanilla_no_zones");
        assert_eq!(key(&one("polishforests find stand birch")[0]), "polishforests.command.vanilla_no_stands");
        assert_eq!(key(&one("polishforests elevation 0 100")[0]), "polishforests.command.not_poland");
        assert_eq!(key(&one("polishforests highest")[0]), "polishforests.command.not_poland");
        assert!(one("polishforests list").len() > 3);
    }

    #[test]
    fn here_shows_the_biome_the_climate_and_in_a_forest_the_habitat() {
        let w = world();
        let forest = LevelBiome { name: "polishforests:oak_hornbeam_forest".into(), temperature: 0.7 };
        let r = here(&w, [2000.5, 90.0, 0.5], Some(&forest));
        let keys: Vec<&str> = r.iter().map(key).collect();
        assert_eq!(keys, ["polishforests.command.vanilla_here", "polishforests.command.vanilla_here_climate", "polishforests.command.here_habitat"]);
        // No chunk kept: the biome's own base, the height adjustment of the world (0.7 - 0.5 above y 80).
        let c = PointClimate::of(&w, &forest, [2000, 90, 0]);
        assert_eq!((c.source, c.base), (ClimateSource::Own, 0.7));
        assert!((c.temperature - 0.2).abs() < 1e-6, "{c:?}");
        assert!(!c.snow());
        let plains = LevelBiome { name: "minecraft:snowy_plains".into(), temperature: 0.0 };
        let r = here(&w, [0.5, 70.0, 0.5], Some(&plains));
        assert_eq!(r.len(), 2);
        let c = PointClimate::of(&w, &plains, [0, 70, 0]);
        assert_eq!(c.source, ClimateSource::Vanilla);
        assert!(c.snow());
        assert_eq!(here(&w, [0.5, 70.0, 0.5], None).len(), 1);
        let info = habitat_info(&w, &forest, level_code(&forest), [2000, 70, 0]);
        assert_eq!((info.dgw, info.mode), (0.0, Mode::NATURAL));
        assert!(!info.trees.is_empty());
    }

    #[test]
    fn the_habitat_of_a_biome_name() {
        assert_eq!(habitat_of("polishforests:alder_carr"), Some(HabitatBiome::ALDER_CARR));
        assert_eq!(habitat_of("minecraft:forest"), None);
        assert_eq!(habitat_of("polishforests:nothing"), None);
        assert_eq!(fauna_site(&world(), HabitatBiome::OAK_HORNBEAM_FOREST, 0.0, 0.0).map(|p| p[0] > 1000.0), Some(true));
        assert_eq!(fauna_site(&world(), HabitatBiome::FEN, 0.0, 0.0), None);
    }
}
