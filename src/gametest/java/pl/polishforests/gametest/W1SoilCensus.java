package pl.polishforests.gametest;

import com.google.gson.JsonElement;
import com.mojang.datafixers.util.Pair;
import com.mojang.serialization.JsonOps;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Set;
import java.util.TreeMap;
import java.util.function.Predicate;
import net.fabricmc.fabric.api.client.gametest.v1.context.ClientGameTestContext;
import net.fabricmc.fabric.api.client.gametest.v1.context.TestSingleplayerContext;
import net.minecraft.client.gui.screens.worldselection.WorldCreationUiState;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Holder;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.Identifier;
import net.minecraft.resources.ResourceKey;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.world.level.biome.Biome;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.Blocks;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.chunk.ChunkAccess;
import net.minecraft.world.level.chunk.status.ChunkStatus;
import net.minecraft.world.level.levelgen.Heightmap;
import pl.polishforests.PolishForests;
import pl.polishforests.client.screen.W1PresetEditor;
import pl.polishforests.worldgen.chunk.ChunkHabitats;
import pl.polishforests.worldgen.chunk.MaterialStates;
import pl.polishforests.worldgen.chunk.ModBiomeKeys;
import pl.polishforests.worldgen.feature.ModFeatures;
import pl.polishforests.worldgen.habitat.Habitat;
import pl.polishforests.worldgen.habitat.HabitatBiome;
import pl.polishforests.worldgen.habitat.Soil;
import pl.polishforests.worldgen.surface.Material;
import pl.polishforests.worldgen.surface.SoilBlend;
import pl.polishforests.worldgen.vanilla.VanillaForestWorld;
import pl.polishforests.worldgen.vanilla.VanillaForestsBiomeSource;
import pl.polishforests.worldgen.vanilla.W1Options;
import pl.polishforests.worldgen.vanilla.W1Soils;

/**
 * Step W1S (docs/07-wersja-1-1.md §2.5): the census of the soils of the world type "Default + Polish Forests",
 * {@code -Pgametest=vanilla_forests -Psites=soils}. Two worlds of the same seed: the preset (the mod soils on, which the
 * census checks) and the same preset with the mod soils off ({@link W1PresetEditor#apply}). In world 1 the areas of
 * {@value #CHUNKS} × {@value #CHUNKS} chunks around the nearest place of each target biome (forests of the mod on sands,
 * till and peat, the mountain spruce forest, the vanilla plains, savanna, jungle, mangrove swamp and river) are found; the
 * same chunks are generated up to the end of TERRAIN in both worlds (the soil is written there) and compared column by
 * column:
 * <ul>
 * <li>shape: the heights of the ground and of the surface, and every block outside the soil window (the
 * {@link W1Soils#MAX_DEPTH} blocks from the ground top down) are the same in both worlds (none may differ);</li>
 * <li>in the soil window a block differs only from vanilla loose ground to a soil block (none other may differ);</li>
 * <li>the share of the mod soils: each dry column with a habitat code ({@link W1Soils#eligible}) outside the structure
 * pieces whose top is vanilla loose ground holds in world 1 exactly the profile of {@link W1Soils#column} (none may miss
 * it), its top the top of the soil blend where the blend takes the other soil's top ({@link W1Soils#blendTop}, step W1S2:
 * the soil ecotones are written at the end of TERRAIN), reported by soil with the materials written under the top, and the
 * tops of the columns without the profile;</li>
 * <li>world 2 writes no soil profile (the counter {@code SOIL_PROFILES} stays);</li>
 * <li>the habitats computed again for a chunk of an older version are those of the end of TERRAIN in both worlds
 * ({@link #sameAgain}, DP-225), and neither of these new worlds computes any again.</li>
 * </ul>
 * World 2 is the world of step DR4R, not vanilla: its soil tops ({@code VanillaForestWorld.soilTops}) replace the vanilla
 * grass block on top of the dry forest columns outside the structure pieces, a site forest by the soil of its host, so a
 * few of its tops are a soil block that is no loose ground (moss block, sand, gravel) where world 1 gives the column the
 * profile of its own soil. Such a top was vanilla grass ({@link #replacedTop}): the census reads it as the grass block.
 * Report {@code build/vanilla_forests/soils.txt}, log lines {@code [vanilla_forests] soils}.
 */
