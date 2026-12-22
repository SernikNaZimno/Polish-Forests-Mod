// HEAD helper of [[injection]] "fauna_tick" (hook `level_tick_post` v1, horizon-client): one tick of the mod's animals
// in the overworld (R7-2, R8b-2, R7-3a, R7-3b; docs/rust-horizon/02-adapter.md sections 26, 28, 30 and 32). The
// snapshot (the players, the animals: vanilla mobs named `polishforests:<species>|...`,
// polish_forests::place::fauna::body) goes to `polish_forests::fauna::tick`; its commands are applied here: summon a
// body, rename, push, fly by a velocity, put at a place, remove, walk a path, stop, look, jump, set the age, play a
// sound, set a block. The bodies of the roe deer, the wild boar and the Eurasian jay are the mod's: their vanilla
// goals are taken away here and they move only as the commands say.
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
    own_bodies(game);
    // A body that died is seen once more, the tick its death begins (`death_time` 1), for its death sound.
    let bodies: Vec<pf::live::Body> = game
        .mobs
        .iter()
        .filter(|m| !m.removed && (m.alive() || m.death_time == 1) && pf::body::is_ours(m.custom_name.as_deref()))
        .map(|m| pf::live::Body {
            id: m.id,
            name: m.custom_name.clone().unwrap_or_default(),
            pos: pf::Vec3::new(m.position.x, m.position.y, m.position.z),
            velocity: pf::Vec3::new(m.velocity.x, m.velocity.y, m.velocity.z),
            on_ground: m.on_ground,
            baby: m.is_baby(),
            alive: m.alive(),
            no_ai: m.no_ai,
            age: i64::from(m.age),
            yaw: m.yaw,
            in_water: m.fluids.in_water,
            on_fire: m.fire_ticks > 0,
            path_in_progress: m.ai.nav.is_in_progress(),
            age_locked: m.extra.age_locked,
            // `getLastDamageSource` with the body's age at the blow.
            hurt: m.last_damage.map(|(d, stamp)| pf::live::Hurt {
                stamp,
                from: d.from.map(|p| pf::Vec3::new(p[0], p[1], p[2])),
                panics: d.causes_panic(),
            }),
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
        let spawned = commands.iter().any(|c| matches!(c, pf::live::Command::Spawn { .. }));
        apply(game, dimension, commands);
        // A body summoned in this tick is the mod's before its first tick, where the game has it by now.
        if spawned {
            own_bodies(game);
        }
    }
}

/// Every living body of a species with its own mind is made the mod's (each tick: see [`own_body`]).
fn own_bodies(game: &mut crate::game::Game<'_>) {
    use horizon_world::worldgen::generator::polish_forests::place::fauna as pf;
    for m in game.mobs.iter_mut().filter(|m| !m.removed && m.alive()) {
        let Some(species) = m.custom_name.as_deref().and_then(pf::body::species_of) else { continue };
        if pf::live::ground(species) {
            own_body(m, species);
        } else if pf::live::flies(species) {
            own_jay(m, species);
        }
    }
}

/// The vanilla body of a roe deer (a cow) or a wild boar (a pig) made the mod's own, each tick it is not: the vanilla
/// goals come back whenever the game builds the mob anew (a load from the save), the attributes and the loot table
/// stay in its save.
fn own_body(m: &mut horizon_client::mobs::Mob, species: horizon_world::worldgen::generator::polish_forests::place::fauna::profile::Species) {
    // The goals of the cow and the pig (mobs/farm.rs): panic, breed, tempt, follow the parent, stroll, look around.
    // The mind of the mod does all of it (or Java has none of it: no breeding, no following of food); only the
    // floating in water stays (Java: `FloatToSurfaceOfFluid`). The path of a vanilla goal is dropped once.
    const VANILLA: [&str; 7] = ["Panic", "Breed", "Tempt", "FollowParent", "Stroll", "LookAtPlayer", "RandomLookAround"];
    drop_goals(m, &VANILLA);
    own_traits(m, species);
    // A dispenser saddles a grown pig whatever a player's hand may do (fauna_interact.rs): no saddle stays on a wild
    // boar, or an empty hand would mount it.
    if m.extra.saddled {
        m.set_saddle(None);
    }
}

