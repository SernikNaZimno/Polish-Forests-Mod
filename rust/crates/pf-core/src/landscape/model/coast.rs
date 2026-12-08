//! The coast of `LandscapeModel`: sea floor, beach, foredune and gray dunes, cliffs, lagoons and their river deltas.

use super::{Blend, LandscapeModel};
use crate::jmath;
use crate::landscape::quantile::noise_quantile;
use crate::landscape::types::LandscapeType;
use crate::noise::{lerp, smoothstep};
use std::f64::consts::PI;

pub(super) const COAST_CLIFF_Q0: f64 = 0.62;
pub(super) const COAST_CLIFF_Q1: f64 = 0.78;
pub(super) const COAST_LOW_BASE: f64 = 1.5;
/// The low hinterland reaches the compressed relief at this distance from the sea (m·meso).
pub const COAST_LOW_END: f64 = 6_000.0;
pub(super) const COAST_FOREDUNE: f64 = 130.0;
pub(super) const COAST_GRAY_END: f64 = 420.0;
pub(super) const COAST_LAGOON_START: f64 = 300.0;
pub(super) const DUNE_BAND: f64 = 800.0;
pub(super) const DUNE_VARY_0: f64 = 0.7;
pub(super) const DUNE_VARY_1: f64 = 0.95;
pub(super) const BEACH_VAR: f64 = 0.8;
pub(super) const BEACH_WAVE: f64 = 700.0;
pub(super) const FOREDUNE_WIDTH_VAR: f64 = 0.4;
pub(super) const FOREDUNE_WIDTH_WAVE: f64 = 500.0;
pub(super) const FOREDUNE_CREST: f64 = 0.49;
pub(super) const FOREDUNE_CREST_VAR: f64 = 0.1;
pub(super) const FOREDUNE_CREST_WAVE: f64 = 400.0;
pub(super) const FOREDUNE_HEIGHT_WAVE: f64 = 600.0;
pub(super) const SADDLE_WAVE: f64 = 220.0;
pub(super) const SADDLE_0: f64 = 0.05;
pub(super) const SADDLE_1: f64 = 0.3;
pub(super) const SADDLE_DEPTH: f64 = 0.75;
pub(super) const GRAY_END_VAR: f64 = 0.25;
pub(super) const GRAY_END_WAVE: f64 = 700.0;
pub(super) const GRAY_HUMMOCK_WAVE: f64 = 160.0;
pub(super) const GRAY_HUMMOCK_0: f64 = -0.35;
pub(super) const GRAY_HUMMOCK_1: f64 = 0.25;
pub(super) const GRAY_HUMMOCK_BASE: f64 = 0.45;
pub(super) const LAGOON_CUT_COLUMN_0: f64 = 3.0;
pub(super) const LAGOON_CUT_COLUMN_1: f64 = 9.0;
pub(super) const COAST_LAGOON_0: f64 = 0.32;
pub(super) const COAST_LAGOON_MID: f64 = 0.345;
pub(super) const COAST_LAGOON_RAMP: f64 = 900.0;
pub(super) const COAST_LAGOON_MIN_SLOPE: f64 = 0.3;
pub(super) const COAST_LAGOON_END_AMP: f64 = 1.0;
pub(super) const LAGOON_RELIEF_SHIFT: f64 = 0.3;
pub(super) const COAST_LAGOON_DEPTH: f64 = 6.0;
pub(super) const LAGOON_SHORE_AMP: f64 = 0.7;
pub(super) const LAGOON_SHORE_WAVE: f64 = 2_000.0;
pub(super) const LAGOON_SHORE_MIN_WAVE: f64 = 100.0;
pub(super) const LAGOON_SHORE_IN: f64 = 0.5;
pub(super) const LAGOON_SHORE_FADE: f64 = 1.5;
pub(super) const LAGOON_SHORE_FADE_END: f64 = 3.0;
pub(super) const LAGOON_SHORE_RISE: f64 = 0.35;
pub(super) const DELTA_FRONT_SHARE: f64 = 0.25;
pub(super) const DELTA_FRONT_RUN: f64 = 4.0;
pub(super) const DELTA_TOP: f64 = 0.8;
pub(super) const DELTA_NOISE: f64 = 0.25;
pub(super) const DELTA_LOBE_WAVE: f64 = 0.75;
pub(super) const DELTA_LOBE_2: f64 = 0.10;
pub(super) const DELTA_LOBE_3: f64 = 0.08;
pub(super) const DELTA_LOBE_4: f64 = 0.06;
pub(super) const DELTA_EXTENT_MAX: f64 = 3_000.0;

