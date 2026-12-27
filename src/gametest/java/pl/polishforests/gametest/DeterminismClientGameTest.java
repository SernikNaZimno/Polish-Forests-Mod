package pl.polishforests.gametest;

import java.io.BufferedReader;
import java.io.BufferedWriter;
import java.io.IOException;
import java.io.InputStreamReader;
import java.io.OutputStreamWriter;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Collections;
import java.util.HashMap;
import java.util.IdentityHashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Random;
import java.util.concurrent.CompletableFuture;
import java.util.concurrent.locks.LockSupport;
import java.util.zip.GZIPInputStream;
import java.util.zip.GZIPOutputStream;
import net.fabricmc.fabric.api.client.gametest.v1.FabricClientGameTest;
import net.fabricmc.fabric.api.client.gametest.v1.context.ClientGameTestContext;
import net.fabricmc.fabric.api.client.gametest.v1.context.TestSingleplayerContext;
import net.fabricmc.loader.api.FabricLoader;
import net.minecraft.client.gui.screens.worldselection.WorldCreationUiState;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.ResourceKey;
import net.minecraft.server.level.ChunkResult;
import net.minecraft.server.level.ServerChunkCache;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.chunk.ChunkAccess;
import net.minecraft.world.level.chunk.LevelChunkSection;
import net.minecraft.world.level.chunk.status.ChunkStatus;
import net.minecraft.world.level.levelgen.Heightmap;
import net.minecraft.world.level.levelgen.presets.WorldPreset;
import pl.polishforests.PolishForests;
import pl.polishforests.client.screen.PolandPresetEditor;
import pl.polishforests.season.SeasonalProperties;
import pl.polishforests.worldgen.chunk.PolandChunkGenerator;
import pl.polishforests.worldgen.feature.plan.ForestBlend;
import pl.polishforests.worldgen.chunk.PolandScale;

/**
 * Determinism of the world generation (step S10, {@code docs/03-m2-biomy.md} §12.3): two worlds with the same seed, in
 * both scales and both vegetation modes, give the same blocks.
 *
 * <p>Each world generates four areas of 8 × 8 chunks: the large river and the Beskids interior of the {@code stages}
 * measurement and, from step V9 of docs/04-pionowy-wycinek.md, an oak-hornbeam and a fresh pine forest site of the
 * vertical slice with the procedural trees. In both, the terrain (every block of every column, after TERRAIN, before FEATURES) is hashed first and
 * must be identical between the worlds. The fixed-order worlds bring the 64 chunks to TERRAIN one at a time on the server
 * thread; the free-order worlds (round 1 of the S10 review) request the 64 chunks and a ring of {@link #TERRAIN_RING}
 * around them at TERRAIN all at once, in a shuffled order (another one in each world), so the generation threads fill
 * them concurrently and in any order (with C2ME on its own thread pool), and the terrain is hashed only when all of them
 * are done. Their terrain is compared exactly with the fixed-order world 1, so the shared caches of the model and the
 * surface plan cannot depend on the order or the threads of {@code fill()} without the test noticing. Features that cross chunk borders (crowns, logs, plants at the border) depend on
 * the order in which a chunk and its neighbors are decorated, as in vanilla, so the decorated blocks are compared in two
 * ways (four worlds per scale and mode):
 * <ul>
 * <li>"fixed order" (worlds 1 and 2): each area and its ring of neighbors are brought to FEATURES one chunk at a time in
 * a fixed raster order, so every chunk is decorated after the same neighbors in both worlds; the decorated columns must
 * be identical;</li>
 * <li>"free order" (worlds 3 and 4): all 64 chunks of an area are requested at once and the generation threads decorate
 * them in any order, so crowns, logs and plants at chunk borders (and vanilla ores underground) can differ, as in
 * vanilla. In the decoration window (from 8 blocks below to 48 above the terrain ground) at most
 * {@link #FREE_ORDER_TOLERANCE_PLAIN} of the non-air blocks of the area may differ without the optimization pack and
 * {@link #FREE_ORDER_TOLERANCE_OPTIMIZATION} with it (C2ME decorates on more threads, so the order changes more often). The report also gives the worst chunk
 * (a whole tree at a border can be a quarter of a sparse chunk), the share of differing columns (any block of the column),
 * the most frequent pairs of differing blocks, the distance of the differing columns from the nearest chunk border and the groups of differing columns (8-connected) that do not
 * reach within {@link #BORDER_BAND} blocks of a border (a whole tree, or the leaf distances around a log that crosses the
 * border, can differ deeper inside the chunk).</li>
 * <li>"reversed order" (world 5, step L1 of docs/04-pionowy-wycinek.md): the area and its ring brought to FEATURES one
 * chunk at a time in the reversed raster order, so at every chunk border the other chunk of the pair comes first than in
 * world 1; compared with world 1 like the free order (the worst order for the objects that cross a border, with the
 * limit {@link #REVERSED_ORDER_TOLERANCE} for them).</li>
 * </ul>
 *
 * <p><b>Forest floor exactly in any order (step L1, DP-107 and DP-115).</b> In the free and the reversed order the
 * differing blocks of the window are sorted by kind ({@link WindowDiff}): the floor layers (litter, herbs, mosses,
 * bilberry) away from every object must be identical ({@link WindowDiff.Kind#FLOOR_FREE}: limit 0, with and without the
 * optimization pack), because since L1 every plant draws from a random source of its own position
 * ({@code DecorationRandom}); the share limits above apply only to the rest: vanilla features under the ground (ores,
 * sculk, caves), the top ground block, the objects that cross chunk borders and the floor blocks within
 * {@link WindowDiff#CONTACT} blocks of such an object. The differing blocks above the ground of these comparisons go to
 * {@code <label>_window_diff.txt} next to the hashes (position, kind and both states; with {@code -PdecorationRandom=chunk},
 * the draws of before L1, the free floor differences of DP-107 show there). With {@code -PdeterminismDeep} the full
 * columns of the two free-order worlds are also written block by block ({@code <label>_full_<scale>_<mode>_w3|w4.txt.gz})
 * and compared, by the pairs of differing blocks under the window (the question of the review of J2: which blocks deep
 * under the ground differ between free orders).
 *
 * <p>The column hashes go to {@code polishforests.determinism.out} ({@code build/determinism/<plain|optimization>.txt});
 * with {@code -PdeterminismReference=<file>} the run also compares itself with a file written by a run with the other
 * mod set (the optimization pack with C2ME, {@code -Poptimization}, or without it). A reference of the same mod set is
 * compared exactly, terrain and the fixed-order decorated columns of every area. Between two mod sets (user decision J1-q,
 * {@code docs/00} G.32: the optimizations of C2ME are not bit-exact) the comparison is a report with a tolerance of a few
 * blocks ({@link TerrainBlocks}): it counts the differing terrain blocks from the block-by-block files
 * {@code <label>_terrain.txt.gz}, which every run writes next to its hashes. Step PD1 (B3-1, {@code docs/00} G.79): the
 * areas of {@link TerrainBlocks#KNOWN_TERRAIN} (another cave under the lowland beech forest of GAMEPLAY, DP-128; single
 * cave blocks under the montane spruce forest of REAL, DP-144; step DR0, DR0-l: another cave and aquifer under the gray
 * alder area of GAMEPLAY) have their own terrain limit, every other area the one of
 * J1-q; the limit of differing decorated columns holds in the surface window of each column
 * ({@link TerrainBlocks#surfaceWindowBottom}: 8 blocks under its lowest surface before the decoration, up to the top of
 * the world, hashed into the {@code surface} lines), and the columns that differ only under it (sculk, ores, a trial
 * chamber, caves under the massifs) are a report. Runs when {@code -Dpolishforests.gametest} is
 * {@code determinism} or {@code all}; {@code -Pscales} limits the scales.
 *
 * <p>The worlds of the test run with {@code gamerule spawn_mobs false}, which also turns off the mod's spawn at
 * generation ({@code FaunaSpawner.spawnAtGeneration}, {@code FaunaRules.spawning}). Review of FA9, round 1 (DP-178): with
 * {@code -PdeterminismSpawnMobs} the rule is turned on (the Fabric test world builder turns it off by itself; only
 * {@code polishforests:boar_rooting} goes off, so that no wild boar near the player changes blocks while the areas are
 * generated), and every animal placed at generation is recorded through
 * {@code FaunaSpawner.GENERATION_OBSERVER} (chunk, type, position, yaw, young). Per area the animals of the area's chunks
 * give a hash: the two fixed-order worlds must agree exactly, the reversed and free orders are a report; the lines go to
 * {@code <label>_fauna.txt} next to the hashes, and a run in which no animal was placed fails (the check would be empty).
 * With a reference of the same mod set written without the switch the block hashes must still match exactly: the spawn at
 * generation changes no block.
 *
 * <p><b>W1 windows (step DR4a of docs/06-wersja-1-0.md, DP-208).</b> After the worlds of "Poland" the same five worlds of the
 * world type "Default + Polish Forests" (W1) with the windows of {@link W1Windows} ({@code forest_edge}, {@code plains},
 * {@code meadow}, {@code grove}), found in each world by the search of {@code /locate biome} in the wrapped vanilla source
 * and written as {@code w1window} lines; their keys are {@code w1 default <index>}. Every comparison holds as above, except
 * that the floor away from objects counts under the share limit of the orders (the vanilla patches of grass and flowers
 * reach into the neighbor chunks). The terrain of the windows against a reference written before a change of W1 stands in
 * for the golden terrain test W1 does not have (ZM-1); {@code -PdeterminismStepW1} lets the decorated columns of the
 * windows differ only on the plains, meadows and groves and in their reach (DR4-lite). {@code -Pscales=w1} runs only the
 * W1 windows.
 */
public final class DeterminismClientGameTest implements FabricClientGameTest {
	private static final String SEED = "20260927";
	/** Review of FA9, round 1 (DP-178): the spawn rule on and the animals placed at generation compared per area. */
	private static final boolean SPAWN_MOBS = Boolean.getBoolean("polishforests.determinism.spawnMobs");
	/** Lines of the comparison of the animals placed at generation ({@code -PdeterminismSpawnMobs}; test thread only). */
	private static final List<String> FAUNA_LINES = new ArrayList<>();
	/** Animals placed at generation in the areas of the fixed-order world 1, over all scales and modes. */
	private static long faunaTotal;
	/**
	 * North-west corners (blocks) of the areas: the river and Beskids areas of the stages test and (step V9) the sites
	 * oak_hornbeam_1 and fresh_pine_1 of the vertical slice ({@code slice_sites.txt}), where the procedural trees stand;
	 * step F1: the plot lowland_beech_natural_1 ({@code slice_plots.txt}), the chunk orders in the lowland beech forest (a
	 * reference from a build before F1 has no entry for it: no comparison with the reference there); step F2: the plot
	 * alder_carr_natural_1 (realistic) or alder_carr_managed_1 (gameplay, no natural carr plot there), the same for a
	 * reference from before F2; step F3: the plot upland_fir_natural_1 of each scale, the same for a reference from before
	 * F3; step F4: the plot bog_woodland_natural_1 of each scale, the same for a reference from before F4 (gameplay: the
	 * corner 40 blocks west of the plot, not 64, so 3 chunks lie between it and the oak_hornbeam area: the full chunks of
	 * that area decorate their neighbors 2 chunks out, which reached the bog area before its terrain hash); step F5: the
	 * floodplain forest of {@code ForestPerformance.FLOOD_SITE} (realistic: the plot elm_ash_natural_1; gameplay: a place of
	 * the willow-poplar and the elm-ash forest, no plot there), the same for a reference from before F5; step F6: the
	 * montane spruce forest of {@code ForestPerformance.MONTANE_SITE} (realistic: a place of the forest in the natural mode,
	 * no plot there; gameplay: the plot montane_spruce_managed_1), the same for a reference from before F6; review of F6,
	 * round 1: the lower edge of the dwarf pine scrub with the timberline and the montane spruce forest below it (the
	 * creeping dwarf pine of the planner at the chunk borders; corners found with seed {@value #SEED} on the habitat
	 * model, realistic: 180 of 256 sampled columns dwarf pine scrub, 68 of them in the timberline zone, 76 montane spruce;
	 * gameplay: 133, 23 and 123), the same for a reference from before that round; step TT1 (gameplay only, the realistic
	 * scale has no Tatras until TT5): the granite ridge of the High Tatras of the golden Tatra file
	 * ({@code golden_terrain_tatra.txt}, the massif nearest the origin, 91 km away), the same for a reference from before
	 * TT1. The other areas lie at most 34 km from the origin, outside the influence of every Tatra complex (KT-1,
	 * {@code TatraIsolationTest}), so the Tatras on in the gameplay preset change none of them. Step TT5: the realistic
	 * scale gets the same area (the granite ridge of set REALISTIC A of the golden Tatra file, the massif nearest the origin,
	 * 1182 km away; a reference from before TT5 has no entry for it); its other areas lie outside the influence of every
	 * realistic complex ({@code TatraIsolationTest#realisticTestPlacesLieOutsideTheTatras}), so the Tatras now on in the
	 * realistic preset change none of them. Step DR0 (docs/05-m3-drzewa.md, item 8): the corners moved to
	 * {@link TerrainBlocks#AREAS_REAL} and {@link TerrainBlocks#AREAS_GAMEPLAY}, and five areas appended for the forest
	 * groups without one (dry, moist and coastal pine forest, Carpathian beech forest, gray alder forest; checked by
	 * {@code DeterminismWindowsTest}); a reference from before DR0 has no entry for them.
	 */
	private static final int[][] AREAS_REAL = TerrainBlocks.AREAS_REAL;
	private static final int[][] AREAS_GAMEPLAY = TerrainBlocks.AREAS_GAMEPLAY;
	/** Names of the areas (step TT5: the same in both scales). */
	private static final String[] AREA_NAMES = TerrainBlocks.AREA_NAMES;
	/**
	 * Step DR-R of docs/05-m3-drzewa.md: a narrow run of a step whose world must not change: {@code -Psites=<name,...>}
	 * takes only the areas of these names ({@link #AREA_NAMES}, {@link W1Windows#NAMES}), {@code -Pmodes=natural} or
	 * {@code present_day} only the worlds of that mode; without them every area and both modes, as before. The keys of the
	 * areas stay, so the reference of a full run fits. An earlier area closer than {@link #NEAR_CHUNKS} to a chosen one is
	 * taken too: the chunks decorated around it reach the border of the chosen area, so without it the fixed order there is
	 * not the one of the full run (GAMEPLAY: oak_hornbeam, 3 chunks west of bog_woodland; 3 columns of the bog differed).
	 */
	private static final java.util.Set<String> ONLY = java.util.Set.copyOf(java.util.Arrays.asList(
			System.getProperty("polishforests.sites", "").split(",")));
	private static final String MODES = System.getProperty("polishforests.modes", "");

	/** Gap between two areas (chunks) under which the decoration around the earlier one can reach the later one. */
	private static final int NEAR_CHUNKS = 6;

	private static boolean leftOut(String area) {
		return !ONLY.equals(java.util.Set.of("")) && !ONLY.contains(area);
	}

