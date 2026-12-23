//! The planting of the mod's stands in a vanilla world that holds the mod's biome region ([`super::regions`]): what
//! [`super::vanilla_forests`] needs from such a world, as plain values.
//!
//! The chunks of such a world are vanilla's: the terrain, the carvers, the structures and the features of the
//! vanilla biomes. The habitat biomes of the region carry no trees, so the mod plants a chunk after the game has
//! generated it, from two reads: the generator's column before its features (height, top block, water, biome) and
//! the height of the chunk as it stands. Where the two differ, something was placed or dug after the terrain (a
//! structure piece, a vanilla tree of a neighbouring biome, a lake, a carver), and the column takes nothing.
//!
//! Against the world type "Default + Polish Forests" every vanilla biome stays vanilla's here: only the habitat
//! biomes of the region are forests of the mod (the game places the vanilla features of every biome, and nothing
//! can switch them off). The open land takes no copses of the mod either: a plain of the region is the same biome
//! as a plain of vanilla's own areas or of a world without the region, and nothing tells them apart.

use super::vanilla_forests::{self as vf, Column, Foreign};
use std::sync::OnceLock;

/// Blocks around a chunk within which the forest asks the surface sampler while the chunk is decorated. The share
/// field of the forest blend with its kernel reaches 46 blocks (`pf_core::stand::forest_blend` at the gameplay
/// scale); the stand map reaches farther: the decoration reads the stand of columns up to 32 blocks from the chunk
/// (`crown_territories::SEARCH`), and a column reads the profile at the centre of each canopy gap within a gap cell
/// of 64 blocks. The stand sites, hundreds of blocks away, are not asked while every stand profile has the same
/// stands. The unit test below measures the columns asked.
pub const SAMPLER_MARGIN: i32 = 96;

/// The quart cell (4 blocks wide) of a block coordinate: the lattice of the forest blend at the gameplay scale.
pub fn cell(block: i32) -> i32 {
    block >> 2
}

/// The column of a cell the sampler is asked at: the lattice point of the forest blend.
pub fn cell_center(cell: i32) -> i32 {
    cell.wrapping_mul(4).wrapping_add(2)
}

/// The cells the sampler may be asked while chunk (chunk_x, chunk_z) is decorated: lowest and highest cell on x,
/// then on z, inclusive.
pub fn sampler_cells(chunk_x: i32, chunk_z: i32) -> [i32; 4] {
    let (x0, z0) = (chunk_x.wrapping_shl(4), chunk_z.wrapping_shl(4));
    [cell(x0 - SAMPLER_MARGIN), cell(x0 + 15 + SAMPLER_MARGIN), cell(z0 - SAMPLER_MARGIN), cell(z0 + 15 + SAMPLER_MARGIN)]
}

/// The cells that tell whether a chunk needs planting: its own sixteen and the ring of one around them (the biome
/// of a column is the vanilla zoom's pick among the cells next to it). Lowest and highest on x, then on z.
pub fn sorting_cells(chunk_x: i32, chunk_z: i32) -> [i32; 4] {
    let (qx, qz) = (chunk_x.wrapping_shl(2), chunk_z.wrapping_shl(2));
    [qx - 1, qx + 4, qz - 1, qz + 4]
}

/// The habitat code of a column of the biome `name`: a habitat biome of the region has its canonical code, any
/// other biome the foreign code of its kind (the vanilla forests too: their trees are vanilla's here).
pub fn biome_code(name: &str, river: bool, ocean: bool, beach: bool) -> i32 {
    match name.split_once(':') {
        Some(("polishforests", _)) => vf::biome_code(name, river, ocean, beach),
        Some((_, path)) => vf::foreign_code(vf::foreign(path, river, ocean, beach)),
        None => vf::foreign_code(vf::foreign(name, river, ocean, beach)),
    }
}

/// Whether a biome takes the mod's trees at all: a forest of the region.
pub fn planted(code: i32) -> bool {
    vf::forest(code)
}

/// The block tag of the ground the vanilla vegetation grows on.
pub const SUBSTRATE: &str = "minecraft:substrate_overworld";
/// The tags that stand in for [`SUBSTRATE`] in a game without it, and the blocks beside them.
pub const SUBSTRATE_TAGS: [&str; 2] = ["minecraft:dirt", "minecraft:grass_blocks"];
pub const SUBSTRATE_BLOCKS: [&str; 2] = ["minecraft:mud", "minecraft:moss_block"];
pub const SAND: &str = "minecraft:sand";
pub const GRAVEL: &str = "minecraft:gravel";

