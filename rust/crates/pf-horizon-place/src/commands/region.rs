//! The `/polishforests` commands in a vanilla world that holds the mod's biome region (`super::super::regions`): those
//! of the world type "Default + Polish Forests" ([`super::vanilla`]) with what differs in such a world.
//!
//! - Only the habitat biomes of the mod are its forests there (`regions_planting::biome_code`): [`here`] shows the
//!   habitat line in those alone, and a vanilla forest is foreign land.
//! - The land of such a world is the game's generator, which answers on the server's tick only. A search by surface
//!   code (`find biome`, and the sea, a river and a beach of `find`) therefore asks the game's own biome search for
//!   the biomes that carry the code ([`level_biomes`]), a square of lattice points a call ([`SquareSearch`]): the
//!   lattice and the radii are those of [`vanilla::PHASES`]. The anthill search reads the land it samples in blocks
//!   of quart cells ([`fill_block`], [`fill_cells`]).

use super::super::biomes;
use super::super::regions_planting as planting;
use super::super::vanilla_forests::{self as vf, Foreign, VanillaForestWorld};
use super::vanilla::{self, CodeTest, LevelBiome, PointClimate, VanillaStarted};
use super::{Command, Msg, Reply, GREEN};

/// The habitat code of a level biome in such a world: a habitat biome of the mod has its canonical code, any other
/// biome is foreign (the kind of a vanilla biome from its path alone: only whether it is a forest matters here).
pub fn level_code(biome: &LevelBiome) -> i32 {
    planting::biome_code(&biome.name, false, false, false)
}

/// `here` in such a world, at the player's position, whose level biome is `biome` (`None`: no chunk there): the
/// biome and the temperature of the point as [`vanilla::here`], and the habitat line in a habitat biome of the mod.
pub fn here(world: &VanillaForestWorld, pos: [f64; 3], biome: Option<&LevelBiome>) -> Vec<Reply> {
    let id = biome.map_or("?", |b| b.name.as_str());
    let mut out = vec![Reply::ok(Msg::tr("polishforests.command.vanilla_here", vec![Msg::lit(id).colored(GREEN)]))];
    let Some(biome) = biome else { return out };
    let block = [pos[0].floor() as i32, pos[1].floor() as i32, pos[2].floor() as i32];
    out.push(Reply::ok(PointClimate::of(world, biome, block).line()));
    let code = level_code(biome);
    if planting::planted(code) {
        out.push(Reply::ok(vanilla::habitat_info(world, biome, code, block).line()));
    }
    out
}

/// The immediate half of a command in such a world: [`here`], and every other command as [`vanilla::start`] (the
/// habitat biomes of the region are those of that world type, so its targets, biomes and refusals hold).
pub fn start(world: &VanillaForestWorld, cmd: &Command, player: [f64; 3], biome: Option<&LevelBiome>) -> VanillaStarted {
    match cmd {
        Command::Here => VanillaStarted { replies: here(world, player, biome), search: None },
        _ => vanilla::start(world, cmd, player, biome),
    }
}

/// The vanilla biomes (paths) of each foreign kind a search looks for: the Overworld's members of
/// `#minecraft:is_ocean`, `#minecraft:is_river` and `#minecraft:is_beach`, and the stony shore, which is a beach by
/// its path ([`vf::foreign`]).
const FOREIGN_BIOMES: [(Foreign, &[&str]); 3] = [
    (
        Foreign::Sea,
        &[
            "ocean",
            "cold_ocean",
            "lukewarm_ocean",
            "warm_ocean",
            "frozen_ocean",
            "deep_ocean",
            "deep_cold_ocean",
            "deep_lukewarm_ocean",
            "deep_frozen_ocean",
        ],
    ),
    (Foreign::River, &["river", "frozen_river"]),
    (Foreign::Beach, &["beach", "snowy_beach", "stony_shore"]),
];