	/** The areas of a set left out by {@code -Psites}; {@code corners} null: not known yet (W1 windows), chosen by name only. */
	private static boolean[] leftOut(String[] names, int @org.jspecify.annotations.Nullable [][] corners) {
		boolean[] out = new boolean[names.length];
		for (int b = names.length - 1; b >= 0; b--) {
			out[b] = leftOut(names[b]);
			// From the last area down, so that an area taken only for its neighbor brings its own earlier neighbors too.
			for (int c = b + 1; c < names.length && corners != null; c++) {
				if (out[b] && !out[c] && gapChunks(corners[b], corners[c]) < NEAR_CHUNKS) {
					PolishForests.LOG.info("[determinism] area {} taken too: next to {} and generated before it", names[b], names[c]);
					out[b] = false;
				}
			}
		}
		if (!ONLY.equals(java.util.Set.of(""))) {
			PolishForests.LOG.info("[determinism] areas taken: {}", java.util.stream.IntStream.range(0, names.length).filter(b -> !out[b])
					.mapToObj(b -> names[b]).toList());
		}
		return out;
	}

	/** Chunks between two areas along the axis on which they lie farther apart. */
	private static int gapChunks(int[] p, int[] q) {
		return Math.max(Math.abs((p[0] >> 4) - (q[0] >> 4)), Math.abs((p[1] >> 4) - (q[1] >> 4))) - SIZE;
	}

	private static boolean leftOut(boolean presentDay) {
		return MODES.contains(presentDay ? "natural" : "present_day") && !MODES.contains(presentDay ? "present_day" : "natural");
	}

	private static final int SIZE = 8;
	/** Distance from a chunk border (0 = edge column) used in the report of groups of differing columns. */
	static final int BORDER_BAND = 3;
	/**
	 * Largest share of decoration-window blocks that may differ between free-order generations, without the optimization
	 * pack (observed: at most 0.08% in S10, 0.001% since the free-order terrain is generated concurrently) and with it
	 * (C2ME, observed: at most 3.4% in S10 and 3.8% in round 1 of the review). Round 1 of the S10 review: separate limits, so
	 * that a regression of the mod's own decoration under concurrency does not hide behind the C2ME tolerance; the C2ME
	 * limit has about twice the observed maximum, because the share there follows the thread scheduling of C2ME (the exact
	 * criteria are the fixed order and the comparison with the reference file).
	 */
	static final double FREE_ORDER_TOLERANCE_PLAIN = 0.005;
	static final double FREE_ORDER_TOLERANCE_OPTIMIZATION = 0.08;
	/**
	 * Largest share of decoration-window blocks that may differ between the raster and the reversed order (step L1): every
	 * object that crosses a chunk border meets the other order. Measured in the second stage of L1 (both mod sets give the
	 * same share, the reversed order is one thread): at most 2.26% of the area (GAMEPLAY N river; the forests of the slice
	 * up to 1.42%, the Beskids 1.04%), so the limit is about twice that (the floor away from objects is exact anyway).
	 */
	static final double REVERSED_ORDER_TOLERANCE = 0.05;
	/** Most differing blocks above the ground written to the window file per comparison and area. */
	static final int WINDOW_DUMP_LIMIT = 4000;

	/** Comparison modes: exact (fixed order), order (free or reversed: exact floor, a share limit for the rest), report only. */
	private enum Mode {
		EXACT, ORDER, REPORT
	}

	/** Worlds per scale and mode: two in the fixed order, two in the free order, one in the reversed order. */
	private static final int WORLDS = 5;
	/** Ring of chunks around a free-order area that is also requested at TERRAIN (concurrent generation of the neighbors). */
	static final int TERRAIN_RING = 1;
	/** Height of the decoration window of a column (blocks) and its part below the terrain ground. */
	private static final int WINDOW = 56;
	private static final int WINDOW_BELOW = 8;
	/** Stable hashes of block states (used on the server thread only). */
	private static final Map<BlockState, Long> STATE_HASHES = new IdentityHashMap<>();
	/** State numbers of this run for the decoration window (server thread only). */
	private static final Map<BlockState, Integer> STATE_IDS = new IdentityHashMap<>();
	/** Hop blocks in the compared windows whose support does not hold them (round 1 of the F5 review: must be 0). */
	private static final java.util.concurrent.atomic.AtomicLong UNSUPPORTED_CLIMBERS = new java.util.concurrent.atomic.AtomicLong();
	/** Texts of block states for the block-by-block terrain (server thread only). */
	private static final Map<BlockState, String> STATE_TEXTS = new IdentityHashMap<>();

	@Override
	public void runTest(ClientGameTestContext context) {
		String mode = System.getProperty("polishforests.gametest", "all");
		if (!mode.equals("determinism") && !mode.equals("all")) {
			return;
		}
		List<String> unknown = TerrainBlocks.unknownAreas(System.getProperty("polishforests.sites", ""));
		if (!unknown.isEmpty()) {
			throw new AssertionError("-Psites: the determinism test has no area " + unknown + " (areas "
					+ String.join(", ", TerrainBlocks.AREA_NAMES) + "; W1 windows " + String.join(", ", W1Windows.NAMES) + ")");
		}
		String scales = System.getProperty("polishforests.scales", "");
		boolean optimization = FabricLoader.getInstance().getAllMods().stream()
				.anyMatch(m -> m.getMetadata().getId().startsWith("c2me"));
		String label = optimization ? "optimization" : "plain";
		double tolerance = optimization ? FREE_ORDER_TOLERANCE_OPTIMIZATION : FREE_ORDER_TOLERANCE_PLAIN;
		PolishForests.LOG.info("[determinism] mod set: {} ({} mods)", label, FabricLoader.getInstance().getAllMods().size());
		List<String> out = new ArrayList<>();
		List<String> failures = new ArrayList<>();
		UNSUPPORTED_CLIMBERS.set(0);
		FAUNA_LINES.clear();
		faunaTotal = 0;
		String dir = System.getProperty("polishforests.determinism.out", "");
		Path blocksFile = dir.isBlank() ? null : Path.of(dir, TerrainBlocks.blocksFileName(label));
		Path windowFile = dir.isBlank() ? null : Path.of(dir, label + "_window_diff.txt");
		boolean deep = Boolean.getBoolean("polishforests.determinism.deep") && !dir.isBlank();
		try (BufferedWriter blocks = blocksFile == null ? null : gzipWriter(blocksFile);
				BufferedWriter windowDump = windowFile == null ? null : Files.newBufferedWriter(windowFile, StandardCharsets.UTF_8)) {
			worlds(context, scales, tolerance, blocks, windowDump, deep ? Path.of(dir) : null, label, out, failures);
		} catch (IOException e) {
			throw new AssertionError("Cannot write the terrain block by block", e);
		}
		if (!dir.isBlank()) {
			try {
				Path file = Path.of(dir, label + ".txt");
				Files.createDirectories(file.getParent());
				Files.write(file, out, StandardCharsets.UTF_8);
				PolishForests.LOG.info("[determinism] column hashes written to {}", file);
				if (SPAWN_MOBS) {
					Path fauna = Path.of(dir, label + "_fauna.txt");
					Files.write(fauna, FAUNA_LINES, StandardCharsets.UTF_8);
					PolishForests.LOG.info("[determinism] animals placed at generation written to {}", fauna);
				}
			} catch (IOException e) {
				throw new AssertionError("Cannot write the determinism file", e);
			}
		}
		if (SPAWN_MOBS) {
			PolishForests.LOG.info("[determinism] animals placed at generation in the areas of world 1: {}", faunaTotal);
			if (faunaTotal == 0) {
				failures.add("-PdeterminismSpawnMobs: no animal placed at generation in any area (DP-178 check empty)");
			}
		}
		String reference = System.getProperty("polishforests.determinism.reference", "");
		if (!reference.isBlank()) {
			compareWithReference(Path.of(reference), out, blocksFile, label, failures);
		}
		PolishForests.LOG.info("[determinism] hop blocks without support in the windows: {}", UNSUPPORTED_CLIMBERS.get());
		if (UNSUPPORTED_CLIMBERS.get() > 0) {
			failures.add(UNSUPPORTED_CLIMBERS.get() + " hop blocks without support (round 1 of the F5 review)");
		}
		if (out.isEmpty()) {
			failures.add("no area of the names " + ONLY + " in the scales [" + scales + "] and modes [" + MODES + "]");
		}
		if (!failures.isEmpty()) {
			throw new AssertionError("Determinism: " + String.join("; ", failures));
		}
	}

	/**
	 * One set of {@link #WORLDS} worlds of one world type, scale and mode: its name in the log, the first two words of the
	 * keys of its areas in the hash files ({@code <scale> <mode>}), the infix of its deep files, the preset, the mode D,
	 * the names of the areas and their corners (null: found in each world, the W1 windows of step DR4a).
	 */
	private record WorldSet(String name, String keyPrefix, String fileKey, ResourceKey<WorldPreset> preset, boolean presentDay,
			String[] names, int @org.jspecify.annotations.Nullable [][] areas, boolean w1) {
	}

	/** The preset of the world type "Default + Polish Forests" (W1, step DR4a). */
	private static final ResourceKey<WorldPreset> W1_PRESET = ResourceKey.create(Registries.WORLD_PRESET,
			PolishForests.id("default_polish_forests"));

	/**
	 * Generates the worlds of the test and compares them with each other; the hashes go to {@code out}. Step DR4a: after the
	 * worlds of the type "Poland" (so that a reference written before DR4a still matches the block-by-block file area by
	 * area), the set of the W1 windows ({@link W1Windows}) when {@code scales} is blank or holds {@code w1}
	 * ({@code -Pscales=w1} runs only it).
	 */
	private static void worlds(ClientGameTestContext context, String scales, double tolerance, BufferedWriter blocks,
			BufferedWriter windowDump, Path deepDir, String label, List<String> out, List<String> failures) {
		for (PolandScale scale : PolandScale.values()) {
			if (!scales.isBlank() && !scales.contains(scale.getSerializedName())) {
				continue;
			}
			ResourceKey<WorldPreset> preset = ResourceKey.create(Registries.WORLD_PRESET,
					PolishForests.id(scale == PolandScale.REALISTIC ? "poland" : "poland_gameplay"));
			int[][] areas = scale == PolandScale.REALISTIC ? AREAS_REAL : AREAS_GAMEPLAY;
			for (boolean presentDay : new boolean[] {false, true}) {
				if (leftOut(presentDay)) {
					continue;
				}
				String mode = presentDay ? "present_day" : "natural";
				worldSet(context, new WorldSet(scale.getSerializedName() + " " + mode, scale.getSerializedName() + " " + mode,
						scale.getSerializedName() + "_" + mode, preset, presentDay, AREA_NAMES, areas, false), tolerance, blocks,
						windowDump, deepDir, label, out, failures);
			}
		}
		if (scales.isBlank() || scales.contains(W1Windows.SCALE)) {
			PolishForests.LOG.info("[determinism] W1 windows with the mod soils {} (step W1S)", W1_SOILS_OFF ? "off" : "on");
			worldSet(context, new WorldSet(W1Windows.SCALE + " " + W1Windows.MODE, W1Windows.SCALE + " " + W1Windows.MODE,
					W1Windows.SCALE + "_" + W1Windows.MODE, W1_PRESET, false, W1Windows.NAMES, null, true), tolerance, blocks,
					windowDump, deepDir, label, out, failures);
		}
	}