final class W1SoilCensus {
	private W1SoilCensus() {
	}

	private static final String SEED = "20261104";
	/** Chunks along each side of an area. */
	static final int CHUNKS = 4;
	private static final int COLUMNS = CHUNKS * CHUNKS * 256;
	/** The search origin of the target biomes, away from the spawn chunks (generated in full at the world's start). */
	private static final BlockPos ORIGIN = new BlockPos(2_048, 64, -2_048);
	/** The soil blocks the profiles write ({@link W1Soils#column}). */
	private static final Set<Block> SOIL = Set.of(Blocks.GRASS_BLOCK, Blocks.DIRT, Blocks.COARSE_DIRT, Blocks.PODZOL,
			Blocks.ROOTED_DIRT, Blocks.MUD, Blocks.MOSS_BLOCK, Blocks.SAND, Blocks.GRAVEL, Blocks.CLAY);

	/** A target: its name, its biome, whether a seed must have it within the search radius. */
	private record Target(String name, Predicate<Holder<Biome>> biome, boolean required) {
	}

	private static Target forest(HabitatBiome b, boolean required) {
		ResourceKey<Biome> key = ModBiomeKeys.key(b);
		return new Target(b.id(), h -> h.is(key), required);
	}

	private static Target vanilla(String path, boolean required) {
		ResourceKey<Biome> key = ResourceKey.create(Registries.BIOME, Identifier.withDefaultNamespace(path));
		return new Target(path, h -> h.is(key), required);
	}

	private static final List<Target> TARGETS = List.of(forest(HabitatBiome.FRESH_PINE_FOREST, true),
			forest(HabitatBiome.OAK_HORNBEAM_FOREST, true), forest(HabitatBiome.LOWLAND_BEECH_FOREST, false),
			forest(HabitatBiome.ALDER_CARR, true), forest(HabitatBiome.BOG_WOODLAND, false),
			forest(HabitatBiome.MONTANE_SPRUCE_FOREST, false), vanilla("plains", true), vanilla("savanna", false),
			vanilla("jungle", false), vanilla("mangrove_swamp", false), vanilla("river", false));

	/**
	 * The columns of an area at the end of TERRAIN (index (chunk x · {@value #CHUNKS} + chunk z) · 256 + x · 16 + z): the
	 * ground top and the surface (heightmaps), a hash of the blocks outside the soil window, the blocks of the window from the
	 * top down ({@link W1Soils#MAX_DEPTH} + 1: the block under the deepest run too), the code, whether dry, the distance to
	 * the structure pieces, the soil profile of the world's builder and the soil blend of the world (step W1S2,
	 * {@link SoilBlend#KEEP} where none).
	 */
	private record Columns(int[] floor, int[] surface, long[] deep, BlockState[][] window, int[] codes, boolean[] dry,
			int[] piece, int[] profile, int[] x, int[] z, int[] blend) {
	}

	/**
	 * Step W1S2, stage 2: the census leaves the chunks of eleven areas far apart (each with its ring of structure starts) to
	 * be saved when a world closes. With the client's synchronous chunk writes (on by default on Windows) every chunk is one
	 * synchronous write; on the hard disk the project moved to (D:) closing world 1 took longer than the stall limit of the
	 * watchdog (two runs stopped in {@code ChunkMap.saveAllChunks}, the IO worker writing, 0.04 cores). The census reads its
	 * blocks before the world closes and never loads a saved chunk, so it creates its worlds with asynchronous writes.
	 */
	static void run(ClientGameTestContext context, Path out) {
		boolean sync = context.computeOnClient(mc -> mc.options.syncWrites);
		context.runOnClient(mc -> mc.options.syncWrites = false);
		try {
			census(context, out);
		} finally {
			context.runOnClient(mc -> mc.options.syncWrites = sync);
		}
	}

