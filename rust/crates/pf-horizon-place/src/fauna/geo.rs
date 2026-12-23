//! The GeckoLib models and animations of the fauna (Java: GeckoLib 5 draws `geckolib/models/entity/<species>.geo.json`
//! with `geckolib/animations/entity/<species>.animation.json`, `PolishAnimalRenderer`), drawn by the native mod with
//! the block entity helpers of Horizon (stage R7-2): this module parses the two files (embedded), evaluates an
//! animation at a time and turns a posed model into [`DrawOp`]s for a pose stack (`push`, `pop`, `translate`,
//! `rotate_about`, `scale`) and box cubes (`native_draw_cube`).
//!
//! The kinematics are those of `tools/fauna/model.py`, read from the GeckoLib 5 jar and checked in the game by the
//! fauna game test (Java `FaunaModelTest`, `src/test/resources/fauna/fauna_expected.json`):
//!
//! - Bedrock space (the files): 1 unit = 1 pixel, +Y up, the animal looks towards -Z, +X is its left side;
//! - a bone turns about its pivot with `R = Rz(-rz) · Ry(ry) · Rx(-rx)` (right-handed matrices), its rest rotation
//!   plus the animation's, per axis; an animation position moves the bone (and its children) in the parent's space
//!   before the pivot rotation; child pivots and cubes are in model space;
//! - box UV: the top row holds the top (`u + sz`) and the bottom (`u + sz + sx`, upside down), the second row
//!   (`v + sz`) the right side (`u`), the front (`u + sz`), the left side (`u + sz + sx`) and the back
//!   (`u + 2 sz + sx`).
//!
//! The draw space is Horizon's mob frame (`native_mob_submit`): at the feet, +Z the way the animal faces, +X its left,
//! +Y up, in blocks. It is Bedrock space with Z negated (GeckoLib mirrors X, the entity renderer turns the model by
//! 180°), so a point `(x, y, z)` px is drawn at `(x, y, -z) / 16`, and the bone rotation becomes
//! `Rz(-rz) · Ry(-ry) · Rx(rx)` there.
//!
//! Interpolation is GeckoLib's default, linear between keyframes; a looping animation wraps its time, a
//! `hold_on_last_frame` one stays on its last frame. Not ported: GeckoLib's blend between two animations (a controller's
//! transition ticks); the frame switches at once.

use super::profile::Species;
use serde_json::Value;
use std::sync::OnceLock;

/// One box of a bone, in Bedrock pixels.
#[derive(Clone, Debug, PartialEq)]
pub struct Cube {
    pub origin: [f32; 3],
    pub size: [f32; 3],
    pub inflate: f32,
    /// The box's own turn (degrees, Bedrock) about `pivot`, zero for most.
    pub pivot: [f32; 3],
    pub rotation: [f32; 3],
    /// The face UVs in the draw space's `Direction` order (down, up, north, south, west, east), each `[u0, v0, u1,
    /// v1]` in texels of 16 per side of the texture (a block model face's `uv`).
    pub faces: [[f32; 4]; 6],
}

/// A bone of a model.
#[derive(Clone, Debug, PartialEq)]
pub struct Bone {
    pub name: String,
    pub parent: Option<usize>,
    pub children: Vec<usize>,
    pub pivot: [f32; 3],
    /// The rest rotation (degrees, Bedrock convention).
    pub rotation: [f32; 3],
    pub cubes: Vec<Cube>,
    /// Named points of the bone (model space), for the tests and the game test.
    pub locators: Vec<(String, [f32; 3])>,
}

/// A model: its bones (roots first in file order) and its texture size.
#[derive(Clone, Debug, PartialEq)]
pub struct Model {
    pub texture: [u32; 2],
    pub bones: Vec<Bone>,
    pub roots: Vec<usize>,
}

/// The keyframes of one channel of a bone, sorted by time (seconds).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Track {
    pub times: Vec<f32>,
    pub values: Vec<[f32; 3]>,
}

impl Track {
    /// The value at `t`: linear between keyframes, the first before them, the last after them.
    pub fn at(&self, t: f32) -> [f32; 3] {
        let n = self.times.len();
        if n == 0 {
            return [0.0; 3];
        }
        if t <= self.times[0] {
            return self.values[0];
        }
        if t >= self.times[n - 1] {
            return self.values[n - 1];
        }
        // The last keyframe at or before `t`.
        let k = self.times.partition_point(|&x| x <= t) - 1;
        let (t0, t1) = (self.times[k], self.times[k + 1]);
        let a = if t1 > t0 { (t - t0) / (t1 - t0) } else { 0.0 };
        let (v0, v1) = (self.values[k], self.values[k + 1]);
        [0, 1, 2].map(|i| v0[i] * (1.0 - a) + v1[i] * a)
    }
}

/// The channels an animation sets on one bone.
#[derive(Clone, Debug, PartialEq)]
pub struct BoneTracks {
    pub bone: usize,
    pub rotation: Option<Track>,
    pub position: Option<Track>,
    pub scale: Option<Track>,
}

/// What an animation does after its length (`loop` of the file).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Looping {
    /// `true`: starts again.
    Loop,
    /// `"hold_on_last_frame"`.
    Hold,
    /// `false` / `"play_once"`: the bones go back to rest.
    Once,
}

