// HEAD helper of [[injection]] "fauna_interact" (hook `interact_entity` v1, horizon-client): a mod's animal lives in a
// vanilla body (cow, pig, rabbit, parrot; R7-2), and the item a player holds must not reach that body: no milking, no
// saddle, no breeding, no taming of the jay (Java `PolishAnimal`: no food, no offspring, plain `Animal.mobInteract`).
// Left to the game: an empty hand (a leash comes off), the lead and the name tag (both work on the Java animals too).
fn fauna_interact(
    game: &crate::game::Game<'_>,
    entity: i32,
    stack: Option<&horizon_client::items::ItemStack>,
    claimed: &mut bool,
) {
    use horizon_world::worldgen::generator::polish_forests::place::fauna::body;
    if *claimed {
        return;
    }
    let Some(stack) = stack else { return };
    if matches!(&*stack.item, "minecraft:lead" | "minecraft:name_tag") {
        return;
    }
    let Ok(id) = u32::try_from(entity) else { return };
    if game.mobs.iter().any(|m| m.id == id && !m.removed && body::is_ours(m.custom_name.as_deref())) {
        *claimed = true;
    }
}
