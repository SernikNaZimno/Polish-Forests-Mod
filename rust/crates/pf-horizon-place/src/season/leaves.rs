//! The leaf blocks through the year: the falling leaf particles (Java `LeafFall`, `client.ClientLeafFall`), the phase of
//! vanilla leaves in the Polska world (`VanillaLeafPhase`) and which model a leaf block shows (`client.ClientSeasonModels`:
//! the leaves, the bare twigs of the leafless window, the rowan's fruit clusters).
//!
//! The leaves of the mod's species carry their phase (the block property `phase` 0-3) and, for oak, hornbeam and beech,
//! the property `marcescent`; vanilla leaves in the Polska world follow a species of the mod (oak and dark oak as the oak,
//! birch as the birch, spruce as the spruce, every other vanilla leaf as the hornbeam) with a phase from their column.

use super::calendar::{sub_season_of_step, SubSeason};
use super::foliage;
use super::fruit::{self, FruitLook};
use super::random::GameRandom;
use pf_core::habitat::Species;
use pf_core::jmath;
use std::sync::OnceLock;

/// Vanilla's chance of oak, birch, jungle, acacia, dark oak and mangrove leaves (`LeafFall.VANILLA`).
pub const VANILLA: f32 = 0.01;
/// The chance at the start of a species' autumn (`AUTUMN_FIRST`).
pub const AUTUMN_FIRST: f32 = 0.012;
/// The chance just before the leaf fall of a tree, the peak (`AUTUMN_PEAK`).
pub const AUTUMN_PEAK: f32 = 0.04;
/// Dry leaves of the marcescent crowns in winter (`MARCESCENT_WINTER`).
pub const MARCESCENT_WINTER: f32 = 0.0015;
/// Conifers outside the needle fall (`NEEDLES`).
pub const NEEDLES: f32 = 0.0015;
/// The Scots pine in its needle fall, EARLY_AUTUMN and MID_AUTUMN (`PINE_AUTUMN`).
pub const PINE_AUTUMN: f32 = 0.004;

/// `LeafFall.chance`: the chance of a falling leaf particle per animation tick of a species' leaf block at a color step,
/// for the phase of its tree and whether the leaf is marcescent. Broadleaf species: none in leaf until their autumn, then
/// rising from [`AUTUMN_FIRST`] to [`AUTUMN_PEAK`] at the leaf fall, the last leaves until bare, none on bare twigs, a rare
/// dry leaf of marcescent crowns; conifers: [`NEEDLES`] (the Scots pine [`PINE_AUTUMN`] in September and October).
pub fn chance(species: Species, step: i32, phase: i32, marcescent: bool) -> f32 {
    if foliage::conifer(species) {
        let sub = sub_season_of_step(step);
        return if species == Species::SCOTS_PINE && (sub == SubSeason::EARLY_AUTUMN || sub == SubSeason::MID_AUTUMN) {
            PINE_AUTUMN
        } else {
            NEEDLES
        };
    }
    let x = foliage::cyclic(foliage::position(step, phase));
    let autumn = foliage::autumn_start(species);
    let fall = foliage::leaf_fall(species);
    let bud = foliage::bud_burst(species);
    if x >= autumn && x < fall {
        let f = (x - autumn) / (fall - autumn);
        return (AUTUMN_FIRST as f64 + (AUTUMN_PEAK - AUTUMN_FIRST) as f64 * f * f) as f32;
    }
    let bare = foliage::bare(species);
    if x >= fall && x < bare {
        return jmath::max(
            MARCESCENT_WINTER as f64,
            AUTUMN_PEAK as f64 * jmath::min(1.0, 2.0 * (1.0 - (x - fall) / (bare - fall))),
        ) as f32;
    }
    let leafless = x >= fall || x < bud;
    if leafless && marcescent && foliage::marcescent(species) {
        MARCESCENT_WINTER
    } else {
        0.0
    }
}

/// A vanilla leaf block the season handles in the Polska world (`ClientLeafFall.VANILLA`, `ClientSeasonModels.VANILLA_TWIGS`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VanillaLeaves {
    Oak,
    DarkOak,
    Birch,
    Spruce,
    Jungle,
    /// Any other vanilla leaf block (acacia, mangrove, cherry, azalea, pale oak, ...).
    Other,
}

impl VanillaLeaves {
    /// The vanilla leaf block of a block id (`minecraft:oak_leaves`, ...), `None` for a block that is no vanilla leaves.
    pub fn of(name: &str) -> Option<VanillaLeaves> {
        let path = name.strip_prefix("minecraft:")?;
        Some(match path {
            "oak_leaves" => VanillaLeaves::Oak,
            "dark_oak_leaves" => VanillaLeaves::DarkOak,
            "birch_leaves" => VanillaLeaves::Birch,
            "spruce_leaves" => VanillaLeaves::Spruce,
            "jungle_leaves" => VanillaLeaves::Jungle,
            p if p.ends_with("_leaves") => VanillaLeaves::Other,
            _ => return None,
        })
    }

