package golden;

import java.io.IOException;
import java.io.PrintWriter;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.SplittableRandom;
import java.util.TreeMap;

import pl.polishforests.worldgen.feature.plan.Ecotone;
import pl.polishforests.worldgen.feature.plan.ForestBlend;
import pl.polishforests.worldgen.feature.plan.SpeciesRamp;
import pl.polishforests.worldgen.feature.plan.StandVacancies;
import pl.polishforests.worldgen.feature.plan.TransectPalettes;
import pl.polishforests.worldgen.feature.plan.TreeStandPlan;
import pl.polishforests.worldgen.habitat.Habitat;
import pl.polishforests.worldgen.habitat.HabitatBiome;
import pl.polishforests.worldgen.habitat.HabitatClassifier;
import pl.polishforests.worldgen.habitat.Zone;
import pl.polishforests.worldgen.landscape.ColumnSample;
import pl.polishforests.worldgen.landscape.LandscapeModel;
import pl.polishforests.worldgen.landscape.LandscapeScale;
import pl.polishforests.worldgen.landscape.Noise;
import pl.polishforests.worldgen.tree.CrownTerritories;
import pl.polishforests.worldgen.tree.ForestStandMap;

/**
 * The "ecotone" section of {@link GoldenDump}: {@link Ecotone} on the regions of chunks with borders (forest edges,
 * waterside zones, forests of the wide blend), the vacancies of the crown territories ({@link StandVacancies}) and the
 * palette transitions of a transect ({@link TransectPalettes}). The region codes are written (run-length encoded) so
 * the Rust test needs no landscape model; the calls of the blend's sampler and of the Tatra park are recorded as in
 * {@link StandDump}, and so are the neighbor data the vacancies ask for (water depth from the column sample, as in
 * {@code StandDump}, and the neighbor chunks' range ramps).
 */
final class EcotoneDump {
	private EcotoneDump() {
	}

	/** The soft (waterside) zones of the land, as {@code Ecotone.SOFT_ZONES}. */
	static final Set<Zone> SOFT = Set.of(Zone.SHORE_REEDBED, Zone.WILLOW_SCRUB, Zone.HERB_FRINGE, Zone.TALL_HERBS,
			Zone.RIVERSIDE_WILLOWS, Zone.WILLOW_CARR, Zone.MONTANE_TALL_HERBS, Zone.SPRING_AREA, Zone.SHORE_ALDERS, Zone.TREE_ROW);

	/** The cosine and sine table of the ecotone vectors, as {@code Ecotone}'s static block computes it. */
	static void angles(Path file) throws IOException {
		try (PrintWriter w = GoldenDump.writer(file)) {
			w.println("# GoldenDump ecotone angles: i cos-bits sin-bits (Math.cos/sin(2 PI i / 1024), hex)");
			for (int i = 0; i < 1024; i++) {
				w.println("angle " + i + " " + Long.toHexString(Double.doubleToRawLongBits(Math.cos(2 * Math.PI * i / 1024))) + " "
						+ Long.toHexString(Double.doubleToRawLongBits(Math.sin(2 * Math.PI * i / 1024))));
			}
		}
	}

	static String rle(int[] v) {
		StringBuilder b = new StringBuilder();
		int i = 0;
		while (i < v.length) {
			int j = i;
			while (j < v.length && v[j] == v[i]) {
				j++;
			}
			b.append(' ').append(v[i]);
			if (j - i > 1) {
				b.append('*').append(j - i);
			}
			i = j;
		}
		return b.toString();
	}

	static String rle(byte[] v) {
		int[] a = new int[v.length];
		for (int i = 0; i < v.length; i++) {
			a[i] = v[i];
		}
		return rle(a);
	}

