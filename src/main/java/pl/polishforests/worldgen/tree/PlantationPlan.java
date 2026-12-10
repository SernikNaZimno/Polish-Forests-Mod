package pl.polishforests.worldgen.tree;

import pl.polishforests.worldgen.landscape.Noise;

/**
 * The plantation of a managed stand in its young stage {@link AgeClass#PLANTATION} (step DR3 of docs/05-m3-drzewa.md, rule
 * ZW-1: a pure function of the world seed, the stand and the column, without game classes): young trees of 1–3 blocks in
 * straight rows, never saplings of the mod (rule ZM-7: a sapling grows by random ticks into a tree of 12–17 blocks, so the
 * plantation would grow into a forest and add the cost of the ticks).
 *
 * <p><b>Rows</b> (M3-13): straight inside the stand, the direction from a hash of the stand ({@value #DIRECTIONS} directions
 * over a half turn), {@value #ROW_SPACING} blocks between the rows and {@value #TREE_SPACING} blocks between the trees of a
 * row, the lattice shifted by the stand's own offsets; a lattice point is a tree with the chance {@value #KEEP} (the losses
 * of a plantation), so the mean is 256 / ({@value #ROW_SPACING} · {@value #TREE_SPACING}) · {@value #KEEP} ≈ 40.5 trees per
 * chunk (M3-14: 40–48 at the start). The borders of the plantation are the borders of its stand, irregular (rule ZW-6,
 * Z10); the rows are straight only inside it. The tree of a lattice point stands at the column holding the point, so two
 * points (at least {@value #TREE_SPACING} blocks apart) never share a column.
 *
 * <p><b>Furrows</b> (M3-21): the line of each row, one block wide, is the furrow the trees were planted into; the tree stand
 * covers it with litter or needles above the soil (the top of the soil itself does not change, so the terrain stays bit
 * for bit).
 *
 * <p><b>Trees</b> ({@link #tree}): a trunk of radius 1 px of one or two blocks and leaves on top and around the top of the
 * trunk; no roots, no dead wood, no crown territory.
 */
public final class PlantationPlan {
	/** Blocks between the rows (M3-14). */
	public static final int ROW_SPACING = 3;
	/** Blocks between the trees of a row (M3-14). */
	public static final int TREE_SPACING = 2;
	/** Chance of a lattice point to hold a tree (the losses of a plantation) [S]. */
	public static final double KEEP = 0.98;
	/** Directions of the rows over a half turn (every 15 degrees). */
	public static final int DIRECTIONS = 12;
	/** Shares of the tree heights 1, 2 and 3 blocks [S]. */
	static final double[] HEIGHTS = {0.2, 0.5, 0.3};
	/** Salt of the rows (the field {@code feature.plantation.rows} of docs/05 ZM-2; a new field, a new salt). */
	public static final String ROWS_SALT = "feature.plantation.rows";

	private PlantationPlan() {
	}

	/**
	 * The rows of a stand: the direction (cosine and sine of the angle of a row), the offset of the rows across them and
	 * of the trees along them, and the key of the stand.
	 */
	public record Rows(double cos, double sin, double across, double along, long key) {
		/** Distance of the point (px, pz) along the rows. */
		double u(double px, double pz) {
			return px * cos + pz * sin;
		}

		/** Distance of the point (px, pz) across the rows. */
		double w(double px, double pz) {
			return -px * sin + pz * cos;
		}

		/** Index of the row nearest to column (x, z) (the row of its center). */
		public int row(int x, int z) {
			return (int) Math.round((w(x + 0.5, z + 0.5) - across) / ROW_SPACING);
		}
	}

	/** The rows of the stand {@code key} (its {@link StandMap#standKey}) in a world. */
	public static Rows rows(long worldSeed, long key) {
		Noise n = new Noise(worldSeed).derive(ROWS_SALT);
		int i = (int) (key >> 32);
		int j = (int) key;
		int direction = (int) Math.floor(n.unit(i, j, 1) * DIRECTIONS);
		double angle = Math.PI * direction / DIRECTIONS;
		return new Rows(Math.cos(angle), Math.sin(angle), n.unit(i, j, 2) * ROW_SPACING, n.unit(i, j, 3) * TREE_SPACING, key);
	}

	/** A tree of the plantation: its column, its row and its place in the row. */
	@FunctionalInterface
	public interface Sink {
		void tree(int x, int z, int row, int index);
	}

