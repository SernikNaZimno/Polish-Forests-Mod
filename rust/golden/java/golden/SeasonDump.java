package golden;

import java.io.IOException;
import java.io.PrintWriter;
import java.nio.file.Path;
import java.util.SplittableRandom;

import net.minecraft.util.RandomSource;
import pl.polishforests.block.GroundPlant;
import pl.polishforests.season.FallbackCalendar;
import pl.polishforests.season.FoliageCurve;
import pl.polishforests.season.GoldenSeasonAccess;
import pl.polishforests.season.GroundPhases;
import pl.polishforests.season.LeafFall;
import pl.polishforests.season.SeasonPhase;
import pl.polishforests.season.Seasons;
import pl.polishforests.season.SubSeason;
import pl.polishforests.season.TreeFruit;
import pl.polishforests.season.VanillaLeafPhase;
import pl.polishforests.sound.AmbienceRules;
import pl.polishforests.sound.ForestVoice;
import pl.polishforests.worldgen.habitat.HabitatBiome;
import pl.polishforests.worldgen.habitat.Species;

/**
 * The "season" section of {@link GoldenDump}: the pure season rules (the built-in calendar, the color steps, the foliage
 * curves, the leaf fall, the rowan's fruit, the vanilla leaf phase, the herb phases and tints, the bilberry's fruit) and the
 * forest ambience rules (parts of the day, forest kinds, silence, the voice weights, the draws of a voice over a test random
 * source that the Rust test rebuilds: {@link TestRandom}).
 *
 * <p>Floats are written as raw bits, doubles with {@link Double#toString} ({@code NaN} for the conifers' leafless window),
 * enums as ordinals (-1 for null), booleans as 0/1.
 */
final class SeasonDump {
	private SeasonDump() {
	}

	/**
	 * A random source for the draws of {@link AmbienceRules}: xoroshiro128++ over the state (mixStafford13(seed ^ salt),
	 * mixStafford13(seed * 31 ^ salt)), {@code nextInt(bound)} by Lemire's multiply-shift with rejection, {@code nextFloat}
	 * from the top 24 bits. The Rust test builds the same source (season::ambience::XoroshiroSource).
	 */
	static final class TestRandom implements RandomSource {
		private long lo;
		private long hi;

		TestRandom(long lo, long hi) {
			if ((lo | hi) == 0) {
				lo = 0x9E3779B97F4A7C15L;
				hi = 0x6A09E667F3BCC909L;
			}
			this.lo = lo;
			this.hi = hi;
		}

		static TestRandom seeded(long seed) {
			return new TestRandom(mix(seed ^ 0x5A4E_FA04_A3B1_E7C5L), mix(seed * 31 ^ 0x5A4E_FA04_A3B1_E7C5L));
		}

		static long mix(long z) {
			z = (z ^ (z >>> 30)) * 0xBF58476D1CE4E5B9L;
			z = (z ^ (z >>> 27)) * 0x94D049BB133111EBL;
			return z ^ (z >>> 31);
		}

		long nextLong() {
			long l = lo;
			long m = hi;
			long n = Long.rotateLeft(l + m, 17) + l;
			m ^= l;
			lo = Long.rotateLeft(l, 49) ^ m ^ (m << 21);
			hi = Long.rotateLeft(m, 28);
			return n;
		}

		@Override
		public int nextInt(int bound) {
			long l = Integer.toUnsignedLong((int) nextLong());
			long m = l * bound;
			long n = m & 0xFFFFFFFFL;
			if (n < bound) {
				int i = Integer.remainderUnsigned(~bound + 1, bound);
				while (n < i) {
					l = Integer.toUnsignedLong((int) nextLong());
					m = l * bound;
					n = m & 0xFFFFFFFFL;
				}
			}
			return (int) (m >> 32);
		}

		@Override
		public float nextFloat() {
			return (int) (nextLong() >>> 40) * 5.9604645E-8F;
		}
	}

	static String d(double v) {
		return Double.toString(v);
	}