	static void dump(Path out, StandDump.Palette palette, LandscapeScale scale, long seed, String tag, double range, boolean presentDay)
			throws IOException {
		LandscapeModel model = new LandscapeModel(seed, scale, 1.0, true);
		HabitatClassifier classifier = new HabitatClassifier(seed, model,
				presentDay ? HabitatClassifier.Mode.PRESENT_DAY : HabitatClassifier.Mode.NATURAL);
		double k = scale.local();
		TreeMap<Long, Integer> samples = new TreeMap<>();
		ForestBlend.Sampler plain = (x, z) -> classifier.classify(model.sample(x, z), x, z);
		ForestBlend.Sampler recorded = (x, z) -> {
			int c = plain.code(x, z);
			samples.put((long) x << 32 | z & 0xFFFF_FFFFL, c);
			return c;
		};
		ForestBlend blend = new ForestBlend(seed, k, recorded);
		TreeMap<String, Boolean> park = new TreeMap<>();
		ForestStandMap stands = new ForestStandMap(seed, k, 0.85, blend.standProfiles()).withPresentDay(presentDay);
		if (model.hasTatra()) {
			stands.withPark((x, z) -> {
				boolean in = model.tatraPark(x, z);
				park.put(GoldenDump.d(x) + " " + GoldenDump.d(z), in);
				return in;
			});
		}
		CrownTerritories crowns = new CrownTerritories(seed, stands);
		Noise root = new Noise(seed);
		Noise rampNoise = root.derive(StandDump.RAMP_SALT);
		Noise gaps = root.derive(StandDump.GAP_SALT);
		TreeStandPlan.Candidates candidates = new TreeStandPlan.Candidates(seed);
		Ecotone.Noises noises = Ecotone.Noises.of(seed);

		try (PrintWriter w = GoldenDump.writer(out.resolve("ecotone_" + tag + ".txt"))) {
			w.println("# GoldenDump ecotone " + tag);
			w.println("# world seed k presentDay tatra | per chunk: eco cx cz kind, region (9 chunks of 256 codes, rle, null: -),"
					+ " trees plants ground soil (with the blend), trees0 (without), edges shrubs | ground (with noises),"
					+ " shrubcodes groundcodes, edges0 (nominal: shrubs | ground | shrubcodes | groundcodes), provable (48x48 of"
					+ " the region, TREES_SALT), then for some forest chunks: ramp(4), depth, plan, vac (surelyVacant per kept"
					+ " candidate of the 48x48 window) | nd x z depth | nr cx cz ramp(4) | transect x0 z0 x1 z1 steps band"
					+ " rank..., tw treeWidths | groundWidths | fieldWidths, ts treeShares | groundShares | sample x z code |"
					+ " park x z in");
			w.println("world " + seed + " " + GoldenDump.d(k) + " " + (presentDay ? 1 : 0) + " " + (model.hasTatra() ? 1 : 0));
			TreeMap<Long, Integer> neighborDepth = new TreeMap<>();
			TreeMap<Long, float[]> neighborRamp = new TreeMap<>();
			List<int[]> chunks = chunks(model, classifier, seed, range);
			int vacancies = 0;
			for (int[] c : chunks) {
				int cx = c[0];
				int cz = c[1];
				int[][] around = new int[9][];
				for (int dx = -1; dx <= 1; dx++) {
					for (int dz = -1; dz <= 1; dz++) {
						// One neighbor unknown in some chunks (a chunk without habitats in the game).
						boolean missing = c[2] == 3 && dx == 1 && dz == -1;
						around[(dx + 1) * 3 + dz + 1] = missing ? null : StandDump.codes(model, classifier, cx + dx, cz + dz);
					}
				}
				w.println("eco " + cx + " " + cz + " " + c[2]);
				StringBuilder b = new StringBuilder("region");
				for (int[] a : around) {
					b.append(a == null ? " -" : rle(a)).append(" |");
				}
				w.println(b);
				Ecotone.Region region = Ecotone.Region.of(cx, cz, around, k).withBlend(blend);
				Ecotone.Region bare = Ecotone.Region.of(cx, cz, around, k);
				w.println("trees" + rle(Ecotone.effective(region, Ecotone.Layer.TREES, seed, Ecotone.TREES_SALT, 1)));
				int[] plants = Ecotone.effective(region, Ecotone.Layer.PLANTS, seed, Ecotone.PLANTS_SALT, 1);
				int[] ground = Ecotone.effective(region, Ecotone.Layer.PLANTS, seed, Ecotone.GROUND_SALT, Ecotone.GROUND_PATCH);
				w.println("plants" + rle(plants));
				w.println("ground" + rle(ground));
				w.println("soil" + rle(Ecotone.effective(region, Ecotone.Layer.SOIL, seed, 0x5011_B1E0L, 3)));
				w.println("trees0" + rle(Ecotone.effective(bare, Ecotone.Layer.TREES, seed, Ecotone.TREES_SALT, 1)));
				Ecotone.Edges e = Ecotone.edges(region, noises, plants, ground);
				w.println("edges" + rle(e.shrubs()) + " |" + rle(e.ground()));
				w.println("shrubcodes" + rle(plants));
				w.println("groundcodes" + rle(ground));
				int[] plants0 = new int[256];
				int[] ground0 = new int[256];
				Ecotone.Edges e0 = Ecotone.edges(bare, null, plants0, ground0);
				w.println("edges0" + rle(e0.shrubs()) + " |" + rle(e0.ground()) + " |" + rle(plants0) + " |" + rle(ground0));
				int[] provable = new int[48 * 48];
				for (int x = -16; x < 32; x++) {
					for (int z = -16; z < 32; z++) {
						provable[(x + 16) * 48 + z + 16] = Ecotone.provableTrees(region, seed, Ecotone.TREES_SALT, x, z);
					}
				}
				w.println("provable" + rle(provable));
				int[] trees = Ecotone.effective(region, Ecotone.Layer.TREES, seed, Ecotone.TREES_SALT, 1);
				if (vacancies < 10 && Habitat.biome(trees[8 * 16 + 8]).isForest() && c[2] != 3) {
					vacancies++;
					vacancies(w, model, cx, cz, region, trees, palette, stands, crowns, candidates, rampNoise, gaps, seed, k,
							neighborDepth, neighborRamp);
				}
			}
			for (Map.Entry<Long, Integer> e : neighborDepth.entrySet()) {
				w.println("nd " + (int) (e.getKey() >> 32) + " " + (int) (long) e.getKey() + " " + e.getValue());
			}
			for (Map.Entry<Long, float[]> e : neighborRamp.entrySet()) {
				float[] r = e.getValue();
				w.println("nr " + (int) (e.getKey() >> 32) + " " + (int) (long) e.getKey() + " " + r[0] + " " + r[1] + " " + r[2] + " " + r[3]);
			}
			transect(w, plain, recorded, blend, seed, k, range);
			for (Map.Entry<Long, Integer> e : samples.entrySet()) {
				w.println("sample " + (int) (e.getKey() >> 32) + " " + (int) (long) e.getKey() + " " + e.getValue());
			}
			for (Map.Entry<String, Boolean> e : park.entrySet()) {
				w.println("park " + e.getKey() + " " + (e.getValue() ? 1 : 0));
			}
			System.out.println("ecotone " + tag + ": " + chunks.size() + " chunks, " + vacancies + " with vacancies, "
					+ samples.size() + " samples");
		}
	}

