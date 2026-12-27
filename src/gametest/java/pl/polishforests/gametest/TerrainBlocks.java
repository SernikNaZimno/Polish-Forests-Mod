package pl.polishforests.gametest;

import java.io.BufferedReader;
import java.io.IOException;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;

/**
 * The block-by-block terrain file of the determinism test and the report of its differences between two mod sets
 * (user decision J1-q, {@code docs/00} G.32): the optimized noises, aquifer and beard of C2ME are not bit-exact, so the
 * terrain with C2ME and without it differs by single blocks, within {@link #TERRAIN_TOLERANCE_BLOCKS}. Within one mod set
 * the comparison stays exact and does not use this class.
 *
 * <p>Format (text, one area after another): a header {@code area <key>|<terrain hash>|<min y>|<max y>}, then one line per
 * column, {@code <x> <z> <y>:<state> <y>:<state> ...}, with the bottom of each run of equal blocks.
 */
public final class TerrainBlocks {
	/**
	 * Differing terrain blocks allowed per area of 8 × 8 chunks between two mod sets: about twice the worst area observed in
	 * J1 (up to 8 differing columns, 1 block per column in the areas written out block by block).
	 */
	static final int TERRAIN_TOLERANCE_BLOCKS = 16;
	/**
	 * Differing decorated columns allowed per area between two mod sets: a differing terrain block also differs after the
	 * decoration, and a feature can react to it in the columns around it (J1: the same 8 columns at most, O2-i).
	 */
	static final int DECORATED_TOLERANCE_COLUMNS = 32;
	/**
	 * The names of the areas of the determinism test by index (the same in both scales; the key of an area in the hash
	 * files is {@code <scale> <mode> <index>}). Step PD1: here, so that {@link #KNOWN_TERRAIN} is checked against them in a
	 * unit test.
	 */
	public static final String[] AREA_NAMES = {"river", "beskids", "oak_hornbeam", "fresh_pine", "lowland_beech", "alder_carr",
			"upland_fir", "bog_woodland", "floodplain", "montane_spruce", "dwarf_pine", "tatra",
			// Step DR0 (docs/05-m3-drzewa.md, item 8): the forest groups without an area until then.
			"dry_pine", "moist_pine", "coastal_pine", "montane_beech", "gray_alder"};

	/** DP-283: the names of a {@code -Psites} list that are neither an area of the determinism test nor one of its W1 windows. */
	static List<String> unknownAreas(String sites) {
		List<String> known = new ArrayList<>(List.of(AREA_NAMES));
		known.addAll(List.of(W1Windows.NAMES));
		return Arrays.stream(sites.split(",")).filter(name -> !name.isEmpty() && !known.contains(name)).toList();
	}

