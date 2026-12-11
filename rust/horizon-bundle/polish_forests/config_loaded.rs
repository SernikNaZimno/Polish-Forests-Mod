// HEAD helper of [[injection]]s "config_load" and "config_reload" (hooks `config_loading` and `config_reloading` v1,
// horizon-client): keeps the text of the options of new "Poland" worlds (a world takes them when it is created) and the
// forest ambience switch.
fn config_loaded(config: &crate::game::native_configs::NativeConfigFile) {
    if config.mod_id == "polishforests" {
        horizon_world::worldgen::generator::polish_forests::preset::set_new_world_options(&config.text);
        horizon_world::worldgen::generator::polish_forests::ambience::set_options(&config.text);
    }
}