	static float[] ramp(LandscapeModel model, Noise rampNoise, int cx, int cz, double k) {
		ColumnSample center = model.sample(cx * 16 + 8, cz * 16 + 8);
		return SpeciesRamp.factors((float) center.region().oceanicity(), (float) center.region().mountainInfluence(), rampNoise,
				cx * 16 + 8, cz * 16 + 8, k);
	}

	static int depth(LandscapeModel model, int x, int z) {
		ColumnSample s = model.sample(x, z);
		return s.hasWater() ? Math.max(1, (int) Math.ceil(s.waterLevel() - s.surface())) : 0;
	}

	static void vacancies(PrintWriter w, LandscapeModel model, int cx, int cz, Ecotone.Region region, int[] trees,
			StandDump.Palette palette, ForestStandMap stands, CrownTerritories crowns, TreeStandPlan.Candidates candidates,
			Noise rampNoise, Noise gaps, long seed, double k, TreeMap<Long, Integer> neighborDepth,
			TreeMap<Long, float[]> neighborRamp) {
		int minX = cx * 16;
		int minZ = cz * 16;
		float[] ramp = ramp(model, rampNoise, cx, cz, k);
		int[] depth = new int[256];
		for (int i = 0; i < 256; i++) {
			depth[i] = depth(model, minX + (i >> 4), minZ + (i & 15));
		}
		TreeStandPlan.Stand stand = new TreeStandPlan.Stand(ramp, gaps, k, stands, crowns);
		int[] plan = TreeStandPlan.of(trees, depth, palette.plan, seed, cx, cz, stand);
		StandVacancies.Neighbors neighbors = new StandVacancies.Neighbors() {
			@Override
			public int waterDepth(int x, int z) {
				int d = depth(model, x, z);
				neighborDepth.put((long) x << 32 | z & 0xFFFF_FFFFL, d);
				return d;
			}

			@Override
			public float[] ramp(int chunkX, int chunkZ) {
				float[] r = EcotoneDump.ramp(model, rampNoise, chunkX, chunkZ, k);
				neighborRamp.put((long) chunkX << 32 | chunkZ & 0xFFFF_FFFFL, r);
				return r;
			}
		};
		StandVacancies v = new StandVacancies(cx, cz, plan, region, palette.plan, stand, neighbors, candidates, seed);
		w.println("ramp " + ramp[0] + " " + ramp[1] + " " + ramp[2] + " " + ramp[3]);
		w.println("depth" + rle(depth));
		StringBuilder b = new StringBuilder("plan ").append(plan.length);
		for (int t : plan) {
			b.append(' ').append(t);
		}
		w.println(b);
		StringBuilder sure = new StringBuilder();
		candidates.forEach(minX - 16, minZ - 16, minX + 31, minZ + 31, (x, z) -> sure.append(v.surelyVacant(x, z) ? '1' : '0'));
		w.println("vac " + sure);
	}