	/**
	 * North-west corners (blocks) of the areas of {@code DeterminismClientGameTest} by index, as described there (step DR0:
	 * here, so that {@code DeterminismWindowsTest} checks the areas of the forest groups appended by DR0 in a unit test).
	 */
	static final int[][] AREAS_REAL = {{-19_484 - 64, 11_253 - 64}, {154_834 - 64, 1_058_738 - 64}, {438 - 64, -730 - 64},
			{-699 - 64, 1_924 - 64}, {-7_793 - 64, -9_133 - 64}, {2_339 - 64, 29_627 - 64}, {46_472 - 64, 15_684 - 64},
			{-2_507 - 64, 5_061 - 64}, {-2_140 - 64, 10_559 - 64}, {75_072 - 64, 73_120 - 64}, {97_137, 1_034_797},
			{1_177_964 - 64, 102_710 - 64},
			// Step DR0: found by DeterminismWindowsTest#findWindows around the places of ForestAnchors (natural mode: dry pine
			// 76%, moist pine 19%, coastal pine 100%, Carpathian beech 82%, gray alder 84% of the area).
			{-62_336, -1_952}, {2_608, -2_128}, {-232_880, -134_672}, {46_240, 17_808}, {47_680, 13_632}};
	static final int[][] AREAS_GAMEPLAY = {{-1_851 - 64, 6_022 - 64}, {27_609 - 64, 3_254 - 64}, {-1_785 - 64, 886 - 64},
			{-1_195 - 64, -583 - 64}, {-2_004 - 64, -3_609 - 64}, {-5_971 - 64, 1_387 - 64}, {1_706 - 64, 3_775 - 64},
			{-1_640 - 40, 864 - 64}, {-2_044 - 64, -5_087 - 64}, {3_488 - 64, 22_644 - 64}, {7_238, -33_628},
			{-24_423 - 64, 87_771 - 64},
			// Step DR0: dry pine 95%, moist pine 61%, coastal pine 100%, Carpathian beech 95%, gray alder 57%.
			{-1_200, -416}, {-2_320, 1_968}, {-5_008, -2_592}, {3_824, 2_624}, {48, 2_336}};
	/** Differences kept per area for the report. */
	static final int REPORTED_BLOCKS = 12;
	/**
	 * Step PD1 (B3-1 (b), docs/00 G.79): between two mod sets the limit of {@link #DECORATED_TOLERANCE_COLUMNS} holds in the
	 * surface window of each column only, from this many blocks under its lowest surface before the decoration
	 * ({@link #surfaceWindowBottom}) to the top of the world; a column that differs only under that (sculk, ores, a trial
	 * chamber, another cave: DP-139, DP-144, DP-151, DP-154) is reported with numbers and fails nothing. Eight blocks take
	 * in the roots of the trees, the soil and the top of a cave opening at the ground (as the decoration window of the
	 * orders, {@code WINDOW_BELOW}).
	 */
	static final int SURFACE_WINDOW_BELOW = 8;
	/**
	 * Step PD1 (B3-1 (a), DP-128, DP-144; user decision J1-q, G.32): the areas whose terrain is known to differ between the
	 * two mod sets by more than {@link #TERRAIN_TOLERANCE_BLOCKS} blocks, with the largest count observed (FA9, OP1 and OP2,
	 * the same numbers since C1). Such an area may differ up to {@link KnownTerrain#limit()}; any other area keeps the
	 * tolerance of J1-q, so a new area or a clearly larger count still fails.
	 */
	static final List<KnownTerrain> KNOWN_TERRAIN = List.of(
			new KnownTerrain("gameplay", "lowland_beech", 3259,
					"DP-128: another cave under the lowland beech forest, Y -32 ... -24, 833 columns"),
			new KnownTerrain("realistic", "montane_spruce", 23, "DP-144: single cave blocks under the massif, 23 columns"),
			// Step DR0 (docs/00 H.3 DR0-l): the area of the gray alder forest appended by DR0, first compared in DR0.
			new KnownTerrain("gameplay", "gray_alder", 16_824,
					"DR0-l: another cave and aquifer under the gray alder area, Y -14 ... 54, 2752 columns, none in the surface"
							+ " window"),
			// Batch P1 of docs/06 (INT, DR4a-e): the W1 window of the plains (scale w1, names of W1Windows), first compared
			// with C2ME in P1; the vanilla terrain of the type "Default + Polish Forests" under C2ME.
			new KnownTerrain("w1", "plains", 10_883,
					"DR4a-e: other vanilla caves and aquifers under the W1 plains window with C2ME, Y -36 ... 28, 684 columns,"
							+ " 19 in the surface window"),
			// Batch Q2 (INT, docs/00 I.28 Q2-m): the W1 window of the taiga (DR4R), first compared with C2ME against a
			// reference without the pack of the same build in Q2.
			new KnownTerrain("w1", "taiga", 2050,
					"Q2-m: other vanilla caves and aquifers under the W1 taiga window with C2ME, 443 columns, 10 in the surface"
							+ " window"));
	private static final String AREA = "area ";

	private TerrainBlocks() {
	}

	/** One differing block: position and the states in this run and in the reference run. */
	record Block(int x, int y, int z, String ours, String theirs) {
		@Override
		public String toString() {
			return String.format(Locale.ROOT, "(%d, %d, %d) %s/%s", x, y, z, ours, theirs);
		}
	}

	/** Differences of one area; {@code referenceHash} is the terrain hash from the reference's header. */
	record AreaDiff(int blocks, int columns, List<Block> first, String referenceHash) {
		boolean withinTolerance() {
			return withinTolerance(TERRAIN_TOLERANCE_BLOCKS);
		}

		/** Step PD1: within the limit of the area ({@link #terrainLimit}). */
		boolean withinTolerance(int limit) {
			return blocks <= limit;
		}

		String report() {
			return report(TERRAIN_TOLERANCE_BLOCKS);
		}

		String report(int limit) {
			return String.format(Locale.ROOT, "%d blocks in %d columns differ (limit %d): %s", blocks, columns, limit, first);
		}
	}

	/**
	 * Step PD1: an area of {@link #KNOWN_TERRAIN} (both modes of its scale: the terrain does not depend on the mode), with
	 * the largest number of differing terrain blocks observed and where they come from.
	 */
	record KnownTerrain(String scale, String area, int observed, String why) {
		/** The limit: the observed count and a margin of a fifth of it, at least {@link #TERRAIN_TOLERANCE_BLOCKS} blocks. */
		int limit() {
			return observed + Math.max(TERRAIN_TOLERANCE_BLOCKS, observed / 5);
		}
	}

