// HEAD helper of [[injection]] "fauna_name_tag" (hook `render_name_tag` v1, horizon-client): the name of a mod's
// animal is its tag (`polishforests:<species>|...`, R7-2), never shown; a name a player gives it with a name tag
// replaces the tag (the animal becomes the vanilla mob again) and shows as usual.
fn fauna_name_tag(game: &crate::game::Game<'_>, entity_id: u32, visible: &mut bool) {
    use horizon_world::worldgen::generator::polish_forests::place::fauna::body;
    if *visible && game.mobs.iter().any(|m| m.id == entity_id && body::is_ours(m.custom_name.as_deref())) {
        *visible = false;
    }
}