	/** Generates the {@link #WORLDS} worlds of one set and compares them with each other; the hashes go to {@code out}. */
	private static void worldSet(ClientGameTestContext context, WorldSet set, double tolerance, BufferedWriter blocks,
			BufferedWriter windowDump, Path deepDir, String label, List<String> out, List<String> failures) {
		String name = set.name();
		ResourceKey<WorldPreset> preset = set.preset();
		boolean presentDay = set.presentDay();
		String[] names = set.names();
		int count = names.length;
		// Step DR4a: the corners of the W1 windows are found in world 1 and must be found the same in every world.
		int[][][] corners = {set.areas()};
		boolean[] leftOut = leftOut(names, set.areas());
		Area[][] worlds = new Area[WORLDS][];
		FaunaArea[][] fauna = new FaunaArea[WORLDS][count];
		char[][] zones = new char[count][];
		String fileKey = set.fileKey();
		// Step C3 (KC-3, -PdeterminismStepHerbs): the columns whose planned plant is the nettle or the yellow iris,
		// recorded while world 1 is generated and decorated (from its creation, so no chunk of an area is missed).
		java.util.Set<Long> herbColumns = java.util.concurrent.ConcurrentHashMap.newKeySet();
		// Step FA8 (-PdeterminismStepAnthills): the columns of the sited anthills, recorded the same way.
		java.util.Set<Long> anthillColumns = java.util.concurrent.ConcurrentHashMap.newKeySet();
		for (int w = 0; w < WORLDS; w++) {
			boolean fixedOrder = w < 2 || w == 4;
			boolean reversed = w == 4;
			if (w == 0 && STEP_HERBS) {
				herbColumns.clear();
				pl.polishforests.worldgen.feature.ModFeatures.HERB_PLANS = (hx, hz) -> herbColumns.add(
						net.minecraft.world.level.ChunkPos.pack(hx, hz));
			}
			if (w == 0 && STEP_ANTHILLS) {
				anthillColumns.clear();
				pl.polishforests.worldgen.feature.ModFeatures.ANTHILL_PLANS = (hx, hz) -> anthillColumns.add(
						net.minecraft.world.level.ChunkPos.pack(hx, hz));
			}
			// DP-178 (-PdeterminismSpawnMobs): the animals placed at generation in this world, by chunk.
			Map<Long, List<String>> placed = new java.util.concurrent.ConcurrentHashMap<>();
			if (SPAWN_MOBS) {
				pl.polishforests.entity.spawn.FaunaSpawner.GENERATION_OBSERVER = (chunk, type, x, y, z, yaw, young) ->
						placed.computeIfAbsent(net.minecraft.world.level.ChunkPos.pack(chunk.x(), chunk.z()),
								k -> Collections.synchronizedList(new ArrayList<>())).add(
								net.minecraft.world.entity.EntityType.getKey(type) + " " + x + " " + y + " " + z + " " + yaw
										+ (young ? " young" : ""));
			}
			Path deepFile = deepDir != null && (w == 0 || w == 2 || w == 3)
					? deepDir.resolve(label + "_full_" + fileKey + "_w" + (w + 1) + ".txt.gz") : null;
			BufferedWriter full;
			try {
				full = deepFile == null ? null : gzipWriter(deepFile);
			} catch (IOException e) {
				throw new AssertionError("Cannot write " + deepFile, e);
			}
			try (TestSingleplayerContext sp = context.worldBuilder()
					.adjustSettings(ui -> select(ui, preset, presentDay)).create()) {
				if (SPAWN_MOBS) {
					// The consistent settings of the Fabric test world builder turn spawn_mobs off (FaunaCensus):
					// without turning it on, the spawn at generation places nothing (first run of the round: 0 animals).
					sp.getServer().runCommand("gamerule spawn_mobs true");
					sp.getServer().runCommand("gamerule polishforests:boar_rooting false");
				} else {
					sp.getServer().runCommand("gamerule spawn_mobs false");
				}
				sp.getServer().runCommand("gamemode spectator @a");
				if (set.w1()) {
					int[][] found = sp.getServer().computeOnServer(s -> w1Corners(s.overworld()));
					if (corners[0] == null) {
						corners[0] = found;
						for (int a = 0; a < found.length; a++) {
							PolishForests.LOG.info("[determinism] {} window {}: corner {} {}", name, names[a], found[a][0], found[a][1]);
						}
					} else if (!java.util.Arrays.deepEquals(corners[0], found)) {
						throw new AssertionError(name + ": world " + (w + 1) + " found the windows at "
								+ java.util.Arrays.deepToString(found) + ", world 1 at " + java.util.Arrays.deepToString(corners[0]));
					}
				}
				int[][] areas = corners[0];
				long t0 = System.nanoTime();
				worlds[w] = new Area[areas.length];
				for (int a = 0; a < areas.length; a++) {
					if (leftOut[a]) {
						continue;
					}
					int ox = areas[a][0] >> 4;
					int oz = areas[a][1] >> 4;
					long[] counters = set.w1() ? w1Counters() : null;
					Area terrain = fixedOrder ? sp.getServer().computeOnServer(s -> terrain(s.overworld(), ox, oz))
							: terrainConcurrently(sp, ox, oz, (long) w * 31 + a);
					String areaKey = set.keyPrefix() + " " + a;
					if (w == 0 && blocks != null) {
						sp.getServer().runOnServer(s -> writeTerrain(s.overworld(), ox, oz, areaKey, terrain.terrainHash(), blocks));
					}
					if (fixedOrder) {
						sp.getServer().runOnServer(s -> decorateInOrder(s.overworld(), ox, oz, reversed));
					} else {
						// Off the server thread getChunkFuture only queues the request, so all 64 chunks are generated at
						// once by the generation threads (on the server thread it would wait for each chunk in turn).
						ServerChunkCache cache = sp.getServer().computeOnServer(s -> s.overworld().getChunkSource());
						for (int cx = 0; cx < SIZE; cx++) {
							for (int cz = 0; cz < SIZE; cz++) {
								cache.getChunkFuture(ox + cx, oz + cz, ChunkStatus.FULL, true);
							}
						}
					}
					worlds[w][a] = sp.getServer().computeOnServer(s -> decorated(s.overworld(), ox, oz, terrain));
					if (counters != null) {
						PolishForests.LOG.info("[determinism] {}", w1CounterLine(name + " / " + names[a] + ", world " + (w + 1),
								counters, w1Counters()));
					}
					if (SPAWN_MOBS) {
						fauna[w][a] = FaunaArea.of(placed, ox, oz);
					}
					if (w == 0) {
						int ai = a;
						zones[a] = sp.getServer().computeOnServer(s -> stepZones(s.overworld(), ox, oz, worlds[0][ai]));
						if (STEP_HERBS) {
							herbZones(zones[a], ox, oz, herbColumns, 'N');
						}
						if (STEP_ANTHILLS) {
							herbZones(zones[a], ox, oz, anthillColumns, 'A');
						}
						if (STEP_UNDER_WOOD) {
							char[] zone = zones[a];
							sp.getServer().runOnServer(s -> underWoodZones(s.overworld(), ox, oz, worlds[0][ai], zone));
						}
						if (STEP_STANDS) {
							char[] zone = zones[a];
							sp.getServer().runOnServer(s -> standZones(s.overworld(), ox, oz, worlds[0][ai], zone, false));
						}
						if (STEP_YOUNG) {
							char[] zone = zones[a];
							sp.getServer().runOnServer(s -> standZones(s.overworld(), ox, oz, worlds[0][ai], zone, true));
						}
					}
					if (full != null) {
						sp.getServer().runOnServer(s -> writeTerrain(s.overworld(), ox, oz, areaKey, 0, full));
					}
				}
				PolishForests.LOG.info(String.format(Locale.ROOT, "[determinism] %s: world %d (%s order) generated in %.1f s",
						name, w + 1, reversed ? "reversed" : fixedOrder ? "fixed" : "free", (System.nanoTime() - t0) / 1e9));
			} finally {
				pl.polishforests.entity.spawn.FaunaSpawner.GENERATION_OBSERVER = null;
				if (w == 0) {
					pl.polishforests.worldgen.feature.ModFeatures.HERB_PLANS = null;
					pl.polishforests.worldgen.feature.ModFeatures.ANTHILL_PLANS = null;
				}
				if (full != null) {
					try {
						full.close();
					} catch (IOException e) {
						throw new AssertionError("Cannot write " + deepFile, e);
					}
				}
			}
		}
		int[][] areas = corners[0];
		// Step DR4a: in the W1 windows the vanilla features decorate (their patches of grass and flowers reach up to 7
		// blocks into the neighbor chunks and take the free places in the order the chunks come), so the floor away
		// from objects is not exact in another order there: it counts under the share limit of the orders.
		boolean exactFloor = !set.w1();
		for (int a = 0; a < areas.length; a++) {
			if (leftOut[a]) {
				continue;
			}
			String key = set.keyPrefix() + " " + a;
			int[] corner = areas[a];
			PolishForests.LOG.info("[determinism] {}", compare(name + " / " + names[a] + ", fixed order",
					worlds[0][a], worlds[1][a], Mode.EXACT, tolerance, exactFloor, corner, windowDump, failures));
			PolishForests.LOG.info("[determinism] {}", compare(name + " / " + names[a] + ", free order",
					worlds[2][a], worlds[3][a], Mode.ORDER, tolerance, exactFloor, corner, windowDump, failures));
			// Batch P1 (INT): in the W1 windows the reversed order is reported only. The vanilla features there (jungle trees
			// with vines, spruces with snow, ores) depend on the order of the chunks in vanilla itself: the first run gave
			// 5.6% of the blocks in the plains window (a jungle edge) and 4.6% in the grove, all in vanilla objects, ores and
			// snow, with the free order 0 (the order of a real game, which keeps its share limit).
			PolishForests.LOG.info("[determinism] {}", compare(name + " / " + names[a] + ", fixed against reversed order"
					+ (set.w1() ? " (W1: report only)" : ""), worlds[0][a], worlds[4][a], set.w1() ? Mode.REPORT : Mode.ORDER,
					REVERSED_ORDER_TOLERANCE, exactFloor, corner, windowDump, failures));
			PolishForests.LOG.info("[determinism] {}", compare(name + " / " + names[a] + ", fixed against free order "
					+ "(terrain exactly, decoration report only)", worlds[0][a], worlds[2][a], Mode.REPORT, tolerance, exactFloor,
					corner, windowDump, failures));
			if (SPAWN_MOBS) {
				compareFauna(name + " / " + names[a], key, fauna, a, failures);
			}
			if (set.w1()) {
				out.add(W1_WINDOW + key + " " + corner[0] + "," + corner[1]);
			}
			out.add("terrain " + key + " " + Long.toHexString(worlds[0][a].terrainHash()));
			out.add("decorated " + key + " " + worlds[0][a].decoratedHex());
			out.add(SURFACE + key + " " + worlds[0][a].surfaceHex());
			out.add(STEP_ZONE + key + " " + new String(zones[a]));
		}
		if (deepDir != null && ONLY.equals(java.util.Set.of(""))) {
			deepReport(name, deepDir.resolve(label + "_full_" + fileKey + "_w3.txt.gz"),
					deepDir.resolve(label + "_full_" + fileKey + "_w4.txt.gz"), worlds[2]);
		}
	}

	private static BufferedWriter gzipWriter(Path file) throws IOException {
		Files.createDirectories(file.getParent());
		return new BufferedWriter(new OutputStreamWriter(new GZIPOutputStream(Files.newOutputStream(file)), StandardCharsets.UTF_8));
	}

	/**
	 * Review of FA9, round 1 (DP-178): the animals placed at generation in the 8 × 8 chunks of an area, as the entries of
	 * {@code FaunaSpawner.GENERATION_OBSERVER} in chunk order (the entries of one chunk in the order of its spawn, which runs
	 * on one thread), with their count and a 64-bit FNV-1a hash.
	 */
	private record FaunaArea(int count, long hash, List<String> entries) {
		static FaunaArea of(Map<Long, List<String>> placed, int ox, int oz) {
			List<String> entries = new ArrayList<>();
			for (int cx = 0; cx < SIZE; cx++) {
				for (int cz = 0; cz < SIZE; cz++) {
					List<String> chunk = placed.get(net.minecraft.world.level.ChunkPos.pack(ox + cx, oz + cz));
					if (chunk != null) {
						synchronized (chunk) {
							for (String e : chunk) {
								entries.add((ox + cx) + "," + (oz + cz) + " " + e);
							}
						}
					}
				}
			}
			long h = 0xcbf29ce484222325L;
			for (String e : entries) {
				for (int i = 0; i < e.length(); i++) {
					h = (h ^ e.charAt(i)) * 0x100000001b3L;
				}
				h = (h ^ '\n') * 0x100000001b3L;
			}
			return new FaunaArea(entries.size(), h, entries);
		}

		/** Entries of this area missing in the other one (at most {@code limit}). */
		List<String> missingIn(FaunaArea other, int limit) {
			java.util.Set<String> theirs = new java.util.HashSet<>(other.entries);
			List<String> missing = new ArrayList<>();
			for (String e : entries) {
				if (!theirs.contains(e) && missing.size() < limit) {
					missing.add(e);
				}
			}
			return missing;
		}
	}

	/**
	 * DP-178: the animals placed at generation in area {@code a}: the two fixed-order worlds exactly (a difference fails), the
	 * fixed against the reversed order and the two free-order worlds as a report (their decoration near chunk borders may
	 * differ within the window limits, and the places of the spawn depend on the ground).
	 */
	private static void compareFauna(String name, String key, FaunaArea[][] fauna, int a, List<String> failures) {
		FaunaArea w1 = fauna[0][a];
		faunaTotal += w1.count();
		String fixed = fauna[0][a].hash() == fauna[1][a].hash() ? "same" : "DIFFERENT";
		String reversed = fauna[0][a].hash() == fauna[4][a].hash() ? "same" : "different";
		String free = fauna[2][a].hash() == fauna[3][a].hash() ? "same" : "different";
		String line = String.format(Locale.ROOT, "fauna %s animals %d/%d/%d/%d/%d hash %016x fixed %s reversed %s free %s", key,
				fauna[0][a].count(), fauna[1][a].count(), fauna[2][a].count(), fauna[3][a].count(), fauna[4][a].count(), w1.hash(),
				fixed, reversed, free);
		FAUNA_LINES.add(line);
		PolishForests.LOG.info("[determinism] {}: {}", name, line);
		if (!fixed.equals("same")) {
			failures.add(name + ": the animals placed at generation differ between the fixed-order worlds (only in world 1: "
					+ w1.missingIn(fauna[1][a], 3) + "; only in world 2: " + fauna[1][a].missingIn(w1, 3) + ")");
		}
		if (!reversed.equals("same")) {
			PolishForests.LOG.info("[determinism] {}: fixed against reversed order, only in fixed: {}; only in reversed: {}", name,
					w1.missingIn(fauna[4][a], 5), fauna[4][a].missingIn(w1, 5));
		}
	}

	private static BufferedReader gzipReader(Path file) throws IOException {
		return new BufferedReader(new InputStreamReader(new GZIPInputStream(Files.newInputStream(file)), StandardCharsets.UTF_8));
	}

	/**
	 * The terrain of the area (after TERRAIN, before FEATURES, the fixed-order world 1) block by block, for the report of
	 * differences between two mod sets ({@link TerrainBlocks}; {@code zcat} gives a text fit for a diff).
	 */
	private static void writeTerrain(ServerLevel level, int ox, int oz, String areaKey, long terrainHash, BufferedWriter out) {
		var source = level.getChunkSource();
		var at = new net.minecraft.core.BlockPos.MutableBlockPos();
		StringBuilder sb = new StringBuilder();
		try {
			out.write(TerrainBlocks.header(areaKey, terrainHash, level.getMinY(), level.getMaxY()));
			out.write('\n');
			for (int cx = 0; cx < SIZE; cx++) {
				for (int cz = 0; cz < SIZE; cz++) {
					ChunkAccess chunk = source.getChunk(ox + cx, oz + cz, ChunkStatus.TERRAIN, true);
					for (int x = 0; x < 16; x++) {
						for (int z = 0; z < 16; z++) {
							sb.setLength(0);
							sb.append(((ox + cx) << 4) + x).append(' ').append(((oz + cz) << 4) + z);
							BlockState last = null;
							for (int y = level.getMinY(); y <= level.getMaxY(); y++) {
								BlockState state = SeasonalProperties.neutral(chunk.getBlockState(at.set(x, y, z)));
								if (state != last) {
									sb.append(' ').append(y).append(':').append(STATE_TEXTS.computeIfAbsent(state, st -> st.toString().replace(' ', '_')));
									last = state;
								}
							}
							out.append(sb).append('\n');
						}
					}
				}
			}
		} catch (IOException e) {
			throw new AssertionError("Cannot write the terrain of " + areaKey, e);
		}
	}

	/** Terrain of the 8 × 8 chunks after TERRAIN, before FEATURES: one hash per column and the ground height. */
	private static Area terrain(ServerLevel level, int ox, int oz) {
		var source = level.getChunkSource();
		long[] terrain = new long[SIZE * SIZE * 256];
		int[] ground = new int[terrain.length];
		int[] floor = new int[terrain.length];
		for (int cx = 0; cx < SIZE; cx++) {
			for (int cz = 0; cz < SIZE; cz++) {
				ChunkAccess chunk = source.getChunk(ox + cx, oz + cz, ChunkStatus.TERRAIN, true);
				if (chunk.getPersistedStatus().isOrAfter(ChunkStatus.FEATURES)) {
					throw new AssertionError("Chunk " + (ox + cx) + ", " + (oz + cz) + " was decorated before the terrain hash");
				}
				hashColumns(chunk, terrain, (cx * SIZE + cz) * 256, null, null);
				for (int x = 0; x < 16; x++) {
					for (int z = 0; z < 16; z++) {
						int i = (cx * SIZE + cz) * 256 + x * 16 + z;
						ground[i] = chunk.getHeight(Heightmap.Types.WORLD_SURFACE_WG, x, z);
						// Step PD1 (B3-1 (b)): the bottom of the surface window of the comparison between mod sets.
						floor[i] = TerrainBlocks.surfaceWindowBottom(ground[i], chunk.getHeight(Heightmap.Types.OCEAN_FLOOR_WG, x, z));
					}
				}
			}
		}
		return new Area(terrain, ground, floor, null, null, null, null);
	}