/// `LandscapeModel.deltaExtent`: distance from a mouth beyond which a delta lobe changes nothing.
pub(crate) fn delta_extent(half: f64, reach: f64) -> f64 {
    let size = jmath::min(half, reach);
    jmath::max(half, reach) * delta_shape_bound() + DELTA_FRONT_SHARE * size + DELTA_FRONT_RUN * COAST_LAGOON_DEPTH + 1.0
}

/// `LandscapeModel.deltaScaleToFit`: factor (at most 1) scaling a lobe so that its extent fits in `room`.
pub(crate) fn delta_scale_to_fit(half: f64, reach: f64, room: f64) -> f64 {
    if delta_extent(half, reach) <= room {
        return 1.0;
    }
    let size = jmath::min(half, reach);
    let max = jmath::max(half, reach);
    (room - 1.0 - DELTA_FRONT_RUN * COAST_LAGOON_DEPTH) / (delta_shape_bound() * max + DELTA_FRONT_SHARE * size)
}

fn delta_shape_bound() -> f64 {
    (1.0 + DELTA_NOISE) * (1.0 + DELTA_LOBE_2 + DELTA_LOBE_3 + DELTA_LOBE_4)
}

impl LandscapeModel {
    pub(super) fn beach_width(&self) -> f64 {
        60.0 * self.local
    }

