//! `ForestStandMap`: the lite stand map of the world (decision PW-4 b, step V9): stands as cells of an additively
//! weighted Voronoi diagram with meandering borders and an age ramp, managed or natural with an age class, canopy gaps
//! and regeneration nests by the stand profile of the forest (step F1), composition types (step DR1) and the Tatra park
//! (step TT3). A pure function of the world seed, k, the managed share, the profile field and the park.

use super::stand_composition::StandComposition;
use super::split_memo::SplitMemo;
use super::stand_map::{AgeClass, StandMap};
use super::stand_profile::{StandProfile, StandProfileField, UniformProfile};
use crate::habitat::{Habitat, Species};
use crate::jmath;
use crate::memo::MemoTable;
use crate::noise::{self, Noise};
use std::f64::consts::PI;

pub const CELLS_SALT: &str = "feature.stand.cells";
pub const AGE_SALT: &str = "feature.stand.age";
pub const NATURAL_SALT: &str = "feature.stand.natural";
pub const GAP_SALT: &str = "feature.stand.gap_clusters";
/// Step C1: the salt of the scattered gaps.
pub const SCATTERED_SALT: &str = "feature.stand.scattered_gaps";
/// Step DR1: the salt of the composition field of the stands.
pub const COMPOSITION_SALT: &str = "feature.stand.composition";
const COMPOSITION: i64 = 1;
const ADMIXTURE: i64 = 2;
/// Step C1: most scattered gaps of a gap cell.
pub const SCATTERED_MAX: i32 = 4;
const SCATTERED_FROM: f64 = 14.0;
const SCATTERED_TO: f64 = 28.0;

/// Spacing of the stand sites, m·k.
pub const SPACING: f64 = 240.0;
/// Largest additive weight of a site, as a share of the spacing.
pub const WEIGHT: f64 = 0.4;
/// Chance that the cell of a site joins the stand of its neighbor in +x or +z.
pub const MERGE_CHANCE: f64 = 0.35;
pub const MERGE_STEPS: i32 = 3;
/// Largest meander of the stand borders, m·k, and its wavelength.
pub const MEANDER: f64 = 30.0;
pub const MEANDER_WAVELENGTH: f64 = 150.0;
/// Half-width of the age ramp at a stand border, blocks·k, and its least value in blocks.
pub const RAMP_MIN: f64 = 3.0;
pub const RAMP_MAX: f64 = 6.0;
pub const RAMP_LEAST: f64 = 1.5;
/// Side of a gap cell (blocks, 1:1 in both scales).
pub const GAP_CELL: i32 = 64;
/// Chance of a second, smaller gap next to the first.
pub const CLUSTER_CHANCE: f64 = 0.4;
/// Planned gap diameters (blocks): log-normal median and spread, bounds.
pub const GAP_MEDIAN: f64 = 30.0;
pub const GAP_SIGMA: f64 = 0.4;
pub const GAP_MIN: f64 = 14.0;
pub const GAP_MAX: f64 = 50.0;
/// Largest axis ratio of a gap's ellipse.
pub const GAP_ELONGATION: f64 = 1.6;
const GAP_REACH: f64 = GAP_CELL as f64;

const SITE_X: i64 = 1;
const SITE_Z: i64 = 2;
const SITE_WEIGHT: i64 = 3;
const DITHER: i64 = 4;
const MERGE: i64 = 5;
const GAP_PRESENT: i64 = 1;
const GAP_X: i64 = 2;
const GAP_Z: i64 = 3;
const GAP_SIZE: i64 = 4;
const GAP_SHAPE: i64 = 5;
const GAP_AXIS: i64 = 6;
const GAP_SECOND: i64 = 7;
const GAP_SECOND_SIZE: i64 = 8;
const GAP_SECOND_PLACE: i64 = 9;

const STAND_CACHE_BITS: u32 = 16;
const PARK_CACHE_BITS: u32 = 12;

/// Step DR0 (M3-20): the ceilings of the gap and nest chances by age class.
pub const GAP_CHANCE_CEILING: [f64; 3] = [0.12, 0.42, 0.5];
pub const NEST_CHANCE_CEILING: [f64; 3] = [0.0, 0.16, 0.3];

