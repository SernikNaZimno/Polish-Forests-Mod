package pl.polishforests.worldgen.feature.plan;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.util.function.IntBinaryOperator;
import org.junit.jupiter.api.Test;
import pl.polishforests.worldgen.habitat.HabitatBiome;
import pl.polishforests.worldgen.habitat.Zone;
import pl.polishforests.worldgen.landscape.Noise;

/**
 * Step DR-R of docs/05-m3-drzewa.md: the provable tree codes ({@link Ecotone#provableTrees}) with the search skipped
 * where its cells hold one code, the pair facts of the region and the pure forests of the blend are those of the code
 * before the step (copied below), column by column of the chunk and its 8 neighbors, the columns that cannot be proved
 * among them: regions with unknown chunks, many forests, waterside zones and open land, with and without the wide blend,
 * in both scales.
 */
class EcotoneProvableDrrTest {
	private static final long SEED = 20260927L;

	@Test
	void theSameCodesAsBefore() {
		HabitatBiome[] forests = ForestBlend.FORESTS;
		int unknown = 0;
		int moved = 0;
		int all = 0;
		for (double k : new double[] {1.0, 0.5}) {
			Noise n = new Noise(77).derive("test.provable.drr");
			IntBinaryOperator world = (x, z) -> {
				double a = n.at(x, z, 110 * k);
				double b = n.at(x + 5_000, z - 3_000, 80 * k);
				double c = n.at(x - 9_000, z + 1_000, 60 * k);
				double d = n.at(x + 19_000, z + 7_000, 400 * k);
				if (c > 0.55) {
					return EcotoneTest.code(HabitatBiome.LAKE, Zone.NONE);
				}
				if (c > 0.45) {
					return EcotoneTest.code(HabitatBiome.HAY_MEADOW, Zone.HERB_FRINGE);
				}
				if (b > 0.4) {
					return EcotoneTest.code(HabitatBiome.HAY_MEADOW, Zone.NONE);
				}
				int f = (int) Math.floor((d + 1) * 40) * 2 + (a > 0.1 ? 1 : 0);
				return EcotoneTest.code(forests[Math.floorMod(f, forests.length)], Zone.NONE);
			};
			ForestBlend blend = new ForestBlend(SEED, k, world::applyAsInt);
			for (int cx = -9; cx < 9; cx++) {
				for (int cz = -9; cz < 9; cz++) {
					int missing = Math.floorMod(cx * 7 + cz, 12);
					int[] codes = new int[Ecotone.SPAN * Ecotone.SPAN];
					for (int i = 0; i < codes.length; i++) {
						int x = i / Ecotone.SPAN - Ecotone.REACH;
						int z = i % Ecotone.SPAN - Ecotone.REACH;
						int chunk = ((x >> 4) + 1) * 3 + (z >> 4) + 1;
						codes[i] = chunk == missing && chunk != 4 ? Ecotone.UNKNOWN : world.applyAsInt((cx << 4) + x, (cz << 4) + z);
					}
					Ecotone.Region region = new Ecotone.Region(cx, cz, codes, k).withBlend((cx + cz & 3) == 0 ? null : blend);
					for (int x = -Ecotone.REACH; x < 16 + Ecotone.REACH; x++) {
						for (int z = -Ecotone.REACH; z < 16 + Ecotone.REACH; z++) {
							int expected = provableTreesOf(region, SEED, Ecotone.TREES_SALT, x, z);
							assertEquals(expected, Ecotone.provableTreesOf(region, SEED, Ecotone.TREES_SALT, x, z),
									"column " + x + ", " + z + " of chunk " + cx + ", " + cz + " k " + k);
							all++;
							unknown += expected == Ecotone.UNKNOWN ? 1 : 0;
							moved += expected != Ecotone.UNKNOWN && expected != region.at(x, z) ? 1 : 0;
						}
					}
				}
			}
		}
		System.out.println("[provable DR-R] " + all + " columns equal, " + unknown + " unknown, " + moved + " with the code of another column");
		assertTrue(unknown > all / 50 && moved > all / 50, unknown + " unknown, " + moved + " moved of " + all);
	}

