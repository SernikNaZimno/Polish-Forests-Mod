package pl.polishforests.command;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNotNull;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.util.List;
import org.junit.jupiter.api.Test;
import pl.polishforests.worldgen.habitat.Habitat;
import pl.polishforests.worldgen.habitat.HabitatBiome;
import pl.polishforests.worldgen.habitat.HabitatClassifier;
import pl.polishforests.worldgen.landscape.LandscapeModel;
import pl.polishforests.worldgen.landscape.LandscapeScale;

/**
 * DP-218: {@code /polishforests find biome willow_scrub} in the gameplay scale. Only the banks of the largest rivers are
 * wide enough for the biome there, tens of kilometers from most places. The wide lattice tested over a million columns on
 * the way: 19 s from the middle of the test world, and the time limit of the command (60 s) from other places.
 */
class LargeRiverSearchTest {
	/** Half of the time limit of the command; the search itself takes about a second. */
	private static final long LIMIT_NS = 30_000_000_000L;

	private static double distance(double ox, double oz) {
		HabitatTargets.World world = PolishForestsCommandsTest.world(LandscapeScale.GAMEPLAY, HabitatClassifier.Mode.NATURAL);
		long end = System.nanoTime() + LIMIT_NS;
		double[] p = HabitatTargets.locate(world, HabitatBiome.WILLOW_SCRUB, ox, oz, () -> System.nanoTime() > end);
		assertNotNull(p, "no willow scrub found from " + ox + ", " + oz);
		assertEquals(HabitatBiome.WILLOW_SCRUB, Habitat.biome(world.code(p[0], p[1])));
		return Math.hypot(p[0] - ox, p[1] - oz);
	}

	@Test
	void theWillowScrubIsFoundFarFromTheLargeRivers() {
		// The wide lattice gave up here.
		distance(20_000, 5_000);
	}

	@Test
	void theBanksOfALargeRiverLieWithinItsReach() {
		// The search ends when no later river can have a nearer bank, so a longer river would hide the nearest place.
		LandscapeModel model = PolishForestsCommandsTest.world(LandscapeScale.GAMEPLAY, HabitatClassifier.Mode.NATURAL).model();
		double cell = model.largeRiverSpacing();
		int rivers = 0;
		double farthest = 0;
		for (int i = -8; i <= 8; i++) {
			for (int j = -8; j <= 8; j++) {
				List<double[]> banks = model.largeRiverBanks(i * cell, j * cell, 0, 64, 10);
				rivers += banks.isEmpty() ? 0 : 1;
				for (double[] p : banks) {
					// The point asked for may be the far corner of the grid cell.
					farthest = Math.max(farthest, Math.max(Math.hypot(p[0] - i * cell, p[1] - j * cell),
							Math.hypot(p[0] - (i + 1) * cell, p[1] - (j + 1) * cell)));
				}
			}
		}
		assertTrue(rivers > 100, rivers + " rivers");
		assertTrue(farthest <= model.largeRiverReach(), "a bank " + Math.round(farthest) + " m away, reach " + model.largeRiverReach());
	}

	@Test
	void theWillowScrubIsFoundAtLeastAsNearAsOnTheLattice() {
		double d = distance(0, -20_000);
		assertTrue(d <= 16_880, "the lattice found a place 16 879 m away, the search along the rivers " + Math.round(d) + " m");
	}
}
