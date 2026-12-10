package pl.polishforests.gametest;

import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;
import net.fabricmc.fabric.api.client.gametest.v1.context.ClientGameTestContext;
import net.fabricmc.fabric.api.client.gametest.v1.context.TestSingleplayerContext;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Direction;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.ResourceKey;
import net.minecraft.server.MinecraftServer;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.tags.BlockTags;
import net.minecraft.world.level.block.state.BlockState;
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
 * {@code /polishforests find stand <stage>}); within {@value #SEARCH} chunks of the found column, the nearest
 * {@value #MAX_CHUNKS} chunks that lie for at least {@value #FULL_SHARE} in columns of the stage's use
 * ({@link YoungStandPlan#use}, any stand of the stage; at least {@value #MIN_CHUNKS}) are generated with their neighbors
 * and counted:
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
	/** Radius (chunks) of the search of the census chunks around the column {@code find} gives. */
	static final int SEARCH = 10;
	/** Most and least census chunks of a stage (the nearest ones; fewer fail the census). */
	static final int MAX_CHUNKS = 8;
	static final int MIN_CHUNKS = 3;
	/** Least height of a leaf above the top block of the soil for the canopy closure (blocks). */
	static final int CROWN_ABOVE = 3;
	/** Least share of a census chunk's columns in the use of its stage. */
	static final double FULL_SHARE = 0.9;
	/** Tolerance of the counts per chunk (docs/05 §6.1 point 5). */
	static final double TOLERANCE = 0.2;

	private YoungStandCensus() {
	}

	static void run(ClientGameTestContext context) {
		String scales = System.getProperty("polishforests.scales", "");
		String modes = System.getProperty("polishforests.modes", "");
		if (modes.isBlank()) {
			// The build passes an empty -Pmodes when none is given (the first stage 2 run then counted nothing).
			modes = "natural";
		}
		List<String> failures = new ArrayList<>();
		Map<Long, Integer> young = new ConcurrentHashMap<>();
		Map<Long, Boolean> stumps = new ConcurrentHashMap<>();
		TreeStandFeature.YOUNG_PLACEMENTS = (at, kind) -> young.put(key(at.getX(), at.getZ()), at.getY());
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

	/** The census of the young stage nearest to the origin (server thread). */
	private static String census(MinecraftServer server, AgeClass stage, Map<Long, Integer> young, Map<Long, Boolean> stumps,
			List<String> failures, String world) {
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
		// The found column is the one of the stage nearest to the origin, often at the edge of its stand: the census takes
		// the chunks of the stand map around it that lie for at least FULL_SHARE in the stage's use (any stand of the
		// stage), the nearest MAX_CHUNKS of them (review of the stage 2 runs: one census chunk was too few or none).
		List<int[]> picked = new ArrayList<>();
		int fcx = fx >> 4;
		int fcz = fz >> 4;
		for (int i = -SEARCH; i <= SEARCH; i++) {
			for (int j = -SEARCH; j <= SEARCH; j++) {
				int minX = (fcx + i) << 4;
				int minZ = (fcz + j) << 4;
				int inUse = 0;
				for (int c = 0; c < 256 && inUse + 256 - c >= FULL_SHARE * 256; c++) {
					inUse += use(stands, w, seed, minX + (c >> 4), minZ + (c & 15), stage) == want ? 1 : 0;
				}
				if (inUse >= FULL_SHARE * 256) {
					picked.add(new int[] {fcx + i, fcz + j, i * i + j * j});
				}
			}
		}
		picked.sort((a, b) -> Integer.compare(a[2], b[2]));
		if (picked.size() > MAX_CHUNKS) {
			picked = new ArrayList<>(picked.subList(0, MAX_CHUNKS));
		}
		// Each census chunk with its 8 neighbors (the crowns and dead wood reaching into it from them).
		for (int[] p : picked) {
			for (int i = -1; i <= 1; i++) {
				for (int j = -1; j <= 1; j++) {
					level.getChunk(p[0] + i, p[1] + j);
				}
			}
		}
		int chunks = picked.size();
		long trees = 0;
		long stumpCount = 0;
		long saplings = 0;
		long covered = 0;
		long columns = 0;
		double heightSum = 0;
		int heightMin = Integer.MAX_VALUE;
		int heightMax = 0;
		BlockPos.MutableBlockPos m = new BlockPos.MutableBlockPos();
		for (int[] p : picked) {
			int minX = p[0] << 4;
			int minZ = p[1] << 4;
			for (int c = 0; c < 256; c++) {
				int x = minX + (c >> 4);
				int z = minZ + (c & 15);
				if (use(stands, w, seed, x, z, stage) != want) {
					continue;
				}
				columns++;
				// The top block of the soil (no heightmap: OCEAN_FLOOR_WG of a full chunk is primed from the blocks and
				// stops at the leaves and wood of the young trees).
				int ground = soil(level, x, z);
				boolean leaf = false;
				for (int y = ground - 1; y <= ground + 12; y++) {
					BlockState b = level.getBlockState(m.set(x, y, z));
					if (b.is(BlockTags.SAPLINGS)) {
						saplings++;
					}
					if (y >= ground + CROWN_ABOVE && b.is(BlockTags.LEAVES)) {
						leaf = true;
					}
				}
				covered += leaf ? 1 : 0;
				long k = key(x, z);
				stumpCount += stumps.containsKey(k) ? 1 : 0;
				Integer base = young.get(k);
				if (base != null) {
					trees++;
					// The height of the young tree: its blocks of wood and leaves from its base block up. A planted tree is
					// its trunk and one leaf on top (PlantationPlan#tree); the leaves above it are crowns of the trees of
					// the neighboring stand reaching over the plantation (the first runs counted them, 4-6 blocks).
					int h = 0;
					boolean wood = true;
					for (int y = base; y < base + 16; y++) {
						BlockState b = level.getBlockState(m.set(x, y, z));
						boolean trunk = b.getBlock() instanceof TrunkBlock;
						if (!trunk && !b.is(BlockTags.LEAVES) || trunk && !wood) {
							break;
						}
						h++;
						wood &= trunk;
						if (!wood && stage == AgeClass.PLANTATION) {
							break;
						}
					}
					heightSum += h;
					heightMin = Math.min(heightMin, h);
					heightMax = Math.max(heightMax, h);
				}
			}
		}
		double perChunk = trees * 256.0 / Math.max(1, columns);
		double stumpsPerChunk = stumpCount * 256.0 / Math.max(1, columns);
		double closure = covered / (double) Math.max(1, columns);
		String line = String.format(Locale.ROOT, "%s found at %d %d, %d chunks, %d columns: %.1f young trees per chunk (height %s), "
				+ "closure %.1f%%, %.1f stumps per chunk, %d sapling blocks, %.1f s", stage.id(), fx, fz, chunks, columns, perChunk,
				trees == 0 ? "-" : String.format(Locale.ROOT, "%d-%d, mean %.1f", heightMin, heightMax, heightSum / trees),
				100 * closure, stumpsPerChunk, saplings, (System.nanoTime() - start) / 1e9);
		String where = world + " " + stage.id() + ": ";
		if (chunks < MIN_CHUNKS) {
			failures.add(where + chunks + " chunks of the census in the stage (at least " + MIN_CHUNKS + ")");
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
				if (trees > 0 && (heightMin < 1 || heightMax > 3)) {
					failures.add(where + "planted trees of " + heightMin + "-" + heightMax + " blocks (1-3)");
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

	/** The top block of the soil of a column: the highest sturdy block that is no wood or leaves (or a fluid). */
	static int soil(ServerLevel level, int x, int z) {
		BlockPos.MutableBlockPos p = new BlockPos.MutableBlockPos(x, level.getHeight(Heightmap.Types.WORLD_SURFACE, x, z), z);
		while (p.getY() > level.getMinY()) {
			p.move(Direction.DOWN);
			BlockState s = level.getBlockState(p);
			if (!s.getFluidState().isEmpty()) {
				return p.getY();
			}
			if (!s.is(BlockTags.LEAVES) && !s.is(BlockTags.LOGS) && !(s.getBlock() instanceof TrunkBlock)
					&& s.isFaceSturdy(level, p, Direction.UP)) {
				return p.getY();
			}
		}
		return level.getMinY();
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
