// HEAD helper of [[injection]]s "fauna_config_load" and "fauna_config_reload" (hooks `config_loading` and
// `config_reloading` v1, horizon-client): the fauna switches of the mod's config, `forest_fauna` and `boar_rooting`
// (Java's game rules `polishforests:forest_fauna` and `polishforests:boar_rooting`, R7-2).
fn fauna_config(config: &crate::game::native_configs::NativeConfigFile) {
    if config.mod_id == "polishforests" {
        horizon_world::worldgen::generator::polish_forests::fauna::set_options(&config.text);
    }
}