	/**
	 * Terrain of a free-order area: the 8 × 8 chunks and a ring of {@link #TERRAIN_RING} around them requested at TERRAIN
	 * from the test thread all at once, in an order shuffled with {@code shuffle}, so the generation threads fill them
	 * concurrently and in any order; then, in one server task (no tick in between, so the request tickets stay), the server
	 * thread runs the chunk system's tasks until every request is done and hashes the terrain.
	 */
	private static Area terrainConcurrently(TestSingleplayerContext sp, int ox, int oz, long shuffle) {
		ServerChunkCache cache = sp.getServer().computeOnServer(s -> s.overworld().getChunkSource());
		List<int[]> order = new ArrayList<>();
		for (int cx = -TERRAIN_RING; cx < SIZE + TERRAIN_RING; cx++) {
			for (int cz = -TERRAIN_RING; cz < SIZE + TERRAIN_RING; cz++) {
				order.add(new int[] {ox + cx, oz + cz});
			}
		}
		Collections.shuffle(order, new Random(shuffle));
		List<CompletableFuture<ChunkResult<ChunkAccess>>> futures = new ArrayList<>();
		for (int[] c : order) {
			// Off the server thread getChunkFuture only queues the request (as for the free-order decoration below).
			futures.add(cache.getChunkFuture(c[0], c[1], ChunkStatus.TERRAIN, true));
		}
		return sp.getServer().computeOnServer(s -> {
			long deadline = System.nanoTime() + 600_000_000_000L;
			while (!futures.stream().allMatch(CompletableFuture::isDone)) {
				if (!cache.pollTask()) {
					LockSupport.parkNanos(200_000);
				}
				if (System.nanoTime() > deadline) {
					throw new AssertionError("Concurrent terrain of the area at chunk " + ox + ", " + oz + " not done in 600 s");
				}
			}
			for (CompletableFuture<ChunkResult<ChunkAccess>> f : futures) {
				if (f.join().orElse(null) == null) {
					throw new AssertionError("Concurrent terrain request failed: " + f.join().getError());
				}
			}
			return terrain(s.overworld(), ox, oz);
		});
	}

	/**
	 * Decoration in a fixed order: the area and its ring of neighbors (which light needs decorated) brought to FEATURES one
	 * chunk at a time in raster order, so every chunk is decorated after the same neighbors in every world; {@code reversed}
	 * the raster order backwards (step L1), so every chunk border meets the other order.
	 */
	private static void decorateInOrder(ServerLevel level, int ox, int oz, boolean reversed) {
		for (int i = -1; i <= SIZE; i++) {
			for (int j = -1; j <= SIZE; j++) {
				int cx = reversed ? SIZE - 1 - i : i;
				int cz = reversed ? SIZE - 1 - j : j;
				level.getChunkSource().getChunk(ox + cx, oz + cz, ChunkStatus.FEATURES, true);
			}
		}
	}

	/**
	 * The full chunks of the area (light and post-processing included, the post-processing run here): one hash per column, and the blocks of the
	 * decoration window ({@link #WINDOW_BELOW} below to {@link #WINDOW} − {@link #WINDOW_BELOW} above the terrain ground) as
	 * state numbers of this run, for the share of differing blocks.
	 */
	private static Area decorated(ServerLevel level, int ox, int oz, Area terrain) {
		long[] decorated = new long[SIZE * SIZE * 256];
		long[] surface = new long[decorated.length];
		int[] window = new int[decorated.length * WINDOW];
		boolean[] structure = new boolean[decorated.length];
		var pos = new net.minecraft.core.BlockPos.MutableBlockPos();
		Map<String, Integer> changed = new java.util.TreeMap<>();
		int unsupported = 0;
		for (int cx = 0; cx < SIZE; cx++) {
			for (int cz = 0; cz < SIZE; cz++) {
				ChunkAccess chunk = level.getChunkSource().getChunk(ox + cx, oz + cz, ChunkStatus.FULL, true);
				// Review of F1, round 1 (DP-127): the post-processing a chunk gets when it first ticks near a player (shape
				// updates of the marked positions: a floor plant left on a neighbor's erratic boulder goes, as the upper half of
				// a double plant without its lower half) runs here, so the blocks compared are the ones a player sees.
				if (chunk instanceof net.minecraft.world.level.chunk.LevelChunk full) {
					postProcess(level, full, changed);
				}
				int offset = (cx * SIZE + cz) * 256;
				hashColumns(chunk, decorated, offset, terrain.floor(), surface);
				for (int x = 0; x < 16; x++) {
					for (int z = 0; z < 16; z++) {
						int i = offset + x * 16 + z;
						int y0 = terrain.ground()[i] - WINDOW_BELOW;
						for (int k = 0; k < WINDOW; k++) {
							// Rule ZW-5 (step V13): the seasonal properties (the bilberry fruit) at their neutral value.
							BlockState state = SeasonalProperties.neutral(chunk.getBlockState(pos.set(x, y0 + k, z)));
							window[i * WINDOW + k] = STATE_IDS.computeIfAbsent(state, st -> STATE_IDS.size());
							// Round 1 of the F5 review: every hop the generation wrote holds on its support.
							if (state.getBlock() instanceof pl.polishforests.block.ClimberBlock && !state.canSurvive(level,
									new net.minecraft.core.BlockPos((ox + cx) * 16 + x, y0 + k, (oz + cz) * 16 + z))) {
								unsupported++;
							}
						}
					}
				}
			}
		}
		if (unsupported > 0) {
			pl.polishforests.PolishForests.LOG.info("[determinism] hop without support at chunk {} {}: {}", ox, oz, unsupported);
			UNSUPPORTED_CLIMBERS.addAndGet(unsupported);
		}
		if (!changed.isEmpty()) {
			pl.polishforests.PolishForests.LOG.info("[determinism] post-processing at chunk {} {}: changed blocks {}", ox, oz, changed);
		}
		// Stage 2 of F3: the columns near a structure piece (StructureReach), whose floor is the structure's.
		StructureReach reach = StructureReach.of(level, ox, oz, ox + SIZE - 1, oz + SIZE - 1);
		for (int i = 0; i < structure.length && !reach.isEmpty(); i++) {
			int c = i & 255;
			int chunk = i >> 8;
			structure[i] = reach.near((ox + chunk / SIZE) * 16 + (c >> 4), terrain.ground()[i], (oz + chunk % SIZE) * 16 + (c & 15));
		}
		return new Area(terrain.terrain(), terrain.ground(), terrain.floor(), decorated, surface, window, structure);
	}

	/**
	 * Runs the chunk's post-processing (the shape updates of its marked positions, as when it first ticks near a player) and
	 * counts the blocks it changed by pair of states. Review of F1, round 2 (DP-129): as {@code LevelChunk#postProcessGeneration}
	 * but without its fluid ticks. A marked fluid (an aquifer or a spring at a cave wall) would flow one step here, and with
	 * the optimization pack the same step leaves air (45 of the 51 differing columns of the Beskids REAL area, all a single
	 * flowing water or lava block); fluid flow is the work of the ticking world, which goes on after this, not of the
	 * generation compared here. The marked positions are then cleared and the vanilla method runs for the rest (the pending
	 * block entities).
	 */
	private static void postProcess(ServerLevel level, net.minecraft.world.level.chunk.LevelChunk chunk, Map<String, Integer> changed) {
		Map<net.minecraft.core.BlockPos, BlockState> before = new HashMap<>();
		it.unimi.dsi.fastutil.shorts.ShortList[] lists = chunk.getPostProcessing();
		for (int s = 0; s < lists.length; s++) {
			if (lists[s] == null) {
				continue;
			}
			for (short packed : lists[s]) {
				net.minecraft.core.BlockPos p = net.minecraft.world.level.chunk.ProtoChunk.unpackOffsetCoordinates(packed,
						chunk.getSectionYFromSectionIndex(s), chunk.getPos());
				before.put(p, chunk.getBlockState(p));
			}
		}
		for (int s = 0; s < lists.length; s++) {
			if (lists[s] == null) {
				continue;
			}
			for (short packed : lists[s]) {
				net.minecraft.core.BlockPos p = net.minecraft.world.level.chunk.ProtoChunk.unpackOffsetCoordinates(packed,
						chunk.getSectionYFromSectionIndex(s), chunk.getPos());
				BlockState state = chunk.getBlockState(p);
				if (state.getBlock() instanceof net.minecraft.world.level.block.LiquidBlock) {
					continue;
				}
				BlockState updated = net.minecraft.world.level.block.Block.updateFromNeighbourShapes(state, level, p);
				if (updated != state) {
					level.setBlock(p, updated, 276);
				}
			}
			lists[s].clear();
		}
		chunk.postProcessGeneration(level);
		before.forEach((p, state) -> {
			BlockState now = chunk.getBlockState(p);
			if (now != state) {
				changed.merge(blockName(state) + ">" + blockName(now), 1, Integer::sum);
			}
		});
	}

	/**
	 * One hash per column of all its blocks, bottom to top (an air-only section adds one marker instead of 4096 reads).
	 * Step PD1 (B3-1 (b)): with {@code floors}, also one hash per column of its surface window, from the column's
	 * {@code floors} entry (an absolute height) to the top, into {@code surfaceOut} (an air-only section that reaches into
	 * the window adds its marker).
	 */
	private static void hashColumns(ChunkAccess chunk, long[] out, int offset, int @org.jspecify.annotations.Nullable [] floors,
			long @org.jspecify.annotations.Nullable [] surfaceOut) {
		long[] h = new long[256];
		long[] w = floors == null || surfaceOut == null ? null : new long[256];
		LevelChunkSection[] sections = chunk.getSections();
		for (int s = 0; s < sections.length; s++) {
			LevelChunkSection section = sections[s];
			int baseY = net.minecraft.core.SectionPos.sectionToBlockCoord(chunk.getSectionYFromSectionIndex(s));
			if (section.hasOnlyAir()) {
				for (int i = 0; i < 256; i++) {
					h[i] = mix(h[i] ^ (0xA1A1_0000L + s));
					if (w != null && baseY + 15 >= floors[offset + i]) {
						w[i] = mix(w[i] ^ (0xA1A1_0000L + s));
					}
				}
				continue;
			}
			for (int y = 0; y < 16; y++) {
				for (int x = 0; x < 16; x++) {
					for (int z = 0; z < 16; z++) {
						BlockState state = SeasonalProperties.neutral(section.getBlockState(x, y, z));
						Long sh = STATE_HASHES.get(state);
						if (sh == null) {
							sh = stableHash(state.toString());
							STATE_HASHES.put(state, sh);
						}
						int i = x * 16 + z;
						h[i] = mix(h[i] ^ sh);
						if (w != null && baseY + y >= floors[offset + i]) {
							w[i] = mix(w[i] ^ sh);
						}
					}
				}
			}
		}
		System.arraycopy(h, 0, out, offset, 256);
		if (w != null) {
			System.arraycopy(w, 0, surfaceOut, offset, 256);
		}
	}

	/** A hash of the block state's text (block id and properties), the same in runs with different mod sets. */
	private static long stableHash(String text) {
		long h = 0xCBF2_9CE4_8422_2325L;
		for (int i = 0; i < text.length(); i++) {
			h = (h ^ text.charAt(i)) * 0x100_0000_01B3L;
		}
		return mix(h);
	}

	private static long mix(long z) {
		z = (z ^ (z >>> 30)) * 0xBF58_476D_1CE4_E5B9L;
		z = (z ^ (z >>> 27)) * 0x94D0_49BB_1331_11EBL;
		return z ^ (z >>> 31);
	}

	/**
	 * Terrain exactly; decorated columns exactly in the fixed order; in the free and the reversed order the floor away from
	 * objects exactly and the rest of the window within the tolerance (step L1); report only.
	 */
	/**
	 * Compares two generations of an area. {@code exactFloor} (every area of "Poland"): in an order comparison the floor
	 * away from objects has the limit 0; without it (the W1 windows, step DR4a) those differences count under the share
	 * limit like the rest and are reported by kind.
	 */
	private static String compare(String name, Area x, Area y, Mode mode, double tolerance, boolean exactFloor, int[] corner,
			BufferedWriter windowDump, List<String> failures) {
		int terrainDiff = differing(x.terrain, y.terrain);
		Diff d = Diff.of(x.decorated, y.decorated);
		int blocks = 0;
		int nonAir = 0;
		int air = STATE_IDS.getOrDefault(net.minecraft.world.level.block.Blocks.AIR.defaultBlockState(), -1);
		int[] chunkBlocks = new int[SIZE * SIZE];
		int[] chunkNonAir = new int[SIZE * SIZE];
		Map<String, Integer> pairs = new HashMap<>();
		Map<Integer, BlockState> states = new HashMap<>();
		STATE_IDS.forEach((st, id) -> states.put(id, st));
		for (int i = 0; i < x.window.length; i++) {
			if (x.window[i] != air || y.window[i] != air) {
				int chunk = i / WINDOW / 256;
				nonAir++;
				chunkNonAir[chunk]++;
				if (x.window[i] != y.window[i]) {
					blocks++;
					chunkBlocks[chunk]++;
					pairs.merge(blockName(states.get(x.window[i])) + "/" + blockName(states.get(y.window[i])), 1, Integer::sum);
				}
			}
		}
		// Step W1S2: a failing fixed order dumps its blocks too (x y z kind world 1 world 2), so the difference can be found.
		WindowDiff.Result kinds = mode == Mode.EXACT && d.count == 0 ? null
				: WindowDiff.of(x.window, y.window, x.ground, structureEither(x, y), classes(states), SIZE, WINDOW, WINDOW_BELOW,
						WINDOW_DUMP_LIMIT);
		int free = kinds == null || !exactFloor ? 0 : kinds.count(WindowDiff.Kind.FLOOR_FREE);
		// The share limit applies to everything but the free floor differences, which have their own limit 0 (step L1).
		double blockShare = nonAir == 0 ? 0 : (double) (blocks - free) / nonAir;
		double chunkShare = 0;
		for (int c = 0; c < chunkBlocks.length; c++) {
			chunkShare = Math.max(chunkShare, chunkNonAir[c] == 0 ? 0 : (double) chunkBlocks[c] / chunkNonAir[c]);
		}
		StringBuilder top = new StringBuilder();
		pairs.entrySet().stream().sorted((p, q) -> q.getValue() - p.getValue()).limit(4)
				.forEach(e -> top.append(top.isEmpty() ? "" : ", ").append(e.getKey()).append(' ').append(e.getValue()));
		String result = String.format(Locale.ROOT, "%s: terrain before FEATURES %d of %d columns differ; decorated %s; blocks of "
				+ "the decoration window: %d of %d non-air differ (%.3f%% without the free floor, worst chunk %.2f%%; most frequent: %s)",
				name, terrainDiff, x.terrain.length, d, blocks, nonAir, 100 * blockShare, 100 * chunkShare, top);
		if (kinds != null) {
			result += "; by kind: " + kindReport(kinds, states);
			dumpWindow(windowDump, name, corner, kinds, states);
		}
		if (terrainDiff > 0) {
			failures.add(name + ": terrain differs in " + terrainDiff + " columns");
		}
		if (mode == Mode.EXACT && d.count > 0 || mode == Mode.ORDER && blockShare > tolerance) {
			failures.add(String.format(Locale.ROOT, "%s: decorated %s, %.3f%% of the window blocks (limit %s)", name, d,
					100 * blockShare, mode == Mode.EXACT ? "0" : String.format(Locale.ROOT, "%.1f%%", 100 * tolerance)));
		}
		if (mode == Mode.ORDER && free > 0) {
			failures.add(String.format(Locale.ROOT, "%s: %d blocks of the forest floor away from objects differ (limit 0; %s)", name,
					free, kindReport(kinds, states)));
		}
		return result;
	}

