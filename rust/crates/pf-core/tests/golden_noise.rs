//! Golden test of `Noise` against the Java dump (`noise.txt`).

mod common;

use common::{require, same, Fields};
use pf_core::jmath;
use pf_core::landscape::noise_quantile;
use pf_core::noise::{self, Noise};

#[test]
fn gradient_table_is_bit_exact() {
    let (gx, gz) = noise::gradient_table();
    let mut n = 0;
    for line in require("noise.txt").iter().filter(|l| l.starts_with("grad ")) {
        let mut f = Fields::new(line);
        f.word();
        let i = f.u();
        assert!(same(gx[i], f.f()), "GRAD_X[{i}]");
        assert!(same(gz[i], f.f()), "GRAD_Z[{i}]");
        n += 1;
    }
    assert_eq!(n, 16);
}

#[test]
fn salts_hash_like_java_strings() {
    let lines = require("noise.txt");
    let salts: Vec<(i32, String)> = lines
        .iter()
        .filter(|l| l.starts_with("salt "))
        .map(|l| {
            let mut f = Fields::new(l);
            f.word();
            let h = f.i();
            (h, f.rest())
        })
        .collect();
    assert!(salts.len() >= 10);
    for (h, s) in &salts {
        assert_eq!(jmath::string_hash(s), *h, "hash of {s:?}");
    }
}

#[test]
fn derive_and_key_match() {
    let lines = require("noise.txt");
    // Salt list in file order, including the empty one (its line is "salt 0 " and keeps no text).
    let salts: Vec<String> = lines
        .iter()
        .filter(|l| l.starts_with("salt "))
        .map(|l| {
            let mut f = Fields::new(l);
            f.word();
            f.i();
            f.rest()
        })
        .collect();
    let mut derives = 0;
    let mut keys = 0;
    for line in &lines {
        let mut f = Fields::new(line);
        match f.word() {
            "derive" => {
                let seed = f.l();
                let i = f.u();
                assert_eq!(Noise::new(seed).derive(&salts[i]).seed(), f.l(), "derive({seed}, {:?})", salts[i]);
                derives += 1;
            }
            "key" => {
                let (a, b, salt) = (f.l(), f.l(), f.l());
                assert_eq!(noise::key(a, b, salt), f.l());
                keys += 1;
            }
            _ => {}
        }
    }
    assert!(derives > 50 && keys > 100, "{derives} derives, {keys} keys");
}

#[test]
fn samples_match_bit_for_bit() {
    let mut n = 0;
    let mut bad = Vec::new();
    for line in require("noise.txt").iter().filter(|l| l.starts_with("pt ")) {
        let mut f = Fields::new(line);
        f.word();
        let seed = f.l();
        let (x, z) = (f.f(), f.f());
        let nz = Noise::new(seed).derive("stand");
        let s = nz.sample(x / 37.5, z / 37.5);
        let (v, d) = nz.sample_d(x / 41.0, z / 41.0);
        let got = [
            s,
            v,
            d[0],
            d[1],
            nz.at(x, z, 37.5),
            nz.fbm(x, z, 300.0, 5, 0.5),
            nz.ridged(x, z, 900.0, 4, 0.55),
            nz.eroded(x, z, 1_200.0, 6, 0.5),
            nz.eroded_sharp(x, z, 700.0, 5, 0.45, 2.5),
            nz.unit(jmath::floor_long(x), jmath::floor_long(z), 77),
        ];
        let names = ["sample", "sampleD", "d0", "d1", "at", "fbm", "ridged", "eroded", "erodedSharp", "unit"];
        for (k, g) in got.iter().enumerate() {
            let want = f.f();
            if !same(*g, want) {
                bad.push(format!("seed {seed} ({x}, {z}) {}: {g} != {want}", names[k]));
            }
        }
        assert_eq!(nz.hash(jmath::floor_long(x), jmath::floor_long(z)), f.l(), "hash at ({x}, {z})");
        let q = f.f();
        if !same(noise_quantile(s), q) {
            bad.push(format!("quantile({s}): {} != {q}", noise_quantile(s)));
        }
        n += 1;
    }
    assert!(n >= 1000, "{n} points");
    assert!(bad.is_empty(), "{} mismatches, first: {:?}", bad.len(), &bad[..bad.len().min(10)]);
}
