//! Golden test of the per-tree object planners (stage R3a): `TreeShapePlan`, `CrownCover`, `DeadwoodPlan`, `RootPlan`
//! and `CreepingShrubPlan` against `rust/golden/java/golden/TreeDump.java` (tests/golden/tree.txt). The stand map, the
//! ground, the open land and the trunks are the dump's integer functions, repeated here exactly.

mod common;

use common::{Fields, require, same};
use pf_core::habitat::Species;
use pf_core::jmath;
use pf_core::tree::creeping_shrub_plan::{self, Flat, OfTops, ShrubGround, ShrubRequest};
use pf_core::tree::deadwood_plan::{self, DeadwoodRequest, Kind};
use pf_core::tree::root_plan::{self, RootRequest, RootVoxels};
use pf_core::tree::tree_request::UNKNOWN;
use pf_core::tree::tree_shape_plan;
use pf_core::tree::{
    AgeClass, CrownCover, CrownLayer, CrownTerritories, Ground, Open, SplitMemo, StandMap, TreeForm, TreeFormKind,
    TreeRequest, TreeSize, TreeVoxels, Trunks,
};
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

/// `TreeDump.Stands`, with the shared memo of the split surfaces (as a world's stand map) when `memo` is set.
struct Stands {
    seed: i64,
    memo: Option<OnceLock<SplitMemo>>,
}

impl StandMap for Stands {
    fn age_class(&self, x: i32, z: i32) -> AgeClass {
        AgeClass::of(jmath::floor_mod(jmath::floor_div(x as i64, 24) * 2 + jmath::floor_div(z as i64, 24), 3) as usize)
    }

    fn natural(&self, x: i32, z: i32) -> bool {
        jmath::floor_mod(jmath::floor_div(x as i64, 40) + jmath::floor_div(z as i64, 40), 2) == 0
    }

    fn canopy_gap(&self, x: i32, z: i32) -> bool {
        jmath::floor_mod(x.wrapping_mul(7).wrapping_add(z.wrapping_mul(13)) as i64, 97) < 3
    }

    fn split_memo(&self, world_seed: i64) -> Option<&SplitMemo> {
        let m = self.memo.as_ref()?;
        (world_seed == self.seed).then(|| m.get_or_init(|| SplitMemo::new(world_seed)))
    }
}

fn fm(a: i32, b: i32) -> i32 {
    jmath::floor_mod(a as i64, b as i64) as i32
}

fn fd(a: i32, b: i32) -> i32 {
    jmath::floor_div(a as i64, b as i64) as i32
}

fn top(mode: i32, x: i32, z: i32) -> i32 {
    match mode {
        1 => 63,
        2 => 62 + fm(fd(x, 5) + fd(z, 7), 3),
        _ => {
            if fm(fd(x, 9) * 5 + fd(z, 9), 13) == 0 {
                UNKNOWN
            } else {
                60 + fm(fd(x * 3 + z, 8), 7)
            }
        }
    }
}

struct DumpGround(i32);

impl Ground for DumpGround {
    fn top(&self, x: i32, z: i32) -> i32 {
        top(self.0, x, z)
    }

    fn water(&self, x: i32, z: i32) -> bool {
        self.0 >= 2 && fm(x + 2 * z, 13) == 0
    }
}

static GROUNDS: [DumpGround; 4] = [DumpGround(0), DumpGround(1), DumpGround(2), DumpGround(3)];

fn ground(mode: i32) -> Option<&'static dyn Ground> {
    if mode == 0 { None } else { Some(&GROUNDS[mode as usize]) }
}

struct DumpOpen;

impl Open for DumpOpen {
    fn open(&self, x: i32, z: i32) -> bool {
        fm(fd(x, 6) + fd(z, 6) * 3, 5) < 2
    }
}

struct DumpTrunks;

impl Trunks for DumpTrunks {
    fn trunk(&self, x: i32, z: i32) -> bool {
        fm(x * 5 + z * 3, 11) == 0
    }
}

const FNV: i64 = 0xcbf29ce484222325u64 as i64;

fn fnv(h: i64, v: i32) -> i64 {
    (h ^ v as i64).wrapping_mul(0x100000001b3)
}