/// Whether a block carries vegetation (Java `VanillaForestWorld.soil`): `#minecraft:substrate_overworld`,
/// `#minecraft:sand` or gravel. `in_tag` answers for this block; `substrate_known` is false in a game whose tags
/// have no [`SUBSTRATE`], where `#minecraft:dirt`, `#minecraft:grass_blocks`, mud and moss stand in for it.
pub fn soil(block: &str, substrate_known: bool, in_tag: impl Fn(&str) -> bool) -> bool {
    let substrate = if substrate_known {
        in_tag(SUBSTRATE)
    } else {
        SUBSTRATE_TAGS.iter().any(|tag| in_tag(tag)) || SUBSTRATE_BLOCKS.contains(&block)
    };
    substrate || in_tag(SAND) || block == GRAVEL
}

/// A column as the generator makes it before its features.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Generated<'a> {
    /// One above the top solid block.
    pub height: i32,
    /// The name of the top solid block.
    pub block: &'a str,
    /// One above the top fluid block over it, if any.
    pub water: Option<i32>,
    /// The habitat code of its biome ([`biome_code`]).
    pub code: i32,
    /// Whether the top block carries vegetation ([`soil`]).
    pub soil: bool,
}

impl Generated<'_> {
    /// The height of the column in the loaded chunk while nothing was placed on it or dug from it: one above its
    /// highest block that blocks motion or holds a fluid, leaves not counted (so a crown that hangs over the
    /// column, a neighbour chunk's planted tree for one, does not count as placed here).
    pub fn untouched_height(&self) -> i32 {
        self.water.map_or(self.height, |water| water.max(self.height))
    }
}

/// The habitat column of a generated column. `loaded_height` is the height of the column in the loaded chunk by
/// the same count as [`Generated::untouched_height`]; where it differs (or the chunk gives none), the column has no
/// soil, so nothing grows through a house, under a vanilla trunk or over a cave mouth. A column the generator gives
/// nothing for (the void) is foreign land without soil at the bottom of the level.
pub fn column(generated: Option<&Generated<'_>>, loaded_height: Option<i32>, min_y: i32) -> (Column, bool) {
    let Some(g) = generated else {
        let top = loaded_height.unwrap_or(min_y) - 1;
        let column = Column {
            top,
            surface: top,
            surface_water: false,
            code: vf::foreign_code(Foreign::Land),
            open: None,
            soil: false,
            snow_block: false,
        };
        return (column, false);
    };
    let untouched = loaded_height == Some(g.untouched_height());
    let top = g.height - 1;
    let surface = g.water.map_or(top, |water| (water - 1).max(top));
    let column = Column {
        top,
        surface,
        surface_water: surface > top,
        code: g.code,
        open: None,
        soil: untouched && g.soil,
        snow_block: untouched && g.block == "minecraft:snow_block",
    };
    (column, untouched)
}

// ------------------------------------------------------------------------------------------ the vanilla temperature

/// `java.util.Random` (vanilla `LegacyRandomSource`): the generator of the vanilla temperature noise.
struct LegacyRandom(i64);

impl LegacyRandom {
    const MASK: i64 = (1 << 48) - 1;

    fn new(seed: i64) -> Self {
        LegacyRandom((seed ^ 0x5_DEEC_E66D) & Self::MASK)
    }

    fn next(&mut self, bits: u32) -> i32 {
        self.0 = self.0.wrapping_mul(0x5_DEEC_E66D).wrapping_add(0xB) & Self::MASK;
        (self.0 >> (48 - bits)) as i32
    }

    fn next_double(&mut self) -> f64 {
        let high = self.next(26) as i64;
        let low = self.next(27) as i64;
        ((high << 27) + low) as f64 * 1.110_223e-16_f32 as f64
    }

    fn next_int(&mut self, bound: i32) -> i32 {
        if bound & (bound - 1) == 0 {
            return ((bound as i64 * self.next(31) as i64) >> 31) as i32;
        }
        loop {
            let i = self.next(31);
            let j = i % bound;
            if i.wrapping_sub(j).wrapping_add(bound - 1) >= 0 {
                return j;
            }
        }
    }
}

