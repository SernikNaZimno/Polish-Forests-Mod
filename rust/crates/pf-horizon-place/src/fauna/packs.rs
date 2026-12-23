//! Vanilla's creature packs of a new chunk in a "Poland" world: the foxes, wolves, rabbits and farm animals the
//! mod's biomes list (Java `PolandChunkGenerator.spawnOriginalMobs`, which runs vanilla's pack spawn of chunk
//! generation before the mod's own fauna). Horizon places no packs on a mod generator's terrain, so the mod plans
//! them itself, from the biome's creature list, and the game side spawns what this module returns.
//!
//! The steps follow the published behaviour of the game: while a draw stays under the biome's creature probability
//! a pack is drawn (a weighted entry, a count, a column of the chunk), and each member gets up to four tries, each
//! try moving up to four blocks along both axes. A try that finds standing ground but no room, no light or the
//! wrong ground ends the member (the game repeats that try on the same column, with the same answer).
//!
//! Not as in the game: a pack shares no group data (the game side spawns its members one by one, so the second and
//! later members are never the young ones a shared pack draws), and no other entity is looked at.

use super::random::{FaunaRandom, JavaRandom};
use super::world::{Aabb, Block, BlockKind, FaunaWorld};
use super::Vec3;

/// The creature probability of a biome that names none (the mod's biomes name none).
pub const CREATURE_PROBABILITY: f32 = 0.1;
/// The least light an animal spawns in (the game asks for more than 8).
pub const MIN_LIGHT: i32 = 9;
/// The least light an animal accepts on ground that is not a grass block (its walk target value is then the light's
/// brightness less a half, and must not be negative).
pub const MIN_LIGHT_OFF_GRASS: i32 = 12;
/// The most packs drawn for one chunk: the draws end long before it at any probability under one.
pub const MAX_PACKS: usize = 64;

/// One creature entry of a biome.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Entry {
    pub weight: u32,
    pub min: u32,
    pub max: u32,
    /// A constant count: sampling it draws nothing.
    pub constant: bool,
    /// The hitbox of the kind.
    pub width: f32,
    pub height: f32,
}

/// One animal to spawn: the index of its entry, the feet and the yaw in degrees (0 to 360).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placed {
    pub entry: usize,
    pub at: Vec3,
    pub yaw: f32,
}

/// The hitbox of a vanilla creature by its id; the cow's for a kind not listed.
pub fn size(kind: &str) -> (f32, f32) {
    match kind {
        "minecraft:pig" => (0.9, 0.9),
        "minecraft:sheep" | "minecraft:goat" => (0.9, 1.3),
        "minecraft:chicken" => (0.4, 0.7),
        "minecraft:wolf" => (0.6, 0.85),
        "minecraft:fox" => (0.6, 0.7),
        "minecraft:rabbit" => (0.49, 0.6),
        "minecraft:frog" => (0.5, 0.5),
        "minecraft:horse" => (1.3964844, 1.6),
        "minecraft:donkey" => (1.3964844, 1.5),
        "minecraft:llama" => (0.9, 1.87),
        _ => (0.9, 1.4),
    }
}

/// The block tag of the ground a vanilla creature spawns on, by its id; the farm animals' for a kind not listed.
pub fn ground_tag(kind: &str) -> &'static str {
    match kind {
        "minecraft:wolf" => "minecraft:wolves_spawnable_on",
        "minecraft:fox" => "minecraft:foxes_spawnable_on",
        "minecraft:rabbit" => "minecraft:rabbits_spawnable_on",
        "minecraft:frog" => "minecraft:frogs_spawnable_on",
        "minecraft:goat" => "minecraft:goats_spawnable_on",
        "minecraft:parrot" => "minecraft:parrots_spawnable_on",
        "minecraft:armadillo" => "minecraft:armadillo_spawnable_on",
        "minecraft:mooshroom" => "minecraft:mooshrooms_spawnable_on",
        _ => "minecraft:animals_spawnable_on",
    }
}

/// The random of a chunk's packs: the legacy source with the decoration seed of the chunk.
pub fn pack_random(seed: i64, chunk: [i32; 2]) -> JavaRandom {
    let mut r = JavaRandom::new(seed);
    let x_scale = r.next_long() | 1;
    let z_scale = r.next_long() | 1;
    let (x, z) = ((chunk[0] * 16) as i64, (chunk[1] * 16) as i64);
    JavaRandom::new(x.wrapping_mul(x_scale).wrapping_add(z.wrapping_mul(z_scale)) ^ seed)
}

/// Whether the chunk draws a pack at all: the first draw of [`chunk_packs`], for sorting out the chunks without
/// one before the level is read.
pub fn drawn(seed: i64, chunk: [i32; 2], probability: f32) -> bool {
    pack_random(seed, chunk).next_float() < probability
}