/// An animation of a model.
#[derive(Clone, Debug, PartialEq)]
pub struct Animation {
    pub name: String,
    pub length: f32,
    pub looping: Looping,
    pub bones: Vec<BoneTracks>,
}

/// What an animation adds to a bone at a time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BonePose {
    /// Degrees added to the rest rotation.
    pub rotation: [f32; 3],
    /// Pixels the bone moves in its parent's space.
    pub position: [f32; 3],
    pub scale: [f32; 3],
}

impl BonePose {
    pub const REST: BonePose = BonePose { rotation: [0.0; 3], position: [0.0; 3], scale: [1.0; 3] };
}

/// The pose of every bone of a model (index of [`Model::bones`]).
pub type Pose = Vec<BonePose>;

impl Animation {
    /// The pose at `seconds` since the animation started.
    pub fn pose(&self, model: &Model, seconds: f32) -> Pose {
        let mut pose = vec![BonePose::REST; model.bones.len()];
        let t = match self.looping {
            Looping::Loop if self.length > 0.0 => seconds.max(0.0) % self.length,
            Looping::Loop | Looping::Hold => seconds.clamp(0.0, self.length.max(0.0)),
            Looping::Once if seconds > self.length => return pose,
            Looping::Once => seconds.max(0.0),
        };
        for b in &self.bones {
            let p = &mut pose[b.bone];
            if let Some(r) = &b.rotation {
                p.rotation = r.at(t);
            }
            if let Some(m) = &b.position {
                p.position = m.at(t);
            }
            if let Some(s) = &b.scale {
                p.scale = s.at(t);
            }
        }
        pose
    }
}

/// A species' model with its animations.
#[derive(Clone, Debug, PartialEq)]
pub struct Rig {
    pub species: Species,
    pub model: Model,
    pub animations: Vec<Animation>,
    /// The render scale of the model (`withScale`: the squirrel and the jay are modelled finer).
    pub scale: f32,
}

impl Rig {
    pub fn animation(&self, name: &str) -> Option<&Animation> {
        self.animations.iter().find(|a| a.name == name)
    }

    pub fn bone(&self, name: &str) -> Option<usize> {
        self.model.bones.iter().position(|b| b.name == name)
    }
}

fn vec3(v: &Value, what: &str) -> Result<[f32; 3], String> {
    let a = v.as_array().filter(|a| a.len() == 3).ok_or_else(|| format!("{what}: expected [x, y, z]"))?;
    let mut out = [0.0f32; 3];
    for (o, x) in out.iter_mut().zip(a) {
        *o = x.as_f64().ok_or_else(|| format!("{what}: not a number (molang is not supported)"))? as f32;
    }
    Ok(out)
}

fn opt_vec3(v: Option<&Value>, what: &str) -> Result<[f32; 3], String> {
    v.map_or(Ok([0.0; 3]), |v| vec3(v, what))
}

/// The box UV faces of a cube (see the module comment), in texels of 16 per side of a `w` × `h` texture.
pub fn box_uv_faces(uv: [f32; 2], size: [f32; 3], [w, h]: [u32; 2]) -> [[f32; 4]; 6] {
    let [u, v] = uv;
    let [sx, sy, sz] = size.map(f32::ceil);
    let (fu, fv) = (16.0 / w as f32, 16.0 / h as f32);
    let face = |u0: f32, v0: f32, u1: f32, v1: f32| [u0 * fu, v0 * fv, u1 * fu, v1 * fv];
    [
        // Down: the bottom, upside down (its v runs from the front edge to the back edge).
        face(u + sz + sx, v + sz, u + sz + 2.0 * sx, v),
        // Up: the top.
        face(u + sz, v, u + sz + sx, v + sz),
        // North (-Z drawn): the back.
        face(u + 2.0 * sz + sx, v + sz, u + 2.0 * sz + 2.0 * sx, v + sz + sy),
        // South (+Z drawn): the front.
        face(u + sz, v + sz, u + sz + sx, v + sz + sy),
        // West (-X): the right side.
        face(u, v + sz, u + sz, v + sz + sy),
        // East (+X): the left side.
        face(u + sz + sx, v + sz, u + 2.0 * sz + sx, v + sz + sy),
    ]
}

