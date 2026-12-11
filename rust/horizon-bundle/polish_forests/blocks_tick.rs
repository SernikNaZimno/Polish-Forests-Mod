// HEAD helper of [[injection]] "tick_block" (hook `tick_block` v1, horizon-client): the scheduled tick of the mod's
// leaves, with the quick fall of leaves cut off from their tree.
fn tick_block(
    level: &mut crate::game::GameLevel<'_>,
    ticks: &mut horizon_world::level::Ticks,
    pos: horizon_core::position::BlockPos,
    state: horizon_world::registry::BlockStateId,
    handled: &mut bool,
) {
    use horizon_world::worldgen::generator::polish_forests::live;
    if *handled || level.client_side {
        return;
    }
    let mut l = super::polish_forests_live::Live { level, ticks };
    *handled = live::scheduled_tick(&mut l, [pos.x, pos.y, pos.z], state);
}