	static int f(float v) {
		return Float.floatToRawIntBits(v);
	}

	static int b(boolean v) {
		return v ? 1 : 0;
	}

	static void dump(Path file) throws IOException {
		SplittableRandom r = new SplittableRandom(0x5EA5_0A11L);
		try (PrintWriter w = GoldenDump.writer(file)) {
			w.println("# GoldenDump season: cal | daytime | step | stepat | species | leaf | at | twigs | summer | cwinter | lerp"
					+ " | darken | bear | rowan | fruit | vnoise | vphase | ground | lily | bilberry | bracken | shift | berry"
					+ " | fruiting | aphase | kind | silence | chorus | weight | choose | interval");
			calendar(w, r);
			foliage(w, r);
			fruit(w, r);
			vanilla(w, r);
			ground(w, r);
			ambience(w, r);
		}
	}

	private static void calendar(PrintWriter w, SplittableRandom r) {
		FallbackCalendar[] cals = {Seasons.BUILT_IN, new FallbackCalendar(12), new FallbackCalendar(1, SubSeason.MID_WINTER),
				new FallbackCalendar(7, SubSeason.EARLY_AUTUMN)};
		int[] days = {Seasons.DEFAULT_DAYS_PER_SUB_SEASON, 12, 1, 7};
		w.println("# cal <calendar> <days/sub> <start> <dayTime>: <sub> <progress> <step>");
		w.println("# daytime <calendar> <sub> <day>: <dayTime>");
		for (int c = 0; c < cals.length; c++) {
			FallbackCalendar cal = cals[c];
			for (SubSeason sub : SubSeason.values()) {
				for (int day : new int[] {0, days[c] - 1, days[c], 3 * days[c]}) {
					long t = cal.dayTimeOf(sub, day);
					w.println("daytime " + c + " " + sub.ordinal() + " " + day + ": " + t);
					for (long dt : new long[] {t - 1, t, t + 1, t + 12_000, t + 23_999}) {
						cal(w, c, days[c], cal, dt);
					}
				}
			}
			for (int i = 0; i < 200; i++) {
				long dt = i < 100 ? r.nextLong(-50_000_000L, 50_000_000L) : r.nextLong();
				cal(w, c, days[c], cal, dt);
			}
			cal(w, c, days[c], cal, Long.MIN_VALUE);
			cal(w, c, days[c], cal, Long.MAX_VALUE);
		}
		w.println("# step <step>: <sub> <first step of sub>");
		for (int s = -40; s < 80; s++) {
			SubSeason sub = SeasonPhase.subSeason(s);
			w.println("step " + s + ": " + sub.ordinal() + " " + SeasonPhase.firstStep(sub));
		}
		w.println("# stepat <progress>: <step>");
		for (int i = 0; i < 300; i++) {
			double p = i < 100 ? i / 100.0 : i < 120 ? (i - 110) * 0.5 : r.nextDouble(-0.2, 1.2);
			w.println("stepat " + d(p) + ": " + SeasonPhase.stepAt(p));
		}
		for (double p : new double[] {Double.NaN, Math.nextDown(1.0), 1.0 / 36.0, 35.0 / 36.0, -0.0}) {
			w.println("stepat " + d(p) + ": " + SeasonPhase.stepAt(p));
		}
	}

	private static void cal(PrintWriter w, int c, int days, FallbackCalendar cal, long dt) {
		double p = GoldenSeasonAccess.progressAt(cal, dt);
		w.println("cal " + c + " " + days + " " + cal.start().ordinal() + " " + dt + ": " + GoldenSeasonAccess.subSeasonAt(cal, dt).ordinal()
				+ " " + d(p) + " " + SeasonPhase.stepAt(p));
	}

	private static int[] raws() {
		HabitatBiome[] biomes = HabitatBiome.values();
		int[] raws = new int[biomes.length + 2];
		raws[0] = FoliageCurve.DEFAULT_FOLIAGE;
		raws[1] = 0xFF48B518;
		for (int i = 0; i < biomes.length; i++) {
			raws[i + 2] = biomes[i].foliageColor();
		}
		return raws;
	}

