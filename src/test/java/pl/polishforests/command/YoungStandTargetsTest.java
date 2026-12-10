package pl.polishforests.command;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNotNull;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.util.List;
import java.util.Locale;
import org.junit.jupiter.api.Test;
import pl.polishforests.worldgen.feature.plan.YoungStandPlan;
import pl.polishforests.worldgen.habitat.HabitatClassifier;
import pl.polishforests.worldgen.landscape.LandscapeScale;
import pl.polishforests.worldgen.tree.AgeClass;
import pl.polishforests.worldgen.tree.ForestStandMap;

/**
 * Step DR3 of docs/05-m3-drzewa.md: {@code /polishforests find stand clearcut|plantation|thicket} finds from (0, 0) of the
 * test seed, in the gameplay scale, a column of a managed stand of the stage where the tree stand clears or plants it
 * ({@link YoungStandPlan#use}: a bare clearcut, outside the groups of old trees and the fellings in nests, a plantation, a
 * thicket); the ids of the stages are among the arguments of {@code find stand}.
 */
class YoungStandTargetsTest {
	@Test
	void everyYoungStageIsFoundFromTheOrigin() {
		HabitatTargets.World world = PolishForestsCommandsTest.world(LandscapeScale.GAMEPLAY, HabitatClassifier.Mode.NATURAL);
		long seed = PolishForestsCommandsTest.SEED;
		ForestStandMap map = new ForestStandMap(seed, world.model().scale().local(), 0.85).withYoungStands(true);
		List<String> ids = PolishForestsCommands.standIds().toList();
		for (AgeClass stage : AgeClass.young()) {
			assertTrue(ids.contains(stage.id()), "find stand " + stage.id());
			long t0 = System.nanoTime();
			double[] p = HabitatTargets.locate(world, seed, map, stage, 0, 0, () -> false);
			assertNotNull(p, stage + " not found");
			int x = (int) Math.floor(p[0]);
			int z = (int) Math.floor(p[1]);
			System.out.printf(Locale.ROOT, "[young] find stand %s: %d, %d (%.0f m) in %.1f s%n", stage.id(), x, z, Math.hypot(x, z),
					(System.nanoTime() - t0) / 1e9);
			assertEquals(stage, map.youngStage(x, z));
			YoungStandPlan.Use use = YoungStandPlan.use(map, seed, world.code(p[0], p[1]), x, z);
			YoungStandPlan.Use want = switch (stage) {
				case CLEARCUT -> YoungStandPlan.Use.CLEAR;
				case PLANTATION -> YoungStandPlan.Use.PLANTATION;
				default -> YoungStandPlan.Use.THICKET;
			};
			assertEquals(want, use, stage + " at " + x + ", " + z);
		}
	}
}
