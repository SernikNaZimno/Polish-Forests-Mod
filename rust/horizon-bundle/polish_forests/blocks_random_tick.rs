// HEAD helper of [[injection]] "random_tick" (hook `random_tick` v1, horizon-client): the random ticks of the mod's
// saplings (growth into the planner's trees), leaves (reconnection) and bilberries (the season's fruit).
fn random_tick(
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
    *handled = live::random_tick(&mut l, [pos.x, pos.y, pos.z], state);
}