	private static void foliage(PrintWriter w, SplittableRandom r) {
		int[] raws = raws();
		int k = 0;
		w.println("# species <species>: <conifer> <marcescent> <leafFall> <budBurst> <bare> <autumnStart>");
		w.println("# leaf <species> <step> <phase> <dry> <raw>: <color> <leafless> <fall chance bits>");
		w.println("# at <species> <position> <dry> <raw>: <colorAt>");
		w.println("# twigs|summer <species> <raw>: <color>");
		for (Species s : FoliageCurve.species()) {
			int o = s.ordinal();
			w.println("species " + o + ": " + b(FoliageCurve.conifer(s)) + " " + b(FoliageCurve.marcescent(s)) + " "
					+ d(FoliageCurve.leafFall(s)) + " " + d(FoliageCurve.budBurst(s)) + " " + d(FoliageCurve.bare(s)) + " "
					+ d(FoliageCurve.autumnStart(s)));
			for (int step = -1; step <= SeasonPhase.STEPS; step++) {
				for (int phase = 0; phase < FoliageCurve.PHASES; phase++) {
					for (int dry = 0; dry < 2; dry++) {
						int raw = raws[k++ % raws.length];
						w.println("leaf " + o + " " + step + " " + phase + " " + dry + " " + raw + ": "
								+ FoliageCurve.color(s, step, phase, dry == 1, raw) + " " + b(FoliageCurve.leafless(s, step, phase, dry == 1))
								+ " " + f(LeafFall.chance(s, step, phase, dry == 1)));
					}
				}
			}
			for (int i = 0; i < 160; i++) {
				double at = i < 150 ? i * 0.25 - 0.6 : r.nextDouble(-100, 100);
				int raw = raws[k++ % raws.length];
				int dry = i & 1;
				w.println("at " + o + " " + d(at) + " " + dry + " " + raw + ": " + FoliageCurve.colorAt(s, at, dry == 1, raw));
			}
			for (int raw : raws) {
				w.println("twigs " + o + " " + raw + ": " + FoliageCurve.twigs(s, raw));
				w.println("summer " + o + " " + raw + ": " + FoliageCurve.summer(s, raw));
			}
		}
		// A species without a curve (the hazel): no leaf fall, never leafless.
		for (int step = 0; step < SeasonPhase.STEPS; step += 5) {
			w.println("leaf " + Species.HAZEL.ordinal() + " " + step + " 1 0 0: -1 " + b(FoliageCurve.leafless(Species.HAZEL, step, 1, false))
					+ " " + f(LeafFall.chance(Species.HAZEL, step, 1, false)));
		}
		w.println("# cwinter <x>: <share>");
		for (int i = 0; i < 120; i++) {
			double x = i * 0.31;
			w.println("cwinter " + d(x) + ": " + d(GoldenSeasonAccess.coniferWinter(x)));
		}
		w.println("# lerp <a> <b> <f>: <c> | darken <rgb> <by>: <c>");
		for (int i = 0; i < 200; i++) {
			int a = r.nextInt(0x1000000);
			int c = r.nextInt(0x1000000);
			double t = i < 10 ? i / 9.0 : r.nextDouble();
			w.println("lerp " + a + " " + c + " " + d(t) + ": " + GoldenSeasonAccess.lerp(a, c, t));
			double by = r.nextDouble(0, 0.5);
			w.println("darken " + a + " " + d(by) + ": " + GoldenSeasonAccess.darken(a, by));
		}
	}