/// Step TT3: a national park, the area whose stands are all natural.
pub trait Park: Send + Sync {
    /// Whether the world point (x, z) lies in the park.
    fn contains(&self, x: f64, z: f64) -> bool;
}

impl<F: Fn(f64, f64) -> bool + Send + Sync> Park for F {
    fn contains(&self, x: f64, z: f64) -> bool {
        self(x, z)
    }
}

/// A stand: the grid cell of its site (its identity), its age class and whether it is natural.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stand {
    pub site_x: i32,
    pub site_z: i32,
    pub age: AgeClass,
    pub natural: bool,
}

impl Stand {
    /// A number identifying the stand.
    pub fn id(&self) -> i64 {
        (self.site_x as i64) << 32 | (self.site_z as i64 & 0xFFFF_FFFF)
    }
}

/// The lite stand map of the world.
pub struct ForestStandMap {
    stand_cache: MemoTable<(i64, Stand)>,
    park_cache: MemoTable<(i64, bool)>,
    cells: Noise,
    ages: Noise,
    naturals: Noise,
    gaps: Noise,
    scattered_gaps: Noise,
    compositions: Noise,
    present_day: bool,
    k: f64,
    spacing: f64,
    natural_share: f64,
    world_seed: i64,
    managed_share: f64,
    profiles: Box<dyn StandProfileField>,
    stands_vary: bool,
    gap_chance_max: [f64; 3],
    nest_chance_max: [f64; 3],
    park: Option<Box<dyn Park>>,
    /// Step OP1: the split surfaces of the tree planner on this map, made on the first request.
    split_memo: std::sync::OnceLock<SplitMemo>,
}

impl ForestStandMap {
    /// The map with the default profile everywhere.
    pub fn new(world_seed: i64, k: f64, managed_share: f64) -> Self {
        Self::with_profiles(world_seed, k, managed_share, Box::new(UniformProfile(StandProfile::DEFAULT)))
    }

    /// The map with the stand profiles of a world (step F1).
    pub fn with_profiles(world_seed: i64, k: f64, managed_share: f64, profiles: Box<dyn StandProfileField>) -> Self {
        let stands_vary = StandProfile::ALL.iter().any(StandProfile::stands_differ);
        let mut gap_chance_max = [0.0; 3];
        let mut nest_chance_max = [0.0; 3];
        for a in 0..3 {
            gap_chance_max[a] = GAP_CHANCE_CEILING[a];
            nest_chance_max[a] = NEST_CHANCE_CEILING[a];
            for p in &StandProfile::ALL {
                gap_chance_max[a] = jmath::max(gap_chance_max[a], p.gap_chance[a]);
                nest_chance_max[a] = jmath::max(nest_chance_max[a], p.nest_chance[a]);
            }
        }
        let root = Noise::new(world_seed);
        ForestStandMap {
            stand_cache: MemoTable::new(STAND_CACHE_BITS),
            park_cache: MemoTable::new(PARK_CACHE_BITS),
            cells: root.derive(CELLS_SALT),
            ages: root.derive(AGE_SALT),
            naturals: root.derive(NATURAL_SALT),
            gaps: root.derive(GAP_SALT),
            scattered_gaps: root.derive(SCATTERED_SALT),
            compositions: root.derive(COMPOSITION_SALT),
            present_day: false,
            k,
            spacing: SPACING * k,
            natural_share: 1.0 - jmath::clamp(managed_share, 0.0, 1.0),
            world_seed,
            managed_share,
            profiles,
            stands_vary,
            gap_chance_max,
            nest_chance_max,
            park: None,
            split_memo: std::sync::OnceLock::new(),
        }
    }

    /// Step TT3: this map with the stands whose site lies in `park` all natural (`None`: no park).
    pub fn with_park(mut self, park: Option<Box<dyn Park>>) -> Self {
        self.park = park;
        self.park_cache.clear();
        self.stand_cache.clear();
        self.split_memo = std::sync::OnceLock::new();
        self
    }

