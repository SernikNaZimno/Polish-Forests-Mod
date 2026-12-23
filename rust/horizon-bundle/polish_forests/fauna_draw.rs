// HEAD helper of [[injection]] "fauna_draw" (hook `mob_submit` v1, horizon-client): a mod's animal (a vanilla mob named
// `polishforests:<species>|...`, R7-2) is drawn with the species' GeckoLib model (`PolishAnimalRenderer`): the
// animation its `animate` picks from the walk speed, the action and the ground (of a jay in the air its move of
// the last tick: a flapping flight or a glide; of a squirrel on a tree the kind of its leg, which its name carries:
// a run along a bough, a climb, a descent, a leap, and the climb held still while it clings), posed and turned into
// draw steps by polish_forests::place::fauna::geo, its cubes textured with the variant of its name; the vanilla
// model is left out.
fn fauna_draw(
    game: &crate::game::Game<'_>,
    mob: &crate::game::native_mob_draw::NativeMobRender<'_>,
    draw: &mut crate::game::native_block_entity_draw::BlockEntityDraw,
    drawn: &mut bool,
) {
    use crate::game::native_block_entity_draw::CubeFace;
    use horizon_world::worldgen::generator::polish_forests::place::fauna::{self, body, geo};
    use std::collections::HashMap;
    use std::sync::Mutex;
    /// When each animal's animation began (`ageInTicks`): an alert holds its last frame, a loop starts at its start.
    /// The third value is when the animation was stopped at its frame (`setControllerSpeed(0)`: a squirrel that
    /// clings to a trunk), if it is.
    static STARTED: Mutex<Option<HashMap<u32, (&'static str, f32, Option<f32>)>>> = Mutex::new(None);
    if *drawn || !body::is_ours(mob.custom_name) || !game.native_on("polishforests") {
        return;
    }
    let Some(tag) = mob.custom_name.and_then(body::Tag::parse) else { return };
    let Some(rig) = geo::rig(tag.species) else { return };
    // The move of the last tick of a jay in the air (the place it had a tick ago is kept for the frames between).
    let motion = if !mob.on_ground && tag.species == fauna::profile::Species::EurasianJay {
        game.mobs.iter().find(|m| m.id == mob.id).map(|m| fauna::Vec3::new(m.position.x - m.previous.x, m.position.y - m.previous.y, m.position.z - m.previous.z))
    } else {
        None
    };
    let name = body::tag_animation(&tag, mob.walk_speed, mob.on_ground, motion.unwrap_or(fauna::Vec3::ZERO));
    let frozen = body::animation_frozen(&tag);
    // The ticks the animation has played.
    let played = {
        let mut started = STARTED.lock().unwrap_or_else(|p| p.into_inner());
        let map = started.get_or_insert_with(HashMap::new);
        if map.len() > 1024 {
            map.clear();
        }
        let entry = map.entry(mob.id).or_insert((name, mob.age, None));
        if entry.0 != name || entry.1 > mob.age {
            *entry = (name, mob.age, None);
        }
        match (frozen, entry.2) {
            // It stops at the frame it shows.
            (true, None) => entry.2 = Some(mob.age),
            // It goes on from the frame it was stopped at.
            (false, Some(at)) => {
                entry.1 += (mob.age - at).max(0.0);
                entry.2 = None;
            }
            _ => {}
        }
        (entry.2.unwrap_or(mob.age).min(mob.age) - entry.1).max(0.0)
    };
    let pose = match rig.animation(name) {
        Some(a) => a.pose(&rig.model, played / 20.0),
        None => vec![geo::BonePose::REST; rig.model.bones.len()],
    };
    let dying = if mob.death_time > 0 { mob.death_time as f32 + mob.partial } else { 0.0 };
    let ops = geo::draw_ops(rig, &pose, geo::Frame { hidden: &tag.look.hidden, baby: mob.baby, dying });
    let sprite = tag.sprite();
    // The red flash of a hurt or dying mob (vanilla's overlay), as a tint.
    let tint = if mob.hurt_time > 0 || mob.death_time > 0 { 0xFF9999 } else { 0xFFFFFF };
    for op in ops {
        match op {
            geo::DrawOp::Push => draw.push(),
            geo::DrawOp::Pop => draw.pop(),
            geo::DrawOp::Translate(by) => draw.translate(by),
            geo::DrawOp::Rotate { axis, degrees, pivot } => draw.rotate_about(axis, degrees, pivot),
            geo::DrawOp::Scale(by) => draw.scale(by),
            geo::DrawOp::Cube { from, to, faces } => {
                let faces = faces.map(|uv| Some(CubeFace { sprite: &sprite, uv: Some(uv) }));
                game.native_draw_cube(draw, from, to, faces, tint);
            }
        }
    }
    *drawn = true;
}