/// The biomes of the level whose surface code passes a test: the habitat biome itself, or the vanilla biomes of a
/// foreign kind. Empty for a code no biome of such a world carries.
pub fn level_biomes(test: CodeTest) -> Vec<String> {
    match test {
        CodeTest::Biome(biome) => vec![biomes::own_id(biome)],
        CodeTest::Code(code) => FOREIGN_BIOMES
            .iter()
            .filter(|(kind, _)| vf::foreign_code(*kind) == code)
            .flat_map(|(_, paths)| paths.iter().map(|path| format!("minecraft:{path}")))
            .collect(),
    }
}

// ------------------------------------------------------------------ the search by squares

/// A square of lattice points: `center + (i, j) * step` for `i` and `j` in `-half..=half`. The game's biome search
/// around `center` with the radius [`Square::radius`] and the horizontal step `step` samples exactly these columns
/// and answers the first match of its spiral.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Square {
    pub center: [i32; 2],
    pub half: i32,
    pub step: i32,
}

impl Square {
    /// The radius of the biome search that samples the square.
    pub fn radius(&self) -> i32 {
        self.half * self.step
    }

    /// The number of columns in the square.
    pub fn samples(&self) -> i64 {
        let side = i64::from(2 * self.half + 1);
        side * side
    }

    /// The distance from `origin` to the nearest place a point of the square can lie.
    fn near(&self, origin: [i32; 2]) -> f64 {
        let axis = |c: i32, o: i32| (i64::from(c) - i64::from(o)).abs() - i64::from(self.radius());
        let (dx, dz) = (axis(self.center[0], origin[0]).max(0) as f64, axis(self.center[1], origin[1]).max(0) as f64);
        (dx * dx + dz * dz).sqrt()
    }

    /// The distance from `origin` to the farthest corner of the square.
    fn far(&self, origin: [i32; 2]) -> f64 {
        let axis = |c: i32, o: i32| ((i64::from(c) - i64::from(o)).abs() + i64::from(self.radius())) as f64;
        let (dx, dz) = (axis(self.center[0], origin[0]), axis(self.center[1], origin[1]));
        (dx * dx + dz * dz).sqrt()
    }

    /// The nine squares a square of more than one point splits into (its side is a power of three).
    fn parts(&self) -> impl Iterator<Item = Square> + '_ {
        let third = (2 * self.half + 1) / 3;
        let (half, pitch) = ((third - 1) / 2, third * self.step);
        (-1..=1).flat_map(move |i| {
            (-1..=1).map(move |j| Square { center: [self.center[0] + i * pitch, self.center[1] + j * pitch], half, step: self.step })
        })
    }
}

/// The search for the nearest lattice column that matches, for a world that answers "the first match in this
/// square" only ([`Square`]) and a caller that may ask a few squares at a time (a server tick).
///
/// The lattice is anchored at the origin. Each phase of [`vanilla::PHASES`] has its spacing and its radius; its
/// lattice is cut into squares, asked in rings around the origin, nearest first. A square that holds a match is
/// split in nine and its parts are asked the same way, down to single columns, so the answer is the nearest
/// matching column of the lattice and not the one the game's spiral met first. A square is asked only while it can
/// hold a column nearer than the best so far; the search ends when no square can.
#[derive(Clone, Debug)]
pub struct SquareSearch {
    origin: [i32; 2],
    /// The spacing and the radius of each phase (blocks).
    phases: Vec<(i32, f64)>,
    /// Half the side of a square of a ring, in lattice points.
    half: i32,
    phase: usize,
    ring: i32,
    /// The radius the phases before the current one have covered.
    inner: f64,
    /// The squares to ask, the farthest first (the next one is the last), each with the least distance of a match it
    /// can add.
    open: Vec<(f64, Square)>,
    best: Option<[i32; 2]>,
    best_distance: f64,
    asked: u64,
}

