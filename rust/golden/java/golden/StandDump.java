package golden;

import com.google.gson.JsonArray;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import java.io.IOException;
import java.io.PrintWriter;
import java.io.Reader;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.EnumMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.SplittableRandom;
import java.util.TreeMap;

import pl.polishforests.worldgen.feature.plan.Ecotone;
import pl.polishforests.worldgen.feature.plan.ForestBlend;
import pl.polishforests.worldgen.feature.plan.HabitatMatch;
import pl.polishforests.worldgen.feature.plan.SpeciesRamp;
import pl.polishforests.worldgen.feature.plan.TreeStandPlan;
import pl.polishforests.worldgen.habitat.Association;
import pl.polishforests.worldgen.habitat.ForestSiteType;
import pl.polishforests.worldgen.habitat.Habitat;
import pl.polishforests.worldgen.habitat.HabitatBiome;
import pl.polishforests.worldgen.habitat.HabitatClassifier;
import pl.polishforests.worldgen.habitat.Soil;
import pl.polishforests.worldgen.habitat.Species;
import pl.polishforests.worldgen.habitat.Zone;
import pl.polishforests.worldgen.landscape.ColumnSample;
import pl.polishforests.worldgen.landscape.LandscapeModel;
import pl.polishforests.worldgen.landscape.LandscapeScale;
import pl.polishforests.worldgen.landscape.Noise;
import pl.polishforests.worldgen.tree.CrownTerritories;
import pl.polishforests.worldgen.tree.CrownTerritory;
import pl.polishforests.worldgen.tree.ForestStandMap;
import pl.polishforests.worldgen.tree.StandComposition;

/**
 * The "stand" section of {@link GoldenDump}: the tree stand plans ({@link TreeStandPlan#of}) of forest chunks, with the
 * inputs {@code TreeStandFeature} gives the planner, assembled here without Minecraft:
 *
 * <ul>
 * <li>the codes: the classifier on the landscape model's samples of the chunk and its 8 neighbors (as
 * {@code PolandChunkGenerator.computeHabitats}), the tree layer's ecotone codes of their region with the world's
 * {@link ForestBlend} ({@code ChunkEcotones.trees()}). The Rust test reads these codes (no landscape model there yet);</li>
 * <li>O and P of the chunk center as floats, the range ramp ({@link SpeciesRamp#factors}) and the larch part
 * ({@link SpeciesRamp#larch}), as {@code TreeStandFeature};</li>
 * <li>water depth and the elevation of the top block: in the game they come from the surface plan (Minecraft-bound), here
 * from the column sample (water level above the surface, the surface in meters), which only changes the inputs, not the
 * planner;</li>
 * <li>the stand map of a "Poland" world ({@code PolandChunkGenerator.standMap}): the profiles from a second
 * {@link ForestBlend} whose sampler calls are recorded, the present-day flag of the mode, the Tatra park, whose calls are
 * recorded as well, so the Rust test replays both pure functions of the landscape model.</li>
 * </ul>
 *
 * <p>The palette is read from the generated {@code tree_stand.json} with Gson and resolved as {@code TreeStandFeature}
 * resolves the configured feature (tree indices by placed feature in the order of first use).
 */
final class StandDump {
	private StandDump() {
	}

	/** Salts of the noises of the tree stand ({@code TreeStandFeature}). */
	static final String RAMP_SALT = "feature.tree_stand.range_ramp";
	static final String GAP_SALT = "feature.tree_stand.gaps";

	/** The resolved palette of the configured feature and its tree list. */
	static final class Palette {
		final TreeStandPlan.Palette plan;
		final List<String> trees = new ArrayList<>();
		final List<Species> species = new ArrayList<>();