	private static void census(ClientGameTestContext context, Path out) {
		List<String> failures = new ArrayList<>();
		StringBuilder report = new StringBuilder();
		Map<String, BlockPos> found = new LinkedHashMap<>();
		Map<String, Columns> on = new LinkedHashMap<>();
		int[] again = new int[2];
		long renewed0 = VanillaForestWorld.RENEWED.sum();
		try (TestSingleplayerContext sp = context.worldBuilder().adjustSettings(ui -> select(ui, null)).create()) {
			sp.getServer().runCommand("gamemode spectator @a");
			boolean soils = sp.getServer().computeOnServer(s -> world(s.overworld()).modSoils());
			report.append("world 1 (the preset): mod soils ").append(soils ? "on" : "off").append('\n');
			if (!soils) {
				failures.add("the preset default_polish_forests does not turn the mod soils on");
			}
			for (Target t : TARGETS) {
				BlockPos at = sp.getServer().computeOnServer(s -> {
					Pair<BlockPos, Holder<Biome>> hit = s.overworld().findClosestBiome3d(t.biome(), ORIGIN, 6_400, 32, 64);
					return hit == null ? null : hit.getFirst();
				});
				if (at == null) {
					report.append(t.name()).append(": none within the search radius").append(t.required() ? "" : " (optional)").append('\n');
					if (t.required()) {
						failures.add("soils: no " + t.name() + " within the search radius");
					}
					continue;
				}
				found.put(t.name(), at);
				on.put(t.name(), sp.getServer().computeOnServer(s -> collect(s.overworld(), at, again, failures)));
			}
		}
		long profiles0 = VanillaForestWorld.SOIL_PROFILES.sum();
		Map<String, Columns> off = new LinkedHashMap<>();
		try (TestSingleplayerContext sp = context.worldBuilder()
				.adjustSettings(ui -> select(ui, W1Options.NEW_WORLD.withModSoils(false))).create()) {
			sp.getServer().runCommand("gamemode spectator @a");
			boolean soils = sp.getServer().computeOnServer(s -> world(s.overworld()).modSoils());
			report.append("world 2 (mod soils switched off): mod soils ").append(soils ? "on" : "off").append('\n');
			if (soils) {
				failures.add("the switch did not turn the mod soils off");
			}
			for (Map.Entry<String, BlockPos> e : found.entrySet()) {
				off.put(e.getKey(), sp.getServer().computeOnServer(s -> collect(s.overworld(), e.getValue(), again, failures)));
			}
		}
		long profilesOff = VanillaForestWorld.SOIL_PROFILES.sum() - profiles0;
		report.append("world 2 wrote soil profiles in ").append(profilesOff).append(" columns (expected 0)\n");
		if (profilesOff != 0) {
			failures.add("the world with the mod soils off wrote " + profilesOff + " soil profiles");
		}
		long allEligible = 0;
		long allProfiled = 0;
		for (Map.Entry<String, BlockPos> e : found.entrySet()) {
			long[] totals = compare(e.getKey(), e.getValue(), on.get(e.getKey()), off.get(e.getKey()), report, failures);
			allEligible += totals[0];
			allProfiled += totals[1];
		}
		String summary = String.format(Locale.ROOT, "all areas: dry columns with a habitat code %d, with the mod soil profile %d (%.1f%%)",
				allEligible, allProfiled, allEligible == 0 ? 0.0 : 100.0 * allProfiled / allEligible);
		report.append(summary).append('\n');
		long renewed = VanillaForestWorld.RENEWED.sum() - renewed0;
		report.append("habitats computed again as for a save of an older version (DP-225): the same in ").append(again[1]).append(" of ")
				.append(again[0]).append(" chunks; these new worlds computed ").append(renewed).append(" again\n");
		if (again[0] == 0 || again[1] < again[0]) {
			failures.add("soils: habitats computed again differ in " + (again[0] - again[1]) + " of " + again[0] + " chunks (DP-225)");
		}
		if (renewed != 0) {
			failures.add("soils: a new world computed the habitats of " + renewed + " chunks again (DP-225)");
		}
		if (allProfiled == 0) {
			failures.add("soils: no column got the mod soil profile");
		}
		write(out.resolve("soils.txt"), report, failures);
		if (!failures.isEmpty()) {
			throw new AssertionError("vanilla_forests soils: " + String.join("; ", failures));
		}
	}

