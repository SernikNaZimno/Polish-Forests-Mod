package pl.polishforests.gametest;

import com.google.gson.JsonArray;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import java.io.IOException;
import java.io.RandomAccessFile;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Collections;
import java.util.HashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Set;
import java.util.TreeMap;
import java.util.TreeSet;
import java.util.concurrent.atomic.LongAdder;
import java.util.regex.Matcher;
import java.util.regex.Pattern;
import java.util.stream.Collectors;
import java.util.stream.Stream;
import net.fabricmc.fabric.api.client.gametest.v1.FabricClientGameTest;
import net.fabricmc.fabric.api.client.gametest.v1.context.ClientGameTestContext;
import net.fabricmc.fabric.api.client.gametest.v1.context.TestSingleplayerContext;
import net.fabricmc.loader.api.FabricLoader;
import net.minecraft.client.gui.screens.worldselection.WorldCreationUiState;
import net.minecraft.commands.CommandSource;
import net.minecraft.core.BlockPos;
import net.minecraft.core.QuartPos;
import net.minecraft.core.Registry;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.core.registries.Registries;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.nbt.NbtAccounter;
import net.minecraft.nbt.NbtIo;
import net.minecraft.nbt.Tag;
import net.minecraft.network.chat.Component;
import net.minecraft.network.chat.contents.TranslatableContents;
import net.minecraft.resources.Identifier;
import net.minecraft.resources.ResourceKey;
import net.minecraft.server.MinecraftServer;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.tags.BlockTags;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.level.ChunkPos;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.chunk.ChunkAccess;
import net.minecraft.world.level.chunk.LevelChunk;
import net.minecraft.world.level.chunk.LevelChunkSection;
import net.minecraft.world.level.chunk.status.ChunkStatus;
import net.minecraft.world.level.chunk.storage.RegionFileStorage;
import net.minecraft.world.level.chunk.storage.RegionStorageInfo;
import net.minecraft.world.level.dimension.DimensionType;
import net.minecraft.world.level.levelgen.Heightmap;
import net.minecraft.world.level.levelgen.presets.WorldPreset;
import net.minecraft.world.phys.Vec3;
import org.jspecify.annotations.Nullable;
import pl.polishforests.PolishForests;
import pl.polishforests.client.screen.PolandPresetEditor;
import pl.polishforests.season.SubSeason;
import pl.polishforests.worldgen.chunk.ChunkHabitats;
import pl.polishforests.worldgen.chunk.PolandChunkGenerator;
import pl.polishforests.worldgen.feature.ModFeatures;
import pl.polishforests.worldgen.vanilla.VanillaForestsBiomeSource;

/**
 * R-13 (docs/07-wersja-1-1.md §2.3, batch RC2 of 1.1): a world made with an older version opens in this one and loses
 * nothing, {@code -Pgametest=old_world} (only by name), in two stages.
 *
 * <p>{@code -PoldWorldMake=<folder>} makes the worlds with the code it runs on. For the older version use its checkout with
 * the init script {@code tools/dev/old_world.init.gradle} of this one, which adds this test to it. Three worlds
 * ({@link #WORLDS}): "Poland" in the gameplay scale and the present-day mode, "Poland" 1:1 in the natural mode and "Default +
 * Polish Forests". Everything that changes a world with time is off; in the forest found by {@code /polishforests find
 * biome} stands the board of {@link OldWorldBoard} (every block, item and entity type of the mod). The folder gets the save
 * and its {@link OldWorldManifest} per world; a finished world already there is kept.
 *
 * <p>{@code -PoldWorldOpen=<folder>} opens a copy of each world as the button of the world list does and writes down
 * every screen on the way ({@link OldWorldScreens}). Then it checks:
 * <ol>
 * <li>every registry entry the old world knew is still there;</li>
 * <li>no block, biome cell, item, entity, chunk attachment, player field or setting is missing or different
 * ({@link OldWorldDiff}; a new block property with its default value, a new game rule and new fields are only reported);</li>
 * <li>{@code /polishforests here} and {@code /polishforests find biome} answer;</li>
 * <li>chunks beside the old ones (saved half-generated and not at all) and far from them generate;</li>
 * <li>an old "Default + Polish Forests" keeps the soils of the mod off (a missing field means the older behavior);</li>
 * <li>the log has no error of the mod and no message about lost or unknown data;</li>
 * <li>after saving, a second opening shows the same world with the same screens or fewer.</li>
 * </ol>
 * The first opening presses "create backup and load", the second one "I know what I'm doing", so both buttons are tried.
 * Report {@code build/old_world/report.txt} with what each opened world holds next to it; any loss fails the run.
 *
 * <p>The older version changes a few values of its own world too. To tell them apart, let it open the worlds first (the same
 * property with the init script: the baseline run, in which such changes do not fail) and give the folder of that report
 * here: {@code -PoldWorldBase=<folder>}. The first line of a report names the code that opened the worlds.
 *
 * <p>A finished pack ({@code runClientGameTestPack}) opens only worlds made in a finished pack of the older version. The
 * development environment leaves marks in a save that no player has: its own data pack of Fabric's test library, and an example
 * entity of SmartBrainLib. In a finished pack both count as lost, and the game asks about them ("Missing content detected!").
 */
public final class OldWorldClientGameTest implements FabricClientGameTest {
	private static final String SEED = "20261104";
	/** Small, so that the save has few chunks and the new ones begin near. */
	private static final int RENDER_DISTANCE = 8;
	private static final long FIND_WAIT_NANOS = 150_000_000_000L;
	private static final int AREA_WAIT_TICKS = 12_000;
	/** How long an opened world runs before the comparison (ticks), so that what the newer version does to it shows. */
	private static final int RUN_TICKS = 100;
	private static final Pattern COORDINATES = Pattern.compile("\\[(-?\\d+), (-?\\d+), (-?\\d+)\\]");
	private static final Pattern REGION = Pattern.compile("r\\.(-?\\d+)\\.(-?\\d+)\\.mca");

