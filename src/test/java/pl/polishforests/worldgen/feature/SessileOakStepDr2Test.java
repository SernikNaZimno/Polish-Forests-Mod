package pl.polishforests.worldgen.feature;

import static org.junit.jupiter.api.Assertions.assertArrayEquals;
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
import pl.polishforests.worldgen.norms.ForestCensus;
import pl.polishforests.worldgen.tree.AgeClass;
import pl.polishforests.worldgen.tree.CrownLayer;
import pl.polishforests.worldgen.tree.SpeciesShape;
import pl.polishforests.worldgen.tree.SpeciesTraits;
import pl.polishforests.worldgen.tree.TreeRequest;
import pl.polishforests.worldgen.tree.TreeShapePlan;
import pl.polishforests.worldgen.tree.TreeVoxels;

/**
 * Step DR2 of docs/05-m3-drzewa.md, stage 2: the sessile oak ({@link Species#SESSILE_OAK}, a constant since M2) as a
 * species of the planner with its whole set of blocks (the constants at the ends of the block enums, after the aspen's),
 * the vanilla oak wood, the broad archetype of the oak with a narrower, more regular crown on a continuous leader (no
 * fork into limbs), the oak's marcescence and
 * traits, and a darker summer green.
 */
class SessileOakStepDr2Test {
	private static final long SEED = 20261209L;

	@BeforeAll
	static void bootstrap() {
		GameRegistries.bootstrap();
	}

	@Test
	void sessileOakBlocksAreAtTheEnds() {
		assertSame(TreeTrunk.SESSILE_OAK, TreeTrunk.values()[TreeTrunk.values().length - 1]);
		assertSame(StrippedTrunk.SESSILE_OAK, StrippedTrunk.values()[StrippedTrunk.values().length - 1]);
		assertSame(RootFlare.SESSILE_OAK, RootFlare.values()[RootFlare.values().length - 1]);
		assertSame(TreeFoliage.SESSILE_OAK, TreeFoliage.values()[TreeFoliage.values().length - 1]);
		assertEquals(TreeTrunk.ASPEN.ordinal() + 1, TreeTrunk.SESSILE_OAK.ordinal());
		// The species constant is that of M2 (the saved worlds and the palettes keep its id).
		assertEquals(17, Species.SESSILE_OAK.ordinal());
		assertEquals("sessile_oak_trunk", TreeTrunk.SESSILE_OAK.id());
		assertEquals("stripped_sessile_oak_trunk", StrippedTrunk.SESSILE_OAK.id());
		assertEquals("sessile_oak_root_flare", RootFlare.SESSILE_OAK.id());
		assertEquals("sessile_oak_leaves", TreeFoliage.SESSILE_OAK.leavesId());
		assertEquals("sessile_oak_sapling", TreeFoliage.SESSILE_OAK.saplingId());
		assertEquals("potted_sessile_oak_sapling", TreeFoliage.SESSILE_OAK.pottedId());
		assertEquals("Pień dębu bezszypułkowego", TreeTrunk.SESSILE_OAK.polishName());
		assertEquals("Okorowany pień dębu bezszypułkowego", StrippedTrunk.SESSILE_OAK.polishName());
		assertEquals("Sessile Oak Root Flare", RootFlare.SESSILE_OAK.englishName());
		assertTrue(TreeFoliage.SESSILE_OAK.marcescent());
		assertFalse(TreeFoliage.SESSILE_OAK.conifer() || TreeFoliage.SESSILE_OAK.evergreen() || TreeFoliage.SESSILE_OAK.shrub());
	}

	/** The vanilla oak wood (D2), as the pedunculate oak's. */
	@Test
	void sessileOakDropsTheVanillaOakWood() {
		assertSame(Blocks.OAK_LOG, TreeTrunk.SESSILE_OAK.log());
		assertSame(Blocks.OAK_LOG, TreeTrunk.SESSILE_OAK.fullLog());
		assertSame(Blocks.STRIPPED_OAK_LOG, StrippedTrunk.SESSILE_OAK.log());
		assertSame(StrippedTrunk.SESSILE_OAK, StrippedTrunk.of(TreeTrunk.SESSILE_OAK));
		assertSame(TreeTrunk.SESSILE_OAK, ProceduralTreeFeature.trunk(Species.SESSILE_OAK, TreeVoxels.LOWER));
		// Both oaks count as "oak" in N3 of the card (the sessile oak's share of the oaks is a check of its own).
		assertEquals("oak", ForestCensus.compositionKey(Species.SESSILE_OAK));
	}

