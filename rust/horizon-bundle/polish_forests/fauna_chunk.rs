// HEAD helper of [[injection]] "fauna_chunk" (hook `chunk_load` v1, horizon-client): a chunk of the overworld that was
// just generated gets the mod's animals of its habitats at a later tick (Java `FaunaSpawner.spawnAtGeneration`, R7-2;
// the hook comes before the chunk's entities and light, so fauna_tick.rs spawns them).
fn fauna_chunk(game: &crate::game::Game<'_>, dimension: &str, chunk: [i32; 2], new: bool) {
    if new && dimension == "minecraft:overworld" && game.native_on("polishforests") {
        horizon_world::worldgen::generator::polish_forests::fauna::chunk_generated(game.level.seed, chunk);
    }
}
