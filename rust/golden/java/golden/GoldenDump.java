package golden;

import java.io.IOException;
import java.io.PrintWriter;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.SplittableRandom;

import pl.polishforests.worldgen.habitat.HabitatClassifier;
import pl.polishforests.worldgen.landscape.ColumnSample;
import pl.polishforests.worldgen.landscape.LandscapeModel;
import pl.polishforests.worldgen.landscape.LandscapeScale;
import pl.polishforests.worldgen.landscape.Noise;

/**
 * Golden values for the Rust port (rust/crates/pf-core/tests/golden). Compiled with javac against a copy of the mod's
 * pure-Java packages (rust/golden/regen.sh); it never runs Gradle or Minecraft and never changes the mod's sources.
 *
 * <p>Doubles are written with {@link Double#toString}, the shortest decimal that round-trips, which Rust parses back to
 * the same bits. Enums are written as ordinals, booleans as 0/1, Java null as -1.
 *
 * <p>Usage: {@code java -cp <classes> golden.GoldenDump <out dir> [sections...]}; sections: noise, habitat, stand, tree,
 * ecotone, surface (the stand and ecotone sections read the generated tree palette from the path in the system property
 * {@value #PALETTE_PROPERTY}; the tree section, {@link TreeDump}, the per-tree object planners; the ecotone section,
 * {@link EcotoneDump}, the ecotones, vacancies and transects; the surface section, {@link SurfaceDump}, the surface plan
 * and the plant layer's column plans; the season section, {@link SeasonDump}, the season and forest ambience rules).
 */
public final class GoldenDump {
	static final long SEED_A = 20260927L;
	static final long SEED_B = -7_316_550_294_015_845_337L;

	public static void main(String[] args) throws IOException {
		Path out = Path.of(args[0]);
		Files.createDirectories(out);
		List<String> sections = args.length > 1 ? List.of(args).subList(1, args.length) : List.of("noise", "habitat", "stand", "tree", "ecotone", "surface", "tatra", "climate", "season");
		if (sections.contains("noise")) {
			noise(out.resolve("noise.txt"));
		}
		if (sections.contains("habitat")) {
			habitat(out, LandscapeScale.GAMEPLAY, SEED_A, "gameplay_a", 8_000);
			habitat(out, LandscapeScale.GAMEPLAY, SEED_B, "gameplay_b", 8_000);
			habitat(out, LandscapeScale.REALISTIC, SEED_A, "realistic_a", 150_000);
			habitat(out, LandscapeScale.REALISTIC, SEED_B, "realistic_b", 150_000);
		}
		if (sections.contains("stand")) {
			StandDump.Palette palette = StandDump.Palette.load(Path.of(System.getProperty(PALETTE_PROPERTY)));
			StandDump.dump(out, palette, LandscapeScale.GAMEPLAY, SEED_A, "gameplay_a", 8_000, false);
			StandDump.dump(out, palette, LandscapeScale.GAMEPLAY, SEED_B, "gameplay_b", 8_000, true);
			StandDump.dump(out, palette, LandscapeScale.REALISTIC, SEED_A, "realistic_a", 150_000, false);
			StandDump.dump(out, palette, LandscapeScale.REALISTIC, SEED_B, "realistic_b", 150_000, true);
		}
		if (sections.contains("tree")) {
			TreeDump.dump(out.resolve("tree.txt"));
		}
		if (sections.contains("ecotone")) {
			StandDump.Palette palette = StandDump.Palette.load(Path.of(System.getProperty(PALETTE_PROPERTY)));
			EcotoneDump.angles(out.resolve("ecotone_angles.txt"));
			EcotoneDump.dump(out, palette, LandscapeScale.GAMEPLAY, SEED_A, "gameplay_a", 8_000, false);
			EcotoneDump.dump(out, palette, LandscapeScale.GAMEPLAY, SEED_B, "gameplay_b", 8_000, true);
			EcotoneDump.dump(out, palette, LandscapeScale.REALISTIC, SEED_A, "realistic_a", 150_000, false);
			EcotoneDump.dump(out, palette, LandscapeScale.REALISTIC, SEED_B, "realistic_b", 150_000, true);
		}
		if (sections.contains("surface")) {
			SurfaceDump.dump(out, LandscapeScale.GAMEPLAY, SEED_A, "gameplay_a", 8_000, false);
			SurfaceDump.dump(out, LandscapeScale.REALISTIC, SEED_B, "realistic_b", 150_000, true);
		}
		if (sections.contains("climate")) {
			ClimateDump.dump(out.resolve("climate.txt"));
		}
		if (sections.contains("season")) {
			SeasonDump.dump(out.resolve("season.txt"));
		}
		if (sections.contains("tatra")) {
			TatraDump.planners(out.resolve("tatra_plans.txt"));
			TatraDump.sites(out.resolve("tatra_sites_gameplay_a.txt"), LandscapeScale.GAMEPLAY, SEED_A, "gameplay_a");
			TatraDump.sites(out.resolve("tatra_sites_realistic_b.txt"), LandscapeScale.REALISTIC, SEED_B, "realistic_b");
		}
	}