	/** The code that runs the test ({@code git describe}); the version number of the mod changes only at a release. */
	private static final String CODE = System.getProperty("polishforests.oldWorld.code", "unknown");
	/** Set by the init script: this is the older version itself, its run is the baseline. */
	private static final boolean OLDER_VERSION = Boolean.getBoolean("polishforests.oldWorld.olderVersion");

	/** A world: its folder, the world type, the present-day mode and the forest the board stands in. */
	private record World(String id, String preset, boolean presentDay, String forest) {
	}

	private static final List<World> WORLDS = List.of(new World("poland_gameplay_present_day", "poland_gameplay", true, "fresh_pine_forest"),
			new World("poland_realistic_natural", "poland", false, "oak_hornbeam_forest"),
			new World("default_polish_forests", "default_polish_forests", false, "oak_hornbeam_forest"));

	@Override
	public void runTest(ClientGameTestContext context) {
		if (!"old_world".equals(System.getProperty("polishforests.gametest", "all"))) {
			return;
		}
		String make = System.getProperty("polishforests.oldWorldMake", "");
		String open = System.getProperty("polishforests.oldWorldOpen", "");
		String base = System.getProperty("polishforests.oldWorldBase", "");
		if (make.isBlank() == open.isBlank()) {
			throw new AssertionError("old_world needs -PoldWorldMake=<folder> or -PoldWorldOpen=<folder>, one of the two");
		}
		boolean sync = context.computeOnClient(mc -> mc.options.syncWrites);
		context.runOnClient(mc -> {
			mc.options.renderDistance().set(RENDER_DISTANCE);
			mc.options.syncWrites = false;
		});
		try {
			if (open.isBlank()) {
				make(context, Path.of(make));
			} else {
				open(context, Path.of(open), base.isBlank() ? null : Path.of(base),
						Path.of(System.getProperty("polishforests.oldWorld.out", "build/old_world")));
			}
		} finally {
			context.runOnClient(mc -> mc.options.syncWrites = sync);
		}
	}

	private static boolean selected(String id) {
		String sites = System.getProperty("polishforests.sites", "");
		return sites.isBlank() || Arrays.asList(sites.split(",")).contains(id);
	}

	private static String version() {
		return FabricLoader.getInstance().getModContainer(PolishForests.MOD_ID).orElseThrow().getMetadata().getVersion().getFriendlyString();
	}

	/**
	 * The code that runs: the version number, the commit and how many blocks and items of the mod it has. In a finished pack the
	 * mod is a jar, and only the tests are of that commit.
	 */
	private static String code() {
		return "polishforests " + version() + (FabricLoader.getInstance().isDevelopmentEnvironment() ? ", code " : " (its jar, tests of ")
				+ CODE + (FabricLoader.getInstance().isDevelopmentEnvironment() ? "" : ")") + " with " + ofTheMod(BuiltInRegistries.BLOCK)
				+ " blocks and " + ofTheMod(BuiltInRegistries.ITEM) + " items of the mod";
	}

	private static long ofTheMod(Registry<?> registry) {
		return registry.keySet().stream().filter(id -> id.getNamespace().equals(PolishForests.MOD_ID)).count();
	}

	// Stage 1: making the worlds

	private static void make(ClientGameTestContext context, Path folder) {
		for (World w : WORLDS) {
			if (!selected(w.id)) {
				continue;
			}
			Path target = folder.resolve(w.id);
			if (Files.exists(target.resolve("manifest.json.gz"))) {
				PolishForests.LOG.info("[old_world] {} is there already, kept", target);
				continue;
			}
			long start = System.nanoTime();
			Path save;
			JsonObject manifest;
			try (TestSingleplayerContext sp = context.worldBuilder().adjustSettings(ui -> select(ui, w)).create()) {
				save = sp.getWorldSave().getSaveDirectory();
				manifest = fill(context, sp, w);
			}
			// Without a manifest, which is written last, a save there is the rest of an interrupted run.
			delete(target.resolve("save"));
			copy(save, target.resolve("save"));
			manifest.addProperty("save_digest", OldWorldManifest.digest(target.resolve("save")));
			OldWorldManifest.write(target.resolve("manifest.json.gz"), manifest);
			PolishForests.LOG.info("[old_world] made {} with {} in {} s: {}", target, code(), (System.nanoTime() - start) / 1_000_000_000L,
					OldWorldDiff.contents(manifest));
		}
	}

	private static void select(WorldCreationUiState ui, World w) {
		ResourceKey<WorldPreset> preset = ResourceKey.create(Registries.WORLD_PRESET, PolishForests.id(w.preset));
		ui.setName(w.id);
		ui.setSeed(SEED);
		ui.setAllowCommands(true);
		ui.setGenerateStructures(true);
		ui.setWorldType(ui.getNormalPresetList().stream().filter(e -> e.preset() != null && e.preset().is(preset)).findFirst()
				.orElseThrow(() -> new AssertionError("Missing world type " + preset.identifier())));
		if (w.presentDay) {
			if (!(ui.getSettings().selectedDimensions().overworld() instanceof PolandChunkGenerator gen)) {
				throw new AssertionError("The preset " + preset.identifier() + " has no Poland generator");
			}
			// What the button "Done" of the mod's customize screen does.
			ui.updateDimensions(PolandPresetEditor.apply(gen.settings().withAgriculture(true)));
		}
	}