	private static void select(WorldCreationUiState ui, W1Options options) {
		ui.setSeed(SEED);
		ui.setAllowCommands(true);
		ui.setGenerateStructures(true);
		ui.setWorldType(ui.getNormalPresetList().stream().filter(e -> e.preset() != null && e.preset().is(W1PresetEditor.PRESET))
				.findFirst().orElseThrow(() -> new AssertionError("Missing world type " + W1PresetEditor.PRESET.identifier())));
		if (options != null) {
			ui.updateDimensions(W1PresetEditor.apply(options));
		}
		if (!(ui.getSettings().selectedDimensions().overworld().getBiomeSource() instanceof VanillaForestsBiomeSource)) {
			throw new AssertionError("The world type has no biome source polishforests:vanilla_forests");
		}
	}

	private static VanillaForestWorld world(ServerLevel level) {
		return ((VanillaForestsBiomeSource) level.getChunkSource().getGenerator().getBiomeSource()).world();
	}

	/**
	 * DP-225: whether the habitats of a chunk come out as they were when the world computes them again for a save of an older
	 * version ({@link VanillaForestWorld#renew}), here from what every version saved: the ground, the water and the structures.
	 */
	private static boolean sameAgain(VanillaForestWorld world, ChunkAccess chunk, ChunkHabitats h) {
		ChunkHabitats old = new ChunkHabitats(new int[256], h.top(), h.water(), 0, 0, h.structures(), ChunkHabitats.NO_CAVES);
		return written(world.renewed(chunk, old)).equals(written(h));
	}

	private static JsonElement written(ChunkHabitats h) {
		return ChunkHabitats.CODEC.encodeStart(JsonOps.INSTANCE, h).getOrThrow();
	}

	/**
	 * The columns of the area around {@code at}, its chunks generated up to the end of TERRAIN; adds the chunks and those
	 * whose habitats come out the same again ({@link #sameAgain}) to {@code again}.
	 */
	private static Columns collect(ServerLevel level, BlockPos at, int[] again, List<String> failures) {
		VanillaForestWorld world = world(level);
		int ox = (at.getX() >> 4) - CHUNKS / 2;
		int oz = (at.getZ() >> 4) - CHUNKS / 2;
		int depth = W1Soils.MAX_DEPTH;
		Columns c = new Columns(new int[COLUMNS], new int[COLUMNS], new long[COLUMNS], new BlockState[COLUMNS][depth + 1],
				new int[COLUMNS], new boolean[COLUMNS], new int[COLUMNS], new int[COLUMNS], new int[COLUMNS], new int[COLUMNS],
				new int[COLUMNS]);
		BlockPos.MutableBlockPos pos = new BlockPos.MutableBlockPos();
		for (int cx = 0; cx < CHUNKS; cx++) {
			for (int cz = 0; cz < CHUNKS; cz++) {
				ChunkAccess chunk = level.getChunkSource().getChunk(ox + cx, oz + cz, ChunkStatus.TERRAIN, true);
				ChunkHabitats h = chunk.getAttached(ModFeatures.CHUNK_HABITATS);
				if (h == null || chunk.getPersistedStatus().isOrAfter(ChunkStatus.FEATURES)) {
					failures.add("soils: chunk " + (ox + cx) + ", " + (oz + cz) + " has no habitats at the end of TERRAIN");
					continue;
				}
				again[0]++;
				again[1] += sameAgain(world, chunk, h) ? 1 : 0;
				int minY = chunk.getMinY();
				int maxY = chunk.getMaxY();
				// Step W1S2: the soil blend of the chunk, as the world computes it (no chunk read; null in world 2 and where
				// every column is skipped).
				int[] blend = world.modSoils() ? world.soilBlend(chunk.getPos(), h) : null;
				for (int lx = 0; lx < 16; lx++) {
					for (int lz = 0; lz < 16; lz++) {
						int i = (cx * CHUNKS + cz) * 256 + lx * 16 + lz;
						int k = lx * 16 + lz;
						int x = chunk.getPos().getMinBlockX() + lx;
						int z = chunk.getPos().getMinBlockZ() + lz;
						int top = chunk.getHeight(Heightmap.Types.OCEAN_FLOOR_WG, x, z);
						c.floor()[i] = top;
						c.surface()[i] = chunk.getHeight(Heightmap.Types.WORLD_SURFACE_WG, x, z);
						long hash = 0;
						for (int y = minY; y <= maxY; y++) {
							if (y > top - depth && y <= top) {
								continue;
							}
							hash = hash * 0x9E3779B97F4A7C15L + Block.getId(chunk.getBlockState(pos.set(x, y, z)));
						}
						c.deep()[i] = hash;
						for (int d = 0; d <= depth; d++) {
							c.window()[i][d] = top - d >= minY ? chunk.getBlockState(pos.set(x, top - d, z)) : Blocks.BEDROCK.defaultBlockState();
						}
						int code = h.codes()[k];
						c.codes()[i] = code;
						c.dry()[i] = !h.hasWater(k);
						c.piece()[i] = h.pieceDistance(k);
						c.profile()[i] = W1Soils.eligible(code) ? world.soilProfile(code, x, z) : 0;
						c.blend()[i] = blend == null ? SoilBlend.KEEP : blend[k];
						c.x()[i] = x;
						c.z()[i] = z;
					}
				}
			}
		}
		return c;
	}

