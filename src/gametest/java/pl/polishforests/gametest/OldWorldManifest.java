package pl.polishforests.gametest;

import com.google.gson.GsonBuilder;
import com.google.gson.JsonArray;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import com.mojang.brigadier.exceptions.CommandSyntaxException;
import com.mojang.serialization.JsonOps;
import java.io.IOException;
import java.io.Reader;
import java.io.Writer;
import java.io.InputStreamReader;
import java.io.OutputStreamWriter;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.security.MessageDigest;
import java.security.NoSuchAlgorithmException;
import java.util.HexFormat;
import java.util.IdentityHashMap;
import java.util.LinkedHashMap;
import java.util.Locale;
import java.util.Map;
import java.util.TreeMap;
import java.util.function.IntFunction;
import java.util.zip.GZIPInputStream;
import java.util.zip.GZIPOutputStream;
import net.fabricmc.fabric.api.attachment.v1.AttachmentType;
import net.fabricmc.loader.api.FabricLoader;
import net.minecraft.commands.arguments.blocks.BlockStateParser;
import net.minecraft.core.BlockPos;
import net.minecraft.core.HolderLookup;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.nbt.NbtOps;
import net.minecraft.nbt.TagParser;
import net.minecraft.server.MinecraftServer;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.util.ProblemReporter;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.level.ChunkPos;
import net.minecraft.world.level.block.entity.BlockEntity;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.chunk.LevelChunk;
import net.minecraft.world.level.chunk.LevelChunkSection;
import net.minecraft.world.level.gamerules.GameRules;
import net.minecraft.world.level.levelgen.WorldGenSettings;
import net.minecraft.world.level.storage.TagValueOutput;
import net.minecraft.world.level.storage.WorldData;
import pl.polishforests.climate.ColumnClimates;
import pl.polishforests.season.BerrySeason;
import pl.polishforests.season.SeasonProvider;
import pl.polishforests.season.Seasons;
import pl.polishforests.worldgen.feature.ModFeatures;

/**
 * What a world holds around the player, for {@link OldWorldClientGameTest}: the block states and biomes of 5 × 5 chunks
 * (each section as a hash and as a full list, a palette with run lengths), the block entities with their contents, the
 * chunk attachments of the mod, the entities (UUID, type, position and saved data), the player and the settings of the
 * world. The older version writes it next to the save; the version that opens the world captures the same from it, and
 * {@link OldWorldDiff} compares the two.
 *
 * <p>The class compiles on 1.0.0 as well as on the current version, so it uses nothing that only one of them has.
 */
final class OldWorldManifest {
	/** Chunks around the center chunk on each side. */
	static final int RADIUS = 2;

	private OldWorldManifest() {
	}

	// Capture

	static JsonObject capture(MinecraftServer server, ChunkPos center) {
		ServerLevel level = server.overworld();
		HolderLookup.Provider registries = server.registryAccess();
		JsonObject root = new JsonObject();
		root.addProperty("format", 1);
		root.add("mods", mods());
		root.add("settings", settings(server));
		root.addProperty("chunk_x", center.x());
		root.addProperty("chunk_z", center.z());
		root.addProperty("radius", RADIUS);
		Map<BlockState, String> names = new IdentityHashMap<>();
		JsonArray chunks = new JsonArray();
		for (int x = center.x() - RADIUS; x <= center.x() + RADIUS; x++) {
			for (int z = center.z() - RADIUS; z <= center.z() + RADIUS; z++) {
				chunks.add(chunk(level.getChunk(x, z), names, registries));
			}
		}
		root.add("chunks", chunks);
		root.add("entities", entities(level, center, registries));
		ServerPlayer player = server.getPlayerList().getPlayers().getFirst();
		root.addProperty("player", saved(player, registries));
		return root;
	}

	/** The hash of the blocks of the area alone, to see whether the world still changes. */
	static String blockHash(ServerLevel level, ChunkPos center) {
		MessageDigest digest = sha256();
		Map<BlockState, String> names = new IdentityHashMap<>();
		for (int x = center.x() - RADIUS; x <= center.x() + RADIUS; x++) {
			for (int z = center.z() - RADIUS; z <= center.z() + RADIUS; z++) {
				for (LevelChunkSection section : level.getChunk(x, z).getSections()) {
					digest.update(blocks(section, names).get("hash").getAsString().getBytes(StandardCharsets.UTF_8));
				}
			}
		}
		return HexFormat.of().formatHex(digest.digest(), 0, 8);
	}

	private static JsonObject mods() {
		JsonObject out = new JsonObject();
		FabricLoader.getInstance().getAllMods().stream().filter(m -> m.getContainingMod().isEmpty())
				.sorted(java.util.Comparator.comparing(m -> m.getMetadata().getId()))
				.forEach(m -> out.addProperty(m.getMetadata().getId(), m.getMetadata().getVersion().getFriendlyString()));
		return out;
	}

