package pl.polishforests.worldgen.feature.plan;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.IOException;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.condition.EnabledIfSystemProperty;
import pl.polishforests.command.HabitatTargets;
import pl.polishforests.worldgen.chunk.PolandScale;
import pl.polishforests.worldgen.habitat.Habitat;
import pl.polishforests.worldgen.habitat.HabitatBiome;
import pl.polishforests.worldgen.habitat.HabitatClassifier;
import pl.polishforests.worldgen.landscape.LandscapeModel;

/**
 * Step DR0 of docs/05-m3-drzewa.md: the places of the forests of {@link ForestAnchors} lie in their forests in both
 * vegetation modes, one per forest of {@link ForestBlend#FORESTS} and scale; {@code -Dpolishforests.anchors.find=true}
 * finds them again and prints the table (a slice plot where there is one, else the nearest place to the origin).
 */
class ForestAnchorsTest {
	static final long SEED = StandCostHarness.SEED;

	static HabitatTargets.World world(PolandScale scale, HabitatClassifier.Mode mode) {
		LandscapeModel m = new LandscapeModel(SEED, scale.landscape(), 1.0, true);
		return new HabitatTargets.World(m, new HabitatClassifier(SEED, m, mode));
	}

	@Test
	void anchorsLieInTheirForests() {
		for (PolandScale scale : PolandScale.values()) {
			HabitatTargets.World natural = world(scale, HabitatClassifier.Mode.NATURAL);
			HabitatTargets.World presentDay = world(scale, HabitatClassifier.Mode.PRESENT_DAY);
			for (HabitatBiome f : ForestBlend.FORESTS) {
				ForestAnchors.Anchor a = ForestAnchors.of(f, scale);
				assertTrue(a != null, "no anchor of " + f.id() + " in " + scale);
				assertEquals(f, Habitat.biome(natural.code(a.x(), a.z())), a + " in the natural mode");
				assertEquals(f, Habitat.biome(presentDay.code(a.x(), a.z())), a + " in the present-day mode");
			}
		}
		assertEquals(2 * ForestBlend.FORESTS.length, ForestAnchors.ALL.size(), "one anchor per forest and scale");
	}

	@Test
	@EnabledIfSystemProperty(named = "polishforests.anchors.find", matches = "true")
	void findAnchors() throws IOException {
		List<String[]> plots = new ArrayList<>();
		try (InputStream in = ForestAnchorsTest.class.getResourceAsStream("/slice_plots.txt")) {
			for (String line : new String(in.readAllBytes(), StandardCharsets.UTF_8).split("\n")) {
				line = line.strip();
				if (!line.isEmpty() && !line.startsWith("#")) {
					plots.add(line.split("\\s+"));
				}
			}
		}
		StringBuilder out = new StringBuilder();
		for (PolandScale scale : PolandScale.values()) {
			HabitatTargets.World natural = world(scale, HabitatClassifier.Mode.NATURAL);
			HabitatTargets.World presentDay = world(scale, HabitatClassifier.Mode.PRESENT_DAY);
			for (HabitatBiome f : ForestBlend.FORESTS) {
				int[] at = null;
				String from = "";
				for (String natural0 : new String[] {"natural", "managed"}) {
					for (String[] p : plots) {
						if (at == null && p[0].equals(scale.getSerializedName()) && p[1].equals(natural0) && p[4].equals(f.id())
								&& !p[3].startsWith("tatra_")) {
							at = new int[] {Integer.parseInt(p[5]), Integer.parseInt(p[6])};
							from = "plot " + p[3];
						}
					}
				}
				if (at == null) {
					double[] hit = HabitatTargets.locate(presentDay, f, 0, 0, () -> false);
					if (hit == null) {
						throw new AssertionError("no place of " + f.id() + " in " + scale);
					}
					at = new int[] {(int) Math.round(hit[0]), (int) Math.round(hit[1])};
					from = "located";
					// The located column may be another forest in the natural mode: the nearest column of a 4-block lattice
					// around it that is the forest in both modes.
					if (Habitat.biome(natural.code(at[0], at[1])) != f) {
						at = nearestInBoth(natural, presentDay, f, at);
					}
				}
				out.append(String.format(Locale.ROOT, "\t\t\tnew Anchor(HabitatBiome.%s, PolandScale.%s, %d, %d), // %s%n", f.name(),
						scale.name(), at[0], at[1], from));
			}
		}
		System.out.print("[anchors]\n" + out);
	}

	private static int[] nearestInBoth(HabitatTargets.World natural, HabitatTargets.World presentDay, HabitatBiome f, int[] at) {
		for (int r = 1; r <= 200; r++) {
			for (int a = -r; a <= r; a++) {
				for (int b = -r; b <= r; b++) {
					if (Math.max(Math.abs(a), Math.abs(b)) != r) {
						continue;
					}
					int x = at[0] + 4 * a;
					int z = at[1] + 4 * b;
					if (Habitat.biome(natural.code(x, z)) == f && Habitat.biome(presentDay.code(x, z)) == f) {
						return new int[] {x, z};
					}
				}
			}
		}
		throw new AssertionError("no column of " + f.id() + " in both modes near " + at[0] + ", " + at[1]);
	}
}