	/** The oak's broad archetype, narrower and more regular: a smaller crown radius, a leader instead of limbs. */
	@Test
	void sessileOakHasANarrowerCrownThanThePedunculateOak() {
		SpeciesShape s = SpeciesShape.of(Species.SESSILE_OAK);
		SpeciesShape o = SpeciesShape.of(Species.OAK);
		assertNotNull(s);
		assertEquals(SpeciesShape.Archetype.BROAD, s.archetype());
		// A continuous leader into the crown (no fork into limbs as the pedunculate oak's).
		assertEquals(0, s.limbs(), "no limbs");
		for (AgeClass age : AgeClass.values()) {
			assertTrue(s.crownRadius().get(age) < o.crownRadius().get(age), age + " narrower crown");
			assertTrue(s.height().get(age) >= o.height().get(age), age + " at least as tall");
		}
		double[] a = lone(Species.SESSILE_OAK);
		double[] b = lone(Species.OAK);
		System.out.printf(java.util.Locale.ROOT, "[sessile oak] lone mature: sessile oak h %.1f w %.1f; pedunculate oak h %.1f w %.1f%n",
				a[0], a[1], b[0], b[1]);
		assertTrue(a[1] < 0.92 * b[1], "crown width " + a[1] + " against the oak's " + b[1]);
		assertTrue(a[1] / a[0] < b[1] / b[0], "crown width per height");
	}

	/** The oak's traits (rule ZM-8: in the table, no species check), its leaves kept dry over the winter by young trees. */
	@Test
	void sessileOakTraitsAndCurve() {
		SpeciesTraits s = SpeciesTraits.of(Species.SESSILE_OAK);
		SpeciesTraits o = SpeciesTraits.of(Species.OAK);
		assertTrue(s.marcescent() && s.stagHead());
		assertEquals(o.marcescence(), s.marcescence());
		assertEquals(o.snagBreakLow(), s.snagBreakLow(), 0);
		assertEquals(o.snagBreakHigh(), s.snagBreakHigh(), 0);
		assertArrayEquals(new double[] {o.deathForm(0), o.deathForm(1), o.deathForm(2), o.deathForm(3)},
				new double[] {s.deathForm(0), s.deathForm(1), s.deathForm(2), s.deathForm(3)});
		assertFalse(s.suckers() || s.conifer() || s.fruiting());
		assertTrue(FoliageCurve.species().contains(Species.SESSILE_OAK));
		assertTrue(FoliageCurve.marcescent(Species.SESSILE_OAK));
		int gray = 0x7FA05A;
		int summer = FoliageCurve.summer(Species.SESSILE_OAK, gray);
		int oak = FoliageCurve.summer(Species.OAK, gray);
		assertTrue((summer >> 8 & 255) > (summer >> 16 & 255), "green summer " + Integer.toHexString(summer));
		assertTrue(summer != oak, "a summer green of its own");
		for (int phase = 0; phase < FoliageCurve.PHASES; phase++) {
			assertTrue(FoliageCurve.leafless(Species.SESSILE_OAK, SeasonPhase.firstStep(SubSeason.MID_WINTER) + 1, phase, false));
			assertFalse(FoliageCurve.leafless(Species.SESSILE_OAK, SeasonPhase.firstStep(SubSeason.MID_SUMMER) + 1, phase, false));
		}
	}

	/** Height and crown width of lone mature canopy trees (means). */
	private static double[] lone(Species species) {
		double h = 0;
		double w = 0;
		int n = 40;
		for (int k = 0; k < n; k++) {
			TreeVoxels v = TreeShapePlan.plan(new TreeRequest(species, CrownLayer.CANOPY, AgeClass.MATURE, SEED, 300 * k - 9000, 64,
					23 * k + 7));
			int minX = Integer.MAX_VALUE;
			int maxX = Integer.MIN_VALUE;
			for (int i = 0; i < v.leafCount(); i++) {
				minX = Math.min(minX, v.leafX(i));
				maxX = Math.max(maxX, v.leafX(i));
			}
			h += v.height();
			w += maxX - minX + 1;
		}
		return new double[] {h / n, w / n};
	}
}