impl Model {
    /// Parses a `.geo.json` (format 1.12.0, box UV only).
    pub fn parse(json: &str) -> Result<Model, String> {
        let v: Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
        let geo = v["minecraft:geometry"].get(0).ok_or("no minecraft:geometry")?;
        let d = &geo["description"];
        let texture = [
            d["texture_width"].as_u64().ok_or("no texture_width")? as u32,
            d["texture_height"].as_u64().ok_or("no texture_height")? as u32,
        ];
        let list = geo["bones"].as_array().ok_or("no bones")?;
        let names: Vec<&str> = list.iter().map(|b| b["name"].as_str().unwrap_or("")).collect();
        let mut bones = Vec::with_capacity(list.len());
        for b in list {
            let name = b["name"].as_str().ok_or("a bone without a name")?.to_owned();
            let parent = match b.get("parent").and_then(Value::as_str) {
                None => None,
                Some(p) => Some(names.iter().position(|n| *n == p).ok_or_else(|| format!("{name}: unknown parent {p}"))?),
            };
            let mut cubes = Vec::new();
            for c in b.get("cubes").and_then(Value::as_array).into_iter().flatten() {
                let what = format!("{name} cube");
                let origin = vec3(&c["origin"], &what)?;
                let size = vec3(&c["size"], &what)?;
                let uv = c["uv"].as_array().filter(|a| a.len() == 2).ok_or_else(|| format!("{what}: only box UV is supported"))?;
                let uv = [uv[0].as_f64().unwrap_or(0.0) as f32, uv[1].as_f64().unwrap_or(0.0) as f32];
                cubes.push(Cube {
                    origin,
                    size,
                    inflate: c.get("inflate").and_then(Value::as_f64).unwrap_or(0.0) as f32,
                    pivot: opt_vec3(c.get("pivot"), &what)?,
                    rotation: opt_vec3(c.get("rotation"), &what)?,
                    faces: box_uv_faces(uv, size, texture),
                });
            }
            let mut locators = Vec::new();
            if let Some(l) = b.get("locators").and_then(Value::as_object) {
                for (k, p) in l {
                    locators.push((k.clone(), vec3(p, k)?));
                }
            }
            bones.push(Bone {
                name: name.clone(),
                parent,
                children: Vec::new(),
                pivot: opt_vec3(b.get("pivot"), &name)?,
                rotation: opt_vec3(b.get("rotation"), &name)?,
                cubes,
                locators,
            });
        }
        let mut roots = Vec::new();
        for i in 0..bones.len() {
            match bones[i].parent {
                Some(p) => bones[p].children.push(i),
                None => roots.push(i),
            }
        }
        // A cycle leaves bones unreachable from the roots.
        let mut seen = 0;
        let mut stack = roots.clone();
        while let Some(b) = stack.pop() {
            seen += 1;
            if seen > bones.len() {
                break;
            }
            stack.extend(bones[b].children.iter().copied());
        }
        if seen != bones.len() {
            return Err("the bones do not form a tree".into());
        }
        Ok(Model { texture, bones, roots })
    }
}

fn track(v: &Value, what: &str) -> Result<Track, String> {
    let mut frames: Vec<(f32, [f32; 3])> = match v {
        Value::Object(m) => {
            let mut out = Vec::with_capacity(m.len());
            for (k, x) in m {
                let t: f32 = k.parse().map_err(|_| format!("{what}: bad keyframe time {k}"))?;
                // A keyframe is a vector or {"vector": [...]} (pre/post and easing are not used by the mod).
                let x = x.get("vector").or_else(|| x.get("post")).unwrap_or(x);
                out.push((t, vec3(x, what)?));
            }
            out
        }
        other => vec![(0.0, vec3(other, what)?)],
    };
    frames.sort_by(|a, b| a.0.total_cmp(&b.0));
    Ok(Track { times: frames.iter().map(|f| f.0).collect(), values: frames.iter().map(|f| f.1).collect() })
}

/// Parses an `.animation.json` against its model.
pub fn parse_animations(json: &str, model: &Model) -> Result<Vec<Animation>, String> {
    let v: Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for (name, a) in v["animations"].as_object().ok_or("no animations")? {
        let looping = match &a["loop"] {
            Value::Bool(true) => Looping::Loop,
            Value::String(s) if s == "hold_on_last_frame" => Looping::Hold,
            Value::String(s) if s == "loop" => Looping::Loop,
            _ => Looping::Once,
        };
        let mut bones = Vec::new();
        for (bone, channels) in a["bones"].as_object().into_iter().flatten() {
            let index = model.bones.iter().position(|b| &b.name == bone).ok_or_else(|| format!("{name}: unknown bone {bone}"))?;
            let ch = |key: &str| channels.get(key).map(|t| track(t, &format!("{name} {bone} {key}"))).transpose();
            bones.push(BoneTracks { bone: index, rotation: ch("rotation")?, position: ch("position")?, scale: ch("scale")? });
        }
        let length = a["animation_length"].as_f64().map(|l| l as f32).unwrap_or_else(|| {
            bones
                .iter()
                .flat_map(|b| [&b.rotation, &b.position, &b.scale])
                .flatten()
                .filter_map(|t| t.times.last().copied())
                .fold(0.0, f32::max)
        });
        out.push(Animation { name: name.clone(), length, looping, bones });
    }
    Ok(out)
}

/// The files of a species (`tools/fauna`, embedded).
pub fn files(species: Species) -> (&'static str, &'static str) {
    match species {
        Species::RoeDeer => (
            include_str!("../../../../../src/main/resources/assets/polishforests/geckolib/models/entity/roe_deer.geo.json"),
            include_str!("../../../../../src/main/resources/assets/polishforests/geckolib/animations/entity/roe_deer.animation.json"),
        ),
        Species::WildBoar => (
            include_str!("../../../../../src/main/resources/assets/polishforests/geckolib/models/entity/wild_boar.geo.json"),
            include_str!("../../../../../src/main/resources/assets/polishforests/geckolib/animations/entity/wild_boar.animation.json"),
        ),
        Species::RedSquirrel => (
            include_str!("../../../../../src/main/resources/assets/polishforests/geckolib/models/entity/red_squirrel.geo.json"),
            include_str!("../../../../../src/main/resources/assets/polishforests/geckolib/animations/entity/red_squirrel.animation.json"),
        ),
        Species::EurasianJay => (
            include_str!("../../../../../src/main/resources/assets/polishforests/geckolib/models/entity/eurasian_jay.geo.json"),
            include_str!("../../../../../src/main/resources/assets/polishforests/geckolib/animations/entity/eurasian_jay.animation.json"),
        ),
    }
}

