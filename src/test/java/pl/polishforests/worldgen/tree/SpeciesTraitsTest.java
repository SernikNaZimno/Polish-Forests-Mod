package pl.polishforests.worldgen.tree;

import static org.junit.jupiter.api.Assertions.assertArrayEquals;
import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.EnumSet;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.TreeMap;
import java.util.regex.Matcher;
import java.util.regex.Pattern;
import java.util.stream.Stream;

import org.junit.jupiter.api.Test;

import pl.polishforests.block.TreeFoliage;
import pl.polishforests.season.FoliageCurve;
import pl.polishforests.season.TreeFruit;
import pl.polishforests.worldgen.feature.ProceduralTreeFeature;
import pl.polishforests.worldgen.habitat.Species;
import pl.polishforests.worldgen.norms.ForestCensus;

/**
 * Step DR2 of docs/05-m3-drzewa.md (rule ZM-8, DP-10): {@link SpeciesTraits} has an entry for every species, says the same
 * as the code said before DR2 (the world stays block for block the same), agrees with the other per-species tables
 * (the archetype of {@link SpeciesShape}, the curves of {@link FoliageCurve}), and no new {@code species == X} check
 * appears outside the table.
 */
class SpeciesTraitsTest {
	/**
	 * The {@code == Species.X} / {@code != Species.X} checks left in the main and client sources after DR2, by file: the
	 * trunk blocks of the Scots pine's barks and of the dwarf pine's stems, the birch of the dead wood, the pine's autumn
	 * needle fall and the spruce's larger root plate. A new trait of a species goes to {@link SpeciesTraits}, not here.
	 */
	static final Map<String, Integer> ALLOWED = Map.of(
			"src/main/java/pl/polishforests/worldgen/feature/ProceduralTreeFeature.java", 2,
			"src/main/java/pl/polishforests/worldgen/feature/DeadwoodFeature.java", 1,
			"src/main/java/pl/polishforests/season/LeafFall.java", 1,
			"src/main/java/pl/polishforests/worldgen/tree/DeadwoodPlan.java", 1);

	@Test
	void everySpeciesHasTraits() {
		assertTrue(SpeciesTraits.complete(), "an entry per constant of Species");
		for (Species s : Species.values()) {
			SpeciesTraits t = SpeciesTraits.of(s);
			double sum = 0;
			for (int i = 0; i < t.deathForms(); i++) {
				assertTrue(t.deathForm(i) >= 0, s + " death form " + i);
				sum += t.deathForm(i);
			}
			assertEquals(4, t.deathForms(), s.id());
			assertEquals(1.0, sum, 1e-9, s + ": the ways of dying sum to 1");
			assertTrue(t.snagBreakLow() > 0 && t.snagBreakLow() < t.snagBreakHigh() && t.snagBreakHigh() < 1, s.id());
			assertTrue(!t.evergreen() || t.conifer(), s + ": evergreen only a conifer");
			assertTrue(t.stoolChance() >= 0 && t.stoolChance() < 0.5, s.id());
		}
	}