	/**
	 * Step PD1: the terrain limit of an area between two mod sets; {@code areaKey} is the key of the hash file
	 * ({@code <scale> <mode> <index>}), {@code areaNames} the names of the indices.
	 */
	static int terrainLimit(String areaKey, String[] areaNames) {
		KnownTerrain known = known(areaKey, areaNames);
		return known == null ? TERRAIN_TOLERANCE_BLOCKS : known.limit();
	}

	/** Step PD1: the entry of {@link #KNOWN_TERRAIN} for an area key, or null. */
	static @org.jspecify.annotations.Nullable KnownTerrain known(String areaKey, String[] areaNames) {
		String[] parts = areaKey.split(" ");
		if (parts.length != 3) {
			return null;
		}
		int index;
		try {
			index = Integer.parseInt(parts[2]);
		} catch (NumberFormatException e) {
			return null;
		}
		// Batch P1 (DR4a-e): the windows of the W1 world type have their own names.
		String[] names = parts[0].equals(W1Windows.SCALE) ? W1Windows.NAMES : areaNames;
		if (index < 0 || index >= names.length) {
			return null;
		}
		for (KnownTerrain k : KNOWN_TERRAIN) {
			if (k.scale().equals(parts[0]) && k.area().equals(names[index])) {
				return k;
			}
		}
		return null;
	}

	/**
	 * Step PD1: the lowest block of the surface window of a column, from its heights before the decoration (the first free
	 * block over the top as {@code ChunkAccess.getHeight} gives it: the world surface, with water, and the ocean floor,
	 * under it).
	 */
	static int surfaceWindowBottom(int worldSurface, int oceanFloor) {
		return Math.min(worldSurface, oceanFloor) - SURFACE_WINDOW_BELOW;
	}

	/**
	 * Step PD1 (B3-1 (b)): the decorated columns of one area between two mod sets, the whole column and the surface window:
	 * {@code surface} columns differ in the window (the limit), {@code whole} anywhere, {@code belowOnly} only under the
	 * window (the report).
	 */
	record DecorationSplit(int whole, int surface, int belowOnly) {
		boolean withinTolerance() {
			return surface <= DECORATED_TOLERANCE_COLUMNS;
		}

		String report() {
			return String.format(Locale.ROOT, "%d columns differ in the surface window (limit %d); in the whole column %d, of them "
					+ "%d only under the window (report)", surface, DECORATED_TOLERANCE_COLUMNS, whole, belowOnly);
		}
	}

	/** Step PD1: counts the columns of {@link DecorationSplit} from the column hashes of both runs (same lengths). */
	static DecorationSplit splitDecoration(long[] oursWhole, long[] theirsWhole, long[] oursSurface, long[] theirsSurface) {
		if (oursWhole.length != theirsWhole.length || oursSurface.length != theirsSurface.length
				|| oursWhole.length != oursSurface.length) {
			throw new IllegalArgumentException("Column hashes of different areas");
		}
		int whole = 0;
		int surface = 0;
		int below = 0;
		for (int i = 0; i < oursWhole.length; i++) {
			boolean w = oursWhole[i] != theirsWhole[i];
			boolean s = oursSurface[i] != theirsSurface[i];
			whole += w ? 1 : 0;
			surface += s ? 1 : 0;
			below += w && !s ? 1 : 0;
		}
		return new DecorationSplit(whole, surface, below);
	}

	/**
	 * Whether a hash file of the given name was written by the other mod set than {@code label}. Only the two names the test
	 * writes count, so a renamed reference gets the exact comparison and never a tolerance it was not meant to have.
	 */
	static boolean isOtherModSet(String referenceFileName, String label) {
		String other = label.equals("plain") ? "optimization" : "plain";
		return referenceFileName.equals(other + ".txt");
	}

	/** The block-by-block file next to the hash file {@code <label>.txt}. */
	static String blocksFileName(String label) {
		return label + "_terrain.txt.gz";
	}

	static String header(String areaKey, long terrainHash, int minY, int maxY) {
		return AREA + areaKey + "|" + Long.toHexString(terrainHash) + "|" + minY + "|" + maxY;
	}

