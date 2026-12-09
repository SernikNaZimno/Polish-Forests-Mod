//! The Rust port of `WoodPartTexture` (`pf_content::wood`) against the Java class, bit for bit, on the golden file
//! `tests/golden/wood_parts.txt` written by `rust/golden/regen-wood.sh` (`wood.WoodTextureDump`): the wood set table
//! of `WoodSet.java`, the parts, the same deterministic synthetic images (no Minecraft texture) derived for every part
//! and wood set, all 2^24 colors through `derive`, and sweeps of `wood`, `luminance`, `tone` and `ramp`.
use pf_content::wood::{self, Part, WoodSet};
use std::collections::BTreeMap;
use std::path::Path;

const FNV: u64 = 0xcbf2_9ce4_8422_2325;
const PRIME: u64 = 0x0000_0100_0000_01b3;

fn golden() -> Vec<String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/wood_parts.txt");
    std::fs::read_to_string(path).unwrap().lines().map(str::to_string).collect()
}

fn records<'a>(lines: &'a [String], tag: &str) -> Vec<Vec<&'a str>> {
    lines.iter().filter(|l| l.split(' ').next() == Some(tag)).map(|l| l.split(' ').skip(1).collect()).collect()
}

fn hex64(s: &str) -> u64 {
    u64::from_str_radix(s, 16).unwrap()
}

