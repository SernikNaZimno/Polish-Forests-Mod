// HEAD helper of [[injection]] "fauna_name_tags" (cancellable) on horizon-client's `game::names::Game::name_tags`: the
// name of a mod's animal is its tag (`polishforests:<species>|...`, R7-2), never shown; a name a player gives it with
// a name tag replaces the tag (the animal becomes the vanilla mob again) and shows as usual.
//
// Not the `render_name_tag` hook: the pinned body (62e533e) asks it only when a trait mod is loaded
// (`mod_api::mods()`), which a bundle is not, so the tag would show on the animal under the crosshair. The helper runs
// the pinned body once itself (the guard keeps that call from coming back here) and drops the tags of our names.
// Revision-pinned like "shape": `NameTag` and `name_tags` are private to that file.
fn fauna_name_tags(
    game: &crate::game::Game<'_>,
    camera: glam::DVec3,
    alpha: f64,
) -> std::ops::ControlFlow<Vec<super::NameTag>> {
    use horizon_world::worldgen::generator::polish_forests::place::fauna::body;
    use std::cell::Cell;
    thread_local! {
        static INSIDE: Cell<bool> = const { Cell::new(false) };
    }
    if INSIDE.with(|c| c.replace(true)) {
        return std::ops::ControlFlow::Continue(());
    }
    let mut tags = game.name_tags(camera, alpha);
    INSIDE.with(|c| c.set(false));
    // The name is the last line of a tag (a score may stand above it); a team's prefix may stand before the name.
    tags.retain(|t| {
        !t.lines.last().is_some_and(|(text, _)| {
            let plain = text.plain();
            plain.find(body::PREFIX).is_some_and(|at| body::is_ours(Some(&plain[at..])))
        })
    });
    std::ops::ControlFlow::Break(tags)
}
