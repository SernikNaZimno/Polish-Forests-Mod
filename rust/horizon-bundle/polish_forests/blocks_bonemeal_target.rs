// HEAD helper of [[injection]] "bonemeal_target" (hook `is_valid_bonemeal_target` v1, horizon-client): bone meal takes
// on a sapling with room for its small tree, and on a bilberry without fruit in the fruiting season.
fn bonemeal_target(
    level: &crate::game::GameLevel<'_>,
    pos: horizon_core::position::BlockPos,
    state: horizon_world::registry::BlockStateId,
    valid: &mut Option<bool>,
) {
    use horizon_world::worldgen::generator::polish_forests::live;
    if valid.is_some() {
        return;
    }
    let mut l = super::polish_forests_live::Read { level };
    if let Some(v) = live::bonemeal_target(&mut l, [pos.x, pos.y, pos.z], state) {
        *valid = Some(v);
    }
}