	/** Chunks whose region has borders: forest edges, waterside zones, forests of the blend, and random ones. */
	static List<int[]> chunks(LandscapeModel model, HabitatClassifier classifier, long seed, double range) {
		int[] left = {7, 5, 6, 3, 2};
		SplittableRandom r = new SplittableRandom(seed ^ 0xEC07_0E5AL);
		List<int[]> out = new ArrayList<>();
		Set<Long> taken = new HashSet<>();
		for (int tries = 0; tries < 6_000 && (left[0] + left[1] + left[2] + left[3] + left[4]) > 0; tries++) {
			int cx = Math.floorDiv((int) Math.floor(r.nextDouble(-range, range)), 16);
			int cz = Math.floorDiv((int) Math.floor(r.nextDouble(-range, range)), 16);
			if (!taken.add((long) cx << 32 | cz & 0xFFFF_FFFFL)) {
				continue;
			}
			// A cheap look first: the chunk's own codes on a coarse grid of its 3 x 3 chunks.
			Set<Integer> seen = new HashSet<>();
			for (int x = -16; x < 32; x += 4) {
				for (int z = -16; z < 32; z += 4) {
					int wx = cx * 16 + x;
					int wz = cz * 16 + z;
					seen.add(classifier.classify(model.sample(wx, wz), wx, wz));
				}
			}
			if (seen.size() < 2) {
				continue;
			}
			boolean forest = false;
			boolean open = false;
			boolean soft = false;
			Set<Integer> members = new HashSet<>();
			for (int code : seen) {
				HabitatBiome b = Habitat.biome(code);
				Zone zone = Habitat.zone(code);
				forest |= b.isForest() && zone == Zone.NONE;
				open |= Ecotone.openLand(code) && zone == Zone.NONE;
				soft |= SOFT.contains(zone);
				if (ForestBlend.member(code) > 0) {
					members.add(ForestBlend.member(code));
				}
			}
			int kind = -1;
			if (left[0] > 0 && forest && open) {
				kind = 0;
			} else if (left[1] > 0 && soft) {
				kind = 1;
			} else if (left[2] > 0 && members.size() >= 2) {
				kind = 2;
			} else if (left[3] > 0 && forest) {
				kind = 3;
			} else if (left[4] > 0) {
				kind = 4;
			}
			if (kind >= 0) {
				left[kind]--;
				out.add(new int[] {cx, cz, kind});
			}
		}
		return out;
	}

