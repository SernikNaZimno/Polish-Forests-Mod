// HEAD helper of [[injection]] "season_tick" (hook `tick` v1, horizon-client): the window asks the biome colors again
// when the color step of the season changes (36 a year) and when a world opens (`ClientSeasonPhase.tick`).
fn season_tick(game: &mut crate::game::Game<'_>) {
    use horizon_world::worldgen::generator::polish_forests::place::season::calendar::SeasonState;
    use std::sync::atomic::{AtomicI64, Ordering};
    static SHOWN: AtomicI64 = AtomicI64::new(i64::MIN);
    if !game.native_window() || game.player.is_none() {
        SHOWN.store(i64::MIN, Ordering::Relaxed);
        return;
    }
    let step = i64::from(SeasonState::built_in(game.world.day_time).curve_step());
    if SHOWN.swap(step, Ordering::Relaxed) != step {
        game.native_refresh_biome_colors();
    }
}
