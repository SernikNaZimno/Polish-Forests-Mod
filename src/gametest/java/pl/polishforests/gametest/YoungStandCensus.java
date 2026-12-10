package pl.polishforests.gametest;

import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;
import net.fabricmc.fabric.api.client.gametest.v1.context.ClientGameTestContext;
import net.fabricmc.fabric.api.client.gametest.v1.context.TestSingleplayerContext;
import net.minecraft.core.BlockPos;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.ResourceKey;
import net.minecraft.server.MinecraftServer;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.tags.BlockTags;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.chunk.ChunkAccess;
import net.minecraft.world.level.levelgen.Heightmap;
import net.minecraft.world.level.levelgen.presets.WorldPreset;
import pl.polishforests.PolishForests;
import pl.polishforests.block.TrunkBlock;
import pl.polishforests.command.HabitatTargets;
import pl.polishforests.worldgen.chunk.PolandChunkGenerator;
import pl.polishforests.worldgen.feature.ModFeatures;
import pl.polishforests.worldgen.feature.TreeStandFeature;
import pl.polishforests.worldgen.feature.plan.YoungStandPlan;
import pl.polishforests.worldgen.tree.AgeClass;
import pl.polishforests.worldgen.tree.DeadwoodPlan;
import pl.polishforests.worldgen.tree.ForestStandMap;

/**
 * Step DR3 of docs/05-m3-drzewa.md: the census of the young stages of the managed stands in the game
 * ({@code -Pgametest=slice -Psites=young}; {@code -Pscales}, {@code -Pmodes=natural,present_day} as the slice, natural
 * mode by default). In each world the stand of each young stage nearest to the origin ({@link HabitatTargets#locate}, as
 * {@code /polishforests find stand <stage>}); around its site, the {@value #SIDE} × {@value #SIDE} chunks are generated and
 * the inner ones that lie for at least {@value #FULL_SHARE} in columns of the stage's use ({@link YoungStandPlan#use}) are
 * counted:
 * <ul>
 * <li>sapling blocks ({@code #minecraft:saplings}) in the columns of the stage: 0 (rule ZM-7: the plantations and thickets
 * never get sapling blocks of the mod, which would grow into trees of 12–17 blocks);</li>
 * <li>the young trees written per chunk ({@link TreeStandFeature#YOUNG_PLACEMENTS}): plantation 40–48 (M3-14), thicket
 * 40–64, each within ±20%; their heights from the blocks (plantation 1–3, thicket 3–8 blocks);</li>
 * <li>the canopy closure of the thicket (columns with a leaf 3 blocks or more above the ground): at least 80%; of the
 * plantation: below 30%;</li>
 * <li>the stumps per chunk of the clearcut (the dead wood objects of the kind {@link DeadwoodPlan.Kind#STUMP}: the felled
 * canopy and the stumps of the dead wood palette): 8–10 ±20%.</li>
 * </ul>
 * The positions are logged, so the places can be found again with {@code /polishforests find stand <stage>}.
 */
final class YoungStandCensus {
	/** Side of the square of generated chunks around a stand's site (the census reads the inner ones). */
	static final int SIDE = 5;
	/** Least share of a census chunk's columns in the use of its stage. */
	static final double FULL_SHARE = 0.9;
	/** Tolerance of the counts per chunk (docs/05 §6.1 point 5). */
	static final double TOLERANCE = 0.2;

	private YoungStandCensus() {
	}

