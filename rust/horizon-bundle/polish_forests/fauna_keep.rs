// HEAD helper of [[injection]] "fauna_keep" (hook `living_conversion_pre` v1, horizon-client, server side): a mod's
// animal lives in a vanilla body, and that body's own conversion is not the animal's. The wild boar is a pig here, and
// lightning would turn it into a zombified piglin (Java `WildBoar` is no `Pig`: lightning only burns it).
fn fauna_keep(game: &crate::game::Game<'_>, entity: u32, cancel: &mut bool) {
    use horizon_world::worldgen::generator::polish_forests::place::fauna::body;
    if game.mobs.iter().any(|m| m.id == entity && !m.removed && body::is_ours(m.custom_name.as_deref())) {
        *cancel = true;
    }
}
