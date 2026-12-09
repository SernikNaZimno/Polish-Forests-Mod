//! The derived textures of the wood sets' doors, trapdoors, signs, hanging signs, shelves and boats: a 1:1 port of the
//! Java mod's `pl.polishforests.block.WoodPartTexture` with the parts of `PlanksTexture` it uses (`ramp`, `luminance`,
//! `frameHeight`) and the wood set table of `WoodSet` (`planksPalette()`, `planksBase()`, `partsBase()`), read from
//! the Java source.
//!
//! Pure functions on ARGB pixels (`u32`, `0xAARRGGBB`, row by row), bit for bit the Java results: every floating point
//! expression is evaluated in Java's order (no fused multiply-add; Rust never contracts), `Math.round`, `Math.floor`,
//! `Math.max`/`min` and the narrowing casts follow Java (see the helpers below). The golden test
//! (`tests/wood_golden.rs`) checks it against the Java class on synthetic images.
//!
//! A pixel is wood when it is not transparent and a brown: HSV saturation at least [`MIN_SATURATION`], a hue of
//! [`MIN_HUE`]–[`MAX_HUE`] degrees. Wood pixels take the species' planks palette by their brightness measured against
//! the brightness range of the base wood's planks; every other pixel and the alpha stay.

/// Least HSV saturation of a wood pixel (`WoodPartTexture.MIN_SATURATION`).
pub const MIN_SATURATION: f64 = 0.18;
/// Hue range of a wood pixel, degrees.
pub const MIN_HUE: f64 = 10.0;
pub const MAX_HUE: f64 = 60.0;

/// Where a derived texture goes (`WoodPartTexture.Kind`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    Block,
    Item,
    Screen,
    Entity,
}

impl Kind {
    /// Whether the texture is a file of its own, not an atlas sprite.
    pub fn own_file(self) -> bool {
        matches!(self, Kind::Screen | Kind::Entity)
    }
}

/// The derived parts of a wood set (`WoodPartTexture.Part`, same order).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Part {
    DoorTop,
    DoorBottom,
    Trapdoor,
    Sign,
    HangingSign,
    Shelf,
    DoorItem,
    SignItem,
    HangingSignItem,
    SignScreen,
    HangingSignScreen,
    Boat,
    ChestBoat,
    BoatItem,
    ChestBoatItem,
}

impl Part {
    pub const ALL: [Part; 15] = [
        Part::DoorTop,
        Part::DoorBottom,
        Part::Trapdoor,
        Part::Sign,
        Part::HangingSign,
        Part::Shelf,
        Part::DoorItem,
        Part::SignItem,
        Part::HangingSignItem,
        Part::SignScreen,
        Part::HangingSignScreen,
        Part::Boat,
        Part::ChestBoat,
        Part::BoatItem,
        Part::ChestBoatItem,
    ];

