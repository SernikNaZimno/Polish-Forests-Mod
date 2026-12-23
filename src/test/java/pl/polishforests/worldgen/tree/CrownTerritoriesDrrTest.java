package pl.polishforests.worldgen.tree;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.util.List;
import java.util.Random;
import org.junit.jupiter.api.Test;
import pl.polishforests.worldgen.landscape.Noise;

/**
 * Step DR-R of docs/05-m3-drzewa.md: the crown territories with the sites within the search of a tree only are those of
 * the code before the step ({@link CrownTerritoriesBeforeDrr}), column by column: in both scales of the game, closed
 * stands, stands with vacant candidates and the edge of open land, with and without young stands and gaps; and the site
 * of a candidate found by halves is the one of the tile.
 */
class CrownTerritoriesDrrTest {
	@Test
	void theSameTerritoriesAsBefore() {
		Random random = new Random(5);
		int trees = 0;
		int edges = 0;
		for (long seed : new long[] {20260927L, -7_345_123_987L, 42L}) {
			for (double k : new double[] {1, 0.5}) {
				ForestStandMap stands = new ForestStandMap(seed, k, 0.85);
				CrownTerritories.Session now = new CrownTerritories(seed, stands).session();
				CrownTerritoriesBeforeDrr.Session before = new CrownTerritoriesBeforeDrr(seed, stands).session();
				for (int i = 0; i < 80; i++) {
					int cx = random.nextInt(4_000) - 2_000;
					int cz = random.nextInt(4_000) - 2_000;
					Vacancies vacancies = vacancies(random, cx, cz);
					List<CrownTerritory> expected = before.chunk(cx, cz, vacancies);
					List<CrownTerritory> actual = now.chunk(cx, cz, vacancies);
					assertEquals(expected, actual, "chunk " + cx + ", " + cz + " seed " + seed + " k " + k);
					trees += actual.size();
					for (CrownTerritory t : actual) {
						edges += t.edge() ? 1 : 0;
						assertEquals(t, now.territory(t.x(), t.z(), vacancies));
					}
					for (int x = cx * 16; x < cx * 16 + 16; x++) {
						for (int z = cz * 16; z < cz * 16 + 16; z++) {
							CrownTerritoriesBeforeDrr.Site s = before.candidateSite(x, z);
							CrownTerritories.Site t = now.candidateSite(x, z);
							assertEquals(s == null ? null : s.toString(), t == null ? null : t.toString());
						}
					}
				}
			}
		}
		System.out.println("[territories DR-R] " + trees + " territories equal, " + edges + " with an edge");
		assertTrue(trees > 5_000 && edges > trees / 10, trees + " trees, " + edges + " edges");
	}

	private static Vacancies vacancies(Random random, int cx, int cz) {
		double vacant = random.nextInt(3) == 0 ? 0 : 0.6 * random.nextDouble();
		double nx = random.nextGaussian();
		double nz = random.nextGaussian();
		double off = random.nextBoolean() ? 1e9 : 30 * (random.nextDouble() - 0.2);
		long salt = random.nextLong();
		if (random.nextInt(6) == 0) {
			return null;
		}
		return new Vacancies() {
			@Override
			public boolean vacant(int x, int z) {
				return (x - cx * 16 - 8) * nx + (z - cz * 16 - 8) * nz > off || (Noise.key(x, z, salt) >>> 11) * 0x1.0p-53 < vacant;
			}

			@Override
			public boolean surelyVacant(int x, int z) {
				return (x + z & 3) != 0 && vacant(x, z);
			}
		};
	}
}
