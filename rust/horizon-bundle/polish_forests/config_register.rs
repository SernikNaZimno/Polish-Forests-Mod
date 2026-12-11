// HEAD helper of [[injection]] "config" (hook `register_configs` v1, horizon-client): the mod's common config, the
// options of new "Poland" worlds (the Java Customize screen, 02-adapter.md section 22).
fn config(configs: &mut Vec<crate::game::native_configs::NativeConfig>) {
    use horizon_world::worldgen::generator::polish_forests::place::customize;
    configs.push(crate::game::native_configs::NativeConfig::new(
        "polishforests",
        crate::game::native_configs::NativeConfigKind::Common,
        customize::DEFAULT,
    ));
}