	/** Stops what changes with time, goes to the forest, builds the board and writes down everything once the area is calm. */
	private static JsonObject fill(ClientGameTestContext context, TestSingleplayerContext sp, World w) {
		for (String rule : List.of("advance_time false", "advance_weather false", "random_tick_speed 0", "spawn_mobs false",
				"mob_griefing false", "fire_spread_radius_around_player 0", "polishforests:boar_rooting false",
				"polishforests:forest_ambience false")) {
			sp.getServer().runCommand("gamerule " + rule);
		}
		sp.getServer().runCommand("weather clear");
		sp.getServer().runCommand("gamemode spectator @a");
		sp.getServer().runCommand("xp set @a 7 levels");
		// Not the date a new world starts with, so that a lost date shows.
		SeasonDates.set(sp, SubSeason.MID_SUMMER, 3, "old_world");
		BlockPos spawn = sp.getServer().computeOnServer(s -> s.getPlayerList().getPlayers().getFirst().blockPosition());
		String find = "polishforests find biome " + w.forest;
		List<Component> found = search(context, sp, spawn, find);
		Matcher at = COORDINATES.matcher(found.isEmpty() ? "" : found.getLast().getString());
		if (!at.find()) {
			throw new AssertionError("/" + find + " found nothing: " + found);
		}
		BlockPos place = new BlockPos(Integer.parseInt(at.group(1)), Integer.parseInt(at.group(2)), Integer.parseInt(at.group(3)));
		ChunkPos center = ChunkPos.containing(place);
		teleport(sp, center, place.getY() + 60);
		waitForArea(context, sp, center);
		calm(context, sp, center, "before the board");
		OldWorldBoard board = sp.getServer().computeOnServer(s -> OldWorldBoard.build(s.overworld(), center));
		PolishForests.LOG.info("[old_world] {}: {} in the {} around {}", w.id, board, w.forest, center);
		teleport(sp, center, board.viewY());
		sp.getServer().runOnServer(s -> {
			List<Item> items = BuiltInRegistries.ITEM.stream().filter(i -> BuiltInRegistries.ITEM.getKey(i).getNamespace().equals(PolishForests.MOD_ID)).toList();
			ServerPlayer player = s.getPlayerList().getPlayers().getFirst();
			for (int slot = 0; slot < 36; slot++) {
				player.getInventory().setItem(slot, new ItemStack(items.get(slot * 7 % items.size())));
			}
			player.getInventory().setSelectedSlot(4);
		});
		waitForArea(context, sp, center);
		String restless = calm(context, sp, center, "with the board");
		List<String> changed = sp.getServer().computeOnServer(s -> board.changed(s.overworld()));
		if (!changed.isEmpty()) {
			throw new AssertionError(changed.size() + " blocks of the board changed by themselves, first: " + changed.getFirst());
		}
		JsonObject manifest = sp.getServer().computeOnServer(s -> {
			s.tickRateManager().setFrozen(true);
			return OldWorldManifest.capture(s, center);
		});
		manifest.addProperty("made_with", version());
		manifest.addProperty("made_code", CODE);
		manifest.addProperty("made_in_pack", !FabricLoader.getInstance().isDevelopmentEnvironment());
		manifest.addProperty("saved_calm", restless.isEmpty() ? "yes" : "no, " + restless);
		manifest.addProperty("forest", w.forest);
		manifest.addProperty("place", place.getX() + " " + place.getY() + " " + place.getZ());
		manifest.addProperty("spawn", spawn.getX() + " " + spawn.getY() + " " + spawn.getZ());
		manifest.addProperty("find", text(found));
		manifest.addProperty("here", text(sp.getServer().computeOnServer(s -> messages(s, place, "polishforests here"))));
		return manifest;
	}

	private static void teleport(TestSingleplayerContext sp, ChunkPos center, int y) {
		sp.getServer().runCommand("tp @a " + (center.getMinBlockX() + 8) + " " + y + " " + (center.getMinBlockZ() + 8) + " 0 90");
	}

	/** Waits until the area and the chunks around it tick and their entities are there. */
	private static void waitForArea(ClientGameTestContext context, TestSingleplayerContext sp, ChunkPos center) {
		int r = OldWorldManifest.RADIUS + 1;
		sp.getServer().waitFor(s -> {
			ServerLevel level = s.overworld();
			for (int x = center.x() - r; x <= center.x() + r; x++) {
				for (int z = center.z() - r; z <= center.z() + r; z++) {
					long key = ChunkPos.pack(x, z);
					if (level.getChunkSource().getChunkNow(x, z) == null || !level.getChunkSource().isPositionTicking(key)
							|| !level.areEntitiesLoaded(key)) {
						return false;
					}
				}
			}
			return true;
		}, AREA_WAIT_TICKS);
		context.waitTicks(20);
	}

	/**
	 * Waits until the blocks of the area stay the same for three seconds and nothing is scheduled there. An area that is still
	 * restless before the board stands does no harm (the wait with the board decides what the save and its manifest hold).
	 *
	 * @return empty when the area is calm, otherwise what is still going on there
	 */
	private static String calm(ClientGameTestContext context, TestSingleplayerContext sp, ChunkPos center, String when) {
		String last = "";
		Map<String, Integer> waiting = Map.of();
		int same = 0;
		int changes = 0;
		for (int round = 0; round < 120 && same < 3; round++) {
			context.waitTicks(20);
			String now = sp.getServer().computeOnServer(s -> OldWorldManifest.blockHash(s.overworld(), center));
			waiting = sp.getServer().computeOnServer(s -> scheduled(s.overworld(), center));
			changes += now.equals(last) ? 0 : 1;
			same = now.equals(last) && waiting.isEmpty() ? same + 1 : 0;
			last = now;
		}
		if (same >= 3) {
			return "";
		}
		// The first round always counts as a change.
		String restless = "blocks changed in " + (changes - 1) + " of 120 seconds, still scheduled: " + waiting;
		PolishForests.LOG.warn("[old_world] {}: the area around {} is not calm after two minutes ({})", when, center, restless);
		return restless;
	}

	/** The scheduled ticks of the area by block or fluid. */
	private static Map<String, Integer> scheduled(ServerLevel level, ChunkPos center) {
		Map<String, Integer> out = new TreeMap<>();
		for (int x = center.x() - OldWorldManifest.RADIUS; x <= center.x() + OldWorldManifest.RADIUS; x++) {
			for (int z = center.z() - OldWorldManifest.RADIUS; z <= center.z() + OldWorldManifest.RADIUS; z++) {
				var ticks = level.getChunk(x, z).getTicksForSerialization(level.getGameTime());
				ticks.blocks().forEach(t -> out.merge("block " + BuiltInRegistries.BLOCK.getKey(t.type()), 1, Integer::sum));
				ticks.fluids().forEach(t -> out.merge("fluid " + BuiltInRegistries.FLUID.getKey(t.type()), 1, Integer::sum));
			}
		}
		return out;
	}

