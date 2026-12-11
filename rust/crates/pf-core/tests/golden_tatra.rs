//! Golden test of the planners of the Tatra details (`tatra_plans.txt`, `tatra_sites_<world>.txt`, the "tatra" section of
//! `GoldenDump`, `TatraDump.java`): waterfalls, springs, cave mouths and huts on 60 synthetic grounds, the flow model and
//! the fit of every raw waterfall candidate around an anchor, 300 boulders, and the anchors of two Tatra worlds over a
//! whole massif with `find` and `nearest`. Everything must match exactly.

mod common;

use common::{require, same, Fields};
use pf_core::landscape::{LandscapeModel, LandscapeScale};
use pf_core::tatra::{self, Placement, Read, TerrainView};

/// `TatraDump.View`.
#[derive(Clone, Copy, Debug)]
struct View {
    seed: i64,
    dir_x: i32,
    dir_z: i32,
    step: i32,
    rise: i32,
    base: i32,
    holes: f64,
    lake: i32,
    logs: f64,
    chunk_x: i32,
    chunk_z: i32,
    restricted: bool,
}

impl View {
    fn ground(&self, x: i32, z: i32) -> i32 {
        let ramp = if self.rise == 0 { 0 } else { (x * self.dir_x + z * self.dir_z).div_euclid(self.step) * self.rise };
        let bump = (tatra::unit(self.seed ^ 1, x >> 2, z >> 2) * 3.0) as i32;
        self.base + ramp + bump
    }

    fn trunk(&self, x: i32, y: i32, z: i32) -> bool {
        let t = self.ground(x, z);
        y > t && y <= t + 6 && tatra::unit(self.seed ^ 3, x, z) < self.logs
    }
}

impl TerrainView for View {
    fn top(&mut self, x: i32, z: i32) -> Read<i32> {
        Ok(self.ground(x, z))
    }

    fn solid(&mut self, x: i32, y: i32, z: i32) -> Read<bool> {
        let t = self.ground(x, z);
        if y > t {
            return Ok(false);
        }
        Ok(!(y < t - 3 && tatra::unit(self.seed ^ 2, x * 7 + y, z) < self.holes))
    }

    fn fluid(&mut self, x: i32, y: i32, z: i32) -> Read<bool> {
        let t = self.ground(x, z);
        Ok(t < self.lake && y > t && y <= self.lake && !self.trunk(x, y, z))
    }

    fn writable(&self, x: i32, z: i32) -> bool {
        !self.restricted || (x >> 4) == self.chunk_x && (z >> 4) == self.chunk_z
    }

    fn log(&mut self, x: i32, y: i32, z: i32) -> Read<bool> {
        Ok(self.trunk(x, y, z))
    }
}

fn view(seed: i64, i: i32) -> View {
    let u = |b: i32| tatra::unit(seed, i, b);
    let dirs = [[1, 0], [0, 1], [-1, 0], [0, -1], [1, 1], [-1, 1]];
    let dir = dirs[(u(1) * dirs.len() as f64) as usize];
    let step = 2 + (u(2) * 7.0) as i32;
    let rise = if u(0) < 0.15 { 0 } else { 1 + (u(3) * 9.0) as i32 };
    let base = 60 + (u(4) * 40.0) as i32;
    let holes = if u(5) < 0.3 { 0.08 } else { 0.0 };
    let lake = if u(6) < 0.3 { base + (u(7) * 6.0) as i32 } else { i32::MIN };
    let logs = if u(8) < 0.4 { 0.03 } else { 0.0 };
    let chunk_x = (u(9) * 200.0) as i32 - 100;
    let chunk_z = (u(10) * 200.0) as i32 - 100;
    let restricted = u(11) < 0.5;
    View {
        seed: seed ^ (i as i64).wrapping_mul(0x9E37_79B9),
        dir_x: dir[0],
        dir_z: dir[1],
        step,
        rise,
        base,
        holes,
        lake,
        logs,
        chunk_x,
        chunk_z,
        restricted,
    }
}

fn hash(plan: &[Placement]) -> i64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64 as i64;
    for p in plan {
        for v in [p.x, p.y, p.z, p.piece as i32, p.param] {
            h ^= v as i64;
            h = h.wrapping_mul(0x100_0000_01B3);
        }
    }
    h
}

