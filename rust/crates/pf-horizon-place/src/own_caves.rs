//! The mod's own caves under the "Poland" terrain (Horizon Nightly, user decision of 2026-12-24).
//!
//! Java carves the vanilla caves: the game's cave density, aquifer and carvers, fed with the model's columns. The mod
//! API of Horizon Nightly gives a chunk generator none of them, so these caves are formulas of the mod's own, with
//! shapes of their own: winding tunnels where two fields of 3D noise are both near zero, chambers where a third is
//! high, and both closed under a cover of ground except in rare entrance areas. There are no aquifers: the caves are
//! dry, with lava at the bottom of the world.
//!
//! Every block is a function of the seed and its position alone (the noise is sampled on a lattice aligned to the
//! world and interpolated), so chunks meet without seams whatever order they generate in. What Java's caves keep is
//! kept here ([`super::caves`]): the water guard under the beds, the materials a cave may take, the finish of the
//! ceilings and floors, the karst of the Tatra limestone.

use super::caves::{self, CaveCarving, ChunkInputs};
use super::world::{ChunkPlan, PolandWorld};
use pf_core::noise::{Noise, mix, smoothstep};
use pf_core::surface::Material;

/// Step of the lattice the 3D fields are sampled on, along each axis (blocks).
pub const CELL: i32 = 4;
/// Blocks of ground under the top of a column that stay closed outside the entrance areas.
pub const COVER: i32 = 10;
/// Blocks of ground over the highest chamber.
pub const CHAMBER_COVER: i32 = 24;
/// Blocks above the bottom of the world no cave takes.
pub const FLOOR: i32 = 5;
/// Carved blocks up to this many blocks above the bottom of the world hold lava.
pub const LAVA_ABOVE_BOTTOM: i32 = 10;

/// Wavelength of the tunnel fields (blocks) and the share of it along Y (the tunnels run flatter than they climb).
const TUNNEL_WAVE: f64 = 56.0;
const TUNNEL_FLAT: f64 = 0.7;
/// Wavelength of the chamber field and its share along Y.
const CHAMBER_WAVE: f64 = 72.0;
const CHAMBER_FLAT: f64 = 0.5;
/// The narrowest and the widest tunnel, as the distance from zero of the two tunnel fields.
const WIDTH_MIN: f64 = 0.04;
const WIDTH_MAX: f64 = 0.095;
/// How much wider the tunnels of a fully open entrance area are down to [`ENTRANCE_REACH`] blocks of depth.
const ENTRANCE_WIDER: f64 = 0.8;
const ENTRANCE_REACH: f64 = 40.0;
/// The chamber field opens a chamber above this value deep down ...
const CHAMBER_DEEP: f64 = 0.36;
/// ... and above this much more right under the chamber cover, easing down to [`CHAMBER_EASE`] blocks of depth.
const CHAMBER_SHALLOW: f64 = 0.22;
const CHAMBER_EASE: f64 = 90.0;
/// The entrance field opens the cover from the first value, fully at the second.
const ENTRANCE_FROM: f64 = 0.42;
const ENTRANCE_FULL: f64 = 0.55;
/// How much the full karst adds to the entrance field, to the width of the tunnels and to the chambers.
const KARST_ENTRANCE: f64 = 0.25;
const KARST_WIDTH: f64 = 0.5;
const KARST_CHAMBER: f64 = 0.08;

const GRADIENTS: [[f64; 3]; 12] = [
    [1.0, 1.0, 0.0],
    [-1.0, 1.0, 0.0],
    [1.0, -1.0, 0.0],
    [-1.0, -1.0, 0.0],
    [1.0, 0.0, 1.0],
    [-1.0, 0.0, 1.0],
    [1.0, 0.0, -1.0],
    [-1.0, 0.0, -1.0],
    [0.0, 1.0, 1.0],
    [0.0, -1.0, 1.0],
    [0.0, 1.0, -1.0],
    [0.0, -1.0, -1.0],
];

fn fade(t: f64) -> f64 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

/// Gradient noise in three dimensions, roughly in [−1, 1], with a period of 1 input unit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Noise3 {
    seed: i64,
}

impl Noise3 {
    pub fn new(noise: Noise) -> Self {
        Noise3 { seed: noise.seed() }
    }

