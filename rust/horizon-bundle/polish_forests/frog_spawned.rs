// HEAD helper of [[injection]] "frog_spawned" (hook `mob_spawned` v1, horizon-client, server side): every frog that
// appears in a biome of `#polishforests:spawns_common_frog` in an overworld of ours is a common frog (Java: the frog
// variant `polishforests:common_frog`, priority 2 in vanilla's variant selection at `finalizeSpawn`): frogs of the
// biome's spawn list, of tadpoles, spawn eggs and commands alike. The variant is the frog's name here
// (polish_forests::place::fauna::frog::MARK). A frog loaded with its chunk is not told of and keeps what it is.
fn frog_spawned(game: &mut crate::game::Game<'_>, dimension: &str, kind: &str, pos: [f64; 3]) {
    use horizon_world::nbt::Tag;
    use horizon_world::worldgen::generator::polish_forests::{fauna, place::commands::vanilla::habitat_of, place::fauna::frog};
    if kind != "minecraft:frog" || dimension != "minecraft:overworld" || !game.native_on("polishforests") {
        return;
    }
    let (x, y, z) = (pos[0].floor() as i32, pos[1].floor() as i32, pos[2].floor() as i32);
    // `FaunaHabitat.of(level.getBiome(pos))`: the plan of a "Poland" world gives the habitat of the column, else the
    // level's biome `polishforests:<habitat>` (as `World::biome` of fauna_tick.rs).
    let habitat = match fauna::frog_habitat(game.level.seed, x, z) {
        None => return,
        Some(Some(habitat)) => Some(habitat),
        Some(None) => (|| {
            let [qx, qy, qz] = game.streaming.biome_zoom.quart_at_block(horizon_core::position::BlockPos::new(x, y, z));
            let (bx, by, bz) = (qx << 2, qy << 2, qz << 2);
            let chunk = game.world.chunks.get(&(bx >> 4, bz >> 4))?;
            let biomes = match &game.world_biomes {
                Some(b) => b,
                None => game.res.biomes(),
            };
            habitat_of(&biomes.list.get(chunk.biome(bx, by, bz) as usize)?.name)
        })(),
    };
    if frog::variant_for(habitat).is_none() {
        return;
    }
    // The hook names no mob: the newest frog at the place, not yet named.
    let here = |m: &horizon_client::mobs::Mob| m.position.x == pos[0] && m.position.y == pos[1] && m.position.z == pos[2];
    if let Some(m) = game.mobs.iter_mut().rev().find(|m| !m.removed && &*m.kind.id == "minecraft:frog" && m.custom_name.is_none() && here(m)) {
        m.custom_name_text = Some(horizon_client::entity_nbt::name_text(&Tag::String(frog::MARK.into())));
        m.custom_name = Some(frog::MARK.to_owned());
        m.needs_sync = true;
    }
}