/// A block a mob stands in rather than on: no collision up to its full height (air, a plant, a snow layer, water).
fn walked_through(b: &Block) -> bool {
    b.collision_top.is_none_or(|top| top < 1.0)
}

/// A block a mob may spawn in: no fluid and no full collision.
fn empty_for_spawn(b: &Block) -> bool {
    !b.has_fluid() && walked_through(b)
}

/// The feet height of an animal on a column, or `None` where there is no standing ground: the heightmap's free
/// block (one lower when the block under it is walked through), over a block with a sturdy top, with two blocks
/// free of fluid and of full blocks.
pub fn standing(w: &dyn FaunaWorld, x: i32, z: i32) -> Option<i32> {
    if !w.loaded(x, z) {
        return None;
    }
    let mut y = w.ground_y(x, z);
    if walked_through(&w.block(x, y - 1, z)) {
        y -= 1;
    }
    let below = w.block(x, y - 1, z);
    (below.sturdy_top && empty_for_spawn(&w.block(x, y, z)) && empty_for_spawn(&w.block(x, y + 1, z))).then_some(y)
}

/// The packs of one new chunk. `ground(entry, pos)` says whether the block at `pos` is ground the entry's kind
/// spawns on (its block tag).
pub fn chunk_packs(
    w: &dyn FaunaWorld,
    seed: i64,
    chunk: [i32; 2],
    probability: f32,
    entries: &[Entry],
    ground: &dyn Fn(usize, [i32; 3]) -> bool,
) -> Vec<Placed> {
    let mut out = Vec::new();
    let total: i64 = entries.iter().map(|e| e.weight as i64).sum();
    if total <= 0 || total > i32::MAX as i64 {
        return out;
    }
    let mut r = pack_random(seed, chunk);
    let (xo, zo) = (chunk[0] * 16, chunk[1] * 16);
    let inside = |x: i32, z: i32| x >= xo && x < xo + 16 && z >= zo && z < zo + 16;
    let mut packs = 0;
    while packs < MAX_PACKS && r.next_float() < probability {
        packs += 1;
        let mut pick = r.next_int(total as i32) as i64;
        let Some(index) = entries.iter().position(|e| {
            pick -= e.weight as i64;
            pick < 0
        }) else {
            continue;
        };
        let e = entries[index];
        let count = if e.constant || e.max <= e.min { e.min } else { e.min + r.next_int((e.max - e.min + 1) as i32) as u32 };
        let (start_x, start_z) = (xo + r.next_int(16), zo + r.next_int(16));
        let (mut x, mut z) = (start_x, start_z);
        for _ in 0..count {
            for _ in 0..4 {
                if let Some(y) = standing(w, x, z) {
                    let width = e.width as f64;
                    let fx = (x as f64).clamp(xo as f64 + width, xo as f64 + 16.0 - width);
                    let fz = (z as f64).clamp(zo as f64 + width, zo as f64 + 16.0 - width);
                    let feet = Vec3::new(fx, y as f64, fz);
                    if !fits(w, index, &e, feet, ground) {
                        break;
                    }
                    out.push(Placed { entry: index, at: feet, yaw: r.next_float() * 360.0 });
                    // The member is placed; the game still moves the column once for the next one.
                    step(&mut r, &mut x, &mut z, start_x, start_z, &inside);
                    break;
                }
                step(&mut r, &mut x, &mut z, start_x, start_z, &inside);
            }
        }
    }
    out
}

/// The move of a pack's column after a try: up to four blocks along both axes, drawn again from the pack's first
/// column while it leaves the chunk.
fn step(r: &mut JavaRandom, x: &mut i32, z: &mut i32, start_x: i32, start_z: i32, inside: &dyn Fn(i32, i32) -> bool) {
    *x += r.next_int(5) - r.next_int(5);
    *z += r.next_int(5) - r.next_int(5);
    while !inside(*x, *z) {
        *x = start_x + r.next_int(5) - r.next_int(5);
        *z = start_z + r.next_int(5) - r.next_int(5);
    }
}