/// The render scale of a species' model (`withScale` of its renderer).
pub fn model_scale(species: Species) -> f32 {
    match species {
        Species::RedSquirrel => super::squirrel::MODEL_SCALE,
        Species::EurasianJay => super::jay::MODEL_SCALE,
        Species::RoeDeer | Species::WildBoar => 1.0,
    }
}

/// Parses a species' rig.
pub fn load(species: Species) -> Result<Rig, String> {
    let (geo, anim) = files(species);
    let model = Model::parse(geo).map_err(|e| format!("{}: {e}", species.id()))?;
    let animations = parse_animations(anim, &model).map_err(|e| format!("{}: {e}", species.id()))?;
    Ok(Rig { species, model, animations, scale: model_scale(species) })
}

/// A species' rig, parsed once (`None` when the embedded files do not parse; the tests make sure they do).
pub fn rig(species: Species) -> Option<&'static Rig> {
    static RIGS: [OnceLock<Option<Rig>>; 4] = [OnceLock::new(), OnceLock::new(), OnceLock::new(), OnceLock::new()];
    let i = Species::ALL.iter().position(|s| *s == species)?;
    RIGS[i].get_or_init(|| load(species).ok()).as_ref()
}

// ------------------------------------------------------------------ drawing

/// One step of drawing a posed model on a pose stack (Horizon's `BlockEntityDraw`): positions and pivots in blocks of
/// the draw space, cubes in pixels (texels of 16 per block).
#[derive(Clone, Debug, PartialEq)]
pub enum DrawOp {
    Push,
    Pop,
    Translate([f32; 3]),
    /// Counterclockwise seen from the axis' positive end, about `pivot`.
    Rotate { axis: [f32; 3], degrees: f32, pivot: [f32; 3] },
    Scale([f32; 3]),
    /// A box from `from` to `to` with its faces' UVs ([`Cube::faces`]).
    Cube { from: [f32; 3], to: [f32; 3], faces: [[f32; 4]; 6] },
}

/// A point of Bedrock pixels in the draw space (blocks).
pub fn to_draw(p: [f32; 3]) -> [f32; 3] {
    [p[0] / 16.0, p[1] / 16.0, -p[2] / 16.0]
}

/// The rotation of Bedrock angles `r` (degrees) about `pivot` (draw space) as three turns: Z, then Y, then X.
fn rotate(out: &mut Vec<DrawOp>, r: [f32; 3], pivot: [f32; 3]) {
    for (axis, degrees) in [([0.0, 0.0, 1.0], -r[2]), ([0.0, 1.0, 0.0], -r[1]), ([1.0, 0.0, 0.0], r[0])] {
        if degrees != 0.0 {
            out.push(DrawOp::Rotate { axis, degrees, pivot });
        }
    }
}

/// How a frame of an animal is drawn besides its pose.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame<'a> {
    /// The bones whose cubes are not drawn (`hiddenBones`, comma separated).
    pub hidden: &'a str,
    /// A young one: vanilla's baby scale (0.5).
    pub baby: bool,
    /// Ticks since it died plus the partial tick (0 alive): the body tips over as vanilla's does.
    pub dying: f32,
}

/// The vanilla baby scale of `AgeableMob`.
pub const BABY_SCALE: f32 = 0.5;
/// GeckoLib's entity renderer lifts every model by this many blocks (scaled with the model).
pub const ENTITY_LIFT: f32 = 0.01;

/// The draw steps of a posed model: the whole model scaled (render scale, baby scale) and lifted, then every bone from
/// the roots, as GeckoLib's `renderRecursively`.
pub fn draw_ops(rig: &Rig, pose: &[BonePose], frame: Frame<'_>) -> Vec<DrawOp> {
    let mut out = Vec::with_capacity(rig.model.bones.len() * 8 + 4);
    if frame.dying > 0.0 {
        // LivingEntityRenderer.setupRotations: up to 90 degrees over the first 20 ticks of death.
        let f = ((frame.dying - 1.0) / 20.0 * 1.6).max(0.0).sqrt().min(1.0);
        out.push(DrawOp::Rotate { axis: [0.0, 0.0, 1.0], degrees: -f * 90.0, pivot: [0.0; 3] });
    }
    let s = rig.scale * if frame.baby { BABY_SCALE } else { 1.0 };
    if s != 1.0 {
        out.push(DrawOp::Scale([s; 3]));
    }
    out.push(DrawOp::Translate([0.0, ENTITY_LIFT, 0.0]));
    let hidden: Vec<&str> = frame.hidden.split(',').map(str::trim).filter(|s| !s.is_empty()).collect();
    for &root in &rig.model.roots {
        bone_ops(&rig.model, pose, &hidden, root, &mut out);
    }
    out
}

