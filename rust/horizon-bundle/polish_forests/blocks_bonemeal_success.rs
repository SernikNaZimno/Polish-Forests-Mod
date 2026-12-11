// HEAD helper of [[injection]] "bonemeal_success" (hook `is_bonemeal_success` v1, horizon-client): a sapling grows on
// 45% of the bone meal, a bilberry always ripens.
fn bonemeal_success(
    level: &crate::game::GameLevel<'_>,
    pos: horizon_core::position::BlockPos,
    state: horizon_world::registry::BlockStateId,
    success: &mut bool,
) {
    use horizon_world::worldgen::generator::polish_forests::live;
    let mut l = super::polish_forests_live::Read { level };
    if let Some(s) = live::bonemeal_success(&mut l, [pos.x, pos.y, pos.z], state) {
        *success = s;
    }
}