fn ok<T>(r: Read<T>) -> T {
    r.expect("synthetic grounds have no window")
}

#[test]
fn planners_match_java() {
    let lines = require("tatra_plans.txt");
    let seed: i64 = 0x7A7_2A5EED;
    let mut ours = Vec::new();
    let mut views = Vec::new();
    for i in 0..60 {
        let mut v = view(seed, i);
        views.push(v);
        ours.push(format!(
            "view {i} {} {} {} {} {} {} H {} L {} {} {}",
            v.seed, v.dir_x, v.dir_z, v.step, v.rise, v.base, v.lake, v.chunk_x, v.chunk_z, v.restricted as i32
        ));
        for k in 0..3 {
            let ax = (v.chunk_x << 4) + 4 + (tatra::unit(seed ^ i as i64, k, 1) * 8.0) as i32;
            let az = (v.chunk_z << 4) + 4 + (tatra::unit(seed ^ i as i64, k, 2) * 8.0) as i32;
            let s = seed ^ ((i as i64) * 131 + k as i64);
            let at = format!(" {ax} {az}:");
            ours.push(match ok(tatra::waterfall(&mut v, ax, az, s)) {
                None => format!("W{at} none"),
                Some(p) => format!("W{at} {} {} {} {} {} {} {}", p.x, p.y, p.z, p.fall, p.sources, p.placements.len(), hash(&p.placements)),
            });
            ours.push(match ok(tatra::spring(&mut v, ax, az, s)) {
                None => format!("S{at} none"),
                Some(p) => format!("S{at} {} {} {} {} {} {} {}", p.x, p.y, p.z, p.fall, p.sources, p.placements.len(), hash(&p.placements)),
            });
            ours.push(match ok(tatra::mouth(&mut v, ax, az, s)) {
                None => format!("M{at} none"),
                Some(p) => format!("M{at} {} {} {} {} {} {} {} {}", p.x, p.y, p.z, p.facing, p.length, p.cut, p.placements.len(), hash(&p.placements)),
            });
            ours.push(match ok(tatra::hut(&mut v, ax, az, s)) {
                None => format!("H{at} none"),
                Some(p) => format!("H{at} {} {} {} {} {} {} {}", p.x, p.floor, p.z, p.facing, p.range, p.placements.len(), hash(&p.placements)),
            });
            if k == 0 {
                for lx in ax - 3..=ax + 3 {
                    for lz in az - 3..=az + 3 {
                        for d in 0..4 {
                            if let Some(c) = ok(tatra::waterfall_at(&mut v, lx, lz, d)) {
                                let fits = ok(tatra::fits(&mut v, &c.placements, false));
                                let stray = ok(tatra::stray(&mut v, &c.placements));
                                ours.push(format!(
                                    "C {lx} {lz} {d}: {} {} {} {stray}",
                                    c.placements.len(),
                                    hash(&c.placements),
                                    fits as i32
                                ));
                            }
                        }
                    }
                }
            }
        }
    }
    for i in 0..300i64 {
        let s = seed.wrapping_mul(31).wrapping_add(i);
        let x = (tatra::unit(s, 1, 2) * 2000.0) as i32 - 1000;
        let z = (tatra::unit(s, 3, 4) * 2000.0) as i32 - 1000;
        let top = 60 + (tatra::unit(s, 5, 6) * 100.0) as i32;
        let radius = 1 + (i % 3) as i32;
        let lichens = if i % 2 == 0 { 25 } else { 45 };
        let b = tatra::boulder(s, x, top, z, radius, lichens);
        ours.push(format!("B {s} {x} {top} {z} {radius} {lichens}: {} {}", b.len(), hash(&b)));
    }
    assert_eq!(lines.len(), ours.len(), "line count");
    let (mut found, mut kinds) = (0, [0usize; 5]);
    let mut vi = 0;
    for (n, (java, rust)) in lines.iter().zip(&ours).enumerate() {
        if java.starts_with("view ") {
            // Java prints the doubles with Double.toString: compare them as numbers.
            let mut f = Fields::new(java);
            let words: Vec<&str> = java.split_whitespace().collect();
            let v = views[vi];
            vi += 1;
            assert!(same(words[8].parse().unwrap(), v.holes) && same(words[10].parse().unwrap(), v.logs), "line {n}: {java}");
            let mut g = Fields::new(rust);
            for _ in 0..8 {
                assert_eq!(f.word(), g.word(), "line {n}: {java} / {rust}");
            }
            f.word();
            g.word();
            assert_eq!(f.word(), g.word(), "line {n}");
            f.word();
            g.word();
            assert_eq!(f.rest(), g.rest(), "line {n}: {java} / {rust}");
            continue;
        }
        assert_eq!(java, rust, "line {n}");
        if !java.ends_with("none") {
            let k = match &java[..1] {
                "W" => 0,
                "S" => 1,
                "M" => 2,
                "H" => 3,
                _ => 4,
            };
            kinds[k] += 1;
            found += 1;
        }
    }
    // The grounds must exercise every planner.
    assert!(kinds.iter().all(|&k| k > 0), "kinds {kinds:?}");
    assert!(found > 400, "found {found}");
}