	/**
	 * Compares two block-by-block files, area by area in the order of {@code ours}; an area missing from {@code theirs} (and
	 * any after it, the order being the same in all runs) has no entry in the result.
	 */
	static Map<String, AreaDiff> compare(BufferedReader ours, BufferedReader theirs) throws IOException {
		Map<String, AreaDiff> result = new LinkedHashMap<>();
		String a = ours.readLine();
		String b = theirs.readLine();
		while (a != null) {
			String[] head = header(a);
			while (b != null && !(b.startsWith(AREA) && header(b)[0].equals(head[0]))) {
				b = theirs.readLine();
			}
			if (b == null) {
				return result;
			}
			String referenceHash = header(b)[1];
			int maxY = Integer.parseInt(head[3]);
			int blocks = 0;
			int columns = 0;
			List<Block> first = new ArrayList<>();
			a = ours.readLine();
			b = theirs.readLine();
			while (a != null && !a.startsWith(AREA)) {
				if (b == null || b.startsWith(AREA)) {
					throw new IOException("The reference has fewer columns in the area " + head[0]);
				}
				if (!a.equals(b)) {
					int n = diffColumn(a, b, maxY, first);
					blocks += n;
					columns += n > 0 ? 1 : 0;
				}
				a = ours.readLine();
				b = theirs.readLine();
			}
			if (b != null && !b.startsWith(AREA)) {
				throw new IOException("The reference has more columns in the area " + head[0]);
			}
			result.put(head[0], new AreaDiff(blocks, columns, List.copyOf(first), referenceHash));
		}
		return result;
	}

	/**
	 * Step C1 (KC-3): the soil top blocks a step that changes only the soil may swap in the terrain of its own zone against
	 * the build before it (the scree and the turf clumps of the subnival belt over the ranker and rendzina of TT3).
	 */
	static final java.util.Set<String> STEP_SOIL_BLOCKS = java.util.Set.of("grass_block", "coarse_dirt", "dirt", "rendzina",
			"granite_scree", "limestone_scree");
	/** Step C1: how deep under the top of its column (the highest block that is not air) a changed soil block may lie. */
	static final int STEP_SOIL_DEPTH = 3;

	/**
	 * Differences of one area against the build before a soil step: {@code outside} blocks that are not a swap of
	 * {@link #STEP_SOIL_BLOCKS} within {@link #STEP_SOIL_DEPTH} of the column top; {@code pairs} the swaps (reference → this
	 * run) by block id.
	 */
	record SoilDiff(int blocks, int columns, int outside, Map<String, Integer> pairs, List<Block> firstOutside, String referenceHash) {
		String report() {
			return String.format(Locale.ROOT, "%d blocks in %d columns differ, %d of them not a soil top swap within %d blocks of "
					+ "the top; swaps %s; first others %s", blocks, columns, outside, STEP_SOIL_DEPTH, pairs, firstOutside);
		}
	}

	/** Compares two block-by-block files area by area like {@link #compare}, sorting the differences for a soil step. */
	static Map<String, SoilDiff> compareSoil(BufferedReader ours, BufferedReader theirs) throws IOException {
		Map<String, SoilDiff> result = new LinkedHashMap<>();
		String a = ours.readLine();
		String b = theirs.readLine();
		while (a != null) {
			String[] head = header(a);
			while (b != null && !(b.startsWith(AREA) && header(b)[0].equals(head[0]))) {
				b = theirs.readLine();
			}
			if (b == null) {
				return result;
			}
			String referenceHash = header(b)[1];
			int maxY = Integer.parseInt(head[3]);
			int[] count = new int[3];
			Map<String, Integer> pairs = new java.util.TreeMap<>();
			List<Block> first = new ArrayList<>();
			a = ours.readLine();
			b = theirs.readLine();
			while (a != null && !a.startsWith(AREA)) {
				if (b == null || b.startsWith(AREA)) {
					throw new IOException("The reference has fewer columns in the area " + head[0]);
				}
				if (!a.equals(b)) {
					int top = Math.max(top(a, maxY), top(b, maxY));
					count[1]++;
					visitColumn(a, b, maxY, (x, y, z, sp, sq) -> {
						count[0]++;
						String to = blockId(sp);
						String from = blockId(sq);
						if (STEP_SOIL_BLOCKS.contains(to) && STEP_SOIL_BLOCKS.contains(from) && y > top - STEP_SOIL_DEPTH) {
							pairs.merge(from + "->" + to, 1, Integer::sum);
						} else {
							count[2]++;
							if (first.size() < REPORTED_BLOCKS) {
								first.add(new Block(x, y, z, sp, sq));
							}
						}
					});
				}
				a = ours.readLine();
				b = theirs.readLine();
			}
			result.put(head[0], new SoilDiff(count[0], count[1], count[2], Map.copyOf(pairs), List.copyOf(first), referenceHash));
		}
		return result;
	}