	/** {@code Ecotone.provableTreesOf} as before step DR-R. */
	static int provableTreesOf(Ecotone.Region region, long worldSeed, long salt, int x, int z) {
		int worldX = (region.chunkX() << 4) + x;
		int worldZ = (region.chunkZ() << 4) + z;
		int[] w = new int[2];
		System.arraycopy(Ecotone.warpAt(worldSeed, region.k(), worldX, worldZ), 0, w, 0, 2);
		int code = provableRamp(region, worldSeed, salt, x, z, w);
		if (region.blend() != null && ForestBlend.member(code) > 0) {
			// The wide blend (step Z1): a pure function of the column, its code and the world's lattice.
			float[] shares = new float[ForestBlend.SHARES];
			region.blendField().at(worldX + w[0], worldZ + w[1], shares);
			code = ForestBlend.pick(code, shares, ForestBlend.draw(worldSeed, salt, worldX, worldZ, 1));
		}
		return code;
	}

	/** {@code Ecotone.provableRamp} as before step DR-R. */
	private static int provableRamp(Ecotone.Region region, long worldSeed, long salt, int x, int z, int[] w) {
		int own = region.at(x, z);
		if (own == Ecotone.UNKNOWN || !Ecotone.takes(own)) {
			return own;
		}
		boolean blended = region.blend() != null;
		Ecotone.Layer layer = Ecotone.Layer.TREES;
		long seed = Noise.mix(worldSeed ^ Noise.mix(salt ^ 0xEC07_0E5AL));
		int worldX = (region.chunkX() << 4) + x;
		int worldZ = (region.chunkZ() << 4) + z;
		double[] u = Ecotone.vector(seed, worldX, worldZ, 1);
		double ux = u[0];
		double uz = u[1];
		int wx = w[0];
		int wz = w[1];
		double k = region.k();
		// One-sided belts: only waterside zones of the land are taken one-sided by the trees, at most this wide.
		int stickyLimit = Ecotone.kind(own) == Ecotone.Kind.SAND ? 0
				: (int) Math.min(Ecotone.REACH, Math.max(1, Math.round(Math.max(Ecotone.ZONE_TREES, Ecotone.TREE_ROW_TREES) * k)));
		if (stickyLimit > 0) {
			double f = 1 + 0.4 * wx / Ecotone.WARP;
			long limit = Math.max(1, Math.round(stickyLimit * 1.41));
			for (int width : Ecotone.WIDTHS) {
				if (width > limit) {
					continue;
				}
				for (int sgn = 1; sgn >= -1; sgn -= 2) {
					int dx = (int) Math.round(sgn * ux * width);
					int dz = (int) Math.round(sgn * uz * width);
					if (dx == 0 && dz == 0) {
						continue;
					}
					int other = region.at(x + dx, z + dz);
					if (other == Ecotone.UNKNOWN) {
						return Ecotone.UNKNOWN;
					}
					if (other == own) {
						continue;
					}
					int info = Ecotone.pairInfo(own, other, layer, k, blended);
					if ((info & Ecotone.STICKY) == 0) {
						continue;
					}
					if (Math.max(1, Math.round((info & Ecotone.BLOCKS) * f)) >= width) {
						return other;
					}
				}
			}
		}
		int bx = x;
		int bz = z;
		int base = own;
		int cap = Ecotone.REACH;
		if (wx != 0 || wz != 0) {
			int c = region.at(x + wx, z + wz);
			if (c == Ecotone.UNKNOWN) {
				return Ecotone.UNKNOWN;
			}
			if (c == own || (Ecotone.pairInfo(own, c, layer, k, blended) & Ecotone.FOLLOWS) != 0) {
				bx += wx;
				bz += wz;
				base = c;
				cap = Ecotone.REACH - Math.max(Math.abs(wx), Math.abs(wz));
			}
		}
		// The widest two-sided belt of any pair of tree codes: similar forests, 24 m·k.
		cap = (int) Math.min(cap, Math.min(Ecotone.REACH, Math.max(1, Math.round(24 * k))));
		for (int width : Ecotone.WIDTHS) {
			if (width > cap) {
				continue;
			}
			int dx = (int) Math.round(ux * width);
			int dz = (int) Math.round(uz * width);
			if (dx == 0 && dz == 0) {
				continue;
			}
			int other = region.at(bx + dx, bz + dz);
			if (other == Ecotone.UNKNOWN) {
				return Ecotone.UNKNOWN;
			}
			if (other == base) {
				continue;
			}
			int info = Ecotone.pairInfo(base, other, layer, k, blended);
			if ((info & Ecotone.SYMMETRIC) != 0 && (info & Ecotone.BLOCKS) >= width) {
				return other == own || (Ecotone.pairInfo(own, other, layer, k, blended) & Ecotone.FOLLOWS) != 0 ? other : base;
			}
		}
		return base;
	}
}
