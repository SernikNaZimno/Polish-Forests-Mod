package pl.polishforests.gametest;

import com.google.gson.GsonBuilder;
import com.google.gson.JsonArray;
import com.google.gson.JsonElement;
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
import java.util.ArrayList;
import java.util.HexFormat;
import java.util.IdentityHashMap;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Set;
import java.util.TreeMap;
import java.util.function.Function;
import java.util.zip.GZIPInputStream;
import java.util.zip.GZIPOutputStream;
import net.fabricmc.fabric.api.attachment.v1.AttachmentType;
import net.fabricmc.loader.api.FabricLoader;
import net.minecraft.commands.arguments.blocks.BlockStateParser;
import net.minecraft.core.BlockPos;
import net.minecraft.core.HolderLookup;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.nbt.ListTag;
import net.minecraft.nbt.NbtOps;
import net.minecraft.nbt.Tag;
import net.minecraft.nbt.TagParser;
import net.minecraft.resources.Identifier;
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
import pl.polishforests.PolishForests;
import pl.polishforests.climate.ColumnClimates;
import pl.polishforests.season.BerrySeason;
import pl.polishforests.season.SeasonProvider;
import pl.polishforests.season.Seasons;
import pl.polishforests.worldgen.feature.ModFeatures;

/**
 * What a world holds around the player, for {@link OldWorldClientGameTest}: the block states and biomes of 5 × 5 chunks
 * (each section as a hash and as a full list, a palette with run lengths), the block entities with their contents, the
 * chunk attachments of the mod, the entities (UUID, type, position and saved data), the player and the settings of the
 * world. The older version writes it next to the save; the newer one captures the same from the opened world, and
 * {@link #compare} lists everything that is missing or different. Things only the newer version has (a new block property
 * with its default value, a new game rule, a new field) are notes, not differences.
 *
 * <p>The class compiles on 1.0.0 as well as on the current version, so it uses nothing that only one of them has.
 */
