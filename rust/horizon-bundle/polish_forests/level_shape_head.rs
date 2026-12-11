// HEAD helper of [[injection]] "shape" (cancellable) on horizon-client's `game::world_loading::level_shapes`: a "Poland"
// overworld gets the build range of its scale (-64 + 2096 realistic, -64 + 832 gameplay, the Java dimension types),
// so the chunk storage, the lighting and the renderer hold the whole Tatras; the generator takes the same range
// (pipeline.rs `build`). A "Default + Polish Forests" overworld (R8b) keeps the vanilla shape: it only gets its biome
// pack written (02-adapter.md section 27) and returns Continue. Every other world returns Continue and runs the pinned
// body unchanged.
//
// Break carries the whole result, so the body of the pinned `level_shapes` (62e533e) is repeated here for the Nether
// and the End: their shapes still come from the world's enabled data packs. Not type-checked by stage-check.sh (which
// compiles horizon-world only): the paths are the ones the pinned body itself uses.
fn level_shapes(
    world_root: &std::path::Path,
    biomes: &horizon_client::biome::Biomes,
) -> std::ops::ControlFlow<horizon_client::chunk::LevelShapes> {
    use horizon_client::chunk::{LevelShape, LevelShapes};
    use horizon_world::worldgen::generator::polish_forests::preset;
    let stem = horizon_client::save::world_gen_settings(world_root)
        .and_then(|s| s.get("dimensions")?.get("minecraft:overworld").cloned())
        .map(|stem| horizon_client::scoreboard::tag_to_json(&stem));
    if preset::is_vanilla_forests(stem.as_ref()) {
        match horizon_world::worldgen::generator::polish_forests::place::world_pack::install_vanilla_forests(world_root) {
            Ok(0) => {}
            Ok(n) => log::info!("Polish Forests: wrote {n} files of the world's biome pack (Default + Polish Forests)"),
            Err(e) => log::warn!("Polish Forests: the world's biome pack cannot be written: {e}"),
        }
        return std::ops::ControlFlow::Continue(());
    }
    let Some((min_y, height)) = preset::overworld_height(stem.as_ref()) else {
        return std::ops::ControlFlow::Continue(());
    };
    // The biome pack before the game reads the world's packs (02-adapter.md section 15).
    match horizon_world::worldgen::generator::polish_forests::place::world_pack::install(world_root) {
        Ok(0) => {}
        Ok(n) => log::info!("Polish Forests: wrote {n} files of the world's biome pack"),
        Err(e) => log::warn!("Polish Forests: the world's biome pack cannot be written: {e}"),
    }
    let overworld = match LevelShape::new(min_y, height, height, true, false) {
        Ok(shape) => shape,
        Err(e) => {
            log::warn!("Polish Forests: the build range {min_y} + {height} is not one the game accepts: {e:?}");
            return std::ops::ControlFlow::Continue(());
        }
    };
    let mut shapes = LevelShapes::VANILLA;
    let packs = horizon_client::datapack::discover(world_root);
    let enabled_features = horizon_client::save::Level::read(world_root)
        .map(|l| l.enabled_features)
        .unwrap_or_default();
    let enabled = horizon_client::datapack::enabled_ids(world_root, &packs, &enabled_features);
    let enabled: Vec<_> = enabled.iter().filter_map(|id| packs.iter().find(|p| &p.id == id)).collect();
    if !enabled.is_empty() {
        let (overrides, _) = horizon_client::datapack::worldgen_overrides(&enabled, |b| biomes.contains(b));
        for level in ["minecraft:the_nether", "minecraft:the_end"] {
            if let Some(shape) = overrides
                .level_height(level)
                .and_then(|h| LevelShape::new(h.min_y, h.height, h.logical_height, h.has_skylight, h.has_ceiling).ok())
            {
                *shapes.get_mut(level) = shape;
            }
        }
    }
    *shapes.get_mut("minecraft:overworld") = overworld;
    std::ops::ControlFlow::Break(shapes)
}
