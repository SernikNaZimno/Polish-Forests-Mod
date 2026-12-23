// HEAD helper of [[injection]] "ambience" (hook `player_tick` v1, horizon-client): the forest ambience of the player
// whose server tick ends (Java `ForestAmbience.tick`, R6c-2, R8b-2): the voices of the tall trunks around them.
// Horizon plays a mod's sound for the players near the point (Java sends it to the listener alone).
fn ambience(game: &mut crate::game::Game<'_>) {
    use horizon_world::worldgen::generator::polish_forests::ambience;
    if !game.native_on("polishforests") {
        return;
    }
    let Some(p) = game.native_acting_player() else { return };
    // The sprint as the server has it in this tick (the ticking player's state is the one in place): the hook
    // `player_sprint` tells only what the client asks, so a sprint that ended by itself (a hit, hunger, a wall, a
    // death, another dimension) would stay a running threat to the jays.
    ambience::sprint(p.uuid, game.player.as_ref().is_some_and(|player| player.sprinting));
    let (now, clock) = (game.world.game_time, game.world.day_time);
    let sounds = {
        let level = Level { game: &*game };
        let feet = p.position;
        ambience::tick(&level, p.uuid, &p.dimension, feet, feet[1] + 1.62, p.game_mode == 3, now, clock)
    };
    if sounds.is_empty() {
        return;
    }
    game.with_level(|_, level, _| {
        for s in &sounds {
            // SoundSource.AMBIENT.
            level.native_play_sound(&s.id, s.at, 8, s.volume, s.pitch);
        }
    });
}

struct Level<'a, 'g> {
    game: &'a crate::game::Game<'g>,
}

impl horizon_world::worldgen::generator::polish_forests::ambience::Level for Level<'_, '_> {
    fn has_chunk(&self, chunk_x: i32, chunk_z: i32) -> bool {
        self.game.world.loaded(chunk_x * 16, chunk_z * 16)
    }

    fn height_no_leaves(&self, x: i32, z: i32) -> i32 {
        let world = &self.game.world;
        let (min, top) = (world.shape.min_y, world.shape.max_y());
        if !world.loaded(x, z) {
            return min;
        }
        let facts = self.game.res.facts();
        let items = self.game.res.items();
        let registry = self.game.pack.assets.registry;
        let mut y = top - 1;
        while y >= min {
            let id = world.block(x, y, z);
            let f = facts.get(id);
            if !facts.is_air(id) && (f.legacy_solid || f.waterlogged || f.fluid_level > 0 || is_fluid(&f.name)) {
                let name = registry.state(id).map_or("", |s| s.name.as_str());
                if !items.block_in_tag("minecraft:leaves", name) {
                    return y + 1;
                }
            }
            y -= 1;
        }
        min
    }

    fn biome(&self, x: i32, y: i32, z: i32) -> Option<&str> {
        // `level.getBiome(pos)`: the vanilla zoom picks the noise cell.
        let zoom = self.game.streaming.biome_zoom;
        let [qx, qy, qz] = zoom.quart_at_block(horizon_core::position::BlockPos::new(x, y, z));
        let (bx, by, bz) = (qx << 2, qy << 2, qz << 2);
        let chunk = self.game.world.chunks.get(&(bx >> 4, bz >> 4))?;
        let biomes = match &self.game.world_biomes {
            Some(b) => b,
            None => self.game.res.biomes(),
        };
        biomes.list.get(chunk.biome(bx, by, bz) as usize).map(|b| b.name.as_str())
    }

    fn is_log(&self, x: i32, y: i32, z: i32) -> bool {
        let world = &self.game.world;
        if !world.loaded(x, z) || !(world.shape.min_y..world.shape.max_y()).contains(&y) {
            return false;
        }
        let id = world.block(x, y, z);
        let name = self.game.pack.assets.registry.state(id).map_or("", |s| s.name.as_str());
        self.game.res.items().block_in_tag("minecraft:logs", name)
    }
}

fn is_fluid(name: &str) -> bool {
    name == "minecraft:water" || name == "minecraft:lava"
}