	/**
	 * Class of each state number of this run for {@link WindowDiff}: wood, leaves, the vines that hang from the leaves and
	 * the mod's trunk blocks (trunks, root flares, roots) are objects; plants, litters and carpets are the floor.
	 */
	private static byte[] classes(Map<Integer, BlockState> states) {
		byte[] c = new byte[STATE_IDS.size()];
		for (int id = 0; id < c.length; id++) {
			BlockState st = states.get(id);
			c[id] = st == null ? WindowDiff.OTHER : windowClass(st);
		}
		return c;
	}

	static byte windowClass(BlockState st) {
		net.minecraft.world.level.block.Block block = st.getBlock();
		if (st.isAir()) {
			return WindowDiff.AIR;
		}
		// A vine (in the tag replaceable) is a part of the placeholder tree whose leave_vine decorator hangs it from the
		// crown, from beside a leaf down to 4 blocks lower: it follows its crown and stops at whatever it meets, like a crown at a
		// chunk border (second stage of L1: in the river area the only free-floor differences were vines and the plants
		// they met). Step F5: the hop on trunks and shrubs likewise (a part of its tree or shrub).
		if (st.is(net.minecraft.tags.BlockTags.LOGS) || st.is(net.minecraft.tags.BlockTags.LEAVES)
				|| block instanceof pl.polishforests.block.TrunkBlock || st.is(net.minecraft.world.level.block.Blocks.VINE)
				|| block instanceof pl.polishforests.block.ClimberBlock) {
			return WindowDiff.OBJECT;
		}
		if (block instanceof net.minecraft.world.level.block.VegetationBlock || block instanceof net.minecraft.world.level.block.CarpetBlock
				|| block instanceof net.minecraft.world.level.block.BigDripleafBlock
				|| block instanceof net.minecraft.world.level.block.BigDripleafStemBlock
				|| block instanceof net.minecraft.world.level.block.SugarCaneBlock || st.is(net.minecraft.tags.BlockTags.REPLACEABLE)) {
			return WindowDiff.FLOOR;
		}
		return WindowDiff.OTHER;
	}

	/** The columns near a structure piece in either generation (the pieces are the same; null when unknown). */
	private static boolean @org.jspecify.annotations.Nullable [] structureEither(Area x, Area y) {
		if (x.structure() == null || y.structure() == null) {
			return x.structure() != null ? x.structure() : y.structure();
		}
		boolean[] out = new boolean[x.structure().length];
		for (int i = 0; i < out.length; i++) {
			out[i] = x.structure()[i] || y.structure()[i];
		}
		return out;
	}

	/** Counts by kind, with the most frequent pairs of the free floor differences. */
	private static String kindReport(WindowDiff.Result kinds, Map<Integer, BlockState> states) {
		StringBuilder sb = new StringBuilder();
		for (WindowDiff.Kind k : WindowDiff.Kind.values()) {
			sb.append(sb.isEmpty() ? "" : ", ").append(k.name().toLowerCase(Locale.ROOT)).append(' ').append(kinds.count(k));
		}
		Map<String, Integer> pairs = new HashMap<>();
		for (WindowDiff.Block b : kinds.blocks()) {
			if (b.kind() == WindowDiff.Kind.FLOOR_FREE) {
				pairs.merge(stateName(states.get(b.ours())) + "/" + stateName(states.get(b.theirs())), 1, Integer::sum);
			}
		}
		if (!pairs.isEmpty()) {
			sb.append(" (free floor:");
			pairs.entrySet().stream().sorted((p, q) -> q.getValue() - p.getValue()).limit(4)
					.forEach(e -> sb.append(' ').append(e.getKey()).append(' ').append(e.getValue()));
			sb.append(')');
		}
		return sb.toString();
	}

	/** Block id without the namespace with its properties (the facing of a litter shows here). */
	private static String stateName(BlockState state) {
		if (state == null) {
			return "?";
		}
		String text = state.toString();
		int brace = text.indexOf('{');
		int colon = text.indexOf(':', Math.max(brace, 0));
		return (colon >= 0 ? text.substring(colon + 1) : text).replace("}", "").replace(' ', '_');
	}

	/** The differing blocks above the ground of one comparison (world coordinates, kind, both states). */
	private static void dumpWindow(BufferedWriter out, String name, int[] corner, WindowDiff.Result kinds,
			Map<Integer, BlockState> states) {
		if (out == null) {
			return;
		}
		try {
			out.write("# " + name + ": " + kinds.blocks().size() + " blocks above the underground (x y z kind first second)\n");
			for (WindowDiff.Block b : kinds.blocks()) {
				// Review of F1, round 1: the area starts at the chunk of its corner (the corners are not chunk-aligned).
				out.write(((corner[0] >> 4 << 4) + b.x()) + " " + b.y() + " " + ((corner[1] >> 4 << 4) + b.z()) + " "
						+ b.kind().name().toLowerCase(Locale.ROOT)
						+ " " + stateName(states.get(b.ours())) + " " + stateName(states.get(b.theirs())) + "\n");
			}
			out.flush();
		} catch (IOException e) {
			throw new AssertionError("Cannot write the window differences", e);
		}
	}

	/**
	 * Report of the full columns of the two free-order worlds (with {@code -PdeterminismDeep}, the question of the review of
	 * J2): per area the differing blocks under the decoration window, above it and in it, the columns with a difference
	 * under the window and the most frequent pairs of differing blocks under it.
	 */
	private static void deepReport(String name, Path first, Path second, Area[] areas) {
		Map<String, int[]> perArea = new java.util.LinkedHashMap<>();
		Map<String, Map<String, Integer>> pairs = new HashMap<>();
		Map<String, boolean[]> deepColumns = new HashMap<>();
		try (BufferedReader a = gzipReader(first); BufferedReader b = gzipReader(second)) {
			TerrainBlocks.compareColumns(a, b, (areaKey, area, column, x, yy, z, ours, theirs) -> {
				int ground = areas[area].ground()[column];
				int[] counts = perArea.computeIfAbsent(areaKey, k -> new int[4]);
				if (yy < ground - WINDOW_BELOW) {
					counts[0]++;
					deepColumns.computeIfAbsent(areaKey, k -> new boolean[SIZE * SIZE * 256])[column] = true;
					pairs.computeIfAbsent(areaKey, k -> new HashMap<>()).merge(TerrainBlocks.blockId(ours) + "/"
							+ TerrainBlocks.blockId(theirs), 1, Integer::sum);
				} else if (yy < ground - WINDOW_BELOW + WINDOW) {
					counts[1]++;
				} else {
					counts[2]++;
				}
			});
		} catch (IOException e) {
			throw new AssertionError("Cannot compare " + first + " with " + second, e);
		}
		perArea.forEach((key, counts) -> {
			boolean[] cols = deepColumns.get(key);
			int n = 0;
			if (cols != null) {
				for (boolean c : cols) {
					n += c ? 1 : 0;
				}
			}
			StringBuilder top = new StringBuilder();
			pairs.getOrDefault(key, Map.of()).entrySet().stream().sorted((p, q) -> q.getValue() - p.getValue()).limit(8)
					.forEach(e -> top.append(top.isEmpty() ? "" : ", ").append(e.getKey()).append(' ').append(e.getValue()));
			PolishForests.LOG.info(String.format(Locale.ROOT, "[determinism] %s / area %s, free order, full columns: under the window %d "
					+ "blocks in %d columns (%.2f%%), in the window %d, above it %d; under the window most frequent: %s", name, key,
					counts[0], n, 100.0 * n / (SIZE * SIZE * 256), counts[1], counts[2], top));
		});
	}

	/** Block id without the namespace, with the properties that differ most often (leaf distance, waterlogging). */
	private static String blockName(BlockState state) {
		if (state == null) {
			return "?";
		}
		String id = net.minecraft.core.registries.BuiltInRegistries.BLOCK.getKey(state.getBlock()).getPath();
		if (state.hasProperty(net.minecraft.world.level.block.state.properties.BlockStateProperties.DISTANCE)) {
			id += "@" + state.getValue(net.minecraft.world.level.block.state.properties.BlockStateProperties.DISTANCE);
		}
		return id;
	}

	private static int differing(long[] a, long[] b) {
		int n = 0;
		for (int i = 0; i < a.length; i++) {
			if (a[i] != b[i]) {
				n++;
			}
		}
		return n;
	}

	/**
	 * Comparison with a file written by another run: exact with the same mod set, and between two mod sets (decision J1-q) a
	 * report of the differing blocks that fails only above the tolerance of {@link TerrainBlocks}.
	 */
	private static void compareWithReference(Path file, List<String> out, Path blocksFile, String label, List<String> failures) {
		Map<String, String> ref = new HashMap<>();
		try {
			for (String line : Files.readAllLines(file, StandardCharsets.UTF_8)) {
				int i = line.lastIndexOf(' ');
				ref.put(line.substring(0, i), line.substring(i + 1));
			}
		} catch (IOException e) {
			throw new AssertionError("Cannot read the determinism reference " + file, e);
		}
		String refName = file.getFileName().toString();
		boolean otherSet = TerrainBlocks.isOtherModSet(refName, label);
		Map<String, TerrainBlocks.AreaDiff> blocks = otherSet ? blockDifferences(file, blocksFile, refName) : Map.of();
		// Step C1 (KC-3): with -PdeterminismStepSoil a step that changes only the soil top of the Tatras (the scree and turf
		// clumps of the subnival belt) may change the terrain of an area that lies wholly in the zone T against the build
		// before it, but only by swaps of soil top blocks near the column top (TerrainBlocks.compareSoil); anything else
		// fails as before.
		boolean stepSoil = Boolean.getBoolean("polishforests.determinism.stepSoil")
				&& Boolean.getBoolean("polishforests.determinism.stepZones") && !otherSet;
		Map<String, TerrainBlocks.SoilDiff> soil = stepSoil ? soilDifferences(file, blocksFile, refName) : Map.of();
		int areas = 0;
		int differing = 0;
		int worst = 0;
		int worstColumns = 0;
		int worstWhole = 0;
		int worstBelow = 0;
		int knownAreas = 0;
		Map<String, String> zones = new HashMap<>();
		Map<String, String> ours = new HashMap<>();
		for (String line : out) {
			int i = line.lastIndexOf(' ');
			ours.put(line.substring(0, i), line.substring(i + 1));
			if (line.startsWith(STEP_ZONE)) {
				zones.put(line.substring(STEP_ZONE.length(), i), line.substring(i + 1));
			}
		}
		for (String line : out) {
			int i = line.lastIndexOf(' ');
			String key = line.substring(0, i);
			if (key.startsWith(STEP_ZONE)) {
				continue;
			}
			String other = ref.get(key);
			if (key.startsWith(W1_WINDOW)) {
				// Step DR4a: the hashes of a W1 window compare only with a reference whose window lies in the same place.
				if (other == null) {
					PolishForests.LOG.warn("[determinism] reference {} has no entry {} (written before step DR4a?)", file, key);
				} else if (!other.equals(line.substring(i + 1))) {
					failures.add(label + " vs " + refName + ": " + key + " lies at " + line.substring(i + 1) + ", in the reference at "
							+ other + " (the search of the W1 windows changed; write the reference with this build)");
				} else {
					PolishForests.LOG.info("[determinism] {} vs {}: {} at {}, as in the reference", label, refName, key, other);
				}
				continue;
			}
			if (key.startsWith(SURFACE)) {
				// Step PD1 (B3-1 (b)): within one mod set the whole columns are compared exactly below, so the surface windows
				// add nothing; between two mod sets the limit of decorated columns holds in the surface window only.
				if (!otherSet) {
					continue;
				}
				String area = key.substring(SURFACE.length());
				String wholeOurs = ours.get("decorated " + area);
				String wholeTheirs = ref.get("decorated " + area);
				if (W1Windows.isW1(area) && (other == null || wholeTheirs == null)) {
					// Step DR4a: a reference written before the W1 windows has no entries for them; a warning, as within one mod set.
					PolishForests.LOG.warn("[determinism] reference {} has no entry {} (written before step DR4a?)", file, key);
					continue;
				}
				if (other == null || wholeOurs == null || wholeTheirs == null) {
					failures.add(label + " vs " + refName + ": " + key + " has no surface window hashes in the reference (written "
							+ "before step PD1?); write the reference with this build");
					continue;
				}
				TerrainBlocks.DecorationSplit split = TerrainBlocks.splitDecoration(Area.parseHex(wholeOurs), Area.parseHex(wholeTheirs),
						Area.parseHex(line.substring(i + 1)), Area.parseHex(other));
				Diff d = Diff.of(Area.parseHex(line.substring(i + 1)), Area.parseHex(other));
				PolishForests.LOG.info("[determinism] {} vs {}: {} {}; surface window {}", label, refName, key, split.report(), d);
				worstColumns = Math.max(worstColumns, split.surface());
				worstWhole = Math.max(worstWhole, split.whole());
				worstBelow = Math.max(worstBelow, split.belowOnly());
				if (!split.withinTolerance()) {
					failures.add(label + " vs " + refName + ": " + key + " " + split.report());
				}
				continue;
			}
			if (key.startsWith("decorated ") && other != null && zones.containsKey(key.substring("decorated ".length()))) {
				long[] oursHash = Area.parseHex(line.substring(i + 1));
				long[] theirs = Area.parseHex(other);
				String zone = zones.get(key.substring("decorated ".length()));
				if (W1Windows.isW1(key.substring("decorated ".length()))) {
					PolishForests.LOG.info("[determinism] {} vs {}: {} differences by zone of the W1 window: {}", label, refName, key,
							w1ZoneReport(oursHash, theirs, zone));
					if (STEP_W1 && !otherSet) {
						// Step DR4a (for DR4-lite): only the vanilla biomes DR4-lite changes and their reach may differ.
						int away = 0;
						for (int c = 0; c < oursHash.length && c < zone.length(); c++) {
							away += "WEf".indexOf(zone.charAt(c)) < 0 && oursHash[c] != theirs[c] ? 1 : 0;
						}
						if (away > 0) {
							failures.add(label + " vs " + refName + ": " + key + " differs in " + away + " columns away from the "
									+ "plains, meadows and groves and their reach (-PdeterminismStepW1)");
						}
						continue;
					}
				} else {
					PolishForests.LOG.info("[determinism] {} vs {}: {} differences by zone of the steps F: {}", label, refName, key,
							zoneReport(oursHash, theirs, zone));
				}
				// Batch Q2: the W1 windows have no zone of a step flag (their decoration changes with the steps DR4a, DR4R), so
				// with a step flag they are judged by KF-3 below (differences only outside the zone '.').
				if ((STEP_HERBS || STEP_ANTHILLS || STEP_UNDER_WOOD || STEP_STANDS || STEP_YOUNG) && Boolean.getBoolean("polishforests.determinism.stepZones")
						&& !otherSet && !W1Windows.isW1(key.substring("decorated ".length()))) {
					// Step C3 (KC-3): against the build before the step the decoration may differ only in the columns whose
					// planned plant is the nettle or the yellow iris (zone N), in the forests of the steps F as anywhere else.
					// Step FA8: with -PdeterminismStepAnthills only in the columns of the sited anthills (zone A). Step PD1
					// (B3-5 (b)): with -PdeterminismStepUnderWood only where a one-block nettle or iris stands under leaves or
					// a log (zone U).
					// Step DR1 (KD-3, -PdeterminismStepStands): only in the forests whose tree stand palette has composition types
					// or the larch admixture, their blend belts and the reach of their crowns (zone S).
					char allowed = STEP_YOUNG ? 'Y' : STEP_STANDS ? 'S' : STEP_UNDER_WOOD ? 'U' : STEP_ANTHILLS ? 'A' : 'N';
					int away = 0;
					for (int c = 0; c < oursHash.length && c < zone.length(); c++) {
						away += zone.charAt(c) != allowed && oursHash[c] != theirs[c] ? 1 : 0;
					}
					if (away > 0) {
						failures.add(label + " vs " + refName + ": " + key + " differs in " + away + (STEP_YOUNG
								? " columns away from the young stages (clearcut, plantation, thicket) of the managed stands and the reach "
								+ "of their crowns (KD-3 of step DR3)"
								: STEP_STANDS
								? " columns away from the forests with composition types or the larch admixture (KD-3 of step DR1)"
								: STEP_UNDER_WOOD
								? " columns away from the one-block nettle and iris under leaves or a log (step PD1)"
								: STEP_ANTHILLS ? " columns away from the anthill columns (step FA8)"
								: " columns away from the nettle and iris columns (KC-3 of step C3)"));
					}
					continue;
				}
				if (Boolean.getBoolean("polishforests.determinism.stepZones") && !otherSet) {
					// KF-3: against the build before a step F the decoration may differ only in the zones of its forests.
					int elsewhere = 0;
					for (int c = 0; c < oursHash.length && c < zone.length(); c++) {
						elsewhere += zone.charAt(c) == '.' && oursHash[c] != theirs[c] ? 1 : 0;
					}
					if (elsewhere > 0) {
						failures.add(label + " vs " + refName + ": " + key + " differs in " + elsewhere
								+ " columns away from the forests of the steps F (KF-3)");
					}
					continue;
				}
			}
			if (other == null) {
				PolishForests.LOG.warn("[determinism] reference {} has no entry {}", file, key);
				continue;
			}
			if (key.startsWith("terrain ")) {
				areas++;
				boolean same = other.equals(line.substring(i + 1));
				if (!same && stepSoil) {
					String areaKey = key.substring("terrain ".length());
					String zone = zones.get(areaKey);
					boolean tatra = zone != null && !zone.isEmpty() && zone.chars().allMatch(ch -> ch == 'T');
					TerrainBlocks.SoilDiff diff = soil.get(areaKey);
					boolean fromReference = diff != null && diff.referenceHash().equals(other);
					PolishForests.LOG.info("[determinism] {} vs {}: {} DIFFERENT, soil step (C1): area wholly in zone T {}; {}", label,
							refName, key, tatra, fromReference ? diff.report() : "no block-by-block comparison with this reference");
					if (!tatra || !fromReference || diff.outside() > 0) {
						failures.add(label + " vs " + refName + ": " + key + " differs " + (!tatra ? "outside the zone T"
								: !fromReference ? "and the block-by-block file next to the reference is missing or from another run"
								: "by blocks other than the soil top swaps of the step (" + diff.outside() + ")"));
					}
					continue;
				}
				if (same || !otherSet) {
					PolishForests.LOG.info("[determinism] {} vs {}: {} {}", label, refName, key, same ? "identical" : "DIFFERENT");
					if (!same) {
						failures.add(label + " vs " + refName + ": " + key + " differs");
					}
					continue;
				}
				differing++;
				String areaKey = key.substring("terrain ".length());
				TerrainBlocks.AreaDiff diff = blocks.get(areaKey);
				if (diff == null || !diff.referenceHash().equals(other)) {
					failures.add(label + " vs " + refName + ": " + key + " differs and the block-by-block file next to the reference "
							+ (diff == null ? "does not have it" : "is from another run"));
					continue;
				}
				// Step PD1 (B3-1 (a)): the known areas of TerrainBlocks.KNOWN_TERRAIN have their own limit, any other the J1-q one.
				TerrainBlocks.KnownTerrain known = TerrainBlocks.known(areaKey, AREA_NAMES);
				int limit = TerrainBlocks.terrainLimit(areaKey, AREA_NAMES);
				knownAreas += known != null ? 1 : 0;
				worst = Math.max(worst, known == null ? diff.blocks() : 0);
				PolishForests.LOG.info("[determinism] {} vs {}: {} {}{}", label, refName, key, diff.report(limit),
						known == null ? "" : " (known area, " + known.observed() + " observed: " + known.why() + ")");
				if (!diff.withinTolerance(limit)) {
					failures.add(label + " vs " + refName + ": " + key + " " + diff.report(limit) + (known == null
							? " (not a known area of TerrainBlocks.KNOWN_TERRAIN)" : " (known area: more than its limit)"));
				}
			} else {
				Diff d = Diff.of(Area.parseHex(line.substring(i + 1)), Area.parseHex(other));
				// Step PD1 (B3-1 (b)): between two mod sets the whole columns are a report; their limit is in the surface
				// windows above.
				PolishForests.LOG.info("[determinism] {} vs {}: {} {}{}", label, refName, key, d, otherSet ? " (whole column, report)" : "");
				if (!otherSet && d.count > 0) {
					failures.add(label + " vs " + refName + ": " + key + " " + d);
				}
			}
		}
		if (otherSet) {
			PolishForests.LOG.info(String.format(Locale.ROOT, "[determinism] mod sets report, %s vs %s: terrain of %d of %d areas differs, "
					+ "at most %d blocks per area outside the known areas (limit %d), %d comparisons of known areas %s; decorated "
					+ "at most %d columns per area in the surface window (limit %d), in the whole column at most %d, only under the "
					+ "window at most %d (report)", label, refName, differing, areas, worst, TerrainBlocks.TERRAIN_TOLERANCE_BLOCKS,
					knownAreas, TerrainBlocks.KNOWN_TERRAIN.stream().map(k -> k.scale() + " " + k.area() + " " + k.observed() + " (limit "
							+ k.limit() + ")").toList(), worstColumns, TerrainBlocks.DECORATED_TOLERANCE_COLUMNS, worstWhole, worstBelow));
		}
	}

