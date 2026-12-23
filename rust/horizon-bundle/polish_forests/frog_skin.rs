// HEAD helper of [[injection]] "frog_skin" (cancellable) on horizon-client's `mobs::render::body`: a common frog (a
// frog named with polish_forests::place::fauna::frog::MARK) is drawn with the frog's model and the texture of the
// variant `polishforests:common_frog` (Java: `frog_variant/common_frog.json`, `asset_id`). The pinned game (62e533e)
// has vanilla's three frog variants built in and reads no variant of a mod, so the name tells the variant.
// Revision-pinned like "shape": `body` is a free function of that file.
fn frog_skin(m: &super::Mob) -> std::ops::ControlFlow<(std::borrow::Cow<'static, str>, std::borrow::Cow<'static, str>)> {
    use horizon_world::worldgen::generator::polish_forests::place::fauna::frog;
    if m.species() == super::Species::Frog && frog::is_common(m.custom_name.as_deref()) {
        return std::ops::ControlFlow::Break(("frog#main".into(), frog::TEXTURE.into()));
    }
    std::ops::ControlFlow::Continue(())
}