	static void run(ClientGameTestContext context) {
		String scales = System.getProperty("polishforests.scales", "");
		String modes = System.getProperty("polishforests.modes", "natural");
		List<String> failures = new ArrayList<>();
		Map<Long, YoungStandPlan.Kind> young = new ConcurrentHashMap<>();
		Map<Long, Boolean> stumps = new ConcurrentHashMap<>();
		TreeStandFeature.YOUNG_PLACEMENTS = (at, kind) -> young.put(key(at.getX(), at.getZ()), kind);
		ModFeatures.DEADWOOD_PLACEMENTS = (at, plan) -> {
			if (plan.kind() == DeadwoodPlan.Kind.STUMP) {
				stumps.put(key(at.getX(), at.getZ()), Boolean.TRUE);
			}
		};
		try {
			for (boolean real : new boolean[] {true, false}) {
				String scale = real ? "realistic" : "gameplay";
				if (!scales.isBlank() && !scales.contains(scale)) {
					continue;
				}
				ResourceKey<WorldPreset> preset = ResourceKey.create(Registries.WORLD_PRESET,
						PolishForests.id(real ? "poland" : "poland_gameplay"));
				for (boolean presentDay : new boolean[] {false, true}) {
					String mode = presentDay ? "present_day" : "natural";
					if (!modes.contains(mode)) {
						continue;
					}
					young.clear();
					stumps.clear();
					try (TestSingleplayerContext sp = context.worldBuilder()
							.adjustSettings(ui -> SliceClientGameTest.select(ui, preset, presentDay)).create()) {
						sp.getServer().runCommand("gamerule advance_time false");
						sp.getServer().runCommand("gamerule spawn_mobs false");
						sp.getServer().runCommand("gamemode spectator @a");
						for (AgeClass stage : AgeClass.young()) {
							String line = sp.getServer().computeOnServer(s -> census(s, stage, young, stumps, failures,
									scale + " " + mode));
							PolishForests.LOG.info("[young] {} {}: {}", scale, mode, line);
						}
					}
				}
			}
		} finally {
			TreeStandFeature.YOUNG_PLACEMENTS = null;
			ModFeatures.DEADWOOD_PLACEMENTS = null;
		}
		if (!failures.isEmpty()) {
			throw new AssertionError("[young] " + failures);
		}
		PolishForests.LOG.info("[young] census of the young stages: 0 problems");
	}

	static long key(int x, int z) {
		return (long) x << 32 ^ (z & 0xFFFF_FFFFL);
	}