	/**
	 * Prefix of the lines of the zones of the forests of the steps F (KF-3, step F1): per column of an area of the fixed-order
	 * world 1 {@code F} in such a forest (the forests of {@link ForestBlend#FORESTS} after the transect, the step's own and
	 * the earlier steps'), {@code B} in their belt ({@code ForestBlend} share above 0) or within {@value #STEP_REACH} blocks
	 * of an F or B column inside the area (the ramp of {@code Ecotone}, the crowns); step F4: {@code H} on the open habitats
	 * whose decoration a step F changed ({@link #STEP_OPEN}: the single planner trees and the plants of the heath and the
	 * raised bog, the fringe the heath shares with the gray dune; step F5: the osier scrub and the zones of the riverside
	 * willows and the osier scrub along the rivers, {@link #STEP_OPEN_ZONES}; step F6: the timberline) or within
	 * {@value #STEP_REACH} blocks of them; step F6: {@code R} in the forests of the transect (the slice forests, whose
	 * understory and mantles have the planner's rowan of step F6 in place of the thin placeholder) or within
	 * {@value #STEP_REACH} blocks of them; step F7: {@code M} on the habitats with trees outside the forest and the osier of
	 * the bars ({@link #STEP_OUTSIDE}, {@link #STEP_OUTSIDE_ZONES}: the single trees of the meadows, the tree rows of mode D,
	 * the alders on the lake shores, the osier of the point and gravel bars and the willow carr) or within
	 * {@value #STEP_REACH} blocks of them; step TT1: {@code T} in the influence of a Tatra complex; {@code .} elsewhere. Not compared; the comparison with a reference of the build before the step reports the differing decorated
	 * columns by zone.
	 */
	private static final String STEP_ZONE = "stepzone ";
	/**
	 * Step C3 (KC-3): {@code -PdeterminismStepHerbs} (with {@code -PdeterminismStepZones}) marks the columns whose planned
	 * plant is the nettle or the yellow iris, one-block or tall, as zone {@code N} (over any other zone; recorded through
	 * {@code ModFeatures.HERB_PLANS} in world 1), and against the reference of the build before the step only those columns
	 * may differ.
	 */
	private static final boolean STEP_HERBS = Boolean.getBoolean("polishforests.determinism.stepHerbs");
	/**
	 * Step FA8: {@code -PdeterminismStepAnthills} (with {@code -PdeterminismStepZones}) marks the columns of the sited
	 * anthills as zone {@code A} (recorded through {@code ModFeatures.ANTHILL_PLANS} in world 1), and against the reference
	 * of the build before the step only those columns may differ.
	 */
	private static final boolean STEP_ANTHILLS = Boolean.getBoolean("polishforests.determinism.stepAnthills");
	/**
	 * Step PD1 (B3-5 (b)): {@code -PdeterminismStepUnderWood} (with {@code -PdeterminismStepZones}) marks the columns of
	 * world 1 in whose decoration window a one-block nettle or iris stands under leaves or a log as zone {@code U}, and
	 * against the reference of the build before the step only those columns may differ (the tall herbs that turned into the
	 * one-block form; in the build before, those columns had no herb there).
	 */
	private static final boolean STEP_UNDER_WOOD = Boolean.getBoolean("polishforests.determinism.stepUnderWood");
	/**
	 * Step DR1 of docs/05-m3-drzewa.md (KD-3): {@code -PdeterminismStepStands} (with {@code -PdeterminismStepZones}) marks as
	 * zone {@code S} (over any other zone) the columns of the forests whose tree stand palette has composition types of the
	 * managed stands or the larch admixture ({@link #STEP_STANDS_FORESTS}), of their blend belts, and within
	 * {@value #STEP_REACH} blocks of them; against the reference of the build before the step only those columns may differ.
	 */
	private static final boolean STEP_STANDS = Boolean.getBoolean("polishforests.determinism.stepStands");
	/**
	 * Step DR3 of docs/05-m3-drzewa.md (KD-3): {@code -PdeterminismStepYoung} (with {@code -PdeterminismStepZones}) marks as
	 * zone {@code Y} (over any other zone) the columns of the young stages of the managed stands (clearcut, plantation,
	 * thicket: {@code ForestStandMap.youngStage} not null) and the columns within {@value #STEP_REACH} blocks of them (the
	 * crowns of the felled canopy and of the mantle reach over the stand edge); against the reference of the build before the
	 * step only those columns may differ. The young stages grow in every managed forest with layered rules, not only in the
	 * forests of zone {@code S}, so the zone of DR1 does not fit.
	 */
	private static final boolean STEP_YOUNG = Boolean.getBoolean("polishforests.determinism.stepYoung");
	/**
	 * Step DR1: the forests whose rules of the generated {@code tree_stand} palette have {@code compositions} or an
	 * {@code admixture} (the birch stands of the fresh, mixed and moist pine forest and of the mixed forest, the pine and
	 * planted spruce stands of mode D, the larch of the mixed pine, mixed, oak-hornbeam, lowland beech, upland fir and
	 * Carpathian beech forests).
	 */
	private static final pl.polishforests.worldgen.habitat.HabitatBiome[] STEP_STANDS_FORESTS = {
			pl.polishforests.worldgen.habitat.HabitatBiome.FRESH_PINE_FOREST, pl.polishforests.worldgen.habitat.HabitatBiome.MOIST_PINE_FOREST,
			pl.polishforests.worldgen.habitat.HabitatBiome.MIXED_PINE_FOREST, pl.polishforests.worldgen.habitat.HabitatBiome.MIXED_FOREST,
			pl.polishforests.worldgen.habitat.HabitatBiome.OAK_HORNBEAM_FOREST, pl.polishforests.worldgen.habitat.HabitatBiome.LOWLAND_BEECH_FOREST,
			pl.polishforests.worldgen.habitat.HabitatBiome.UPLAND_FIR_FOREST, pl.polishforests.worldgen.habitat.HabitatBiome.MONTANE_BEECH_FOREST};
	/**
	 * Step PD1 (B3-1 (b)): prefix of the lines of the surface window hashes of the decorated columns (world 1), compared
	 * only between two mod sets ({@link TerrainBlocks#splitDecoration}).
	 */
	private static final String SURFACE = "surface ";
	/**
	 * Step DR4a: prefix of the lines of the corners of the W1 windows ({@code w1window w1 default <index> <x>,<z>}); against a
	 * reference that has them they must be the same (else the windows moved and the hashes are not comparable).
	 */
	private static final String W1_WINDOW = "w1window ";
	/**
	 * Step DR4a: {@code -PdeterminismStepW1} lets the decorated columns of the W1 windows differ from a reference of the same
	 * mod set only in the zones {@code W}, {@code E} and {@code f} of {@link #w1Zones} (DR4-lite: the trees of the planner on
	 * the plains and the meadows, the grove); the terrain of the windows and every area of "Poland" stay exact.
	 */
	private static final boolean STEP_W1 = Boolean.getBoolean("polishforests.determinism.stepW1");

	/**
	 * Step PD1 (B3-5 (b)): marks as zone {@code U} the columns of an area (world 1, decorated and post-processed) in whose
	 * decoration window a one-block nettle or yellow iris stands right under leaves or a log.
	 */
	private static void underWoodZones(ServerLevel level, int ox, int oz, Area area, char[] zone) {
		net.minecraft.world.level.block.Block nettle = pl.polishforests.block.ModBlocks.ground(pl.polishforests.block.GroundPlant.NETTLE);
		net.minecraft.world.level.block.Block iris = pl.polishforests.block.ModBlocks.ground(pl.polishforests.block.GroundPlant.YELLOW_IRIS);
		var pos = new net.minecraft.core.BlockPos.MutableBlockPos();
		for (int cx = 0; cx < SIZE; cx++) {
			for (int cz = 0; cz < SIZE; cz++) {
				ChunkAccess chunk = level.getChunkSource().getChunk(ox + cx, oz + cz, ChunkStatus.FULL, true);
				for (int x = 0; x < 16; x++) {
					for (int z = 0; z < 16; z++) {
						int i = (cx * SIZE + cz) * 256 + x * 16 + z;
						int y0 = area.ground()[i] - WINDOW_BELOW;
						BlockState below = chunk.getBlockState(pos.set(x, y0, z));
						for (int k = 1; k < WINDOW; k++) {
							BlockState here = chunk.getBlockState(pos.set(x, y0 + k, z));
							if ((below.is(nettle) || below.is(iris)) && pl.polishforests.block.SeasonalTallHerbBlock.woodOver(here)) {
								zone[i] = 'U';
								break;
							}
							below = here;
						}
					}
				}
			}
		}
	}