    /// Coast shape (`shapeCoast`): `h` the terrain from the types, `d` the coast distance, `cliff` the cliff share.
    pub(super) fn shape_coast(&self, h: f64, d: f64, x: f64, z: f64, cliff: f64) -> f64 {
        let meso = self.meso;
        let local = self.local;
        let band = 25_000.0 * meso;
        if d >= band {
            return h;
        }
        if d < 0.0 {
            return -self.sea_depth(-d);
        }
        let hl = h * (0.12 + 0.88 * smoothstep(0.0, band, d));
        let beach = self.beach_width();
        let low = 1.0 - cliff;
        let sand_beach = self.sand_beach(x, z, d, cliff);
        let shore = 2.0 * smoothstep(0.0, jmath::max(beach, sand_beach), d);
        let mut lagoon = 0.0;
        let mut start = 0.0;
        let mut width = 0.0;
        let mut dl = d;
        if low > 0.0 {
            lagoon = self.lagoon_strength(x, z);
            if lagoon > 0.0 {
                start = beach + COAST_LAGOON_START * local;
                width = self.lagoon_width(x, z, lagoon);
                let end = COAST_LOW_END * meso;
                if d > start && d < start + LAGOON_SHORE_FADE_END * width && d < end {
                    let window = smoothstep(start, start + LAGOON_SHORE_IN * width, d)
                        * (1.0 - smoothstep(start + LAGOON_SHORE_FADE * width, start + LAGOON_SHORE_FADE_END * width, d))
                        * (1.0 - smoothstep(end - width, end, d));
                    dl = d - smoothstep(0.0, LAGOON_SHORE_RISE, lagoon) * window * width * LAGOON_SHORE_AMP
                        * self.lagoon_shore.fbm(x, z, LAGOON_SHORE_WAVE * meso, self.lagoon_shore_octaves, 0.5);
                }
            }
        }
        let low_land = jmath::min(
            hl,
            COAST_LOW_BASE + (hl - COAST_LOW_BASE) * smoothstep(beach + COAST_GRAY_END * local, COAST_LOW_END * meso, dl),
        );
        let base = lerp(cliff, low_land, hl);
        let cliff_limit = shore + 2.5 * jmath::max(0.0, d - beach);
        let mut result = jmath::max(jmath::min(base, cliff_limit), shore);
        if low <= 0.0 {
            return result;
        }
        if d < DUNE_BAND * local {
            let vary = smoothstep(DUNE_VARY_0, DUNE_VARY_1, low);
            let saddle = if vary <= 0.0 {
                0.0
            } else {
                vary * smoothstep(SADDLE_0, SADDLE_1, self.coast_dunes.at(x + 5_501.0, z - 6_607.0, SADDLE_WAVE * local))
            };
            let mut w = COAST_FOREDUNE * local;
            if vary > 0.0 {
                w *= 1.0
                    + vary
                        * FOREDUNE_WIDTH_VAR
                        * (0.5 + 0.5 * self.coast_dunes.fbm(x + 3_917.0, z - 1_123.0, FOREDUNE_WIDTH_WAVE * local, 2, 0.5));
            }
            let u = (d - sand_beach) / w;
            if u > 0.0 && u < 1.0 {
                let old = 6.0 + 9.0 * (0.5 + 0.5 * self.coast.at(x, z, 3_000.0 * meso));
                let mut amp = old;
                let mut v = u;
                if vary > 0.0 {
                    let uc = 0.5
                        + vary
                            * (FOREDUNE_CREST - 0.5
                                + FOREDUNE_CREST_VAR * self.coast_dunes.at(x - 7_771.0, z + 2_029.0, FOREDUNE_CREST_WAVE * local));
                    v = if u < uc { 0.5 * u / uc } else { 0.5 + 0.5 * (u - uc) / (1.0 - uc) };
                    let t = jmath::clamp(
                        0.5 + self.coast_dunes.fbm(x + 1_357.0, z + 9_431.0, FOREDUNE_HEIGHT_WAVE * local, 3, 0.5),
                        0.0,
                        1.0,
                    );
                    let crest = (6.0 + 9.0 * t * t * (3.0 - 2.0 * t)) * (1.0 - SADDLE_DEPTH * saddle);
                    amp = lerp(vary, old, crest - 2.0);
                }
                let bump = (PI * v).sin(); // Java Math.sin
                let dune = shore + low * amp * bump * bump;
                let round = 2.0 * bump;
                result = 0.5 * (result + dune + ((result - dune) * (result - dune) + round * round).sqrt());
            }
            let g0 = sand_beach + 0.6 * w;
            let mut g1 = sand_beach + COAST_GRAY_END * local;
            if vary > 0.0 {
                g1 += vary * COAST_GRAY_END * local * GRAY_END_VAR * self.coast_dunes.at(x + 8_123.0, z + 4_567.0, GRAY_END_WAVE * local);
            }
            if d > g0 && d < g1 {
                let env = smoothstep(g0, g0 + 60.0 * local, d) * (1.0 - smoothstep(g1 - 120.0 * local, g1, d));
                let mut hummock = jmath::max(0.0, self.coast.at(x + 3_331.0, z - 1_777.0, 140.0 * local));
                if vary > 0.0 {
                    let hn = self.coast_dunes.fbm(x + 3_331.0, z - 1_777.0, GRAY_HUMMOCK_WAVE * local, 2, 0.5);
                    let hill = smoothstep(GRAY_HUMMOCK_0, GRAY_HUMMOCK_1, hn) * jmath::clamp(GRAY_HUMMOCK_BASE + hn, 0.0, 1.0);
                    hummock = lerp(vary, hummock, hill * (1.0 - saddle));
                }
                let height = (2.0 + 6.0 * (0.5 + 0.5 * self.coast.at(x - 2_222.0, z + 4_444.0, 2_000.0 * meso))) * hummock;
                result = jmath::max(result, low_land + low * env * height);
            }
        }
        if lagoon > 0.0 {
            let ragged = 0.18 * width * self.coast.fbm(x - 555.0, z + 777.0, 2_500.0 * meso, 2, 0.5);
            let v = (dl - start + ragged) / jmath::max(1e-6, width);
            if v > 0.0 && v < 1.0 {
                let bowl = (PI * v).sin(); // Java Math.sin
                let f = lagoon
                    * smoothstep(0.0, 0.3, low)
                    * self.lagoon_cut_hinterland(x, z, d, dl, width)
                    * (1.0 - smoothstep(LAGOON_CUT_COLUMN_0, LAGOON_CUT_COLUMN_1, base));
                result = jmath::min(result, result - bowl * f * (jmath::max(0.0, result) + COAST_LAGOON_DEPTH));
            }
        }
        result
    }

