// HEAD helper of [[injection]] "fauna_tick" (hook `level_tick_post` v1, horizon-client): one tick of the mod's animals
// in the overworld (R7-2, R8b-2, docs/rust-horizon/02-adapter.md sections 26 and 28). The snapshot (the players, the
// animals: vanilla mobs named `polishforests:<species>|...`, polish_forests::place::fauna::body) goes to
// `polish_forests::fauna::tick`; its commands are applied here: summon a body, rename, push, remove, play a sound, set a
// block.
fn fauna_tick(game: &mut crate::game::Game<'_>, dimension: &str) {
    use horizon_world::worldgen::generator::polish_forests::{fauna, place::fauna as pf};
    if dimension != "minecraft:overworld" || !game.native_on("polishforests") {
        return;
    }
    // The hook also comes while the world is frozen (`/tick freeze`): the minds wait for the game time to move, or
    // the pushes of a fleeing body would pile up on a mob that stands still.
    {
        use std::sync::atomic::{AtomicI64, Ordering};
        static LAST: AtomicI64 = AtomicI64::new(i64::MIN);
        if LAST.swap(game.world.game_time, Ordering::Relaxed) == game.world.game_time {
            return;
        }
    }
    let players = players(game);
    let bodies: Vec<pf::live::Body> = game
        .mobs
        .iter()
        .filter(|m| !m.removed && m.alive() && pf::body::is_ours(m.custom_name.as_deref()))
        .map(|m| pf::live::Body {
            id: m.id,
            name: m.custom_name.clone().unwrap_or_default(),
            pos: pf::Vec3::new(m.position.x, m.position.y, m.position.z),
            velocity: pf::Vec3::new(m.velocity.x, m.velocity.y, m.velocity.z),
            on_ground: m.on_ground,
            baby: m.is_baby(),
        })
        .collect();
    let input = pf::live::TickInput {
        now: game.world.game_time,
        clock: game.world.day_time,
        seed: game.level.seed,
        players,
        bodies,
        spawn_mobs: game.ui.rules.bool("spawn_mobs"),
        mob_griefing: game.ui.rules.bool("mob_griefing"),
        height: (game.world.shape.min_y, game.world.shape.height),
    };
    let commands = {
        let ticking = game.entity_ticking_area();
        let w = World { game: &*game };
        fauna::tick(&input, &w, &|x, _y, z| ticking(x, z))
    };
    if !commands.is_empty() {
        apply(game, dimension, commands);
    }
}

/// The players of the level as the flight reads them: the guests of the server's hub here (the owner of a
/// single-player world is one of them), or the local player of a game without a hub.
fn players(game: &crate::game::Game<'_>) -> Vec<horizon_world::worldgen::generator::polish_forests::place::fauna::flee::Player> {
    use horizon_world::worldgen::generator::polish_forests::place::fauna::{flee::Player, Vec3};
    let mut out = Vec::new();
    if game.lan.is_none()
        && let (Some(v), Some(p)) = (game.player_view(), game.player.as_ref())
    {
        out.push(Player {
            entity_id: -1,
            pos: Vec3::new(v.position.x, v.position.y, v.position.z),
            alive: v.alive,
            spectator: v.spectator,
            sneaking: v.sneaking,
            sprinting: p.sprinting,
            invisible: v.invisible,
            armor_cover: v.armor_cover,
        });
    }
    if let Some(host) = &game.lan {
        for g in host.hub.guests.iter().filter(|g| host.hub.here(g)) {
            out.push(Player {
                entity_id: g.entity_id,
                pos: Vec3::new(g.position[0], g.position[1], g.position[2]),
                alive: !g.dead,
                spectator: g.spectator(),
                sneaking: g.sneaking,
                sprinting: g.sprinting,
                invisible: g.effects.get("invisibility").is_some(),
                // `LivingEntity.getArmorCoverPercentage`: the share of the four armour slots that hold something.
                armor_cover: g.armor.iter().filter(|s| s.is_some()).count() as f32 / 4.0,
            });
        }
    }
    out
}

