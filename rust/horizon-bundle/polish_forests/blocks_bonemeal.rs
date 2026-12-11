// HEAD helper of [[injection]] "bonemeal" (hook `perform_bonemeal` v1, horizon-client): a sapling advances (its stage,
// then the planner's tree), a bilberry ripens.
fn bonemeal(
    level: &mut crate::game::GameLevel<'_>,
    ticks: &mut horizon_world::level::Ticks,
    pos: horizon_core::position::BlockPos,
    state: horizon_world::registry::BlockStateId,
) {
    use horizon_world::worldgen::generator::polish_forests::live;
    let mut l = super::polish_forests_live::Live { level, ticks };
    live::perform_bonemeal(&mut l, [pos.x, pos.y, pos.z], state);
}
