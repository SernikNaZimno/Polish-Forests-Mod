// HEAD helper of [[injection]] "axe" (hook `use_item_on` v1, horizon-client): the sneaking axe thins the mod's trunks
// one radius a use (Java `TrunkAxe`), the axe strips them (vanilla's `AxeItem.useOn` for the mod's blocks); the
// strip sound, and one point of the axe's durability.
fn axe(
    game: &mut crate::game::Game<'_>,
    stack: &horizon_client::items::ItemStack,
    pos: [i32; 3],
    claimed: &mut bool,
) {
    use horizon_world::worldgen::generator::polish_forests::{live, place::blocks_behavior::trunk};
    if *claimed {
        return;
    }
    let items = game.res.items();
    let axe = items.item_in_tag("minecraft:axes", &stack.item);
    if !axe {
        return;
    }
    let sneaking = game.native_sneaking();
    let facts = trunk::AxeUse {
        spectator: game.spectator(),
        sneaking,
        axe,
        may_build: game.may_build(),
        can_place_on: false,
        client: false,
    };
    let blocking = !sneaking && game.offhand.as_ref().is_some_and(|s| &*s.item == "minecraft:shield");
    let done = game.with_level(|_, level, ticks| {
        let mut l = super::polish_forests_live::Live { level, ticks };
        let done = live::axe_use(&mut l, pos, &facts, blocking);
        if let live::AxeDone::Edited(_) = done {
            let at = [pos[0] as f64 + 0.5, pos[1] as f64 + 0.5, pos[2] as f64 + 0.5];
            l.level.native_play_sound(trunk::AXE_SOUND, at, super::polish_forests_live::BLOCKS, 1.0, 1.0);
        }
        done
    });
    match done {
        live::AxeDone::Pass => {}
        live::AxeDone::Refused => *claimed = true,
        live::AxeDone::Edited(damage) => {
            *claimed = true;
            game.damage_held(damage.max(0) as u32);
        }
    }
}