    /// Step DR1: this map in the present-day mode (true) or the natural mode (false, the default).
    pub fn with_present_day(mut self, present_day: bool) -> Self {
        self.present_day = present_day;
        self
    }

    /// Step DR1: whether the map is in the present-day mode.
    pub fn present_day(&self) -> bool {
        self.present_day
    }

    /// Whether this map is the one of a world seed, scale and managed share.
    pub fn matches(&self, world_seed: i64, k: f64, managed_share: f64) -> bool {
        self.world_seed == world_seed && self.k == k && self.managed_share == managed_share
    }

    /// The spacing of the stand sites in blocks (SPACING · k).
    pub fn spacing(&self) -> f64 {
        self.spacing
    }

    fn profile(&self, px: f64, pz: f64) -> StandProfile {
        self.profiles.at(px.floor() as i32, pz.floor() as i32)
    }

    /// The profile of the stand whose own site is grid cell (i, j) (the profile at its site point).
    pub fn site_profile(&self, i: i32, j: i32) -> StandProfile {
        if !self.stands_vary {
            return StandProfile::DEFAULT;
        }
        let (i64_, j64) = (i as i64, j as i64);
        self.profile(
            (i as f64 + self.cells.unit(i64_, j64, SITE_X)) * self.spacing,
            (j as f64 + self.cells.unit(i64_, j64, SITE_Z)) * self.spacing,
        )
    }

    /// The stand of column (x, z), with the age ramp at the borders (memoized; a pure function of the column).
    pub fn stand(&self, x: i32, z: i32) -> Stand {
        let key = (x as i64) << 32 | (z as i64 & 0xFFFF_FFFF);
        let hash = noise::mix(key);
        if let Some((_, s)) = self.stand_cache.find(hash, |e| e.0 == key) {
            return s;
        }
        let s = self.compute_stand(x, z);
        self.stand_cache.put(hash, (key, s));
        s
    }

    /// The stand of column (x, z) computed without the cache.
    pub fn stand_uncached(&self, x: i32, z: i32) -> Stand {
        self.compute_stand(x, z)
    }

    fn compute_stand(&self, x: i32, z: i32) -> Stand {
        let (xf, zf) = (x as f64, z as f64);
        let k = self.k;
        let px = xf + MEANDER * k * self.cells.fbm(xf, zf, MEANDER_WAVELENGTH * k, 2, 0.5);
        let pz = zf + MEANDER * k * self.cells.fbm(xf + 7_919.0, zf - 4_201.0, MEANDER_WAVELENGTH * k, 2, 0.5);
        let gx = (px / self.spacing).floor() as i32;
        let gz = (pz / self.spacing).floor() as i32;
        let mut best = f64::MAX;
        let mut second = f64::MAX;
        let (mut bx, mut bz, mut sx, mut sz) = (0, 0, 0, 0);
        for i in gx - 2..=gx + 2 {
            for j in gz - 2..=gz + 2 {
                let (i64_, j64) = (i as i64, j as i64);
                let cx = (i as f64 + self.cells.unit(i64_, j64, SITE_X)) * self.spacing;
                let cz = (j as f64 + self.cells.unit(i64_, j64, SITE_Z)) * self.spacing;
                let weight = WEIGHT * self.spacing * self.cells.unit(i64_, j64, SITE_WEIGHT);
                let d = ((px - cx) * (px - cx) + (pz - cz) * (pz - cz)).sqrt() - weight;
                if d < best {
                    second = best;
                    sx = bx;
                    sz = bz;
                    best = d;
                    bx = i;
                    bz = j;
                } else if d < second {
                    second = d;
                    sx = i;
                    sz = j;
                }
            }
        }
        let border = (second - best) / 2.0;
        let ramp = jmath::max(
            RAMP_LEAST,
            k * (RAMP_MIN
                + (RAMP_MAX - RAMP_MIN)
                    * (0.5 + 0.5 * jmath::clamp(self.cells.at(xf - 3_301.0, zf + 911.0, 40.0 * k) / 0.6, -1.0, 1.0))),
        );
        if border < ramp && self.cells.unit(x as i64, z as i64, DITHER) < 0.5 * (1.0 - border / ramp) {
            bx = sx;
            bz = sz;
        }
        self.site(bx, bz)
    }

