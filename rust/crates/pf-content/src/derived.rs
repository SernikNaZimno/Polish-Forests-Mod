//! Decision D-RH4 (docs/rust-horizon/00-plan.md §6): the wood set textures that the Java client derives at resource
//! load (`DerivedWoodSource`, `DerivedSignScreens`) are derived here at mod build time, on the player's own machine,
//! from the player's own Minecraft 26.3 files: a client jar (`--vanilla-jar`) or a folder of prepared resources
//! (`--vanilla-assets`). The base wood's vanilla textures are read by id, run through [`crate::wood`] (the port of
//! `WoodPartTexture`) and the results go into the local build output only. They are never written into the repository
//! and must not be distributed: the build marks its output as local only.
use crate::files::{ModFiles, Source};
use crate::registry::NAMESPACE;
use crate::wood::{self, Kind, Part, WoodSet};
use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};

/// The notice the output, the manifest and the report carry when the build holds derived textures.
pub const LOCAL_ONLY: &str = "contains textures derived from your own Minecraft files - do not distribute";
/// The notice file written beside the mod folder and inside it.
pub const NOTICE_FILE: &str = "LOCAL-ONLY-DO-NOT-DISTRIBUTE.txt";

/// Where the player's vanilla textures are read from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VanillaSource {
    /// A Minecraft 26.3 client jar.
    Jar(PathBuf),
    /// A folder holding `assets/minecraft/textures/...` (Horizon's prepared resources root, or an unpacked client jar).
    Dir(PathBuf),
}

impl VanillaSource {
    pub fn describe(&self) -> String {
        match self {
            VanillaSource::Jar(p) => format!("client jar `{}`", p.display()),
            VanillaSource::Dir(p) => format!("resources folder `{}`", p.display()),
        }
    }
}

/// An open source of vanilla files, read by their path in the jar (`assets/minecraft/textures/block/oak_door_top.png`).
pub enum VanillaFiles {
    Jar(Box<zip::ZipArchive<std::fs::File>>),
    Dir(PathBuf),
}

impl VanillaFiles {
    pub fn open(source: &VanillaSource) -> Result<VanillaFiles, String> {
        match source {
            VanillaSource::Jar(p) => {
                let file = std::fs::File::open(p).map_err(|e| format!("{}: {e}", p.display()))?;
                let zip = zip::ZipArchive::new(file).map_err(|e| format!("{}: {e}", p.display()))?;
                Ok(VanillaFiles::Jar(Box::new(zip)))
            }
            VanillaSource::Dir(p) => {
                // The root holding assets/, or the assets/ folder itself.
                if p.join("assets/minecraft").is_dir() {
                    Ok(VanillaFiles::Dir(p.clone()))
                } else if p.join("minecraft/textures").is_dir() {
                    Ok(VanillaFiles::Dir(p.parent().map(Path::to_path_buf).unwrap_or_default()))
                } else {
                    Err(format!("{}: no assets/minecraft/ in the folder (pass the prepared resources root)", p.display()))
                }
            }
        }
    }

    /// The bytes of a vanilla file, `None` when it is not there.
    pub fn read(&mut self, path: &str) -> Result<Option<Vec<u8>>, String> {
        match self {
            VanillaFiles::Jar(zip) => match zip.by_name(path) {
                Ok(mut f) => {
                    let mut b = Vec::new();
                    f.read_to_end(&mut b).map_err(|e| format!("{path}: {e}"))?;
                    Ok(Some(b))
                }
                Err(zip::result::ZipError::FileNotFound) => Ok(None),
                Err(e) => Err(format!("{path}: {e}")),
            },
            VanillaFiles::Dir(root) => {
                let file = root.join(path);
                if file.is_file() { std::fs::read(&file).map(Some).map_err(|e| format!("{}: {e}", file.display())) } else { Ok(None) }
            }
        }
    }
}

/// An image of ARGB pixels, row by row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Image {
    pub width: usize,
    pub height: usize,
    pub argb: Vec<u32>,
}

