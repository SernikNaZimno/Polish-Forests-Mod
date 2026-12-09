package pl.polishforests.worldgen.feature;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNotNull;
import static org.junit.jupiter.api.Assertions.assertSame;
import static org.junit.jupiter.api.Assertions.assertTrue;

import net.minecraft.world.level.block.Blocks;
import org.junit.jupiter.api.BeforeAll;
import org.junit.jupiter.api.Test;

import pl.polishforests.block.GameRegistries;
import pl.polishforests.block.RootFlare;
import pl.polishforests.block.StrippedTrunk;
import pl.polishforests.block.TreeFoliage;
import pl.polishforests.block.TreeTrunk;
import pl.polishforests.season.FoliageCurve;
import pl.polishforests.season.SeasonPhase;
import pl.polishforests.season.SubSeason;
import pl.polishforests.worldgen.habitat.Species;
import pl.polishforests.worldgen.tree.AgeClass;
import pl.polishforests.worldgen.tree.CrownLayer;
import pl.polishforests.worldgen.tree.DeadwoodPlan;
import pl.polishforests.worldgen.tree.DeadwoodVoxels;
import pl.polishforests.worldgen.tree.SpeciesShape;
import pl.polishforests.worldgen.tree.SpeciesTraits;
import pl.polishforests.worldgen.tree.TreeRequest;
import pl.polishforests.worldgen.tree.TreeShapePlan;
import pl.polishforests.worldgen.tree.TreeVoxels;

/**
 * Step DR2 of docs/05-m3-drzewa.md, stage 1: the aspen ({@link Species#ASPEN}) as a species of the planner with its whole
 * set of blocks (the constants at the ends of their enums, the vanilla poplar wood), a slender tree with a narrow, high
 * crown, a curve yellow and then red-orange in autumn and bare in winter, and the traits of a short-lived pioneer that
 * spreads by root suckers (the clonal groups of the stand planner are stage 2).
 */
class AspenStepDr2Test {
	private static final long SEED = 20261209L;

	@BeforeAll
	static void bootstrap() {
		GameRegistries.bootstrap();
	}

	@Test
	void aspenConstantsAreAtTheEnds() {
		// Appended after the stone pine (Species) and the larch (the block enums); stage 2 appended the sessile oak's blocks
		// after the aspen's (the species constant of the sessile oak is older, ordinal 17).
		assertSame(Species.ASPEN, Species.values()[Species.values().length - 1]);
		assertEquals(TreeTrunk.LARCH.ordinal() + 1, TreeTrunk.ASPEN.ordinal());
		assertEquals(StrippedTrunk.LARCH.ordinal() + 1, StrippedTrunk.ASPEN.ordinal());
		assertEquals(RootFlare.LARCH.ordinal() + 1, RootFlare.ASPEN.ordinal());
		assertEquals(TreeFoliage.LARCH.ordinal() + 1, TreeFoliage.ASPEN.ordinal());
		assertEquals("aspen_trunk", TreeTrunk.ASPEN.id());
		assertEquals("stripped_aspen_trunk", StrippedTrunk.ASPEN.id());
		assertEquals("aspen_root_flare", RootFlare.ASPEN.id());
		assertEquals("aspen_leaves", TreeFoliage.ASPEN.leavesId());
		assertEquals("aspen_sapling", TreeFoliage.ASPEN.saplingId());
		assertEquals("potted_aspen_sapling", TreeFoliage.ASPEN.pottedId());
		assertEquals("Okorowany pień osiki", StrippedTrunk.ASPEN.polishName());
		assertEquals("Nabieg korzeniowy osiki", RootFlare.ASPEN.polishName());
		assertFalse(TreeFoliage.ASPEN.conifer() || TreeFoliage.ASPEN.evergreen() || TreeFoliage.ASPEN.marcescent()
				|| TreeFoliage.ASPEN.shrub());
	}

	/** The vanilla poplar wood (D2, U-8: no own wood set where vanilla has one), as the poplar of step F5. */
	@Test
	void aspenDropsTheVanillaPoplarWood() {
		assertSame(Blocks.POPLAR_LOG, TreeTrunk.ASPEN.log());
		assertSame(Blocks.POPLAR_LOG, TreeTrunk.ASPEN.fullLog());
		assertSame(Blocks.STRIPPED_POPLAR_LOG, StrippedTrunk.ASPEN.log());
		assertSame(StrippedTrunk.ASPEN, StrippedTrunk.of(TreeTrunk.ASPEN));
		assertSame(TreeTrunk.ASPEN, ProceduralTreeFeature.trunk(Species.ASPEN, TreeVoxels.LOWER));
	}

	/** Slender (the birch's archetype), taller and narrower than the birch, its crown the upper two fifths of the stem. */
	@Test
	void aspenIsASlenderTreeWithANarrowHighCrown() {
		SpeciesShape aspen = SpeciesShape.of(Species.ASPEN);
		SpeciesShape birch = SpeciesShape.of(Species.BIRCH);
		assertNotNull(aspen);
		assertEquals(SpeciesShape.Archetype.SLENDER, aspen.archetype());
		assertTrue(aspen.bend() > 0 && birch.bend() < 0, "rising shoots, not the birch's hanging ones");
		for (AgeClass age : AgeClass.values()) {
			assertTrue(aspen.height().get(age) > birch.height().get(age), age + " taller than the birch");
			assertTrue(aspen.crownRadius().get(age) <= birch.crownRadius().get(age), age + " narrower than the birch");
			assertTrue(aspen.crownRatio().get(age) <= 0.45F, age + " a high crown");
		}
		double[] a = lone(Species.ASPEN);
		double[] o = lone(Species.OAK);
		double[] b = lone(Species.BIRCH);
		System.out.printf(java.util.Locale.ROOT, "[aspen] lone mature: aspen h %.1f w %.1f low %.2f; birch h %.1f w %.1f low %.2f; oak h %.1f w %.1f low %.2f%n",
				a[0], a[1], a[2], b[0], b[1], b[2], o[0], o[1], o[2]);
		assertTrue(a[0] >= 20 && a[0] <= 30, "mature aspen height " + a[0]);
		assertTrue(a[1] / a[0] < 0.6 * o[1] / o[0], "crown width per height, aspen " + a[1] / a[0] + " oak " + o[1] / o[0]);
		assertTrue(a[2] >= b[2] + 0.03, "a higher crown than the birch's, lowest leaf at " + a[2] + " against " + b[2]);
		assertTrue(a[1] < b[1], "narrower than the birch, " + a[1] + " against " + b[1]);
	}