	/**
	 * Whether the top of column {@code i} in world 2 is a soil top of step DR4R that replaced the vanilla grass block (see the
	 * class description): a soil block that is no loose ground in a dry column outside the structure pieces, and the soil
	 * window differs between the worlds (world 1 changes only a run of vanilla loose ground from the top, world 2 only a
	 * grass top, so a column whose top was no loose ground is the same in both).
	 */
	private static boolean replacedTop(Columns on, Columns off, int i) {
		BlockState top = off.window()[i][0];
		if (VanillaForestWorld.looseGround(top) || !SOIL.contains(top.getBlock()) || !off.dry()[i] || off.piece()[i] <= 1) {
			return false;
		}
		for (int d = 0; d < W1Soils.MAX_DEPTH; d++) {
			if (on.window()[i][d] != off.window()[i][d]) {
				return true;
			}
		}
		return false;
	}

	/** The block of world 2's soil window of column {@code i} at depth {@code d} before its soil top of step DR4R. */
	private static BlockState vanilla(Columns on, Columns off, int i, int d, boolean replaced) {
		return d == 0 && replaced ? Blocks.GRASS_BLOCK.defaultBlockState() : off.window()[i][d];
	}

	/**
	 * Compares the area in the two worlds (see the class description); returns the dry columns with a habitat code and those
	 * with the profile.
	 */
	private static long[] compare(String name, BlockPos at, Columns on, Columns off, StringBuilder report, List<String> failures) {
		int depth = W1Soils.MAX_DEPTH;
		int shape = 0;
		int foreign = 0;
		int eligible = 0;
		int atPieces = 0;
		int profiled = 0;
		int matched = 0;
		long changed = 0;
		int replacedTops = 0;
		int blendedTops = 0;
		List<String> misses = new ArrayList<>();
		List<String> foreignAt = new ArrayList<>();
		Map<String, Integer> bare = new TreeMap<>();
		Map<Soil, int[]> bySoil = new TreeMap<>();
		Map<String, Integer> below = new TreeMap<>();
		for (int i = 0; i < COLUMNS; i++) {
			if (on.floor()[i] != off.floor()[i] || on.surface()[i] != off.surface()[i] || on.deep()[i] != off.deep()[i]) {
				shape++;
				continue;
			}
			boolean replaced = replacedTop(on, off, i);
			if (replaced) {
				replacedTops++;
			}
			for (int d = 0; d < depth; d++) {
				BlockState a = on.window()[i][d];
				BlockState b = off.window()[i][d];
				if (a != b) {
					changed++;
					if (!VanillaForestWorld.looseGround(vanilla(on, off, i, d, replaced)) || !SOIL.contains(a.getBlock())) {
						foreign++;
						if (foreignAt.size() < 5) {
							foreignAt.add(on.x()[i] + "," + (on.floor()[i] - d) + "," + on.z()[i] + " " + name(b) + "->" + name(a));
						}
					} else if (d > 0) {
						below.merge(BuiltInRegistries.BLOCK.getKey(a.getBlock()).getPath(), 1, Integer::sum);
					}
				}
			}
			int code = on.codes()[i];
			if (!W1Soils.eligible(code) || !on.dry()[i]) {
				continue;
			}
			eligible++;
			int[] tally = bySoil.computeIfAbsent(Habitat.soil(code), s -> new int[3]);
			tally[0]++;
			if (on.piece()[i] <= 1) {
				atPieces++;
				continue;
			}
			int run = 0;
			while (run < depth && VanillaForestWorld.looseGround(vanilla(on, off, i, run, replaced))) {
				run++;
			}
			if (run == 0) {
				bare.merge(name(off.window()[i][0]), 1, Integer::sum);
				continue;
			}
			profiled++;
			tally[1]++;
			BlockState under = off.window()[i][run];
			boolean supported = !under.isAir() && under.getFluidState().isEmpty();
			Material[] expected = W1Soils.column(code, on.profile()[i], run, supported);
			if (W1Soils.blendTop(expected, on.blend()[i], run, supported)) {
				blendedTops++;
			}
			boolean ok = true;
			for (int d = 0; d < run && ok; d++) {
				BlockState want = expected[d] == null ? vanilla(on, off, i, d, replaced) : MaterialStates.of(expected[d]);
				ok = on.window()[i][d] == want;
			}
			if (ok) {
				matched++;
				tally[2]++;
			} else if (misses.size() < 5) {
				misses.add(on.x()[i] + "," + on.floor()[i] + "," + on.z()[i] + " " + Habitat.soil(code));
			}
		}
		StringBuilder soils = new StringBuilder();
		bySoil.forEach((s, t) -> soils.append(String.format(Locale.ROOT, " %s %d/%d", s.name().toLowerCase(Locale.ROOT), t[1], t[0])));
		String line = String.format(Locale.ROOT, "area %s around %d,%d: shape differs in %d columns, foreign block changes %d, "
				+ "blocks changed %d; dry columns with a habitat code %d (%d at structure pieces), with the mod soil profile %d "
				+ "(%.1f%%), the profile exact in %d; by soil (profile/dry):%s; under the top: %s; DR4R soil tops of world 2 "
				+ "read as grass %d; tops of the soil blend %d; tops without the profile: %s", name, at.getX(), at.getZ(), shape, foreign, changed, eligible,
				atPieces, profiled, eligible == 0 ? 0.0 : 100.0 * profiled / eligible, matched, soils, below, replacedTops, blendedTops, bare);
		report.append(line).append('\n');
		PolishForests.LOG.info("[vanilla_forests] soils " + line);
		if (shape > 0) {
			failures.add("soils " + name + ": the shape of the terrain differs in " + shape + " columns");
		}
		if (foreign > 0) {
			failures.add("soils " + name + ": " + foreign + " blocks changed that are no soil of the profile, e.g. " + foreignAt);
		}
		if (matched < profiled) {
			failures.add("soils " + name + ": " + (profiled - matched) + " columns without the exact profile, e.g. " + misses);
		}
		return new long[] {eligible, profiled};
	}

	private static String name(BlockState state) {
		return BuiltInRegistries.BLOCK.getKey(state.getBlock()).getPath();
	}

	private static void write(Path file, StringBuilder report, List<String> failures) {
		StringBuilder text = new StringBuilder(report);
		text.append(failures.isEmpty() ? "PASS\n" : "FAIL\n");
		failures.forEach(f -> text.append("  ").append(f).append('\n'));
		PolishForests.LOG.info("[vanilla_forests] soils report\n" + text);
		try {
			Files.createDirectories(file.getParent());
			Files.writeString(file, text);
		} catch (IOException e) {
			throw new AssertionError(e);
		}
	}
}