		private Palette(JsonArray rules) {
			List<TreeStandPlan.Rule> out = new ArrayList<>();
			for (JsonElement e : rules) {
				JsonObject r = e.getAsJsonObject();
				HabitatMatch match = match(r);
				float perChunk = r.get("trees_per_chunk").getAsFloat();
				TreeStandPlan.Rule rule = rule(match, perChunk, array(r, "trees"));
				if (r.has("stand")) {
					JsonObject s = r.getAsJsonObject("stand");
					// As TreeStandFeature: the arguments in this order (the tree indices are given in the order of first use).
					JsonArray managed = array(s, "managed_canopy");
					rule = rule.withLayers(new TreeStandPlan.Layers(
							managed.isEmpty() ? null : rule(match, perChunk, managed),
							rule(match, perChunk, array(s, "subcanopy")), rule(match, perChunk, array(s, "regeneration")),
							rule(match, perChunk, array(s, "gap_regeneration")), chances(array(s, "managed_chance")),
							chances(array(s, "natural_chance")), s.get("gap_chance").getAsFloat(),
							s.has("subcanopy_chance") ? s.get("subcanopy_chance").getAsFloat() : 1.0F));
					TreeStandPlan.Rule[] compositions = null;
					for (JsonElement c : array(s, "compositions")) {
						JsonObject o = c.getAsJsonObject();
						if (compositions == null) {
							compositions = new TreeStandPlan.Rule[StandComposition.values().length];
						}
						compositions[StandComposition.byId(o.get("type").getAsString()).ordinal()] =
								rule(match, perChunk, array(o, "canopy"));
					}
					TreeStandPlan.Admixture admixture = null;
					if (s.has("admixture")) {
						JsonObject a = s.getAsJsonObject("admixture");
						admixture = new TreeStandPlan.Admixture(rule(match, perChunk, array(a, "trees")),
								a.get("managed_share").getAsFloat(), a.has("natural_share") ? a.get("natural_share").getAsFloat() : 0.0F,
								a.has("range") && a.get("range").getAsString().equals("larch"));
					}
					if (compositions != null || admixture != null) {
						rule = rule.withLayers(rule.layers().with(compositions, admixture));
					}
				}
				out.add(rule);
			}
			plan = new TreeStandPlan.Palette(out);
		}

		static Palette load(Path file) throws IOException {
			try (Reader r = Files.newBufferedReader(file, StandardCharsets.UTF_8)) {
				return new Palette(JsonParser.parseReader(r).getAsJsonObject().getAsJsonArray("rules"));
			}
		}

		private static JsonArray array(JsonObject o, String key) {
			return o.has(key) ? o.getAsJsonArray(key) : new JsonArray();
		}

		private static double[] chances(JsonArray a) {
			// TreeStandFeature.chances: the floats of the codec widened to doubles.
			return new double[] {a.get(0).getAsFloat(), a.get(1).getAsFloat(), a.get(2).getAsFloat()};
		}

		private static HabitatMatch match(JsonObject r) {
			List<HabitatBiome> biomes = new ArrayList<>();
			for (JsonElement e : array(r, "biomes")) {
				biomes.add(java.util.Objects.requireNonNull(HabitatBiome.byId(e.getAsString())));
			}
			return HabitatMatch.of(biomes, names(array(r, "zones"), Zone.values()),
					names(array(r, "site_types"), ForestSiteType.values()), names(array(r, "associations"), Association.values()),
					names(array(r, "soils"), Soil.values()));
		}

		private static <E extends Enum<E>> List<E> names(JsonArray a, E[] values) {
			List<E> out = new ArrayList<>();
			for (JsonElement e : a) {
				String id = e.getAsString();
				E found = null;
				for (E v : values) {
					if (v.name().toLowerCase(Locale.ROOT).equals(id)) {
						found = v;
					}
				}
				out.add(java.util.Objects.requireNonNull(found, id));
			}
			return out;
		}