	/** System property with the path of the generated tree palette ({@code worldgen/feature/tree_stand.json}). */
	static final String PALETTE_PROPERTY = "polishforests.treePalette";

	static String d(double v) {
		return Double.toString(v);
	}

	static PrintWriter writer(Path p) throws IOException {
		return new PrintWriter(Files.newBufferedWriter(p, StandardCharsets.UTF_8));
	}

	// ------------------------------------------------------------------ noise

	static final String[] SALTS = {"habitat.granice", "habitat.platy", "habitat.pietra", "habitat.warianty",
			"habitat.timberline.clumps", "habitat.timberline.mosaic", "habitat.tatra.mosaic", "habitat.lesistosc",
			"habitat.forest_cover.fine", "habitat.forest_cover.woodlots", "habitat.forest_cover.context",
			"habitat.forest_cover.edge_fine", "stand", "zażółć gęślą jaźń", ""};

	static void noise(Path file) throws IOException {
		try (PrintWriter w = writer(file)) {
			w.println("# GoldenDump noise: grad i gx gz | salt <hash> <text> | derive seed salt-index derived-seed"
					+ " | key a b salt result | pt seed x z sample sampleD d0 d1 at fbm ridged eroded erodedSharp unit hash quantile");
			// The gradient table is private; Noise computes it with the same expression in the same JVM.
			for (int i = 0; i < 16; i++) {
				double a = (i + 0.5) * (Math.PI * 2.0 / 16.0);
				w.println("grad " + i + " " + d(Math.cos(a)) + " " + d(Math.sin(a)));
			}
			for (String s : SALTS) {
				w.println("salt " + s.hashCode() + " " + s);
			}
			long[] seeds = {0, 1, -1, SEED_A, SEED_B, Long.MIN_VALUE, Long.MAX_VALUE, 0x5A4D_1E5AL};
			for (long seed : seeds) {
				Noise n = new Noise(seed);
				for (int i = 0; i < SALTS.length; i++) {
					w.println("derive " + seed + " " + i + " " + n.derive(SALTS[i]).seed());
				}
			}
			SplittableRandom r = new SplittableRandom(42);
			for (int i = 0; i < 200; i++) {
				long a = r.nextLong();
				long b = i < 100 ? r.nextLong(-100_000, 100_000) : r.nextLong();
				long salt = r.nextLong();
				w.println("key " + a + " " + b + " " + salt + " " + Noise.key(a, b, salt));
			}
			double[] d2 = new double[2];
			for (long seed : seeds) {
				Noise n = new Noise(seed).derive("stand");
				for (int i = 0; i < 250; i++) {
					double x;
					double z;
					if (i < 20) {
						// Integer points, negative zero, and far coordinates.
						x = i == 0 ? -0.0 : i < 10 ? i - 5 : r.nextLong(-3_000_000_000L, 3_000_000_000L);
						z = i < 10 ? 5 - i : r.nextLong(-3_000_000_000L, 3_000_000_000L) + 0.25;
					} else {
						x = r.nextDouble(-50_000, 50_000);
						z = r.nextDouble(-50_000, 50_000);
					}
					double s = n.sample(x / 37.5, z / 37.5);
					double v = n.sampleD(x / 41.0, z / 41.0, d2);
					w.println("pt " + seed + " " + d(x) + " " + d(z) + " " + d(s) + " " + d(v) + " " + d(d2[0]) + " " + d(d2[1])
							+ " " + d(n.at(x, z, 37.5)) + " " + d(n.fbm(x, z, 300, 5, 0.5)) + " " + d(n.ridged(x, z, 900, 4, 0.55))
							+ " " + d(n.eroded(x, z, 1_200, 6, 0.5)) + " " + d(n.eroded(x, z, 700, 5, 0.45, 2.5))
							+ " " + d(n.unit((long) Math.floor(x), (long) Math.floor(z), 77)) + " " + n.hash((long) Math.floor(x), (long) Math.floor(z))
							+ " " + d(LandscapeModel.noiseQuantile(s)));
				}
			}
		}
	}

	// ------------------------------------------------------------------ habitat