/// The vanilla body of a Eurasian jay (a parrot) made the mod's own, each tick it is not (see [`own_body`]): no goal
/// of the parrot is left, it walks and steers as a ground animal (Java's jay has the default navigation and move
/// control: its flight is the mod's own motion, `Command::Fly`), and its box is the jay's.
fn own_jay(m: &mut horizon_client::mobs::Mob, species: horizon_world::worldgen::generator::polish_forests::place::fauna::profile::Species) {
    use horizon_client::mobs::control::{MoveKind, Operation};
    use horizon_client::mobs::finalize::{self, Attr};
    use horizon_client::mobs::nav::NavKind;
    use std::sync::{Arc, Mutex};
    // The goals of the parrot (mobs/tame.rs `register_parrot`): panic, look at a player, sit when told, follow its
    // owner, wander by flight, land on its owner's shoulder, follow other mobs (to imitate them). The jay of Java
    // has none of it (not tameable; `fauna_interact.rs` keeps the taming seeds away); the floating in water stays
    // (Java: `FloatToSurfaceOfFluid`). Without `LandOnOwnersShoulder` it never rides a shoulder, and it is no one's
    // to sit; the parrot's dance at a jukebox only poses the vanilla model, which is not drawn, and it imitates no
    // mob because the body is silent.
    const VANILLA: [&str; 7] = ["TamePanic", "LookAtPlayer", "SitWhenOrdered", "FollowOwner", "ParrotWander", "LandOnOwnersShoulder", "FollowMobGoal"];
    drop_goals(m, &VANILLA);
    // The parrot's flying navigation and move control (which would also switch its gravity off while it flies a
    // path): the hops of the jay are paths on the ground.
    if m.ai.nav.kind != NavKind::Ground {
        m.nav_stop();
        m.ai.nav.kind = NavKind::Ground;
    }
    if m.ai.mov.kind != MoveKind::Ground {
        m.ai.mov.kind = MoveKind::Ground;
        m.ai.mov.operation = Operation::Wait;
        m.no_gravity = false;
    }
    // The jay's box (0.4 x 0.3, the eyes at 0.25) instead of the parrot's (0.5 x 0.9): the perches and the routes
    // are planned for it. The game reads the box from the mob's type each time, so the body gets its own copy of the
    // type with the jay's size; one copy serves every jay.
    let e = species.entity();
    let (width, height, eye) = (f64::from(e.width), f64::from(e.height), f64::from(e.eye_height));
    if m.kind.width != width || m.kind.height != height || m.kind.eye_height != eye {
        type Kind = Arc<horizon_client::mobs::MobType>;
        static SIZED: Mutex<Option<(Kind, Kind)>> = Mutex::new(None);
        let mut sized = SIZED.lock().unwrap_or_else(|p| p.into_inner());
        let jay = match sized.as_ref().filter(|(from, _)| Arc::ptr_eq(from, &m.kind)) {
            Some((_, jay)) => jay.clone(),
            None => {
                let mut kind = (*m.kind).clone();
                kind.width = width;
                kind.height = height;
                kind.eye_height = eye;
                let jay = Arc::new(kind);
                *sized = Some((m.kind.clone(), jay.clone()));
                jay
            }
        };
        m.kind = jay;
    }
    own_traits(m, species);
    // `Attributes.FLYING_SPEED` of `EurasianJay.createAttributes` (nothing reads it: the flight has its own speeds).
    if let Some(speed) = species.attributes().flying_speed
        && finalize::base_value(m, Attr::FlyingSpeed) != speed
    {
        finalize::set_base(m, Attr::FlyingSpeed, speed);
    }
}

/// Takes the vanilla goals away from a body that has one of `vanilla`: the game gives them back whenever it builds
/// the mob anew. Only the floating in water stays; the path of a vanilla goal is dropped once.
fn drop_goals(m: &mut horizon_client::mobs::Mob, vanilla: &[&str]) {
    if vanilla.iter().any(|g| m.ai.goals.has(g)) {
        m.ai.goals.clear();
        m.ai.targets.clear();
        m.ai.goals.add(0, horizon_client::mobs::goals::Float);
        m.ai.nav.can_float = true;
        m.ai.pending_path = None;
        m.ai.panicking = false;
        m.nav_stop();
    }
}