		private TreeStandPlan.Rule rule(HabitatMatch match, float perChunk, JsonArray entries) {
			int n = entries.size();
			int[] index = new int[n];
			int[] weights = new int[n];
			int[] flags = new int[n];
			int[] alternatives = new int[n];
			int[] alternativeFlags = new int[n];
			int[] depth = new int[n];
			for (int i = 0; i < n; i++) {
				JsonObject e = entries.get(i).getAsJsonObject();
				Species s = species(e.get("species").getAsString());
				index[i] = index(e.get("tree").getAsString(), s);
				weights[i] = e.get("weight").getAsInt();
				boolean ramp = !e.has("range_ramp") || e.get("range_ramp").getAsBoolean();
				flags[i] = ramp ? s.flag() : 0;
				alternatives[i] = -1;
				if (e.has("alternative")) {
					JsonObject a = e.getAsJsonObject("alternative");
					Species as = species(a.get("species").getAsString());
					alternatives[i] = index(a.get("tree").getAsString(), as);
					alternativeFlags[i] = as.flag();
				}
				depth[i] = e.has("max_water_depth") ? e.get("max_water_depth").getAsInt() : 0;
			}
			return new TreeStandPlan.Rule(match, perChunk, index, weights, flags, alternatives, alternativeFlags, depth);
		}

		private int index(String id, Species s) {
			int t = trees.indexOf(id);
			if (t < 0) {
				trees.add(id);
				species.add(s);
				t = trees.size() - 1;
			}
			return t;
		}

		private static Species species(String id) {
			for (Species s : Species.values()) {
				if (s.id().equals(id)) {
					return s;
				}
			}
			throw new IllegalArgumentException(id);
		}
	}

	/** Forests to find chunks in, with the number of chunks of each (the slice forests with layered stands first). */
	static Map<HabitatBiome, Integer> quotas() {
		Map<HabitatBiome, Integer> q = new EnumMap<>(HabitatBiome.class);
		q.put(HabitatBiome.OAK_HORNBEAM_FOREST, 4);
		q.put(HabitatBiome.FRESH_PINE_FOREST, 4);
		q.put(HabitatBiome.MIXED_PINE_FOREST, 2);
		q.put(HabitatBiome.MIXED_FOREST, 2);
		q.put(HabitatBiome.LOWLAND_BEECH_FOREST, 1);
		q.put(HabitatBiome.ALDER_CARR, 1);
		q.put(HabitatBiome.ASH_ALDER_FOREST, 1);
		q.put(HabitatBiome.WILLOW_POPLAR_FOREST, 1);
		q.put(HabitatBiome.ELM_ASH_FOREST, 1);
		q.put(HabitatBiome.MOIST_PINE_FOREST, 1);
		q.put(HabitatBiome.DRY_PINE_FOREST, 1);
		q.put(HabitatBiome.BOG_WOODLAND, 1);
		q.put(HabitatBiome.UPLAND_FIR_FOREST, 1);
		q.put(HabitatBiome.MONTANE_BEECH_FOREST, 2);
		q.put(HabitatBiome.MONTANE_SPRUCE_FOREST, 2);
		q.put(HabitatBiome.DWARF_PINE_SCRUB, 1);
		q.put(HabitatBiome.GRAY_ALDER_FOREST, 1);
		return q;
	}

	/** Slice forests whose chunks are also looked for with a natural stand at the chunk center. */
	static boolean slice(HabitatBiome b) {
		return b == HabitatBiome.OAK_HORNBEAM_FOREST || b == HabitatBiome.FRESH_PINE_FOREST || b == HabitatBiome.MIXED_PINE_FOREST
				|| b == HabitatBiome.MIXED_FOREST;
	}