/// Decodes a PNG to ARGB (as `NativeImage.read` gives it: palettes and low bit depths expanded, 16 bits cut to their
/// high byte, gray as equal RGB, no alpha as 255).
pub fn decode_png(bytes: &[u8]) -> Result<Image, String> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().map_err(|e| e.to_string())?;
    let size = reader.output_buffer_size().ok_or("image too large")?;
    let mut buf = vec![0; size];
    let info = reader.next_frame(&mut buf).map_err(|e| e.to_string())?;
    if info.bit_depth != png::BitDepth::Eight {
        return Err(format!("unexpected bit depth {:?}", info.bit_depth));
    }
    let (width, height) = (info.width as usize, info.height as usize);
    let channels = match info.color_type {
        png::ColorType::Grayscale => 1,
        png::ColorType::GrayscaleAlpha => 2,
        png::ColorType::Rgb => 3,
        png::ColorType::Rgba => 4,
        png::ColorType::Indexed => return Err("palette not expanded".into()),
    };
    let mut argb = Vec::with_capacity(width * height);
    for y in 0..height {
        let row = &buf[y * info.line_size..y * info.line_size + width * channels];
        for px in row.chunks_exact(channels) {
            let (r, g, b, a) = match channels {
                1 => (px[0], px[0], px[0], 255),
                2 => (px[0], px[0], px[0], px[1]),
                3 => (px[0], px[1], px[2], 255),
                _ => (px[0], px[1], px[2], px[3]),
            };
            argb.push((a as u32) << 24 | (r as u32) << 16 | (g as u32) << 8 | b as u32);
        }
    }
    Ok(Image { width, height, argb })
}

/// Encodes ARGB pixels as an 8-bit RGBA PNG (the same pixels give the same bytes).
pub fn encode_png(img: &Image) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut out, img.width as u32, img.height as u32);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mut w = enc.write_header().map_err(|e| e.to_string())?;
        let mut data = Vec::with_capacity(img.argb.len() * 4);
        for &p in &img.argb {
            data.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, p as u8, (p >> 24) as u8]);
        }
        w.write_image_data(&data).map_err(|e| e.to_string())?;
        w.finish().map_err(|e| e.to_string())?;
    }
    Ok(out)
}

/// What became of one derived texture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Derived and placed in the mod (size and [`wood::hash`] of the pixels).
    Derived { width: usize, height: usize, hash: u64 },
    /// The mod already has its own file there (as a resource pack's own texture in Java, nothing derived).
    OwnFile,
    /// A base texture is not in the vanilla files: the texture stays missing.
    Missing(String),
    /// The base could not be read or derived.
    Failed(String),
    /// No place in a content mod (why).
    Unplaceable(&'static str),
}

/// One derived texture of a wood set.
#[derive(Clone, Debug)]
pub struct Texture {
    pub set: String,
    pub part: Part,
    /// Vanilla's texture of the part, in the jar (`assets/minecraft/textures/block/oak_door_top.png`).
    pub base: String,
    /// Where it goes in the mod (`assets/polishforests/textures/block/ash_door_top.png`), `None` when it cannot go
    /// anywhere.
    pub dest: Option<String>,
    pub outcome: Outcome,
}

/// The derivation of a build.
#[derive(Clone, Debug)]
pub struct Derivation {
    pub source: VanillaSource,
    pub textures: Vec<Texture>,
}

impl Derivation {
    pub fn derived(&self) -> impl Iterator<Item = &Texture> {
        self.textures.iter().filter(|t| matches!(t.outcome, Outcome::Derived { .. }))
    }

    /// Whether the screen texture of a part (`SignScreen`, `HangingSignScreen`) of a set is in the mod.
    pub fn has_screen(&self, set: &str, part: Part) -> bool {
        self.textures.iter().any(|t| t.set == set && t.part == part && matches!(t.outcome, Outcome::Derived { .. } | Outcome::OwnFile))
    }
}

/// Why the boat entity textures have no place in a content mod.
pub const ENTITY_UNPLACEABLE: &str = "a content mod cannot declare boat entity types (only minecraft:snowball copies, docs/mods.md); the boat items place the template's oak boat entity, which draws vanilla's oak texture";

/// The file of a part's texture of a wood in the jar's or the mod's assets (`DerivedWoodSource.file`).
pub fn asset(namespace: &str, part: Part, wood: &str) -> String {
    format!("assets/{namespace}/{}", part.file(wood))
}

