// HEAD helper of [[injection]] "world_close" (hook `level_unload` v1, horizon-client, server side): the overworld of a
// world closed (the server stopped, or its open or its loop failed), so the world of ours the running game read is
// forgotten. The generator hook only sees the overworlds built through `for_world_with_settings`; a superflat or a
// debug world opened next is not one of them, and without this the fauna, the forest ambience, the habitat line and
// the commands would go on reading the closed world there.
fn world_close(game: &crate::game::Game<'_>, dimension: &str) {
    if dimension == "minecraft:overworld" {
        horizon_world::worldgen::generator::polish_forests::commands::close_world(game.level.seed);
    }
}