	static void dump(Path out, Palette palette, LandscapeScale scale, long seed, String tag, double range, boolean presentDay)
			throws IOException {
		LandscapeModel model = new LandscapeModel(seed, scale, 1.0, true);
		HabitatClassifier classifier = new HabitatClassifier(seed, model,
				presentDay ? HabitatClassifier.Mode.PRESENT_DAY : HabitatClassifier.Mode.NATURAL);
		double k = scale.local();
		double managedShare = 0.85;
		ForestBlend.Sampler sampler = (x, z) -> classifier.classify(model.sample(x, z), x, z);
		// The blend of the ecotone codes (not recorded; the Rust test reads the codes).
		ForestBlend blend = new ForestBlend(seed, k, sampler);
		// The blend of the stand map's profiles and of the field check, its sampler recorded for the Rust test.
		TreeMap<Long, Integer> samples = new TreeMap<>();
		ForestBlend standBlend = new ForestBlend(seed, k, (x, z) -> {
			int c = sampler.code(x, z);
			samples.put((long) x << 32 | z & 0xFFFF_FFFFL, c);
			return c;
		});
		TreeMap<String, Boolean> park = new TreeMap<>();
		ForestStandMap stands = new ForestStandMap(seed, k, managedShare, standBlend.standProfiles()).withPresentDay(presentDay);
		if (model.hasTatra()) {
			stands.withPark((x, z) -> {
				boolean in = model.tatraPark(x, z);
				park.put(GoldenDump.d(x) + " " + GoldenDump.d(z), in);
				return in;
			});
		}
		CrownTerritories crowns = new CrownTerritories(seed, stands);
		CrownTerritories.Session session = crowns.session();
		Noise root = new Noise(seed);
		Noise rampNoise = root.derive(RAMP_SALT);
		Noise gaps = root.derive(GAP_SALT);
		TreeStandPlan.Candidates candidates = new TreeStandPlan.Candidates(seed);

		List<int[]> chunks = chunks(model, classifier, stands, seed, range);
		try (PrintWriter w = GoldenDump.writer(out.resolve("stand_" + tag + ".txt"))) {
			w.println("# GoldenDump stand " + tag);
			w.println("# world seed k managedShare presentDay tatra | tree index id species | per chunk: chunk cx cz biome O P"
					+ " part, ramp(4 floats), codes(256), depth(256), meters(256, only with part > 0), plan n packed..., map"
					+ " age natural gap composition per column (256), gapdepth(256), admix(256), site x z layer age natural radius"
					+ " gap weight edgeWeight (kept candidates of the chunk), sure (0/1 per kept candidate of the 48x48 window,"
					+ " plain then with Highest), terr x z layer radius reach edge rows(33), blend x z shares(19) | sample x z"
					+ " code | park x z in");
			w.println("world " + seed + " " + GoldenDump.d(k) + " " + GoldenDump.d(managedShare) + " " + (presentDay ? 1 : 0) + " "
					+ (model.hasTatra() ? 1 : 0));
			for (int t = 0; t < palette.trees.size(); t++) {
				w.println("tree " + t + " " + palette.trees.get(t) + " " + palette.species.get(t).ordinal());
			}
			int planned = 0;
			int chunkIndex = 0;
			for (int[] c : chunks) {
				planned += chunk(w, c[0], c[1], model, classifier, blend, standBlend, stands, crowns, session, candidates, rampNoise,
						gaps, palette, seed, k, chunkIndex++ < 3);
			}
			for (Map.Entry<Long, Integer> e : samples.entrySet()) {
				w.println("sample " + (int) (e.getKey() >> 32) + " " + (int) (long) e.getKey() + " " + e.getValue());
			}
			for (Map.Entry<String, Boolean> e : park.entrySet()) {
				w.println("park " + e.getKey() + " " + (e.getValue() ? 1 : 0));
			}
			System.out.println("stand " + tag + ": " + chunks.size() + " chunks, " + planned + " trees, " + samples.size()
					+ " samples, " + park.size() + " park points");
		}
	}