	/**
	 * Step DR1 (KD-3): marks as zone {@code S} (over any other zone) the columns of an area in a forest of
	 * {@link #STEP_STANDS_FORESTS} or in its blend belt, and within {@value #STEP_REACH} blocks (Chebyshev) of them. Step DR3
	 * ({@code young}): marks as zone {@code Y} the columns of the young stages of the stand map and their reach instead.
	 */
	private static void standZones(ServerLevel level, int ox, int oz, Area area, char[] zone, boolean young) {
		if (!(level.getChunkSource().getGenerator() instanceof PolandChunkGenerator gen)) {
			return;
		}
		ForestBlend blend = gen.forestBlend(level.getSeed());
		var stands = gen.standMap(level.getSeed());
		int[] indices = new int[STEP_STANDS_FORESTS.length];
		for (int f = 0; f < indices.length; f++) {
			indices[f] = java.util.Arrays.asList(ForestBlend.FORESTS).indexOf(STEP_STANDS_FORESTS[f]);
		}
		int side = SIZE * 16;
		float[] s = new float[ForestBlend.FORESTS.length + 1];
		boolean[] flagged = new boolean[side * side];
		for (int cx = 0; cx < SIZE; cx++) {
			for (int cz = 0; cz < SIZE; cz++) {
				ForestBlend.Field field = blend.field(ox + cx, oz + cz);
				for (int x = 0; x < 16; x++) {
					for (int z = 0; z < 16; z++) {
						int i = (cx * SIZE + cz) * 256 + x * 16 + z;
						int wx = ((ox + cx) << 4) + x;
						int wz = ((oz + cz) << 4) + z;
						var biome = level.getBiome(new net.minecraft.core.BlockPos(wx, area.ground()[i], wz));
						field.at(wx, wz, s);
						boolean hit = false;
						if (young) {
							hit = stands.youngStage(wx, wz) != null;
						}
						for (int f = 0; f < indices.length && !hit && !young; f++) {
							hit = biome.is(pl.polishforests.worldgen.chunk.ModBiomeKeys.key(STEP_STANDS_FORESTS[f])) || s[indices[f]] > 0;
						}
						flagged[(cx * 16 + x) * side + cz * 16 + z] = hit;
					}
				}
			}
		}
		int w = side + 1;
		int[] sum = new int[w * w];
		for (int x = 0; x < side; x++) {
			for (int z = 0; z < side; z++) {
				sum[(x + 1) * w + z + 1] = (flagged[x * side + z] ? 1 : 0) + sum[x * w + z + 1] + sum[(x + 1) * w + z] - sum[x * w + z];
			}
		}
		for (int x = 0; x < side; x++) {
			for (int z = 0; z < side; z++) {
				int x0 = Math.max(0, x - STEP_REACH);
				int z0 = Math.max(0, z - STEP_REACH);
				int x1 = Math.min(side, x + STEP_REACH + 1);
				int z1 = Math.min(side, z + STEP_REACH + 1);
				if (sum[x1 * w + z1] - sum[x0 * w + z1] - sum[x1 * w + z0] + sum[x0 * w + z0] > 0) {
					zone[((x >> 4) * SIZE + (z >> 4)) * 256 + (x & 15) * 16 + (z & 15)] = young ? 'Y' : 'S';
				}
			}
		}
	}

	/** Step C3: marks the recorded nettle and iris columns of an area as zone {@code N} (step FA8: the anthills as {@code A}). */
	private static void herbZones(char[] zone, int ox, int oz, java.util.Set<Long> herbColumns, char mark) {
		for (int cx = 0; cx < SIZE; cx++) {
			for (int cz = 0; cz < SIZE; cz++) {
				for (int x = 0; x < 16; x++) {
					for (int z = 0; z < 16; z++) {
						if (herbColumns.contains(net.minecraft.world.level.ChunkPos.pack(((ox + cx) << 4) + x, ((oz + cz) << 4) + z))) {
							zone[(cx * SIZE + cz) * 256 + x * 16 + z] = mark;
						}
					}
				}
			}
		}
	}
	/**
	 * Step TT1: the river margin of zone {@code T} in meters per unit of {@code LandscapeScale.meso} (4 order-3 node spacings
	 * of 20 km, as {@code TatraIsolationTest.RIVER_MARGIN}).
	 */
	private static final double TATRA_RIVER_MARGIN = 4 * 20_000;
	private static final int STEP_REACH = pl.polishforests.worldgen.feature.plan.Ecotone.REACH
			+ pl.polishforests.worldgen.feature.plan.Ecotone.WARP + 16;

	/**
	 * Step F4: the open habitats whose decoration a step F changed (zone {@code H} of {@link #STEP_ZONE}); step F5: the
	 * osier scrub (its own osier, the hop, the reed canary grass).
	 */
	private static final pl.polishforests.worldgen.habitat.HabitatBiome[] STEP_OPEN = {
			pl.polishforests.worldgen.habitat.HabitatBiome.HEATH, pl.polishforests.worldgen.habitat.HabitatBiome.RAISED_BOG,
			pl.polishforests.worldgen.habitat.HabitatBiome.GRAY_DUNE, pl.polishforests.worldgen.habitat.HabitatBiome.WILLOW_SCRUB};
	/**
	 * Step F5: the waterside zones whose decoration step F5 changed (zone {@code H}): the osier scrub of the banks and the
	 * riverside willows (trees of the planner with hop, the tall herbs); step F6: the timberline (the planner's dwarf
	 * spruces and rowans, the patches of dwarf pine).
	 */
	private static final pl.polishforests.worldgen.habitat.Zone[] STEP_OPEN_ZONES = {
			pl.polishforests.worldgen.habitat.Zone.WILLOW_SCRUB, pl.polishforests.worldgen.habitat.Zone.RIVERSIDE_WILLOWS,
			pl.polishforests.worldgen.habitat.Zone.TIMBERLINE};

	/** Step F7: the meadows whose single trees the planner grows since step F7 (zone {@code M} of {@link #STEP_ZONE}). */
	private static final pl.polishforests.worldgen.habitat.HabitatBiome[] STEP_OUTSIDE = {
			pl.polishforests.worldgen.habitat.HabitatBiome.HAY_MEADOW, pl.polishforests.worldgen.habitat.HabitatBiome.WET_MEADOW};
	/**
	 * Step F7: the zones whose trees or shrubs step F7 changed (zone {@code M}): the tree rows of mode D and the alders on the
	 * lake shores (trees of the planner), the point and gravel bars and the willow carr (the thin osier of the bars).
	 */
	private static final pl.polishforests.worldgen.habitat.Zone[] STEP_OUTSIDE_ZONES = {
			pl.polishforests.worldgen.habitat.Zone.TREE_ROW, pl.polishforests.worldgen.habitat.Zone.SHORE_ALDERS,
			pl.polishforests.worldgen.habitat.Zone.POINT_BAR, pl.polishforests.worldgen.habitat.Zone.GRAVEL_BAR,
			pl.polishforests.worldgen.habitat.Zone.WILLOW_CARR};

	/** The zones of the forests of the steps F of an area (see {@link #STEP_ZONE}). */
	private static char[] stepZones(ServerLevel level, int ox, int oz, Area area) {
		int side = SIZE * 16;
		char[] zone = new char[SIZE * SIZE * 256];
		java.util.Arrays.fill(zone, '.');
		if (!(level.getChunkSource().getGenerator() instanceof PolandChunkGenerator gen)) {
			return w1Zones(level, ox, oz, area, zone);
		}
		ForestBlend blend = gen.forestBlend(level.getSeed());
		pl.polishforests.worldgen.landscape.LandscapeModel model = gen.model(level.getSeed());
		pl.polishforests.worldgen.habitat.HabitatClassifier classifier = gen.classifier(level.getSeed());
		int transect = ForestBlend.TRANSECT.length;
		float[] s = new float[ForestBlend.FORESTS.length + 1];
		boolean[] near = new boolean[side * side];
		boolean[] open = new boolean[side * side];
		boolean[] slice = new boolean[side * side];
		boolean[] outside = new boolean[side * side];
		for (int cx = 0; cx < SIZE; cx++) {
			for (int cz = 0; cz < SIZE; cz++) {
				ForestBlend.Field field = blend.field(ox + cx, oz + cz);
				for (int x = 0; x < 16; x++) {
					for (int z = 0; z < 16; z++) {
						int i = (cx * SIZE + cz) * 256 + x * 16 + z;
						int wx = ((ox + cx) << 4) + x;
						int wz = ((oz + cz) << 4) + z;
						var biome = level.getBiome(new net.minecraft.core.BlockPos(wx, area.ground()[i], wz));
						boolean own = false;
						for (int b = transect; b < ForestBlend.FORESTS.length; b++) {
							own |= biome.is(pl.polishforests.worldgen.chunk.ModBiomeKeys.key(ForestBlend.FORESTS[b]));
						}
						field.at(wx, wz, s);
						boolean belt = false;
						for (int b = transect; b < ForestBlend.FORESTS.length; b++) {
							belt |= s[b] > 0;
						}
						zone[i] = own ? 'F' : belt ? 'B' : '.';
						for (int b = 0; b < transect; b++) {
							slice[(cx * 16 + x) * side + cz * 16 + z] |= biome.is(pl.polishforests.worldgen.chunk.ModBiomeKeys.key(ForestBlend.FORESTS[b]));
						}
						near[(cx * 16 + x) * side + cz * 16 + z] = own || belt;
						for (var o : STEP_OPEN) {
							open[(cx * 16 + x) * side + cz * 16 + z] |= biome.is(pl.polishforests.worldgen.chunk.ModBiomeKeys.key(o));
						}
						var waterside = pl.polishforests.worldgen.habitat.Habitat.zone(classifier.classify(model.sample(wx, wz), wx, wz));
						for (var o : STEP_OPEN_ZONES) {
							open[(cx * 16 + x) * side + cz * 16 + z] |= waterside == o;
						}
						for (var o : STEP_OUTSIDE) {
							outside[(cx * 16 + x) * side + cz * 16 + z] |= biome.is(pl.polishforests.worldgen.chunk.ModBiomeKeys.key(o));
						}
						for (var o : STEP_OUTSIDE_ZONES) {
							outside[(cx * 16 + x) * side + cz * 16 + z] |= waterside == o;
						}
					}
				}
			}
		}
		// Within STEP_REACH (Chebyshev) of an F or B column: a summed table of the near columns; then the same for H.
		reach(zone, near, 'B');
		reach(zone, open, 'H');
		// Step F6: the rowan of the planner in the slice forests (and the reach of its crowns).
		reach(zone, slice, 'R');
		// Step F7: the trees outside the forest (and the reach of their crowns) and the osier of the bars.
		reach(zone, outside, 'M');
		// Step TT1: the influence of a Tatra complex (its reach and the river margin of TatraIsolationTest).
		double margin = TATRA_RIVER_MARGIN * model.scale().meso();
		for (int cx = 0; cx < SIZE; cx++) {
			for (int cz = 0; cz < SIZE; cz++) {
				int wx = (ox + cx) << 4;
				int wz = (oz + cz) << 4;
				if (!model.tatraNear(wx - margin, wz - margin, wx + 16 + margin, wz + 16 + margin)) {
					continue;
				}
				for (int c = 0; c < 256; c++) {
					int i = (cx * SIZE + cz) * 256 + c;
					zone[i] = zone[i] == '.' ? 'T' : zone[i];
				}
			}
		}
		return zone;
	}

	/**
	 * Step DR4a: the zones of a W1 window (any world not of the type "Poland"; see {@link #STEP_ZONE}): per column of the
	 * fixed-order world 1 {@code F} on a biome of the mod (the forests that replace the vanilla forests; step DR4R, stage 2: a
	 * site forest is {@code W}), {@code W} on a
	 * vanilla biome of {@link W1Windows#CHANGED} (the plains, meadows and groves whose decoration DR4-lite changes); within
	 * {@value #STEP_REACH} blocks of a {@code W} column (the crowns and the ecotone of the forest edges) {@code f} in a forest
	 * and {@code E} elsewhere; {@code B} within that reach of a forest; {@code .} elsewhere. With
	 * {@code -PdeterminismStepW1} the decorated columns of a window may differ from a reference of the same mod set only in
	 * {@code W}, {@code E} and {@code f} ({@link #STEP_W1}); with {@code -PdeterminismStepZones} (KF-3) only outside
	 * {@code .}, as in the areas of "Poland".
	 */
	private static char[] w1Zones(ServerLevel level, int ox, int oz, Area area, char[] zone) {
		int side = SIZE * 16;
		boolean[] forest = new boolean[side * side];
		boolean[] changed = new boolean[side * side];
		for (int cx = 0; cx < SIZE; cx++) {
			for (int cz = 0; cz < SIZE; cz++) {
				for (int x = 0; x < 16; x++) {
					for (int z = 0; z < 16; z++) {
						int i = (cx * SIZE + cz) * 256 + x * 16 + z;
						var biome = level.getBiome(new net.minecraft.core.BlockPos(((ox + cx) << 4) + x, area.ground()[i],
								((oz + cz) << 4) + z));
						var key = biome.unwrapKey().orElse(null);
						if (key == null) {
							continue;
						}
						String namespace = key.identifier().getNamespace();
						if (namespace.equals(PolishForests.MOD_ID) && site(key.identifier().getPath())) {
							// Step DR4R, stage 2: a site forest on a vanilla biome (or a replaced forest) whose decoration changes.
							zone[i] = 'W';
							changed[(cx * 16 + x) * side + cz * 16 + z] = true;
						} else if (namespace.equals(PolishForests.MOD_ID)) {
							zone[i] = 'F';
							forest[(cx * 16 + x) * side + cz * 16 + z] = true;
						} else if (namespace.equals("minecraft") && W1Windows.CHANGED.contains(key.identifier().getPath())) {
							zone[i] = 'W';
							changed[(cx * 16 + x) * side + cz * 16 + z] = true;
						}
					}
				}
			}
		}
		reach(zone, changed, 'F', 'f');
		reach(zone, changed, '.', 'E');
		reach(zone, forest, '.', 'B');
		return zone;
	}

	/** Step DR4R, stage 2: whether a habitat biome id is a site forest of W1 ({@code VanillaSites}). */
	private static boolean site(String path) {
		var b = pl.polishforests.worldgen.habitat.HabitatBiome.byId(path);
		return b != null && pl.polishforests.worldgen.vanilla.VanillaForests.site(b);
	}

	/**
	 * Step W1S2: the counters of the generation (tree stand, open land, chunk habitats, mod soils) whose change while a W1
	 * window is generated and decorated is logged by world ({@link #w1CounterLine}), so a difference between the two
	 * fixed-order worlds shows which part of the generation took another path. The counters are global: chunks around the
	 * spawn generated meanwhile count too (the windows keep {@code W1Windows.SPAWN_APART} chunks away from it).
	 */
	private static long[] w1Counters() {
		return new long[] {pl.polishforests.worldgen.feature.TreeStandFeature.PLANNED.sum(),
				pl.polishforests.worldgen.feature.TreeStandFeature.TREES.sum(),
				pl.polishforests.worldgen.feature.TreeStandFeature.SKIPPED_BASE.sum(),
				pl.polishforests.worldgen.feature.TreeStandFeature.SKIPPED_SUPPRESSED.sum(),
				pl.polishforests.worldgen.feature.TreeStandFeature.SKIPPED_EMPTY.sum(),
				pl.polishforests.worldgen.feature.TreeStandFeature.SKIPPED_STRUCTURE.sum(),
				pl.polishforests.worldgen.feature.TreeStandFeature.SKIPPED_BLOCKED.sum(),
				pl.polishforests.worldgen.feature.TreeStandFeature.SKIPPED_WRITE.sum(),
				pl.polishforests.worldgen.feature.TreeStandFeature.OPEN_LAND.sum(),
				pl.polishforests.worldgen.vanilla.VanillaTrees.PLANTED_CHUNKS.sum(),
				pl.polishforests.worldgen.vanilla.VanillaTrees.SKIPPED.sum(),
				pl.polishforests.worldgen.chunk.ChunkHabitats.LOADED.sum(),
				pl.polishforests.worldgen.feature.ModFeatures.HABITAT_MISS.sum(),
				pl.polishforests.worldgen.vanilla.VanillaForestWorld.ATTACHED.sum(),
				pl.polishforests.worldgen.vanilla.VanillaForestWorld.SITE_CHUNKS.sum(),
				pl.polishforests.worldgen.vanilla.VanillaForestWorld.SOIL_PROFILES.sum(),
				pl.polishforests.worldgen.vanilla.VanillaForestWorld.SOIL_BLENDED.sum()};
	}