    /// The Java enum constant's name (`DOOR_TOP`).
    pub fn java_name(self) -> &'static str {
        match self {
            Part::DoorTop => "DOOR_TOP",
            Part::DoorBottom => "DOOR_BOTTOM",
            Part::Trapdoor => "TRAPDOOR",
            Part::Sign => "SIGN",
            Part::HangingSign => "HANGING_SIGN",
            Part::Shelf => "SHELF",
            Part::DoorItem => "DOOR_ITEM",
            Part::SignItem => "SIGN_ITEM",
            Part::HangingSignItem => "HANGING_SIGN_ITEM",
            Part::SignScreen => "SIGN_SCREEN",
            Part::HangingSignScreen => "HANGING_SIGN_SCREEN",
            Part::Boat => "BOAT",
            Part::ChestBoat => "CHEST_BOAT",
            Part::BoatItem => "BOAT_ITEM",
            Part::ChestBoatItem => "CHEST_BOAT_ITEM",
        }
    }

    pub fn kind(self) -> Kind {
        match self {
            Part::DoorTop | Part::DoorBottom | Part::Trapdoor | Part::Sign | Part::HangingSign | Part::Shelf => Kind::Block,
            Part::DoorItem | Part::SignItem | Part::HangingSignItem | Part::BoatItem | Part::ChestBoatItem => Kind::Item,
            Part::SignScreen | Part::HangingSignScreen => Kind::Screen,
            Part::Boat | Part::ChestBoat => Kind::Entity,
        }
    }

    /// The name of vanilla's texture without its wood (`door_top` in `minecraft:block/oak_door_top`).
    pub fn name(self) -> &'static str {
        match self {
            Part::DoorTop => "door_top",
            Part::DoorBottom => "door_bottom",
            Part::Trapdoor => "trapdoor",
            Part::Sign | Part::SignItem => "sign",
            Part::HangingSign | Part::HangingSignItem => "hanging_sign",
            Part::Shelf => "shelf",
            Part::DoorItem => "door",
            Part::SignScreen => "signs",
            Part::HangingSignScreen => "hanging_signs",
            Part::Boat | Part::BoatItem => "boat",
            Part::ChestBoat | Part::ChestBoatItem => "chest_boat",
        }
    }

    /// The part whose base pixels this part shares (the boat for the chest boat), else `None`.
    pub fn shared(self) -> Option<Part> {
        match self {
            Part::ChestBoat => Some(Part::Boat),
            Part::ChestBoatItem => Some(Part::BoatItem),
            _ => None,
        }
    }

    /// The path of the texture of a wood in its namespace: a sprite id (`block/<wood>_door_top`) or, for a screen or
    /// entity texture, the texture file (`textures/gui/signs/<wood>.png`).
    pub fn path(self, wood: &str) -> String {
        let name = self.name();
        match self.kind() {
            Kind::Block => format!("block/{wood}_{name}"),
            Kind::Item => format!("item/{wood}_{name}"),
            Kind::Screen => format!("textures/gui/{name}/{wood}.png"),
            Kind::Entity => format!("textures/entity/{name}/{wood}.png"),
        }
    }

    /// The file of the texture in a namespace's assets (`textures/block/<wood>_door_top.png`, or the path itself for
    /// an own file): `DerivedWoodSource.file`.
    pub fn file(self, wood: &str) -> String {
        if self.kind().own_file() { self.path(wood) } else { format!("textures/{}.png", self.path(wood)) }
    }
}

// Java's arithmetic helpers.

/// `Math.max(double, double)`: NaN wins, `+0.0` is larger than `-0.0`.
fn java_max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a == 0.0 && b == 0.0 {
        if a.is_sign_negative() { b } else { a }
    } else if a >= b {
        a
    } else {
        b
    }
}

/// `Math.min(double, double)`: NaN wins, `-0.0` is smaller than `+0.0`.
fn java_min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a == 0.0 && b == 0.0 {
        if a.is_sign_negative() { a } else { b }
    } else if a <= b {
        a
    } else {
        b
    }
}

/// `(int) Math.round(double)`: the nearest long, ties towards positive infinity (NaN 0, saturating), then narrowed to
/// its low 32 bits.
fn java_round_int(x: f64) -> i32 {
    if x.is_nan() {
        return 0;
    }
    let f = x.floor();
    // Exact for every finite double (x and its floor share the exponent range).
    let r = if x - f >= 0.5 { f + 1.0 } else { f };
    (r as i64) as i32
}

/// `(int) Math.floor(double)`: saturating, NaN 0 (Rust's `as` does the same).
fn java_floor_int(x: f64) -> i32 {
    x.floor() as i32
}

/// The height of the first frame (`PlanksTexture.frameHeight`): a strip of square frames gives its first square.
pub fn frame_height(width: usize, height: usize) -> usize {
    if height > width && width > 0 && height.is_multiple_of(width) { width } else { height }
}

/// Rec. 601 luma of an ARGB pixel, 0–255 (`PlanksTexture.luminance`).
pub fn luminance(argb: u32) -> f64 {
    let r = ((argb >> 16) & 0xff) as f64;
    let g = ((argb >> 8) & 0xff) as f64;
    let b = (argb & 0xff) as f64;
    0.299 * r + 0.587 * g + 0.114 * b
}

/// The RGB color at `t` (0 dark … 1 light, clamped) on the ramp through the palette (`PlanksTexture.ramp`).
pub fn ramp(palette: &[u32], t: f64) -> u32 {
    let n = palette.len() as i32;
    let pos = java_max(0.0, java_min(1.0, t)) * (n - 1) as f64;
    let i = java_floor_int(pos).min(n - 2);
    let f = pos - i as f64;
    let a = palette[i as usize];
    let b = palette[(i + 1) as usize];
    let ch = |c: u32, shift: u32| ((c >> shift) & 0xff) as f64;
    let r = java_round_int(ch(a, 16) * (1.0 - f) + ch(b, 16) * f);
    let g = java_round_int(ch(a, 8) * (1.0 - f) + ch(b, 8) * f);
    let bl = java_round_int(ch(a, 0) * (1.0 - f) + ch(b, 0) * f);
    ((r << 16) | (g << 8) | bl) as u32
}

