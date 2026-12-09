package pl.polishforests.gametest;

import java.util.ArrayList;
import java.util.List;
import java.util.Set;
import org.jspecify.annotations.Nullable;
import pl.polishforests.worldgen.vanilla.VanillaForests;

/**
 * Step DR4a of docs/06-wersja-1-0.md (DP-208, docs/05-m3-drzewa.md DR4 stage 1): the windows of the world type "Default +
 * Polish Forests" (W1) in {@code DeterminismClientGameTest}. W1 has no golden terrain test, so the terrain of these windows,
 * compared with a reference written on the code before the W1 trees change, stands in for it (ZM-1); the decoration of
 * the windows is compared like the areas of the type "Poland".
 *
 * <p>The vanilla terrain and biomes of W1 have no fixed places to write down without the game, so each window is found in
 * the world by the vanilla search of {@code /locate biome}: the nearest place of one of its vanilla biomes to the window's
 * search origin, in the <b>wrapped vanilla source</b> (not the biomes of the mod that replace its forests), so a later
 * change of what the mod puts in place of a vanilla biome does not move the windows. The nearest place of a biome that
 * does not hold the origin lies at the biome's edge (within one search step), so a window centered on it holds the edge
 * of the biome and what lies beyond. The search is a pure function of the seed; the test writes the corners next to the
 * hashes ({@code w1window} lines), checks that all its worlds find the same ones and that a reference has them too.
 *
 * <p>The windows: {@code forest_edge} (the vanilla forest, in W1 the oak-hornbeam forest of the mod, at its edge),
 * {@code plains} and {@code meadow} (where DR4-lite grows the trees of the planner instead of the vanilla trees) and
 * {@code grove} (the grove decision of DR4-lite). Each keeps {@value #APART} chunks from the earlier ones (the full chunks
 * of a window decorate their neighbors 2 chunks out, as for the areas of "Poland"); a window that would come closer is
 * searched again from an origin moved by {@value #RETRY_SHIFT} blocks (east, south, west, north, then twice as far).
 *
 * <p>Batch P1 of docs/06-wersja-1-0.md (INT): each window also keeps {@value #SPAWN_APART} chunks from the chunk of the
 * world spawn. The chunks around the player are generated and decorated while the world loads, so a window there (the
 * vanilla forest often holds the origin 0, 0 next to the spawn) had its chunks decorated before the terrain hash. A window
 * that would come closer is searched again from a moved origin, as one that meets an earlier window.
 */
final class W1Windows {
	/** The scale and mode words of the keys of the windows in the hash files ({@code w1 default <index>}). */
	static final String SCALE = "w1";
	static final String MODE = "default";
	/** The names of the windows by index. */
	static final String[] NAMES = {"forest_edge", "plains", "meadow", "grove", "river", "snowy_slopes", "jungle", "taiga", "windswept_forest"};
	/**
	 * The vanilla biomes (paths in the {@code minecraft} namespace) whose nearest place is the center of each window. Step
	 * DR4R, stage 2: three windows after the four of DR4a (whose corners stay, the search goes in order): {@code river} (the
	 * bank of a vanilla river, the floodplain site forests), {@code snowy_slopes} (the dwarf pine scrub) and {@code jungle}
	 * (the stand of the elm-ash forest of stage 1); round 1: {@code taiga} and {@code windswept_forest} (the forests the mod replaces
	 * that host site forests: the soil tops there must stay those of 1.0); a reference written before DR4R has no entries for them (a warning).
	 */
	static final List<Set<String>> BIOMES = List.of(Set.of("forest", "flower_forest"), Set.of("plains", "sunflower_plains"),
			Set.of("meadow"), Set.of("grove"), Set.of("river"), Set.of("snowy_slopes"), Set.of("jungle"), Set.of("taiga", "old_growth_pine_taiga"), Set.of("windswept_forest"));
	/** The search origins (blocks) of the windows, apart, so that the windows rarely meet. */
	static final int[][] ORIGINS = {{0, 0}, {3_072, 0}, {0, 3_072}, {-3_072, 0}, {3_072, 3_072}, {-3_072, -3_072}, {3_072, -3_072}, {-6_144, 0}, {0, -6_144}};
	/**
	 * The vanilla biomes whose decoration DR4-lite and DR4R change (the trees of the planner instead of the vanilla trees;
	 * step DR4R: every vanilla biome that stays and lists a vanilla tree feature, {@link VanillaForests#TREE_BIOMES}): zone
	 * {@code W} of the W1 windows, where {@code -PdeterminismStepW1} lets the decoration differ from a reference of the build
	 * before the change.
	 */
	static final Set<String> CHANGED = changed();

