package pl.polishforests.worldgen.feature.plan;

import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.IOException;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Optional;
import org.junit.jupiter.api.Tag;
import org.junit.jupiter.api.Test;
import pl.polishforests.worldgen.norms.ForestNorms;
import pl.polishforests.worldgen.tree.AgeClass;

/**
 * Step DR0 of docs/05-m3-drzewa.md (§5.1, §6.3 "skład palet"): the simulated census of every column of the card
 * ({@link StandCensusSimulationTest#variants}, each age class) compared with the norms N1–N3 (trees per chunk, the layers
 * and heights, the composition of the main canopy) without the game, as a fixed test. The verdict of the mean over the
 * 1 ha plots of each measure with a norm must equal the verdict recorded in {@code src/test/resources/stand_census_verdicts.txt}
 * (the simulation is a pure function, so any change is a change of the stands); {@code -PwriteStandCensus} writes the file
 * anew, on purpose and with the reason in the step's report (rule §6.1: no new ✗ outside the forests of a step, at most
 * one ✗ in N1–N4 of a new column). The rows also give the mean and the number of plots out of the tolerance (report only).
 */
@Tag("slow")
class StandCensusVerdictTest {
	static final String RESOURCE = "/stand_census_verdicts.txt";

	/** The measures N1–N3 of the simulation (the keys of the simulation that the card names N1, N2 and N3). */
	static List<String> measures() {
		List<String> out = new ArrayList<>();
		for (String k : StandCensusSimulationTest.KEYS) {
			if (k.startsWith("N1.") || k.startsWith("N2.") || k.startsWith(ForestNorms.COMPOSITION)) {
				out.add(k);
			}
		}
		return out;
	}

	/** The rows of the verdicts: "variant | age | measure", then "verdict | mean | plots out / plots". */
	static Map<String, String> census() {
		Map<String, String> rows = new LinkedHashMap<>();
		List<String> measures = measures();
		for (StandCensusSimulationTest.Variant v : StandCensusSimulationTest.variants()) {
			ForestNorms.Site site = StandCensusSimulationTest.siteOf(v);
			for (AgeClass age : AgeClass.values()) {
				Map<String, List<Double>> values = StandCensusSimulationTest.values(v, age);
				for (String k : measures) {
					Optional<ForestNorms.Norm> norm = ForestNorms.of(k, v.forest(), ForestNorms.Aspect.SUMMER, age, site);
					if (norm.isEmpty()) {
						continue;
					}
					List<Double> list = values.get(k);
					double mean = StandCensusSimulationTest.mean(list);
					long out = list.stream().filter(d -> ForestNorms.verdict(d, norm.get()) == ForestNorms.Verdict.OUT).count();
					rows.put(v.name() + " | " + age.name().toLowerCase(Locale.ROOT) + " | " + k,
							ForestNorms.verdict(mean, norm.get()).name().toLowerCase(Locale.ROOT) + " | " + ForestNorms.number(mean) + " | "
									+ out + "/" + list.size() + " | norm " + norm.get().range());
				}
			}
		}
		return rows;
	}

	@Test
	void simulatedColumnsKeepTheirVerdicts() throws IOException {
		Map<String, String> now = census();
		String write = System.getProperty("polishforests.standCensus.write", "");
		if (!write.isBlank()) {
			List<String> lines = new ArrayList<>();
			lines.add("# Verdicts of the simulated census of the columns of the norms card, N1-N3 (step DR0, docs/05-m3-drzewa.md):");
			lines.add("# variant | age class | measure | verdict of the mean of the 1 ha plots | mean | plots out of the tolerance /");
			lines.add("# plots | norm. Written by ./gradlew test --tests '*StandCensusVerdictTest*' -PwriteStandCensus, checked by");
			lines.add("# StandCensusVerdictTest (the verdicts only).");
			long out = 0;
			for (Map.Entry<String, String> e : now.entrySet()) {
				lines.add(e.getKey() + " | " + e.getValue());
				out += e.getValue().startsWith("out ") ? 1 : 0;
			}
			Files.writeString(Path.of(write), String.join("\n", lines) + "\n", StandardCharsets.UTF_8);
			System.out.printf(Locale.ROOT, "[stand census] %d rows written, %d out of the tolerance%n", now.size(), out);
			return;
		}
		Map<String, String> then = new LinkedHashMap<>();
		try (InputStream in = StandCensusVerdictTest.class.getResourceAsStream(RESOURCE)) {
			assertTrue(in != null, "no " + RESOURCE + " (write it with -PwriteStandCensus)");
			for (String line : new String(in.readAllBytes(), StandardCharsets.UTF_8).split("\n")) {
				if (line.isBlank() || line.startsWith("#")) {
					continue;
				}
				String[] f = line.split(" \\| ");
				then.put(f[0] + " | " + f[1] + " | " + f[2], f[3]);
			}
		}
		List<String> problems = new ArrayList<>();
		long newOut = 0;
		for (Map.Entry<String, String> e : now.entrySet()) {
			String verdict = e.getValue().substring(0, e.getValue().indexOf(' '));
			String before = then.get(e.getKey());
			if (before == null) {
				problems.add("new row " + e.getKey() + " | " + e.getValue());
			} else if (!before.equals(verdict)) {
				problems.add(e.getKey() + ": " + before + " -> " + e.getValue());
				newOut += verdict.equals("out") ? 1 : 0;
			}
		}
		for (String k : then.keySet()) {
			if (!now.containsKey(k)) {
				problems.add("row gone: " + k);
			}
		}
		long out = now.values().stream().filter(v -> v.startsWith("out ")).count();
		System.out.printf(Locale.ROOT, "[stand census] %d rows, %d out of the tolerance, %d changed (%d new out)%n", now.size(), out,
				problems.size(), newOut);
		assertTrue(problems.isEmpty(), "the simulated census differs from " + RESOURCE + " (-PwriteStandCensus on purpose):\n"
				+ String.join("\n", problems));
	}
}
