// HEAD helper of [[injection]] "commands" (hook `register_commands` v1, horizon-client): the usages of
// `/polishforests`, each with its operator level (find, elevation and highest need level 2; list and here are open).
fn commands(commands: &mut Vec<horizon_client::mod_api::NativeCommand>) {
    use horizon_world::worldgen::generator::polish_forests::commands as pf;
    for (usage, level) in pf::usages() {
        commands.push(if level == 0 {
            horizon_client::mod_api::NativeCommand::new(&usage)
        } else {
            horizon_client::mod_api::NativeCommand::op(&usage, level)
        });
    }
}