    fn corner(&self, x: i64, y: i64, z: i64, dx: f64, dy: f64, dz: f64) -> f64 {
        let cell = x
            .wrapping_mul(0x632B_E59B_D9B4_E019u64 as i64)
            .wrapping_add(y.wrapping_mul(0x9E37_79B9_7F4A_7C15u64 as i64))
            .wrapping_add(z.wrapping_mul(0x8515_7AF5));
        let h = mix(self.seed ^ mix(cell));
        let g = &GRADIENTS[((h as u64 >> 33) % 12) as usize];
        g[0] * dx + g[1] * dy + g[2] * dz
    }

    pub fn sample(&self, x: f64, y: f64, z: f64) -> f64 {
        let (x0, y0, z0) = (x.floor(), y.floor(), z.floor());
        let (fx, fy, fz) = (x - x0, y - y0, z - z0);
        let (xi, yi, zi) = (x0 as i64, y0 as i64, z0 as i64);
        let (u, v, w) = (fade(fx), fade(fy), fade(fz));
        let mut planes = [0.0; 2];
        for (k, plane) in planes.iter_mut().enumerate() {
            let (zk, dz) = (zi.wrapping_add(k as i64), fz - k as f64);
            let n00 = self.corner(xi, yi, zk, fx, fy, dz);
            let n10 = self.corner(xi.wrapping_add(1), yi, zk, fx - 1.0, fy, dz);
            let n01 = self.corner(xi, yi.wrapping_add(1), zk, fx, fy - 1.0, dz);
            let n11 = self.corner(xi.wrapping_add(1), yi.wrapping_add(1), zk, fx - 1.0, fy - 1.0, dz);
            let (low, high) = (n00 + u * (n10 - n00), n01 + u * (n11 - n01));
            *plane = low + v * (high - low);
        }
        planes[0] + w * (planes[1] - planes[0])
    }

    /// Sum of octaves, each of half the wavelength and `persistence` of the amplitude of the one before.
    pub fn fbm(&self, x: f64, y: f64, z: f64, octaves: i32, persistence: f64) -> f64 {
        let (mut sum, mut amp, mut norm, mut f) = (0.0, 1.0, 0.0, 1.0);
        for i in 0..octaves {
            let i = i as f64;
            sum += amp * self.sample(x * f + i * 17.31, y * f + i * 5.17, z * f - i * 9.73);
            norm += amp;
            amp *= persistence;
            f *= 2.03;
        }
        sum / norm
    }
}

/// What the caves read of one column besides its blocks.
#[derive(Clone, Copy, Debug, Default)]
struct Column {
    /// Half the width of the tunnels as a distance of the tunnel fields from zero (0: no caves in the column).
    width: f64,
    /// How far the cover is open, 0-1.
    open: f64,
    /// The karst of the column, 0-1.
    karst: f64,
    /// How scarce the chambers are here (added to their threshold).
    scarce: f64,
    /// The highest Y a cave may take.
    y_top: i32,
}

/// The caves of one world.
#[derive(Clone, Debug)]
pub struct OwnCaves {
    tunnel_a: Noise3,
    tunnel_b: Noise3,
    chamber: Noise3,
    width: Noise,
    abundance: Noise,
    entrance: Noise,
}

impl OwnCaves {
    pub fn new(seed: i64) -> Self {
        let noise = Noise::new(seed);
        OwnCaves {
            tunnel_a: Noise3::new(noise.derive("own_caves.tunnel_a")),
            tunnel_b: Noise3::new(noise.derive("own_caves.tunnel_b")),
            chamber: Noise3::new(noise.derive("own_caves.chamber")),
            width: noise.derive("own_caves.width"),
            abundance: noise.derive("own_caves.abundance"),
            entrance: noise.derive("own_caves.entrance"),
        }
    }

    /// How far the cover of column (x, z) is open, 0-1 (0 nearly everywhere).
    pub fn open(&self, x: i32, z: i32, karst: f64) -> f64 {
        let e = self.entrance.fbm(x as f64, z as f64, 180.0, 2, 0.5) + KARST_ENTRANCE * karst;
        smoothstep(ENTRANCE_FROM, ENTRANCE_FULL, e)
    }