	/** The highest block of a column line that is not air, or the bottom of the line if it is all air. */
	static int top(String line, int maxY) {
		String[] p = line.split(" ");
		int top = bottom(p[2]);
		for (int i = 2; i < p.length; i++) {
			String id = blockId(state(p[i]));
			if (!id.equals("air") && !id.equals("cave_air") && !id.equals("void_air")) {
				top = (i + 1 < p.length ? bottom(p[i + 1]) : maxY + 1) - 1;
			}
		}
		return top;
	}

	private static String[] header(String line) {
		String[] p = line.substring(AREA.length()).split("\\|");
		if (p.length != 4) {
			throw new IllegalArgumentException("Not an area header: " + line);
		}
		return p;
	}

	/** The number of blocks of two lines of one column that differ; the first ones go to {@code first}. */
	static int diffColumn(String ours, String theirs, int maxY, List<Block> first) {
		int[] count = new int[1];
		visitColumn(ours, theirs, maxY, (x, y, z, sp, sq) -> {
			count[0]++;
			if (first.size() < REPORTED_BLOCKS) {
				first.add(new Block(x, y, z, sp, sq));
			}
		});
		return count[0];
	}

	/** A differing block of a column: world position and the states of the two files. */
	interface BlockVisitor {
		void block(int x, int y, int z, String ours, String theirs);
	}

	/** A differing block of two files: area key and index in the file, column index within the area, position, states. */
	interface ColumnVisitor {
		void block(String areaKey, int area, int column, int x, int y, int z, String ours, String theirs);
	}

	/**
	 * Visits every differing block of two block-by-block files with the same areas and columns in the same order (step L1:
	 * the full columns of two worlds of one run).
	 */
	static void compareColumns(BufferedReader ours, BufferedReader theirs, ColumnVisitor visitor) throws IOException {
		String a = ours.readLine();
		String b = theirs.readLine();
		int area = -1;
		String key = null;
		int maxY = 0;
		int column = 0;
		while (a != null) {
			if (b == null) {
				throw new IOException("The second file is shorter");
			}
			if (a.startsWith(AREA)) {
				String[] head = header(a);
				if (!b.startsWith(AREA) || !header(b)[0].equals(head[0])) {
					throw new IOException("Different areas: " + a + " and " + b);
				}
				area++;
				key = head[0];
				maxY = Integer.parseInt(head[3]);
				column = 0;
			} else {
				if (!a.equals(b)) {
					String k = key;
					int ar = area;
					int c = column;
					visitColumn(a, b, maxY, (x, y, z, sp, sq) -> visitor.block(k, ar, c, x, y, z, sp, sq));
				}
				column++;
			}
			a = ours.readLine();
			b = theirs.readLine();
		}
	}

	/** The block id of a state text of these files ({@code Block{minecraft:stone}[...]} → {@code stone}). */
	static String blockId(String state) {
		int open = state.indexOf('{');
		int close = state.indexOf('}');
		String id = open >= 0 && close > open ? state.substring(open + 1, close) : state;
		int colon = id.indexOf(':');
		return colon >= 0 ? id.substring(colon + 1) : id;
	}

	/** Visits the blocks of two lines of one column that differ. */
	static void visitColumn(String ours, String theirs, int maxY, BlockVisitor visitor) {
		String[] p = ours.split(" ");
		String[] q = theirs.split(" ");
		if (!p[0].equals(q[0]) || !p[1].equals(q[1])) {
			throw new IllegalArgumentException("Different columns: " + p[0] + " " + p[1] + " and " + q[0] + " " + q[1]);
		}
		int x = Integer.parseInt(p[0]);
		int z = Integer.parseInt(p[1]);
		int i = 2;
		int j = 2;
		int y = bottom(p[i]);
		if (y != bottom(q[j])) {
			throw new IllegalArgumentException("Column " + x + " " + z + " starts at different heights");
		}
		while (y <= maxY) {
			int endP = i + 1 < p.length ? bottom(p[i + 1]) : maxY + 1;
			int endQ = j + 1 < q.length ? bottom(q[j + 1]) : maxY + 1;
			int end = Math.min(endP, endQ);
			String sp = state(p[i]);
			String sq = state(q[j]);
			if (!sp.equals(sq)) {
				for (int k = y; k < end; k++) {
					visitor.block(x, k, z, sp, sq);
				}
			}
			y = end;
			i += end == endP ? 1 : 0;
			j += end == endQ ? 1 : 0;
		}
	}

	private static int bottom(String run) {
		return Integer.parseInt(run, 0, run.indexOf(':'), 10);
	}

	private static String state(String run) {
		return run.substring(run.indexOf(':') + 1);
	}
}