/// The commands of a tick on the level.
fn apply(
    game: &mut crate::game::Game<'_>,
    dimension: &str,
    commands: Vec<horizon_world::worldgen::generator::polish_forests::place::fauna::live::Command>,
) {
    use horizon_world::nbt::{Compound, Tag};
    use horizon_world::worldgen::generator::polish_forests::place::fauna::live::Command;
    let mut sounds = Vec::new();
    let mut blocks = Vec::new();
    for c in commands {
        match c {
            Command::Spawn { kind, at, yaw, name, baby } => {
                // `/summon` with a compound: no finalizeSpawn, a silent body, the tag as its name (not shown:
                // fauna_name_tags.rs), a young one an `AgeableMob` of age -24000.
                let mut nbt = Compound::new();
                nbt.insert("CustomName".into(), Tag::String(name.as_str().into()));
                nbt.insert("Silent".into(), Tag::Byte(1));
                nbt.insert("Rotation".into(), Tag::List(vec![Tag::Float(yaw.to_bits()), Tag::Float(0f32.to_bits())]));
                if baby {
                    nbt.insert("Age".into(), Tag::Int(-24000));
                }
                game.native_summon(dimension, kind, [at.x, at.y, at.z], nbt);
            }
            Command::Rename { id, name } => {
                if let Some(m) = game.mobs.iter_mut().find(|m| m.id == id && !m.removed) {
                    let text = horizon_client::entity_nbt::name_text(&Tag::String(name.as_str().into()));
                    m.custom_name = Some(name);
                    m.custom_name_text = Some(text);
                    m.needs_sync = true;
                }
            }
            Command::Push { id, velocity } => {
                // The body turns where it is pushed (the game takes the body's yaw from the mob's own, not from its
                // motion) and drops the path its vanilla mind walks, or it would slide sideways against the push.
                if velocity.x != 0.0 || velocity.z != 0.0 {
                    if let Some(m) = game.mobs.iter_mut().find(|m| m.id == id && !m.removed) {
                        let yaw = (-velocity.x).atan2(velocity.z).to_degrees() as f32;
                        m.yaw = yaw;
                        m.body_yaw = yaw;
                        m.head_yaw = yaw;
                        m.ai.nav.stop();
                    }
                }
                game.native_push_mob(dimension, id, [velocity.x, velocity.y, velocity.z]);
            }
            Command::Remove { id } => {
                game.native_remove_mob(dimension, id);
            }
            Command::Sound { id, at, volume, pitch } => sounds.push((id, [at.x, at.y, at.z], volume, pitch)),
            Command::SetBlock { at, block } => blocks.push((at, block)),
        }
    }
    if sounds.is_empty() && blocks.is_empty() {
        return;
    }
    game.with_level(|b, level, ticks| {
        for (id, at, volume, pitch) in sounds {
            // SoundSource.NEUTRAL.
            level.native_play_sound(id, at, 6, volume, pitch);
        }
        for ([x, y, z], block) in blocks {
            if let Some(state) = level.registry.default_state(block) {
                b.set_block(&mut *level, &mut *ticks, horizon_core::position::BlockPos::new(x, y, z), state, 3);
            }
        }
    });
}

/// The server level as the fauna reads it.
struct World<'a, 'g> {
    game: &'a crate::game::Game<'g>,
}

impl World<'_, '_> {
    fn state(&self, x: i32, y: i32, z: i32) -> Option<horizon_world::registry::BlockStateId> {
        let w = &self.game.world;
        if !(w.shape.min_y..w.shape.max_y()).contains(&y) || !w.loaded(x, z) {
            return None;
        }
        Some(w.block(x, y, z))
    }

    fn name(&self, id: horizon_world::registry::BlockStateId) -> &str {
        self.game.pack.assets.registry.state(id).map_or("", |s| s.name.as_str())
    }

    fn property(&self, id: horizon_world::registry::BlockStateId, key: &str) -> Option<&str> {
        self.game.pack.assets.registry.state(id).and_then(|s| s.properties.get(key)).map(String::as_str)
    }

    fn in_tag(&self, tag: &str, name: &str) -> bool {
        self.game.res.items().block_in_tag(tag, name)
    }

    /// Whether a block blocks motion or holds a fluid (`Heightmap.Types.MOTION_BLOCKING`).
    fn motion_blocking(&self, id: horizon_world::registry::BlockStateId) -> bool {
        let facts = self.game.res.facts();
        let f = facts.get(id);
        !facts.is_air(id) && (f.legacy_solid || f.waterlogged || f.fluid != horizon_client::blocks::Fluid::None)
    }

    /// The first free height above the highest motion blocking block, the leaves left out or not.
    fn top(&self, x: i32, z: i32, leaves: bool) -> i32 {
        let w = &self.game.world;
        let min = w.shape.min_y;
        if !w.loaded(x, z) {
            return min;
        }
        let mut y = self.game.world_surface(x, z).min(w.shape.max_y()) - 1;
        while y >= min {
            let id = w.block(x, y, z);
            if self.motion_blocking(id) && (leaves || !self.in_tag("minecraft:leaves", self.name(id))) {
                return y + 1;
            }
            y -= 1;
        }
        min
    }
}

impl horizon_world::worldgen::generator::polish_forests::place::fauna::world::FaunaWorld for World<'_, '_> {
    fn loaded(&self, x: i32, z: i32) -> bool {
        self.game.world.loaded(x, z)
    }

    fn ground_y(&self, x: i32, z: i32) -> i32 {
        self.top(x, z, false)
    }

    fn canopy_y(&self, x: i32, z: i32) -> i32 {
        self.top(x, z, true)
    }

    // `FaunaHabitat.of(level.getBiome(pos))`: the level's biome `polishforests:<habitat>` (a "Default + Polish
    // Forests" world; a "Poland" world's plan gives the habitats first, polish_forests::fauna wraps this world).
    fn biome(&self, x: i32, y: i32, z: i32) -> Option<horizon_world::worldgen::generator::polish_forests::fauna::HabitatBiome> {
        use horizon_world::worldgen::generator::polish_forests::place::commands::vanilla::habitat_of;
        let [qx, qy, qz] = self.game.streaming.biome_zoom.quart_at_block(horizon_core::position::BlockPos::new(x, y, z));
        let (bx, by, bz) = (qx << 2, qy << 2, qz << 2);
        let chunk = self.game.world.chunks.get(&(bx >> 4, bz >> 4))?;
        let biomes = match &self.game.world_biomes {
            Some(b) => b,
            None => self.game.res.biomes(),
        };
        habitat_of(&biomes.list.get(chunk.biome(bx, by, bz) as usize)?.name)
    }