fn sets() -> Vec<WoodSet> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../src/main/java/pl/polishforests/block/WoodSet.java");
    wood::parse_wood_sets(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// The dumper's generator (`WoodTextureDump.Gen`): SplitMix64 seeded by FNV-1a of the name.
struct Gen {
    state: u64,
}

fn mix(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

impl Gen {
    fn new(name: &str) -> Gen {
        let mut h = FNV;
        for b in name.bytes() {
            h ^= b as u64;
            h = h.wrapping_mul(PRIME);
        }
        Gen { state: mix(h) }
    }

    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        mix(self.state)
    }

    fn next_int(&mut self, bound: u32) -> u32 {
        ((self.next() >> 1) % bound as u64) as u32
    }

    fn brown(&mut self) -> u32 {
        let v = self.next_int(256);
        let g = v * (45 + self.next_int(50)) / 100;
        let b = v * (15 + self.next_int(60)) / 100;
        (v << 16) | (g << 8) | b
    }

    fn pixel(&mut self) -> u32 {
        match self.next_int(20) {
            0 => 0,
            1 => (self.next_int(256) << 24) | self.brown(),
            2 => {
                let v = self.next_int(256);
                0xff00_0000 | (v << 16) | (v << 8) | v
            }
            3 => {
                let r = self.next_int(100);
                let g = self.next_int(140);
                let b = 120 + self.next_int(136);
                0xff00_0000 | (r << 16) | (g << 8) | b
            }
            4 => 0xff00_0000 | self.next_int(1 << 24),
            _ => 0xff00_0000 | self.brown(),
        }
    }
}

#[derive(Clone)]
struct Img {
    width: usize,
    height: usize,
    argb: Vec<u32>,
}

fn size(part: Part) -> (usize, usize) {
    match part {
        Part::Sign => (32, 16),
        Part::HangingSign => (64, 32),
        Part::SignScreen => (24, 26),
        Part::Boat => (128, 64),
        Part::ChestBoat => (128, 128),
        _ => (16, 16),
    }
}

fn planks(base: &str) -> Img {
    let mut g = Gen::new(&format!("planks/{base}"));
    let (w, h) = (16, if base == "spruce" { 32 } else { 16 });
    let argb = (0..w * h).map(|_| if g.next_int(10) == 0 { g.pixel() } else { 0xff00_0000 | g.brown() }).collect();
    Img { width: w, height: h, argb }
}

fn part_image(base: &str, part: Part, shared: Option<&Img>) -> Img {
    let mut g = Gen::new(&format!("{base}/{}", part.java_name().to_lowercase()));
    let (w, h) = size(part);
    let mut argb = vec![0; w * h];
    for y in 0..h {
        for x in 0..w {
            let inside = shared.is_some_and(|s| x < s.width && y < s.height);
            argb[y * w + x] = match shared {
                Some(s) if inside && g.next_int(4) != 0 => s.argb[y * s.width + x],
                _ => g.pixel(),
            };
        }
    }
    Img { width: w, height: h, argb }
}

fn part_by_name(name: &str) -> Part {
    *Part::ALL.iter().find(|p| p.java_name() == name).unwrap_or_else(|| panic!("no part {name}"))
}

#[test]
fn the_wood_set_table_and_the_parts_are_javas() {
    let lines = golden();
    let java: Vec<Vec<&str>> = records(&lines, "set");
    let sets = sets();
    assert_eq!(java.len(), sets.len());
    for (j, s) in java.iter().zip(&sets) {
        let palette: Vec<String> = s.palette.iter().map(|c| format!("{c:06x}")).collect();
        assert_eq!(j, &[s.name.as_str(), s.prefix.as_str(), s.planks_base.as_str(), s.parts_base(), palette.join(",").as_str()]);
    }
    let parts = records(&lines, "part");
    assert_eq!(parts.len(), Part::ALL.len());
    for (j, p) in parts.iter().zip(Part::ALL) {
        let kind = format!("{:?}", p.kind()).to_uppercase();
        let shared = p.shared().map_or("-", Part::java_name);
        let own = p.kind().own_file().to_string();
        assert_eq!(j, &[p.java_name(), kind.as_str(), shared, own.as_str(), p.path("w").as_str()]);
    }
}

#[test]
fn every_part_of_every_set_is_javas_bit_for_bit() {
    let lines = golden();
    let sets = sets();
    // The synthetic inputs, the same as the dumper's.
    let mut planks_of = BTreeMap::new();
    let mut inputs: BTreeMap<(String, Part), Img> = BTreeMap::new();
    for r in records(&lines, "planks") {
        let img = planks(r[0]);
        assert_eq!((img.width, img.height, wood::hash(&img.argb)), (r[1].parse().unwrap(), r[2].parse().unwrap(), hex64(r[3])), "planks {}", r[0]);
        planks_of.insert(r[0].to_string(), img);
    }
    for r in records(&lines, "input") {
        let part = part_by_name(r[1]);
        let shared = part.shared().map(|s| inputs[&(r[0].to_string(), s)].clone());
        let img = part_image(r[0], part, shared.as_ref());
        assert_eq!((img.width, img.height, wood::hash(&img.argb)), (r[2].parse().unwrap(), r[3].parse().unwrap(), hex64(r[4])), "input {} {}", r[0], r[1]);
        inputs.insert((r[0].to_string(), part), img);
    }
    assert_eq!(inputs.len(), 2 * 15);
    // Every part of every set.
    let derived = records(&lines, "derive");
    assert_eq!(derived.len(), sets.len() * Part::ALL.len());
    let mut outputs = BTreeMap::new();
    let mut mismatches = Vec::new();
    for r in &derived {
        let set = sets.iter().find(|s| s.name == r[0]).unwrap();
        let part = part_by_name(r[1]);
        let pl = &planks_of[set.parts_base()];
        let input = &inputs[&(set.parts_base().to_string(), part)];
        let out = match part.shared() {
            None => wood::derive(&input.argb, input.width, input.height, &pl.argb, pl.width, pl.height, &set.palette).unwrap(),
            Some(s) => {
                let sh = &inputs[&(set.parts_base().to_string(), s)];
                wood::derive_shared(&input.argb, input.width, input.height, &sh.argb, sh.width, sh.height, &pl.argb, pl.width, pl.height, &set.palette).unwrap()
            }
        };
        if wood::hash(&out) != hex64(r[4]) {
            mismatches.push(format!("{} {}", r[0], r[1]));
        }
        outputs.insert(format!("{} {}", r[0], r[1]), out);
    }
    assert!(mismatches.is_empty(), "{} of {} outputs differ from Java: {mismatches:?}", mismatches.len(), derived.len());
    // The full images, pixel by pixel.
    let mut images = 0;
    for (i, l) in lines.iter().enumerate() {
        let Some(rest) = l.strip_prefix("image ") else { continue };
        let f: Vec<&str> = rest.split(' ').collect();
        let (w, h): (usize, usize) = (f[2].parse().unwrap(), f[3].parse().unwrap());
        let java: Vec<u32> = lines[i + 1..i + 1 + h].iter().flat_map(|row| row.split(' ').map(|p| u32::from_str_radix(p, 16).unwrap())).collect();
        assert_eq!(java.len(), w * h);
        assert_eq!(outputs[&format!("{} {}", f[0], f[1])], java, "image {} {}", f[0], f[1]);
        images += 1;
    }
    assert_eq!(images, 4);
}

#[test]
fn all_colors_and_the_pixel_functions_are_javas() {
    let lines = golden();
    let sets = sets();
    let all: Vec<u32> = (0..1u32 << 24).map(|i| 0xff00_0000 | i).collect();
    for r in records(&lines, "allcolors") {
        let set = sets.iter().find(|s| s.name == r[0]).unwrap();
        let pl = planks(r[1]);
        let out = wood::derive(&all, 4096, 4096, &pl.argb, pl.width, pl.height, &set.palette).unwrap();
        assert_eq!(wood::hash(&out), hex64(r[2]), "all colors, {} on {}", r[0], r[1]);
    }
    let mut wood_hash = FNV;
    let mut lum_hash = FNV;
    for i in 0..1u32 << 24 {
        let mut c = if i & 0xff == 0x80 { i } else { 0xff00_0000 | i };
        if i & 0xffff == 0x1234 {
            c = i;
        }
        wood_hash ^= u64::from(wood::wood(c));
        wood_hash = wood_hash.wrapping_mul(PRIME);
        lum_hash ^= wood::luminance(c).to_bits();
        lum_hash = lum_hash.wrapping_mul(PRIME);
    }
    assert_eq!(wood_hash, hex64(records(&lines, "woodflags")[0][0]), "wood flags of every color");
    assert_eq!(lum_hash, hex64(records(&lines, "luminance")[0][0]), "luminance of every color");
    const RANGES: [(f64, f64); 11] = [
        (0.0, 255.0),
        (0.0, 0.0),
        (255.0, 255.0),
        (80.0, 160.0),
        (37.5, 201.25),
        (100.0, 100.0),
        (10.299, 250.587),
        (0.0, 128.0),
        (128.0, 255.0),
        (254.9, 255.0),
        (0.5, 254.5),
    ];
    let mut tone_hash = FNV;
    let mut ramp_hash = FNV;
    for s in &sets {
        for (lo, hi) in RANGES {
            for k in 0..=1100 {
                let l = k as f64 * 0.25 - 5.0;
                tone_hash ^= wood::tone(l, lo, hi, &s.palette) as i32 as i64 as u64;
                tone_hash = tone_hash.wrapping_mul(PRIME);
            }
        }
        for k in -50..=1050 {
            ramp_hash ^= wood::ramp(&s.palette, k as f64 / 1000.0) as i32 as i64 as u64;
            ramp_hash = ramp_hash.wrapping_mul(PRIME);
        }
    }
    assert_eq!(tone_hash, hex64(records(&lines, "tone")[0][0]), "tone sweep");
    assert_eq!(ramp_hash, hex64(records(&lines, "ramp")[0][0]), "ramp sweep");
}