    /// Width of the sandy beach (m), varying along a nearly full low shore.
    pub(super) fn sand_beach(&self, x: f64, z: f64, d: f64, cliff: f64) -> f64 {
        let vary = smoothstep(DUNE_VARY_0, DUNE_VARY_1, 1.0 - cliff);
        if vary <= 0.0 || d < 0.0 || d >= DUNE_BAND * self.local {
            return self.beach_width();
        }
        self.beach_width() * (1.0 + vary * BEACH_VAR * self.coast_dunes.fbm(x - 9_001.0, z + 3_003.0, BEACH_WAVE * self.local, 2, 0.5))
    }

    fn lagoon_cut_hinterland(&self, x: f64, z: f64, d: f64, dl: f64, width: f64) -> f64 {
        let a = LAGOON_RELIEF_SHIFT * width;
        let wave = LAGOON_SHORE_WAVE * self.meso;
        let px = x + a * self.lagoon_shore.fbm(x + 4_243.0, z - 8_111.0, wave, 2, 0.5);
        let pz = z + a * self.lagoon_shore.fbm(x - 5_309.0, z + 6_007.0, wave, 2, 0.5);
        let b = self.blend(px, pz);
        let cliff = self.cliff_shore(px, pz, &b);
        let hl = self.elevation(&b, px, pz) * (0.12 + 0.88 * smoothstep(0.0, 25_000.0 * self.meso, d));
        let low_land = jmath::min(
            hl,
            COAST_LOW_BASE
                + (hl - COAST_LOW_BASE) * smoothstep(self.beach_width() + COAST_GRAY_END * self.local, COAST_LOW_END * self.meso, dl),
        );
        (1.0 - cliff) * (1.0 - smoothstep(3.0, 6.0, lerp(cliff, low_land, hl)))
    }

    /// Strength of a lagoon along the coast at (x, z), 0–1.
    pub(crate) fn lagoon_strength(&self, x: f64, z: f64) -> f64 {
        let wave = 60_000.0 * self.meso;
        if self.coast.at(x + 999.0, z, wave) <= COAST_LAGOON_0 {
            return 0.0;
        }
        let (n, g) = self.coast.sample_d((x + 999.0) / wave, z / wave);
        if n <= COAST_LAGOON_0 {
            return 0.0;
        }
        let slope = jmath::max((g[0] * g[0] + g[1] * g[1]).sqrt(), COAST_LAGOON_MIN_SLOPE) / wave;
        let ramp = COAST_LAGOON_RAMP * self.meso;
        let mut t = (n - COAST_LAGOON_MID) / slope;
        let amp = COAST_LAGOON_END_AMP * ramp;
        if t.abs() < 0.5 * ramp + amp {
            t += amp * self.lagoon_shore.fbm(x - 6_113.0, z + 2_417.0, LAGOON_SHORE_WAVE * self.meso, self.lagoon_shore_octaves, 0.5);
        }
        smoothstep(-0.5 * ramp, 0.5 * ramp, t) * smoothstep(COAST_LAGOON_0, COAST_LAGOON_0 + 0.01, n)
    }

    /// Whether a lagoon can lie within `radius` m of (x, z).
    pub(crate) fn lagoon_possible(&self, x: f64, z: f64, radius: f64) -> bool {
        let wave = 60_000.0 * self.meso;
        self.coast.at(x + 999.0, z, wave) > COAST_LAGOON_0 - 4.0 * radius / wave
    }

    fn lagoon_width(&self, x: f64, z: f64, lagoon: f64) -> f64 {
        (1_500.0 + 1_500.0 * (0.5 + 0.5 * self.coast.at(x, z, 20_000.0 * self.meso))) * self.meso * (0.5 + 0.5 * lagoon)
    }