	/** Golden yellow early in mid-autumn, then red-orange; green in summer, bare in winter (the twig haze). */
	@Test
	void aspenTurnsYellowThenRedAndIsBareInWinter() {
		int gray = 0x7FA05A;
		assertTrue(FoliageCurve.species().contains(Species.ASPEN));
		assertFalse(FoliageCurve.conifer(Species.ASPEN) || FoliageCurve.marcescent(Species.ASPEN));
		int summer = FoliageCurve.summer(Species.ASPEN, gray);
		assertTrue((summer >> 8 & 255) > (summer >> 16 & 255), "green summer " + Integer.toHexString(summer));
		int yellow = FoliageCurve.colorAt(Species.ASPEN, 21.4, gray);
		assertTrue(r(yellow) > b(yellow) + 60 && g(yellow) > b(yellow) + 40 && r(yellow) >= g(yellow), "yellow " + Integer.toHexString(yellow));
		int red = FoliageCurve.colorAt(Species.ASPEN, 22.8, gray);
		assertTrue(r(red) > g(red) + 60 && r(red) > b(red) + 80, "red-orange " + Integer.toHexString(red));
		int mid = FoliageCurve.color(Species.ASPEN, SeasonPhase.firstStep(SubSeason.MID_AUTUMN) + 1, 1, gray);
		assertTrue(r(mid) > g(mid) + 30, "orange to red in the middle of mid-autumn " + Integer.toHexString(mid));
		for (int phase = 0; phase < FoliageCurve.PHASES; phase++) {
			assertTrue(FoliageCurve.leafless(Species.ASPEN, SeasonPhase.firstStep(SubSeason.MID_WINTER) + 1, phase, false));
			assertFalse(FoliageCurve.leafless(Species.ASPEN, SeasonPhase.firstStep(SubSeason.MID_SUMMER) + 1, phase, false));
		}
	}

	/** A short-lived pioneer: breaks and dies standing more than it falls whole; spreads by root suckers, not stool shoots. */
	@Test
	void aspenTraits() {
		SpeciesTraits t = SpeciesTraits.of(Species.ASPEN);
		assertTrue(t.suckers());
		assertEquals(0, t.stoolChance(), 0, "the clones are separate trees, not stems of one stool");
		assertTrue(t.deathForm(1) + t.deathForm(2) > SpeciesTraits.of(Species.POPLAR).deathForm(1)
				+ SpeciesTraits.of(Species.POPLAR).deathForm(2), "more snags and broken trees than the poplar");
		assertFalse(t.conifer() || t.marcescent() || t.fruiting() || t.stagHead());
		assertEquals(DeadwoodPlan.MANAGED_KEEP, DeadwoodPlan.managedKeep(Species.ASPEN), 0);
		int dead = 0;
		int planned = 0;
		for (int k = 0; k < 200; k++) {
			DeadwoodPlan.Kind kind = DeadwoodPlan.deadTree(SEED, Species.ASPEN, true, 31 * k, -17 * k);
			if (kind != null) {
				dead++;
				DeadwoodVoxels v = DeadwoodPlan.plan(new DeadwoodPlan.Request(Species.ASPEN, kind, CrownLayer.CANOPY, AgeClass.MATURE,
						true, SEED, 31 * k, 64, -17 * k, (x, z) -> 63));
				planned += v.empty() ? 0 : 1;
			}
		}
		assertEquals(200, dead, "every pick of a natural stand is a dead tree");
		assertTrue(planned >= 160, "dead aspens planned on flat ground: " + planned);
	}

	/** Height, crown width and the relative height of the lowest leaf of lone mature canopy trees (means). */
	private static double[] lone(Species species) {
		double h = 0;
		double w = 0;
		double low = 0;
		int n = 40;
		for (int k = 0; k < n; k++) {
			TreeVoxels v = TreeShapePlan.plan(new TreeRequest(species, CrownLayer.CANOPY, AgeClass.MATURE, SEED, 300 * k - 9000, 64,
					23 * k + 7));
			int minX = Integer.MAX_VALUE;
			int maxX = Integer.MIN_VALUE;
			int minY = Integer.MAX_VALUE;
			for (int i = 0; i < v.leafCount(); i++) {
				minX = Math.min(minX, v.leafX(i));
				maxX = Math.max(maxX, v.leafX(i));
				minY = Math.min(minY, v.leafY(i));
			}
			h += v.height();
			w += maxX - minX + 1;
			low += minY / (double) v.height();
		}
		return new double[] {h / n, w / n, low / n};
	}

	private static int r(int c) {
		return c >> 16 & 255;
	}

	private static int g(int c) {
		return c >> 8 & 255;
	}

	private static int b(int c) {
		return c & 255;
	}
}