    /// The stand of the site in grid cell (i, j): the cell joins its neighbor's stand, so the stand is the one of the
    /// last cell of the chain.
    pub fn site(&self, mut i: i32, mut j: i32) -> Stand {
        for _ in 0..MERGE_STEPS {
            let u = self.cells.unit(i as i64, j as i64, MERGE);
            let merge = self.site_profile(i, j).merge_chance;
            if u >= merge {
                break;
            }
            if u < merge / 2.0 {
                i += 1;
            } else {
                j += 1;
            }
        }
        self.root(i, j)
    }

    /// Whether the site of grid cell (i, j) lies in the park, memoized.
    fn in_park(&self, i: i32, j: i32) -> bool {
        let Some(p) = &self.park else {
            return false;
        };
        let key = (i as i64) << 32 | (j as i64 & 0xFFFF_FFFF);
        let hash = noise::mix(key ^ 0x2A5B_17C3_9E04_D6F1);
        if let Some((_, b)) = self.park_cache.find(hash, |e| e.0 == key) {
            return b;
        }
        let (i64_, j64) = (i as i64, j as i64);
        let inside = p.contains(
            (i as f64 + self.cells.unit(i64_, j64, SITE_X)) * self.spacing,
            (j as f64 + self.cells.unit(i64_, j64, SITE_Z)) * self.spacing,
        );
        self.park_cache.put(hash, (key, inside));
        inside
    }

    /// The stand whose own site is grid cell (i, j).
    pub fn root(&self, i: i32, j: i32) -> Stand {
        let p = self.site_profile(i, j);
        let share = if p.natural_factor == 1.0 { self.natural_share } else { self.natural_share * p.natural_factor };
        let natural = self.naturals.unit(i as i64, j as i64, 1) < share || self.in_park(i, j);
        let shares = if natural { p.natural_ages } else { p.managed_ages };
        let u = self.ages.unit(i as i64, j as i64, if natural { 2 } else { 1 });
        let age = if u < shares[0] {
            AgeClass::POLE_STAGE
        } else if u < shares[0] + shares[1] {
            AgeClass::MATURE
        } else {
            AgeClass::OLD_GROWTH
        };
        Stand { site_x: i, site_z: j, age, natural }
    }

    /// Step DR1: the composition draw in [0, 1) of the stand at column (x, z).
    pub fn composition_draw(&self, x: i32, z: i32) -> f64 {
        let s = self.stand(x, z);
        self.compositions.unit(s.site_x as i64, s.site_z as i64, COMPOSITION)
    }

    /// Depth of column (x, z) inside a canopy gap of a natural stand of the age class `age`, ignoring the stand map.
    pub fn raw_gap_depth(&self, x: i32, z: i32, age: AgeClass) -> f64 {
        self.raw_depth(x, z, age, true, None)
    }

    /// [`ForestStandMap::raw_gap_depth`] with one profile for all cells; `natural` false: the regeneration nests.
    pub fn raw_gap_depth_with(&self, x: i32, z: i32, age: AgeClass, natural: bool, profile: &StandProfile) -> f64 {
        self.raw_depth(x, z, age, natural, Some(profile))
    }

    fn raw_depth(&self, x: i32, z: i32, age: AgeClass, natural: bool, fixed: Option<&StandProfile>) -> f64 {
        let gx = x.div_euclid(GAP_CELL);
        let gz = z.div_euclid(GAP_CELL);
        let mut depth = -f64::MAX;
        for i in gx - 1..=gx + 1 {
            for j in gz - 1..=gz + 1 {
                depth = jmath::max(depth, self.gap_depth_of(i, j, x, z, age.ordinal(), natural, fixed));
            }
        }
        depth
    }