	// Stage 2: opening them

	private static void open(ClientGameTestContext context, Path folder, Path base, Path out) {
		OldWorldScreens.register();
		List<Path> worlds;
		try (Stream<Path> list = Files.list(folder)) {
			worlds = list.filter(p -> Files.isRegularFile(p.resolve("manifest.json.gz")) && selected(p.getFileName().toString())).sorted().toList();
		} catch (IOException e) {
			throw new AssertionError("cannot read " + folder, e);
		}
		if (worlds.isEmpty()) {
			throw new AssertionError("No world made by -PoldWorldMake in " + folder);
		}
		StringBuilder report = new StringBuilder();
		report.append("old worlds of ").append(folder).append(", opened by ").append(code()).append('\n');
		report.append(OLDER_VERSION ? "this is the older version itself (the baseline): the values it changes in its own world do not fail"
				: base != null ? "baseline, the same worlds opened by the older version itself: " + base
				: "no baseline (-PoldWorldBase): a value the older version changes in its own world too counts as a loss").append('\n');
		List<String> failures = new ArrayList<>();
		for (Path w : worlds) {
			String id = w.getFileName().toString();
			List<String> own = new ArrayList<>();
			report.append("\n== ").append(id).append(" ==\n");
			boolean broken = false;
			try {
				openWorld(context, w, base, out, report, own);
			} catch (AssertionError | RuntimeException e) {
				PolishForests.LOG.error("[old_world] {} stopped", id, e);
				own.add("stopped: " + e);
				broken = context.computeOnClient(mc -> mc.level != null || mc.getSingleplayerServer() != null);
			}
			report.append(own.isEmpty() ? "PASS " : "FAIL ").append(id).append('\n');
			own.forEach(f -> report.append("  FAILURE ").append(f).append('\n'));
			own.forEach(f -> failures.add(id + ": " + f));
			write(out.resolve("report.txt"), report + "\n(the run goes on)\n");
			if (broken) {
				report.append("the game is still in this world, the rest was not tried\n");
				break;
			}
		}
		report.append(failures.isEmpty() ? "\nPASS\n" : "\nFAIL\n");
		write(out.resolve("report.txt"), report.toString());
		PolishForests.LOG.info("[old_world] report {}\n{}", out.resolve("report.txt"), report);
		if (!failures.isEmpty()) {
			throw new AssertionError("old_world: " + failures.size() + " failures, first: " + failures.getFirst());
		}
	}

	private static void openWorld(ClientGameTestContext context, Path from, Path base, Path out, StringBuilder report, List<String> failures) {
		String id = from.getFileName().toString();
		JsonObject old = OldWorldManifest.read(from.resolve("manifest.json.gz"));
		if (!FabricLoader.getInstance().isDevelopmentEnvironment() && !(old.has("made_in_pack") && old.get("made_in_pack").getAsBoolean())) {
			throw new AssertionError("made in the development environment, so it holds what no world of a player has: a finished pack needs "
					+ "worlds of a finished pack (docs/mapa-testow.md, point 12i)");
		}
		String digest = OldWorldManifest.digest(from.resolve("save"));
		if (!digest.equals(old.get("save_digest").getAsString())) {
			throw new AssertionError("The save of " + from + " is not the one the manifest was written for");
		}
		for (int i = 1; base != null && i <= 3; i++) {
			if (!Files.isRegularFile(base.resolve(id + "_" + i + ".json.gz"))) {
				throw new AssertionError("The baseline " + base + " has no " + id + "_" + i + ".json.gz");
			}
		}
		Path save = context.computeOnClient(mc -> mc.getLevelSource().getBaseDir().resolve(id));
		delete(save);
		copy(from.resolve("save"), save);
		Map<Long, String> saved = statuses(save);
		Map<String, Integer> kinds = new TreeMap<>();
		saved.values().forEach(s -> kinds.merge(s, 1, Integer::sum));
		report.append("made with ").append(old.get("made_with").getAsString());
		if (old.has("made_code")) {
			report.append(" (code ").append(old.get("made_code").getAsString()).append("), calm when it was saved: ").append(old.get("saved_calm").getAsString());
		}
		report.append("; ").append(OldWorldDiff.contents(old)).append("; chunks in the save by status ").append(kinds).append('\n');
		mods(old, report);
		OldWorldScreens.listEntry(context, id).forEach(l -> report.append(l).append('\n'));
		ChunkPos center = new ChunkPos(old.get("chunk_x").getAsInt(), old.get("chunk_z").getAsInt());
		long log = logSize();
		// The game folder of a finished pack keeps the backups of earlier runs.
		List<String> backups = backups(context, id);

		report.append("first opening (button \"create backup and load\" if asked)\n");
		OldWorldScreens.Opened first = OldWorldScreens.open(context, id, true);
		first.lines().forEach(l -> report.append("  ").append(l).append('\n'));
		try (TestSingleplayerContext sp = first.world()) {
			registryEntries(from.resolve("save"), sp, report, failures);
			waitForArea(context, sp, center);
			compare(context, sp, center, old, base, out, id + "_1.json.gz", "first opening", report, failures);
			commands(context, sp, old, report, failures);
			String border = sp.getServer().computeOnServer(s -> border(s.overworld(), saved, failures));
			report.append(border);
			long profiles = soilProfiles();
			String chunks = sp.getServer().computeOnServer(s -> newChunks(s.overworld(), center, saved, failures));
			report.append("  ").append(chunks).append('\n');
			soils(sp, old, profiles, report, failures);
			compare(context, sp, center, old, base, out, id + "_2.json.gz", "after new chunks", report, failures);
		}
		List<String> made = backups(context, id);
		made.removeAll(backups);
		report.append("  backups made: ").append(made).append('\n');
		if (first.choices().isEmpty() != made.isEmpty()) {
			failures.add("asked for a backup: " + !first.choices().isEmpty() + ", but backups made: " + made);
		}

		report.append("second opening (button \"I know what I'm doing\" if asked)\n");
		OldWorldScreens.Opened second = OldWorldScreens.open(context, id, false);
		second.lines().forEach(l -> report.append("  ").append(l).append('\n'));
		try (TestSingleplayerContext sp = second.world()) {
			waitForArea(context, sp, center);
			compare(context, sp, center, old, base, out, id + "_3.json.gz", "second opening", report, failures);
			soils(sp, old, soilProfiles(), report, failures);
		}
		if (!first.choices().containsAll(second.choices())) {
			failures.add("the second opening asks something the first one did not: " + second.choices());
		}
		context.waitTicks(20);
		checkLog(log, report, failures);
		if (!digest.equals(OldWorldManifest.digest(from.resolve("save")))) {
			failures.add("the original save changed during the test");
		}
	}

