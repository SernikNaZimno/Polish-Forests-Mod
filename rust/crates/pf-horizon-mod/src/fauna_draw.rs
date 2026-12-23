//! The animals of the mod in the window (Java `PolishAnimalRenderer`): a vanilla mob named with an animal's tag
//! (`body::Tag`) is drawn with the species' own model in place of the vanilla one, and its name, which is the tag,
//! is never shown.
//!
//! The animation is the one the tag and the body's motion pick (`body::tag_animation`): the walk speed, the action
//! and the ground; of a jay in the air its move of the last tick (a flapping flight or a glide); of a squirrel on a
//! tree the kind of its leg, which its name carries. `place::fauna::geo` poses the model and turns it into draw
//! steps, and its cubes are textured with the variant of the name.
//!
//! The cancel that keeps the vanilla model away takes the mob's shadow, flames and leash with it.

use crate::place::fauna::profile::Species;
use crate::place::fauna::{Vec3, body, frog, geo};
use mod_api::{ClientHost, CubeFace, Flow, RenderLivingPreEvent, RenderNameTagEvent};
use std::collections::HashMap;
use std::sync::Mutex;

/// What the window keeps of one animal between two frames.
struct Shown {
    /// The animation it plays and when it began (`ageInTicks`): an alert holds its last frame, a loop starts at
    /// its start.
    animation: &'static str,
    began: f32,
    /// When the animation was stopped at its frame (`setControllerSpeed(0)`: a squirrel that clings to a trunk).
    stopped: Option<f32>,
    /// Of a jay in the air: the tick its place was last read at, the place, and its move of that tick.
    tick: i64,
    place: Option<[f64; 3]>,
    motion: Vec3,
}

static SHOWN: Mutex<Option<HashMap<u32, Shown>>> = Mutex::new(None);

/// How many animals the window remembers before it starts over.
const SHOWN_KEPT: usize = 1024;

/// `render_living_pre`: the animal's own model, and no vanilla one.
///
/// In game: the draw is posed at the mob's feet and turned with its body (+z the way it faces); `cube` takes the
/// model's boxes in the units `geo` gives them and a sprite `polishforests:entity/<species>/<variant>` of the
/// mod's textures; a mob's `age` runs on while it is in view and `custom_name` is the tag as the server set it.
pub fn draw(host: &dyn ClientHost, event: &mut RenderLivingPreEvent<'_>) -> Flow {
    let mob = event.entity;
    let Some(tag) = mob.custom_name.and_then(body::Tag::parse) else {
        return Flow::Continue;
    };
    let Some(rig) = geo::rig(tag.species) else {
        return Flow::Continue;
    };
    let frozen = body::animation_frozen(&tag);
    let (name, played) = {
        let mut shown = SHOWN.lock().unwrap_or_else(|p| p.into_inner());
        let shown = shown.get_or_insert_with(HashMap::new);
        if shown.len() > SHOWN_KEPT {
            shown.clear();
        }
        let entry = shown.entry(mob.id).or_insert(Shown { animation: "", began: mob.age, stopped: None, tick: i64::MIN, place: None, motion: Vec3::ZERO });
        // The move of the last tick of a jay in the air, read once a tick and kept for the frames between.
        let flying = !mob.on_ground && tag.species == Species::EurasianJay;
        let tick = mob.age.floor() as i64;
        if !flying {
            entry.place = None;
            entry.motion = Vec3::ZERO;
        } else if entry.tick != tick {
            let place = host.entity(mob.id).and_then(|entity| entity.position(host));
            let ticks = (tick - entry.tick) as f64;
            entry.motion = match (entry.place, place) {
                (Some(old), Some(new)) if (1.0..=4.0).contains(&ticks) => {
                    Vec3::new((new[0] - old[0]) / ticks, (new[1] - old[1]) / ticks, (new[2] - old[2]) / ticks)
                }
                _ => Vec3::ZERO,
            };
            entry.place = place;
        }
        entry.tick = tick;
        let name = body::tag_animation(&tag, mob.walk_speed, mob.on_ground, entry.motion);
        if entry.animation != name || entry.began > mob.age {
            entry.animation = name;
            entry.began = mob.age;
            entry.stopped = None;
        }
        match (frozen, entry.stopped) {
            // It stops at the frame it shows.
            (true, None) => entry.stopped = Some(mob.age),
            // It goes on from the frame it was stopped at.
            (false, Some(at)) => {
                entry.began += (mob.age - at).max(0.0);
                entry.stopped = None;
            }
            _ => {}
        }
        (name, (entry.stopped.unwrap_or(mob.age).min(mob.age) - entry.began).max(0.0))
    };
    let pose = match rig.animation(name) {
        Some(animation) => animation.pose(&rig.model, played / 20.0),
        None => vec![geo::BonePose::REST; rig.model.bones.len()],
    };
    let dying = if mob.death_time > 0 { mob.death_time as f32 + mob.partial } else { 0.0 };
    let ops = geo::draw_ops(rig, &pose, geo::Frame { hidden: &tag.look.hidden, baby: mob.baby, dying });
    let sprite = tag.sprite();
    // The red flash of a hurt or dying mob (vanilla's overlay), as a tint.
    let tint = if mob.hurt_time > 0 || mob.death_time > 0 { 0xFF9999 } else { 0xFFFFFF };
    let draw = &mut *event.draw;
    for op in ops {
        match op {
            geo::DrawOp::Push => draw.push(),
            geo::DrawOp::Pop => draw.pop(),
            geo::DrawOp::Translate(by) => draw.translate(by),
            geo::DrawOp::Rotate { axis, degrees, pivot } => draw.rotate_about(axis, degrees, pivot),
            geo::DrawOp::Scale(by) => draw.scale(by),
            geo::DrawOp::Cube { from, to, faces } => {
                draw.cube(from, to, faces.map(|uv| Some(CubeFace::new(&sprite).with_uv(uv))), tint);
            }
        }
    }
    Flow::Cancel
}

/// `render_name_tag`: the name of an animal of the mod or of a common frog is its tag, never shown. A name a
/// player gives a mob shows as usual.
///
/// In game: on a client an entity's `name` is the custom name the server sent.
pub fn name_tag(host: &dyn ClientHost, event: &mut RenderNameTagEvent<'_>) {
    if !event.visible {
        return;
    }
    let frog = event.kind == "minecraft:frog";
    if !frog && !Species::ALL.iter().any(|species| body::base_kind(*species) == event.kind) {
        return;
    }
    let name = host.entity(event.entity_id).and_then(|entity| entity.name(host));
    let ours = if frog { frog::is_common(name.as_deref()) } else { name.as_deref().and_then(body::species_of).is_some() };
    if ours {
        event.visible = false;
    }
}
