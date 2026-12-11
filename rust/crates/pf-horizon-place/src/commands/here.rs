//! `/polishforests here` (Java `PolishForestsCommands.here`) and the habitat line of a column (Java `HabitatInfo`):
//! the terrain at the player's position, in a Tatra complex its part, rock and height and the nearest Tatra detail, in
//! the mountains the altitudinal belt and its profile, in a forest the stand, and the habitat of the column.

use super::super::data;
use super::super::world::PolandWorld;
use super::text::fixed;
use super::{biome_name, zone_name, Msg, Reply, GREEN};
use pf_core::climate;
use pf_core::habitat::altitudinal_belts::Belt;
use pf_core::habitat::habitat_biome::Group;
use pf_core::habitat::{Association, Habitat, Mode, Soil, Species};
use pf_core::jmath;
use pf_core::json::Json;
use pf_core::landscape::{Substrate, TatraPart};
use pf_core::stand::palette::matcher;
use pf_core::stand::HabitatMatch;
use pf_core::tatra as sites;
use pf_core::tree::{AgeClass, StandComposition, StandMap};
use std::sync::OnceLock;

/// Step TT6: how far `here` looks for an anchor of a Tatra detail (blocks).
pub const HERE_DETAIL: f64 = 24.0;

/// `here` at the player's position.
pub fn here(world: &PolandWorld, pos: [f64; 3]) -> Vec<Reply> {
    let model = world.model();
    let classifier = world.classifier();
    let mut out = Vec::new();
    let d = model.describe(pos[0], pos[2]);
    let s = &d.sample;
    let water = if s.has_water() {
        format!("{} {} m", s.water_kind.name().to_ascii_lowercase(), s.water_level)
    } else {
        "-".to_owned()
    };
    let forms = if d.forms.is_empty() {
        "-".to_owned()
    } else {
        d.forms.iter().map(|f| f.name().to_ascii_lowercase()).collect::<Vec<_>>().join(", ")
    };
    out.push(Reply::ok(Msg::tr(
        "polishforests.command.here",
        vec![
            Msg::lit(s.kind.name().to_ascii_lowercase()),
            Msg::lit(fixed(s.surface, 1)),
            Msg::lit(s.substrate.name().to_ascii_lowercase()),
            Msg::lit(water),
            Msg::lit(forms),
        ],
    )));
    // Step TT1: in a Tatra complex the part, the rock and the height in meters and in blocks.
    let part = s.terrain.tatra_part;
    if part != TatraPart::NONE {
        let y = world.vertical().top_block_y(s.surface);
        out.push(Reply::ok(Msg::tr(
            "polishforests.command.here_tatra",
            vec![tatra_part_name(part), tatra_rock_name(s.terrain.rock), Msg::lit(fixed(s.surface, 0)), Msg::lit(y.to_string())],
        )));
        // Step TT6: an anchor of a Tatra detail within 24 blocks (a waterfall, a karst spring, a cave mouth, a hut).
        let codes = |x: f64, z: f64| classifier.classify(&model.sample(x, z), x, z);
        let present_day = classifier.mode() == Mode::PRESENT_DAY;
        if let Some(near) = sites::nearest(model, pos[0], pos[2], HERE_DETAIL, present_day, Some(&codes)) {
            let distance = jmath::round(jmath::hypot(near.x as f64 - pos[0], near.z as f64 - pos[2])) as i32;
            out.push(Reply::ok(Msg::tr(
                "polishforests.command.here_detail",
                vec![
                    Msg::key(format!("polishforests.target.{}", near.kind.target_id())),
                    Msg::lit(distance.to_string()),
                    Msg::lit(near.x.to_string()),
                    Msg::lit(near.z.to_string()),
                ],
            )));
        }
    }
    // Step TT3: in the mountains the altitudinal belt of the column and its belt profile.
    let belt = classifier.belt(s, pos[0], pos[2]);
    if belt != Belt::NONE {
        let profile = classifier.belt_profile(s, pos[0], pos[2]);
        out.push(Reply::ok(Msg::tr(
            "polishforests.command.here_belt",
            vec![Msg::key(format!("polishforests.belt.{}", belt.id())), Msg::key(format!("polishforests.belt_profile.{profile}"))],
        )));
    }
    // Step DR1: the stand of the column (managed or natural, the age class, the composition type of a managed stand).
    let code = classifier.classify(s, pos[0], pos[2]);
    if Habitat::biome(code).group() == Group::FOREST
        && let Ok(forest) = world.forest()
    {
        let (bx, bz) = (pos[0].floor() as i32, pos[2].floor() as i32);
        let stand = forest.stands.stand(bx, bz);
        let kind = forest.stands.composition(bx, bz, code);
        out.push(Reply::ok(Msg::tr(
            "polishforests.command.here_stand",
            vec![
                Msg::key(if stand.natural { "polishforests.stand.natural" } else { "polishforests.stand.managed" }),
                age_name(stand.age),
                super::composition_name(kind),
            ],
        )));
    }
    // Step S9: the habitat of the column (biome, STL, association, zone, soil, DGW, O, P, T and the trees of the stand).
    let info = HabitatInfo::of(world, pos[0].floor() as i32, pos[1].floor() as i32, pos[2].floor() as i32);
    out.push(Reply::ok(info.line()));
    out
}