	static JsonObject settings(MinecraftServer server) {
		ServerLevel level = server.overworld();
		WorldData data = server.getWorldData();
		JsonObject out = new JsonObject();
		out.addProperty("level_name", data.getLevelName());
		out.addProperty("seed", Long.toString(level.getSeed()));
		out.addProperty("game_mode", data.getGameType().getName());
		out.addProperty("difficulty", data.getDifficulty().getSerializedName());
		out.addProperty("difficulty_locked", data.isDifficultyLocked());
		out.addProperty("hardcore", data.isHardcore());
		out.addProperty("commands", data.isAllowCommands());
		out.addProperty("respawn", String.valueOf(data.overworldData().getRespawnData()));
		out.addProperty("dimension_type", level.dimensionTypeRegistration().getRegisteredName());
		out.addProperty("min_y", level.getMinY());
		out.addProperty("max_y", level.getMaxY());
		out.addProperty("game_time", level.getGameTime());
		out.addProperty("clock_time", level.getOverworldClockTime());
		out.addProperty("raining", level.isRaining());
		SeasonProvider season = Seasons.provider();
		out.addProperty("season_provider", season.name());
		out.addProperty("sub_season", season.subSeason(level).name());
		out.addProperty("year_progress", String.format(Locale.ROOT, "%.6f", season.yearProgress(level)));
		JsonObject packs = new JsonObject();
		data.getDataConfiguration().dataPacks().getEnabled().forEach(p -> packs.addProperty(p, "enabled"));
		data.getDataConfiguration().dataPacks().getDisabled().forEach(p -> packs.addProperty(p, "disabled"));
		out.add("data_packs", packs);
		GameRules rules = server.getGameRules();
		Map<String, String> values = new TreeMap<>();
		rules.availableRules().forEach(r -> values.put(r.getIdentifierWithFallback().toString(), rules.getAsString(r)));
		JsonObject gameRules = new JsonObject();
		values.forEach(gameRules::addProperty);
		out.add("game_rules", gameRules);
		out.add("world_gen", WorldGenSettings.CODEC.encodeStart(server.registryAccess().createSerializationContext(JsonOps.INSTANCE),
				server.getWorldGenSettings()).getOrThrow());
		return out;
	}

	private static JsonObject chunk(LevelChunk chunk, Map<BlockState, String> names, HolderLookup.Provider registries) {
		JsonObject out = new JsonObject();
		out.addProperty("x", chunk.getPos().x());
		out.addProperty("z", chunk.getPos().z());
		JsonArray sections = new JsonArray();
		for (int i = 0; i < chunk.getSectionsCount(); i++) {
			LevelChunkSection section = chunk.getSection(i);
			JsonObject s = new JsonObject();
			s.addProperty("y", chunk.getSectionYFromSectionIndex(i));
			s.add("blocks", blocks(section, names));
			s.add("biomes", biomes(section));
			sections.add(s);
		}
		out.add("sections", sections);
		Map<String, String> entities = new TreeMap<>();
		for (Map.Entry<BlockPos, BlockEntity> e : chunk.getBlockEntities().entrySet()) {
			entities.put(e.getKey().toShortString(), e.getValue().saveWithFullMetadata(registries).toString());
		}
		JsonObject blockEntities = new JsonObject();
		entities.forEach(blockEntities::addProperty);
		out.add("block_entities", blockEntities);
		JsonObject attachments = new JsonObject();
		attachment(attachments, chunk, ModFeatures.CHUNK_HABITATS, registries);
		attachment(attachments, chunk, ColumnClimates.TYPE, registries);
		attachment(attachments, chunk, BerrySeason.STAMP, registries);
		out.add("attachments", attachments);
		return out;
	}

	private static <A> void attachment(JsonObject out, LevelChunk chunk, AttachmentType<A> type, HolderLookup.Provider registries) {
		A value = chunk.getAttached(type);
		if (value != null) {
			out.addProperty(type.identifier().toString(), type.persistenceCodec()
					.encodeStart(registries.createSerializationContext(NbtOps.INSTANCE), value).getOrThrow().toString());
		}
	}

	private static JsonObject blocks(LevelChunkSection section, Map<BlockState, String> names) {
		return runs(4096, i -> names.computeIfAbsent(section.getBlockState(i & 15, i >> 8, i >> 4 & 15), BlockStateParser::serialize));
	}

	private static JsonObject biomes(LevelChunkSection section) {
		return runs(64, i -> section.getNoiseBiome(i & 3, i >> 4, i >> 2 & 3).getRegisteredName());
	}