	/** Chunks with forests of {@link #quotas}: random chunk centers over ±range, then near the first Tatra massif. */
	static List<int[]> chunks(LandscapeModel model, HabitatClassifier classifier, ForestStandMap stands, long seed, double range) {
		Map<HabitatBiome, Integer> left = quotas();
		int natural = 3;
		int any = 2;
		SplittableRandom r = new SplittableRandom(seed ^ 0x57A2_D0C5L);
		List<int[]> out = new ArrayList<>();
		java.util.Set<Long> taken = new java.util.HashSet<>();
		List<LandscapeModel.Tatra> tatras = model.tatras(-model.tatraSpacing(), -model.tatraSpacing(), model.tatraSpacing(),
				model.tatraSpacing());
		for (int tries = 0; tries < 40_000; tries++) {
			double x;
			double z;
			if (tries < 30_000 || tatras.isEmpty()) {
				x = r.nextDouble(-range, range);
				z = r.nextDouble(-range, range);
			} else {
				LandscapeModel.Tatra t = tatras.getFirst();
				double along = r.nextDouble(-1.5, 1.5) * t.halfLength();
				double across = r.nextDouble(-1.2, 1.2) * t.reach();
				x = t.x() + along * t.cos() - across * t.sin();
				z = t.z() + along * t.sin() + across * t.cos();
			}
			int cx = Math.floorDiv((int) Math.floor(x), 16);
			int cz = Math.floorDiv((int) Math.floor(z), 16);
			if (!taken.add((long) cx << 32 | cz & 0xFFFF_FFFFL)) {
				continue;
			}
			int mx = cx * 16 + 8;
			int mz = cz * 16 + 8;
			int code = classifier.classify(model.sample(mx, mz), mx, mz);
			HabitatBiome b = Habitat.biome(code);
			Integer q = left.get(b);
			boolean take = false;
			if (natural > 0 && slice(b) && stands.natural(mx, mz)) {
				natural--;
				take = true;
			} else if (q != null && q > 0) {
				left.put(b, q - 1);
				take = true;
			} else if (any > 0 && tries % 7 == 3) {
				any--;
				take = true;
			}
			if (take) {
				out.add(new int[] {cx, cz});
			}
		}
		return out;
	}

	static int[] codes(LandscapeModel model, HabitatClassifier classifier, int cx, int cz) {
		int[] codes = new int[256];
		for (int i = 0; i < 256; i++) {
			int x = cx * 16 + (i >> 4);
			int z = cz * 16 + (i & 15);
			codes[i] = classifier.classify(model.sample(x, z), x, z);
		}
		return codes;
	}