fn tatra_part_name(part: TatraPart) -> Msg {
    Msg::key(format!("polishforests.tatra_part.{}", part.name().to_ascii_lowercase()))
}

fn tatra_rock_name(rock: Option<Substrate>) -> Msg {
    match rock {
        None => Msg::key("polishforests.tatra_rock.none"),
        Some(r) => Msg::key(format!("polishforests.tatra_rock.{}", r.name().to_ascii_lowercase())),
    }
}

fn age_name(age: AgeClass) -> Msg {
    Msg::key(format!("polishforests.age.{}", age.name().to_ascii_lowercase()))
}

fn association_name(a: Association) -> Msg {
    Msg::key(format!("polishforests.association.{}", a.name().to_ascii_lowercase()))
}

fn soil_name(s: Soil) -> Msg {
    Msg::key(format!("polishforests.soil.{}", s.name().to_ascii_lowercase()))
}

fn species_name(s: Species) -> Msg {
    Msg::key(format!("polishforests.species.{}", s.id()))
}

/// Every key of the families `here` emits (for the lang check).
pub fn keys() -> Vec<String> {
    let mut out = vec!["polishforests.tatra_rock.none".to_owned(), "polishforests.stand.natural".into(), "polishforests.stand.managed".into()];
    let key = |m: Msg| m.keys()[0].to_owned();
    out.extend(TatraPart::ALL.iter().filter(|&&p| p != TatraPart::NONE).map(|&p| key(tatra_part_name(p))));
    out.extend(Substrate::ALL.iter().filter(|s| s.is_tatra_rock()).map(|&s| key(tatra_rock_name(Some(s)))));
    out.extend(Belt::ALL.iter().filter(|&&b| b != Belt::NONE).map(|b| format!("polishforests.belt.{}", b.id())));
    out.extend(["beskids", "tatra", "blend"].iter().map(|p| format!("polishforests.belt_profile.{p}")));
    out.extend(AgeClass::ALL.iter().map(|&a| key(age_name(a))));
    out.extend(StandComposition::ALL.iter().map(|&c| key(super::composition_name(c))));
    out.extend(Association::ALL.iter().map(|&a| key(association_name(a))));
    out.extend(Soil::ALL.iter().map(|&s| key(soil_name(s))));
    out.extend(Species::ALL.iter().map(|&s| key(species_name(s))));
    out.extend(sites::Kind::ALL.iter().map(|k| format!("polishforests.target.{}", k.target_id())));
    out
}

// ------------------------------------------------------------------ HabitatInfo

/// Step S9 (`HabitatInfo`): the habitat of one column: biome, forest site type, association, zone, soil, depth to
/// groundwater (m), oceanicity O, mountain influence P, mean annual temperature (°C, from the base temperature of the
/// biome and the height, without the seasons), the mode, and the tree species of the stand rule of the column; the
/// species whose vanilla stand-in has the pale oak bark are marked as placeholders until M3.
#[derive(Clone, Debug, PartialEq)]
pub struct HabitatInfo {
    pub habitat: Habitat,
    pub dgw: f64,
    pub oceanicity: f64,
    pub mountain: f64,
    pub celsius: f64,
    pub mode: Mode,
    pub trees: Vec<Species>,
}

/// Species whose M2 stand-in has the gray bark of `pale_oak_log` (§8.4), which misleads players (R12).
pub const PALE_BARK_PLACEHOLDERS: [Species; 4] = [Species::FIR, Species::BEECH, Species::HORNBEAM, Species::GRAY_ALDER];

impl HabitatInfo {
    /// The habitat of block column (x, z) with the temperature at height y (Java `HabitatInfo.of`).
    pub fn of(world: &PolandWorld, x: i32, y: i32, z: i32) -> HabitatInfo {
        let s = world.sample(x, z);
        let classifier = world.classifier();
        let code = classifier.classify(&s, x as f64, z as f64);
        let h = Habitat::of(code);
        let t = climate::temperature(h.biome.temperature(), world.vertical(), x, y, z);
        HabitatInfo {
            habitat: h,
            dgw: classifier.dgw(&s, x as f64, z as f64),
            oceanicity: s.region.oceanicity,
            mountain: s.region.mountain_influence,
            celsius: climate::celsius(t as f64),
            mode: classifier.mode(),
            trees: palette_species(code),
        }
    }