    /// The share of the caves the land around column (x, z) holds, 0-1: there are stretches with none.
    pub fn abundance(&self, x: i32, z: i32, karst: f64) -> f64 {
        let a = self.abundance.fbm(x as f64, z as f64, 420.0, 2, 0.5) + karst;
        smoothstep(-0.30, 0.10, a)
    }

    fn column(&self, x: i32, z: i32, top: i32, guard: i32, karst: f64, max_y: i32) -> Column {
        let abundance = self.abundance(x, z, karst);
        if abundance <= 0.0 {
            return Column::default();
        }
        let wide = 0.5 + 0.5 * self.width.fbm(x as f64, z as f64, 140.0, 2, 0.5).clamp(-1.0, 1.0);
        let width = (WIDTH_MIN + (WIDTH_MAX - WIDTH_MIN) * wide) * abundance * (1.0 + KARST_WIDTH * karst);
        let open = self.open(x, z, karst);
        let closed = if open > 0.0 { 0 } else { COVER };
        Column { width, open, karst, scarce: 0.3 * (1.0 - abundance), y_top: (top - closed).min(guard).min(max_y) }
    }

    fn tunnel(noise: &Noise3, x: i32, y: i32, z: i32) -> f32 {
        let (w, wy) = (TUNNEL_WAVE, TUNNEL_WAVE * TUNNEL_FLAT);
        noise.fbm(x as f64 / w, y as f64 / wy, z as f64 / w, 2, 0.35) as f32
    }

    fn chamber(&self, x: i32, y: i32, z: i32) -> f32 {
        let (w, wy) = (CHAMBER_WAVE, CHAMBER_WAVE * CHAMBER_FLAT);
        self.chamber.fbm(x as f64 / w, y as f64 / wy, z as f64 / w, 3, 0.5) as f32
    }

    /// Whether the caves of the chunk of `plan` may open its ground: some column's cover is open.
    pub fn may_open(&self, world: &PolandWorld, plan: &ChunkPlan) -> bool {
        let m = world.model();
        (0..256).any(|i| {
            if plan.surface.wet(i) {
                return false;
            }
            let (x, z) = (plan.min_x() + (i as i32 >> 4), plan.min_z() + (i as i32 & 15));
            // Through `f32`, as `ChunkInputs` keeps it: the same answer as `carve`.
            self.open(x, z, karst(m, x, z) as f32 as f64) > 0.0
        })
    }

    /// The caves of the chunk of `plan` in the build range `min_y..=max_y`, finished ([`caves::finish`]).
    pub fn carve(&self, world: &PolandWorld, plan: &ChunkPlan, min_y: i32, max_y: i32) -> CaveCarving {
        let inputs = ChunkInputs::new(world, plan, &plan.samples, min_y, max_y);
        let mut out = CaveCarving::new(min_y, max_y - min_y + 1);
        let (min_x, min_z) = (plan.min_x(), plan.min_z());
        let mut columns = [Column::default(); 256];
        let y_low = min_y + FLOOR;
        let mut y_high = i32::MIN;
        for (i, c) in columns.iter_mut().enumerate() {
            let (x, z) = (min_x + (i as i32 >> 4), min_z + (i as i32 & 15));
            *c = self.column(x, z, inputs.top[i], inputs.guard[i], inputs.karst[i] as f64, max_y);
            if c.width > 0.0 {
                y_high = y_high.max(c.y_top);
            }
        }
        if y_high < y_low {
            caves::finish(&mut out, &plan.surface, &inputs.top);
            return out;
        }
        // The lattice: 5 x 5 points across the chunk and one level every `CELL` blocks, the last above `y_high`.
        let k0 = y_low.div_euclid(CELL);
        let levels = (y_high.div_euclid(CELL) + 1 - k0 + 1) as usize;
        let side = (16 / CELL + 1) as usize;
        let mut field = vec![[0f32; 3]; side * side * levels];
        for ix in 0..side {
            for iz in 0..side {
                let (x, z) = (min_x + ix as i32 * CELL, min_z + iz as i32 * CELL);
                for (k, f) in field[(ix * side + iz) * levels..][..levels].iter_mut().enumerate() {
                    let y = (k0 + k as i32) * CELL;
                    *f = [Self::tunnel(&self.tunnel_a, x, y, z), Self::tunnel(&self.tunnel_b, x, y, z), self.chamber(x, y, z)];
                }
            }
        }
        let lava = min_y + LAVA_ABOVE_BOTTOM;
        for (i, c) in columns.iter().enumerate() {
            if c.width <= 0.0 {
                continue;
            }
            let (lx, lz) = (i as i32 >> 4, i as i32 & 15);
            let (ix, iz) = ((lx / CELL) as usize, (lz / CELL) as usize);
            let (fx, fz) = ((lx % CELL) as f32 / CELL as f32, (lz % CELL) as f32 / CELL as f32);
            let corners = [(ix * side + iz) * levels, (ix * side + iz + 1) * levels, ((ix + 1) * side + iz) * levels, ((ix + 1) * side + iz + 1) * levels];
            let weights = [(1.0 - fx) * (1.0 - fz), (1.0 - fx) * fz, fx * (1.0 - fz), fx * fz];
            let top = inputs.top[i];
            for y in y_low..=c.y_top {
                let k = (y.div_euclid(CELL) - k0) as usize;
                let fy = y.rem_euclid(CELL) as f32 / CELL as f32;
                let mut v = [0f32; 3];
                for (corner, weight) in corners.iter().zip(weights) {
                    let (low, high) = (&field[corner + k], &field[corner + k + 1]);
                    for (n, value) in v.iter_mut().enumerate() {
                        *value += weight * (low[n] + fy * (high[n] - low[n]));
                    }
                }
                let depth = (top - y) as f64;
                if !Self::cave(c, depth, v[0] as f64, v[1] as f64, v[2] as f64) || !caves::carvable(plan.surface.material(i, y)) {
                    continue;
                }
                out.set(i, y, if y <= lava { Material::LAVA } else { Material::AIR });
            }
        }
        caves::finish(&mut out, &plan.surface, &inputs.top);
        out
    }

