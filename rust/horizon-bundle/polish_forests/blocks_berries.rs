// HEAD helper of [[injection]] "berries" (hook `right_click_block` v1, horizon-client): a click on a bilberry with fruit
// picks one or two bilberries (Java `BerryShrubBlock.useWithoutItem`); bone meal on one without fruit goes on.
fn berries(game: &mut crate::game::Game<'_>, pos: [i32; 3], canceled: &mut bool) {
    use horizon_world::worldgen::generator::polish_forests::{live, place::blocks_behavior::plants};
    if *canceled || game.spectator() {
        return;
    }
    // `isSecondaryUseActive` with something in either hand keeps blocks from reacting (the item is used instead).
    if game.native_sneaking() && (game.stack_in(game.selected).is_some() || game.offhand.is_some()) {
        return;
    }
    let picked = game.with_level(|_, level, ticks| {
        let mut l = super::polish_forests_live::Live { level, ticks };
        let picked = live::pick_berries(&mut l, pos);
        if let Some((_, pitch)) = picked {
            let at = [pos[0] as f64 + 0.5, pos[1] as f64 + 0.5, pos[2] as f64 + 0.5];
            l.level.native_play_sound(plants::PICK_SOUND, at, super::polish_forests_live::BLOCKS, 1.0, pitch);
        }
        picked
    });
    if let Some((count, _)) = picked {
        // The click ends here (the block's own use and the item's are skipped); the hand swings as for Java's SUCCESS.
        *canceled = true;
        game.swing_arm();
        let item = horizon_client::items::ItemStack {
            item: std::sync::Arc::from("polishforests:bilberries"),
            count: count.max(1) as u32,
            damage: 0,
            extra: None,
        };
        game.pop_resource(pos, item);
    }
}
