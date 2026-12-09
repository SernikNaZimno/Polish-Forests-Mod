//! `SpeciesShape`: the shape parameters of a species for the tree planner (archetype, allometry by age class, skeleton,
//! pipe model and foliage). Floats stay `f32` as in Java: the planner's float arithmetic depends on it.

use super::stand_map::AgeClass;
use crate::fdlibm;
use crate::habitat::Species;
use crate::jmath;

crate::landscape::types::java_enum!(
    /// The skeleton builders.
    Archetype { PINE, SPRUCE, SLENDER, BROAD, FIR, STONE_PINE, LARCH }
);

impl Archetype {
    /// Needle-leaved (the whorl skeleton): the pine, the spruce, the fir, the stone pine and the larch.
    pub fn conifer(self) -> bool {
        matches!(self, Archetype::PINE | Archetype::SPRUCE | Archetype::FIR | Archetype::STONE_PINE | Archetype::LARCH)
    }
}

/// A value for each age class.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ByAge {
    pub pole: f32,
    pub mature: f32,
    pub old: f32,
}

impl ByAge {
    pub const fn new(pole: f32, mature: f32, old: f32) -> Self {
        ByAge { pole, mature, old }
    }

    pub fn get(&self, age: AgeClass) -> f32 {
        match age {
            AgeClass::POLE_STAGE => self.pole,
            AgeClass::MATURE => self.mature,
            AgeClass::OLD_GROWTH => self.old,
        }
    }
}

/// Crown envelope: the relative crown radius at the relative height t in the crown.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Profile {
    pub base: f32,
    pub peak: f32,
    pub top: f32,
    pub shape: f32,
}

impl Profile {
    pub const fn new(base: f32, peak: f32, top: f32, shape: f32) -> Self {
        Profile { base, peak, top, shape }
    }

    pub fn at(&self, t: f64) -> f64 {
        let t = jmath::clamp(t, 0.0, 1.0);
        if t < self.peak as f64 {
            let u = t / self.peak as f64;
            // Java: base + (1 - base) * u * (2 - u), with (1 - base) in float.
            return self.base as f64 + (1.0f32 - self.base) as f64 * u * (2.0 - u);
        }
        let u = if self.peak >= 1.0 { 1.0 } else { (t - self.peak as f64) / (1.0f32 - self.peak) as f64 };
        1.0 - (1.0f32 - self.top) as f64 * fdlibm::pow(u, self.shape as f64)
    }
}

/// Shape parameters of a species (`SpeciesShape` record).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpeciesShape {
    pub archetype: Archetype,
    pub height: ByAge,
    pub dbh: ByAge,
    pub crown_ratio: ByAge,
    pub crown_radius: ByAge,
    pub profile: Profile,
    pub lean: f32,
    pub spacing: f32,
    pub per_whorl: i32,
    pub angle_low: f32,
    pub angle_high: f32,
    pub bend: f32,
    pub limbs: i32,
    pub cluster_h: f32,
    pub cluster_v: f32,
    pub fill: f32,
    pub hollow: f32,
    pub pipe: f32,
    pub crown_base_radius: f32,
    pub stubs: f32,
}

#[allow(clippy::too_many_arguments)]
const fn s(
    archetype: Archetype,
    height: ByAge,
    dbh: ByAge,
    crown_ratio: ByAge,
    crown_radius: ByAge,
    profile: Profile,
    lean: f32,
    spacing: f32,
    per_whorl: i32,
    angle_low: f32,
    angle_high: f32,
    bend: f32,
    limbs: i32,
    cluster_h: f32,
    cluster_v: f32,
    fill: f32,
    hollow: f32,
    pipe: f32,
    crown_base_radius: f32,
    stubs: f32,
) -> SpeciesShape {
    SpeciesShape {
        archetype,
        height,
        dbh,
        crown_ratio,
        crown_radius,
        profile,
        lean,
        spacing,
        per_whorl,
        angle_low,
        angle_high,
        bend,
        limbs,
        cluster_h,
        cluster_v,
        fill,
        hollow,
        pipe,
        crown_base_radius,
        stubs,
    }
}