fn bone_ops(model: &Model, pose: &[BonePose], hidden: &[&str], i: usize, out: &mut Vec<DrawOp>) {
    let b = &model.bones[i];
    let p = pose.get(i).copied().unwrap_or(BonePose::REST);
    out.push(DrawOp::Push);
    if p.position != [0.0; 3] {
        out.push(DrawOp::Translate(to_draw(p.position)));
    }
    let pivot = to_draw(b.pivot);
    rotate(out, [0, 1, 2].map(|k| b.rotation[k] + p.rotation[k]), pivot);
    if p.scale != [1.0; 3] {
        out.push(DrawOp::Translate(pivot));
        out.push(DrawOp::Scale(p.scale));
        out.push(DrawOp::Translate(pivot.map(|c| -c)));
    }
    if !hidden.contains(&b.name.as_str()) {
        for c in &b.cubes {
            let turned = c.rotation != [0.0; 3];
            if turned {
                out.push(DrawOp::Push);
                rotate(out, c.rotation, to_draw(c.pivot));
            }
            let lo = [0, 1, 2].map(|k| c.origin[k] - c.inflate);
            let hi = [0, 1, 2].map(|k| c.origin[k] + c.size[k] + c.inflate);
            out.push(DrawOp::Cube { from: [lo[0], lo[1], -hi[2]], to: [hi[0], hi[1], -lo[2]], faces: c.faces });
            if turned {
                out.push(DrawOp::Pop);
            }
        }
    }
    for &child in &b.children {
        bone_ops(model, pose, hidden, child, out);
    }
    out.push(DrawOp::Pop);
}

#[cfg(test)]
mod tests {
    use super::*;

    type M = [[f64; 4]; 4];

    fn ident() -> M {
        let mut m = [[0.0; 4]; 4];
        for (i, row) in m.iter_mut().enumerate() {
            row[i] = 1.0;
        }
        m
    }

    fn mul(a: &M, b: &M) -> M {
        let mut o = [[0.0; 4]; 4];
        for i in 0..4 {
            for j in 0..4 {
                for k in 0..4 {
                    o[i][j] += a[i][k] * b[k][j];
                }
            }
        }
        o
    }

    fn tr(t: [f64; 3]) -> M {
        let mut m = ident();
        for i in 0..3 {
            m[i][3] = t[i];
        }
        m
    }

    fn sc(s: [f64; 3]) -> M {
        let mut m = ident();
        for i in 0..3 {
            m[i][i] = s[i];
        }
        m
    }