	/**
	 * The trees of the rows whose columns lie in the square [minX, minX + size) × [minZ, minZ + size), whatever stand the
	 * columns belong to (the caller keeps those of the stand of the rows).
	 */
	public static void trees(Rows r, long worldSeed, int minX, int minZ, int size, Sink sink) {
		double wMin = Double.MAX_VALUE;
		double wMax = -Double.MAX_VALUE;
		double uMin = Double.MAX_VALUE;
		double uMax = -Double.MAX_VALUE;
		for (int c = 0; c < 4; c++) {
			double px = minX + ((c & 1) == 0 ? 0 : size);
			double pz = minZ + ((c & 2) == 0 ? 0 : size);
			wMin = Math.min(wMin, r.w(px, pz));
			wMax = Math.max(wMax, r.w(px, pz));
			uMin = Math.min(uMin, r.u(px, pz));
			uMax = Math.max(uMax, r.u(px, pz));
		}
		int i0 = (int) Math.ceil((wMin - r.across()) / ROW_SPACING);
		int i1 = (int) Math.floor((wMax - r.across()) / ROW_SPACING);
		int j0 = (int) Math.ceil((uMin - r.along()) / TREE_SPACING);
		int j1 = (int) Math.floor((uMax - r.along()) / TREE_SPACING);
		long seed = Noise.mix(worldSeed ^ Noise.mix(r.key() ^ 0x51A7_7A71_0E5DL));
		for (int i = i0; i <= i1; i++) {
			double w = r.across() + i * ROW_SPACING;
			for (int j = j0; j <= j1; j++) {
				double u = r.along() + j * TREE_SPACING;
				double px = u * r.cos() - w * r.sin();
				double pz = u * r.sin() + w * r.cos();
				int x = (int) Math.floor(px);
				int z = (int) Math.floor(pz);
				if (x < minX || x >= minX + size || z < minZ || z >= minZ + size) {
					continue;
				}
				if (unit(Noise.mix(seed ^ Noise.mix(i * 0x9E37_79B9_7F4A_7C15L + j * 0xC2B2_AE3D_27D4_EB4FL))) >= KEEP) {
					continue;
				}
				sink.tree(x, z, i, j);
			}
		}
	}

	/** Whether column (x, z) lies on the furrow of a row (the line of the row, one block wide). */
	public static boolean furrow(Rows r, int x, int z) {
		double w = r.w(x + 0.5, z + 0.5) - r.across();
		double d = w - ROW_SPACING * Math.round(w / ROW_SPACING);
		return Math.abs(d) < 0.5;
	}

	/** The height in blocks (1–3, {@link #HEIGHTS}) of the tree at column (x, z). */
	public static int height(long worldSeed, int x, int z) {
		double u = unit(Noise.mix(worldSeed ^ Noise.key(x, z, 0x7EE1_0BE1L)));
		double edge = 0;
		for (int h = 0; h < HEIGHTS.length; h++) {
			edge += HEIGHTS[h];
			if (u < edge) {
				return h + 1;
			}
		}
		return HEIGHTS.length;
	}

	/**
	 * The voxels of a young tree of the plantation at (x, y, z) (y: the block above the ground), {@code height} blocks tall
	 * (1–3): a trunk of radius 1 px ({@code max(1, height − 1)} blocks), a leaf on top of it (from 2 blocks) and leaves on
	 * the four sides of the top trunk block, of which one may be missing (from the hash of the column). Leaf distance 1.
	 */
	public static TreeVoxels tree(long worldSeed, int x, int y, int z, int height) {
		int trunk = Math.max(1, Math.min(2, height - 1));
		int[] wood = new int[trunk];
		byte[] radius = new byte[trunk];
		byte[] parent = new byte[trunk];
		int[] parentIndex = new int[trunk];
		byte[] bark = new byte[trunk];
		for (int i = 0; i < trunk; i++) {
			wood[i] = TreeVoxels.pack(0, i, 0);
			radius[i] = 1;
			parent[i] = TreeVoxels.DOWN;
			parentIndex[i] = i - 1;
			bark[i] = TreeVoxels.LOWER;
		}
		long h = Noise.mix(worldSeed ^ Noise.key(x, z, 0x1EAF_5EEDL));
		int missing = (h & 3) == 0 ? -1 : (int) (h >>> 2 & 3);
		int[] leaves = new int[5];
		int n = 0;
		int top = trunk - 1;
		int[][] sides = {{1, 0}, {-1, 0}, {0, 1}, {0, -1}};
		for (int s = 0; s < 4; s++) {
			if (s != missing) {
				leaves[n++] = TreeVoxels.pack(sides[s][0], top, sides[s][1]);
			}
		}
		if (height >= 2) {
			leaves[n++] = TreeVoxels.pack(0, trunk, 0);
		}
		int[] l = java.util.Arrays.copyOf(leaves, n);
		byte[] distance = new byte[n];
		java.util.Arrays.fill(distance, (byte) 1);
		return new TreeVoxels(x, y, z, wood, radius, parent, parentIndex, bark, l, distance, height);
	}

	private static double unit(long h) {
		return (h >>> 11) * 0x1.0p-53;
	}
}