    /// Depth of column (x, z) inside the gaps of gap cell (i, j) (natural) or its nest (managed) for age class `a`.
    #[allow(clippy::too_many_arguments)]
    pub fn gap_depth_of(&self, i: i32, j: i32, x: i32, z: i32, a: usize, natural: bool, fixed: Option<&StandProfile>) -> f64 {
        let (i64_, j64) = (i as i64, j as i64);
        let g = &self.gaps;
        let present = g.unit(i64_, j64, GAP_PRESENT);
        let limit = match fixed {
            Some(f) => chance(f, natural, a),
            None if natural => self.gap_chance_max[a],
            None => self.nest_chance_max[a],
        };
        if present >= limit {
            return -f64::MAX;
        }
        let cx = (i as f64 + g.unit(i64_, j64, GAP_X)) * GAP_CELL as f64;
        let cz = (j as f64 + g.unit(i64_, j64, GAP_Z)) * GAP_CELL as f64;
        let dx = x as f64 + 0.5 - cx;
        let dz = z as f64 + 0.5 - cz;
        if dx * dx + dz * dz > GAP_REACH * GAP_REACH {
            return -f64::MAX;
        }
        let p = match fixed {
            Some(f) => *f,
            None => self.profile(cx, cz),
        };
        if present >= chance(&p, natural, a) {
            return -f64::MAX;
        }
        let median = if natural { p.gap_median } else { p.nest_median };
        let first = diameter(&p, median, g.unit(i64_, j64, GAP_SIZE));
        let mut depth = ellipse(g, i, j, 0, dx, dz, first / 2.0);
        if g.unit(i64_, j64, GAP_SECOND) < p.cluster_chance {
            let second = jmath::min(first, diameter(&p, median, 0.5 * g.unit(i64_, j64, GAP_SECOND_SIZE)));
            let angle = 2.0 * PI * g.unit(i64_, j64, GAP_SECOND_PLACE);
            let off = 0.5 * (first + second) * 0.75;
            depth = jmath::max(depth, ellipse(g, i, j, 1, dx - off * angle.cos(), dz - off * angle.sin(), second / 2.0));
        }
        if natural {
            let sg = &self.scattered_gaps;
            for k in 0..p.scattered {
                let b = 16 * k as i64;
                let d = diameter(&p, p.scattered_median, sg.unit(i64_, j64, 1 + b));
                let angle = 2.0 * PI * (k as f64 + sg.unit(i64_, j64, 2 + b)) / p.scattered as f64;
                let r = SCATTERED_FROM + (SCATTERED_TO - SCATTERED_FROM) * sg.unit(i64_, j64, 3 + b);
                depth = jmath::max(depth, ellipse(sg, i, j, k, dx - r * angle.cos(), dz - r * angle.sin(), d / 2.0));
            }
        }
        depth
    }
}

impl StandMap for ForestStandMap {
    fn split_memo(&self, world_seed: i64) -> Option<&SplitMemo> {
        (world_seed == self.world_seed).then(|| self.split_memo.get_or_init(|| SplitMemo::new(world_seed)))
    }

    fn age_class(&self, x: i32, z: i32) -> AgeClass {
        self.stand(x, z).age
    }

    fn natural(&self, x: i32, z: i32) -> bool {
        self.stand(x, z).natural
    }

    fn canopy_gap(&self, x: i32, z: i32) -> bool {
        self.gap_depth(x, z) > 0.0
    }

    /// Depth of column (x, z) inside a canopy gap of its natural stand or a regeneration nest of its managed stand.
    fn gap_depth(&self, x: i32, z: i32) -> f64 {
        let stand = self.stand(x, z);
        if stand.natural {
            return self.raw_gap_depth(x, z, stand.age);
        }
        if self.nest_chance_max[stand.age.ordinal()] > 0.0 {
            jmath::max(0.0, self.raw_depth(x, z, stand.age, false, None))
        } else {
            0.0
        }
    }

    fn composition(&self, x: i32, z: i32, code: i32) -> StandComposition {
        let s = self.stand(x, z);
        if s.natural {
            return StandComposition::BASIC;
        }
        let forest = Some(Habitat::biome(code));
        if !StandComposition::any(forest) {
            return StandComposition::BASIC;
        }
        StandComposition::of_draw(
            self.compositions.unit(s.site_x as i64, s.site_z as i64, COMPOSITION),
            forest,
            self.present_day,
            Habitat::has(code, Species::SPRUCE),
        )
    }