/// The vanilla planks texture of a set (`DerivedWoodSource.planksFile`).
pub fn planks_asset(set: &WoodSet) -> String {
    format!("assets/minecraft/textures/block/{}.png", set.planks_base)
}

/// Derives every part of every set from the vanilla files and adds the results to `files`. A part whose file the
/// mod already has keeps it; a missing base leaves the texture missing; the entity textures have no place.
pub fn derive_all(vanilla: &mut VanillaFiles, source: &VanillaSource, sets: &[WoodSet], files: &mut ModFiles) -> Result<Derivation, String> {
    let mut cache: BTreeMap<String, Option<Result<Image, String>>> = BTreeMap::new();
    let mut load = |vanilla: &mut VanillaFiles, path: &str| -> Result<Option<Result<Image, String>>, String> {
        if !cache.contains_key(path) {
            let img = vanilla.read(path)?.map(|b| decode_png(&b).map_err(|e| format!("{path}: {e}")));
            cache.insert(path.to_string(), img);
        }
        Ok(cache[path].clone())
    };
    let mut textures = Vec::new();
    for set in sets {
        for part in Part::ALL {
            let base = asset("minecraft", part, set.parts_base());
            if part.kind() == Kind::Entity {
                textures.push(Texture { set: set.prefix.clone(), part, base, dest: None, outcome: Outcome::Unplaceable(ENTITY_UNPLACEABLE) });
                continue;
            }
            let dest = asset(NAMESPACE, part, &set.prefix);
            if files.contains(&dest) {
                textures.push(Texture { set: set.prefix.clone(), part, base, dest: Some(dest), outcome: Outcome::OwnFile });
                continue;
            }
            let planks_path = planks_asset(set);
            let shared_path = part.shared().map(|s| asset("minecraft", s, set.parts_base()));
            let input = load(vanilla, &base)?;
            let planks = load(vanilla, &planks_path)?;
            let shared = match &shared_path {
                Some(p) => Some(load(vanilla, p)?),
                None => None,
            };
            let missing: Vec<&str> = [(&input, base.as_str()), (&planks, planks_path.as_str())]
                .into_iter()
                .chain(shared.as_ref().zip(shared_path.as_deref()))
                .filter(|(img, _)| img.is_none())
                .map(|(_, p)| p)
                .collect();
            let outcome = if !missing.is_empty() {
                Outcome::Missing(format!("not in the vanilla files: {}", missing.join(", ")))
            } else {
                let result = (|| -> Result<Image, String> {
                    let input = input.clone().expect("present")?;
                    let planks = planks.clone().expect("present")?;
                    let argb = match shared.clone().map(|s| s.expect("present")) {
                        None => wood::derive(&input.argb, input.width, input.height, &planks.argb, planks.width, planks.height, &set.palette)?,
                        Some(s) => {
                            let s = s?;
                            wood::derive_shared(&input.argb, input.width, input.height, &s.argb, s.width, s.height, &planks.argb, planks.width, planks.height, &set.palette)?
                        }
                    };
                    Ok(Image { width: input.width, height: input.height, argb })
                })();
                match result.and_then(|img| encode_png(&img).map(|png| (img, png))) {
                    Ok((img, png)) => {
                        files.insert(dest.clone(), Source::Bytes(png))?;
                        Outcome::Derived { width: img.width, height: img.height, hash: wood::hash(&img.argb) }
                    }
                    Err(e) => Outcome::Failed(e),
                }
            };
            textures.push(Texture { set: set.prefix.clone(), part, base, dest: Some(dest), outcome });
        }
    }
    Ok(Derivation { source: source.clone(), textures })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png_of(img: &Image) -> Vec<u8> {
        encode_png(img).unwrap()
    }

    #[test]
    fn png_round_trip_keeps_argb() {
        let img = Image { width: 3, height: 2, argb: vec![0x00000000, 0xff123456, 0x80abcdef, 0xffffffff, 0x01000000, 0xfe7f7f7f] };
        let bytes = png_of(&img);
        assert_eq!(decode_png(&bytes).unwrap(), img);
        assert_eq!(bytes, png_of(&img), "deterministic");
    }

    #[test]
    fn png_gray_and_rgb_expand() {
        let mut out = Vec::new();
        {
            let mut enc = png::Encoder::new(&mut out, 2, 1);
            enc.set_color(png::ColorType::Grayscale);
            enc.set_depth(png::BitDepth::Eight);
            let mut w = enc.write_header().unwrap();
            w.write_image_data(&[0x10, 0xf0]).unwrap();
        }
        assert_eq!(decode_png(&out).unwrap().argb, [0xff101010, 0xfff0f0f0]);
        let mut out = Vec::new();
        {
            let mut enc = png::Encoder::new(&mut out, 1, 1);
            enc.set_color(png::ColorType::Rgb);
            enc.set_depth(png::BitDepth::Sixteen);
            let mut w = enc.write_header().unwrap();
            w.write_image_data(&[0x12, 0x34, 0x56, 0x78, 0x9a, 0xbc]).unwrap();
        }
        assert_eq!(decode_png(&out).unwrap().argb, [0xff12569a]);
    }

    /// A folder of synthetic "vanilla" textures: every part is derived, placed at its mod path, the entity textures
    /// have no place, a file the mod has stays, and a missing base is reported.
    #[test]
    fn derives_from_a_folder_of_synthetic_textures() {
        let dir = std::env::temp_dir().join(format!("pf-content-derive-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let brown = |v: u32| 0xff00_0000 | (v << 16) | ((v * 3 / 4) << 8) | (v / 2);
        let planks = Image { width: 2, height: 2, argb: vec![brown(80), brown(120), brown(160), brown(100)] };
        let part = Image { width: 2, height: 1, argb: vec![brown(130), 0xff6b6f7a] };
        let write = |rel: &str, img: &Image| {
            let p = dir.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, png_of(img)).unwrap();
        };
        write("assets/minecraft/textures/block/oak_planks.png", &planks);
        for p in Part::ALL {
            if p != Part::Shelf {
                write(&asset("minecraft", p, "oak"), &part);
            }
        }
        let set = WoodSet { name: "ASH".into(), prefix: "ash".into(), planks_base: "oak_planks".into(), palette: vec![0x8f7b58, 0xb19c76, 0xd6c29b] };
        let source = VanillaSource::Dir(dir.clone());
        let mut vanilla = VanillaFiles::open(&source).unwrap();
        let mut files = ModFiles::default();
        files.insert("assets/polishforests/textures/item/ash_door.png".into(), Source::Bytes(vec![1])).unwrap();
        let d = derive_all(&mut vanilla, &source, std::slice::from_ref(&set), &mut files).unwrap();
        assert_eq!(d.textures.len(), 15);
        assert_eq!(d.derived().count(), 15 - 2 - 1 - 1);
        let by = |p: Part| d.textures.iter().find(|t| t.part == p).unwrap();
        assert!(matches!(by(Part::Shelf).outcome, Outcome::Missing(_)));
        assert_eq!(by(Part::DoorItem).outcome, Outcome::OwnFile);
        assert!(matches!(by(Part::Boat).outcome, Outcome::Unplaceable(_)));
        assert_eq!(by(Part::SignScreen).dest.as_deref(), Some("assets/polishforests/textures/gui/signs/ash.png"));
        assert_eq!(by(Part::DoorTop).dest.as_deref(), Some("assets/polishforests/textures/block/ash_door_top.png"));
        assert!(d.has_screen("ash", Part::HangingSignScreen));
        let out = decode_png(&files.read("assets/polishforests/textures/block/ash_door_top.png").unwrap()).unwrap();
        let expected = wood::derive(&part.argb, 2, 1, &planks.argb, 2, 2, &set.palette).unwrap();
        assert_eq!(out.argb, expected);
        assert_ne!(out.argb[0], part.argb[0], "the wood pixel is recolored");
        assert_eq!(out.argb[1], part.argb[1], "the iron stays");
        // The chest boat item shares the boat item's pixels: here the same image, so derived the same.
        let chest = decode_png(&files.read("assets/polishforests/textures/item/ash_chest_boat.png").unwrap()).unwrap();
        assert_eq!(chest.argb, expected);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
