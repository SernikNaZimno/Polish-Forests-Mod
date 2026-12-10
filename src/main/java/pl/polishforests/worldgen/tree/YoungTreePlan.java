package pl.polishforests.worldgen.tree;

import java.util.Arrays;
import pl.polishforests.worldgen.habitat.Species;
import pl.polishforests.worldgen.landscape.Noise;

/**
 * Step DR3 of docs/05-m3-drzewa.md: a young tree of a thicket, a nest or a mantle (1.5–8 blocks), a pure function of the
 * species, the height, the world seed and the column (rule ZW-1). The tree planner ({@link TreeShapePlan}) shapes the
 * crowns of the grown classes; scaled down below the pole stage its crown thins to a few leaves, so the young trees have a
 * shape of their own: a straight trunk of radius 1 px (2 px from {@value #THICK_FROM} blocks) and a dense crown around its
 * upper part, a narrow cone for the conifers ({@link SpeciesShape.Archetype#conifer}) and an ovoid for the broadleaves,
 * whose radius grows with the height ({@link #crownRadius}). No roots, no dead wood, no crown territory.
 */
public final class YoungTreePlan {
	/** Height (blocks) from which the trunk has a radius of 2 px. */
	public static final int THICK_FROM = 5;
	/** Crown length over the height: conifers, broadleaves [S]. */
	public static final double CONIFER_CROWN = 0.75;
	public static final double BROADLEAF_CROWN = 0.6;

	private YoungTreePlan() {
	}

	/** The crown radius (blocks) of a young tree of a height (blocks): 0.2 h + 0.7 within 1.2–2.4 [S]. */
	public static double crownRadius(double height) {
		return Math.clamp(0.2 * height + 0.7, 1.2, 2.4);
	}

	/** Whether the species grows a conifer's crown. */
	public static boolean conifer(Species species) {
		SpeciesShape shape = SpeciesShape.of(species);
		return shape != null && shape.archetype().conifer();
	}

	/**
	 * The voxels of a young tree at (x, y, z) (y: the block above the ground), {@code height} blocks tall (rounded, at
	 * least 2): the trunk up to the block below the top, the crown from {@code height × (1 − crown length)} to the top block.
	 */
	public static TreeVoxels tree(Species species, double height, long worldSeed, int x, int y, int z) {
		int h = Math.max(2, (int) Math.round(height));
		boolean conifer = conifer(species);
		int trunk = h - 1;
		int[] wood = new int[trunk];
		byte[] radius = new byte[trunk];
		byte[] parent = new byte[trunk];
		int[] parentIndex = new int[trunk];
		byte[] bark = new byte[trunk];
		byte r = (byte) (h >= THICK_FROM ? 2 : 1);
		for (int i = 0; i < trunk; i++) {
			wood[i] = TreeVoxels.pack(0, i, 0);
			radius[i] = i == trunk - 1 && r > 1 ? 1 : r;
			parent[i] = TreeVoxels.DOWN;
			parentIndex[i] = i - 1;
			bark[i] = TreeVoxels.LOWER;
		}
		int base = Math.max(1, (int) Math.round(h * (1 - (conifer ? CONIFER_CROWN : BROADLEAF_CROWN))));
		double big = crownRadius(h);
		long seed = Noise.mix(worldSeed ^ Noise.key(x, z, 0x70_0E6L));
		int[] leaves = new int[64];
		byte[] distance = new byte[64];
		int n = 0;
		int top = h - 1;
		for (int dy = base; dy <= top; dy++) {
			double t = top == base ? 1 : (dy - base) / (double) (top - base);
			// A cone narrowing to the top for the conifers; an ovoid widest at a third of the crown for the broadleaves.
			double rr = conifer ? big * (1 - 0.8 * t) + 0.25 : big * Math.sqrt(Math.max(0, 1 - Math.pow((t - 0.35) / 0.75, 2))) + 0.25;
			int reach = (int) Math.ceil(rr);
			for (int dx = -reach; dx <= reach; dx++) {
				for (int dz = -reach; dz <= reach; dz++) {
					if (dx == 0 && dz == 0 && dy < trunk) {
						continue;
					}
					double d2 = dx * dx + dz * dz;
					// A ragged edge: the outer leaves from the hash of the leaf.
					double jitter = 0.6 * unit(Noise.mix(seed ^ TreeVoxels.pack(dx, dy, dz))) - 0.3;
					if (d2 > (rr + jitter) * (rr + jitter)) {
						continue;
					}
					if (n == leaves.length) {
						leaves = Arrays.copyOf(leaves, 2 * n);
						distance = Arrays.copyOf(distance, 2 * n);
					}
					leaves[n] = TreeVoxels.pack(dx, dy, dz);
					distance[n] = (byte) Math.min(6, Math.max(1, Math.abs(dx) + Math.abs(dz) + Math.max(0, dy - (trunk - 1))));
					n++;
				}
			}
		}
		return new TreeVoxels(x, y, z, wood, radius, parent, parentIndex, bark, Arrays.copyOf(leaves, n), Arrays.copyOf(distance, n),
				h);
	}

	/**
	 * The voxels of a young tree without the leaves outside the columns [minX, minX + 15] x [minZ, minZ + 15] (its chunk):
	 * the young trees of a chunk write only into it, so where the dense crowns of two chunks meet, the leaves do not depend
	 * on the order in which the chunks are decorated (the crowns of the young trees have no territories). The trunk stands
	 * in its own column, so the wood stays whole.
	 */
	public static TreeVoxels clip(TreeVoxels v, int minX, int minZ) {
		int n = v.leafCount();
		int kept = 0;
		for (int i = 0; i < n; i++) {
			kept += inside(v.x() + v.leafX(i), v.z() + v.leafZ(i), minX, minZ) ? 1 : 0;
		}
		if (kept == n) {
			return v;
		}
		int[] leaves = new int[kept];
		byte[] distance = new byte[kept];
		int k = 0;
		for (int i = 0; i < n; i++) {
			if (inside(v.x() + v.leafX(i), v.z() + v.leafZ(i), minX, minZ)) {
				leaves[k] = TreeVoxels.pack(v.leafX(i), v.leafY(i), v.leafZ(i));
				distance[k++] = (byte) v.leafDistance(i);
			}
		}
		int w = v.woodCount();
		int[] wood = new int[w];
		byte[] radius = new byte[w];
		byte[] parent = new byte[w];
		int[] parentIndex = new int[w];
		byte[] bark = new byte[w];
		for (int i = 0; i < w; i++) {
			wood[i] = TreeVoxels.pack(v.woodX(i), v.woodY(i), v.woodZ(i));
			radius[i] = (byte) v.radius(i);
			parent[i] = (byte) v.parent(i);
			parentIndex[i] = v.parentIndex(i);
			bark[i] = (byte) v.bark(i);
		}
		return new TreeVoxels(v.x(), v.y(), v.z(), wood, radius, parent, parentIndex, bark, leaves, distance, v.height());
	}

	/** Whether column (x, z) lies in the chunk whose first column is (minX, minZ). */
	public static boolean inside(int x, int z, int minX, int minZ) {
		return x >= minX && x < minX + 16 && z >= minZ && z < minZ + 16;
	}

	private static double unit(long h) {
		return (h >>> 11) * 0x1.0p-53;
	}
}