/// Vanilla `SimplexNoise` in two dimensions.
struct Simplex {
    p: [u8; 256],
}

const GRADIENTS: [[i32; 2]; 12] =
    [[1, 1], [-1, 1], [1, -1], [-1, -1], [1, 0], [-1, 0], [1, 0], [-1, 0], [0, 1], [0, -1], [0, 1], [0, -1]];

impl Simplex {
    fn new(random: &mut LegacyRandom) -> Self {
        // The three offsets of the noise come first; the two dimensional value does not read them.
        for _ in 0..3 {
            random.next_double();
        }
        let mut p = [0u8; 256];
        for (i, v) in p.iter_mut().enumerate() {
            *v = i as u8;
        }
        for i in 0..256 {
            let j = random.next_int(256 - i as i32) as usize;
            p.swap(i, i + j);
        }
        Simplex { p }
    }

    fn p(&self, index: i32) -> i32 {
        self.p[(index & 255) as usize] as i32
    }

    fn corner(gradient: i32, x: f64, y: f64) -> f64 {
        let d = 0.5 - x * x - y * y;
        if d < 0.0 {
            return 0.0;
        }
        let g = GRADIENTS[gradient as usize];
        let d = d * d;
        d * d * (g[0] as f64 * x + g[1] as f64 * y)
    }

    fn value(&self, x: f64, y: f64) -> f64 {
        let sqrt3 = 3.0f64.sqrt();
        let (skew, unskew) = (0.5 * (sqrt3 - 1.0), (3.0 - sqrt3) / 6.0);
        let floor = |v: f64| {
            let i = v as i32;
            if v < i as f64 { i - 1 } else { i }
        };
        let s = (x + y) * skew;
        let (i, j) = (floor(x + s), floor(y + s));
        let t = (i + j) as f64 * unskew;
        let (x0, y0) = (x - (i as f64 - t), y - (j as f64 - t));
        let (di, dj) = if x0 > y0 { (1, 0) } else { (0, 1) };
        let (x1, y1) = (x0 - di as f64 + unskew, y0 - dj as f64 + unskew);
        let (x2, y2) = (x0 - 1.0 + 2.0 * unskew, y0 - 1.0 + 2.0 * unskew);
        let (a, b) = (i & 255, j & 255);
        let g0 = self.p(a + self.p(b)) % 12;
        let g1 = self.p(a + di + self.p(b + dj)) % 12;
        let g2 = self.p(a + 1 + self.p(b + 1)) % 12;
        70.0 * (Self::corner(g0, x0, y0) + Self::corner(g1, x1, y1) + Self::corner(g2, x2, y2))
    }
}

/// Vanilla `Biome.TEMPERATURE_NOISE`: one simplex octave of the legacy random with seed 1234.
fn temperature_noise() -> &'static Simplex {
    static NOISE: OnceLock<Simplex> = OnceLock::new();
    NOISE.get_or_init(|| Simplex::new(&mut LegacyRandom::new(1234)))
}

/// The temperature of a biome with base temperature `base` at a block (vanilla
/// `Biome.getHeightAdjustedTemperature` of a biome without a temperature modifier): the base up to 17 blocks over
/// the sea, colder by 0.00125 a block above, the height shifted by up to 8 blocks by the temperature noise.
pub fn vanilla_temperature(base: f32, pos: [i32; 3], sea_level: i32) -> f32 {
    let level = sea_level + 17;
    if pos[1] <= level {
        return base;
    }
    let noise = (temperature_noise().value((pos[0] as f32 / 8.0) as f64, (pos[2] as f32 / 8.0) as f64) * 8.0) as f32;
    base - (noise + pos[1] as f32 - level as f32) * 0.05 / 40.0
}

#[cfg(test)]
mod tests {
    use super::super::blocks::BlockKey;
    use super::super::decoration::MapWorld;
    use super::super::vanilla_forests::{VanillaChunk, VanillaForestWorld};
    use super::*;
    use pf_core::habitat::HabitatBiome;
    use std::sync::{Arc, Mutex};

    const TOP: i32 = 70;