/// What every body of the mod's own gets of its species: no path through water, the attributes, no vanilla loot.
fn own_traits(m: &mut horizon_client::mobs::Mob, species: horizon_world::worldgen::generator::polish_forests::place::fauna::profile::Species) {
    use horizon_client::mobs::finalize::{self, Attr};
    use horizon_client::mobs::path::PathType;
    // `setPathfindingMalus(PathType.WATER, -1)`: no path leads through water.
    if m.malus(PathType::Water) != -1.0 {
        m.set_malus(PathType::Water, -1.0);
    }
    // `createAttributes` of the species.
    let a = species.attributes();
    if finalize::base_value(m, Attr::MaxHealth) != a.max_health {
        // A body at full health (a new one) gets the health of the species.
        let full = m.health >= m.attrs.max_health;
        finalize::set_base(m, Attr::MaxHealth, a.max_health);
        if full {
            m.health = m.attrs.max_health;
        }
    }
    if finalize::base_value(m, Attr::MovementSpeed) != a.movement_speed {
        finalize::set_base(m, Attr::MovementSpeed, a.movement_speed);
    }
    if finalize::base_value(m, Attr::FollowRange) != a.follow_range {
        finalize::set_base(m, Attr::FollowRange, a.follow_range);
    }
    // Java ships no loot table for its animals: nothing drops but experience. The table of the species' own name
    // (none exists) instead of the cow's leather and beef (or the parrot's feathers).
    if m.extra.death_loot_table.is_none() {
        m.extra.death_loot_table = Some(format!("polishforests:entities/{}", species.profile().species));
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
    // The commands for the bodies' navigation, applied below in their order.
    let mut moves = Vec::new();
    for c in commands {
        match c {
            Command::Walk { .. } | Command::Stop { .. } | Command::Look { .. } | Command::Jump { .. } | Command::SetAge { .. } => moves.push(c),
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
            Command::Fly { id, velocity, yaw } => {
                // The velocity of the body's next move (`setDeltaMovement`): the game's tick moves the body by it
                // with collisions, and only then lets gravity and drag change it; the next `Fly` replaces that.
                // No path beside the flight; the body, and the head with it, turned the way it flies.
                let finite = velocity.x.is_finite() && velocity.y.is_finite() && velocity.z.is_finite();
                if let Some(m) = game.mobs.iter_mut().find(|m| m.id == id && !m.removed).filter(|_| finite) {
                    m.velocity = horizon_core::geometry::Vec3::new(velocity.x, velocity.y, velocity.z);
                    m.fall_distance = 0.0;
                    m.ai.nav.stop();
                    if let Some(yaw) = yaw {
                        m.yaw = yaw;
                        m.body_yaw = yaw;
                        m.head_yaw = yaw;
                    }
                }
            }
            Command::Place { id, at } => {
                // `setPos` and `setDeltaMovement(ZERO)`: the end of a flight. Not a teleport for the eyes: the place
                // of the last tick is kept, so a client draws the last step of the flight.
                let finite = at.x.is_finite() && at.y.is_finite() && at.z.is_finite();
                if let Some(m) = game.mobs.iter_mut().find(|m| m.id == id && !m.removed).filter(|_| finite) {
                    m.position = horizon_core::geometry::Vec3::new(at.x, at.y, at.z);
                    m.velocity = horizon_core::geometry::Vec3::new(0.0, 0.0, 0.0);
                    m.fall_distance = 0.0;
                    m.ai.nav.stop();
                    m.needs_sync = true;
                }
            }
            Command::Remove { id } => {
                game.native_remove_mob(dimension, id);
            }
            Command::Sound { id, at, volume, pitch } => sounds.push((id, [at.x, at.y, at.z], volume, pitch)),
            Command::SetBlock { at, block } => blocks.push((at, block)),
        }
    }
    if !moves.is_empty() {
        // The mobs out of the game for the while, so that one world of this tick serves every path search.
        let mut mobs = std::mem::take(&mut game.mobs);
        {
            let w = game.mob_world_base(&[]);
            let index: std::collections::HashMap<u32, usize> = mobs.iter().enumerate().filter(|(_, m)| !m.removed).map(|(i, m)| (m.id, i)).collect();
            for c in moves {
                let (Command::Walk { id, .. } | Command::Stop { id } | Command::Look { id, .. } | Command::Jump { id } | Command::SetAge { id, .. }) = &c else {
                    continue;
                };
                let Some(m) = index.get(id).map(|&i| &mut mobs[i]) else { continue };
                match c {
                    Command::Walk { to, speed, reach, .. } => {
                        // `MoveToWalkTarget`: a path to the place; of several places the first that a path reaches
                        // (`Path.canReach`), else the first with a path at all. No path: the body keeps what it has.
                        let mut best: Option<horizon_client::mobs::path::Path> = None;
                        for p in &to {
                            let block = [p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32];
                            if let Some(path) = m.create_path_to(&w, block, reach) {
                                if path.reached {
                                    best = Some(path);
                                    break;
                                }
                                best.get_or_insert(path);
                            }
                        }
                        if let Some(path) = best {
                            // The searches for the other places left their own target on the navigation.
                            m.ai.nav.target_pos = Some(path.target);
                            m.nav_move_to_path(&w, Some(path), f64::from(speed));
                        }
                    }
                    Command::Stop { .. } => m.nav_stop(),
                    Command::Look { at, .. } => m.look_at([at.x, at.y, at.z]),
                    Command::Jump { .. } => m.ai.jump = true,
                    Command::SetAge { age, .. } => horizon_client::mobs::finalize::set_age(m, age),
                    _ => {}
                }
            }
        }
        game.mobs = mobs;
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

    // `LivingEntity.hasLineOfSight`: the game's own ray against the blocks' collision shapes, eye to eye.
    fn sight_clear(
        &self,
        from: horizon_world::worldgen::generator::polish_forests::place::fauna::Vec3,
        to: horizon_world::worldgen::generator::polish_forests::place::fauna::Vec3,
    ) -> bool {
        use horizon_core::geometry::Vec3;
        self.game.mob_world_base(&[]).line_of_sight(Vec3::new(from.x, from.y, from.z), Vec3::new(to.x, to.y, to.z))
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