	/** The census of the stand of one young stage nearest to the origin (server thread). */
	private static String census(MinecraftServer server, AgeClass stage, Map<Long, YoungStandPlan.Kind> young,
			Map<Long, Boolean> stumps, List<String> failures, String world) {
		ServerLevel level = server.overworld();
		PolandChunkGenerator gen = (PolandChunkGenerator) level.getChunkSource().getGenerator();
		long seed = level.getSeed();
		HabitatTargets.World w = new HabitatTargets.World(gen.model(seed), gen.classifier(seed));
		ForestStandMap stands = gen.standMap(seed);
		long start = System.nanoTime();
		double[] found = HabitatTargets.locate(w, seed, stands, stage, 0, 0, () -> false);
		if (found == null) {
			failures.add(world + " " + stage.id() + ": no stand found");
			return stage.id() + ": no stand found";
		}
		YoungStandPlan.Use want = switch (stage) {
			case CLEARCUT -> YoungStandPlan.Use.CLEAR;
			case PLANTATION -> YoungStandPlan.Use.PLANTATION;
			default -> YoungStandPlan.Use.THICKET;
		};
		int fx = (int) Math.floor(found[0]);
		int fz = (int) Math.floor(found[1]);
		// The site of the stand lies inside it (the found column is the one nearest to the origin, often at its edge).
		double[] site = stands.standSite(fx, fz);
		int cx = fx;
		int cz = fz;
		if (site != null && use(stands, w, seed, (int) site[0], (int) site[1], stage) == want) {
			cx = (int) site[0];
			cz = (int) site[1];
		}
		int chunkX = cx >> 4;
		int chunkZ = cz >> 4;
		int half = SIDE / 2;
		for (int i = -half; i <= half; i++) {
			for (int j = -half; j <= half; j++) {
				level.getChunk(chunkX + i, chunkZ + j);
			}
		}
		int chunks = 0;
		long trees = 0;
		long stumpCount = 0;
		long saplings = 0;
		long covered = 0;
		long columns = 0;
		double heightSum = 0;
		int heightMin = Integer.MAX_VALUE;
		int heightMax = 0;
		BlockPos.MutableBlockPos m = new BlockPos.MutableBlockPos();
		for (int i = -half + 1; i <= half - 1; i++) {
			for (int j = -half + 1; j <= half - 1; j++) {
				ChunkAccess chunk = level.getChunk(chunkX + i, chunkZ + j);
				int minX = (chunkX + i) << 4;
				int minZ = (chunkZ + j) << 4;
				int inUse = 0;
				for (int c = 0; c < 256; c++) {
					inUse += use(stands, w, seed, minX + (c >> 4), minZ + (c & 15), stage) == want ? 1 : 0;
				}
				if (inUse < FULL_SHARE * 256) {
					continue;
				}
				chunks++;
				for (int c = 0; c < 256; c++) {
					int x = minX + (c >> 4);
					int z = minZ + (c & 15);
					if (use(stands, w, seed, x, z, stage) != want) {
						continue;
					}
					columns++;
					int ground = chunk.getHeight(Heightmap.Types.OCEAN_FLOOR_WG, x, z);
					boolean leaf = false;
					for (int y = ground - 1; y <= ground + 12; y++) {
						BlockState b = chunk.getBlockState(m.set(x, y, z));
						if (b.is(BlockTags.SAPLINGS)) {
							saplings++;
						}
						if (y >= ground + 3 && b.is(BlockTags.LEAVES)) {
							leaf = true;
						}
					}
					covered += leaf ? 1 : 0;
					long k = key(x, z);
					stumpCount += stumps.containsKey(k) ? 1 : 0;
					if (young.containsKey(k)) {
						trees++;
						// The height of the young tree: its blocks of wood and leaves from the base up its column.
						int h = 0;
						int base = ground + 1;
						for (int y = base; y < base + 16; y++) {
							BlockState b = chunk.getBlockState(m.set(x, y, z));
							if (!(b.getBlock() instanceof TrunkBlock) && !b.is(BlockTags.LEAVES)) {
								break;
							}
							h++;
						}
						heightSum += h;
						heightMin = Math.min(heightMin, h);
						heightMax = Math.max(heightMax, h);
					}
				}
			}
		}
		double perChunk = trees * 256.0 / Math.max(1, columns);
		double stumpsPerChunk = stumpCount * 256.0 / Math.max(1, columns);
		double closure = covered / (double) Math.max(1, columns);
		String line = String.format(Locale.ROOT, "%s at %d %d (find: %d %d), %d chunks, %d columns: %.1f young trees per chunk "
				+ "(height %s), closure %.1f%%, %.1f stumps per chunk, %d sapling blocks, %.1f s", stage.id(), cx, cz, fx, fz, chunks,
				columns, perChunk, trees == 0 ? "-" : String.format(Locale.ROOT, "%d-%d, mean %.1f", heightMin, heightMax, heightSum / trees),
				100 * closure, stumpsPerChunk, saplings, (System.nanoTime() - start) / 1e9);
		String where = world + " " + stage.id() + ": ";
		if (chunks == 0) {
			failures.add(where + "no chunk of the census in the stand");
			return line;
		}
		if (saplings > 0 && stage != AgeClass.CLEARCUT) {
			failures.add(where + saplings + " sapling blocks (ZM-7: none)");
		}
		switch (stage) {
			case PLANTATION -> {
				check(failures, where + "young trees per chunk", perChunk, 40, 48);
				if (closure >= 0.3) {
					failures.add(where + String.format(Locale.ROOT, "closure %.2f (below 0.30)", closure));
				}
				if (trees > 0 && heightMax > 3) {
					failures.add(where + "a planted tree of " + heightMax + " blocks (1-3)");
				}
			}
			case THICKET -> {
				check(failures, where + "young trees per chunk", perChunk, 40, 64);
				if (closure < 0.8) {
					failures.add(where + String.format(Locale.ROOT, "closure %.2f (at least 0.80)", closure));
				}
			}
			default -> check(failures, where + "stumps per chunk", stumpsPerChunk, 8, 10);
		}
		return line;
	}

	private static void check(List<String> failures, String what, double value, double min, double max) {
		if (value < min * (1 - TOLERANCE) || value > max * (1 + TOLERANCE)) {
			failures.add(String.format(Locale.ROOT, "%s %.1f (%.0f-%.0f +-%.0f%%)", what, value, min, max, 100 * TOLERANCE));
		}
	}

	/** The use of a column for the census: the stage's own use where the column lies in a stand of that stage. */
	private static YoungStandPlan.Use use(ForestStandMap stands, HabitatTargets.World w, long seed, int x, int z, AgeClass stage) {
		if (stands.youngStage(x, z) != stage) {
			return YoungStandPlan.Use.OLD;
		}
		return YoungStandPlan.use(stands, seed, w.code(x + 0.5, z + 0.5), x, z);
	}
}
