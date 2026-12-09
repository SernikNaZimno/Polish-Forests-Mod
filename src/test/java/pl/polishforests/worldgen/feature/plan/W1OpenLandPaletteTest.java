package pl.polishforests.worldgen.feature.plan;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNotNull;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.util.EnumSet;
import java.util.Set;
import org.junit.jupiter.api.Test;
import pl.polishforests.worldgen.habitat.HabitatBiome;
import pl.polishforests.worldgen.habitat.Species;
import pl.polishforests.worldgen.tree.TreeForm;
import pl.polishforests.worldgen.vanilla.VanillaForests;

/**
 * Step DR4-lite: the tree rules of the open land of the world type "Default + Polish Forests" in the generated palette of
 * the tree stand (the copses and the grove spruces before the hay meadow rule, the lone trees of the plains and the meadows
 * on the hay meadow rule of step F7), and the trees per chunk they plan.
 */
class W1OpenLandPaletteTest {
	private static final GeneratedTreePalette GENERATED = GeneratedTreePalette.load();

	private static TreeStandPlan.Rule rule(int code) {
		int r = GENERATED.palette.ruleFor(code);
		assertTrue(r >= 0, "no rule for code " + code);
		return GENERATED.palette.rules().get(r);
	}

	private static Set<Species> species(TreeStandPlan.Rule rule) {
		Set<Species> out = EnumSet.noneOf(Species.class);
		for (int t : rule.trees()) {
			out.add(GENERATED.species.get(t));
		}
		return out;
	}

	/** Mean planned trees per chunk of a chunk whose every column has this code (plain stand, no stand map), 400 chunks. */
	private static double perChunk(int code) {
		int[] codes = new int[256];
		java.util.Arrays.fill(codes, code);
		int[] water = new int[256];
		long trees = 0;
		int chunks = 0;
		for (int cx = -10; cx < 10; cx++) {
			for (int cz = -10; cz < 10; cz++) {
				trees += TreeStandPlan.of(codes, water, GENERATED.palette, 20261104L, cx, cz, TreeStandPlan.Stand.PLAIN).length;
				chunks++;
			}
		}
		return (double) trees / chunks;
	}

	@Test
	void theCopseAndGroveRulesComeBeforeTheHayMeadowRule() {
		int land = VanillaForests.foreignCode(VanillaForests.Foreign.LAND);
		int copse = GENERATED.palette.ruleFor(VanillaForests.COPSE_CODE);
		int grove = GENERATED.palette.ruleFor(VanillaForests.GROVE_CODE);
		int meadow = GENERATED.palette.ruleFor(land);
		assertTrue(copse >= 0 && grove >= 0 && meadow >= 0);
		assertTrue(copse < meadow && grove < meadow, copse + ", " + grove + " before " + meadow);
		assertEquals(0.1F, rule(land).treesPerChunk(), "the lone trees of the plains: the hay meadow rule of F7");
		for (int t : rule(land).trees()) {
			assertEquals(TreeForm.Kind.SOLITARY, GENERATED.forms.get(t), "the lone trees are open-grown");
		}
	}

	@Test
	void theCopseIsASmallGroupOfBroadleavesAndAFewPines() {
		TreeStandPlan.Rule copse = rule(VanillaForests.COPSE_CODE);
		assertNull(copse.layers(), "a rule of lone trees, no layered stand");
		assertEquals(6F, copse.treesPerChunk());
		assertEquals(EnumSet.of(Species.OAK, Species.BIRCH, Species.LINDEN, Species.HORNBEAM, Species.NORWAY_MAPLE,
				Species.SCOTS_PINE), species(copse));
		for (int t = 0; t < copse.trees().length; t++) {
			assertTrue(GENERATED.procedural(copse.trees()[t]), "trees of the planner");
		}
		double n = perChunk(VanillaForests.COPSE_CODE);
		assertTrue(n > 5.1 && n < 6.9, "copse trees per chunk " + n);
	}

	@Test
	void theGroveHasThePlannersSpruces() {
		TreeStandPlan.Rule grove = rule(VanillaForests.GROVE_CODE);
		assertNull(grove.layers());
		assertEquals(7F, grove.treesPerChunk());
		assertEquals(EnumSet.of(Species.SPRUCE), species(grove));
		boolean montane = false;
		for (int t : grove.trees()) {
			montane |= GENERATED.forms.get(t) == TreeForm.Kind.MONTANE;
		}
		assertTrue(montane, "the candle spruces of the mountains");
		double n = perChunk(VanillaForests.GROVE_CODE);
		assertTrue(n > 6 && n < 8, "grove trees per chunk " + n);
	}

	@Test
	void theOpenLandRulesKeepTheChanceCeilingOfPoland() {
		for (int code : new int[] {VanillaForests.COPSE_CODE, VanillaForests.GROVE_CODE}) {
			assertTrue(TreeStandPlan.chance(rule(code).treesPerChunk(), true) <= TreeStandPlan.M2_GAPS_CHANCE_CEILING);
			assertTrue(TreeStandPlan.chance(rule(code).treesPerChunk(), false) <= TreeStandPlan.M2_CHANCE_CEILING);
		}
	}

	@Test
	void theHeathOfTheSavannasHasLonePinesAndBirches() {
		TreeStandPlan.Rule heath = rule(VanillaForests.HEATH_CODE);
		assertNull(heath.layers(), "a rule of lone trees");
		assertEquals(0.5F, heath.treesPerChunk(), "the heath rule of F7");
		assertEquals(EnumSet.of(Species.SCOTS_PINE, Species.BIRCH), species(heath));
		int land = VanillaForests.foreignCode(VanillaForests.Foreign.LAND);
		assertTrue(GENERATED.palette.ruleFor(VanillaForests.HEATH_CODE) != GENERATED.palette.ruleFor(land));
	}

	@Test
	void aStandColumnPlantsThePlannedStandOfItsForest() {
		for (var e : VanillaForests.STANDS.entrySet()) {
			HabitatBiome forest = e.getValue();
			int stand = VanillaForests.standCode(forest);
			// The cover is no condition of the palette: the stand code takes the rule of the forest's own canonical code.
			int canonical = pl.polishforests.worldgen.habitat.Habitat.pack(forest, pl.polishforests.worldgen.habitat.Zone.NONE,
					pl.polishforests.worldgen.habitat.Habitat.siteType(stand), pl.polishforests.worldgen.habitat.Association.TYPICAL,
					pl.polishforests.worldgen.habitat.LandCover.forBiome(forest), pl.polishforests.worldgen.habitat.Habitat.flags(stand),
					pl.polishforests.worldgen.habitat.Habitat.soil(stand));
			assertEquals(GENERATED.palette.ruleFor(canonical), GENERATED.palette.ruleFor(stand), e.getKey());
			TreeStandPlan.Rule rule = rule(stand);
			assertNotNull(rule.layers(), e.getKey() + ": the layered stand of " + forest.id());
			for (int t : rule.trees()) {
				assertTrue(GENERATED.procedural(t), e.getKey() + ": trees of the planner");
			}
		}
		assertTrue(species(rule(VanillaForests.standCode(HabitatBiome.WILLOW_POPLAR_FOREST))).contains(Species.POPLAR),
				"the dappled forest keeps its poplars");
		assertTrue(species(rule(VanillaForests.standCode(HabitatBiome.DRY_PINE_FOREST))).contains(Species.SCOTS_PINE));
		assertTrue(species(rule(VanillaForests.standCode(HabitatBiome.ALDER_CARR))).contains(Species.BLACK_ALDER));
	}
}
