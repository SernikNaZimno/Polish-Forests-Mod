package pl.polishforests.worldgen.tree;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Locale;
import java.util.Set;
import org.junit.jupiter.api.Test;

/**
 * Step DR3 of docs/05-m3-drzewa.md: the rows of a plantation ({@link PlantationPlan}, M3-13, M3-14, M3-21): straight rows
 * {@value PlantationPlan#ROW_SPACING} blocks apart with trees every {@value PlantationPlan#TREE_SPACING} blocks along them,
 * 40–48 trees per chunk, a direction of its own for each stand, the same trees whatever squares (chunks) ask for them and
 * in whatever order, furrows one block wide along the rows, and small trees of 1–3 blocks of radius 1 px.
 */
class PlantationPlanTest {
	private static final long SEED = 20260927L;

	private static List<int[]> trees(PlantationPlan.Rows rows, int minX, int minZ, int size) {
		List<int[]> out = new ArrayList<>();
		PlantationPlan.trees(rows, SEED, minX, minZ, size, (x, z, row, index) -> out.add(new int[] {x, z, row, index}));
		return out;
	}

	@Test
	void rowsAreThreeBlocksApartAndTreesTwoBlocksAlong() {
		for (long key = 0; key < 40; key++) {
			PlantationPlan.Rows rows = PlantationPlan.rows(SEED, key * 0x1_0000_0001L);
			List<int[]> t = trees(rows, 0, 0, 64);
			for (int[] a : t) {
				for (int[] b : t) {
					if (a == b) {
						continue;
					}
					double d = Math.hypot(a[0] - b[0], a[1] - b[1]);
					// Two trees never share a column, and neighbors of a row lie about 2 blocks apart (the floor of the
					// lattice point to its column moves a tree by less than one block on each axis).
					assertTrue(d > 0, "two trees in one column");
					if (a[2] == b[2] && Math.abs(a[3] - b[3]) == 1) {
						assertEquals(PlantationPlan.TREE_SPACING, d, Math.sqrt(2) + 1e-9, "neighbors of a row");
					}
				}
				// The tree lies on its row: its distance across the rows is a multiple of the spacing, up to the floor.
				double w = rows.w(a[0] + 0.5, a[1] + 0.5) - rows.across();
				assertEquals(a[2] * PlantationPlan.ROW_SPACING, w, Math.sqrt(0.5) + 1e-9, "a tree off its row");
			}
		}
	}

	@Test
	void densityIsFortyToFortyEightTreesPerChunk() {
		long all = 0;
		int chunks = 0;
		for (long key = 0; key < 20; key++) {
			PlantationPlan.Rows rows = PlantationPlan.rows(SEED, key * 0x7_0000_0003L);
			for (int a = 0; a < 6; a++) {
				for (int b = 0; b < 6; b++) {
					all += trees(rows, a << 4, b << 4, 16).size();
					chunks++;
				}
			}
		}
		double mean = (double) all / chunks;
		System.out.printf(Locale.ROOT, "[plantation] %.1f trees per chunk%n", mean);
		assertTrue(mean >= 40 && mean <= 48, "trees per chunk " + mean + " outside M3-14 (40–48)");
	}

	@Test
	void chunksGiveTheTreesOfTheWholeSquareInAnyOrder() {
		PlantationPlan.Rows rows = PlantationPlan.rows(SEED, 0x0000_0005_FFFF_FFFDL);
		Set<Long> whole = new HashSet<>();
		for (int[] t : trees(rows, -32, -32, 64)) {
			whole.add((long) t[0] << 32 ^ (t[1] & 0xFFFF_FFFFL));
		}
		Set<Long> forward = new HashSet<>();
		Set<Long> backward = new HashSet<>();
		for (int a = -2; a < 2; a++) {
			for (int b = -2; b < 2; b++) {
				for (int[] t : trees(rows, a << 4, b << 4, 16)) {
					forward.add((long) t[0] << 32 ^ (t[1] & 0xFFFF_FFFFL));
				}
				for (int[] t : trees(rows, (-a - 1) << 4, (-b - 1) << 4, 16)) {
					backward.add((long) t[0] << 32 ^ (t[1] & 0xFFFF_FFFFL));
				}
			}
		}
		assertEquals(whole, forward, "the chunks give the trees of the square");
		assertEquals(whole, backward, "the order of the chunks does not matter");
	}

	@Test
	void standsHaveTheirOwnDirections() {
		Set<Long> directions = new HashSet<>();
		for (long key = 0; key < 200; key++) {
			PlantationPlan.Rows r = PlantationPlan.rows(SEED, key << 32 | key * 7);
			directions.add(Math.round(Math.toDegrees(Math.atan2(r.sin(), r.cos()))));
			assertEquals(r, PlantationPlan.rows(SEED, key << 32 | key * 7), "the rows are a function of the stand");
		}
		assertEquals(PlantationPlan.DIRECTIONS, directions.size(), "every direction of the half turn in 200 stands");
		for (long d : directions) {
			assertEquals(0, d % 15, "a direction off the 15° steps: " + d);
		}
	}

	@Test
	void furrowsAreOneBlockWideAlongTheRows() {
		PlantationPlan.Rows rows = PlantationPlan.rows(SEED, 0x0000_0002_0000_0009L);
		int furrows = 0;
		for (int x = 0; x < 48; x++) {
			for (int z = 0; z < 48; z++) {
				furrows += PlantationPlan.furrow(rows, x, z) ? 1 : 0;
			}
		}
		double share = furrows / (48.0 * 48);
		assertEquals(1.0 / PlantationPlan.ROW_SPACING, share, 0.05, "share of the furrow columns");
	}

	@Test
	void treesAreSmallAndThin() {
		int[] heights = new int[4];
		for (int x = 0; x < 64; x++) {
			for (int z = 0; z < 64; z++) {
				int h = PlantationPlan.height(SEED, x, z);
				assertTrue(h >= 1 && h <= 3, "height " + h);
				heights[h]++;
				TreeVoxels v = PlantationPlan.tree(SEED, x, 65, z, h);
				assertTrue(v.woodCount() >= 1 && v.woodCount() <= 2, "trunk blocks");
				assertTrue(v.leafCount() >= 3, "leaves");
				for (int i = 0; i < v.woodCount(); i++) {
					assertEquals(1, v.radius(i), "radius of a young trunk");
					assertEquals(0, v.woodX(i), "a trunk off its column");
					assertEquals(0, v.woodZ(i), "a trunk off its column");
				}
				for (int i = 0; i < v.leafCount(); i++) {
					assertTrue(v.leafY(i) < h, "a leaf above the tree's height");
				}
			}
		}
		for (int h = 1; h <= 3; h++) {
			assertEquals(PlantationPlan.HEIGHTS[h - 1], heights[h] / 4096.0, 0.03, "share of height " + h);
		}
	}
}