fn wood_hash(v: &TreeVoxels) -> String {
    let mut h = FNV;
    for i in 0..v.wood_count() {
        for x in [v.wood_x(i), v.wood_y(i), v.wood_z(i), v.radius(i), v.parent(i), v.parent_index(i), v.bark(i)] {
            h = fnv(h, x);
        }
    }
    let mut g = FNV;
    for i in 0..v.leaf_count() {
        for x in [v.leaf_x(i), v.leaf_y(i), v.leaf_z(i), v.leaf_distance(i)] {
            g = fnv(g, x);
        }
    }
    format!(
        "{} {} {} {} {} {}",
        v.wood_count(),
        h,
        v.leaf_count(),
        g,
        v.height().to_bits() as i32,
        if v.suppressed() { 1 } else { 0 }
    )
}

fn full(tag: &str, idx: usize, v: &TreeVoxels) -> Vec<String> {
    let mut out = Vec::new();
    for i in 0..v.wood_count() {
        out.push(format!(
            "{tag}w {idx} {i} {} {} {} {} {} {} {}",
            v.wood_x(i),
            v.wood_y(i),
            v.wood_z(i),
            v.radius(i),
            v.parent(i),
            v.parent_index(i),
            v.bark(i)
        ));
    }
    for i in 0..v.leaf_count() {
        out.push(format!("{tag}l {idx} {i} {} {} {} {}", v.leaf_x(i), v.leaf_y(i), v.leaf_z(i), v.leaf_distance(i)));
    }
    out
}

fn hash_i(a: impl IntoIterator<Item = i32>) -> String {
    let mut h = FNV;
    let mut n = 0;
    for v in a {
        h = fnv(h, v);
        n += 1;
    }
    format!("{n} {h}")
}

fn root_hash(v: &RootVoxels) -> String {
    let mut f = FNV;
    for i in 0..v.flare.len() {
        let p = v.flare[i];
        for x in [
            root_plan::unpack_x(p),
            root_plan::unpack_y(p),
            root_plan::unpack_z(p),
            v.flare_radius[i] as i32,
            v.flare_parent[i] as i32,
            v.flare_parent_index[i],
        ] {
            f = fnv(f, x);
        }
    }
    let mut r = FNV;
    for i in 0..v.root.len() {
        let p = v.root[i];
        for x in [
            root_plan::unpack_x(p),
            root_plan::unpack_y(p),
            root_plan::unpack_z(p),
            v.root_radius[i] as i32,
            v.root_parent[i] as i32,
            v.root_parent_index[i],
            v.root_kind[i] as i32,
        ] {
            r = fnv(r, x);
        }
    }
    let mut d = FNV;
    for &p in &v.dirt {
        for x in [root_plan::unpack_x(p), root_plan::unpack_y(p), root_plan::unpack_z(p)] {
            d = fnv(d, x);
        }
    }
    format!("{} {} {} {} {} {}", v.flare.len(), f, v.root.len(), r, v.dirt.len(), d)
}

/// The expected part of a line after its `|`.
fn after_bar(line: &str) -> &str {
    line.split_once(" | ").expect("a line with results").1
}

struct Check {
    failures: Vec<String>,
    count: HashMap<&'static str, usize>,
}

impl Check {
    fn new() -> Self {
        Check { failures: Vec::new(), count: HashMap::new() }
    }

    fn eq(&mut self, what: &'static str, line: &str, expected: &str, actual: &str) {
        *self.count.entry(what).or_default() += 1;
        if expected != actual {
            self.failures.push(format!("{what}: {line}\n   expected {expected}\n   actual   {actual}"));
        }
    }

    fn full(&mut self, line: &str, expected: Option<&Vec<String>>, actual: Vec<String>) {
        let empty = Vec::new();
        let expected = expected.unwrap_or(&empty);
        let n = expected.len().max(actual.len());
        for i in 0..n {
            let e = expected.get(i).map_or("<none>", String::as_str);
            let a = actual.get(i).map_or("<none>", String::as_str);
            if e != a {
                self.failures.push(format!("full list of {line}\n   first difference at {i}: expected {e}\n   actual {a}"));
                return;
            }
        }
    }

    fn finish(self) {
        eprintln!("checked: {:?}", self.count);
        if !self.failures.is_empty() {
            for f in self.failures.iter().take(25) {
                eprintln!("{f}");
            }
            panic!("{} mismatches", self.failures.len());
        }
    }
}

fn read_form(f: &mut Fields) -> TreeForm {
    let kind = TreeFormKind::of(f.u());
    let lee: f32 = f.word().parse().unwrap();
    TreeForm::new(kind, lee)
}

fn read_f32(f: &mut Fields) -> f32 {
    f.word().parse().unwrap()
}