    fn generated(block: &str, water: Option<i32>, code: i32, soil: bool) -> Generated<'_> {
        Generated { height: TOP + 1, block, water, code, soil }
    }

    #[test]
    fn the_region_plants_its_habitats_only() {
        let land = vf::foreign_code(Foreign::Land);
        for biome in super::super::regions::habitats() {
            let name = super::super::biomes::own_id(biome);
            let code = biome_code(&name, false, false, false);
            assert_eq!(Some(code), vf::code(biome), "{name}");
            assert!(planted(code), "{name}");
        }
        // The vanilla biomes keep what vanilla gave them, the forests and the open land alike: foreign land.
        for name in ["minecraft:forest", "minecraft:taiga", "minecraft:swamp", "minecraft:plains", "minecraft:meadow", "minecraft:grove"] {
            assert_eq!(biome_code(name, false, false, false), land, "{name}");
            assert!(!planted(land), "{name}");
        }
        assert_eq!(biome_code("minecraft:river", false, false, false), vf::foreign_code(Foreign::River));
        assert_eq!(biome_code("minecraft:plains", false, true, false), vf::foreign_code(Foreign::Sea));
        assert_eq!(biome_code("othermod:beach_dunes", false, false, false), vf::foreign_code(Foreign::Beach));
    }

    #[test]
    fn soil_is_the_vegetation_ground_sand_and_gravel() {
        let tags = |members: &'static [&'static str]| move |tag: &str| members.iter().any(|member| *member == tag);
        assert!(soil("minecraft:grass_block", true, tags(&[SUBSTRATE, "minecraft:dirt"])));
        assert!(soil("minecraft:sand", true, tags(&[SAND])));
        assert!(soil("minecraft:gravel", true, tags(&[])));
        assert!(!soil("minecraft:stone", true, tags(&["minecraft:base_stone_overworld"])));
        // A block of `#dirt` outside the substrate tag is no soil while the game has that tag.
        assert!(!soil("minecraft:dirt_path", true, tags(&["minecraft:dirt"])));
        // Without the substrate tag its older parts stand in.
        assert!(soil("minecraft:podzol", false, tags(&["minecraft:dirt"])));
        assert!(soil("minecraft:grass_block", false, tags(&["minecraft:grass_blocks"])));
        assert!(soil("minecraft:mud", false, tags(&[])));
        assert!(soil("minecraft:moss_block", false, tags(&[])));
        assert!(!soil("minecraft:stone", false, tags(&[])));
    }

    #[test]
    fn a_generated_column_becomes_a_habitat_column() {
        let code = vf::code(HabitatBiome::MIXED_FOREST).unwrap();
        // Dry ground as the generator left it.
        let grass = generated("minecraft:grass_block", None, code, true);
        let (c, untouched) = column(Some(&grass), Some(TOP + 1), -64);
        assert!(untouched);
        assert_eq!(c, Column { top: TOP, surface: TOP, surface_water: false, code, open: None, soil: true, snow_block: false });
        // Rock carries nothing.
        let stone = generated("minecraft:stone", None, code, false);
        assert!(!column(Some(&stone), Some(TOP + 1), -64).0.soil);
        // Water over the ground: the surface is the top water block, and the loaded height counts the water.
        let pond = generated("minecraft:dirt", Some(TOP + 4), code, true);
        assert_eq!(pond.untouched_height(), TOP + 4);
        let (c, untouched) = column(Some(&pond), Some(TOP + 4), -64);
        assert!(untouched && c.soil && c.surface_water);
        assert_eq!((c.top, c.surface), (TOP, TOP + 3));
        // A snow block on the ground.
        let snow = generated("minecraft:snow_block", None, code, false);
        let (c, _) = column(Some(&snow), Some(TOP + 1), -64);
        assert!(c.snow_block && !c.soil);
    }

    #[test]
    fn a_column_something_was_placed_on_or_dug_from_has_no_soil() {
        let code = vf::code(HabitatBiome::OAK_HORNBEAM_FOREST).unwrap();
        let grass = generated("minecraft:grass_block", None, code, true);
        // A house, a trunk: higher than the generator's ground.
        let (c, untouched) = column(Some(&grass), Some(TOP + 6), -64);
        assert!(!untouched && !c.soil);
        assert_eq!((c.top, c.code), (TOP, code), "the ground and the habitat stay the generator's");
        // A cave mouth, a lake: lower.
        assert!(!column(Some(&grass), Some(TOP - 3), -64).0.soil);
        // A chunk that is not loaded gives no height.
        assert!(!column(Some(&grass), None, -64).0.soil);
        // Water the terrain did not have (a lake feature's) and a lily pad on the generator's water.
        assert!(!column(Some(&grass), Some(TOP + 2), -64).0.soil);
        let pond = generated("minecraft:dirt", Some(TOP + 4), code, true);
        assert!(!column(Some(&pond), Some(TOP + 5), -64).0.soil);
        // Its habitats: the column is blocked, its neighbours are not.
        let mut columns = vec![column(Some(&grass), Some(TOP + 1), -64).0; 256];
        columns[5 << 4 | 5] = column(Some(&grass), Some(TOP + 6), -64).0;
        let h = vf::chunk_habitats(0, 0, &columns, &pf_core::noise::Noise::new(1), None);
        assert!(h.blocked(5 << 4 | 5));
        assert!(!h.blocked(5 << 4 | 6));
    }

    #[test]
    fn the_void_is_foreign_land_without_soil() {
        let (c, untouched) = column(None, Some(-64), -64);
        assert!(!untouched && !c.soil);
        assert_eq!((c.top, c.code, c.open), (-65, vf::foreign_code(Foreign::Land), None));
        assert_eq!(column(None, None, 0).0.top, -1);
    }

    #[test]
    fn the_cells_cover_the_chunk_and_its_margin() {
        assert_eq!((cell(-1), cell(0), cell(3), cell(4)), (-1, 0, 0, 1));
        assert_eq!((cell_center(0), cell_center(-1)), (2, -2));
        assert_eq!(sorting_cells(0, 0), [-1, 4, -1, 4]);
        assert_eq!(sorting_cells(-1, 2), [-5, 0, 7, 12]);
        let [x0, x1, z0, z1] = sampler_cells(3, -2);
        assert_eq!((x0, x1), (cell(48 - SAMPLER_MARGIN), cell(63 + SAMPLER_MARGIN)));
        assert_eq!((z0, z1), (cell(-32 - SAMPLER_MARGIN), cell(-17 + SAMPLER_MARGIN)));
    }

    /// A world of flat ground whose biome at a column is `code_at`, the chunks
    /// around (chunk_x, chunk_z) kept and laid out in a map world; the sampler records the columns it is asked at.
    fn recorded(
        seed: i64,
        chunk_x: i32,
        chunk_z: i32,
        code_at: fn(i32, i32) -> i32,
    ) -> (VanillaForestWorld, MapWorld, Arc<Mutex<Vec<(i32, i32)>>>) {
        let asked = Arc::new(Mutex::new(Vec::new()));
        let record = asked.clone();
        let sampler = move |x: i32, z: i32| {
            record.lock().unwrap().push((x, z));
            code_at(x, z)
        };
        let world = VanillaForestWorld::new(seed, 63, Arc::new(sampler), Box::new(|base, _| base));
        let mut w = MapWorld { seed, min_y: -64, max_y: 160, ..MapWorld::default() };
        for cx in chunk_x - 1..=chunk_x + 1 {
            for cz in chunk_z - 1..=chunk_z + 1 {
                let mut columns = Vec::with_capacity(256);
                for i in 0..256 {
                    let (x, z) = (cx * 16 + (i >> 4), cz * 16 + (i & 15));
                    let g = generated("minecraft:grass_block", None, code_at(x, z), true);
                    columns.push(column(Some(&g), Some(TOP + 1), -64).0);
                    w.blocks.insert([x, TOP, z], BlockKey::of("minecraft:grass_block"));
                    for y in TOP - 3..TOP {
                        w.blocks.insert([x, y, z], BlockKey::of("minecraft:dirt"));
                    }
                }
                let h = vf::chunk_habitats(cx, cz, &columns, world.copses(), None);
                world.keep(VanillaChunk { habitats: Arc::new(h), bases: [0.7; 256] });
            }
        }
        (world, w, asked)
    }

    /// Forests of the region in patches some forty blocks wide, with other land between them: borders of every
    /// kind cross the chunks.
    fn patches(x: i32, z: i32) -> i32 {
        let habitats = super::super::regions::habitats();
        let patch = (x.div_euclid(40) * 7 + z.div_euclid(40) * 13).rem_euclid(habitats.len() as i32 + 2) as usize;
        match habitats.get(patch) {
            Some(biome) => vf::code(*biome).unwrap(),
            None => vf::foreign_code(Foreign::Land),
        }
    }

    fn mixed_forest(_: i32, _: i32) -> i32 {
        vf::code(HabitatBiome::MIXED_FOREST).unwrap()
    }

    #[test]
    fn the_sampler_is_asked_inside_the_margin_of_the_decorated_chunk() {
        let mut farthest = 0;
        let mut trees = 0;
        for n in 0..48i64 {
            let (chunk_x, chunk_z) = ((n * 37 % 23 - 11) as i32, (n * 53 % 19 - 9) as i32);
            let code_at: fn(i32, i32) -> i32 = if n % 6 == 0 { mixed_forest } else { patches };
            // A fresh world each time: nothing of the forest is computed yet, so every column it needs is asked.
            let (world, mut w, asked) = recorded(n * 7919 - 100, chunk_x, chunk_z, code_at);
            let stats = match vf::decorate(&world, &mut w, chunk_x, chunk_z) {
                Ok(stats) => stats.expect("the forest builds"),
                Err(e) => match e {},
            };
            trees += stats.trees;
            let (x0, z0) = (chunk_x * 16, chunk_z * 16);
            let [cx0, cx1, cz0, cz1] = sampler_cells(chunk_x, chunk_z);
            let mut outside = 0;
            for &(x, z) in asked.lock().unwrap().iter() {
                // Outside the chunk by this many blocks, on either axis.
                let out = |v: i32, v0: i32| (v0 - v).max(v - (v0 + 15)).max(0);
                farthest = farthest.max(out(x, x0)).max(out(z, z0));
                assert_eq!((x, z), (cell_center(cell(x)), cell_center(cell(z))), "the sampler is asked at the centres of cells");
                if !((cx0..=cx1).contains(&cell(x)) && (cz0..=cz1).contains(&cell(z))) {
                    outside += 1;
                }
            }
            assert_eq!(
                outside, 0,
                "columns asked outside the margin while chunk {chunk_x}, {chunk_z} is decorated (farthest so far: {farthest} blocks out)"
            );
        }
        assert!(trees > 0, "the chunks were planted");
        assert!(farthest <= SAMPLER_MARGIN, "farthest column asked: {farthest} blocks out");
        // The margin is what the forest needs, not much more: a wider one only costs terrain reads.
        assert!(farthest > SAMPLER_MARGIN - 16, "farthest column asked: {farthest} blocks out");
    }

    #[test]
    fn the_vanilla_temperature_falls_above_the_snow_level() {
        // At and under 17 blocks over the sea the base, whatever the column.
        assert_eq!(vanilla_temperature(0.7, [10, 80, -30], 63), 0.7);
        assert_eq!(vanilla_temperature(-0.5, [1000, -20, 7], 63), -0.5);
        // Above it colder by 0.00125 a block, the height shifted by at most 8 blocks of noise.
        for (x, z) in [(0, 0), (100, -250), (-7333, 912), (65, 64)] {
            for y in [81, 120, 200, 319] {
                let t = vanilla_temperature(0.7, [x, y, z], 63);
                let plain = 0.7 - (y - 80) as f32 * 0.00125;
                assert!((t - plain).abs() <= 8.0 * 0.00125 + 1e-6, "{x} {y} {z}: {t} against {plain}");
            }
        }
        // The noise is a field over the columns, not a constant.
        let at = |x: i32| vanilla_temperature(0.7, [x, 200, 0], 63);
        assert!((0..400).step_by(8).any(|x| at(x) != at(0)));
        assert_eq!(at(123), at(123));
    }

    #[test]
    fn the_noise_table_is_a_permutation_drawn_from_the_legacy_random() {
        // `new java.util.Random(0).nextInt()` and `new java.util.Random(42).nextInt()`.
        assert_eq!(LegacyRandom::new(0).next(32), -1_155_484_576);
        assert_eq!(LegacyRandom::new(42).next(32), -1_170_105_035);
        let noise = temperature_noise();
        let mut seen = [false; 256];
        for &v in &noise.p {
            seen[v as usize] = true;
        }
        assert!(seen.iter().all(|&s| s));
        for i in 0..2000 {
            let v = noise.value(i as f64 * 0.173 - 90.0, i as f64 * 0.071 + 13.0);
            assert!((-1.0..=1.0).contains(&v), "{v}");
        }
    }
}