impl SquareSearch {
    /// A search around the block (x, z) of `origin` with the phases of [`vanilla::PHASES`]; the squares of a ring
    /// have `3^splits` points a side (`splits` 0 to 3: 1 to 729 columns a square).
    pub fn new(origin: [f64; 2], splits: u32) -> SquareSearch {
        let phases = vanilla::PHASES.iter().map(|p| (p[0] as i32, p[1])).collect();
        SquareSearch::with_phases([origin[0].floor() as i32, origin[1].floor() as i32], splits, phases)
    }

    /// A search for a target that `biomes` biomes of the level carry: each square is asked once a biome, so the
    /// squares are smaller the more biomes there are (729 columns sampled a square at most).
    pub fn for_biomes(origin: [f64; 2], biomes: usize) -> SquareSearch {
        SquareSearch::new(origin, if biomes <= 1 { 3 } else if biomes <= 9 { 2 } else { 1 })
    }

    /// A search with phases of its own: the spacing and the radius of each, both growing.
    pub fn with_phases(origin: [i32; 2], splits: u32, phases: Vec<(i32, f64)>) -> SquareSearch {
        SquareSearch {
            origin,
            phases,
            half: (3i32.pow(splits.min(3)) - 1) / 2,
            phase: 0,
            ring: 0,
            inner: -1.0,
            open: Vec::new(),
            best: None,
            best_distance: f64::MAX,
            asked: 0,
        }
    }

    /// The nearest match found so far, [x, z].
    pub fn best(&self) -> Option<[i32; 2]> {
        self.best
    }

    /// The number of squares asked so far.
    pub fn asked(&self) -> u64 {
        self.asked
    }

    fn distance(&self, at: [i32; 2]) -> f64 {
        let (dx, dz) = ((i64::from(at[0]) - i64::from(self.origin[0])) as f64, (i64::from(at[1]) - i64::from(self.origin[1])) as f64);
        (dx * dx + dz * dz).sqrt()
    }

    /// Asks squares through `probe` (the first match of a square, or none) until the search is over (true) or `more`
    /// says to stop after a square (false: the search goes on with the next call).
    pub fn advance(&mut self, probe: &mut dyn FnMut(&Square) -> Option<[i32; 2]>, more: &mut dyn FnMut() -> bool) -> bool {
        loop {
            let Some(square) = self.next_square() else { return true };
            self.asked += 1;
            let hit = probe(&square);
            self.answer(&square, hit);
            if !more() {
                return false;
            }
        }
    }

    /// The nearest square that can still hold a nearer match, or none when the search is over.
    fn next_square(&mut self) -> Option<Square> {
        loop {
            match self.open.pop() {
                Some((bound, square)) if bound < self.best_distance => return Some(square),
                // The squares left are no nearer than this one.
                Some(_) => self.open.clear(),
                None => {}
            }
            if !self.open_ring() {
                return None;
            }
        }
    }

    /// Opens the squares of the next ring that has any. False when no phase has a ring left.
    fn open_ring(&mut self) -> bool {
        loop {
            let Some(&(step, radius)) = self.phases.get(self.phase) else { return false };
            let pitch = (2 * self.half + 1) * step;
            let ring = self.ring;
            let ring_near = (f64::from(ring) * f64::from(pitch) - f64::from(self.half * step)).max(0.0);
            if ring_near > radius || ring_near.max(self.inner) >= self.best_distance {
                // The later rings of the phase are farther still.
                self.phase += 1;
                self.ring = 0;
                self.inner = radius;
                continue;
            }
            self.ring += 1;
            let mut squares = Vec::new();
            for i in -ring..=ring {
                // The whole row at the two ends of the ring, its two ends in between.
                let stride = if i.abs() == ring { 1 } else { 2 * ring };
                let mut j = -ring;
                while j <= ring {
                    let square = Square { center: [self.origin[0] + i * pitch, self.origin[1] + j * pitch], half: self.half, step };
                    let near = square.near(self.origin);
                    let bound = near.max(self.inner);
                    if square.far(self.origin) > self.inner && near <= radius && bound < self.best_distance {
                        squares.push((bound, square));
                    }
                    j += stride;
                }
            }
            if !squares.is_empty() {
                self.open = squares;
                self.sort();
                return true;
            }
        }
    }

