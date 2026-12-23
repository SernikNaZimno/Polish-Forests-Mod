// HEAD helper of [[injection]] "fauna_interact" (hook `interact_entity` v1, horizon-client): a mod's animal lives in a
// vanilla body (cow, pig, rabbit, parrot; R7-2), and the items that body reacts to must not reach it: no milking, no
// saddle, no breeding, no taming or poisoning of the jay, no calf out of the body's spawn egg (Java `PolishAnimal`:
// no food, no offspring, plain `Animal.mobInteract`).
// A claim swings the arm and ends the server's side of the click, but the window goes on to use the item
// (`game/remote.rs`, `UseItem` after `Interact`), so only the items the body would take are claimed: every other item
// passes without a swing, as Java's `PASS`. Left to the game too: an empty hand (a leash comes off), the lead, and the
// golden dandelion that keeps a young one young (Java reads `isAgeLocked` too; the mind gets it in its snapshot).
// The name tag is taken, unlike Java: the mob's name is the animal's tag here (which mob is ours, what a client
// draws), and a name over it would leave a silent cow that stands still.
fn fauna_interact(
    game: &crate::game::Game<'_>,
    entity: i32,
    stack: Option<&horizon_client::items::ItemStack>,
    claimed: &mut bool,
) {
    use horizon_world::worldgen::generator::polish_forests::place::fauna::body;
    // Beside the body's own foods: the cow's bucket, the pig's saddle, the parrot's taming seeds and its poison, and
    // the name tag.
    const TAKEN: [&str; 10] = [
        "minecraft:bucket",
        "minecraft:saddle",
        "minecraft:name_tag",
        "minecraft:cookie",
        "minecraft:wheat_seeds",
        "minecraft:melon_seeds",
        "minecraft:pumpkin_seeds",
        "minecraft:beetroot_seeds",
        "minecraft:torchflower_seeds",
        "minecraft:pitcher_pod",
    ];
    if *claimed {
        return;
    }
    let Some(stack) = stack else { return };
    let item: &str = &stack.item;
    let Ok(id) = u32::try_from(entity) else { return };
    let Some(m) = game.mobs.iter().find(|m| m.id == id && !m.removed) else { return };
    if !body::is_ours(m.custom_name.as_deref()) {
        return;
    }
    // A common frog (its name tells its variant: frog.rs) is a vanilla frog a player feeds and breeds; only the name
    // tag is kept from it.
    if horizon_world::worldgen::generator::polish_forests::place::fauna::frog::is_common(m.custom_name.as_deref()) {
        *claimed = item == "minecraft:name_tag";
        return;
    }
    if TAKEN.contains(&item)
        || m.kind.food.iter().any(|f| f.as_str() == item)
        || item.strip_suffix("_spawn_egg") == Some(m.kind.id.as_str())
    {
        *claimed = true;
    }
}