	/**
	 * A transect across the forests of the slice: from a column of one of them to the nearest column of another within
	 * 400 blocks along a random direction, the four forests of {@link ForestBlend#TRANSECT}-like sequence by their order.
	 */
	static void transect(PrintWriter w, ForestBlend.Sampler plain, ForestBlend.Sampler recorded, ForestBlend blend, long seed,
			double k, double range) {
		List<HabitatBiome> sequence = List.of(HabitatBiome.FRESH_PINE_FOREST, HabitatBiome.MIXED_PINE_FOREST, HabitatBiome.MIXED_FOREST,
				HabitatBiome.OAK_HORNBEAM_FOREST);
		SplittableRandom r = new SplittableRandom(seed ^ 0x7A45_EC75L);
		for (int tries = 0; tries < 20_000; tries++) {
			double x0 = Math.floor(r.nextDouble(-range, range)) + 0.5;
			double z0 = Math.floor(r.nextDouble(-range, range)) + 0.5;
			int a = sequence.indexOf(Habitat.biome(plain.code((int) Math.floor(x0), (int) Math.floor(z0))));
			if (a < 0) {
				continue;
			}
			double angle = r.nextDouble(0, 2 * Math.PI);
			double len = 96 + 32 * r.nextInt(4);
			double x1 = Math.floor(x0 + Math.cos(angle) * len) + 0.5;
			double z1 = Math.floor(z0 + Math.sin(angle) * len) + 0.5;
			int steps = 24;
			int[] rank = new int[steps + 1];
			Set<Integer> forests = new HashSet<>();
			for (int i = 0; i <= steps; i++) {
				double t = i / (double) steps;
				int code = plain.code((int) Math.floor(x0 + (x1 - x0) * t), (int) Math.floor(z0 + (z1 - z0) * t));
				rank[i] = sequence.indexOf(Habitat.biome(code));
				if (rank[i] >= 0) {
					forests.add(rank[i]);
				}
			}
			if (forests.size() < 2) {
				continue;
			}
			// The codes of the transect's chunks are recorded with the blend's samples (the same sampler).
			TransectPalettes.Result res = TransectPalettes.of(recorded, blend, seed, k, sequence, x0, z0, x1, z1, steps, rank, 6);
			StringBuilder b = new StringBuilder("transect ").append(GoldenDump.d(x0)).append(' ').append(GoldenDump.d(z0)).append(' ')
					.append(GoldenDump.d(x1)).append(' ').append(GoldenDump.d(z1)).append(' ').append(steps).append(" 6");
			for (int v : rank) {
				b.append(' ').append(v);
			}
			w.println(b);
			w.println("tw" + doubles(res.treeWidths()) + " |" + doubles(res.groundWidths()) + " |" + doubles(res.fieldWidths()));
			w.println("ts" + doubles(res.treeShares()) + " |" + doubles(res.groundShares()));
			return;
		}
	}

	static String doubles(double[] v) {
		StringBuilder b = new StringBuilder();
		for (double d : v) {
			b.append(' ').append(GoldenDump.d(d));
		}
		return b.toString();
	}
}