fn sites(file: &str, scale: LandscapeScale, seed: i64) {
    let lines = require(file);
    let m = LandscapeModel::new(seed, scale, 1.0, true);
    let mut massifs = m.tatras(-2_000_000.0, -2_000_000.0, 2_000_000.0, 2_000_000.0);
    massifs.sort_by(|a, b| pf_core::jmath::hypot(a.x, a.z).total_cmp(&pf_core::jmath::hypot(b.x, b.z)));
    let t = massifs[0];
    let mut it = lines.iter();
    let mut f = Fields::new(it.next().unwrap());
    assert_eq!(f.word(), "massif");
    assert!(same(f.f(), t.x) && same(f.f(), t.z) && same(f.f(), t.reach), "massif");
    let half = pf_core::jmath::min(t.reach, 12_000.0);
    let c0x = ((t.x - half) / 16.0).floor() as i32;
    let c1x = ((t.x + half) / 16.0).floor() as i32;
    let c0z = ((t.z - half) / 16.0).floor() as i32;
    let c1z = ((t.z + half) / 16.0).floor() as i32;
    let mut count = [0usize; 4];
    for pd in 0..=1 {
        for cx in c0x..=c1x {
            for cz in c0z..=c1z {
                for s in tatra::in_chunk(&m, cx, cz, pd == 1, None) {
                    let ours = format!("site {pd} {} {} {} {} {}", s.kind.name(), s.x, s.z, s.seed, s.rock.name());
                    assert_eq!(it.next().map(String::as_str), Some(ours.as_str()));
                    count[s.kind as usize] += 1;
                }
            }
        }
    }
    for kind in tatra::Kind::ALL {
        let line = it.next().unwrap();
        let mut f = Fields::new(line);
        assert_eq!(f.word(), "find");
        assert_eq!(f.word(), format!("{}:", kind.name()));
        let ours = tatra::find(&m, kind, t.x + 500.0, t.z - 300.0, t.reach * 2.0, true, None, &|| false);
        match ours {
            None => assert_eq!(f.word(), "none", "{line}"),
            Some([x, z]) => assert!(same(f.f(), x) && same(f.f(), z), "{line}: {x} {z}"),
        }
    }
    for i in 0..40 {
        let x = t.x + (tatra::unit(seed, i, 1) - 0.5) * t.reach;
        let z = t.z + (tatra::unit(seed, i, 2) - 0.5) * t.reach;
        let line = it.next().unwrap();
        let mut f = Fields::new(line);
        assert_eq!(f.word(), "nearest");
        assert!(same(f.f(), x), "{line}");
        let jz: f64 = f.word().trim_end_matches(':').parse().unwrap();
        assert!(same(jz, z), "{line}");
        let ours = match tatra::nearest(&m, x, z, 400.0, true, None) {
            None => "none".to_owned(),
            Some(s) => format!("{} {} {}", s.kind.name(), s.x, s.z),
        };
        assert_eq!(f.rest(), ours, "{line}");
    }
    assert!(it.next().is_none());
    assert!(count.iter().all(|&c| c > 0), "{file}: sites per kind {count:?}");
}

#[test]
fn sites_gameplay_match_java() {
    sites("tatra_sites_gameplay_a.txt", LandscapeScale::GAMEPLAY, 20260927);
}

#[test]
fn sites_realistic_match_java() {
    sites("tatra_sites_realistic_b.txt", LandscapeScale::REALISTIC, -7_316_550_294_015_845_337);
}
