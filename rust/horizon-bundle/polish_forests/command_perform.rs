// HEAD helper of [[injection]] "command" (hook `perform_command` v1, horizon-client): a player's `/polishforests`
// line. The immediate replies answer as the command's feedback; a search runs on its own thread and its replies come
// with the server tick ([[injection]] "command_replies").
fn command(
    game: &mut crate::game::Game<'_>,
    player: &horizon_client::mod_api::NativeServerPlayer,
    command: &str,
    ran: &mut bool,
) {
    use horizon_world::worldgen::generator::polish_forests::commands as pf;
    use horizon_world::worldgen::generator::polish_forests::place::commands::vanilla::LevelBiome;
    let fauna = {
        // The living mobs of the level with their custom names (the mod's animals are vanilla mobs named with their
        // tag; `NativeMob` has no name, so it comes from the mob itself).
        let mobs: Vec<pf::Mob> = game
            .native_mobs(&player.dimension)
            .into_iter()
            .map(|n| {
                let mob = game.mobs.iter().find(|m| m.id == n.id && !m.removed);
                pf::Mob {
                    id: n.id,
                    kind: n.kind,
                    name: mob.and_then(|m| m.custom_name.clone()),
                    pos: n.pos,
                    velocity: mob.map_or([0.0; 3], |m| [m.velocity.x, m.velocity.y, m.velocity.z]),
                    on_ground: mob.is_none_or(|m| m.on_ground),
                    baby: mob.is_some_and(|m| m.is_baby()),
                }
            })
            .collect();
        pf::fauna(command, player.permission, player.position, &mobs, game.world.day_time)
    };
    let replies = fauna.or_else(|| {
        let biome = |x: i32, y: i32, z: i32| {
            level_biome(game, x, y, z).map(|b| LevelBiome { name: b.name.clone(), temperature: b.temperature })
        };
        pf::perform(command, player.permission, player.uuid, &player.dimension, player.position, &biome)
    });
    let Some(replies) = replies else {
        return;
    };
    *ran = true;
    for reply in &replies {
        game.native_feedback(text(reply));
    }
}

/// The level's biome at a block (`level.getBiome(pos)`: the vanilla zoom picks the noise cell), `None` without a chunk.
fn level_biome<'a>(game: &'a crate::game::Game<'_>, x: i32, y: i32, z: i32) -> Option<&'a horizon_client::biome::BiomeInfo> {
    let [qx, qy, qz] = game.streaming.biome_zoom.quart_at_block(horizon_core::position::BlockPos::new(x, y, z));
    let (bx, by, bz) = (qx << 2, qy << 2, qz << 2);
    let chunk = game.world.chunks.get(&(bx >> 4, bz >> 4))?;
    let biomes = match &game.world_biomes {
        Some(b) => b,
        None => game.res.biomes(),
    };
    biomes.list.get(chunk.biome(bx, by, bz) as usize)
}

/// A reply of the commands as a chat line (a failure in red, as `sendFailure`).
fn text(reply: &horizon_world::worldgen::generator::polish_forests::place::commands::Reply) -> horizon_client::text::Text {
    let line = msg(&reply.msg);
    if reply.failure { line.with_style(&color(0xFF5555)) } else { line }
}

fn color(rgb: u32) -> horizon_client::text::Style {
    horizon_client::text::Style { color: Some(rgb), ..Default::default() }
}

fn msg(m: &horizon_world::worldgen::generator::polish_forests::place::commands::Msg) -> horizon_client::text::Text {
    use horizon_client::text::{ClickEvent, Style, Text};
    use horizon_world::worldgen::generator::polish_forests::place::commands::Msg;
    match m {
        Msg::Translate { key, args } => Text::translate(key, &args.iter().map(msg).collect::<Vec<_>>()),
        Msg::Literal(s) => Text::literal(s.clone()),
        Msg::Colored(inner, rgb) => msg(inner).with_style(&color(*rgb)),
        Msg::Italic(inner) => msg(inner).with_style(&Style { italic: Some(true), ..Default::default() }),
        Msg::Suggest { text, command, hover } => msg(text).with_style(&Style {
            click: Some(ClickEvent::SuggestCommand(command.clone())),
            hover: Some(Box::new(msg(hover))),
            ..Default::default()
        }),
        Msg::Teleport { x, y, z } => Text::teleport_link(*x, *y, *z),
        Msg::Concat(parts) => parts.iter().fold(Text::empty(), |t, p| t.append(msg(p))),
    }
}
