//! The pure tests of the Java mod's `WoodPartTextureTest` on the Rust port (`pf_content::wood`): textures drawn in the
//! test (no vanilla texture), a "door" of brown wood pixels of several brightnesses around and outside the brightness
//! range of a drawn "planks", with gray iron, a blue chain and transparent holes. The palettes are the mod's, read from
//! `WoodSet.java`.
use pf_content::wood::{self, Kind, Part, WoodSet};
use std::collections::HashSet;
use std::path::Path;

const W: usize = 16;
const H: usize = 16;

fn sets() -> Vec<WoodSet> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../src/main/java/pl/polishforests/block/WoodSet.java");
    wood::parse_wood_sets(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn palette(name: &str) -> Vec<u32> {
    sets().into_iter().find(|s| s.name == name).unwrap().palette
}

/// `Math.round` of a non-negative value.
fn round(x: f64) -> u32 {
    (x + 0.5).floor() as u32
}

/// A brown of about this brightness (hue about 30 degrees, saturation about 0.45).
fn brown(v: u32) -> u32 {
    let r = 255.min(round(v as f64 * 1.25));
    let g = 255.min(round(v as f64 * 0.98));
    let b = 255.min(round(v as f64 * 0.68));
    (r << 16) | (g << 8) | b
}

fn argb(a: u32, rgb: u32) -> u32 {
    (a << 24) | rgb
}

/// Planks of brown tones, brightness range about 80 … 160.
fn planks() -> Vec<u32> {
    (0..W * H).map(|i| argb(255, brown(80 + (i as u32 * 37 % 81)))).collect()
}

/// A part: brown wood of brightness 40 … 220, gray iron, a blue chain, transparent holes.
fn part() -> Vec<u32> {
    let mut px = vec![0; W * H];
    for y in 0..H {
        for x in 0..W {
            let i = y * W + x;
            px[i] = if x == 0 && y < 4 {
                0
            } else if x == 15 && y == 8 {
                argb(255, 0x6b6f7a)
            } else if x == 14 && y == 8 {
                argb(255, 0x4060a0)
            } else {
                argb(255, brown(40 + (i as u32 * 11) % 181))
            };
        }
    }
    px
}

fn near(ramp: &HashSet<u32>, rgb: u32) -> bool {
    let ch = |c: u32, s: u32| ((c >> s) & 0xff) as i32;
    ramp.iter().any(|&c| (ch(c, 16) - ch(rgb, 16)).abs() <= 1 && (ch(c, 8) - ch(rgb, 8)).abs() <= 1 && (ch(c, 0) - ch(rgb, 0)).abs() <= 1)
}

#[test]
fn wood_pixels_are_browns_only() {
    assert!(wood::wood(argb(255, brown(100))));
    assert!(wood::wood(argb(255, 0x6b4f2f)));
    assert!(!wood::wood(argb(255, 0x6b6f7a)), "gray iron");
    assert!(!wood::wood(argb(255, 0x6f6f6f)), "gray");
    assert!(!wood::wood(argb(255, 0x4060a0)), "blue chain");
    assert!(!wood::wood(argb(255, 0x40a040)), "green");
    assert!(!wood::wood(argb(0, brown(100))), "transparent");
    assert!(!wood::wood(argb(255, 0x000000)), "black");
}

#[test]
fn wood_takes_the_palette_the_rest_stays() {
    let palette = palette("BEECH");
    let input = part();
    let out = wood::derive(&input, W, H, &planks(), W, H, &palette).unwrap();
    assert_eq!(input.len(), out.len());
    assert_eq!(out, wood::derive(&input, W, H, &planks(), W, H, &palette).unwrap(), "deterministic");
    let ramp: HashSet<u32> = (0..=1000).map(|s| wood::ramp(&palette, s as f64 / 1000.0)).collect();
    let lo = planks().iter().map(|&c| wood::luminance(c)).fold(f64::MAX, f64::min);
    let hi = planks().iter().map(|&c| wood::luminance(c)).fold(0.0, f64::max);
    let mut on_ramp = 0;
    for i in 0..input.len() {
        assert_eq!(input[i] >> 24, out[i] >> 24, "alpha kept at {i}");
        if !wood::wood(input[i]) {
            assert_eq!(input[i], out[i], "non-wood pixel kept at {i}");
            continue;
        }
        let l = wood::luminance(input[i]);
        if l >= lo && l <= hi {
            assert!(near(&ramp, out[i] & 0xffffff), "on the palette ramp at {i}: {:x}", out[i]);
            on_ramp += 1;
        }
    }
    assert!(on_ramp > 50, "wood pixels inside the planks range: {on_ramp}");
    assert_eq!(input[8 * W + 15], out[8 * W + 15]);
    assert_eq!(input[8 * W + 14], out[8 * W + 14]);
    assert_eq!(0, out[0]);
}

#[test]
fn brightness_order_is_kept() {
    let palette = palette("LARCH");
    let input = part();
    let out = wood::derive(&input, W, H, &planks(), W, H, &palette).unwrap();
    let mut idx: Vec<usize> = (0..input.len()).collect();
    idx.sort_by(|&a, &b| wood::luminance(input[a]).total_cmp(&wood::luminance(input[b])));
    let mut previous = -1.0f64;
    for i in idx {
        if wood::wood(input[i]) {
            let l = wood::luminance(out[i]);
            assert!(l >= previous - 1.0, "darker wood stays darker: {l} after {previous}");
            previous = previous.max(l);
        }
    }
    let dark = wood::tone(40.0, 80.0, 160.0, &palette);
    let light = wood::tone(220.0, 80.0, 160.0, &palette);
    assert!(wood::luminance(dark) < wood::luminance(palette[0]));
    assert!(wood::luminance(light) > wood::luminance(palette[palette.len() - 1]));
    assert_eq!(0, wood::tone(0.0, 80.0, 160.0, &palette), "black stays black");
}

#[test]
fn every_species_differs_and_odd_inputs_work() {
    let sets = sets();
    let hashes: HashSet<u64> = sets.iter().map(|s| wood::hash(&wood::derive(&part(), W, H, &planks(), W, H, &s.palette).unwrap())).collect();
    assert_eq!(sets.len(), hashes.len());
    let ash = palette("ASH");
    // A transparent planks base: nothing to measure, the part stays.
    let input = part();
    assert_eq!(input, wood::derive(&input, W, H, &vec![0; W * H], W, H, &ash).unwrap());
    // A planks animation strip counts by its first frame; a part of another size keeps its size.
    let mut strip = vec![argb(255, brown(250)); W * H * 2];
    strip[..W * H].copy_from_slice(&planks());
    assert_eq!(wood::derive(&input, W, H, &planks(), W, H, &ash).unwrap(), wood::derive(&input, W, H, &strip, W, 2 * H, &ash).unwrap());
    let wide = vec![argb(255, brown(120)); 24 * 26];
    let derived = wood::derive(&wide, 24, 26, &planks(), W, H, &ash).unwrap();
    assert_eq!(24 * 26, derived.len());
    assert_ne!(wide[0], derived[0]);
    assert!(wood::derive(&[0; 10], W, H, &planks(), W, H, &ash).is_err());
}

/// A chest boat is recolored only where it equals the boat texture at the same position (the hull).
#[test]
fn the_chest_boat_keeps_its_chest() {
    let boat = part();
    let tall = 2 * H;
    let mut chest_boat = vec![0; W * tall];
    for y in 0..tall {
        for x in 0..W {
            let chest = y >= H || ((4..8).contains(&x) && (4..8).contains(&y));
            chest_boat[y * W + x] = if chest { argb(255, brown(60 + ((x * 7 + y * 13) % 120) as u32)) } else { boat[y * W + x] };
        }
    }
    let palette = palette("BEECH");
    let derived_boat = wood::derive(&boat, W, H, &planks(), W, H, &palette).unwrap();
    let out = wood::derive_shared(&chest_boat, W, tall, &boat, W, H, &planks(), W, H, &palette).unwrap();
    let mut changed = 0;
    for y in 0..tall {
        for x in 0..W {
            let i = y * W + x;
            let hull = y < H && chest_boat[i] == boat[i];
            if hull {
                assert_eq!(derived_boat[i], out[i], "the hull as the boat at {x}, {y}");
                changed += usize::from(out[i] != chest_boat[i]);
            } else {
                assert_eq!(chest_boat[i], out[i], "the chest stays at {x}, {y}");
            }
        }
    }
    assert!(changed > W * H / 2, "recolored hull pixels: {changed}");
    assert_eq!(Part::ChestBoat.shared(), Some(Part::Boat));
    assert_eq!(Part::ChestBoatItem.shared(), Some(Part::BoatItem));
    assert_eq!(Part::Boat.shared(), None);
    assert_eq!(Part::ChestBoat.path("oak"), "textures/entity/chest_boat/oak.png");
    assert_eq!(Part::ChestBoatItem.path("beech"), "item/beech_chest_boat");
    assert!(Kind::Entity.own_file() && Kind::Screen.own_file());
    assert!(!Kind::Item.own_file());
}

#[test]
fn part_paths_and_bases() {
    assert_eq!(Part::DoorTop.path("beech"), "block/beech_door_top");
    assert_eq!(Part::HangingSignItem.path("beech"), "item/beech_hanging_sign");
    assert_eq!(Part::HangingSignScreen.path("oak"), "textures/gui/hanging_signs/oak.png");
    assert_eq!(Part::DoorTop.file("beech"), "textures/block/beech_door_top.png");
    assert_eq!(Part::SignScreen.file("oak"), "textures/gui/signs/oak.png");
    let sets = sets();
    let base = |name: &str| sets.iter().find(|s| s.name == name).unwrap().parts_base().to_string();
    assert_eq!(base("SCOTS_PINE"), "spruce");
    assert_eq!(base("BEECH"), "oak");
    assert_eq!(base("LARCH"), "spruce");
    assert_eq!(sets.len(), 15);
}