/// The hash of an image's pixels (`DerivedPlanksSource.hash`: FNV-1a over the sign-extended ints).
pub fn hash(argb: &[u32]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &p in argb {
        h ^= p as i32 as i64 as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// Whether a pixel is wood: not transparent, a brown.
pub fn wood(argb: u32) -> bool {
    if argb >> 24 == 0 {
        return false;
    }
    let r = ((argb >> 16) & 0xff) as i32;
    let g = ((argb >> 8) & 0xff) as i32;
    let b = (argb & 0xff) as i32;
    let max = r.max(g.max(b));
    let min = r.min(g.min(b));
    if max == 0 || ((max - min) as f64) < MIN_SATURATION * max as f64 {
        return false;
    }
    let h = hue(r, g, b, max, min);
    (MIN_HUE..=MAX_HUE).contains(&h)
}

fn hue(r: i32, g: i32, b: i32, max: i32, min: i32) -> f64 {
    let d = (max - min) as f64;
    let mut h = if max == r {
        ((g - b) as f64 / d) % 6.0
    } else if max == g {
        (b - r) as f64 / d + 2.0
    } else {
        (r - g) as f64 / d + 4.0
    };
    h *= 60.0;
    if h < 0.0 { h + 360.0 } else { h }
}

/// The RGB of a wood pixel of brightness `l` against the planks range `lo … hi` (`WoodPartTexture.tone`).
pub fn tone(l: f64, lo: f64, hi: f64, palette: &[u32]) -> u32 {
    if l < lo {
        let f = if lo > 0.0 { java_max(0.0, l / lo) } else { 0.0 };
        return scale(palette[0], f);
    }
    if l > hi {
        let g = if hi < 255.0 { java_min(1.0, (l - hi) / (255.0 - hi)) } else { 1.0 };
        let c = palette[palette.len() - 1];
        let r = ((c >> 16) & 0xff) as i32;
        let gr = ((c >> 8) & 0xff) as i32;
        let b = (c & 0xff) as i32;
        return ((lift(r, g) << 16) | (lift(gr, g) << 8) | lift(b, g)) as u32;
    }
    ramp(palette, if hi > lo { (l - lo) / (hi - lo) } else { 0.5 })
}

fn scale(rgb: u32, f: f64) -> u32 {
    let r = java_round_int(((rgb >> 16) & 0xff) as f64 * f);
    let g = java_round_int(((rgb >> 8) & 0xff) as f64 * f);
    let b = java_round_int((rgb & 0xff) as f64 * f);
    ((r << 16) | (g << 8) | b) as u32
}

fn lift(c: i32, g: f64) -> i32 {
    java_round_int(c as f64 + (255 - c) as f64 * g)
}

/// The derived part (`WoodPartTexture.derive`): `part` is vanilla's texture of the part (`width × height`), `planks`
/// vanilla's planks of the same wood (`planks_width × planks_height`; an animation strip counts by its first frame);
/// the result has the size of the part.
pub fn derive(
    part: &[u32],
    width: usize,
    height: usize,
    planks: &[u32],
    planks_width: usize,
    planks_height: usize,
    palette: &[u32],
) -> Result<Vec<u32>, String> {
    if part.len() != width * height {
        return Err(format!("part of {} pixels is not {width} x {height}", part.len()));
    }
    let mut lo = f64::MAX;
    let mut hi = -f64::MAX;
    let frame = planks_width * frame_height(planks_width, planks_height);
    for &p in planks.iter().take(frame) {
        if p >> 24 >= 128 {
            let l = luminance(p);
            lo = java_min(lo, l);
            hi = java_max(hi, l);
        }
    }
    let mut out = part.to_vec();
    if lo > hi {
        return Ok(out);
    }
    for (o, &p) in out.iter_mut().zip(part) {
        if wood(p) {
            *o = (p & 0xff00_0000) | tone(luminance(p), lo, hi, palette);
        }
    }
    Ok(out)
}

/// [`derive`] of a part that shares its wood with another part of the same base (`WoodPartTexture.deriveShared`): a
/// pixel is derived only where `shared` (`shared_width × shared_height`) has the same ARGB at the same place.
#[allow(clippy::too_many_arguments)]
pub fn derive_shared(
    part: &[u32],
    width: usize,
    height: usize,
    shared: &[u32],
    shared_width: usize,
    shared_height: usize,
    planks: &[u32],
    planks_width: usize,
    planks_height: usize,
    palette: &[u32],
) -> Result<Vec<u32>, String> {
    if shared.len() != shared_width * shared_height {
        return Err(format!("shared part of {} pixels is not {shared_width} x {shared_height}", shared.len()));
    }
    let mut out = derive(part, width, height, planks, planks_width, planks_height, palette)?;
    for y in 0..height {
        for x in 0..width {
            let i = y * width + x;
            if x >= shared_width || y >= shared_height || shared[y * shared_width + x] != part[i] {
                out[i] = part[i];
            }
        }
    }
    Ok(out)
}

/// A wood set of the Java mod (`WoodSet`): its enum name, id prefix, the vanilla planks its planks and parts derive
/// from, and the planks palette (RGB, dark to light).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WoodSet {
    pub name: String,
    pub prefix: String,
    pub planks_base: String,
    pub palette: Vec<u32>,
}

impl WoodSet {
    /// The vanilla wood whose parts this set's parts derive from (`WoodSet.partsBase()`: `oak`, `spruce`).
    pub fn parts_base(&self) -> &str {
        self.planks_base.strip_suffix("_planks").unwrap_or(&self.planks_base)
    }
}

/// The Java source without comments (string and char literals kept).
fn strip_comments(src: &str) -> String {
    let b = src.as_bytes();
    let mut out = String::with_capacity(src.len());
    let mut i = 0;
    let mut start = 0;
    while i < b.len() {
        match b[i] {
            b'"' | b'\'' => {
                let q = b[i];
                i += 1;
                while i < b.len() && b[i] != q {
                    i += if b[i] == b'\\' { 2 } else { 1 };
                }
                i += 1;
            }
            b'/' if b.get(i + 1) == Some(&b'*') => {
                out.push_str(&src[start..i]);
                let end = src[i + 2..].find("*/").map_or(b.len(), |e| i + 2 + e + 2);
                out.push(' ');
                i = end;
                start = i;
            }
            b'/' if b.get(i + 1) == Some(&b'/') => {
                out.push_str(&src[start..i]);
                i = src[i..].find('\n').map_or(b.len(), |e| i + e);
                start = i;
            }
            _ => i += 1,
        }
    }
    out.push_str(&src[start.min(src.len())..]);
    out
}

/// Splits `s` at its top-level commas (outside parentheses, braces, brackets and string literals).
fn split_args(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut cur = String::new();
    let mut quote: Option<char> = None;
    let mut escaped = false;
    for c in s.chars() {
        if let Some(q) = quote {
            cur.push(c);
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == q {
                quote = None;
            }
            continue;
        }
        match c {
            '"' | '\'' => {
                quote = Some(c);
                cur.push(c);
            }
            '(' | '{' | '[' => {
                depth += 1;
                cur.push(c);
            }
            ')' | '}' | ']' => {
                depth -= 1;
                cur.push(c);
            }
            ',' if depth == 0 => out.push(std::mem::take(&mut cur).trim().to_string()),
            _ => cur.push(c),
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }
    out
}

fn string_literal(s: &str) -> Option<String> {
    s.strip_prefix('"')?.strip_suffix('"').map(str::to_string)
}

/// The wood sets declared in `WoodSet.java` (the enum constants in order: name, prefix, planks base, palette).
pub fn parse_wood_sets(java: &str) -> Result<Vec<WoodSet>, String> {
    let src = strip_comments(java);
    let start = src.find("enum WoodSet").ok_or("WoodSet.java: no enum WoodSet")?;
    let body_start = src[start..].find('{').map(|i| start + i + 1).ok_or("WoodSet.java: no enum body")?;
    let bytes = src.as_bytes();
    let mut sets = Vec::new();
    let mut i = body_start;
    loop {
        while i < bytes.len() && (bytes[i].is_ascii_whitespace() || bytes[i] == b',') {
            i += 1;
        }
        if i >= bytes.len() || bytes[i] == b';' || bytes[i] == b'}' {
            break;
        }
        let name_end = src[i..].find(|c: char| !(c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')).map_or(bytes.len(), |e| i + e);
        let name = &src[i..name_end];
        if name.is_empty() || bytes.get(name_end) != Some(&b'(') {
            return Err(format!("WoodSet.java: unexpected text at enum constant {:?}", &src[i..(i + 40).min(src.len())]));
        }
        // The matching parenthesis.
        let mut depth = 0;
        let mut j = name_end;
        let mut quote = None;
        while j < bytes.len() {
            let c = bytes[j];
            match quote {
                Some(q) => {
                    if c == b'\\' {
                        j += 1;
                    } else if c == q {
                        quote = None;
                    }
                }
                None => match c {
                    b'"' | b'\'' => quote = Some(c),
                    b'(' => depth += 1,
                    b')' => {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    _ => {}
                },
            }
            j += 1;
        }
        let args = split_args(&src[name_end + 1..j]);
        let bad = || format!("WoodSet.java: {name}: expected (prefix, trunk, stripped, English, Polish, planks base, palette, contrast, knots)");
        if args.len() != 9 {
            return Err(bad());
        }
        let prefix = string_literal(&args[0]).ok_or_else(bad)?;
        let planks_base = string_literal(&args[5]).ok_or_else(bad)?;
        let list = args[6].strip_prefix("new int[]").map(str::trim).and_then(|s| s.strip_prefix('{')).and_then(|s| s.strip_suffix('}')).ok_or_else(bad)?;
        let mut palette = Vec::new();
        for v in list.split(',').map(str::trim).filter(|v| !v.is_empty()) {
            let hex = v.strip_prefix("0x").or_else(|| v.strip_prefix("0X")).ok_or_else(|| format!("WoodSet.java: {name}: palette value {v}"))?;
            palette.push(u32::from_str_radix(hex, 16).map_err(|_| format!("WoodSet.java: {name}: palette value {v}"))?);
        }
        if palette.len() < 2 || !planks_base.ends_with("_planks") {
            return Err(bad());
        }
        sets.push(WoodSet { name: name.to_string(), prefix, planks_base, palette });
        i = j + 1;
    }
    if sets.is_empty() {
        return Err("WoodSet.java: no wood sets".into());
    }
    Ok(sets)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn java_rounding_and_min_max() {
        assert_eq!(java_round_int(0.49999999999999994), 0);
        assert_eq!(java_round_int(0.5), 1);
        assert_eq!(java_round_int(2.5), 3);
        assert_eq!(java_round_int(-2.5), -2);
        assert_eq!(java_round_int(-2.6), -3);
        assert_eq!(java_round_int(f64::NAN), 0);
        assert_eq!(java_round_int(1e300), -1, "Long.MAX_VALUE narrowed to int");
        assert!(java_max(0.0, -0.0).is_sign_positive());
        assert!(java_min(0.0, -0.0).is_sign_negative());
        assert!(java_max(f64::NAN, 1.0).is_nan());
        assert_eq!(frame_height(16, 48), 16);
        assert_eq!(frame_height(16, 40), 40);
        assert_eq!(frame_height(24, 26), 26);
    }

    #[test]
    fn parses_the_wood_set_enum() {
        let src = r#"
            package x;
            /** The sets. */
            public enum WoodSet {
                /** Scots pine (softwood): "quoted", (paren) */
                SCOTS_PINE("scots_pine", TreeTrunk.SCOTS_PINE, StrippedTrunk.SCOTS_PINE, "Scots Pine", "sosnow", "spruce_planks",
                        new int[] {0x8c5d36, 0xae8754}, 1.10, 2),
                // a line comment
                ELM("elm", TreeTrunk.ELM, StrippedTrunk.ELM, "Elm", "wiązow", "oak_planks",
                        new int[] {0x6f5238, 0x8f6e4f, 0xb89672}, 1.20, 1);
                private final String prefix;
            }"#;
        let sets = parse_wood_sets(src).unwrap();
        assert_eq!(sets.len(), 2);
        assert_eq!(sets[0], WoodSet { name: "SCOTS_PINE".into(), prefix: "scots_pine".into(), planks_base: "spruce_planks".into(), palette: vec![0x8c5d36, 0xae8754] });
        assert_eq!(sets[0].parts_base(), "spruce");
        assert_eq!(sets[1].parts_base(), "oak");
        assert_eq!(sets[1].palette, [0x6f5238, 0x8f6e4f, 0xb89672]);
        assert!(parse_wood_sets("enum WoodSet { A(\"a\"); }").is_err());
    }
}