	/** Names in a fixed order as a palette (by first use) and run lengths "count*index", with a hash of both. */
	static JsonObject runs(int size, IntFunction<String> name) {
		Map<String, Integer> palette = new LinkedHashMap<>();
		StringBuilder runs = new StringBuilder();
		int last = -1;
		int count = 0;
		for (int i = 0; i <= size; i++) {
			int id = i == size ? -2 : palette.computeIfAbsent(name.apply(i), k -> palette.size());
			if (id != last && count > 0) {
				runs.append(runs.isEmpty() ? "" : " ").append(count).append('*').append(last);
				count = 0;
			}
			last = id;
			count++;
		}
		JsonArray names = new JsonArray();
		palette.keySet().forEach(names::add);
		JsonObject out = new JsonObject();
		out.addProperty("hash", HexFormat.of().formatHex(sha256().digest((names + runs.toString()).getBytes(StandardCharsets.UTF_8)), 0, 12));
		out.add("palette", names);
		out.addProperty("runs", runs.toString());
		return out;
	}

	private static JsonArray entities(ServerLevel level, ChunkPos center, HolderLookup.Provider registries) {
		Map<String, JsonObject> out = new TreeMap<>();
		for (Entity e : level.getAllEntities()) {
			ChunkPos at = ChunkPos.containing(e.blockPosition());
			if (e instanceof Player || Math.abs(at.x() - center.x()) > RADIUS || Math.abs(at.z() - center.z()) > RADIUS) {
				continue;
			}
			JsonObject o = new JsonObject();
			o.addProperty("uuid", e.getStringUUID());
			o.addProperty("type", BuiltInRegistries.ENTITY_TYPE.getKey(e.getType()).toString());
			o.addProperty("pos", e.getX() + " " + e.getY() + " " + e.getZ());
			o.addProperty("data", saved(e, registries));
			out.put(e.getStringUUID(), o);
		}
		JsonArray list = new JsonArray();
		out.values().forEach(list::add);
		return list;
	}

	private static String saved(Entity e, HolderLookup.Provider registries) {
		TagValueOutput out = TagValueOutput.createWithContext(ProblemReporter.DISCARDING, registries);
		e.saveWithoutId(out);
		return out.buildResult().toString();
	}

	private static MessageDigest sha256() {
		try {
			return MessageDigest.getInstance("SHA-256");
		} catch (NoSuchAlgorithmException e) {
			throw new IllegalStateException(e);
		}
	}

	// Files

	static void write(Path file, JsonObject manifest) {
		try {
			Files.createDirectories(file.getParent());
			try (Writer w = new OutputStreamWriter(new GZIPOutputStream(Files.newOutputStream(file)), StandardCharsets.UTF_8)) {
				new GsonBuilder().disableHtmlEscaping().create().toJson(manifest, w);
			}
		} catch (IOException e) {
			throw new AssertionError("cannot write " + file, e);
		}
	}

	static JsonObject read(Path file) {
		try (Reader r = new InputStreamReader(new GZIPInputStream(Files.newInputStream(file)), StandardCharsets.UTF_8)) {
			return JsonParser.parseReader(r).getAsJsonObject();
		} catch (IOException e) {
			throw new AssertionError("cannot read " + file, e);
		}
	}

	/** One digest over the names and contents of every file of a folder (the original save must stay as it was). */
	static String digest(Path folder) {
		MessageDigest digest = sha256();
		try (var files = Files.walk(folder)) {
			for (Path f : files.filter(Files::isRegularFile).sorted().toList()) {
				digest.update(folder.relativize(f).toString().replace('\\', '/').getBytes(StandardCharsets.UTF_8));
				digest.update(Files.readAllBytes(f));
			}
		} catch (IOException e) {
			throw new AssertionError("cannot read " + folder, e);
		}
		return HexFormat.of().formatHex(digest.digest(), 0, 12);
	}

	// Reading what was written

	/** The names of all places in their order: the opposite of {@link #runs}. */
	static String[] expand(JsonObject runs, int size) {
		JsonArray palette = runs.getAsJsonArray("palette");
		String[] out = new String[size];
		int at = 0;
		for (String run : runs.get("runs").getAsString().split(" ")) {
			int star = run.indexOf('*');
			String name = palette.get(Integer.parseInt(run.substring(star + 1))).getAsString();
			for (int n = Integer.parseInt(run.substring(0, star)); n > 0; n--) {
				out[at++] = name;
			}
		}
		if (at != size) {
			throw new IllegalStateException("Broken run lengths: " + at + " of " + size);
		}
		return out;
	}

	/** The block of a written block state. */
	static String id(String state) {
		int bracket = state.indexOf('[');
		return bracket < 0 ? state : state.substring(0, bracket);
	}

	static CompoundTag parse(String text) {
		try {
			return TagParser.parseCompoundFully(text);
		} catch (CommandSyntaxException e) {
			throw new IllegalStateException("Broken saved data: " + text.substring(0, Math.min(text.length(), 200)), e);
		}
	}
}