    /// Width of the lagoon basin at (x, z) (m), 0 where there is no lagoon.
    pub(crate) fn lagoon_width_at(&self, x: f64, z: f64) -> f64 {
        let lagoon = self.lagoon_strength(x, z);
        if lagoon > 0.0 { self.lagoon_width(x, z, lagoon) } else { 0.0 }
    }

    /// The largest coast distance of lagoon water (m).
    pub(crate) fn lagoon_band(&self) -> f64 {
        self.beach_width() + COAST_LAGOON_START * self.local + 2.0 * 3_000.0 * self.meso
    }

    /// The largest extent of a delta from its mouth (m).
    pub(crate) fn delta_extent_max(&self) -> f64 {
        DELTA_EXTENT_MAX * self.meso
    }

    /// River deltas in a lagoon (`lagoonDelta`): the terrain `surface` raised by the lobes of the mouths near (x, z).
    pub(super) fn lagoon_delta(&self, x: f64, z: f64, surface: f64) -> f64 {
        let mut result = surface;
        for s in self.rivers.segments_near(self, x, z).iter() {
            let m = self.rivers.lagoon_mouth(self, s);
            if m.extent <= 0.0 {
                continue;
            }
            let ex = x - m.x;
            let ez = z - m.z;
            if ex * ex + ez * ez >= m.extent * m.extent {
                continue;
            }
            let along = ex * m.dir_x + ez * m.dir_z;
            let across = ez * m.dir_x - ex * m.dir_z;
            let half = m.half;
            let reach = m.reach;
            let size = jmath::min(half, reach);
            let ua = along / reach;
            let uc = across / half;
            let r = (ua * ua + uc * uc).sqrt();
            let theta = jmath::atan2(uc, ua);
            // Java Math.cos
            let lobes = 1.0
                + DELTA_LOBE_2 * (2.0 * theta + m.phase2).cos()
                + DELTA_LOBE_3 * (3.0 * theta + m.phase3).cos()
                + DELTA_LOBE_4 * (4.0 * theta + m.phase4).cos();
            let edge = lobes * (1.0 + DELTA_NOISE * self.lagoon_shore.fbm(x + 7_919.0, z - 3_571.0, DELTA_LOBE_WAVE * size, 3, 0.5));
            let q = r / edge;
            let rho = (along * along + across * across).sqrt();
            let g = if r > 1e-9 { (q - 1.0) * edge * rho / r } else { -edge * size };
            let top = DELTA_TOP * jmath::clamp(-g / (0.5 * size), 0.0, 1.0);
            let v = if surface >= 0.0 {
                jmath::max(surface, top)
            } else {
                let front = DELTA_FRONT_SHARE * size + DELTA_FRONT_RUN * -surface;
                if g >= front {
                    continue;
                }
                surface + (1.0 - smoothstep(0.0, front, g)) * (top - surface)
            };
            result = jmath::max(result, v);
        }
        result
    }

    /// Share of a high shore with a cliff (0–1) at (x, z).
    pub(super) fn cliff_shore(&self, x: f64, z: f64, b: &Blend) -> f64 {
        let plateau = smoothstep(0.3, 0.7, b.weight(LandscapeType::MORAINE_PLATEAU));
        if plateau <= 0.0 {
            return 0.0;
        }
        let q = noise_quantile(self.coast.at(x - 4_321.0, z + 1_234.0, 30_000.0 * self.meso));
        plateau * smoothstep(COAST_CLIFF_Q0, COAST_CLIFF_Q1, q)
    }

    /// Sea depth (m) at distance `off` from the shore.
    fn sea_depth(&self, off: f64) -> f64 {
        let s = self.meso;
        // Java Math.exp, Math.sin
        let depth = 22.0 * (1.0 - (-off / (2_500.0 * s)).exp()) + 45.0 * smoothstep(12_000.0 * s, 70_000.0 * s, off);
        let bars = if off < 600.0 * s { 0.8 * (off / (90.0 * s) * PI).sin() * (1.0 - off / (600.0 * s)) } else { 0.0 };
        jmath::max(0.2, depth - bars)
    }
}