use Archetype as A;
const fn b(a: f32, m: f32, o: f32) -> ByAge {
    ByAge::new(a, m, o)
}
const fn p(base: f32, peak: f32, top: f32, shape: f32) -> Profile {
    Profile::new(base, peak, top, shape)
}

const SCOTS_PINE: SpeciesShape = s(A::PINE, b(14.0, 23.0, 27.0), b(13.0, 32.0, 48.0), b(0.36, 0.31, 0.28), b(1.4, 2.2, 2.9),
    p(0.55, 0.45, 0.2, 1.8), 0.8, 1.4, 3, 76.0, 55.0, 0.12, 0, 1.6, 1.25, 0.76, 0.0, 2.2, 0.78, 0.35);
const SPRUCE: SpeciesShape = s(A::SPRUCE, b(15.0, 27.0, 31.0), b(14.0, 34.0, 48.0), b(0.62, 0.52, 0.46), b(2.0, 3.0, 3.4),
    p(1.0, 0.0, 0.05, 1.0), 0.2, 1.0, 4, 88.0, 72.0, -0.25, 0, 1.4, 1.1, 0.9, 0.0, 2.2, 0.8, 0.45);
const BIRCH: SpeciesShape = s(A::SLENDER, b(13.0, 21.0, 24.0), b(10.0, 26.0, 36.0), b(0.5, 0.46, 0.45), b(1.6, 2.4, 3.0),
    p(0.6, 0.4, 0.2, 1.5), 0.9, 0.8, 1, 48.0, 30.0, -0.35, 0, 1.9, 1.4, 0.82, 0.0, 2.3, 0.8, 0.15);
const OAK: SpeciesShape = s(A::BROAD, b(15.0, 27.0, 31.0), b(14.0, 45.0, 78.0), b(0.46, 0.44, 0.47), b(2.6, 5.4, 6.8),
    p(0.6, 0.5, 0.45, 2.6), 0.7, 1.1, 1, 72.0, 45.0, 0.1, 3, 2.3, 1.8, 0.8, 0.45, 2.4, 0.82, 0.08);
const LINDEN: SpeciesShape = s(A::BROAD, b(15.0, 25.0, 28.0), b(13.0, 40.0, 64.0), b(0.6, 0.66, 0.68), b(2.3, 4.0, 5.0),
    p(0.75, 0.3, 0.15, 1.4), 0.5, 0.7, 1, 66.0, 34.0, 0.1, 0, 2.0, 2.0, 0.94, 0.3, 2.4, 0.84, 0.05);
const HORNBEAM: SpeciesShape = s(A::BROAD, b(13.0, 21.0, 23.0), b(10.0, 25.0, 36.0), b(0.62, 0.66, 0.68), b(2.2, 3.4, 4.2),
    p(0.72, 0.4, 0.3, 1.6), 0.6, 0.6, 1, 64.0, 36.0, 0.08, 0, 2.1, 1.9, 0.96, 0.2, 2.4, 0.84, 0.05);
const BEECH: SpeciesShape = s(A::BROAD, b(15.0, 28.0, 32.0), b(13.0, 42.0, 64.0), b(0.5, 0.52, 0.52), b(2.4, 4.6, 5.6),
    p(0.6, 0.35, 0.55, 3.0), 0.4, 0.8, 1, 74.0, 42.0, 0.0, 0, 2.4, 1.9, 0.93, 0.4, 2.4, 0.84, 0.04);
const NORWAY_MAPLE: SpeciesShape = s(A::BROAD, b(14.0, 22.0, 25.0), b(12.0, 38.0, 55.0), b(0.58, 0.62, 0.62),
    b(2.1, 4.0, 4.8), p(0.65, 0.5, 0.35, 2.0), 0.5, 0.9, 1, 62.0, 34.0, 0.1, 0, 2.2, 2.0, 0.88, 0.4, 2.4, 0.84, 0.05);