    /// Whether a block `depth` blocks under the top of its column is a cave, by the values of the three fields.
    fn cave(c: &Column, depth: f64, a: f64, b: f64, chamber: f64) -> bool {
        let karst = c.karst * smoothstep(caves::KARST_FADE_FROM as f64, caves::KARST_FADE_TO as f64, depth);
        let cover = if depth < COVER as f64 { c.open } else { 1.0 };
        // Narrower near the surface, at full width from 48 blocks down.
        let entrance = 1.0 + ENTRANCE_WIDER * c.open * (1.0 - smoothstep(CHAMBER_COVER as f64, ENTRANCE_REACH, depth));
        let width = c.width * cover * entrance * (0.7 + 0.3 * smoothstep(COVER as f64, 48.0, depth));
        if a * a + b * b < width * width {
            return true;
        }
        if depth < CHAMBER_COVER as f64 {
            return false;
        }
        let shallow = 1.0 - smoothstep(CHAMBER_COVER as f64, CHAMBER_EASE, depth);
        chamber > CHAMBER_DEEP + CHAMBER_SHALLOW * shallow + c.scarce - KARST_CHAMBER * karst
    }

    /// The caves of the chunk of `plan` if they open its ground (take the top block of a column), else none.
    pub fn opening(&self, world: &PolandWorld, plan: &ChunkPlan, min_y: i32, max_y: i32) -> Option<CaveCarving> {
        if !self.may_open(world, plan) {
            return None;
        }
        let carving = self.carve(world, plan, min_y, max_y);
        carving.opened(&plan.surface).iter().any(|&bits| bits != 0).then_some(carving)
    }
}