	/**
	 * Column samples of the Java landscape model and their habitat codes in both modes: random points over ±range,
	 * patches by rivers and the sea shore (narrow zones), random patches, and patches in the nearest Tatra massif.
	 */
	static void habitat(Path out, LandscapeScale scale, long seed, String tag, double range) throws IOException {
		LandscapeModel model = new LandscapeModel(seed, scale, 1.0, true);
		HabitatClassifier natural = new HabitatClassifier(seed, model, HabitatClassifier.Mode.NATURAL);
		HabitatClassifier present = new HabitatClassifier(seed, model, HabitatClassifier.Mode.PRESENT_DAY);
		SplittableRandom r = new SplittableRandom(seed ^ 0x601DE11L);
		List<double[]> points = new ArrayList<>();
		for (int i = 0; i < 500; i++) {
			points.add(new double[] {r.nextDouble(-range, range), r.nextDouble(-range, range)});
		}
		double k = scale.local();
		// Patches: 6 by a watercourse, 3 on the coast, 4 random; 40 points each, a few meters apart.
		int river = 0;
		int coast = 0;
		int tries = 0;
		List<double[]> centers = new ArrayList<>();
		while ((river < 6 || coast < 3) && tries++ < 200_000) {
			double x = r.nextDouble(-range, range);
			double z = r.nextDouble(-range, range);
			ColumnSample s = model.sample(x, z);
			if (river < 6 && s.waters().streamOrder() > 0 && s.waters().channelDist() < 60 * k) {
				centers.add(new double[] {x, z});
				river++;
			} else if (coast < 3 && s.terrain().coastD() > -50 && s.terrain().coastD() < 400 * k) {
				centers.add(new double[] {x, z});
				coast++;
			}
		}
		for (int i = 0; i < 4; i++) {
			centers.add(new double[] {r.nextDouble(-range, range), r.nextDouble(-range, range)});
		}
		double spacing = model.tatraSpacing();
		List<LandscapeModel.Tatra> tatras = model.tatras(-spacing, -spacing, spacing, spacing);
		if (!tatras.isEmpty()) {
			LandscapeModel.Tatra t = tatras.getFirst();
			for (int i = 0; i < 6; i++) {
				double along = r.nextDouble(-t.halfLength(), t.halfLength());
				double across = r.nextDouble(-0.6, 0.6) * t.reach();
				centers.add(new double[] {t.x() + along * t.cos() - across * t.sin(), t.z() + along * t.sin() + across * t.cos()});
			}
		}
		for (double[] c : centers) {
			for (int i = 0; i < 40; i++) {
				points.add(new double[] {c[0] + r.nextDouble(-30, 30) * k, c[1] + r.nextDouble(-30, 30) * k});
			}
		}
		try (PrintWriter w = writer(out.resolve("habitat_" + tag + ".txt"))) {
			w.println("# GoldenDump habitat " + tag + " seed " + seed + " scale " + scale.id() + " tatra true");
			w.println("# x z | surface waterLevel waterKind type substrate coverDepth | terrain(26) | waters(22) | region(2)"
					+ " | codeNatural codePresentDay dgw");
			for (double[] p : points) {
				double x = p[0];
				double z = p[1];
				ColumnSample s = model.sample(x, z);
				StringBuilder b = new StringBuilder();
				b.append(d(x)).append(' ').append(d(z));
				append(b, s);
				b.append(' ').append(natural.classify(s, x, z)).append(' ').append(present.classify(s, x, z))
						.append(' ').append(d(natural.dgw(s, x, z)));
				w.println(b);
			}
		}
	}

	static void append(StringBuilder b, ColumnSample s) {
		b.append(' ').append(d(s.surface())).append(' ').append(s.waterLevel()).append(' ').append(s.waterKind().ordinal())
				.append(' ').append(s.type().ordinal()).append(' ').append(s.substrate().ordinal()).append(' ').append(d(s.coverDepth()));
		ColumnSample.Terrain t = s.terrain();
		double[] td = {t.rawSurface(), t.coastD(), t.wOutwashPlain(), t.wMorainePlateau(), t.wOldGlacialPlain(), t.wFoothills(),
				t.wBeskids(), t.wCoastland()};
		for (double v : td) {
			b.append(' ').append(d(v));
		}
		b.append(' ').append(t.landformBits());
		double[] td2 = {t.convexity(), t.duneHeight(), t.ridgeProfile(), t.massif(), t.summit(), t.cliffHeight(), t.lowShore(),
				t.bareSandWidth(), t.sandiness(), t.sBar(), t.slope(), t.aspect(), t.beachWidth(), t.wTatra(), t.wPodhale()};
		for (double v : td2) {
			b.append(' ').append(d(v));
		}
		b.append(' ').append(t.tatraPart().ordinal()).append(' ').append(t.rock() == null ? -1 : t.rock().ordinal());
		ColumnSample.Waters w = s.waters();
		b.append(' ').append(w.streamOrder()).append(' ').append(w.headwaters() ? 1 : 0).append(' ').append(d(w.channelDist()))
				.append(' ').append(d(w.channelWidth())).append(' ').append(d(w.channelLevel())).append(' ').append(w.inFloor() ? 1 : 0)
				.append(' ').append(d(w.u())).append(' ').append(d(w.floorHalfWidth())).append(' ').append(d(w.channelGradient()))
				.append(' ').append(w.convexBank() ? 1 : 0).append(' ').append(d(w.s())).append(' ').append(w.shoreLevel())
				.append(' ').append(w.standingWaterKind().ordinal()).append(' ').append(w.ombrotrophicPeat() ? 1 : 0)
				.append(' ').append(w.lakeId()).append(' ').append(d(w.standingWaterRadius())).append(' ').append(d(w.floorChannelDist()))
				.append(' ').append(d(w.floorChannelWidth())).append(' ').append(d(w.floorChannelLevel()))
				.append(' ').append(d(w.floorChannelGradient())).append(' ').append(d(w.softChannelLevel())).append(' ').append(d(w.floorFine()));
		b.append(' ').append(d(s.region().oceanicity())).append(' ').append(d(s.region().mountainInfluence()));
	}
}