	/** Lets the world run for a while, stops it and compares it with the manifest of the older version. */
	private static void compare(ClientGameTestContext context, TestSingleplayerContext sp, ChunkPos center, JsonObject old, Path base, Path out,
			String file, String when, StringBuilder report, List<String> failures) {
		sp.getServer().runOnServer(s -> s.tickRateManager().setFrozen(false));
		context.waitTicks(RUN_TICKS);
		JsonObject now = sp.getServer().computeOnServer(s -> {
			s.tickRateManager().setFrozen(true);
			return OldWorldManifest.capture(s, center);
		});
		OldWorldManifest.write(out.resolve(file), now);
		OldWorldDiff.Result result = OldWorldDiff.compare(old, now, OLDER_VERSION ? now : base == null ? null : OldWorldManifest.read(base.resolve(file)));
		report.append("  comparison, ").append(when).append(":\n").append(result.text("    "));
		failures.addAll(result.failures(when));
		sp.getServer().runOnServer(s -> s.tickRateManager().setFrozen(false));
	}

	/**
	 * The entries of the registries the old world knew. Fabric keeps their list in the save; when one is gone, it asks "Missing
	 * content detected!" on the way into the world, but that screen does not name them.
	 */
	private static void registryEntries(Path save, TestSingleplayerContext sp, StringBuilder report, List<String> failures) {
		CompoundTag known;
		try {
			known = NbtIo.readCompressed(save.resolve("data").resolve("fabric").resolve("registry_entries.dat"), NbtAccounter.unlimitedHeap())
					.getCompoundOrEmpty("registries");
		} catch (IOException e) {
			throw new AssertionError("cannot read the registry entries of " + save, e);
		}
		List<String> all = new ArrayList<>();
		List<String> missing = sp.getServer().computeOnServer(s -> {
			List<String> gone = new ArrayList<>();
			for (String name : known.keySet()) {
				Registry<?> registry = s.registryAccess().lookup(ResourceKey.<Object>createRegistryKey(Identifier.parse(name))).orElse(null);
				for (Tag entry : known.getListOrEmpty(name)) {
					String id = entry.asString().orElseThrow();
					all.add(id);
					if (registry == null || !registry.containsKey(Identifier.parse(id))) {
						gone.add(name + " " + id);
					}
				}
			}
			return gone;
		});
		report.append("  registry entries of the old world: ").append(all.size()).append(", of the mod ")
				.append(all.stream().filter(id -> id.startsWith(PolishForests.MOD_ID + ":")).count()).append(", missing now: ")
				.append(missing.isEmpty() ? "none" : missing).append('\n');
		if (all.isEmpty() || !missing.isEmpty()) {
			failures.add("registry entries of the old world: " + all.size() + ", missing now: " + missing);
		}
	}

	private static void mods(JsonObject old, StringBuilder report) {
		JsonObject before = old.getAsJsonObject("mods");
		List<String> now = new ArrayList<>();
		FabricLoader.getInstance().getAllMods().stream().filter(m -> m.getContainingMod().isEmpty()).forEach(m -> {
			String version = m.getMetadata().getVersion().getFriendlyString();
			JsonElement was = before.remove(m.getMetadata().getId());
			if (was == null || !was.getAsString().equals(version)) {
				now.add(m.getMetadata().getId() + " " + (was == null ? "(new)" : was.getAsString()) + " -> " + version);
			}
		});
		report.append(FabricLoader.getInstance().getAllMods().stream().filter(m -> m.getContainingMod().isEmpty()).count())
				.append(" mods; other versions than in the old world: ").append(now);
		if (!before.isEmpty()) {
			report.append("; missing now: ").append(before.keySet());
		}
		report.append('\n');
	}

	/** {@code here} in the old forest and {@code find biome} from the old spawn, next to the answers of the older version. */
	private static void commands(ClientGameTestContext context, TestSingleplayerContext sp, JsonObject old, StringBuilder report, List<String> failures) {
		BlockPos place = position(old.get("place").getAsString());
		List<Component> here = sp.getServer().computeOnServer(s -> messages(s, place, "polishforests here"));
		answer("polishforests here", text(here), old.get("here").getAsString(), report);
		if (here.isEmpty() || !key(here.getFirst()).startsWith("polishforests.command.") || key(here.getFirst()).contains("not_poland")) {
			failures.add("/polishforests here does not answer: " + text(here));
		}
		String find = "polishforests find biome " + old.get("forest").getAsString();
		List<Component> found = search(context, sp, position(old.get("spawn").getAsString()), find);
		answer(find, text(found), old.get("find").getAsString(), report);
		if (found.isEmpty() || !key(found.getLast()).startsWith("polishforests.command.found")) {
			failures.add("/" + find + " does not find it: " + text(found));
		}
	}

	/** Another answer than in the older version is no loss (a newer version may know more forests and trees), so only reported. */
	private static void answer(String command, String now, String older, StringBuilder report) {
		report.append("  /").append(command).append(": ").append(now).append('\n');
		report.append(now.equals(older) ? "    the older version answered the same" : "    OTHER ANSWER than the older version: " + older).append('\n');
	}