	/** The traits say exactly what the code said before DR2 (the literal sets and values of the replaced checks). */
	@Test
	void traitsAreThoseOfTheCodeBeforeDr2() {
		Set<Species> needles = EnumSet.of(Species.SCOTS_PINE, Species.SPRUCE, Species.FIR, Species.DWARF_MOUNTAIN_PINE,
				Species.STONE_PINE, Species.LARCH);
		for (TreeFoliage f : TreeFoliage.values()) {
			assertEquals(needles.contains(f.species()), f.conifer(), f + " conifer");
			assertEquals(needles.contains(f.species()) && f != TreeFoliage.LARCH, f.evergreen(), f + " evergreen");
			// Step DR2 (stage 2): the sessile oak keeps its leaves as the pedunculate oak.
			assertEquals(f == TreeFoliage.OAK || f == TreeFoliage.HORNBEAM || f == TreeFoliage.BEECH || f == TreeFoliage.SESSILE_OAK,
					f.marcescent(), f + " marcescent");
		}
		assertEquals(Set.of("scots_pine", "spruce", "fir", "larch", "yew", "stone_pine"), ForestCensus.CONIFERS);
		for (Species s : Species.values()) {
			double stool = s == Species.BLACK_ALDER ? 0.3 : s == Species.WHITE_WILLOW ? 0.25 : s == Species.GRAY_ALDER ? 0.35 : 0;
			assertEquals(stool, SpeciesShape.stoolChance(s), 0, s + " stool");
			assertEquals(s == Species.WHITE_WILLOW, SpeciesShape.lowFork(s), s + " low fork");
			assertEquals(s == Species.ROWAN, SpeciesShape.understory(s), s + " understory");
			assertEquals(s == Species.STONE_PINE, SpeciesShape.longCrown(s), s + " long crown");
			assertEquals(s == Species.ROWAN, TreeFruit.fruiting(s), s + " fruit");
			assertEquals(s == Species.OAK || s == Species.ASH || s == Species.SESSILE_OAK, SpeciesTraits.of(s).stagHead(), s + " stag head");
			assertEquals(s == Species.ASPEN, SpeciesTraits.of(s).suckers(), s + " root suckers");
			if (!s.shrub()) {
				assertEquals(EnumSet.of(Species.SCOTS_PINE, Species.SPRUCE, Species.FIR, Species.STONE_PINE, Species.LARCH, Species.YEW)
						.contains(s), DeadwoodPlan.conifer(s), s + " conifer of the dead wood");
			}
		}
		assertArrayEquals(new double[] {0.45, 0.30, 0.17, 0.08}, forms(Species.OAK));
		assertArrayEquals(forms(Species.OAK), forms(Species.SESSILE_OAK));
		assertArrayEquals(new double[] {0.30, 0.30, 0.05, 0.35}, forms(Species.SPRUCE));
		assertArrayEquals(new double[] {0.35, 0.10, 0.27, 0.28}, forms(Species.WHITE_WILLOW));
		assertArrayEquals(new double[] {0.30, 0.38, 0.25, 0.07}, forms(Species.STONE_PINE));
		assertArrayEquals(new double[] {0.60, 0.15, 0.15, 0.10}, forms(Species.HORNBEAM));
		assertArrayEquals(new double[] {0.60, 0.15, 0.15, 0.10}, forms(Species.LINDEN));
		assertBreak(Species.OAK, 0.6, 0.85);
		assertBreak(Species.LARCH, 0.5, 0.9);
		assertBreak(Species.BIRCH, 0.25, 0.5);
		assertBreak(Species.GRAY_ALDER, 0.3, 0.65);
		// The marcescence chances and shares of step Z2.
		assertEquals(0.5, ProceduralTreeFeature.marcescentChance(Species.OAK, CrownLayer.CANOPY, AgeClass.POLE_STAGE), 0);
		assertEquals(0.75, ProceduralTreeFeature.marcescentChance(Species.HORNBEAM, CrownLayer.CANOPY, AgeClass.POLE_STAGE), 0);
		assertEquals(0.25, ProceduralTreeFeature.marcescentChance(Species.BEECH, CrownLayer.CANOPY, AgeClass.MATURE), 0);
		assertEquals(0.0, ProceduralTreeFeature.marcescentChance(Species.BEECH, CrownLayer.SUBCANOPY, AgeClass.MATURE), 0);
		assertEquals(0.0, ProceduralTreeFeature.marcescentChance(Species.OAK, CrownLayer.CANOPY, AgeClass.OLD_GROWTH), 0);
		assertEquals(0.0, ProceduralTreeFeature.marcescentChance(Species.LINDEN, CrownLayer.CANOPY, AgeClass.POLE_STAGE), 0);
		assertEquals(0.4, ProceduralTreeFeature.marcescentShare(Species.OAK, CrownLayer.CANOPY, AgeClass.POLE_STAGE), 0);
		assertEquals(0.6, ProceduralTreeFeature.marcescentShare(Species.BEECH, CrownLayer.CANOPY, AgeClass.POLE_STAGE), 0);
		assertEquals(0.15, ProceduralTreeFeature.marcescentShare(Species.BEECH, CrownLayer.CANOPY, AgeClass.MATURE), 0);
		assertEquals(0.0, ProceduralTreeFeature.marcescentShare(Species.HORNBEAM, CrownLayer.CANOPY, AgeClass.MATURE), 0);
	}

	/** The traits agree with the archetypes of the planner and the curves of the client (DP-10). */
	@Test
	void traitsAgreeWithTheOtherTables() {
		for (Species s : SpeciesShape.species()) {
			assertEquals(SpeciesShape.of(s).archetype().conifer(), SpeciesTraits.of(s).conifer(), s + ": the archetype's whorls");
		}
		for (Species s : FoliageCurve.species()) {
			assertEquals(FoliageCurve.conifer(s), SpeciesTraits.of(s).evergreen(), s + ": the needle curve of an evergreen");
			assertEquals(FoliageCurve.marcescent(s), SpeciesTraits.of(s).marcescent(), s + ": the marcescent curve");
		}
	}

	/** Rule ZM-8: no new {@code species == X} check outside the table (the count per file does not rise). */
	@Test
	void noNewSpeciesChecksOutsideTheTable() throws IOException {
		Pattern check = Pattern.compile("[!=]= Species\\.[A-Z_]+\\b(?!\\.)");
		Map<String, Integer> found = new TreeMap<>();
		for (String root : List.of("src/main/java", "src/client/java")) {
			try (Stream<Path> files = Files.walk(Path.of(root))) {
				for (Path p : files.filter(f -> f.toString().endsWith(".java")).toList()) {
					String name = p.toString().replace('\\', '/');
					if (name.endsWith("/SpeciesTraits.java")) {
						continue;
					}
					Matcher m = check.matcher(Files.readString(p));
					int n = 0;
					while (m.find()) {
						n++;
					}
					if (n > 0) {
						found.put(name, n);
					}
				}
			}
		}
		List<String> problems = new ArrayList<>();
		for (Map.Entry<String, Integer> e : found.entrySet()) {
			int allowed = ALLOWED.getOrDefault(e.getKey(), 0);
			if (e.getValue() > allowed) {
				problems.add(e.getKey() + ": " + e.getValue() + " species checks, at most " + allowed + " (put the trait into SpeciesTraits)");
			}
		}
		assertEquals(List.of(), problems);
	}

	private static double[] forms(Species s) {
		SpeciesTraits t = SpeciesTraits.of(s);
		double[] out = new double[t.deathForms()];
		for (int i = 0; i < out.length; i++) {
			out[i] = t.deathForm(i);
		}
		return out;
	}

	private static void assertBreak(Species s, double low, double high) {
		assertEquals(low, SpeciesTraits.of(s).snagBreakLow(), 0, s + " break low");
		assertEquals(high, SpeciesTraits.of(s).snagBreakHigh(), 0, s + " break high");
	}
}