const ASH: SpeciesShape = s(A::BROAD, b(16.0, 28.0, 32.0), b(13.0, 42.0, 60.0), b(0.42, 0.45, 0.48), b(2.0, 3.8, 4.8),
    p(0.5, 0.6, 0.45, 2.2), 0.5, 1.6, 1, 50.0, 26.0, 0.12, 0, 2.5, 2.1, 0.8, 0.4, 2.4, 0.82, 0.06);
const BLACK_ALDER: SpeciesShape = s(A::BROAD, b(14.0, 24.0, 27.0), b(11.0, 32.0, 46.0), b(0.5, 0.5, 0.52), b(1.8, 2.9, 3.6),
    p(0.7, 0.35, 0.15, 1.4), 0.4, 0.75, 1, 72.0, 44.0, 0.04, 0, 1.9, 1.7, 0.9, 0.2, 2.4, 0.84, 0.1);
const ELM: SpeciesShape = s(A::BROAD, b(14.0, 26.0, 30.0), b(12.0, 44.0, 72.0), b(0.5, 0.52, 0.55), b(2.4, 4.8, 6.0),
    p(0.55, 0.6, 0.5, 2.4), 0.6, 1.0, 1, 66.0, 38.0, 0.12, 3, 2.2, 1.8, 0.88, 0.4, 2.4, 0.82, 0.06);
const FIR: SpeciesShape = s(A::FIR, b(15.0, 28.0, 33.0), b(14.0, 40.0, 62.0), b(0.62, 0.52, 0.44), b(2.0, 3.0, 3.6),
    p(1.0, 0.0, 0.08, 1.0), 0.2, 1.05, 4, 90.0, 78.0, 0.06, 0, 1.35, 0.85, 0.92, 0.0, 2.2, 0.8, 0.4);
const SYCAMORE_MAPLE: SpeciesShape = s(A::BROAD, b(15.0, 27.0, 31.0), b(13.0, 42.0, 66.0), b(0.58, 0.6, 0.6),
    b(2.2, 4.4, 5.4), p(0.65, 0.5, 0.45, 2.2), 0.5, 0.9, 1, 64.0, 36.0, 0.1, 0, 2.3, 2.0, 0.9, 0.4, 2.4, 0.84, 0.05);
const WHITE_WILLOW: SpeciesShape = s(A::BROAD, b(12.0, 20.0, 23.0), b(14.0, 58.0, 95.0), b(0.6, 0.58, 0.56), b(2.6, 5.2, 6.6),
    p(0.7, 0.45, 0.5, 2.2), 3.8, 0.9, 1, 64.0, 34.0, -0.12, 3, 2.2, 1.8, 0.86, 0.35, 2.4, 0.8, 0.08);
const POPLAR: SpeciesShape = s(A::BROAD, b(18.0, 31.0, 36.0), b(16.0, 55.0, 90.0), b(0.5, 0.52, 0.55), b(2.6, 5.4, 7.0),
    p(0.6, 0.55, 0.45, 2.4), 0.6, 1.2, 1, 60.0, 30.0, 0.08, 0, 2.3, 2.0, 0.86, 0.45, 2.4, 0.82, 0.06);
const GRAY_ALDER: SpeciesShape = s(A::BROAD, b(11.0, 17.0, 20.0), b(9.0, 24.0, 34.0), b(0.52, 0.5, 0.52), b(1.5, 2.2, 2.7),
    p(0.7, 0.38, 0.15, 1.4), 0.5, 0.7, 1, 64.0, 36.0, 0.06, 0, 1.8, 1.6, 0.88, 0.15, 2.4, 0.84, 0.12);
