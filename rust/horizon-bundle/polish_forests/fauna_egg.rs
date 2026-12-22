// HEAD helper of [[injection]] "fauna_egg" (hook `use_item_on` v1, horizon-client, server side): a spawn egg of one of
// the mod's animals used on a block. The eggs are plain items of the content mod (a content mod has no living entity
// types), so their use is here: the place is `SpawnEggItem.useOn`'s (the clicked block when it has no collision shape,
// else the block on the clicked face), the animal is the fauna's (its body, its tag and its traits, at the next fauna
// tick), and the egg is used up outside creative mode.
// The click is claimed even where no animal can come (outside an overworld of ours): the game's own spawn egg code
// takes every item named `..._spawn_egg` and would look for an entity type of the egg's name, and on a spawner write
// that name into it. Not ported: an egg on a spawner, an egg on water (`SpawnEggItem.use`), a dispenser, and the
// young one an egg gives on a grown animal of its kind (the mod's animals have no offspring).
fn fauna_egg(
    game: &mut crate::game::Game<'_>,
    stack: &horizon_client::items::ItemStack,
    pos: [i32; 3],
    face: [i32; 3],
    claimed: &mut bool,
) {
    use horizon_world::worldgen::generator::polish_forests::fauna;
    let item: &str = &stack.item;
    if *claimed || !fauna::is_egg(item) {
        return;
    }
    // `ItemStack.useOn`: in adventure mode only on a block the item may be placed on. Left unclaimed there, the
    // game's own spawn egg code makes the same test and ends the use.
    if !game.may_build() && !game.can_place_on_in_adventure(pos) {
        return;
    }
    *claimed = true;
    let p = if game.collision_empty(pos) { pos } else { [pos[0] + face[0], pos[1] + face[1], pos[2] + face[2]] };
    let at = [f64::from(p[0]) + 0.5, f64::from(p[1]), f64::from(p[2]) + 0.5];
    let seed = game.level.seed;
    let dimension = game.dim.id();
    if fauna::egg(item, seed, dimension, at) {
        game.award_stat("used", item, 1);
        game.consume_held();
    }
}