	/**
	 * {@link VanillaForests#TREE_BIOMES} and (step DR4R, stage 2) the vanilla hosts of the site forests that list no vanilla
	 * tree feature (the snowy slopes of the dwarf pine scrub); a column of a site forest is zone {@code W} by its biome of the
	 * mod ({@code DeterminismClientGameTest.w1Zones}).
	 */
	private static Set<String> changed() {
		Set<String> s = new java.util.HashSet<>(VanillaForests.TREE_BIOMES);
		s.add("snowy_slopes");
		return Set.copyOf(s);
	}
	/** The search as {@code /locate biome}: radius, horizontal and vertical step (blocks), origin height. */
	static final int SEARCH_RADIUS = 6_400;
	static final int SEARCH_STEP = 32;
	static final int SEARCH_STEP_VERTICAL = 64;
	static final int SEARCH_Y = 64;
	/** Least gap between two windows (chunks), as {@code DeterminismWindowsTest} for the areas of "Poland". */
	static final int APART = 5;
	/** Shift of the search origin of a window that meets an earlier one (blocks) and the most tries. */
	static final int RETRY_SHIFT = 1_024;
	static final int TRIES = 8;
	/**
	 * Least gap between a window and the chunk of the world spawn (chunks): beyond the chunks the client loads and
	 * decorates around the player at the usual render distances (up to 24 chunks) and the ring their decoration needs.
	 */
	static final int SPAWN_APART = 32;

	private W1Windows() {
	}

	/** The search of the nearest place of one of the vanilla biomes to the origin: {x, z} in blocks, or null if none. */
	@FunctionalInterface
	interface Search {
		int @Nullable [] nearest(int x, int z, Set<String> biomes);
	}

	/**
	 * The north-west corners (blocks, chunk-aligned) of the windows of {@code size} × {@code size} chunks, each
	 * {@value #SPAWN_APART} chunks from the chunk of the world spawn at block ({@code spawnX}, {@code spawnZ}).
	 */
	static int[][] corners(Search search, int size, int spawnX, int spawnZ) {
		List<int[]> found = new ArrayList<>();
		for (int w = 0; w < NAMES.length; w++) {
			int[] corner = null;
			for (int t = 0; t < TRIES && corner == null; t++) {
				int[] origin = origin(w, t);
				int[] hit = search.nearest(origin[0], origin[1], BIOMES.get(w));
				if (hit == null) {
					continue;
				}
				int[] c = corner(hit, size);
				if (apart(c, found, size) && clearOfSpawn(c, size, spawnX, spawnZ)) {
					corner = c;
				}
			}
			if (corner == null) {
				throw new AssertionError("W1 window " + NAMES[w] + ": no place of " + BIOMES.get(w) + " within " + SEARCH_RADIUS
						+ " blocks of " + TRIES + " origins that keeps " + APART + " chunks from the earlier windows and " + SPAWN_APART
						+ " from the spawn");
			}
			found.add(corner);
		}
		return found.toArray(new int[0][]);
	}

	/** The search origin of window {@code w} at try {@code t}: its origin, then moved east, south, west, north, farther. */
	static int[] origin(int w, int t) {
		int[] o = ORIGINS[w];
		if (t == 0) {
			return o.clone();
		}
		int d = RETRY_SHIFT * ((t - 1) / 4 + 1);
		return switch ((t - 1) % 4) {
			case 0 -> new int[] {o[0] + d, o[1]};
			case 1 -> new int[] {o[0], o[1] + d};
			case 2 -> new int[] {o[0] - d, o[1]};
			default -> new int[] {o[0], o[1] - d};
		};
	}

	/** The chunk-aligned corner of the window centered on the chunk of {@code hit}. */
	static int[] corner(int[] hit, int size) {
		return new int[] {(Math.floorDiv(hit[0], 16) - size / 2) * 16, (Math.floorDiv(hit[1], 16) - size / 2) * 16};
	}

	/** Whether the window at {@code c} keeps {@value #APART} chunks from each of {@code others}. */
	static boolean apart(int[] c, List<int[]> others, int size) {
		for (int[] a : others) {
			int ax = Math.floorDiv(a[0], 16);
			int az = Math.floorDiv(a[1], 16);
			int cx = Math.floorDiv(c[0], 16);
			int cz = Math.floorDiv(c[1], 16);
			int gapX = Math.max(ax - cx - size, cx - ax - size);
			int gapZ = Math.max(az - cz - size, cz - az - size);
			if (Math.max(gapX, gapZ) < APART) {
				return false;
			}
		}
		return true;
	}

	/** Whether the window at {@code c} keeps {@value #SPAWN_APART} chunks from the chunk of the block (spawnX, spawnZ). */
	static boolean clearOfSpawn(int[] c, int size, int spawnX, int spawnZ) {
		int cx = Math.floorDiv(c[0], 16);
		int cz = Math.floorDiv(c[1], 16);
		int sx = Math.floorDiv(spawnX, 16);
		int sz = Math.floorDiv(spawnZ, 16);
		int gapX = Math.max(cx - sx - 1, sx - cx - size);
		int gapZ = Math.max(cz - sz - 1, sz - cz - size);
		return Math.max(gapX, gapZ) >= SPAWN_APART;
	}

	/** The key of window {@code index} in the hash files. */
	static String key(int index) {
		return SCALE + " " + MODE + " " + index;
	}

	/** Whether a key of the hash files ({@code <scale> <mode> <index>}) is one of a W1 window. */
	static boolean isW1(String areaKey) {
		return areaKey.startsWith(SCALE + " ");
	}
}