const ROWAN: SpeciesShape = s(A::BROAD, b(7.0, 11.0, 14.0), b(8.0, 20.0, 30.0), b(0.6, 0.6, 0.62), b(1.4, 2.2, 2.8),
    p(0.65, 0.45, 0.35, 1.8), 0.6, 0.8, 1, 56.0, 30.0, 0.08, 0, 1.9, 1.6, 0.8, 0.2, 2.4, 0.84, 0.06);
const STONE_PINE: SpeciesShape = s(A::STONE_PINE, b(9.0, 15.0, 18.0), b(14.0, 42.0, 75.0), b(0.75, 0.68, 0.6),
    b(1.5, 2.3, 2.9), p(0.85, 0.3, 0.45, 2.2), 0.3, 0.85, 5, 72.0, 48.0, 0.14, 0, 1.45, 1.2, 0.92, 0.0, 2.2, 0.75, 0.25);
const LARCH: SpeciesShape = s(A::LARCH, b(15.0, 28.0, 32.0), b(14.0, 42.0, 62.0), b(0.55, 0.46, 0.42), b(1.8, 2.9, 3.4),
    p(1.0, 0.0, 0.08, 1.1), 0.3, 1.3, 3, 95.0, 70.0, -0.2, 0, 1.2, 0.85, 0.62, 0.0, 2.2, 0.78, 0.4);

impl SpeciesShape {
    /// The shape of a species, or `None` when the planner has none.
    pub fn of(species: Species) -> Option<&'static SpeciesShape> {
        use Species as S;
        Some(match species {
            S::SCOTS_PINE => &SCOTS_PINE,
            S::SPRUCE => &SPRUCE,
            S::BIRCH => &BIRCH,
            S::OAK => &OAK,
            S::LINDEN => &LINDEN,
            S::HORNBEAM => &HORNBEAM,
            S::BEECH => &BEECH,
            S::NORWAY_MAPLE => &NORWAY_MAPLE,
            S::ASH => &ASH,
            S::BLACK_ALDER => &BLACK_ALDER,
            S::ELM => &ELM,
            S::FIR => &FIR,
            S::SYCAMORE_MAPLE => &SYCAMORE_MAPLE,
            S::WHITE_WILLOW => &WHITE_WILLOW,
            S::POPLAR => &POPLAR,
            S::GRAY_ALDER => &GRAY_ALDER,
            S::ROWAN => &ROWAN,
            S::STONE_PINE => &STONE_PINE,
            S::LARCH => &LARCH,
            _ => return None,
        })
    }

    /// The shape of a supported species (panics otherwise, as the Java request constructors throw).
    pub fn expect(species: Species) -> &'static SpeciesShape {
        Self::of(species).unwrap_or_else(|| panic!("no tree shape for {}", species.name()))
    }

    /// Whether the planner has a shape for the species.
    pub fn supported(species: Species) -> bool {
        Self::of(species).is_some()
    }

    /// The species with a shape, in the order of [`Species`].
    pub fn species() -> Vec<Species> {
        Species::ALL.iter().copied().filter(|s| Self::supported(*s)).collect()
    }

    /// Step F2: the chance that a tree of a stand grows as two or three stems from one stool.
    pub fn stool_chance(species: Species) -> f64 {
        match species {
            Species::BLACK_ALDER => 0.3,
            Species::WHITE_WILLOW => 0.25,
            Species::GRAY_ALDER => 0.35,
            _ => 0.0,
        }
    }

    /// Step F5: whether the species forks low into its thick limbs.
    pub fn low_fork(species: Species) -> bool {
        species == Species::WHITE_WILLOW
    }

    /// Step F6: whether the species never reaches the canopy's floor in a stand.
    pub fn understory(species: Species) -> bool {
        species == Species::ROWAN
    }

    /// Step TT4: whether a canopy tree of the species keeps a long crown down into the subcanopy's height in a stand.
    pub fn long_crown(species: Species) -> bool {
        species == Species::STONE_PINE
    }
}
