//! Shared helpers of the golden tests: reading the files written by `rust/golden/java/golden/GoldenDump.java`.
#![allow(dead_code)]

use pf_core::landscape::{
    ColumnSample, LandscapeType, Region, StandingWaterKind, Substrate, TatraPart, Terrain, WaterKind, Waters,
};
use std::path::PathBuf;

pub fn golden_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/golden").join(name)
}

/// Lines of a golden file without comments; `None` when the file is missing (the test then says how to make it).
pub fn lines(name: &str) -> Option<Vec<String>> {
    let p = golden_path(name);
    let text = std::fs::read_to_string(&p).ok()?;
    Some(text.lines().filter(|l| !l.starts_with('#') && !l.is_empty()).map(str::to_owned).collect())
}

pub fn require(name: &str) -> Vec<String> {
    lines(name).unwrap_or_else(|| panic!("golden file {name} is missing: run `bash rust/golden/regen.sh`"))
}

/// Tokens of a line with typed readers; Java's `Double.toString` output parses back to the same bits.
pub struct Fields<'a> {
    it: std::str::SplitWhitespace<'a>,
}

impl<'a> Fields<'a> {
    pub fn new(line: &'a str) -> Self {
        Fields { it: line.split_whitespace() }
    }

    pub fn word(&mut self) -> &'a str {
        self.it.next().expect("golden line too short")
    }

    pub fn f(&mut self) -> f64 {
        let w = self.word();
        w.parse::<f64>().unwrap_or_else(|_| panic!("bad double {w}"))
    }

    pub fn i(&mut self) -> i32 {
        self.word().parse().unwrap()
    }

    pub fn l(&mut self) -> i64 {
        self.word().parse().unwrap()
    }

    pub fn u(&mut self) -> usize {
        self.word().parse().unwrap()
    }

    pub fn b(&mut self) -> bool {
        self.i() != 0
    }

    pub fn rest(&mut self) -> String {
        self.it.clone().collect::<Vec<_>>().join(" ")
    }
}

/// Equal bits, or both NaN.
pub fn same(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
}

/// A `ColumnSample` as `GoldenDump.append` writes it.
pub fn read_sample(f: &mut Fields) -> ColumnSample {
    let surface = f.f();
    let water_level = f.i();
    let water_kind = WaterKind::of(f.u());
    let kind = LandscapeType::of(f.u());
    let substrate = Substrate::of(f.u());
    let cover_depth = f.f();
    let terrain = Terrain {
        raw_surface: f.f(),
        coast_d: f.f(),
        w_outwash_plain: f.f(),
        w_moraine_plateau: f.f(),
        w_old_glacial_plain: f.f(),
        w_foothills: f.f(),
        w_beskids: f.f(),
        w_coastland: f.f(),
        landform_bits: f.i(),
        convexity: f.f(),
        dune_height: f.f(),
        ridge_profile: f.f(),
        massif: f.f(),
        summit: f.f(),
        cliff_height: f.f(),
        low_shore: f.f(),
        bare_sand_width: f.f(),
        sandiness: f.f(),
        s_bar: f.f(),
        slope: f.f(),
        aspect: f.f(),
        beach_width: f.f(),
        w_tatra: f.f(),
        w_podhale: f.f(),
        tatra_part: TatraPart::of(f.u()),
        rock: match f.i() {
            -1 => None,
            r => Some(Substrate::of(r as usize)),
        },
    };
    let waters = Waters {
        stream_order: f.i(),
        headwaters: f.b(),
        channel_dist: f.f(),
        channel_width: f.f(),
        channel_level: f.f(),
        in_floor: f.b(),
        u: f.f(),
        floor_half_width: f.f(),
        channel_gradient: f.f(),
        convex_bank: f.b(),
        s: f.f(),
        shore_level: f.i(),
        standing_water_kind: StandingWaterKind::of(f.u()),
        ombrotrophic_peat: f.b(),
        lake_id: f.l(),
        standing_water_radius: f.f(),
        floor_channel_dist: f.f(),
        floor_channel_width: f.f(),
        floor_channel_level: f.f(),
        floor_channel_gradient: f.f(),
        soft_channel_level: f.f(),
        floor_fine: f.f(),
    };
    let region = Region { oceanicity: f.f(), mountain_influence: f.f() };
    ColumnSample { surface, water_level, water_kind, kind, substrate, cover_depth, terrain, waters, region }
}

