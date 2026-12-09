package pl.polishforests.worldgen.feature.plan;

import static org.junit.jupiter.api.Assertions.assertEquals;

import java.util.Locale;
import org.junit.jupiter.api.Test;
import pl.polishforests.worldgen.chunk.PolandScale;

/**
 * Step OP2 of docs/04-pionowy-wycinek.md (the tree stand planner optimized without a change of the result): the plans of
 * the tree stand of the game ({@link StandCostHarness}: territories, voxels and roots of every procedural tree) on the
 * habitats of the landscape model around the sites of the cost test, in both scales, equal the hashes recorded on the
 * base commit of the step (bf71f3c), planned in one thread and again in four threads (the chunks taken in the order of
 * the game from one queue, the memos shared by the threads). The stand map of the world type "Default + Polish
 * Forests" (a seed of its own, DP-208) is covered by the gameplay sites planned with that stand seed (the habitats are
 * the "Poland" ones: the vanilla terrain needs the game). Step DR1 of docs/05-m3-drzewa.md: the hashes of bf71f3c hold for
 * the palette without the composition types and the larch admixture ({@link #withoutDr1}); the full palette has hashes of
 * its own ({@link #DR1}).
 */
class StandPlanHashTest {
	/** Side of the square of chunks around each site. */
	private static final int SIDE = 3;
	/** Hashes on bf71f3c: realistic, gameplay, gameplay with the stand seed of "Default + Polish Forests". */
	private static final long[] BEFORE_OP2 = {5221152611034046203L, 2150568708604832314L, -198598704043865790L};
	/**
	 * Step DR1 of docs/05-m3-drzewa.md: the hashes with the composition types and the larch admixture of the palette (the
	 * world changes on purpose); the palette without them still plans as before OP2 ({@link #BEFORE_OP2}), so the step
	 * changes the plans only through them. The sites of the "Poland" seed draw no type and no larch (their 3 × 3 chunks lie
	 * in natural stands or forests without them), so their hashes stay; those of the stand seed of "Default + Polish
	 * Forests" change.
	 */
	private static final long[] DR1 = {5221152611034046203L, 2150568708604832314L, 8886657493479839224L};
	/**
	 * Step DR2 of docs/05-m3-drzewa.md: the hashes with the aspen's clonal groups and the sessile oak's split of the palette
	 * (the world changes on purpose); the palette without them still plans as in step DR1 ({@link #DR1}).
	 */
	private static final long[] DR2 = {7013911319424379943L, 6708798445199117567L, -8572719906530645520L};

	/** Step DR2: the generated palette without the clonal groups and the split (as step DR1 planned). */
	static TreeStandPlan.Palette withoutDr2() {
		java.util.List<TreeStandPlan.Rule> rules = new java.util.ArrayList<>();
		for (TreeStandPlan.Rule r : GeneratedTreePalette.load().palette.rules()) {
			rules.add(r.layers() == null ? r : r.withLayers(r.layers().withDr2(null, null)));
		}
		return new TreeStandPlan.Palette(rules);
	}

	/** Step DR1: the generated palette without the canopies of the composition types and without the admixture. */
	static TreeStandPlan.Palette withoutDr1() {
		java.util.List<TreeStandPlan.Rule> rules = new java.util.ArrayList<>();
		for (TreeStandPlan.Rule r : GeneratedTreePalette.load().palette.rules()) {
			rules.add(r.layers() == null ? r : r.withLayers(r.layers().with(null, null).withDr2(null, null)));
		}
		return new TreeStandPlan.Palette(rules);
	}

	@Test
	void plansAsBeforeTheStepInOneAndFourThreads() {
		long[] hashes = new long[3];
		long[] dr1Hashes = new long[3];
		long[] dr2Hashes = new long[3];
		TreeStandPlan.Palette before = withoutDr1();
		TreeStandPlan.Palette dr1Palette = withoutDr2();
		int i = 0;
		for (PolandScale scale : PolandScale.values()) {
			StandCostHarness.World w = new StandCostHarness.World(scale);
			for (StandCostHarness.Site s : StandCostHarness.SITES) {
				if (s.scale() == scale) {
					w.prepare(s, SIDE);
				}
			}
			for (StandCostHarness.StandSeed seed : StandCostHarness.StandSeed.values()) {
				if (scale == PolandScale.REALISTIC && seed == StandCostHarness.StandSeed.VANILLA_FORESTS) {
					continue;
				}
				StandCostHarness.Timers t = new StandCostHarness.Timers(false);
				long one = StandCostHarness.run(w, StandCostHarness.SITES, SIDE, seed, 1, t, before);
				long four = StandCostHarness.run(w, StandCostHarness.SITES, SIDE, seed, 4, new StandCostHarness.Timers(true), before);
				long dr1 = StandCostHarness.run(w, StandCostHarness.SITES, SIDE, seed, 1, new StandCostHarness.Timers(false), dr1Palette);
				long dr1Four = StandCostHarness.run(w, StandCostHarness.SITES, SIDE, seed, 4, new StandCostHarness.Timers(true), dr1Palette);
				long dr2 = StandCostHarness.run(w, StandCostHarness.SITES, SIDE, seed, 1, new StandCostHarness.Timers(false));
				long dr2Four = StandCostHarness.run(w, StandCostHarness.SITES, SIDE, seed, 4, new StandCostHarness.Timers(true));
				System.out.printf(Locale.ROOT, "[stand hash] %s %s with the clonal groups and the sessile oak (DR2): hash %dL%n",
						scale.getSerializedName(), seed, dr2);
				assertEquals(dr2, dr2Four, scale + " " + seed + ": the DR2 plans in four threads differ from one thread");
				System.out.printf(Locale.ROOT, "[stand hash] %s %s with the composition types and the larch (DR1): hash %dL%n",
						scale.getSerializedName(), seed, dr1);
				assertEquals(dr1, dr1Four, scale + " " + seed + ": the DR1 plans in four threads differ from one thread");
				dr1Hashes[i] = dr1;
				dr2Hashes[i] = dr2;
				System.out.printf(Locale.ROOT, "[stand hash] %s %s: %d chunks, %d procedural trees, hash %dL%n", scale.getSerializedName(),
						seed, t.chunks.sum(), t.trees.sum(), one);
				assertEquals(one, four, scale + " " + seed + ": the plans in four threads differ from one thread");
				hashes[i++] = one;
			}
		}
		assertEquals(BEFORE_OP2[0], hashes[0], "realistic plans differ from the base commit of step OP2");
		assertEquals(BEFORE_OP2[1], hashes[1], "gameplay plans differ from the base commit of step OP2");
		assertEquals(BEFORE_OP2[2], hashes[2], "gameplay plans with the stand seed of Default + Polish Forests differ from the base");
		for (int k = 0; k < 3; k++) {
			assertEquals(DR1[k], dr1Hashes[k], "plans with the composition types and the larch differ from those of step DR1 (" + k + ")");
			assertEquals(DR2[k], dr2Hashes[k], "plans with the clonal groups and the sessile oak differ from those of step DR2 (" + k + ")");
		}
	}
}