	private static BlockPos position(String text) {
		String[] p = text.split(" ");
		return new BlockPos(Integer.parseInt(p[0]), Integer.parseInt(p[1]), Integer.parseInt(p[2]));
	}

	private static String key(Component text) {
		return text.getContents() instanceof TranslatableContents t ? t.getKey() : "";
	}

	private static String text(List<Component> messages) {
		return messages.isEmpty() ? "no message" : String.join(" | ", messages.stream().map(Component::getString).toList());
	}

	/** The answer of a search, which comes later from another thread. */
	private static List<Component> search(ClientGameTestContext context, TestSingleplayerContext sp, BlockPos at, String command) {
		List<Component> messages = sp.getServer().computeOnServer(s -> messages(s, at, command));
		long start = System.nanoTime();
		while (messages.size() < 2 && System.nanoTime() - start < FIND_WAIT_NANOS) {
			context.waitTicks(10);
		}
		synchronized (messages) {
			return List.copyOf(messages);
		}
	}

	private static List<Component> messages(MinecraftServer server, BlockPos at, String command) {
		List<Component> messages = Collections.synchronizedList(new ArrayList<>());
		server.getCommands().performPrefixedCommand(server.createCommandSourceStack().withSource(new CommandSource() {
			@Override
			public void sendSystemMessage(Component message) {
				messages.add(message);
			}

			@Override
			public boolean acceptsSuccess() {
				return true;
			}

			@Override
			public boolean acceptsFailure() {
				return true;
			}

			@Override
			public boolean shouldInformAdmins() {
				return false;
			}
		}).withLevel(server.overworld()).withPosition(Vec3.atCenterOf(at)), command);
		return messages;
	}

	/**
	 * Generates two rows of chunks from the old area to six chunks beyond the last saved one (first the saved full ones, then
	 * the half-generated ones, then new ones) and 3 × 3 chunks far away; also the step of the ground between the last saved
	 * and the first new chunk (median over the border columns), which shows a wall between the two versions if there is one.
	 */
	private static String newChunks(ServerLevel level, ChunkPos center, Map<Long, String> saved, List<String> failures) {
		Map<String, Integer> counts = new TreeMap<>();
		int withMod = 0;
		int empty = 0;
		long start = System.nanoTime();
		List<Integer> steps = new ArrayList<>();
		List<Integer> inside = new ArrayList<>();
		for (int z = center.z(); z <= center.z() + 1; z++) {
			int last = center.x();
			for (long key : saved.keySet()) {
				ChunkPos p = ChunkPos.unpack(key);
				last = p.z() == z ? Math.max(last, p.x()) : last;
			}
			for (int x = center.x() + OldWorldManifest.RADIUS + 1; x <= last + 6; x++) {
				String status = saved.getOrDefault(ChunkPos.pack(x, z), "new");
				LevelChunk chunk = level.getChunk(x, z);
				counts.merge(status, 1, Integer::sum);
				withMod += holdsMod(chunk) ? 1 : 0;
				empty += chunk.getHeight(Heightmap.Types.WORLD_SURFACE, 8, 8) <= level.getMinY() ? 1 : 0;
				boolean border = !status.equals("minecraft:full") && "minecraft:full".equals(saved.get(ChunkPos.pack(x - 1, z)));
				for (int i = 0; i < 16; i++) {
					int west = level.getHeight(Heightmap.Types.MOTION_BLOCKING_NO_LEAVES, chunk.getPos().getMinBlockX() - 1, chunk.getPos().getMinBlockZ() + i);
					int east = level.getHeight(Heightmap.Types.MOTION_BLOCKING_NO_LEAVES, chunk.getPos().getMinBlockX(), chunk.getPos().getMinBlockZ() + i);
					(border ? steps : inside).add(Math.abs(west - east));
				}
			}
		}
		int far = 0;
		for (int x = center.x() + 200; x < center.x() + 203; x++) {
			for (int z = center.z(); z < center.z() + 3; z++) {
				LevelChunk chunk = level.getChunk(x, z);
				far++;
				empty += chunk.getHeight(Heightmap.Types.WORLD_SURFACE, 8, 8) <= level.getMinY() ? 1 : 0;
				withMod += holdsMod(chunk) ? 1 : 0;
			}
		}
		if (counts.getOrDefault("new", 0) == 0) {
			failures.add("no new chunk beside the old ones was tried: " + counts);
		}
		if (empty > 0) {
			failures.add(empty + " chunks without ground");
		}
		return String.format(Locale.ROOT, "chunks beside the old area by their status in the save: %s, far away %d; with blocks of the mod %d, without "
				+ "ground %d; step of the surface at the border to chunks this version finished: median %d, largest %d (between the other chunks %d and %d); %.1f s",
				counts, far, withMod, empty, median(steps), steps.stream().mapToInt(i -> i).max().orElse(0), median(inside),
				inside.stream().mapToInt(i -> i).max().orElse(0), (System.nanoTime() - start) / 1e9);
	}

	/** The biomes with trees that no forest of the mod replaces: vanilla's trees in 1.0, those of the mod since 1.1. */
	private static final Set<String> WOODED = Set.of("jungle", "bamboo_jungle", "sparse_jungle", "savanna", "savanna_plateau",
			"windswept_savanna", "wooded_badlands", "mangrove_swamp", "cherry_grove", "pale_garden", "dappled_forest");
	/** The statuses of a saved chunk without terrain: this version makes all of it. */
	private static final Set<String> NO_TERRAIN = Set.of("minecraft:empty", "minecraft:structure_starts",
			"minecraft:structure_references", "minecraft:biomes");
	/** The border is judged from so many chunks of the wooded biomes on, there and beyond it. */
	private static final int BORDER_CHUNKS = 8;
	/** The chunks beyond the border lie at most so many chunks from one of the border. */
	private static final int BEYOND = 2;