    /// The habitat line of `here` (`polishforests.command.here_habitat`).
    pub fn line(&self) -> Msg {
        let h = &self.habitat;
        let trees = if self.trees.is_empty() {
            Msg::key("polishforests.command.here_no_trees")
        } else {
            let mut parts = Vec::new();
            for (i, &sp) in self.trees.iter().enumerate() {
                if i > 0 {
                    parts.push(Msg::lit(", "));
                }
                parts.push(if PALE_BARK_PLACEHOLDERS.contains(&sp) {
                    Msg::Italic(Box::new(Msg::tr("polishforests.command.here_placeholder", vec![species_name(sp)])))
                } else {
                    species_name(sp)
                });
            }
            Msg::Concat(parts)
        };
        Msg::tr(
            "polishforests.command.here_habitat",
            vec![
                biome_name(h.biome).colored(GREEN),
                Msg::lit(h.site_type.code()),
                association_name(h.association),
                zone_name(&h.zone.id()),
                soil_name(h.soil),
                Msg::lit(fixed(self.dgw, 1)),
                Msg::lit(fixed(self.oceanicity, 2)),
                Msg::lit(fixed(self.mountain, 2)),
                Msg::lit(fixed(self.celsius, 1)),
                trees,
            ],
        )
    }
}

/// A rule of the tree palette as `TreePalette.species` reads it: its condition and its entries (species, range ramp,
/// alternative species) in the Java order: the trees, then the stand layers (managed canopy, subcanopy, regeneration,
/// gap regeneration), the canopies of the composition types and the admixture.
struct SpeciesRule {
    matcher: HabitatMatch,
    entries: Vec<(Species, bool, Option<Species>)>,
}

fn species_rules() -> &'static [SpeciesRule] {
    static RULES: OnceLock<Vec<SpeciesRule>> = OnceLock::new();
    RULES.get_or_init(|| read_species_rules(data::TREE_STAND).unwrap_or_default())
}

fn read_species_rules(text: &str) -> Result<Vec<SpeciesRule>, String> {
    fn species(o: &Json) -> Option<Species> {
        let id = o.get("species")?.as_str()?;
        Species::ALL.iter().copied().find(|s| s.id() == id)
    }
    fn entries(list: Option<&Json>, out: &mut Vec<(Species, bool, Option<Species>)>) {
        for e in list.and_then(Json::as_array).unwrap_or(&[]) {
            let Some(s) = species(e) else { continue };
            let ramp = e.get("range_ramp").and_then(Json::as_bool).unwrap_or(true);
            let alternative = e.get("alternative").filter(|a| a.as_object().is_some()).and_then(species);
            out.push((s, ramp, alternative));
        }
    }
    let root = Json::parse(text)?;
    let mut out = Vec::new();
    for r in root.get("rules").and_then(Json::as_array).ok_or("no rules")? {
        let mut list = Vec::new();
        entries(r.get("trees"), &mut list);
        if let Some(st) = r.get("stand").filter(|s| s.as_object().is_some()) {
            for layer in ["managed_canopy", "subcanopy", "regeneration", "gap_regeneration"] {
                entries(st.get(layer), &mut list);
            }
            for c in st.get("compositions").and_then(Json::as_array).unwrap_or(&[]) {
                entries(c.get("canopy"), &mut list);
            }
            if let Some(a) = st.get("admixture").filter(|a| a.as_object().is_some()) {
                entries(a.get("trees"), &mut list);
            }
        }
        out.push(SpeciesRule { matcher: matcher(r)?, entries: list });
    }
    Ok(out)
}

/// Step S9 (`TreePalette.species`): the tree species of the first rule matching a habitat code, in rule order, as the
/// stand grows them there: a species with a range flag outside its range is replaced by its alternative or left out.
pub fn palette_species(code: i32) -> Vec<Species> {
    let Some(rule) = species_rules().iter().find(|r| r.matcher.matches(code)) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for &(s, ramp, alternative) in &rule.entries {
        let mut s = Some(s);
        if let Some(sp) = s
            && ramp
            && sp.flag() != 0
            && !Habitat::has(code, sp)
        {
            s = alternative.filter(|&a| a.flag() == 0 || Habitat::has(code, a));
        }
        if let Some(sp) = s
            && !out.contains(&sp)
        {
            out.push(sp);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_palette_reads() {
        let rules = super::read_species_rules(super::data::TREE_STAND).expect("palette");
        assert!(!rules.is_empty());
        assert!(rules.iter().any(|r| !r.entries.is_empty()));
    }
}