	private static final String[] W1_COUNTERS = {"planned", "trees", "skipped base", "suppressed", "empty", "structure",
			"blocked", "write", "open land", "planted chunks", "vanilla tree features", "habitats loaded", "habitats missed",
			"habitats attached", "site chunks", "soil profiles", "soil blended"};

	/** Step W1S2: the change of {@link #w1Counters} between two readings, as one log line. */
	private static String w1CounterLine(String what, long[] before, long[] after) {
		StringBuilder sb = new StringBuilder("W1S2 counters ").append(what).append(':');
		for (int i = 0; i < before.length; i++) {
			sb.append(i == 0 ? " " : ", ").append(W1_COUNTERS[i]).append(' ').append(after[i] - before[i]);
		}
		return sb.toString();
	}

	/**
	 * Step DR4a: the corners of the W1 windows ({@link W1Windows}), found by the search of {@code /locate biome} in the
	 * vanilla source the biome source of W1 wraps.
	 */
	private static int[][] w1Corners(ServerLevel level) {
		if (!(level.getChunkSource().getGenerator().getBiomeSource()
				instanceof pl.polishforests.worldgen.vanilla.VanillaForestsBiomeSource source)) {
			throw new AssertionError("The W1 world has no biome source polishforests:vanilla_forests");
		}
		var randomState = level.getChunkSource().randomState();
		// The world spawn (a function of the seed, unlike the player's place within the spawn radius): the windows keep clear
		// of the chunks decorated around it while the world loads.
		var spawn = level.getRespawnData().pos();
		return W1Windows.corners((x, z, biomes) -> {
			var hit = source.source().findClosestBiome3d(new net.minecraft.core.BlockPos(x, W1Windows.SEARCH_Y, z),
					W1Windows.SEARCH_RADIUS, W1Windows.SEARCH_STEP, W1Windows.SEARCH_STEP_VERTICAL,
					h -> h.unwrapKey().map(k -> k.identifier().getNamespace().equals("minecraft")
							&& biomes.contains(k.identifier().getPath())).orElse(false), randomState, level);
			return hit == null ? null : new int[] {hit.getFirst().getX(), hit.getFirst().getZ()};
		}, SIZE, spawn.getX(), spawn.getZ());
	}

	/** Marks with {@code mark} the {@code .} columns of a zone within {@link #STEP_REACH} (Chebyshev) of a flagged column. */
	private static void reach(char[] zone, boolean[] flagged, char mark) {
		reach(zone, flagged, '.', mark);
	}

	/** Marks with {@code mark} the {@code from} columns of a zone within {@link #STEP_REACH} (Chebyshev) of a flagged column. */
	private static void reach(char[] zone, boolean[] flagged, char from, char mark) {
		int side = SIZE * 16;
		int w = side + 1;
		int[] sum = new int[w * w];
		for (int x = 0; x < side; x++) {
			for (int z = 0; z < side; z++) {
				sum[(x + 1) * w + z + 1] = (flagged[x * side + z] ? 1 : 0) + sum[x * w + z + 1] + sum[(x + 1) * w + z] - sum[x * w + z];
			}
		}
		for (int x = 0; x < side; x++) {
			for (int z = 0; z < side; z++) {
				int i = ((x >> 4) * SIZE + (z >> 4)) * 256 + (x & 15) * 16 + (z & 15);
				if (zone[i] != from) {
					continue;
				}
				int x0 = Math.max(0, x - STEP_REACH);
				int z0 = Math.max(0, z - STEP_REACH);
				int x1 = Math.min(side, x + STEP_REACH + 1);
				int z1 = Math.min(side, z + STEP_REACH + 1);
				if (sum[x1 * w + z1] - sum[x0 * w + z1] - sum[x1 * w + z0] + sum[x0 * w + z0] > 0) {
					zone[i] = mark;
				}
			}
		}
	}

	/**
	 * Differing decorated columns by zone of the steps F (in the forests, in their belt and reach, on the open habitats of
	 * step F4 and their reach, in the slice forests, outside the forest of step F7, elsewhere).
	 */
	private static String zoneReport(long[] ours, long[] theirs, String zones) {
		int[] differ = new int[12];
		int[] columns = new int[12];
		for (int i = 0; i < ours.length && i < zones.length(); i++) {
			char c = zones.charAt(i);
			int z = c == 'F' ? 0 : c == 'B' ? 1 : c == 'H' ? 2 : c == 'R' ? 4 : c == 'M' ? 5 : c == 'T' ? 6 : c == 'N' ? 7 : c == 'A' ? 8
					: c == 'U' ? 9 : c == 'S' ? 10 : c == 'Y' ? 11 : 3;
			columns[z]++;
			differ[z] += ours[i] != theirs[i] ? 1 : 0;
		}
		return String.format(Locale.ROOT, "in the forests %d of %d, in their belt and reach %d of %d, on the heath, raised bog, "
				+ "gray dune, osier scrub, riverside willows and timberline and their reach %d of %d, in the slice forests (the rowan of "
				+ "step F6) and their reach %d of %d, on the meadows, tree rows, lake shore alders and bars (step F7) and their reach "
				+ "%d of %d, in the influence of a Tatra complex (step TT1) %d of %d, elsewhere %d of %d, nettle and iris columns (step "
				+ "C3, zone N, with -PdeterminismStepHerbs) %d of %d, anthill columns (step FA8, zone A, with "
				+ "-PdeterminismStepAnthills) %d of %d, one-block nettle and iris under leaves or a log (step PD1, zone U, with "
				+ "-PdeterminismStepUnderWood) %d of %d, forests with composition types or the larch admixture and their reach (step "
				+ "DR1, zone S, with -PdeterminismStepStands) %d of %d, young stages of the managed stands and their reach (step DR3, zone Y, with "
				+ "-PdeterminismStepYoung) %d of %d", differ[0], columns[0],
				differ[1], columns[1], differ[2], columns[2], differ[4], columns[4], differ[5], columns[5], differ[6], columns[6],
				differ[3], columns[3], differ[7], columns[7], differ[8], columns[8], differ[9], columns[9], differ[10], columns[10], differ[11], columns[11]);
	}

	/** Step DR4a: differing decorated columns of a W1 window by zone of {@link #w1Zones}. */
	private static String w1ZoneReport(long[] ours, long[] theirs, String zones) {
		String kinds = "FWfEB.";
		int[] differ = new int[kinds.length() + 1];
		int[] columns = new int[kinds.length() + 1];
		for (int i = 0; i < ours.length && i < zones.length(); i++) {
			int z = kinds.indexOf(zones.charAt(i));
			z = z < 0 ? kinds.length() : z;
			columns[z]++;
			differ[z] += ours[i] != theirs[i] ? 1 : 0;
		}
		return String.format(Locale.ROOT, "in the forests of the mod %d of %d, on the plains, meadows and groves (DR4-lite) %d of %d, "
				+ "in their reach in a forest %d of %d and elsewhere %d of %d, in the reach of a forest %d of %d, elsewhere %d of %d, "
				+ "marked by a step flag %d of %d", differ[0], columns[0], differ[1], columns[1], differ[2], columns[2], differ[3],
				columns[3], differ[4], columns[4], differ[5], columns[5], differ[6], columns[6]);
	}

	/** Differing blocks against the block-by-block file next to the reference; empty if that file is missing. */
	private static Map<String, TerrainBlocks.AreaDiff> blockDifferences(Path reference, Path ours, String refName) {
		Path theirs = reference.resolveSibling(TerrainBlocks.blocksFileName(refName.substring(0, refName.length() - ".txt".length())));
		if (ours == null || !Files.exists(theirs)) {
			PolishForests.LOG.warn("[determinism] no block-by-block file {}: differing terrain cannot be counted", theirs);
			return Map.of();
		}
		try (BufferedReader a = gzipReader(ours); BufferedReader b = gzipReader(theirs)) {
			return TerrainBlocks.compare(a, b);
		} catch (IOException e) {
			throw new AssertionError("Cannot compare the terrain with " + theirs, e);
		}
	}

	/** Step C1: the soil-step differences against the block-by-block file next to the reference; empty if it is missing. */
	private static Map<String, TerrainBlocks.SoilDiff> soilDifferences(Path reference, Path ours, String refName) {
		Path theirs = reference.resolveSibling(TerrainBlocks.blocksFileName(refName.substring(0, refName.length() - ".txt".length())));
		if (ours == null || !Files.exists(theirs)) {
			PolishForests.LOG.warn("[determinism] no block-by-block file {}: the soil step cannot be checked", theirs);
			return Map.of();
		}
		try (BufferedReader a = gzipReader(ours); BufferedReader b = gzipReader(theirs)) {
			return TerrainBlocks.compareSoil(a, b);
		} catch (IOException e) {
			throw new AssertionError("Cannot compare the terrain with " + theirs, e);
		}
	}

	/**
	 * Step W1S: {@code -Pmodes=w1_soils_off} (property {@code polishforests.modes}) creates the worlds of the W1 windows with
	 * the mod soils off, so that they compare with a reference of step DR4R (expected: 0 differences); without it the W1
	 * worlds have the mod soils of the preset (the soil blocks differ from such a reference, so that run goes without it).
	 */
	private static final boolean W1_SOILS_OFF = System.getProperty("polishforests.modes", "").contains("w1_soils_off");

	private static void select(WorldCreationUiState ui, ResourceKey<WorldPreset> preset, boolean presentDay) {
		ui.setSeed(SEED);
		ui.setAllowCommands(true);
		// Structures on, as in a real world: the ground under village pieces and the vegetation mask take part.
		ui.setGenerateStructures(true);
		ui.setWorldType(ui.getNormalPresetList().stream().filter(e -> e.preset() != null && e.preset().is(preset)).findFirst()
				.orElseThrow(() -> new AssertionError("Missing world type " + preset.identifier())));
		if (preset.equals(W1_PRESET) && W1_SOILS_OFF) {
			// Step W1S: -Pmodes=w1_soils_off creates the W1 worlds with the mod soils off (the world of step DR4R).
			ui.updateDimensions(pl.polishforests.client.screen.W1PresetEditor.apply(
					pl.polishforests.worldgen.vanilla.W1Options.NEW_WORLD.withModSoils(false)));
		}
		if (presentDay) {
			if (!(ui.getSettings().selectedDimensions().overworld() instanceof PolandChunkGenerator gen)) {
				throw new AssertionError("The preset " + preset.identifier() + " has no Poland generator");
			}
			ui.updateDimensions(PolandPresetEditor.apply(gen.settings().withAgriculture(true)));
		}
	}

	/** Column hashes of one area: terrain before FEATURES and the full chunks, index (chunk x · 8 + chunk z) · 256 + x · 16 + z. */
	private record Area(long[] terrain, int[] ground, int[] floor, long[] decorated, long[] surface, int[] window,
			boolean[] structure) {

		long terrainHash() {
			long h = 0;
			for (long v : terrain) {
				h = mix(h ^ v);
			}
			return h;
		}

		String decoratedHex() {
			return hex(decorated);
		}

		/** Step PD1 (B3-1 (b)): the hashes of the surface windows ({@link TerrainBlocks#surfaceWindowBottom} to the top). */
		String surfaceHex() {
			return hex(surface);
		}

		private static String hex(long[] values) {
			StringBuilder sb = new StringBuilder(values.length * 16);
			for (long v : values) {
				sb.append(String.format(Locale.ROOT, "%016x", v));
			}
			return sb.toString();
		}

		static long[] parseHex(String hex) {
			long[] v = new long[hex.length() / 16];
			for (int i = 0; i < v.length; i++) {
				v[i] = Long.parseUnsignedLong(hex, i * 16, i * 16 + 16, 16);
			}
			return v;
		}
	}

	/**
	 * Differing decorated columns: count, histogram of the distance from the nearest chunk border, and groups of differing
	 * columns (8-connected over the 128 × 128 area) that do not reach within {@link #BORDER_BAND} blocks of a chunk border.
	 */
	private record Diff(int count, int columns, int[] byBorderDistance, int groups, int innerGroups) {
		static Diff of(long[] a, long[] b) {
			int side = SIZE * 16;
			boolean[] diff = new boolean[side * side];
			int[] hist = new int[8];
			int n = 0;
			for (int i = 0; i < a.length; i++) {
				if (a[i] != b[i]) {
					n++;
					int chunk = i / 256;
					int x = (i % 256) / 16;
					int z = i % 16;
					hist[border(x, z)]++;
					diff[((chunk / SIZE) * 16 + x) * side + (chunk % SIZE) * 16 + z] = true;
				}
			}
			int groups = 0;
			int inner = 0;
			boolean[] seen = new boolean[diff.length];
			int[] stack = new int[diff.length];
			for (int start = 0; start < diff.length; start++) {
				if (!diff[start] || seen[start]) {
					continue;
				}
				groups++;
				boolean reaches = false;
				int top = 0;
				stack[top++] = start;
				seen[start] = true;
				while (top > 0) {
					int c = stack[--top];
					int gx = c / side;
					int gz = c % side;
					reaches |= border(gx & 15, gz & 15) <= BORDER_BAND;
					for (int dx = -1; dx <= 1; dx++) {
						for (int dz = -1; dz <= 1; dz++) {
							int nx = gx + dx;
							int nz = gz + dz;
							if (nx >= 0 && nz >= 0 && nx < side && nz < side) {
								int k = nx * side + nz;
								if (diff[k] && !seen[k]) {
									seen[k] = true;
									stack[top++] = k;
								}
							}
						}
					}
				}
				if (!reaches) {
					inner++;
				}
			}
			return new Diff(n, a.length, hist, groups, inner);
		}

		private static int border(int x, int z) {
			return Math.min(Math.min(x, 15 - x), Math.min(z, 15 - z));
		}

		@Override
		public String toString() {
			StringBuilder sb = new StringBuilder();
			for (int d = 0; d < byBorderDistance.length; d++) {
				sb.append(d == 0 ? "" : " ").append(byBorderDistance[d]);
			}
			return String.format(Locale.ROOT, "%d of %d columns differ (%.2f%%; by distance from the chunk border 0..7: %s; "
					+ "%d groups, %d not reaching %d blocks from a border)", count, columns, 100.0 * count / columns, sb, groups,
					innerGroups, BORDER_BAND);
		}
	}
}