	/**
	 * DP-225: the border of the land the older version explored in "Default + Polish Forests". The save holds a ring of chunks
	 * there with their terrain only; this version decorates them once somebody comes near. Where a wooded biome lies there,
	 * trees must grow as in the chunks beyond it that this version makes from the start: the share of the chunks with a tree
	 * is at least half of theirs. (Not every chunk of these biomes holds one: the savannas are open land with lone trees, and
	 * nothing grows on the bare rock of the badlands.)
	 */
	private static String border(ServerLevel level, Map<Long, String> saved, List<String> failures) {
		if (!(level.getChunkSource().getGenerator().getBiomeSource() instanceof VanillaForestsBiomeSource)) {
			return "";
		}
		Map<String, int[]> ring = new TreeMap<>();
		Set<Long> near = new TreeSet<>();
		int waiting = 0;
		for (long key : saved.keySet().stream().sorted().toList()) {
			Waiting w = saved.get(key).equals("minecraft:terrain") ? waiting(level, ChunkPos.unpack(key)) : null;
			if (w == null) {
				continue;
			}
			waiting++;
			if (!w.wooded()) {
				continue;
			}
			decorate(level, w, ring);
			for (int dx = -BEYOND; dx <= BEYOND; dx++) {
				for (int dz = -BEYOND; dz <= BEYOND; dz++) {
					long k = ChunkPos.pack(w.pos().x() + dx, w.pos().z() + dz);
					if (NO_TERRAIN.contains(saved.getOrDefault(k, "minecraft:empty"))) {
						near.add(k);
					}
				}
			}
		}
		Map<String, int[]> beyond = new TreeMap<>();
		for (long key : near) {
			Waiting w = waiting(level, ChunkPos.unpack(key));
			if (w != null && w.wooded()) {
				decorate(level, w, beyond);
			}
		}
		int[] r = sum(ring);
		int[] b = sum(beyond);
		if (r[0] >= BORDER_CHUNKS && b[0] >= BORDER_CHUNKS && 2 * r[1] * b[0] < b[1] * r[0]) {
			failures.add("the border of the old land: only " + r[1] + " of " + r[0] + " chunks of the wooded biomes hold a tree, beyond it "
					+ b[1] + " of " + b[0]);
		}
		return "  border of the old land: " + waiting + " chunks with their terrain only, decorated now; of the wooded biomes "
				+ describe(ring) + "; new chunks of these biomes beyond it " + describe(beyond) + "\n";
	}

	/** A chunk that holds its terrain only, with the biome of its middle. */
	private record Waiting(ChunkPos pos, ChunkHabitats habitats, String biome) {
		private static final int MIDDLE = ChunkHabitats.index(8, 8);

		boolean wooded() {
			return WOODED.contains(biome) && !habitats.hasWater(MIDDLE);
		}
	}

	/** The chunk with its terrain only, or null when it is decorated already. */
	private static @Nullable Waiting waiting(ServerLevel level, ChunkPos pos) {
		ChunkAccess chunk = level.getChunkSource().getChunk(pos.x(), pos.z(), ChunkStatus.TERRAIN, true);
		ChunkHabitats habitats = chunk.getAttached(ModFeatures.CHUNK_HABITATS);
		if (chunk.getPersistedStatus().isOrAfter(ChunkStatus.FEATURES) || habitats == null) {
			return null;
		}
		String biome = chunk.getNoiseBiome(QuartPos.fromBlock(pos.getMinBlockX() + 8),
				QuartPos.fromBlock(habitats.top()[Waiting.MIDDLE]), QuartPos.fromBlock(pos.getMinBlockZ() + 8)).unwrapKey()
				.map(k -> k.identifier().getPath()).orElse("");
		return new Waiting(pos, habitats, biome);
	}

	/** Finishes the chunk and counts it under its biome: {chunks, those with a tree, columns with wood on their ground}. */
	private static void decorate(ServerLevel level, Waiting w, Map<String, int[]> biomes) {
		LevelChunk chunk = level.getChunk(w.pos().x(), w.pos().z());
		int trunks = 0;
		for (int i = 0; i < 256; i++) {
			trunks += chunk.getBlockState(new BlockPos(w.pos().getMinBlockX() + (i >> 4), w.habitats().top()[i] + 1,
					w.pos().getMinBlockZ() + (i & 15))).is(BlockTags.LOGS) ? 1 : 0;
		}
		int[] count = biomes.computeIfAbsent(w.biome(), k -> new int[3]);
		count[0]++;
		count[1] += trunks > 0 ? 1 : 0;
		count[2] += trunks;
	}

	private static int[] sum(Map<String, int[]> biomes) {
		int[] out = new int[3];
		biomes.values().forEach(c -> Arrays.setAll(out, i -> out[i] + c[i]));
		return out;
	}

	private static String describe(Map<String, int[]> biomes) {
		if (biomes.isEmpty()) {
			return "none";
		}
		int[] all = sum(biomes);
		return all[0] + ", with trees " + all[1] + biomes.entrySet().stream().map(e -> e.getKey() + " " + e.getValue()[1] + " of "
				+ e.getValue()[0] + ", columns with wood " + e.getValue()[2]).collect(Collectors.joining("; ", " (", ")"));
	}

	private static int median(List<Integer> values) {
		return values.isEmpty() ? 0 : values.stream().sorted().toList().get(values.size() / 2);
	}

	private static boolean holdsMod(LevelChunk chunk) {
		for (LevelChunkSection section : chunk.getSections()) {
			if (!section.hasOnlyAir() && section.maybeHas(state -> BuiltInRegistries.BLOCK.getKey(state.getBlock()).getNamespace().equals(PolishForests.MOD_ID))) {
				return true;
			}
		}
		return false;
	}

	/** The soil profiles laid so far in "Default + Polish Forests", or -1 in a version without that option (1.0). */
	private static long soilProfiles() {
		try {
			return ((LongAdder) Class.forName("pl.polishforests.worldgen.vanilla.VanillaForestWorld").getField("SOIL_PROFILES").get(null)).sum();
		} catch (ReflectiveOperationException e) {
			return -1;
		}
	}