/// The karst of the Tatra limestone at column (x, z), 0-1 ([`caves::Columns::karst`]).
fn karst(m: &pf_core::landscape::LandscapeModel, x: i32, z: i32) -> f64 {
    let (x, z) = (x as f64, z as f64);
    if m.has_tatra() && m.tatra_near(x, z, x, z) { m.karst(x, z) } else { 0.0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::settings::PolandSettings;
    use super::super::world::square_spiral;

    const MIN_Y: i32 = -64;
    const MAX_Y: i32 = 767;

    fn world(seed: i64) -> PolandWorld {
        PolandWorld::new(seed, PolandSettings::PRESET_GAMEPLAY)
    }

    fn caves_world(seed: i64) -> PolandWorld {
        world(seed).with_own_caves()
    }

    /// The chunks around the origin some column of which has an open cover (by the entrance field alone).
    fn entrance_chunks(caves: &OwnCaves, radius: i32) -> Vec<[i32; 2]> {
        square_spiral(radius).filter(|&[cx, cz]| (0..256).any(|i| caves.open((cx << 4) + (i >> 4), (cz << 4) + (i & 15), 0.0) > 0.0)).collect()
    }

    #[test]
    fn the_noise_is_smooth_and_within_its_range() {
        let n = Noise3::new(Noise::new(7).derive("test"));
        // Gradient noise: zero at the lattice points.
        assert_eq!(n.sample(3.0, -2.0, 11.0), 0.0);
        let (mut low, mut high) = (f64::MAX, f64::MIN);
        for i in 0..20_000 {
            let (x, y, z) = (i as f64 * 0.137 - 900.0, i as f64 * 0.071 + 13.0, i as f64 * -0.093 + 400.0);
            let v = n.sample(x, y, z);
            low = low.min(v);
            high = high.max(v);
            assert!((n.sample(x + 1e-4, y - 1e-4, z + 1e-4) - v).abs() < 1e-3, "a jump at {x} {y} {z}");
        }
        assert!(low < -0.6 && low >= -1.05 && high > 0.6 && high <= 1.05, "range {low}..{high}");
        assert_ne!(Noise3::new(Noise::new(8).derive("test")).sample(0.3, 0.4, 0.5), n.sample(0.3, 0.4, 0.5));
        assert!(n.fbm(0.3, 0.4, 0.5, 3, 0.5).abs() <= 1.05);
    }

    #[test]
    fn the_caves_keep_the_cover_the_guard_and_the_floor() {
        let w = world(20260523);
        let caves = OwnCaves::new(w.seed());
        let (mut ground, mut carved) = (0u64, 0u64);
        for [cx, cz] in square_spiral(5) {
            let plan = w.chunk(cx, cz, MIN_Y, MAX_Y);
            let inputs = ChunkInputs::new(&w, &plan, &plan.samples, MIN_Y, MAX_Y);
            let c = caves.carve(&w, &plan, MIN_Y, MAX_Y);
            for i in 0..256 {
                let (x, z) = (plan.min_x() + (i as i32 >> 4), plan.min_z() + (i as i32 & 15));
                let top = plan.surface.top(i);
                ground += (top - MIN_Y) as u64;
                let open = caves.open(x, z, inputs.karst[i] as f64) > 0.0;
                for y in MIN_Y..=top {
                    let Some(m) = c.get(i, y) else { continue };
                    if !caves::is_cave(m) {
                        // The finish: a ceiling or a floor of the plan's ground.
                        assert!(matches!(m, Material::SANDSTONE | Material::STONE | Material::GRASS_BLOCK | Material::PODZOL), "{m:?}");
                        continue;
                    }
                    carved += 1;
                    assert!(y >= MIN_Y + FLOOR && y <= inputs.guard[i], "a cave at {x} {y} {z} under the floor or over the guard");
                    assert!(open || top - y >= COVER, "a cave at {x} {y} {z} in the cover of a closed column (top {top})");
                    assert_eq!(m == Material::LAVA, y <= MIN_Y + LAVA_ABOVE_BOTTOM, "the fluid at {x} {y} {z}");
                    assert!(caves::carvable(plan.surface.material(i, y)));
                }
                assert!(!plan.surface.wet(i) || !c.carved(i, top), "the bed of the water at {x} {z} is carved");
            }
        }
        let share = carved as f64 / ground as f64;
        assert!((0.008..0.06).contains(&share), "the caves take {share} of the ground");
    }

    #[test]
    fn the_same_seed_carves_the_same_caves_and_another_seed_others() {
        let w = world(20260523);
        let plan = w.chunk(2, -3, MIN_Y, MAX_Y);
        let changes = |seed: i64| OwnCaves::new(seed).carve(&w, &plan, MIN_Y, MAX_Y).changes().collect::<Vec<_>>();
        let first = changes(20260523);
        assert!(!first.is_empty());
        assert_eq!(first, changes(20260523));
        assert_ne!(first, changes(20260524));
    }

    #[test]
    fn the_caves_of_neighbouring_chunks_meet() {
        let w = world(20260523);
        let caves = OwnCaves::new(w.seed());
        // Deep under the cover, where the tops of the columns do not matter: the caves change from one column to the
        // next across a chunk border as much as they do inside a chunk (walls fall between any two columns), no more.
        let (mut border, mut inside) = ([0u32; 2], [0u32; 2]);
        for [cx, cz] in square_spiral(5) {
            let (a, b) = (w.chunk(cx, cz, MIN_Y, MAX_Y), w.chunk(cx + 1, cz, MIN_Y, MAX_Y));
            let (ca, cb) = (caves.carve(&w, &a, MIN_Y, MAX_Y), caves.carve(&w, &b, MIN_Y, MAX_Y));
            let count = |into: &mut [u32; 2], here: bool, there: bool| match (here, there) {
                (true, true) => into[0] += 1,
                (false, false) => {}
                _ => into[1] += 1,
            };
            for z in 0..16 {
                let (ia, ib) = (15 << 4 | z, z);
                for y in MIN_Y + FLOOR..a.surface.top(ia).min(b.surface.top(ib)) - 48 {
                    count(&mut border, ca.carved(ia, y), cb.carved(ib, y));
                }
                let (i7, i8) = (7 << 4 | z, 8 << 4 | z);
                for y in MIN_Y + FLOOR..a.surface.top(i7).min(a.surface.top(i8)) - 48 {
                    count(&mut inside, ca.carved(i7, y), ca.carved(i8, y));
                }
            }
        }
        assert!(border[0] > 500 && inside[0] > 500, "too few caves to tell: {border:?} {inside:?}");
        let rate = |c: [u32; 2]| c[1] as f64 / c[0] as f64;
        assert!(rate(border) < rate(inside) * 1.3 + 0.05, "caves end at chunk borders: {border:?} against {inside:?} inside");
    }

    #[test]
    fn a_plan_carries_the_caves_that_open_its_ground() {
        let w = caves_world(20260523);
        let caves = w.own_caves().expect("the preset asks for caves").clone();
        assert!(world(20260523).own_caves().is_none());
        let mut settings = PolandSettings::PRESET_GAMEPLAY;
        settings.caves = false;
        assert!(PolandWorld::new(1, settings).with_own_caves().own_caves().is_none());
        let (mut opened, mut closed) = (0, 0);
        for [cx, cz] in entrance_chunks(&caves, 40) {
            let plan = w.chunk(cx, cz, MIN_Y, MAX_Y);
            let mask = caves.carve(&w, &plan, MIN_Y, MAX_Y).opened(&plan.surface);
            let habitats = w.habitats(cx, cz, MIN_Y, MAX_Y);
            match &plan.caves {
                Some(carving) => {
                    opened += 1;
                    assert!(mask.iter().any(|&b| b != 0));
                    assert_eq!(carving.opened(&plan.surface), mask);
                    assert_eq!(habitats.cave_opened, mask);
                    let i = (0..256).find(|&i| habitats.cave_opened(i)).expect("an opened column");
                    assert!(carving.solid_top(i) < plan.surface.top(i));
                }
                None => {
                    closed += 1;
                    assert_eq!(mask, [0; 4]);
                    assert!(!habitats.any_cave_opened());
                }
            }
            if opened >= 3 && closed >= 3 {
                break;
            }
        }
        assert!(opened >= 3, "only {opened} chunks with an entrance within 40 chunks of the origin");
        // Away from the entrance areas no plan carries caves, and none opens the ground.
        for [cx, cz] in square_spiral(4) {
            let plan = w.chunk(cx, cz, MIN_Y, MAX_Y);
            if !caves.may_open(&w, &plan) {
                assert!(plan.caves.is_none());
                assert_eq!(caves.carve(&w, &plan, MIN_Y, MAX_Y).opened(&plan.surface), [0; 4]);
            }
        }
    }

    /// Prints what the caves take of the ground around the origin and a slice through them: for tuning by eye
    /// (`cargo test -p pf-horizon-place --release --lib own_caves -- --ignored --nocapture`).
    #[test]
    #[ignore]
    fn print_the_caves_around_the_origin() {
        let w = world(20260523);
        let caves = OwnCaves::new(w.seed());
        let (mut ground, mut carved, mut opened, mut entrance_chunks, mut chunks) = (0u64, 0u64, 0u32, 0u32, 0u32);
        let mut values: Vec<f64> = (0..400).flat_map(|x| (0..400).map(move |z| (x * 5, z * 5))).map(|(x, z)| caves.entrance.fbm(x as f64, z as f64, 180.0, 2, 0.5)).collect();
        values.sort_by(f64::total_cmp);
        for q in [0.5, 0.9, 0.95, 0.97, 0.98, 0.99, 0.995] {
            println!("entrance field quantile {q}: {:.3}", values[(q * values.len() as f64) as usize]);
        }
        let (mut may, mut open_columns) = (0u32, 0u32);
        let mut by_depth = [(0u64, 0u64); 8];
        let started = std::time::Instant::now();
        let mut spent = std::time::Duration::ZERO;
        for [cx, cz] in square_spiral(31) {
            let plan = w.chunk(cx, cz, MIN_Y, MAX_Y);
            may += u32::from(caves.may_open(&w, &plan));
            open_columns += (0..256).filter(|i| caves.open(plan.min_x() + (i >> 4), plan.min_z() + (i & 15), 0.0) > 0.0).count() as u32;
            let t = std::time::Instant::now();
            let c = caves.carve(&w, &plan, MIN_Y, MAX_Y);
            spent += t.elapsed();
            chunks += 1;
            let o = c.opened(&plan.surface);
            let n: u32 = o.iter().map(|b| b.count_ones()).sum();
            opened += n;
            entrance_chunks += u32::from(n > 0);
            for i in 0..256 {
                let top = plan.surface.top(i);
                for y in MIN_Y + 1..=top {
                    let band = (((top - y) / 16) as usize).min(7);
                    by_depth[band].0 += 1;
                    ground += 1;
                    if c.carved(i, y) {
                        by_depth[band].1 += 1;
                        carved += 1;
                    }
                }
            }
        }
        println!("chunks {chunks}, carve {:?} a chunk (all {:?})", spent / chunks, started.elapsed());
        println!("{may} chunks may open, {open_columns} open columns");
        println!("carved {:.2}% of the ground, {opened} opened columns in {entrance_chunks} chunks", 100.0 * carved as f64 / ground as f64);
        for (band, (g, c)) in by_depth.iter().enumerate() {
            println!("  depth {:>3}+: {:.2}%", band * 16, 100.0 * *c as f64 / (*g).max(1) as f64);
        }
        // A slice along X through six chunks at z = 8 and a plan at 30 blocks under the top of the first column.
        let plans: Vec<_> = (0..6).map(|cx| w.chunk(cx, 0, MIN_Y, MAX_Y)).collect();
        let carvings: Vec<_> = plans.iter().map(|p| caves.carve(&w, p, MIN_Y, MAX_Y)).collect();
        let top = plans.iter().map(|p| p.surface.highest()).max().unwrap_or(64);
        for y in (MIN_Y..=top + 1).rev() {
            let line: String = (0..96)
                .map(|x| {
                    let (p, c, i) = (&plans[x >> 4], &carvings[x >> 4], (x & 15) << 4 | 8);
                    if y > p.surface.top(i).max(p.surface.water_top(i)) {
                        ' '
                    } else if y > p.surface.top(i) {
                        '~'
                    } else {
                        match c.get(i, y) {
                            Some(Material::AIR) => '.',
                            Some(Material::LAVA) => 'L',
                            _ => '#',
                        }
                    }
                })
                .collect();
            println!("{y:>4} {line}");
        }
        let level = plans[0].surface.top(8) - 30;
        println!("plan at y = {level}");
        let rows: Vec<Vec<_>> = (0..3).map(|cz| (0..6).map(|cx| w.chunk(cx, cz, MIN_Y, MAX_Y)).collect()).collect();
        for (cz, row) in rows.iter().enumerate() {
            let carvings: Vec<_> = row.iter().map(|p| caves.carve(&w, p, MIN_Y, MAX_Y)).collect();
            for z in 0..16 {
                let line: String = (0..96).map(|x| if carvings[x >> 4].carved((x & 15) << 4 | z, level) { '.' } else { '#' }).collect();
                println!("{:>4} {line}", cz * 16 + z);
            }
        }
    }
}
