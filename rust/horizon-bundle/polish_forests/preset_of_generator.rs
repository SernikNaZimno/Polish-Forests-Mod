// HEAD helper of [[injection]] "preset_of" (cancellable) on horizon-client's `save::WorldPreset::of_generator`: a saved
// overworld generator of one of our world types is that world type again (Re-Create shows "Poland", not "Default").
// The pinned body (62e533e) asks the registered presets only for a generator whose `settings` is not one of vanilla's
// names, and ours keeps `minecraft:overworld` there (the vanilla pipeline under our terrain reads it). Only our own
// recognizers are asked here, so every other world takes the pinned body unchanged.
fn preset_of_generator(generator: &super::Tag) -> std::ops::ControlFlow<super::WorldPreset> {
    use horizon_world::worldgen::generator::polish_forests::preset;
    let ours = preset::recognizes(generator)
        || preset::recognizes_gameplay(generator)
        || preset::recognizes_vanilla_forests(generator);
    match ours.then(|| super::custom_presets::recognize(generator)).flatten() {
        Some(found) => std::ops::ControlFlow::Break(super::WorldPreset::Custom(found)),
        None => std::ops::ControlFlow::Continue(()),
    }
}