    /// `ClientLeafFall.vanillaSpecies`: the species whose curve the falling leaves follow (the hornbeam where the mod has
    /// none).
    pub fn fall_species(self) -> Species {
        match self {
            VanillaLeaves::Oak | VanillaLeaves::DarkOak => Species::OAK,
            VanillaLeaves::Birch => Species::BIRCH,
            VanillaLeaves::Spruce => Species::SPRUCE,
            VanillaLeaves::Jungle | VanillaLeaves::Other => Species::HORNBEAM,
        }
    }

    /// `ClientSeasonModels.VANILLA_TWIGS`: the species whose bare twigs the block shows in its leafless window (oak, dark
    /// oak, jungle and birch leaves only).
    pub fn twig_species(self) -> Option<Species> {
        match self {
            VanillaLeaves::Oak | VanillaLeaves::DarkOak => Some(Species::OAK),
            VanillaLeaves::Jungle => Some(Species::HORNBEAM),
            VanillaLeaves::Birch => Some(Species::BIRCH),
            VanillaLeaves::Spruce | VanillaLeaves::Other => None,
        }
    }
}

/// How many blocks the game animates each tick in each of its two cubes around the player, and the reach of the
/// cubes in blocks (the game's client level: the draws that give [`chance`] its meaning). On Horizon a block of a
/// mod has no animation tick, so the mod draws the blocks itself for its leaves.
pub const ANIMATED: usize = 667;
pub const ANIMATE_REACH: [i32; 2] = [16, 32];

/// One block the animation draws around `center` within `reach`: each coordinate moves by the difference of two
/// draws, so the blocks near the player are drawn more often than those at the edge.
pub fn animated_block(center: [i32; 3], reach: i32, random: &mut dyn GameRandom) -> [i32; 3] {
    center.map(|c| c + random.next_int(reach) - random.next_int(reach))
}

/// Where a falling leaf starts: anywhere under the bottom face of its leaf block.
pub fn leaf_start(pos: [i32; 3], random: &mut dyn GameRandom) -> [f64; 3] {
    let x = pos[0] as f64 + random.next_double();
    let z = pos[2] as f64 + random.next_double();
    [x, pos[1] as f64 - 0.05, z]
}

/// `ClientLeafFall.chance` for the leaves of a species of the mod (everywhere): [`chance`] of the leaf block's species,
/// phase and `marcescent` property.
pub fn species_leaf_fall(species: Species, step: i32, phase: i32, marcescent: bool) -> f32 {
    chance(species, step, phase, marcescent)
}

/// `ClientLeafFall.chance` for a vanilla leaf block: in the Polska world the chance of its species at the phase of its
/// column, scaled by the block's vanilla chance against vanilla oak (`original`, cherry petals stay ten times denser);
/// elsewhere `original`. A color step below 0 (before the first client tick) keeps `original` too.
pub fn vanilla_leaf_fall(leaves: VanillaLeaves, original: f32, step: i32, polish_world: bool, x: i32, z: i32) -> f32 {
    if step < 0 || !polish_world {
        return original;
    }
    chance(leaves.fall_species(), step, vanilla_phase(x, z), false) * (original / VANILLA)
}

/// Cell of the main octave of the vanilla leaf phase, blocks (`VanillaLeafPhase.CELL`).
pub const VANILLA_CELL: i32 = 64;
/// Cell of the fraying octave, blocks (`DETAIL_CELL`).
pub const VANILLA_DETAIL_CELL: i32 = 11;
/// Weight of the fraying octave (`DETAIL`).
pub const VANILLA_DETAIL: f64 = 0.15;

/// `VanillaLeafPhase.phase`: the phase (0-3) of a vanilla leaf block in column (x, z), the low-frequency noise cut at its
/// quartiles (patches of tens of blocks with irregular edges).
pub fn vanilla_phase(x: i32, z: i32) -> i32 {
    let q = quartiles();
    let v = vanilla_noise(x, z);
    let mut p = 0;
    while p < 3 && v >= q[p] {
        p += 1;
    }
    p as i32
}

/// `VanillaLeafPhase.noise`: two octaves of value noise, in [0, 1.15).
pub fn vanilla_noise(x: i32, z: i32) -> f64 {
    value(x, z, VANILLA_CELL, 0x51A7) + VANILLA_DETAIL * value(x, z, VANILLA_DETAIL_CELL, 0xF2E1)
}

fn value(x: i32, z: i32, cell: i32, salt: i64) -> f64 {
    let cx = x.div_euclid(cell);
    let cz = z.div_euclid(cell);
    let fx = smooth(((x - cx * cell) as f64 + 0.5) / cell as f64);
    let fz = smooth(((z - cz * cell) as f64 + 0.5) / cell as f64);
    let a = corner(cx, cz, salt);
    let b = corner(cx + 1, cz, salt);
    let c = corner(cx, cz + 1, salt);
    let d = corner(cx + 1, cz + 1, salt);
    a + (b - a) * fx + (c - a) * fz + (a - b - c + d) * fx * fz
}

fn smooth(t: f64) -> f64 {
    t * t * (3.0 - 2.0 * t)
}