	static int chunk(PrintWriter w, int cx, int cz, LandscapeModel model, HabitatClassifier classifier, ForestBlend blend,
			ForestBlend standBlend, ForestStandMap stands, CrownTerritories crowns, CrownTerritories.Session session,
			TreeStandPlan.Candidates candidates, Noise rampNoise, Noise gaps, Palette palette, long seed, double k,
			boolean field) {
		int minX = cx * 16;
		int minZ = cz * 16;
		int[][] around = new int[9][];
		for (int dx = -1; dx <= 1; dx++) {
			for (int dz = -1; dz <= 1; dz++) {
				around[(dx + 1) * 3 + dz + 1] = codes(model, classifier, cx + dx, cz + dz);
			}
		}
		Ecotone.Region region = Ecotone.Region.of(cx, cz, around, k).withBlend(blend);
		int[] codes = Ecotone.effective(region, Ecotone.Layer.TREES, seed, Ecotone.TREES_SALT, 1);
		int[] depth = new int[256];
		double[] meters = new double[256];
		for (int i = 0; i < 256; i++) {
			ColumnSample s = model.sample(minX + (i >> 4), minZ + (i & 15));
			depth[i] = s.hasWater() ? Math.max(1, (int) Math.ceil(s.waterLevel() - s.surface())) : 0;
			meters[i] = s.surface();
		}
		ColumnSample center = model.sample(minX + 8, minZ + 8);
		float o = (float) center.region().oceanicity();
		float p = (float) center.region().mountainInfluence();
		float[] ramp = SpeciesRamp.factors(o, p, rampNoise, minX + 8, minZ + 8, k);
		double part = SpeciesRamp.larch(p, rampNoise.at(minX + 8, minZ + 8, SpeciesRamp.WAVELENGTH * k));
		// The larch field of TreeStandFeature: here the "top" of column i is i, whose elevation is the column's meters.
		short[] top = new short[256];
		for (int i = 0; i < 256; i++) {
			top[i] = (short) i;
		}
		TreeStandPlan.Stand stand = new TreeStandPlan.Stand(ramp, gaps, k, stands, crowns)
				.withLarchRange(SpeciesRamp.larchField(part, top, y -> meters[y], minX, minZ));
		int[] plan = TreeStandPlan.of(codes, depth, palette.plan, seed, cx, cz, stand);

		w.println("chunk " + cx + " " + cz + " " + Habitat.biome(codes[8 * 16 + 8]).ordinal() + " " + o + " " + p + " "
				+ GoldenDump.d(part));
		w.println("ramp " + ramp[0] + " " + ramp[1] + " " + ramp[2] + " " + ramp[3]);
		StringBuilder b = new StringBuilder("codes");
		for (int c : codes) {
			b.append(' ').append(c);
		}
		w.println(b);
		b = new StringBuilder("depth");
		for (int d : depth) {
			b.append(' ').append(d);
		}
		w.println(b);
		if (part > 0) {
			b = new StringBuilder("meters");
			for (double m : meters) {
				b.append(' ').append(GoldenDump.d(m));
			}
			w.println(b);
		}
		b = new StringBuilder("plan ").append(plan.length);
		for (int t : plan) {
			b.append(' ').append(t);
		}
		w.println(b);
		StringBuilder map = new StringBuilder("map");
		StringBuilder gapDepth = new StringBuilder("gapdepth");
		StringBuilder admix = new StringBuilder("admix");
		for (int i = 0; i < 256; i++) {
			int x = minX + (i >> 4);
			int z = minZ + (i & 15);
			map.append(' ').append(stands.ageClass(x, z).ordinal()).append(':').append(stands.natural(x, z) ? 1 : 0).append(':')
					.append(stands.canopyGap(x, z) ? 1 : 0).append(':').append(stands.composition(x, z, codes[i]).ordinal());
			gapDepth.append(' ').append(GoldenDump.d(stands.gapDepth(x, z)));
			admix.append(' ').append(GoldenDump.d(stands.admixtureDraw(x, z)));
		}
		w.println(map);
		w.println(gapDepth);
		w.println(admix);
		List<int[]> kept = new ArrayList<>();
		candidates.forEach(minX, minZ, minX + 15, minZ + 15, (x, z) -> kept.add(new int[] {x, z}));
		for (int[] c : kept) {
			CrownTerritories.Site s = crowns.site(c[0], c[1]);
			w.println("site " + s.x() + " " + s.z() + " " + s.layer().ordinal() + " " + s.age().ordinal() + " " + (s.natural() ? 1 : 0)
					+ " " + s.radius() + " " + (s.gap() ? 1 : 0) + " " + s.weight() + " " + s.edgeWeight());
		}
		TreeStandPlan.Highest highest = palette.plan.highest(stand);
		StringBuilder plain = new StringBuilder();
		StringBuilder fast = new StringBuilder();
		candidates.forEach(minX - 16, minZ - 16, minX + 31, minZ + 31, (x, z) -> {
			plain.append(palette.plan.surelyTreeless(candidates, x, z, stand) ? '1' : '0');
			fast.append(palette.plan.surelyTreeless(candidates, x, z, stand, highest) ? '1' : '0');
		});
		w.println("sure " + plain + " " + fast);
		for (int[] c : kept) {
			CrownTerritory t = session.territory(c[0], c[1], null);
			b = new StringBuilder("terr ").append(t.x()).append(' ').append(t.z()).append(' ').append(t.layer().ordinal()).append(' ')
					.append(t.radius()).append(' ').append(t.reach()).append(' ').append(t.edge() ? 1 : 0);
			for (int dz = -CrownTerritories.MAX_REACH; dz <= CrownTerritories.MAX_REACH; dz++) {
				long row = 0;
				for (int dx = -CrownTerritories.MAX_REACH; dx <= CrownTerritories.MAX_REACH; dx++) {
					if (t.contains(t.x() + dx, t.z() + dz)) {
						row |= 1L << (dx + CrownTerritories.MAX_REACH);
					}
				}
				b.append(' ').append(row);
			}
			w.println(b);
		}
		if (field) {
			ForestBlend.Field f = standBlend.field(cx, cz);
			int[][] columns = {{0, 0}, {5, 11}, {10, 3}, {15, 15}};
			float[] s = new float[ForestBlend.SHARES];
			for (int[] c : columns) {
				f.at(minX + c[0], minZ + c[1], s);
				b = new StringBuilder("blend ").append(minX + c[0]).append(' ').append(minZ + c[1]);
				for (float v : s) {
					b.append(' ').append(v);
				}
				w.println(b);
			}
		}
		return plan.length;
	}
}