    fn admixture_draw(&self, x: i32, z: i32) -> f64 {
        let s = self.stand(x, z);
        self.compositions.unit(s.site_x as i64, s.site_z as i64, ADMIXTURE)
    }
}

fn chance(p: &StandProfile, natural: bool, a: usize) -> f64 {
    if natural { p.gap_chance[a] } else { p.nest_chance[a] }
}

/// A planned gap diameter from a uniform number: log-normal, bounded (the default profile).
pub fn diameter_default(u: f64) -> f64 {
    diameter(&StandProfile::DEFAULT, GAP_MEDIAN, u)
}

/// A planned gap or nest diameter of a profile from a uniform number: log-normal around `median`, bounded.
pub fn diameter(p: &StandProfile, median: f64, u: f64) -> f64 {
    let n = inverse_normal(jmath::clamp(u, 1e-6, 1.0 - 1e-6));
    jmath::clamp(median * (p.gap_sigma * n).exp(), p.gap_min, p.gap_max)
}

/// Depth inside an elongated, wavy gap of mean radius `radius` at the offset (dx, dz) from its center, the shape drawn
/// from a noise field.
fn ellipse(noise: &Noise, i: i32, j: i32, k: i32, dx: f64, dz: f64, radius: f64) -> f64 {
    let (i64_, j64) = (i as i64, j as i64);
    let h = noise.hash_salt(i64_, j64, GAP_SHAPE + 16 * k as i64) as u64;
    let axis = PI * (((h >> 48) & 0xFFFF) as f64 / 65_536.0);
    let ratio = 1.0 + (GAP_ELONGATION - 1.0) * noise.unit(i64_, j64, GAP_AXIS + 16 * k as i64);
    let c = axis.cos();
    let s = axis.sin();
    let u = (dx * c + dz * s) / ratio.sqrt();
    let v = (-dx * s + dz * c) * ratio.sqrt();
    let d = (u * u + v * v).sqrt();
    let angle = v.atan2(u);
    let p1 = (h & 0xFFFF) as f64 * (2.0 * PI / 65_536.0);
    let p2 = ((h >> 16) & 0xFFFF) as f64 * (2.0 * PI / 65_536.0);
    let p3 = ((h >> 32) & 0xFFFF) as f64 * (2.0 * PI / 65_536.0);
    let outline = radius
        * (1.0 + 0.1 * (2.0 * angle + p1).sin() + 0.07 * (3.0 * angle + p2).sin() + 0.05 * (5.0 * angle + p3).sin());
    outline - d
}

/// The inverse of the standard normal distribution (rational approximation of P. J. Acklam).
pub fn inverse_normal(p: f64) -> f64 {
    let low = 0.02425;
    if p < low {
        let q = (-2.0 * p.ln()).sqrt();
        return tail(q);
    }
    if p > 1.0 - low {
        let q = (-2.0 * (1.0 - p).ln()).sqrt();
        return -tail(q);
    }
    let q = p - 0.5;
    let r = q * q;
    (((((-3.969683028665376e+01 * r + 2.209460984245205e+02) * r - 2.759285104469687e+02) * r + 1.383577518672690e+02)
        * r
        - 3.066479806614716e+01)
        * r
        + 2.506628277459239e+00)
        * q
        / (((((-5.447609879822406e+01 * r + 1.615858368580409e+02) * r - 1.556989798598866e+02) * r
            + 6.680131188771972e+01)
            * r
            - 1.328068155288572e+01)
            * r
            + 1.0)
}

fn tail(q: f64) -> f64 {
    (((((-7.784894002430293e-03 * q - 3.223964580411365e-01) * q - 2.400758277161838e+00) * q - 2.549732539343734e+00)
        * q
        + 4.374664141464968e+00)
        * q
        + 2.938163982698783e+00)
        / ((((7.784695709041462e-03 * q + 3.224671290700398e-01) * q + 2.445134137142996e+00) * q
            + 3.754408661907416e+00)
            * q
            + 1.0)
}