    fn block(&self, x: i32, y: i32, z: i32) -> horizon_world::worldgen::generator::polish_forests::place::fauna::world::Block {
        use horizon_world::worldgen::generator::polish_forests::place::fauna::world::{Block, BlockKind, Fluid, Log, LogOrientation};
        let Some(id) = self.state(x, y, z) else { return Block::AIR };
        let facts = self.game.res.facts();
        if facts.is_air(id) {
            return Block::AIR;
        }
        let f = facts.get(id);
        let name = self.name(id);
        let kind = match name {
            "minecraft:grass_block" => BlockKind::GrassBlock,
            "minecraft:dirt" => BlockKind::Dirt,
            "minecraft:coarse_dirt" => BlockKind::CoarseDirt,
            "minecraft:rooted_dirt" => BlockKind::RootedDirt,
            "minecraft:mud" => BlockKind::Mud,
            "minecraft:snow" => BlockKind::SnowLayer,
            _ => BlockKind::Other,
        };
        let fluid = match f.fluid {
            horizon_client::blocks::Fluid::Water => Fluid::Water,
            horizon_client::blocks::Fluid::Lava => Fluid::Other,
            horizon_client::blocks::Fluid::None if f.waterlogged => Fluid::Water,
            horizon_client::blocks::Fluid::None => Fluid::None,
        };
        let log = self.in_tag("minecraft:logs", name).then(|| {
            let radius_px = self.property(id, "radius").and_then(|r| r.parse::<u8>().ok());
            let orientation = match (self.property(id, "parent"), self.property(id, "axis")) {
                (Some("down"), _) => LogOrientation::Upright,
                (Some("up"), _) => LogOrientation::Neither,
                (Some(_), _) => LogOrientation::Lying,
                (None, Some("x" | "z")) => LogOrientation::Lying,
                (None, _) => LogOrientation::Upright,
            };
            Log { radius_px, orientation }
        });
        // The collision top: a full cube, else the outline's top for a block that blocks motion (an approximation of
        // the collision shape, which the helpers cannot read).
        let collision_top = if f.full_collision {
            Some(1.0)
        } else if f.legacy_solid {
            f.outline.iter().map(|b| b[4]).fold(None, |a: Option<f64>, t| Some(a.map_or(t, |a| a.max(t))))
        } else {
            None
        };
        Block {
            kind,
            spawnable_on: self.in_tag("polishforests:forest_animals_spawnable_on", name),
            frogs_spawnable_on: self.in_tag("minecraft:frogs_spawnable_on", name),
            leaves: self.in_tag("minecraft:leaves", name),
            sapling: self.in_tag("minecraft:saplings", name),
            climbable: self.in_tag("minecraft:climbable", name),
            log,
            fluid,
            collision_top,
            sturdy_top: f.sturdy_full & (1 << 1) != 0,
            replaceable: f.replaceable,
        }
    }

    fn raw_brightness(&self, x: i32, y: i32, z: i32) -> i32 {
        let w = &self.game.world;
        if !w.loaded(x, z) {
            return 0;
        }
        let light = w.light(x, y, z);
        i32::from(light & 15).max(i32::from(light >> 4))
    }

    fn box_has_fluid(&self, b: &horizon_world::worldgen::generator::polish_forests::place::fauna::world::Aabb) -> bool {
        self.blocks_in(b).any(|(x, y, z)| self.block(x, y, z).has_fluid())
    }

    fn box_blocked(&self, b: &horizon_world::worldgen::generator::polish_forests::place::fauna::world::Aabb, through_leaves: bool) -> bool {
        self.blocks_in(b).any(|(x, y, z)| {
            if !self.game.world.loaded(x, z) {
                return true;
            }
            let block = self.block(x, y, z);
            if through_leaves && block.leaves {
                return false;
            }
            block.has_fluid() || block.collision_top.is_some_and(|top| f64::from(y) + top > b.min.y)
        })
    }
}

impl World<'_, '_> {
    /// The block positions a box touches.
    fn blocks_in(
        &self,
        b: &horizon_world::worldgen::generator::polish_forests::place::fauna::world::Aabb,
    ) -> impl Iterator<Item = (i32, i32, i32)> {
        let (x0, x1) = (b.min.x.floor() as i32, (b.max.x - 1e-7).floor() as i32);
        let (y0, y1) = (b.min.y.floor() as i32, (b.max.y - 1e-7).floor() as i32);
        let (z0, z1) = (b.min.z.floor() as i32, (b.max.z - 1e-7).floor() as i32);
        (x0..=x1).flat_map(move |x| (y0..=y1).flat_map(move |y| (z0..=z1).map(move |z| (x, y, z))))
    }
}