	/** The option of the soils stays as the old world means it: a world without the field has them off, also in new chunks. */
	private static void soils(TestSingleplayerContext sp, JsonObject old, long before, StringBuilder report, List<String> failures) {
		List<String> was = new ArrayList<>();
		values(old.getAsJsonObject("settings").get("world_gen"), "mod_soils", was);
		if (!old.getAsJsonObject("settings").get("world_gen").toString().contains("polishforests:vanilla_forests")) {
			return;
		}
		JsonObject settings = sp.getServer().computeOnServer(s -> OldWorldManifest.settings(s));
		List<String> now = new ArrayList<>();
		values(settings.get("world_gen"), "mod_soils", now);
		long laid = soilProfiles() - before;
		report.append("  soils of the mod: field in the old world ").append(was.isEmpty() ? "missing" : was).append(", now ")
				.append(now.isEmpty() ? "missing" : now).append(", soil profiles laid in new chunks ").append(laid).append('\n');
		String expected = was.isEmpty() ? "false" : was.getFirst();
		if (now.stream().anyMatch(v -> !v.equals(expected)) || expected.equals("false") && laid > 0) {
			failures.add("the soils of the mod changed: field " + was + " -> " + now + ", profiles laid " + laid);
		}
	}

	private static void values(JsonElement json, String key, List<String> out) {
		if (json instanceof JsonObject o) {
			o.entrySet().forEach(e -> {
				if (e.getKey().equals(key)) {
					out.add(e.getValue().getAsString());
				}
				values(e.getValue(), key, out);
			});
		} else if (json instanceof JsonArray a) {
			a.forEach(e -> values(e, key, out));
		}
	}

	/** The backups of a world in the folder {@code backups} of the game, where the first button puts one; their names hold the time. */
	private static List<String> backups(ClientGameTestContext context, String id) {
		Path folder = context.computeOnClient(mc -> mc.getLevelSource().getBackupPath());
		List<String> found = new ArrayList<>();
		if (Files.isDirectory(folder)) {
			try (Stream<Path> files = Files.list(folder)) {
				for (Path f : files.filter(p -> p.getFileName().toString().contains(id)).toList()) {
					found.add(f.getFileName() + " (" + Files.size(f) / 1024 + " kB)");
				}
			} catch (IOException e) {
				throw new AssertionError(e);
			}
		}
		return found;
	}

	// Files

	private static void copy(Path from, Path to) {
		try (Stream<Path> files = Files.walk(from)) {
			for (Path f : files.toList()) {
				Path target = to.resolve(from.relativize(f).toString());
				if (Files.isDirectory(f)) {
					Files.createDirectories(target);
				} else if (!f.getFileName().toString().equals("session.lock")) {
					Files.copy(f, target);
				}
			}
		} catch (IOException e) {
			throw new AssertionError("cannot copy " + from + " to " + to, e);
		}
	}

	private static void delete(Path folder) {
		if (!Files.exists(folder)) {
			return;
		}
		try (Stream<Path> files = Files.walk(folder)) {
			for (Path f : files.sorted(java.util.Comparator.reverseOrder()).toList()) {
				Files.delete(f);
			}
		} catch (IOException e) {
			throw new AssertionError("cannot delete " + folder, e);
		}
	}

	/** The status of every chunk in the region files of the overworld. */
	private static Map<Long, String> statuses(Path save) {
		Path region = DimensionType.getStorageFolder(Level.OVERWORLD, save).resolve("region");
		Map<Long, String> out = new HashMap<>();
		try (RegionFileStorage storage = new RegionFileStorage(new RegionStorageInfo("old_world", Level.OVERWORLD, "chunk"), region, false);
				Stream<Path> files = Files.list(region)) {
			for (Path f : files.toList()) {
				Matcher m = REGION.matcher(f.getFileName().toString());
				if (!m.matches()) {
					continue;
				}
				for (int i = 0; i < 1024; i++) {
					ChunkPos pos = new ChunkPos(Integer.parseInt(m.group(1)) * 32 + (i & 31), Integer.parseInt(m.group(2)) * 32 + (i >> 5));
					CompoundTag tag = storage.read(pos);
					if (tag != null) {
						out.put(pos.pack(), tag.getStringOr("Status", "?"));
					}
				}
			}
		} catch (IOException e) {
			throw new AssertionError("cannot read the chunks of " + save, e);
		}
		return out;
	}

	private static Path logFile() {
		return FabricLoader.getInstance().getGameDir().resolve("logs").resolve("latest.log");
	}

	private static long logSize() {
		try {
			return Files.size(logFile());
		} catch (IOException e) {
			throw new AssertionError(e);
		}
	}

	/** Errors of the mod and messages about unreadable or unknown saved data fail the test; other errors are listed. */
	private static void checkLog(long from, StringBuilder report, List<String> failures) {
		String text;
		try (RandomAccessFile file = new RandomAccessFile(logFile().toFile(), "r")) {
			byte[] bytes = new byte[(int) (file.length() - from)];
			file.seek(from);
			file.readFully(bytes);
			text = new String(bytes, StandardCharsets.UTF_8);
		} catch (IOException e) {
			throw new AssertionError(e);
		}
		Map<String, Integer> errors = OldWorldLog.kinds(text);
		long lines = text.lines().count();
		report.append("  log: ").append(lines).append(" lines, errors and messages about lost data: ").append(errors.isEmpty() ? "none" : errors.size() + " kinds").append('\n');
		errors.forEach((kind, n) -> {
			report.append("    ").append(n).append(" × ").append(kind).append('\n');
			if (kind.startsWith(OldWorldLog.FAILS)) {
				failures.add("log: " + n + " × " + kind.substring(OldWorldLog.FAILS.length()));
			}
		});
	}

	private static void write(Path file, String text) {
		try {
			Files.createDirectories(file.getParent());
			Files.writeString(file, text);
		} catch (IOException e) {
			throw new AssertionError(e);
		}
	}
}