    /// The right-handed rotation about a unit axis (Rodrigues).
    fn rot(axis: [f64; 3], deg: f64) -> M {
        let (s, c) = deg.to_radians().sin_cos();
        let [x, y, z] = axis;
        let t = 1.0 - c;
        [
            [t * x * x + c, t * x * y - s * z, t * x * z + s * y, 0.0],
            [t * x * y + s * z, t * y * y + c, t * y * z - s * x, 0.0],
            [t * x * z - s * y, t * y * z + s * x, t * z * z + c, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ]
    }

    fn apply(m: &M, p: [f64; 3]) -> [f64; 3] {
        [0, 1, 2].map(|i| m[i][0] * p[0] + m[i][1] * p[1] + m[i][2] * p[2] + m[i][3])
    }

    fn f(v: [f32; 3]) -> [f64; 3] {
        v.map(f64::from)
    }

    /// `tools/fauna/model.py bone_matrices` in Bedrock space.
    fn bone_matrices(model: &Model, pose: &[BonePose]) -> Vec<M> {
        let mut out: Vec<Option<M>> = vec![None; model.bones.len()];
        fn go(model: &Model, pose: &[BonePose], i: usize, out: &mut Vec<Option<M>>) -> M {
            if let Some(m) = out[i] {
                return m;
            }
            let b = &model.bones[i];
            let parent = b.parent.map_or(ident(), |p| go(model, pose, p, out));
            let p = pose[i];
            let r = [0, 1, 2].map(|k| f64::from(b.rotation[k] + p.rotation[k]));
            let rotation = mul(&rot([0.0, 0.0, 1.0], -r[2]), &mul(&rot([0.0, 1.0, 0.0], r[1]), &rot([1.0, 0.0, 0.0], -r[0])));
            let pv = f(b.pivot);
            let local = mul(&tr(f(p.position)), &mul(&tr(pv), &mul(&rotation, &tr(pv.map(|c| -c)))));
            let m = mul(&parent, &local);
            out[i] = Some(m);
            m
        }
        (0..model.bones.len()).map(|i| go(model, pose, i, &mut out)).collect()
    }

    /// `tools/fauna/model.py pivots_and_locators`.
    fn pivots_and_locators(model: &Model, pose: &[BonePose]) -> Vec<(String, [f64; 3])> {
        let ms = bone_matrices(model, pose);
        let mut out = Vec::new();
        for (i, b) in model.bones.iter().enumerate() {
            let parent = b.parent.map_or(ident(), |p| ms[p]);
            out.push((format!("bone:{}", b.name), apply(&mul(&parent, &tr(f(pose[i].position))), f(b.pivot))));
            for (n, l) in &b.locators {
                out.push((format!("locator:{n}"), apply(&ms[i], f(*l))));
            }
        }
        out
    }

    fn expected() -> Value {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../src/test/resources/fauna/fauna_expected.json");
        serde_json::from_str(&std::fs::read_to_string(path).expect("fauna_expected.json")).unwrap()
    }

    fn assert_points(what: &str, got: &[(String, [f64; 3])], want: &Value) {
        let want = want.as_object().unwrap();
        assert_eq!(got.len(), want.len(), "{what}: the points of the model");
        for (k, p) in got {
            let w = want.get(k).unwrap_or_else(|| panic!("{what}: {k} not expected"));
            for i in 0..3 {
                let e = w[i].as_f64().unwrap();
                assert!((p[i] - e).abs() < 2e-3, "{what} {k} axis {i}: {} vs {e}", p[i]);
            }
        }
    }

    #[test]
    fn every_rig_parses_with_the_animations_the_minds_ask_for() {
        use super::super::{jay, roe_deer, squirrel, wild_boar, Action};
        for s in Species::ALL {
            let rig = rig(s).unwrap_or_else(|| panic!("{s:?}: {:?}", load(s).err()));
            assert!(!rig.model.roots.is_empty());
            for a in [Action::NONE, Action::EAT, Action::REST, Action::ALERT, Action::ROOT, Action::WALLOW] {
                for (moving, speed) in [(false, 0.0), (true, 0.05), (true, 0.3)] {
                    let name = match s {
                        Species::RoeDeer => roe_deer::animation(moving, speed, a),
                        Species::WildBoar => wild_boar::animation(moving, speed, a),
                        Species::RedSquirrel => squirrel::animation(squirrel::MotionKind::GROUND, moving, speed, a),
                        Species::EurasianJay => jay::animation(jay::FlightKind::GROUND, moving, speed, a),
                    };
                    assert!(rig.animation(name).is_some(), "{s:?} {name}");
                }
            }
            if s == Species::EurasianJay {
                assert!(rig.animation("move.fly").is_some() && rig.animation("move.glide").is_some());
            }
            if s == Species::RedSquirrel {
                // The legs of its tree mode.
                use squirrel::MotionKind::*;
                for kind in [RUN, CLIMB, DESCEND, LEAP, CLING] {
                    let name = squirrel::animation(kind, false, 0.0, Action::NONE);
                    assert!(rig.animation(name).is_some(), "{s:?} {name}");
                }
            }
        }
        // The bones the renderers hide exist.
        let bones = |s: Species, list: &str| list.split(',').all(|b| rig(s).unwrap().bone(b).is_some());
        assert!(bones(Species::RoeDeer, roe_deer::ANTLER_BONES));
        assert!(bones(Species::WildBoar, wild_boar::TUSKS));
        assert!(bones(Species::RedSquirrel, &squirrel::hidden_bones(false, false, false)));
        assert!(bones(Species::EurasianJay, jay::hidden_bones(false)));
    }

    #[test]
    fn rest_and_held_alert_poses_match_tools_fauna() {
        let expected = expected();
        for s in Species::ALL {
            let rig = rig(s).unwrap();
            let e = &expected["models"][s.id()];
            let rest = vec![BonePose::REST; rig.model.bones.len()];
            assert_points(&format!("{} rest", s.id()), &pivots_and_locators(&rig.model, &rest), &e["rest"]);
            let alert = rig.animation(e["alert_animation"].as_str().unwrap()).unwrap();
            assert_eq!(alert.looping, Looping::Hold);
            // Held: any time past the end is the last frame.
            for t in [alert.length, alert.length + 3.0] {
                let pose = alert.pose(&rig.model, t);
                assert_points(&format!("{} alert at {t}", s.id()), &pivots_and_locators(&rig.model, &pose), &e["alert"]);
            }
        }
    }

    #[test]
    fn tracks_interpolate_linearly_and_loops_wrap() {
        let t = Track { times: vec![0.0, 1.0, 2.0], values: vec![[0.0; 3], [10.0, 0.0, -4.0], [0.0; 3]] };
        assert_eq!(t.at(-1.0), [0.0; 3]);
        assert_eq!(t.at(0.5), [5.0, 0.0, -2.0]);
        assert_eq!(t.at(1.0), [10.0, 0.0, -4.0]);
        assert_eq!(t.at(1.75), [2.5, 0.0, -1.0]);
        assert_eq!(t.at(9.0), [0.0; 3]);
        let rig = rig(Species::RoeDeer).unwrap();
        let walk = rig.animation("move.walk").unwrap();
        assert_eq!(walk.looping, Looping::Loop);
        let leg = rig.bone("leg_front_left").unwrap();
        let a = walk.pose(&rig.model, 0.3)[leg];
        let b = walk.pose(&rig.model, 0.3 + walk.length * 3.0)[leg];
        assert!((a.rotation[0] - b.rotation[0]).abs() < 1e-3);
        // The file's first keyframe of that leg is -20 degrees about X.
        assert!((walk.pose(&rig.model, 0.0)[leg].rotation[0] + 20.0).abs() < 1e-4);
    }

    /// Runs draw steps on a matrix stack as Horizon's `BlockEntityDraw` does (each step post-multiplies the top).
    fn run(ops: &[DrawOp]) -> Vec<(M, [f32; 3], [f32; 3])> {
        let mut stack = vec![ident()];
        let mut cubes = Vec::new();
        for op in ops {
            let top = stack.last_mut().unwrap();
            match op {
                DrawOp::Push => {
                    let t = *top;
                    stack.push(t);
                }
                DrawOp::Pop => {
                    stack.pop();
                    assert!(!stack.is_empty(), "a pop too many");
                }
                DrawOp::Translate(t) => *top = mul(top, &tr(f(*t))),
                DrawOp::Scale(s) => *top = mul(top, &sc(f(*s))),
                DrawOp::Rotate { axis, degrees, pivot } => {
                    let p = f(*pivot);
                    *top = mul(top, &mul(&tr(p), &mul(&rot(f(*axis), f64::from(*degrees)), &tr(p.map(|c| -c)))));
                }
                DrawOp::Cube { from, to, .. } => cubes.push((*top, *from, *to)),
            }
        }
        assert_eq!(stack.len(), 1, "unbalanced push and pop");
        cubes
    }

    #[test]
    fn the_draw_steps_place_every_cube_where_the_bedrock_kinematics_put_it() {
        for s in Species::ALL {
            let rig = rig(s).unwrap();
            for a in &rig.animations {
                let pose = a.pose(&rig.model, a.length * 0.37);
                let ms = bone_matrices(&rig.model, &pose);
                let ops = draw_ops(rig, &pose, Frame { hidden: "", baby: false, dying: 0.0 });
                let drawn = run(&ops);
                let mut want = Vec::new();
                for (i, b) in rig.model.bones.iter().enumerate() {
                    for c in &b.cubes {
                        want.push((i, c));
                    }
                }
                assert_eq!(drawn.len(), want.len(), "{s:?} {}", a.name);
                let sc = f64::from(rig.scale);
                for ((m, from, to), (bone, c)) in drawn.iter().zip(&want) {
                    // Every corner of the box: Bedrock kinematics, then Z negated, scaled and lifted.
                    for corner in 0..8 {
                        let pick = |k: usize| corner >> k & 1 == 1;
                        let bed = [0, 1, 2].map(|k| f64::from(if pick(k) { c.origin[k] + c.size[k] } else { c.origin[k] }));
                        let p = apply(&ms[*bone], bed);
                        let expect = [p[0] / 16.0 * sc, p[1] / 16.0 * sc + f64::from(ENTITY_LIFT) * sc, -p[2] / 16.0 * sc];
                        // The same corner of the drawn box (Z swapped: the drawn box runs from -back to -front).
                        let local = [
                            f64::from(if pick(0) { to[0] } else { from[0] }),
                            f64::from(if pick(1) { to[1] } else { from[1] }),
                            f64::from(if pick(2) { from[2] } else { to[2] }),
                        ];
                        let got = apply(m, local.map(|v| v / 16.0));
                        for k in 0..3 {
                            assert!((got[k] - expect[k]).abs() < 1e-4, "{s:?} {} {} corner {corner}", a.name, rig.model.bones[*bone].name);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn hidden_bones_baby_scale_and_death_change_the_draw() {
        let rig = rig(Species::RoeDeer).unwrap();
        let rest = vec![BonePose::REST; rig.model.bones.len()];
        let all = draw_ops(rig, &rest, Frame { hidden: "", baby: false, dying: 0.0 });
        let doe = draw_ops(rig, &rest, Frame { hidden: super::super::roe_deer::ANTLER_BONES, baby: false, dying: 0.0 });
        let cubes = |ops: &[DrawOp]| ops.iter().filter(|o| matches!(o, DrawOp::Cube { .. })).count();
        let antlers: usize = ["antler_left", "antler_right"].iter().map(|b| rig.model.bones[rig.bone(b).unwrap()].cubes.len()).sum();
        assert!(antlers > 0);
        assert_eq!(cubes(&all), cubes(&doe) + antlers);
        let kid = draw_ops(rig, &rest, Frame { hidden: "", baby: true, dying: 0.0 });
        assert_eq!(kid[0], DrawOp::Scale([BABY_SCALE; 3]));
        let dead = draw_ops(rig, &rest, Frame { hidden: "", baby: false, dying: 40.0 });
        assert_eq!(dead[0], DrawOp::Rotate { axis: [0.0, 0.0, 1.0], degrees: -90.0, pivot: [0.0; 3] });
        let jay = rig_ops_first(Species::EurasianJay);
        assert_eq!(jay, DrawOp::Scale([super::super::jay::MODEL_SCALE; 3]));
    }

    fn rig_ops_first(s: Species) -> DrawOp {
        let rig = rig(s).unwrap();
        draw_ops(rig, &vec![BonePose::REST; rig.model.bones.len()], Frame { hidden: "", baby: false, dying: 0.0 })[0].clone()
    }

    /// `tools/fauna/model.py face_corners`: the texel at each corner of each face, as GeckoLib 5 bakes a box-UV cube.
    fn tools_face_corners(c: &Cube, uv: [f32; 2]) -> Vec<(&'static str, Vec<([f32; 3], [f32; 2])>)> {
        let [x0, y0, z0] = c.origin;
        let [x1, y1, z1] = [0, 1, 2].map(|k| c.origin[k] + c.size[k]);
        let [u, v] = uv;
        let [sx, sy, sz] = c.size.map(f32::ceil);
        vec![
            ("right", vec![([x0, y1, z0], [u + sz, v + sz]), ([x0, y1, z1], [u, v + sz]), ([x0, y0, z1], [u, v + sz + sy]), ([x0, y0, z0], [u + sz, v + sz + sy])]),
            ("front", vec![([x1, y1, z0], [u + sz + sx, v + sz]), ([x0, y1, z0], [u + sz, v + sz]), ([x0, y0, z0], [u + sz, v + sz + sy]), ([x1, y0, z0], [u + sz + sx, v + sz + sy])]),
            ("left", vec![([x1, y1, z1], [u + 2.0 * sz + sx, v + sz]), ([x1, y1, z0], [u + sz + sx, v + sz]), ([x1, y0, z0], [u + sz + sx, v + sz + sy]), ([x1, y0, z1], [u + 2.0 * sz + sx, v + sz + sy])]),
            ("back", vec![([x0, y1, z1], [u + 2.0 * sz + 2.0 * sx, v + sz]), ([x1, y1, z1], [u + 2.0 * sz + sx, v + sz]), ([x1, y0, z1], [u + 2.0 * sz + sx, v + sz + sy]), ([x0, y0, z1], [u + 2.0 * sz + 2.0 * sx, v + sz + sy])]),
            ("up", vec![([x1, y1, z1], [u + sz + sx, v]), ([x0, y1, z1], [u + sz, v]), ([x0, y1, z0], [u + sz, v + sz]), ([x1, y1, z0], [u + sz + sx, v + sz])]),
            ("down", vec![([x1, y0, z0], [u + sz + 2.0 * sx, v + sz]), ([x0, y0, z0], [u + sz + sx, v + sz]), ([x0, y0, z1], [u + sz + sx, v]), ([x1, y0, z1], [u + sz + 2.0 * sx, v])]),
        ]
    }

    /// A block model face's corners and their UVs as vanilla's `FaceBakery` lays them (corner `i` of a face takes
    /// `(u0, v0)`, `(u0, v1)`, `(u1, v1)`, `(u1, v0)` in turn), over a box from `from` to `to`.
    fn baked(from: [f32; 3], to: [f32; 3], direction: usize, uv: [f32; 4]) -> Vec<([f32; 3], [f32; 2])> {
        // Which end of each axis each corner takes (0: from, 1: to), by direction down, up, north, south, west, east.
        const CORNERS: [[[u8; 3]; 4]; 6] = [
            [[0, 0, 1], [0, 0, 0], [1, 0, 0], [1, 0, 1]],
            [[0, 1, 0], [0, 1, 1], [1, 1, 1], [1, 1, 0]],
            [[1, 1, 0], [1, 0, 0], [0, 0, 0], [0, 1, 0]],
            [[0, 1, 1], [0, 0, 1], [1, 0, 1], [1, 1, 1]],
            [[0, 1, 0], [0, 0, 0], [0, 0, 1], [0, 1, 1]],
            [[1, 1, 1], [1, 0, 1], [1, 0, 0], [1, 1, 0]],
        ];
        let tex = [[uv[0], uv[1]], [uv[0], uv[3]], [uv[2], uv[3]], [uv[2], uv[1]]];
        (0..4).map(|i| ([0, 1, 2].map(|k| if CORNERS[direction][i][k] == 0 { from[k] } else { to[k] }), tex[i])).collect()
    }

    #[test]
    fn every_face_shows_the_texels_geckolib_puts_on_it() {
        // Bedrock face name -> draw direction (down, up, north, south, west, east).
        let dir = |n: &str| match n {
            "down" => 0,
            "up" => 1,
            "back" => 2,
            "front" => 3,
            "right" => 4,
            _ => 5,
        };
        for (uv, size, tex) in [([0.0, 0.0], [5.0, 5.0, 7.0], [64, 32]), ([24.0, 12.0], [2.0, 3.0, 7.0], [64, 64]), ([3.0, 40.0], [1.0, 4.0, 1.0], [64, 64])] {
            let c = Cube { origin: [-2.5, 7.0, -6.5], size, inflate: 0.0, pivot: [0.0; 3], rotation: [0.0; 3], faces: box_uv_faces(uv, size, tex) };
            let lo = c.origin;
            let hi = [0, 1, 2].map(|k| c.origin[k] + c.size[k]);
            let (from, to) = ([lo[0], lo[1], -hi[2]], [hi[0], hi[1], -lo[2]]);
            for (name, corners) in tools_face_corners(&c, uv) {
                let d = dir(name);
                let drawn = baked(from, to, d, c.faces[d]);
                for (p, t) in corners {
                    let at = [p[0], p[1], -p[2]];
                    let want = [t[0] * 16.0 / tex[0] as f32, t[1] * 16.0 / tex[1] as f32];
                    let (_, got) = drawn.iter().find(|(q, _)| *q == at).unwrap_or_else(|| panic!("{name}: corner {at:?}"));
                    assert_eq!(*got, want, "{name} corner {p:?}");
                }
            }
        }
    }
}