	private static void fruit(PrintWriter w, SplittableRandom r) {
		w.println("# bear <x> <y> <z>: <bearing> | rowan <position>: <look> | fruit <species> <step> <phase> <x> <y> <z>: <look>");
		for (int i = 0; i < 2000; i++) {
			int x = i < 10 ? i - 5 : r.nextInt(-3_000_000, 3_000_000);
			int y = r.nextInt(-64, 320);
			int z = i < 10 ? 5 - i : r.nextInt(-3_000_000, 3_000_000);
			w.println("bear " + x + " " + y + " " + z + ": " + b(TreeFruit.bearing(x, y, z)));
		}
		for (int i = 0; i < 400; i++) {
			double at = i * 0.1 - 2;
			w.println("rowan " + d(at) + ": " + GoldenSeasonAccess.rowanAt(at).ordinal());
		}
		for (int i = 0; i < 600; i++) {
			Species s = i % 5 == 0 ? Species.BIRCH : Species.ROWAN;
			int step = r.nextInt(-5, 45);
			int phase = r.nextInt(4);
			int x = r.nextInt(-1000, 1000);
			int y = r.nextInt(40, 200);
			int z = r.nextInt(-1000, 1000);
			w.println("fruit " + s.ordinal() + " " + step + " " + phase + " " + x + " " + y + " " + z + ": "
					+ TreeFruit.look(s, step, phase, x, y, z).ordinal());
		}
	}

	private static void vanilla(PrintWriter w, SplittableRandom r) {
		w.println("# vnoise <x> <z>: <noise> | vphase <x> <z>: <phase>");
		for (int i = 0; i < 2000; i++) {
			int x = i < 200 ? (i % 20) * 7 - 70 : r.nextInt(-200_000, 200_000);
			int z = i < 200 ? (i / 20) * 9 - 45 : r.nextInt(-200_000, 200_000);
			w.println("vnoise " + x + " " + z + ": " + d(GoldenSeasonAccess.vanillaNoise(x, z)));
			w.println("vphase " + x + " " + z + ": " + VanillaLeafPhase.phase(x, z));
		}
	}

	private static void ground(PrintWriter w, SplittableRandom r) {
		w.println("# ground <plant> <step> <x> <z>: <look> <withdrawn> | lily <step> <x> <z> <raw>: <look> <color>");
		w.println("# bilberry|bracken <step> <x> <z> <raw>: <color> | shift <x> <z>: <shift>");
		w.println("# berry <x> <y> <z> <serial>: <fertile> <ripe after catch-up> | fruiting <sub>: <bilberry fruits>");
		int[][] pos = {{0, 0}, {13, -7}, {-1000, 377}, {123_456, -654_321}};
		int[] grass = {0x91BD59, 0x79C05A, 0x6A7039, 0x8DB360};
		for (GroundPlant g : GroundPlant.values()) {
			for (int step = -1; step <= SeasonPhase.STEPS; step++) {
				for (int[] p : pos) {
					w.println("ground " + g.ordinal() + " " + step + " " + p[0] + " " + p[1] + ": "
							+ GroundPhases.look(g, step, p[0], p[1]).ordinal() + " " + b(GroundPhases.withdrawn(g, step, p[0], p[1])));
				}
			}
		}
		for (int i = 0; i < 600; i++) {
			int step = i < 148 ? i / 4 - 1 : r.nextInt(-10, 50);
			int x = i < 148 ? pos[i % 4][0] : r.nextInt(-100_000, 100_000);
			int z = i < 148 ? pos[i % 4][1] : r.nextInt(-100_000, 100_000);
			int raw = grass[i % grass.length] | (i % 7 == 0 ? 0xFF000000 : 0);
			w.println("lily " + step + " " + x + " " + z + " " + raw + ": " + GroundPhases.lilyOfTheValley(step, x, z).ordinal() + " "
					+ GroundPhases.lilyColor(step, x, z, raw));
			w.println("bilberry " + step + " " + x + " " + z + " " + raw + ": " + GroundPhases.bilberryColor(step, x, z, raw));
			w.println("bracken " + step + " " + x + " " + z + " " + raw + ": " + GroundPhases.brackenColor(step, x, z, raw));
		}
		for (int i = 0; i < 500; i++) {
			int x = i < 25 ? i % 5 - 2 : r.nextInt();
			int z = i < 25 ? i / 5 - 2 : r.nextInt();
			w.println("shift " + x + " " + z + ": " + d(GroundPhases.shift(x, z)));
		}
		for (int i = 0; i < 1000; i++) {
			int x = r.nextInt(-3_000_000, 3_000_000);
			int y = r.nextInt(-64, 320);
			int z = r.nextInt(-3_000_000, 3_000_000);
			long serial = i < 500 ? r.nextLong(0, 100_000) : r.nextLong();
			w.println("berry " + x + " " + y + " " + z + " " + serial + ": " + b(GroundPhases.fertile(x, y, z)) + " "
					+ b(GroundPhases.ripeAfterCatchUp(x, y, z, serial)));
		}
		for (SubSeason sub : SubSeason.values()) {
			w.println("fruiting " + sub.ordinal() + ": " + b(GroundPhases.fruiting(sub)));
		}
	}

