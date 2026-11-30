package pl.polishforests.worldgen.feature.plan;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.util.Locale;
import org.junit.jupiter.api.Test;
import pl.polishforests.worldgen.tree.AgeClass;
import pl.polishforests.worldgen.tree.ForestStandMap;
import pl.polishforests.worldgen.tree.StandProfile;

/**
 * Step DR0 of docs/05-m3-drzewa.md (M3-20, rule ZM-3): the ceilings of the chances that decide where no tree surely grows
 * are explicit and equal to the maxima of today's palette and stand profiles, so a new forest, association, composition
 * type or age class with lower chances changes no stand of the old forests (a computed maximum over all rules and
 * profiles would let a new one move the vacancies and gaps of every forest). A rule or profile above a ceiling fails here;
 * raising a ceiling is a conscious change with a new {@code determinism} reference.
 */
class ChanceCeilingTest {
	private static final GeneratedTreePalette GENERATED = GeneratedTreePalette.load();

	@Test
	void standProfilesStayUnderTheGapAndNestCeilings() {
		int ages = AgeClass.values().length;
		assertEquals(ages, ForestStandMap.GAP_CHANCE_CEILING.length, "one gap ceiling per age class");
		assertEquals(ages, ForestStandMap.NEST_CHANCE_CEILING.length, "one nest ceiling per age class");
		double[] gap = new double[ages];
		double[] nest = new double[ages];
		for (StandProfile p : StandProfile.all()) {
			for (int a = 0; a < p.gapChance().length; a++) {
				gap[a] = Math.max(gap[a], p.gapChance()[a]);
				nest[a] = Math.max(nest[a], p.nestChance()[a]);
			}
		}
		System.out.printf(Locale.ROOT, "[ceiling] gap %s nest %s%n", java.util.Arrays.toString(gap), java.util.Arrays.toString(nest));
		for (int a = 0; a < ages; a++) {
			assertTrue(gap[a] <= ForestStandMap.GAP_CHANCE_CEILING[a], "a gap chance above the ceiling for " + AgeClass.values()[a]);
			assertTrue(nest[a] <= ForestStandMap.NEST_CHANCE_CEILING[a], "a nest chance above the ceiling for " + AgeClass.values()[a]);
			// Equal today: the ceiling is the maximum of the profiles of the build before DR0 (no change of the world).
			assertEquals(gap[a], ForestStandMap.GAP_CHANCE_CEILING[a], 0, "gap ceiling " + AgeClass.values()[a]);
			assertEquals(nest[a], ForestStandMap.NEST_CHANCE_CEILING[a], 0, "nest ceiling " + AgeClass.values()[a]);
		}
	}

	@Test
	void paletteRulesStayUnderTheTreelessCeilings() {
		double m2 = 0;
		double m2Gaps = 0;
		double gap = 0;
		int ages = AgeClass.values().length;
		double[] managed = new double[ages];
		double[] natural = new double[ages];
		for (TreeStandPlan.Rule rule : GENERATED.palette.rules()) {
			TreeStandPlan.Layers l = rule.layers();
			if (l == null) {
				m2 = Math.max(m2, TreeStandPlan.chance(rule.treesPerChunk(), false));
				m2Gaps = Math.max(m2Gaps, TreeStandPlan.chance(rule.treesPerChunk(), true));
			} else {
				gap = Math.max(gap, l.gap());
				for (AgeClass age : AgeClass.values()) {
					managed[age.ordinal()] = Math.max(managed[age.ordinal()], l.chance(false, age, false));
					natural[age.ordinal()] = Math.max(natural[age.ordinal()], l.chance(true, age, false));
				}
			}
		}
		System.out.printf(Locale.ROOT, "[ceiling] m2 %s m2 with gaps %s gap %s managed %s natural %s%n", m2, m2Gaps, gap,
				java.util.Arrays.toString(managed), java.util.Arrays.toString(natural));
		assertEquals(m2, TreeStandPlan.M2_CHANCE_CEILING, 0, "M2 ceiling");
		assertEquals(m2Gaps, TreeStandPlan.M2_GAPS_CHANCE_CEILING, 0, "M2 ceiling with gaps");
		assertEquals(gap, TreeStandPlan.LAYERED_GAP_CHANCE_CEILING, 0, "gap ceiling of the layered rules");
		assertEquals(ages, TreeStandPlan.MANAGED_CHANCE_CEILING.length, "one managed ceiling per age class");
		assertEquals(ages, TreeStandPlan.NATURAL_CHANCE_CEILING.length, "one natural ceiling per age class");
		for (int a = 0; a < ages; a++) {
			assertEquals(managed[a], TreeStandPlan.MANAGED_CHANCE_CEILING[a], 0, "managed ceiling " + AgeClass.values()[a]);
			assertEquals(natural[a], TreeStandPlan.NATURAL_CHANCE_CEILING[a], 0, "natural ceiling " + AgeClass.values()[a]);
		}
	}

	/**
	 * A palette with fewer rules (a forest switched off) keeps the highest chances of the full palette, so the vacancies of
	 * the other forests stay (the ceilings, not the rules, decide).
	 */
	@Test
	void aPaletteWithoutAForestKeepsTheCeilings() {
		java.util.List<TreeStandPlan.Rule> fewer = new java.util.ArrayList<>(GENERATED.palette.rules());
		fewer.removeIf(r -> r.layers() != null && r.layers().gap() == TreeStandPlan.LAYERED_GAP_CHANCE_CEILING);
		TreeStandPlan.Palette part = new TreeStandPlan.Palette(fewer);
		TreeStandPlan.Stand plain = TreeStandPlan.Stand.PLAIN;
		assertEquals(GENERATED.palette.highest(plain).toString(), part.highest(plain).toString());
	}
}
