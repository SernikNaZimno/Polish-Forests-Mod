package pl.polishforests.worldgen.tree;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.util.Random;
import org.junit.jupiter.api.Test;
import pl.polishforests.worldgen.habitat.Species;
import pl.polishforests.worldgen.landscape.Noise;

/**
 * Step DR-R of docs/05-m3-drzewa.md: the root planner that asks for the kind of a candidate only where it decides gives
 * the roots of the code before the step ({@link RootPlanBeforeDrr}), block by block: every species, layer and age class,
 * trees of stands in both scales, with and without the kinds of the candidates, on slopes with columns closed to roots,
 * on mineral soil and on peat.
 */
class RootPlanDrrTest {
	@Test
	void theSameRootsAsBefore() {
		Random random = new Random(9);
		Species[] species = SpeciesShape.species().toArray(new Species[0]);
		int trees = 0;
		int blocks = 0;
		int flares = 0;
		for (long seed : new long[] {20260927L, -7_345_123_987L}) {
			for (double k : new double[] {1, 0.5}) {
				CrownTerritories.Session session = new CrownTerritories(seed, new ForestStandMap(seed, k, 0.85)).session();
				for (int i = 0; i < 90; i++) {
					int cx = random.nextInt(4_000) - 2_000;
					int cz = random.nextInt(4_000) - 2_000;
					double sx = random.nextInt(3) == 0 ? random.nextGaussian() * 0.5 : 0;
					double sz = random.nextInt(3) == 0 ? random.nextGaussian() * 0.5 : 0;
					boolean gaps = random.nextInt(3) == 0;
					long salt = random.nextLong();
					TreeShapePlan.Ground ground = (x, z) -> gaps && (Noise.key(x, z, salt) & 15) == 0 ? TreeShapePlan.Ground.UNKNOWN
							: 70 + (int) Math.floor(sx * (x - cx * 16) + sz * (z - cz * 16));
					for (CrownTerritories.Site s : session.tile(cx, cz)) {
						int y = ground.top(s.x(), s.z());
						RootPlan.Request r = new RootPlan.Request(species[random.nextInt(species.length)], s.layer(), s.age(), seed, s.x(),
								(y == TreeShapePlan.Ground.UNKNOWN ? 70 : y) + 1, s.z(), 1 + random.nextInt(8), ground,
								random.nextInt(10) == 0 ? null : session.trunks(), random.nextInt(4) == 0 ? null : session.rootKinds(),
								random.nextInt(5) == 0);
						RootVoxels expected = RootPlanBeforeDrr.plan(r);
						RootVoxels actual = RootPlan.plan(r);
						assertEquals(expected, actual, r::toString);
						trees++;
						blocks += actual.rootCount();
						flares += actual.flareCount();
					}
				}
			}
		}
		System.out.println("[roots DR-R] " + trees + " trees equal, " + blocks + " root blocks, " + flares + " flares");
		assertTrue(trees > 5_000 && blocks > 20 * trees / 4 && flares > trees / 10, trees + " trees, " + blocks + ", " + flares);
	}
}