    /// The farthest square first; squares as far as each other in a fixed order.
    fn sort(&mut self) {
        self.open.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| b.1.center.cmp(&a.1.center)));
    }

    /// Takes in what a square answered.
    fn answer(&mut self, square: &Square, hit: Option<[i32; 2]>) {
        let Some(at) = hit else { return };
        let distance = self.distance(at);
        if distance < self.best_distance {
            self.best_distance = distance;
            self.best = Some(at);
        }
        if square.half > 0 {
            // A nearer match may lie in the same square.
            for part in square.parts() {
                let bound = part.near(self.origin).max(self.inner);
                if bound < self.best_distance {
                    self.open.push((bound, part));
                }
            }
            self.sort();
        }
    }
}

// ------------------------------------------------------------------ the land of the anthill search

/// The side of a block of quart cells the anthill search reads from the generator at once: 32 cells (128 blocks),
/// 1024 columns a read.
pub const FILL_SIDE: i32 = 32;

/// The block of a quart cell.
pub fn fill_block(cell: (i32, i32)) -> (i32, i32) {
    (cell.0.div_euclid(FILL_SIDE), cell.1.div_euclid(FILL_SIDE))
}

/// The quart cells of a block.
pub fn fill_cells(block: (i32, i32)) -> Vec<(i32, i32)> {
    let (x0, z0) = (block.0.wrapping_mul(FILL_SIDE), block.1.wrapping_mul(FILL_SIDE));
    (0..FILL_SIDE).flat_map(|dx| (0..FILL_SIDE).map(move |dz| (x0.wrapping_add(dx), z0.wrapping_add(dz)))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use pf_core::habitat::HabitatBiome;
    use std::sync::Arc;

    fn world() -> VanillaForestWorld {
        let land = vf::foreign_code(Foreign::Land);
        VanillaForestWorld::new(7, 63, Arc::new(move |_, _| land), Box::new(|base, _| base))
    }

    fn key(r: &Reply) -> &str {
        match &r.msg {
            Msg::Translate { key, .. } => key,
            _ => "",
        }
    }

    #[test]
    fn here_shows_the_habitat_in_the_biomes_of_the_mod_only() {
        let w = world();
        let at = [0.5, 70.0, 0.5];
        let lines = |name: &str| here(&w, at, Some(&LevelBiome { name: name.into(), temperature: 0.7 })).len();
        assert_eq!(lines("polishforests:alder_carr"), 3);
        // A vanilla forest is vanilla's in such a world; in the world type it is the mod's.
        assert_eq!(lines("minecraft:forest"), 2);
        assert_eq!(vanilla::here(&w, at, Some(&LevelBiome { name: "minecraft:forest".into(), temperature: 0.7 })).len(), 3);
        assert_eq!(lines("minecraft:plains"), 2);
        assert_eq!(here(&w, at, None).len(), 1);
        let forest = LevelBiome { name: "polishforests:fresh_pine_forest".into(), temperature: 0.7 };
        let replies = here(&w, at, Some(&forest));
        assert_eq!(key(&replies[2]), "polishforests.command.here_habitat");
    }

    #[test]
    fn the_commands_start_as_in_the_world_type() {
        let w = world();
        let at = [0.5, 70.0, 0.5];
        let one = |line: &str| start(&w, &super::super::parse(line).unwrap(), at, None);
        assert_eq!(one("polishforests here").replies.len(), 1);
        assert!(one("polishforests here").search.is_none());
        assert!(one("polishforests find biome mixed_forest").search.is_some());
        assert!(one("polishforests find river").search.is_some());
        assert!(one("polishforests find anthill").search.is_some());
        assert_eq!(key(&one("polishforests find biome raised_bog").replies[0]), "polishforests.command.vanilla_absent");
        assert_eq!(key(&one("polishforests find lake").replies[0]), "polishforests.command.vanilla_no_target");
        assert_eq!(key(&one("polishforests find zone montane").replies[0]), "polishforests.command.vanilla_no_zones");
        assert_eq!(key(&one("polishforests highest").replies[0]), "polishforests.command.not_poland");
        assert!(one("polishforests list").replies.len() > 3);
    }

    #[test]
    fn the_biomes_of_a_test_carry_its_code() {
        for biome in super::super::super::regions::habitats() {
            let test = vanilla::biome_test(biome).expect("a habitat of the region grows in the world type");
            let ids = level_biomes(test);
            assert_eq!(ids, [format!("polishforests:{}", biome.id())]);
            assert!(test.test(planting::biome_code(&ids[0], false, false, false)));
        }
        for kind in [Foreign::Sea, Foreign::River, Foreign::Beach] {
            let test = CodeTest::Code(vf::foreign_code(kind));
            let ids = level_biomes(test);
            assert!(!ids.is_empty(), "{kind:?}");
            for id in ids {
                assert!(test.test(planting::biome_code(&id, false, false, false)), "{id}");
            }
        }
        assert!(level_biomes(CodeTest::Code(vf::foreign_code(Foreign::Land))).is_empty());
        assert_eq!(level_biomes(CodeTest::Biome(HabitatBiome::FEN)), ["polishforests:fen"]);
    }

    /// The points of a square, as the game samples them.
    fn points(square: &Square) -> impl Iterator<Item = [i32; 2]> + '_ {
        let h = square.half;
        (-h..=h).flat_map(move |i| (-h..=h).map(move |j| [square.center[0] + i * square.step, square.center[1] + j * square.step]))
    }

    /// The game's answer for a square: the match its spiral meets first (the nearest ring around the centre), or,
    /// to try the search, the match farthest from `origin`.
    fn probe(square: &Square, matches: &dyn Fn([i32; 2]) -> bool, origin: [i32; 2], farthest: bool) -> Option<[i32; 2]> {
        let far = |p: &[i32; 2]| (i64::from(p[0] - origin[0]).pow(2) + i64::from(p[1] - origin[1]).pow(2), *p);
        let ring = |p: &[i32; 2]| ((p[0] - square.center[0]).abs().max((p[1] - square.center[1]).abs()), *p);
        let hits = points(square).filter(|p| matches(*p));
        if farthest { hits.max_by_key(far) } else { hits.min_by_key(ring) }
    }

    fn run(search: &mut SquareSearch, matches: &dyn Fn([i32; 2]) -> bool, origin: [i32; 2], farthest: bool) -> Option<[i32; 2]> {
        let mut calls = 0;
        // Three squares a call: the search goes on where it stopped.
        while !search.advance(&mut |square| probe(square, matches, origin, farthest), &mut || {
            calls += 1;
            calls % 3 != 0
        }) {}
        search.best()
    }

    #[test]
    fn a_square_splits_into_its_points() {
        let square = Square { center: [100, -40], half: 13, step: 8 };
        assert_eq!((square.radius(), square.samples()), (104, 729));
        let mut whole: Vec<[i32; 2]> = points(&square).collect();
        let mut split: Vec<[i32; 2]> = square.parts().flat_map(|part| points(&part).collect::<Vec<_>>()).collect();
        whole.sort_unstable();
        split.sort_unstable();
        assert_eq!(whole, split);
        let single = Square { center: [3, 4], half: 0, step: 8 };
        assert_eq!((single.radius(), single.samples(), single.near([0, 0])), (0, 1, 5.0));
        assert_eq!(square.near([100, -40]), 0.0);
        assert_eq!(square.near([304, -40]), 100.0);
        assert!((square.far([100, -40]) - 104.0 * 2f64.sqrt()).abs() < 1e-9);
    }

    #[test]
    fn the_search_finds_the_nearest_column_of_the_lattice() {
        let origin = [37, -12];
        let shapes: [&dyn Fn([i32; 2]) -> bool; 4] = [
            // A forest east of x = 300, a disc to the north west, a thin river, a single column.
            &|p| p[0] > 300,
            &|p| i64::from(p[0] + 420).pow(2) + i64::from(p[1] + 380).pow(2) < 90 * 90,
            &|p| (p[0] + 2 * p[1] - 700).abs() < 12,
            &|p| p == [37 + 8 * 61, -12 - 8 * 17],
        ];
        for (n, matches) in shapes.iter().enumerate() {
            // The nearest of every lattice column within the radius.
            let mut expected: Option<(i64, [i32; 2])> = None;
            for i in -125..=125 {
                for j in -125..=125 {
                    let p = [origin[0] + i * 8, origin[1] + j * 8];
                    let d = i64::from(i * 8).pow(2) + i64::from(j * 8).pow(2);
                    if d <= 1000 * 1000 && matches(p) && expected.is_none_or(|(best, _)| d < best) {
                        expected = Some((d, p));
                    }
                }
            }
            let expected = expected.expect("the shape lies within the radius");
            for splits in 1..=3 {
                for farthest in [false, true] {
                    let mut search = SquareSearch::with_phases(origin, splits, vec![(8, 1000.0)]);
                    let found = run(&mut search, matches, origin, farthest).expect("found");
                    let d = i64::from(found[0] - origin[0]).pow(2) + i64::from(found[1] - origin[1]).pow(2);
                    assert_eq!(d, expected.0, "shape {n}, splits {splits}, farthest {farthest}: {found:?} for {:?}", expected.1);
                    assert!(matches(found));
                }
            }
        }
    }

    #[test]
    fn the_phases_reach_out_and_end() {
        // A sea south of z = 5000: beyond the first phase, found on the lattice of the second.
        let sea = |p: [i32; 2]| p[1] > 5000;
        let mut search = SquareSearch::for_biomes([0.5, 0.5], 9);
        let found = run(&mut search, &sea, [0, 0], false).expect("found");
        assert!(found[1] > 5000 && found[1] <= 5000 + 24 && found[0].abs() <= 24, "{found:?}");
        assert_eq!(found[1] % 24, 0);
        // Nothing nearer was left out, and the far phases were not asked.
        assert!(search.asked() < 6000, "{}", search.asked());

        // Nothing to find: every phase is asked to its radius, each square once.
        let mut search = SquareSearch::for_biomes([0.5, 0.5], 1);
        let mut samples = 0;
        let mut farthest = 0f64;
        assert!(search.advance(
            &mut |square| {
                samples += square.samples();
                farthest = farthest.max(square.near([0, 0]));
                None
            },
            &mut || true
        ));
        assert_eq!(search.best(), None);
        assert!(farthest > 140_000.0 && farthest <= vanilla::radius(), "{farthest}");
        assert!(search.asked() > 4000 && search.asked() < 9000, "{}", search.asked());
        assert_eq!(samples, search.asked() as i64 * 729);
        // An ended search stays ended.
        assert!(search.advance(&mut |_| panic!("asked after the end"), &mut || true));
    }

    #[test]
    fn a_block_of_cells_holds_its_cells() {
        assert_eq!(fill_block((0, 0)), (0, 0));
        assert_eq!(fill_block((-1, 31)), (-1, 0));
        assert_eq!(fill_block((32, -33)), (1, -2));
        let cells = fill_cells((-1, 2));
        assert_eq!(cells.len(), (FILL_SIDE * FILL_SIDE) as usize);
        assert!(cells.iter().all(|cell| fill_block(*cell) == (-1, 2)));
        assert!(cells.contains(&(-32, 64)) && cells.contains(&(-1, 95)));
    }
}
