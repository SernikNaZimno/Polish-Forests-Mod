// HEAD helper of [[injection]] "season_colors" (hook `biome_colors` v1, horizon-client): the foliage color of the mod's
// biomes through the year of the built-in calendar (R6b-2; `place::season::colors::biome_foliage`). Grass and water
// keep their colors, as in Java.
fn season_colors(game: &crate::game::Game<'_>, biome: &str, colors: &mut horizon_client::biome::BiomeColors) {
    use horizon_world::worldgen::generator::polish_forests::place::season::{calendar::SeasonState, colors as sc};
    if !biome.starts_with("polishforests:") || !game.native_on("polishforests") {
        return;
    }
    let step = SeasonState::built_in(game.world.day_time).curve_step();
    if let Some(foliage) = sc::biome_foliage_of(biome, step) {
        colors.foliage = foliage;
    }
}