#[test]
fn tree_planners_match_java() {
    let lines = require("tree.txt");
    let mut fulls: HashMap<String, Vec<String>> = HashMap::new();
    for l in &lines {
        let tag = l.split_whitespace().next().unwrap();
        if matches!(tag, "tw" | "tl" | "dw" | "dl" | "sw" | "sl") {
            let idx = l.split_whitespace().nth(1).unwrap();
            let key = format!("{}{}", &tag[..1], idx);
            fulls.entry(key).or_default().push(l.clone());
        }
    }
    let mut crowns: HashMap<i64, CrownTerritories> = HashMap::new();
    let mut stands: HashMap<i64, Stands> = HashMap::new();
    let mut check = Check::new();
    for l in &lines {
        let mut f = Fields::new(l);
        match f.word() {
            "split" => {
                let seed = f.l();
                let lower = CrownLayer::of(f.u());
                let age = AgeClass::of(f.u());
                let x = f.i();
                let z = f.i();
                let v = f.i();
                check.eq("split", l, &v.to_string(), &tree_shape_plan::split(seed, lower, age, x, z).to_string());
            }
            "tree" => {
                let idx = f.u();
                let species = Species::of(f.u());
                let layer = CrownLayer::of(f.u());
                let age = AgeClass::of(f.u());
                let seed = f.l();
                let x = f.i();
                let y = f.i();
                let z = f.i();
                let mode = f.i();
                let gm = f.i();
                let size = TreeSize::new(read_f32(&mut f), read_f32(&mut f), read_f32(&mut f));
                let form = read_form(&mut f);
                let ct = crowns
                    .entry(seed)
                    .or_insert_with(|| CrownTerritories::new(seed, Arc::new(Stands { seed, memo: None })));
                let st = stands.entry(seed).or_insert_with(|| Stands { seed, memo: Some(OnceLock::new()) });
                let mut session = ct.session();
                let base = TreeRequest::new(species, layer, age, seed, x, y, z)
                    .with_ground(ground(gm))
                    .with_size(size)
                    .with_form(form);
                let (sz, v) = match mode {
                    0 => (tree_shape_plan::size(&base), tree_shape_plan::plan(&base)),
                    1 => {
                        let r = base.with_trunks(Some(&DumpTrunks)).with_stands(Some(&*st));
                        (tree_shape_plan::size(&r), tree_shape_plan::plan(&r))
                    }
                    _ => {
                        let t = session.territory(x, z, None);
                        let view = session.trunks();
                        let r = base
                            .with_territory(Some(&t))
                            .with_trunks(Some(&view))
                            .with_stands(Some(&*st))
                            .with_open(Some(&DumpOpen));
                        (tree_shape_plan::size(&r), tree_shape_plan::plan(&r))
                    }
                };
                let c = CrownCover::of(&v);
                let actual = format!(
                    "{} {} {} {} {} {} {} {} {} {} {}",
                    jd(sz.height),
                    jd(sz.crown_base),
                    jd(sz.crown_radius),
                    jd(sz.base_radius),
                    wood_hash(&v),
                    c.crown_wood,
                    c.bare,
                    c.exposed,
                    c.sparse,
                    if CrownCover::pole(&v) { 1 } else { 0 },
                    CrownCover::open_stem(&v, None)
                );
                let expected = after_bar(l);
                // The sizes are compared by their bits (Java's shortest decimals are not Rust's).
                let mut e = Fields::new(expected);
                let sizes_ok = [sz.height, sz.crown_base, sz.crown_radius, sz.base_radius].iter().all(|&a| same(a, e.f()));
                let rest_e = e.rest();
                let rest_a = actual.split_whitespace().skip(4).collect::<Vec<_>>().join(" ");
                check.eq("tree", l, &format!("{} {rest_e}", sizes_ok), &format!("true {rest_a}"));
                if idx % 25 == 0 {
                    check.full(l, fulls.get(&format!("t{idx}")), full("t", idx, &v));
                }
            }
            "dead" => {
                let idx = f.u();
                let species = Species::of(f.u());
                let kind = Kind::of(f.u());
                let layer = CrownLayer::of(f.u());
                let age = AgeClass::of(f.u());
                let natural = f.b();
                let seed = f.l();
                let x = f.i();
                let y = f.i();
                let z = f.i();
                let gm = f.i();
                let form = TreeFormKind::of(f.u());
                let r = DeadwoodRequest::new(species, kind, layer, age, natural, seed, x, y, z, ground(gm).unwrap(), form);
                let v = deadwood_plan::plan(&r);
                let actual = format!(
                    "{} {} {} {} {} {} {} {} {}",
                    v.direction,
                    wood_hash(&v.wood),
                    hash_i(v.soil.iter().copied()),
                    hash_i(v.soil_type.iter().map(|&b| b as i32)),
                    hash_i(v.pit.iter().copied()),
                    hash_i(v.cover.iter().copied()),
                    hash_i(v.cover_type.iter().map(|&b| b as i32)),
                    hash_i(v.cover_wood.iter().copied()),
                    hash_i(v.lying_stem().iter().map(|&i| i as i32))
                );
                check.eq("dead", l, after_bar(l), &actual);
                if idx % 20 == 0 {
                    check.full(l, fulls.get(&format!("d{idx}")), full("d", idx, &v.wood));
                }
            }
            "deaddraw" => {
                let seed = f.l();
                let species = Species::of(f.u());
                let form = TreeFormKind::of(f.u());
                let natural = f.b();
                let x = f.i();
                let z = f.i();
                let expected = f.rest();
                let dt = deadwood_plan::dead_tree(seed, species, form, natural, x, z);
                let stump = expected.split_whitespace().nth(3) == Some("1");
                let st = Stands { seed, memo: None };
                let rq = deadwood_plan::request(seed, species, form, stump, &st, x, 64, z, ground(1).unwrap());
                let actual = format!(
                    "{} {} {} {} {}",
                    dt.map_or(-1, |k| k.ordinal() as i32),
                    deadwood_plan::layer(seed, species, natural, x, z).ordinal(),
                    if deadwood_plan::birch_draw(seed, x, z) { 1 } else { 0 },
                    if stump { 1 } else { 0 },
                    match rq {
                        None => "-1 -1 -1 -1".to_owned(),
                        Some(r) => format!(
                            "{} {} {} {}",
                            r.kind.ordinal(),
                            r.layer.ordinal(),
                            r.age.ordinal(),
                            if r.natural { 1 } else { 0 }
                        ),
                    }
                );
                check.eq("deaddraw", l, &expected, &actual);
            }
            "root" => {
                let _idx = f.u();
                let species = Species::of(f.u());
                let layer = CrownLayer::of(f.u());
                let age = AgeClass::of(f.u());
                let seed = f.l();
                let x = f.i();
                let y = f.i();
                let z = f.i();
                let gm = f.i();
                let base = f.i();
                let peat = f.b();
                let stand = f.b();
                let ct = crowns
                    .entry(seed)
                    .or_insert_with(|| CrownTerritories::new(seed, Arc::new(Stands { seed, memo: None })));
                let mut session = ct.session();
                let view = session.trunks();
                let r = RootRequest {
                    species,
                    layer,
                    age,
                    world_seed: seed,
                    x,
                    y,
                    z,
                    base_radius: base,
                    ground: ground(gm).unwrap(),
                    trunks: if stand { Some(&view) } else { None },
                    kinds: if stand { Some(&view) } else { None },
                    peat,
                };
                let v = root_plan::plan(&r);
                check.eq("root", l, after_bar(l), &root_hash(&v));
            }
            "lat" => {
                let seed = f.l();
                let species = Species::of(f.u());
                let x = f.i();
                let z = f.i();
                let base = f.i();
                let n = f.u();
                let lat = root_plan::laterals(species, CrownLayer::CANOPY, AgeClass::OLD_GROWTH, seed, x, z, base);
                let mut ok = lat.len() == n;
                for v in &lat {
                    for &a in v {
                        ok &= same(a, f.f());
                    }
                }
                check.eq("lat", l, "true", &ok.to_string());
            }
            "shrub" => {
                let idx = f.u();
                let seed = f.l();
                let x = f.i();
                let y = f.i();
                let z = f.i();
                let size = read_f32(&mut f);
                let gm = f.i();
                let tops;
                let g: &dyn ShrubGround = if gm == 0 {
                    &Flat
                } else {
                    tops = OfTops { tops: ground(gm).unwrap(), x, y, z, reach: 4 };
                    &tops
                };
                let v = creeping_shrub_plan::plan(&ShrubRequest { seed, x, y, z, size, ground: g });
                check.eq("shrub", l, after_bar(l), &wood_hash(&v));
                if idx % 10 == 0 {
                    check.full(l, fulls.get(&format!("s{idx}")), full("s", idx, &v));
                }
            }
            _ => {}
        }
    }
    check.finish();
}

/// A double for the comparison line (compared by bits separately).
fn jd(v: f64) -> String {
    format!("{v:?}")
}