/// Room, ground and light for the animal at its feet.
fn fits(w: &dyn FaunaWorld, index: usize, e: &Entry, feet: Vec3, ground: &dyn Fn(usize, [i32; 3]) -> bool) -> bool {
    let b = Aabb::at_feet(feet, e.width, e.height);
    if w.box_blocked(&b, false) || w.box_has_fluid(&b) {
        return false;
    }
    let (bx, by, bz) = (feet.x.floor() as i32, feet.y.floor() as i32, feet.z.floor() as i32);
    if !ground(index, [bx, by - 1, bz]) {
        return false;
    }
    let light = w.raw_brightness(bx, by, bz);
    light >= MIN_LIGHT && (w.block(bx, by - 1, bz).kind == BlockKind::GrassBlock || light >= MIN_LIGHT_OFF_GRASS)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pf_core::habitat::HabitatBiome;
    use super::super::world::Fluid;

    /// Flat ground at y 64 with daylight `light`: grass, or water in the columns of `water`, or podzol in the
    /// columns of `podzol`; a snow layer lies on the columns of `snow`.
    struct Land {
        light: i32,
        water: fn(i32, i32) -> bool,
        podzol: fn(i32, i32) -> bool,
        snow: fn(i32, i32) -> bool,
        loaded: fn(i32, i32) -> bool,
    }

    impl Land {
        fn grass() -> Land {
            Land { light: 15, water: |_, _| false, podzol: |_, _| false, snow: |_, _| false, loaded: |_, _| true }
        }
    }

    const SOLID: Block = Block { kind: BlockKind::Other, collision_top: Some(1.0), sturdy_top: true, replaceable: false, ..Block::AIR };

    impl FaunaWorld for Land {
        fn loaded(&self, x: i32, z: i32) -> bool {
            (self.loaded)(x, z)
        }
        fn ground_y(&self, x: i32, z: i32) -> i32 {
            if (self.snow)(x, z) { 66 } else { 65 }
        }
        fn canopy_y(&self, x: i32, z: i32) -> i32 {
            self.ground_y(x, z)
        }
        fn biome(&self, _: i32, _: i32, _: i32) -> Option<HabitatBiome> {
            None
        }
        fn block(&self, x: i32, y: i32, z: i32) -> Block {
            if y == 65 && (self.snow)(x, z) {
                Block { kind: BlockKind::SnowLayer, collision_top: None, replaceable: true, ..Block::AIR }
            } else if y > 64 {
                Block::AIR
            } else if (self.water)(x, z) && y == 64 {
                Block { fluid: Fluid::Water, ..Block::AIR }
            } else if y == 64 && !(self.podzol)(x, z) {
                Block { kind: BlockKind::GrassBlock, ..SOLID }
            } else {
                SOLID
            }
        }
        fn raw_brightness(&self, _: i32, _: i32, _: i32) -> i32 {
            self.light
        }
        fn box_has_fluid(&self, b: &Aabb) -> bool {
            b.min.y < 65.0 && (self.water)(b.min.x.floor() as i32, b.min.z.floor() as i32)
        }
        fn box_blocked(&self, b: &Aabb, _: bool) -> bool {
            b.min.y < 65.0
        }
    }

    const FOX: Entry = Entry { weight: 8, min: 2, max: 4, constant: false, width: 0.6, height: 0.7 };
    const WOLF: Entry = Entry { weight: 5, min: 4, max: 4, constant: true, width: 0.6, height: 0.85 };

    fn all(w: &Land, probability: f32, entries: &[Entry], chunks: i32) -> Vec<(i32, i32, Vec<Placed>)> {
        let mut out = Vec::new();
        for cx in 0..chunks {
            for cz in 0..chunks {
                out.push((cx, cz, chunk_packs(w, 42, [cx, cz], probability, entries, &|_, _| true)));
            }
        }
        out
    }

    #[test]
    fn about_one_chunk_in_ten_gets_a_pack_and_every_animal_stands_in_its_chunk() {
        let w = Land::grass();
        let runs = all(&w, CREATURE_PROBABILITY, &[WOLF, FOX], 40);
        let with = runs.iter().filter(|(_, _, placed)| !placed.is_empty()).count();
        assert!((100..=230).contains(&with), "{with} of 1600 chunks have a pack");
        let mut kinds = [0; 2];
        for (cx, cz, placed) in &runs {
            for p in placed {
                kinds[p.entry] += 1;
                let width = [WOLF, FOX][p.entry].width as f64;
                assert!(p.at.x >= (cx * 16) as f64 + width && p.at.x <= (cx * 16 + 16) as f64 - width, "{p:?}");
                assert!(p.at.z >= (cz * 16) as f64 + width && p.at.z <= (cz * 16 + 16) as f64 - width, "{p:?}");
                assert_eq!(p.at.y, 65.0);
                assert!((0.0..360.0).contains(&p.yaw));
            }
        }
        // The weights 5 and 8, with four wolves a pack and two to four foxes.
        assert!(kinds[0] > 0 && kinds[1] > kinds[0] / 2, "{kinds:?}");
    }

    #[test]
    fn a_chunk_that_draws_no_pack_is_known_without_the_level() {
        let w = Land::grass();
        for (cx, cz, placed) in all(&w, CREATURE_PROBABILITY, &[WOLF, FOX], 20) {
            assert_eq!(drawn(42, [cx, cz], CREATURE_PROBABILITY), !placed.is_empty(), "{cx} {cz}");
        }
    }

    #[test]
    fn the_same_chunk_gets_the_same_packs() {
        let w = Land::grass();
        let chunk = (0..400).map(|i| [i % 20, i / 20]).find(|&c| !chunk_packs(&w, 7, c, 0.5, &[FOX], &|_, _| true).is_empty()).unwrap();
        let a = chunk_packs(&w, 7, chunk, 0.5, &[FOX], &|_, _| true);
        assert_eq!(a, chunk_packs(&w, 7, chunk, 0.5, &[FOX], &|_, _| true));
        assert_ne!(a, chunk_packs(&w, 8, chunk, 0.5, &[FOX], &|_, _| true));
    }

    #[test]
    fn a_pack_keeps_to_its_count() {
        let w = Land::grass();
        for (_, _, placed) in all(&w, 0.5, &[WOLF], 12) {
            // Every pack of wolves is four on open grass; a chunk may draw several packs.
            assert_eq!(placed.len() % 4, 0, "{placed:?}");
        }
    }

    #[test]
    fn nothing_spawns_on_water_in_the_dark_on_the_wrong_ground_or_outside_the_loaded_chunks() {
        let entries = [WOLF, FOX];
        let count = |w: &Land, ground: &dyn Fn(usize, [i32; 3]) -> bool| -> usize {
            (0..100).map(|i| chunk_packs(w, 3, [i % 10, i / 10], 0.5, &entries, ground).len()).sum()
        };
        assert!(count(&Land::grass(), &|_, _| true) > 50);
        assert_eq!(count(&Land { water: |_, _| true, ..Land::grass() }, &|_, _| true), 0);
        assert_eq!(count(&Land { light: 8, ..Land::grass() }, &|_, _| true), 0);
        assert_eq!(count(&Land { loaded: |_, _| false, ..Land::grass() }, &|_, _| true), 0);
        assert_eq!(count(&Land::grass(), &|_, _| false), 0);
        // Only the foxes' ground: no wolf.
        let foxes: usize = (0..100)
            .map(|i| chunk_packs(&Land::grass(), 3, [i % 10, i / 10], 0.5, &entries, &|entry, _| entry == 1).iter().filter(|p| p.entry == 0).count())
            .sum();
        assert_eq!(foxes, 0);
    }

    #[test]
    fn ground_that_is_not_grass_needs_more_light() {
        let count = |w: &Land| -> usize { (0..100).map(|i| chunk_packs(w, 3, [i % 10, i / 10], 0.5, &[FOX], &|_, _| true).len()).sum() };
        assert_eq!(count(&Land { light: 11, podzol: |_, _| true, ..Land::grass() }), 0);
        assert!(count(&Land { light: 12, podzol: |_, _| true, ..Land::grass() }) > 0);
        assert!(count(&Land { light: 11, ..Land::grass() }) > 0);
    }

    #[test]
    fn an_animal_stands_in_a_snow_layer_on_the_ground_under_it() {
        let w = Land { snow: |_, _| true, ..Land::grass() };
        assert_eq!(standing(&w, 3, 3), Some(65));
        let asked = std::cell::RefCell::new(Vec::new());
        let placed: usize = (0..100)
            .map(|i| {
                chunk_packs(&w, 3, [i % 10, i / 10], 0.5, &[FOX], &|_, pos| {
                    asked.borrow_mut().push(pos[1]);
                    true
                })
                .len()
            })
            .sum();
        assert!(placed > 0);
        assert!(asked.borrow().iter().all(|&y| y == 64));
    }

    #[test]
    fn the_sizes_and_tags_of_the_kinds_the_biomes_of_the_mod_list() {
        assert_eq!(size("minecraft:fox"), (0.6, 0.7));
        assert_eq!(size("minecraft:cow"), (0.9, 1.4));
        assert_eq!(ground_tag("minecraft:wolf"), "minecraft:wolves_spawnable_on");
        assert_eq!(ground_tag("minecraft:sheep"), "minecraft:animals_spawnable_on");
    }

    #[test]
    fn the_pack_random_is_the_decoration_seed_of_the_chunk() {
        // `setDecorationSeed(1, 16, 32)` on the legacy source: two longs of `new Random(1)`, made odd.
        let mut first = JavaRandom::new(1);
        let (a, b) = (first.next_long() | 1, first.next_long() | 1);
        let mut expected = JavaRandom::new(16i64.wrapping_mul(a).wrapping_add(32i64.wrapping_mul(b)) ^ 1);
        let mut r = pack_random(1, [1, 2]);
        assert_eq!(r.next_long(), expected.next_long());
        // The first long of `new Random(1)` (java.util.Random).
        assert_eq!(JavaRandom::new(1).next_long(), -4964420948893066024);
    }
}