fn corner(cx: i32, cz: i32, salt: i64) -> f64 {
    let h = (cx as i64).wrapping_mul(0x9E37_79B9_7F4A_7C15_u64 as i64) ^ (cz as i64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F_u64 as i64) ^ salt;
    let mut h = h as u64;
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    h ^= h >> 31;
    (h >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
}

/// The quartiles of the noise, measured once over a 160 x 160 grid of 13-block spacing (`VanillaLeafPhase.quartiles`).
fn quartiles() -> &'static [f64; 3] {
    static Q: OnceLock<[f64; 3]> = OnceLock::new();
    Q.get_or_init(|| {
        let mut v = Vec::with_capacity(160 * 160);
        for i in 0..160 {
            for j in 0..160 {
                v.push(vanilla_noise(i * 13 - 1040, j * 13 - 1040));
            }
        }
        // Every value is finite, so the total order equals `Arrays.sort(double[])`.
        v.sort_by(f64::total_cmp);
        let n = v.len();
        [v[n / 4], v[n / 2], v[3 * n / 4]]
    })
}

/// The model a leaf block shows (`ClientSeasonModels`, the looks of its `SeasonalModel.Root`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeafLook {
    /// The block's own leaves model (look `BASE`).
    Leaves,
    /// The bare twigs `polishforests:block/<species>_twigs` (look 1), tinted by [`foliage::twigs`] at tint index 1.
    Twigs,
    /// The leaves with the orange fruit clusters `<species>_fruit_unripe` over them (the rowan, look 2).
    UnripeFruit,
    /// The leaves with the scarlet fruit clusters `<species>_fruit` (look 3).
    RipeFruit,
}

/// The look of a leaf block of a species of the mod (`ClientSeasonModels.leafless` and the rowan's root): bare twigs in
/// the leafless window (not for evergreen foliage nor marcescent leaves), else the fruit of the bearing positions of a
/// fruiting species, else the leaves. `step` is the season's color step (not the curve step: the Serene Seasons color
/// switch does not stop the twigs, decision V13-c).
pub fn leaf_look(species: Species, step: i32, phase: i32, marcescent: bool, x: i32, y: i32, z: i32) -> LeafLook {
    if !foliage::conifer(species) && foliage::leafless(species, step, phase, marcescent) {
        return LeafLook::Twigs;
    }
    match fruit::look(species, step, phase, x, y, z) {
        FruitLook::UNRIPE => LeafLook::UnripeFruit,
        FruitLook::RIPE => LeafLook::RipeFruit,
        FruitLook::NONE => LeafLook::Leaves,
    }
}

/// `ClientSeasonModels.vanillaLeafless`: whether a vanilla leaf block shows the bare twigs of its species (the Polska
/// world only; oak, dark oak, jungle and birch leaves).
pub fn vanilla_leafless(leaves: VanillaLeaves, step: i32, polish_world: bool, x: i32, z: i32) -> bool {
    match leaves.twig_species() {
        Some(s) if polish_world => foliage::leafless(s, step, vanilla_phase(x, z), false),
        _ => false,
    }
}

/// `ClientSeasonModels.cutOutInFastMode` for the leaves of a species: the bare twigs stay in the cutout layer in the Fast
/// graphics mode.
pub fn species_cut_out_in_fast_mode(species: Species, step: i32, phase: i32, marcescent: bool) -> bool {
    !foliage::conifer(species) && foliage::leafless(species, step, phase, marcescent)
}

/// `ClientSeasonModels.cutOutInFastMode` for vanilla leaves (asked by block state, no position): cut out in the Polska world
/// while any phase of their species is leafless.
pub fn vanilla_cut_out_in_fast_mode(leaves: VanillaLeaves, step: i32, polish_world: bool) -> bool {
    match leaves.twig_species() {
        Some(s) if polish_world => (0..foliage::PHASES).any(|phase| foliage::leafless(s, step, phase, false)),
        _ => false,
    }
}

#[cfg(test)]
mod animation_tests {
    use super::*;

    #[test]
    fn the_animated_blocks_lie_within_reach_and_gather_around_the_player() {
        use super::super::random::XoroshiroSource;
        let mut random = XoroshiroSource::new(7, 11);
        let center = [100, 70, -300];
        for reach in ANIMATE_REACH {
            let (mut near, mut far) = (0, 0);
            for _ in 0..4000 {
                let pos = animated_block(center, reach, &mut random);
                let moved = [pos[0] - center[0], pos[1] - center[1], pos[2] - center[2]];
                assert!(moved.iter().all(|d| d.abs() < reach), "{moved:?}");
                if moved[0].abs() < reach / 2 {
                    near += 1;
                } else {
                    far += 1;
                }
            }
            // A flat draw would split the halves evenly; the difference of two draws keeps three in four near.
            assert!(near > 2 * far, "{near} {far}");
        }
        let start = leaf_start([4, 80, -9], &mut random);
        assert!((4.0..5.0).contains(&start[0]) && (-9.0..-8.0).contains(&start[2]));
        assert_eq!(start[1], 79.95);
    }
}
