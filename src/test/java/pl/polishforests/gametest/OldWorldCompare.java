package pl.polishforests.gametest;

import com.google.gson.JsonObject;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.stream.Stream;
import pl.polishforests.block.GameRegistries;

/**
 * Judges the saved captures of the game test {@code old_world} (R-13) again without the game, with the rules of
 * {@link OldWorldDiff} as they are now:
 *
 * <pre>./gradlew oldWorldCompare -PoldWorldMade=&lt;made worlds&gt; -PoldWorldOpened=&lt;report folder&gt; [-PoldWorldBase=&lt;report folder&gt;]</pre>
 *
 * The first folder holds the made worlds ({@code <world>/manifest.json.gz}), the second one the captures of the run that
 * opened them ({@code <world>_1|2|3.json.gz}), the third one those of the older version itself. The comparison is printed and
 * written to {@code compare.txt} in the second folder; the exit status is 1 when anything is lost or was not opened. The
 * captures hold the worlds only: the screens, the commands, the new chunks, the soils and the log are in the
 * {@code report.txt} of the game run.
 */
public final class OldWorldCompare {
	/** The captures of a world by their number (from 1). */
	private static final List<String> MOMENTS = List.of("first opening", "after new chunks", "second opening");

	private OldWorldCompare() {
	}

	/** The report and what is lost. */
	record Verdict(String report, List<String> failures) {
	}

	public static void main(String[] args) throws IOException {
		if (args.length != 3 || args[0].isBlank() || args[1].isBlank()) {
			System.err.println("Usage: <folder of the made worlds> <report folder of the run that opened them> <report folder of the older version or empty>");
			System.exit(2);
		}
		GameRegistries.bootstrap();
		Path opened = Path.of(args[1]);
		Verdict verdict = judge(Path.of(args[0]), opened, args[2].isBlank() ? null : Path.of(args[2]));
		Files.writeString(opened.resolve("compare.txt"), verdict.report);
		System.out.println(verdict.report);
		System.exit(verdict.failures.isEmpty() ? 0 : 1);
	}

	/** @param base the captures of the older version itself, or null */
	static Verdict judge(Path made, Path opened, Path base) throws IOException {
		List<Path> worlds;
		try (Stream<Path> list = Files.list(made)) {
			worlds = list.filter(p -> Files.isRegularFile(p.resolve("manifest.json.gz"))).sorted().toList();
		}
		StringBuilder report = new StringBuilder("made worlds: " + made + "\nopened worlds: " + opened + "\nbaseline (the older version itself): "
				+ (base == null ? "none" : base) + "\n");
		List<String> failures = new ArrayList<>();
		if (worlds.isEmpty()) {
			failures.add("no made world in " + made);
		}
		for (Path world : worlds) {
			String id = world.getFileName().toString();
			JsonObject old = OldWorldManifest.read(world.resolve("manifest.json.gz"));
			report.append("\n== ").append(id).append(" ==\n").append(OldWorldDiff.contents(old)).append('\n');
			List<String> own = new ArrayList<>();
			for (int i = 0; i < MOMENTS.size(); i++) {
				String file = id + "_" + (i + 1) + ".json.gz";
				if (!Files.isRegularFile(opened.resolve(file)) || base != null && !Files.isRegularFile(base.resolve(file))) {
					own.add(MOMENTS.get(i) + ": " + file + " is missing in " + (Files.isRegularFile(opened.resolve(file)) ? base : opened));
					continue;
				}
				OldWorldDiff.Result result = OldWorldDiff.compare(old, OldWorldManifest.read(opened.resolve(file)),
						base == null ? null : OldWorldManifest.read(base.resolve(file)));
				report.append("  ").append(MOMENTS.get(i)).append(":\n").append(result.text("    "));
				own.addAll(result.failures(MOMENTS.get(i)));
			}
			report.append(own.isEmpty() ? "PASS " : "FAIL ").append(id).append('\n');
			own.forEach(f -> report.append("  FAILURE ").append(f).append('\n'));
			own.forEach(f -> failures.add(id + ": " + f));
		}
		report.append(failures.isEmpty() ? "\nPASS\n" : "\nFAIL\n");
		return new Verdict(report.toString(), failures);
	}
}