	private static int ord(Enum<?> e) {
		return e == null ? -1 : e.ordinal();
	}

	private static void ambience(PrintWriter w, SplittableRandom r) {
		w.println("# aphase <time of day>: <phase> | kind <habitat>: <kind> <wet> | silence <sub>: <bits> | chorus <phase> <sub>: <0/1>");
		w.println("# weight <voice> <phase> <kind> <wet> <sub>: <bits> | choose <habitat> <sub> <phase> <seed>: <voice> <voice> <interval>");
		for (int i = 0; i < 400; i++) {
			long t = i < 240 ? i * 100L - 24_000 + (i % 3) - 1 : r.nextLong();
			w.println("aphase " + t + ": " + AmbienceRules.phase(t).ordinal());
		}
		for (long t : new long[] {1999, 2000, 10_499, 10_500, 13_499, 13_500, 22_499, 22_500, Long.MIN_VALUE, Long.MAX_VALUE}) {
			w.println("aphase " + t + ": " + AmbienceRules.phase(t).ordinal());
		}
		w.println("kind -1: " + ord(AmbienceRules.kind(null)) + " " + b(AmbienceRules.wet(null)));
		for (HabitatBiome h : HabitatBiome.values()) {
			w.println("kind " + h.ordinal() + ": " + ord(AmbienceRules.kind(h)) + " " + b(AmbienceRules.wet(h)));
		}
		for (SubSeason sub : SubSeason.values()) {
			w.println("silence " + sub.ordinal() + ": " + f(AmbienceRules.silence(sub)));
			for (AmbienceRules.Phase p : AmbienceRules.Phase.values()) {
				w.println("chorus " + p.ordinal() + " " + sub.ordinal() + ": " + b(AmbienceRules.chorus(p, sub)));
			}
		}
		for (ForestVoice v : ForestVoice.values()) {
			for (AmbienceRules.Phase p : AmbienceRules.Phase.values()) {
				for (AmbienceRules.ForestKind k : AmbienceRules.ForestKind.values()) {
					for (int wet = 0; wet < 2; wet++) {
						for (SubSeason sub : SubSeason.values()) {
							w.println("weight " + v.ordinal() + " " + p.ordinal() + " " + k.ordinal() + " " + wet + " " + sub.ordinal() + ": "
									+ f(v.weight(p, k, wet == 1, sub)));
						}
					}
				}
			}
		}
		HabitatBiome[] habitats = HabitatBiome.values();
		for (int i = 0; i < 4000; i++) {
			HabitatBiome h = i % 50 == 0 ? null : habitats[r.nextInt(habitats.length)];
			SubSeason sub = SubSeason.values()[r.nextInt(12)];
			AmbienceRules.Phase p = AmbienceRules.Phase.values()[r.nextInt(4)];
			long seed = r.nextLong();
			TestRandom t = TestRandom.seeded(seed);
			ForestVoice a = AmbienceRules.choose(h, sub, p, t);
			ForestVoice c = AmbienceRules.choose(h, sub, p, t);
			int interval = AmbienceRules.interval(p, t);
			w.println("choose " + ord(h) + " " + sub.ordinal() + " " + p.ordinal() + " " + seed + ": " + ord(a) + " " + ord(c) + " " + interval);
		}
	}
}