final class OldWorldManifest {
	/** Chunks around the center chunk on each side. */
	static final int RADIUS = 2;
	private static final int EXAMPLES = 25;
	/** Fields of a saved entity that change by themselves while the world runs. */
	private static final Set<String> MOVING = Set.of("Motion", "OnGround", "fall_distance");
	/** Fields of the saved player that must not change; the others are only reported. */
	private static final Set<String> PLAYER = Set.of("Pos", "Rotation", "Dimension", "Inventory", "EnderItems", "equipment",
			"SelectedItemSlot", "XpLevel", "XpP", "XpTotal", "Health", "foodLevel", "playerGameType");
	/** Settings that go on by themselves. */
	private static final Set<String> RUNNING = Set.of("game_time");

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
	private static JsonObject runs(int size, java.util.function.IntFunction<String> name) {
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

	private static String[] expand(JsonObject runs, int size) {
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

	// Comparison

	/** One kind of thing compared: how many, how many differ or are missing, and what only the newer version has. */
	static final class Part {
		final String name;
		long compared;
		long different;
		long notes;
		private final List<String> examples = new ArrayList<>();
		private final List<String> noteExamples = new ArrayList<>();

		private Part(String name) {
			this.name = name;
		}

		private void differ(String line) {
			different++;
			if (examples.size() < EXAMPLES) {
				examples.add(line);
			}
		}

		private void note(String line) {
			notes++;
			if (noteExamples.size() < EXAMPLES && !noteExamples.contains(line)) {
				noteExamples.add(line);
			}
		}
	}

	record Result(List<Part> parts) {
		/** What must not happen: things of the older version that are missing or different. */
		List<String> failures(String when) {
			List<String> out = new ArrayList<>();
			for (Part p : parts) {
				if (p.different > 0) {
					out.add(when + ": " + p.different + " of " + p.compared + " " + p.name + " differ, first: " + p.examples.getFirst());
				}
			}
			return out;
		}

		String text(String indent) {
			StringBuilder out = new StringBuilder();
			for (Part p : parts) {
				out.append(String.format(Locale.ROOT, "%s%-15s compared %8d, different %d%s%n", indent, p.name, p.compared, p.different,
						p.notes > 0 ? ", only reported " + p.notes : ""));
				p.examples.forEach(e -> out.append(indent).append("    DIFFERENT ").append(e).append('\n'));
				p.noteExamples.forEach(e -> out.append(indent).append("    note: ").append(e).append('\n'));
			}
			return out.toString();
		}
	}

	/** Compares what the older version wrote with what the opened world holds now. */
	static Result compare(JsonObject old, JsonObject now) {
		Part blocks = new Part("blocks");
		Part biomes = new Part("biome cells");
		Part blockEntities = new Part("block entities");
		Part items = new Part("item stacks");
		Part attachments = new Part("chunk data");
		Part entities = new Part("entities");
		Part player = new Part("player fields");
		Part settings = new Part("settings");
		Map<String, JsonObject> chunksNow = new LinkedHashMap<>();
		now.getAsJsonArray("chunks").forEach(c -> chunksNow.put(chunkName(c.getAsJsonObject()), c.getAsJsonObject()));
		for (JsonElement c : old.getAsJsonArray("chunks")) {
			JsonObject before = c.getAsJsonObject();
			JsonObject after = chunksNow.get(chunkName(before));
			if (after == null) {
				blocks.differ("chunk " + chunkName(before) + " is missing");
				continue;
			}
			sections(before, after, blocks, biomes);
			strings(before.getAsJsonObject("block_entities"), after.getAsJsonObject("block_entities"), blockEntities, Set.of(), null);
			strings(before.getAsJsonObject("attachments"), after.getAsJsonObject("attachments"), attachments, Set.of(), "chunk " + chunkName(before));
			for (Map.Entry<String, JsonElement> e : before.getAsJsonObject("block_entities").entrySet()) {
				JsonElement other = after.getAsJsonObject("block_entities").get(e.getKey());
				items(e.getKey(), parse(e.getValue().getAsString()), other == null ? null : parse(other.getAsString()), items);
			}
		}
		Map<String, JsonObject> entitiesNow = new LinkedHashMap<>();
		now.getAsJsonArray("entities").forEach(e -> entitiesNow.put(e.getAsJsonObject().get("uuid").getAsString(), e.getAsJsonObject()));
		for (JsonElement e : old.getAsJsonArray("entities")) {
			JsonObject before = e.getAsJsonObject();
			String name = before.get("type").getAsString() + " " + before.get("uuid").getAsString();
			JsonObject after = entitiesNow.remove(before.get("uuid").getAsString());
			entities.compared++;
			if (after == null) {
				entities.differ(name + " at " + before.get("pos").getAsString() + " is missing");
				continue;
			}
			for (String key : List.of("type", "pos")) {
				if (!before.get(key).equals(after.get(key))) {
					entities.differ(name + ": " + key + " " + before.get(key).getAsString() + " -> " + after.get(key).getAsString());
				}
			}
			CompoundTag tag = parse(before.get("data").getAsString());
			CompoundTag tagNow = parse(after.get("data").getAsString());
			tags(name, tag, tagNow, entities, MOVING, true);
			items(name, tag, tagNow, items);
		}
		entitiesNow.values().forEach(e -> entities.note("new entity " + e.get("type").getAsString() + " at " + e.get("pos").getAsString()));
		CompoundTag playerBefore = parse(old.get("player").getAsString());
		CompoundTag playerNow = parse(now.get("player").getAsString());
		for (String key : playerBefore.keySet()) {
			player.compared++;
			List<String> changed = new ArrayList<>();
			List<String> added = new ArrayList<>();
			tag(key, playerBefore.get(key), playerNow.get(key), changed, added);
			changed.forEach(PLAYER.contains(key) ? player::differ : player::note);
			added.forEach(player::note);
		}
		items("player", playerBefore, playerNow, items);
		json("", old.get("settings"), now.get("settings"), settings);
		return new Result(List.of(blocks, biomes, blockEntities, items, attachments, entities, player, settings));
	}

	private static String chunkName(JsonObject chunk) {
		return chunk.get("x").getAsInt() + " " + chunk.get("z").getAsInt();
	}

	private static void sections(JsonObject before, JsonObject after, Part blocks, Part biomes) {
		Map<Integer, JsonObject> now = new LinkedHashMap<>();
		after.getAsJsonArray("sections").forEach(s -> now.put(s.getAsJsonObject().get("y").getAsInt(), s.getAsJsonObject()));
		int cx = before.get("x").getAsInt() << 4;
		int cz = before.get("z").getAsInt() << 4;
		for (JsonElement e : before.getAsJsonArray("sections")) {
			JsonObject s = e.getAsJsonObject();
			int y = s.get("y").getAsInt();
			JsonObject t = now.get(y);
			if (t == null) {
				blocks.differ("section " + y + " of chunk " + chunkName(before) + " is missing");
				continue;
			}
			section(s.getAsJsonObject("blocks"), t.getAsJsonObject("blocks"), 4096, blocks,
					i -> (cx + (i & 15)) + " " + ((y << 4) + (i >> 8)) + " " + (cz + (i >> 4 & 15)), true);
			section(s.getAsJsonObject("biomes"), t.getAsJsonObject("biomes"), 64, biomes,
					i -> (cx + (i & 3) * 4) + " " + ((y << 4) + (i >> 4) * 4) + " " + (cz + (i >> 2 & 3) * 4), false);
		}
	}

	private static void section(JsonObject before, JsonObject after, int size, Part part, java.util.function.IntFunction<String> at, boolean states) {
		part.compared += size;
		if (before.get("hash").equals(after.get("hash"))) {
			return;
		}
		String[] a = expand(before, size);
		String[] b = expand(after, size);
		for (int i = 0; i < size; i++) {
			if (a[i].equals(b[i])) {
				continue;
			}
			String added = states ? newProperties(a[i], b[i]) : null;
			if (added == null) {
				part.differ(at.apply(i) + ": " + a[i] + " -> " + b[i]);
			} else {
				part.note("new property with its default value: " + added);
			}
		}
	}

	/** The new properties when the state is the old one with nothing but new properties at their default, otherwise null. */
	private static String newProperties(String before, String after) {
		String id = id(before);
		if (!id.equals(id(after))) {
			return null;
		}
		Map<String, String> a = properties(before);
		Map<String, String> b = properties(after);
		for (Map.Entry<String, String> e : a.entrySet()) {
			if (!e.getValue().equals(b.remove(e.getKey()))) {
				return null;
			}
		}
		Map<String, String> defaults = properties(BlockStateParser.serialize(BuiltInRegistries.BLOCK.getValue(Identifier.parse(id)).defaultBlockState()));
		for (Map.Entry<String, String> e : b.entrySet()) {
			if (!e.getValue().equals(defaults.get(e.getKey()))) {
				return null;
			}
		}
		return id + " " + b;
	}

	private static String id(String state) {
		int bracket = state.indexOf('[');
		return bracket < 0 ? state : state.substring(0, bracket);
	}

	private static Map<String, String> properties(String state) {
		Map<String, String> out = new TreeMap<>();
		int bracket = state.indexOf('[');
		if (bracket >= 0) {
			for (String p : state.substring(bracket + 1, state.length() - 1).split(",")) {
				out.put(p.substring(0, p.indexOf('=')), p.substring(p.indexOf('=') + 1));
			}
		}
		return out;
	}

	/** Saved data as text by name: every entry of the older version must be there with the same contents. */
	private static void strings(JsonObject before, JsonObject after, Part part, Set<String> moving, String where) {
		for (Map.Entry<String, JsonElement> e : before.entrySet()) {
			part.compared++;
			String name = where == null ? e.getKey() : where + " " + e.getKey();
			JsonElement other = after.get(e.getKey());
			if (other == null) {
				part.differ(name + " is missing, was " + cut(e.getValue().getAsString()));
			} else if (!other.equals(e.getValue())) {
				tags(name, wrap(e.getValue().getAsString()), wrap(other.getAsString()), part, moving, false);
			}
		}
		for (String key : after.keySet()) {
			if (!before.has(key)) {
				part.note("new: " + (where == null ? key : where + " " + key) + " " + cut(after.get(key).getAsString()));
			}
		}
	}

	private static void tags(String name, CompoundTag before, CompoundTag after, Part part, Set<String> moving, boolean itemsApart) {
		for (String key : before.keySet()) {
			if (itemsApart && (key.equals("Pos") || key.equals("UUID"))) {
				continue;
			}
			List<String> changed = new ArrayList<>();
			List<String> added = new ArrayList<>();
			tag(key, before.get(key), after.get(key), changed, added);
			changed.forEach(line -> {
				if (moving.contains(key)) {
					part.note(name + ": " + line);
				} else {
					part.differ(name + ": " + line);
				}
			});
			added.forEach(line -> part.note(name + ": " + line));
		}
		for (String key : after.keySet()) {
			if (!before.contains(key)) {
				part.note(name + ": new field " + key + " = " + cut(String.valueOf(after.get(key))));
			}
		}
	}

	private static void tag(String path, Tag before, Tag after, List<String> changed, List<String> added) {
		if (after == null) {
			changed.add(path + " is missing, was " + cut(String.valueOf(before)));
		} else if (before instanceof CompoundTag a && after instanceof CompoundTag b) {
			for (String key : a.keySet()) {
				tag(path + "." + key, a.get(key), b.get(key), changed, added);
			}
			for (String key : b.keySet()) {
				if (!a.contains(key)) {
					added.add("new field " + path + "." + key + " = " + cut(String.valueOf(b.get(key))));
				}
			}
		} else if (before instanceof ListTag a && after instanceof ListTag b && a.size() == b.size()) {
			for (int i = 0; i < a.size(); i++) {
				tag(path + "[" + i + "]", a.get(i), b.get(i), changed, added);
			}
		} else if (!before.equals(after)) {
			changed.add(path + ": " + cut(before.toString()) + " -> " + cut(after.toString()));
		}
	}

	/** Every item stack in the saved data (containers, boats with chests, the player), by place and slot. */
	private static void items(String where, CompoundTag before, CompoundTag after, Part part) {
		for (String list : List.of("Items", "Inventory", "EnderItems")) {
			Map<Integer, Tag> now = new TreeMap<>();
			if (after != null) {
				after.getListOrEmpty(list).forEach(t -> now.put(slot(t), t));
			}
			for (Tag t : before.getListOrEmpty(list)) {
				part.compared++;
				Tag other = now.get(slot(t));
				if (!t.equals(other)) {
					part.differ(where + " slot " + slot(t) + ": " + cut(t.toString()) + " -> " + (other == null ? "missing" : cut(other.toString())));
				}
			}
		}
	}

	private static int slot(Tag stack) {
		return stack instanceof CompoundTag c ? c.getByteOr("Slot", (byte) 0) & 255 : 0;
	}

	private static void json(String path, JsonElement before, JsonElement after, Part part) {
		if (before instanceof JsonObject a && after instanceof JsonObject b) {
			for (Map.Entry<String, JsonElement> e : a.entrySet()) {
				json(path.isEmpty() ? e.getKey() : path + "." + e.getKey(), e.getValue(), b.get(e.getKey()), part);
			}
			for (String key : b.keySet()) {
				if (!a.has(key)) {
					part.note("new: " + (path.isEmpty() ? key : path + "." + key) + " = " + cut(b.get(key).toString()));
				}
			}
			return;
		}
		part.compared++;
		String line = path + ": " + cut(String.valueOf(before)) + " -> " + (after == null ? "missing" : cut(after.toString()));
		if (RUNNING.contains(path)) {
			return;
		}
		if (after == null || !text(before).equals(text(after))) {
			part.differ(line);
		}
	}

	private static String text(JsonElement e) {
		return e.isJsonPrimitive() ? e.getAsString() : e.toString();
	}

	private static CompoundTag parse(String text) {
		try {
			return TagParser.parseCompoundFully(text);
		} catch (CommandSyntaxException e) {
			throw new IllegalStateException("Broken saved data: " + cut(text), e);
		}
	}

	/** Attachments may be a single number or a list, which the parser takes only inside a compound. */
	private static CompoundTag wrap(String text) {
		return parse(text.startsWith("{") ? text : "{value:" + text + "}");
	}

	private static String cut(String text) {
		return text.length() <= 160 ? text : text.substring(0, 160) + "… (" + text.length() + " characters)";
	}

	/** The number of things of the mod the manifest holds, for the report. */
	static String contents(JsonObject manifest) {
		java.util.Set<String> blocks = new java.util.TreeSet<>();
		java.util.Set<String> states = new java.util.TreeSet<>();
		java.util.Set<String> biomes = new java.util.TreeSet<>();
		java.util.Set<String> items = new java.util.TreeSet<>();
		int sections = 0;
		int stacks = 0;
		int blockEntities = 0;
		String mod = PolishForests.MOD_ID + ":";
		Function<Tag, String> item = t -> t instanceof CompoundTag c ? c.getStringOr("id", "") : "";
		for (JsonElement c : manifest.getAsJsonArray("chunks")) {
			for (JsonElement s : c.getAsJsonObject().getAsJsonArray("sections")) {
				sections++;
				for (JsonElement p : s.getAsJsonObject().getAsJsonObject("blocks").getAsJsonArray("palette")) {
					if (p.getAsString().startsWith(mod)) {
						states.add(p.getAsString());
						blocks.add(id(p.getAsString()));
					}
				}
				s.getAsJsonObject().getAsJsonObject("biomes").getAsJsonArray("palette").forEach(b -> biomes.add(b.getAsString()));
			}
			for (Map.Entry<String, JsonElement> e : c.getAsJsonObject().getAsJsonObject("block_entities").entrySet()) {
				blockEntities++;
				for (Tag t : parse(e.getValue().getAsString()).getListOrEmpty("Items")) {
					stacks++;
					items.add(item.apply(t));
				}
			}
		}
		items.removeIf(i -> !i.startsWith(mod));
		java.util.Map<String, Integer> types = new TreeMap<>();
		manifest.getAsJsonArray("entities").forEach(e -> types.merge(e.getAsJsonObject().get("type").getAsString(), 1, Integer::sum));
		return String.format(Locale.ROOT, "%d chunks, %d sections; blocks of the mod: %d kinds in %d states; biomes %s; %d block entities "
				+ "with %d item stacks (%d items of the mod); %d entities of %d types", manifest.getAsJsonArray("chunks").size(), sections,
				blocks.size(), states.size(), biomes, blockEntities, stacks, items.size(), manifest.getAsJsonArray("entities").size(), types.size());
	}
}
