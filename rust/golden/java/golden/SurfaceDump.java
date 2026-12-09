package golden;

import java.io.IOException;
import java.io.PrintWriter;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
import java.util.SplittableRandom;

import pl.polishforests.worldgen.chunk.LooseCover;
import pl.polishforests.worldgen.chunk.PolandDimension;
import pl.polishforests.worldgen.chunk.VerticalScale;
import pl.polishforests.worldgen.feature.plan.AnthillPlan;
import pl.polishforests.worldgen.feature.plan.ColumnPlan;
import pl.polishforests.worldgen.feature.plan.Ecotone;
import pl.polishforests.worldgen.feature.plan.HabitatMatch;
import pl.polishforests.worldgen.habitat.Habitat;
import pl.polishforests.worldgen.habitat.HabitatBiome;
import pl.polishforests.worldgen.habitat.HabitatClassifier;
import pl.polishforests.worldgen.habitat.Zone;
import pl.polishforests.worldgen.landscape.ColumnSample;
import pl.polishforests.worldgen.landscape.LandscapeModel;
import pl.polishforests.worldgen.landscape.LandscapeScale;
import pl.polishforests.worldgen.surface.ChunkSurface;
import pl.polishforests.worldgen.surface.Material;
import pl.polishforests.worldgen.surface.SoilBlend;
import pl.polishforests.worldgen.surface.SurfaceBuilder;

/**
 * The "surface" section of {@link GoldenDump}: the surface plans of chunks ({@link SurfaceBuilder#build}, the
 * Minecraft-free part of the generator's {@code fill}) by rivers, lakes, wet habitats with micro-relief, in the Tatras and
 * at random, with the soil ecotones ({@link SoilBlend#tops}); the column plans of the plant layers ({@link ColumnPlan#of})
 * on the chunks' columns with synthetic palettes; the vertical mappings; and the anthill plan ({@link AnthillPlan}) on a
 * synthetic site (the Rust test computes the same site). The Rust test samples the landscape model itself (its samples
 * are checked by the habitat section) and builds the same plans.
 */
final class SurfaceDump {
	private SurfaceDump() {
	}

	static String ints(int[] v) {
		StringBuilder b = new StringBuilder();
		for (int x : v) {
			b.append(' ').append(x);
		}
		return b.toString();
	}

	static void dump(Path out, LandscapeScale scale, long seed, String tag, double range, boolean presentDay) throws IOException {
		LandscapeModel model = new LandscapeModel(seed, scale, 1.0, true);
		HabitatClassifier classifier = new HabitatClassifier(seed, model,
				presentDay ? HabitatClassifier.Mode.PRESENT_DAY : HabitatClassifier.Mode.NATURAL);
		boolean gameplay = scale == LandscapeScale.GAMEPLAY;
		VerticalScale vertical = gameplay ? VerticalScale.GAMEPLAY : VerticalScale.REAL;
		LooseCover cover = gameplay ? LooseCover.THIN : LooseCover.REALISTIC;
		SurfaceBuilder builder = new SurfaceBuilder(seed, vertical, true, cover, false);
		int minY = vertical.minY();
		int maxY = vertical.maxY();
		double k = scale.local();
		try (PrintWriter w = GoldenDump.writer(out.resolve("surface_" + tag + ".txt"))) {
			w.println("# GoldenDump surface " + tag);
			w.println("# world seed k presentDay gameplay(vertical) thin(cover) | vert meters blocks topY metersAboveSea(y) |"
					+ " pt x z subnivalTurf thinCover soilTop(code) | per chunk: chunk cx cz kind, top, water, modeltop,"
					+ " modelwater, flags, cover, mat (per column top+2 .. top-10, rle), bounds(5), soilblend (rle, first chunks),"
					+ " rule (synthetic plant palette) ..., side, edge, placed");
			w.println("world " + seed + " " + GoldenDump.d(k) + " " + (presentDay ? 1 : 0) + " " + (gameplay ? 1 : 0) + " "
					+ (cover == LooseCover.THIN ? 1 : 0));
			SplittableRandom r = new SplittableRandom(seed ^ 0x5DF_ACE5L);
			for (int i = 0; i < 200; i++) {
				double m = i < 20 ? i * 7.5 - 20 : r.nextDouble(-200, 2_700);
				int y = r.nextInt(-64, 2_000);
				w.println("vert " + GoldenDump.d(m) + " " + GoldenDump.d(vertical.blocksForMeters(m)) + " " + vertical.topBlockY(m)
						+ " " + y + " " + GoldenDump.d(vertical.metersAboveSea(y)) + " " + GoldenDump.d(PolandDimension.metersAboveSea(y)));
			}
			for (int i = 0; i < 100; i++) {
				int x = r.nextInt(-100_000, 100_000);
				int z = r.nextInt(-100_000, 100_000);
				int code = classifier.classify(model.sample(x, z), x, z);
				w.println("pt " + x + " " + z + " " + (builder.subnivalTurf(x, z) ? 1 : 0) + " " + builder.thinCover(x, z) + " " + code
						+ " " + builder.soilTop(code, x, z).ordinal());
			}
			List<int[]> chunks = chunks(model, classifier, seed, range, k);
			int index = 0;
			for (int[] c : chunks) {
				chunk(w, model, classifier, builder, seed, k, c[0], c[1], c[2], minY, maxY, index++ < 6, r);
			}
			System.out.println("surface " + tag + ": " + chunks.size() + " chunks");
		}
		if (tag.equals("gameplay_a")) {
			anthills(out.resolve("anthill.txt"), seed, k);
		}
	}

	static int[] codes(LandscapeModel model, HabitatClassifier classifier, ColumnSample[] columns, int cx, int cz) {
		int[] codes = new int[256];
		for (int i = 0; i < 256; i++) {
			int x = cx * 16 + (i >> 4);
			int z = cz * 16 + (i & 15);
			columns[i] = model.sample(x, z);
			codes[i] = classifier.classify(columns[i], x, z);
		}
		return codes;
	}

	static void chunk(PrintWriter w, LandscapeModel model, HabitatClassifier classifier, SurfaceBuilder builder, long seed, double k,
			int cx, int cz, int kind, int minY, int maxY, boolean blend, SplittableRandom r) {
		ColumnSample[] columns = new ColumnSample[256];
		int[] codes = codes(model, classifier, columns, cx, cz);
		ChunkSurface s = builder.build(columns, codes, cx * 16, cz * 16, minY, maxY, PolandDimension.DEEP_ROCK_Y, model::sample);
		w.println("chunk " + cx + " " + cz + " " + kind);
		int[] top = new int[256];
		int[] water = new int[256];
		int[] modelTop = new int[256];
		int[] modelWater = new int[256];
		int[] flags = new int[256];
		int[] coverBlocks = new int[256];
		int[] mat = new int[256 * 13];
		for (int i = 0; i < 256; i++) {
			top[i] = s.top(i);
			water[i] = s.waterTop(i);
			modelTop[i] = s.modelTop(i);
			modelWater[i] = s.modelWater(i);
			flags[i] = s.flags(i);
			coverBlocks[i] = s.coverBlocks(i);
			for (int d = 0; d < 13; d++) {
				mat[i * 13 + d] = s.material(i, top[i] + 2 - d).ordinal();
			}
		}
		w.println("top" + ints(top));
		w.println("water" + ints(water));
		w.println("modeltop" + ints(modelTop));
		w.println("modelwater" + ints(modelWater));
		w.println("flags" + EcotoneDump.rle(flags));
		w.println("cover" + ints(coverBlocks));
		w.println("mat" + EcotoneDump.rle(mat));
		int[] bounds = s.rockBounds();
		w.println("bounds" + ints(bounds));
		int[] uniform = new int[12];
		for (int u = 0; u < 12; u++) {
			Material m = ChunkSurface.uniformRock(minY + 16 * u, bounds);
			uniform[u] = m == null ? -1 : m.ordinal();
		}
		w.println("uniform" + ints(uniform));
		if (blend) {
			int[][] around = new int[9][];
			for (int dx = -1; dx <= 1; dx++) {
				for (int dz = -1; dz <= 1; dz++) {
					around[(dx + 1) * 3 + dz + 1] = dx == 0 && dz == 0 ? codes
							: StandDump.codes(model, classifier, cx + dx, cz + dz);
				}
			}
			w.println("soilblend" + EcotoneDump.rle(SoilBlend.tops(Ecotone.Region.of(cx, cz, around, k), seed, builder, null)));
		}
		// The column plan of a synthetic plant palette on the chunk's columns.
		int[] depth = new int[256];
		int[] ground = new int[256];
		byte[] side = new byte[256];
		byte[] edge = new byte[256];
		for (int i = 0; i < 256; i++) {
			depth[i] = s.wet(i) ? s.waterTop(i) - s.top(i) : 0;
			ground[i] = ground(s.topMaterial(i)).ordinal();
			side[i] = (byte) r.nextInt(8);
			edge[i] = (byte) r.nextInt(3);
		}
		List<Integer> present = new ArrayList<>();
		Set<Integer> seen = new HashSet<>();
		for (int code : codes) {
			if (seen.add(code & 63)) {
				present.add(code & 63);
			}
		}
		List<ColumnPlan.Rule> rules = new ArrayList<>();
		int n = 3 + r.nextInt(4);
		for (int q = 0; q < n; q++) {
			long biomes = 0;
			if (r.nextInt(4) > 0) {
				biomes |= 1L << present.get(r.nextInt(present.size()));
				if (r.nextBoolean()) {
					biomes |= 1L << present.get(r.nextInt(present.size()));
				}
			}
			HabitatMatch match = new HabitatMatch(biomes, r.nextInt(5) == 0 ? 1 : 0, 0, 0, 0);
			ColumnPlan.Medium medium = ColumnPlan.Medium.values()[r.nextInt(ColumnPlan.Medium.values().length)];
			int minD = 1 + r.nextInt(2);
			int maxD = minD + r.nextInt(6);
			int grounds = r.nextInt(3) == 0 ? r.nextInt(1, 1 << 9) : 0;
			double coverage = r.nextInt(5) == 0 ? 1.0 : r.nextDouble();
			int patch = 1 + r.nextInt(6);
			int plants = 1 + r.nextInt(5);
			int[] index = new int[plants];
			int[] weights = new int[plants];
			for (int p = 0; p < plants; p++) {
				index[p] = r.nextInt(40);
				weights[p] = r.nextInt(6) == 0 ? 0 : 1 + r.nextInt(20);
			}
			int edges = r.nextInt(3) == 0 ? r.nextInt(1, 8) : 0;
			ColumnPlan.PatchShape shape = r.nextBoolean() ? ColumnPlan.PatchShape.BLOBS : ColumnPlan.PatchShape.CELLS;
			int scatteredFrom = r.nextInt(plants + 1);
			rules.add(new ColumnPlan.Rule(match, medium, minD, maxD, grounds, coverage, patch, index, weights, edges, shape, scatteredFrom));
			w.println("rule " + biomes + " " + match.zones() + " " + medium.ordinal() + " " + minD + " " + maxD + " " + grounds + " "
					+ GoldenDump.d(coverage) + " " + patch + " " + edges + " " + shape.ordinal() + " " + scatteredFrom + " |" + ints(index)
					+ " |" + ints(weights));
		}
		ColumnPlan.Columns columnsOf = new ColumnPlan.Columns(codes, depth, ground, side, edge);
		long salt = r.nextLong();
		int[] placed = ColumnPlan.of(columnsOf, new ColumnPlan.Palette(rules), seed, cx, cz, salt);
		w.println("side" + EcotoneDump.rle(side) + " | edge" + EcotoneDump.rle(edge) + " | ground" + EcotoneDump.rle(ground));
		w.println("placed " + salt + ints(placed));
	}

	/** The ground of a top block for the plants ({@code VegetationColumns.GROUNDS}). */
	static ColumnPlan.Ground ground(Material m) {
		return switch (m) {
			case GRASS_BLOCK -> ColumnPlan.Ground.GRASS;
			case DIRT, COARSE_DIRT, ROOTED_DIRT -> ColumnPlan.Ground.DIRT;
			case PODZOL -> ColumnPlan.Ground.PODZOL;
			case MUD -> ColumnPlan.Ground.MUD;
			case MOSS_BLOCK -> ColumnPlan.Ground.MOSS;
			case SAND -> ColumnPlan.Ground.SAND;
			case GRAVEL -> ColumnPlan.Ground.GRAVEL;
			case CLAY -> ColumnPlan.Ground.CLAY;
			default -> ColumnPlan.Ground.OTHER;
		};
	}

	/** Chunks by water, in wet habitats with micro-relief, in the Tatras, on the coast and at random. */
	static List<int[]> chunks(LandscapeModel model, HabitatClassifier classifier, long seed, double range, double kk) {
		int[] left = {6, 5, 3, 2, 3};
		SplittableRandom r = new SplittableRandom(seed ^ 0x50F_ACEL);
		List<int[]> out = new ArrayList<>();
		List<LandscapeModel.Tatra> tatras = model.tatras(-model.tatraSpacing(), -model.tatraSpacing(), model.tatraSpacing(),
				model.tatraSpacing());
		for (int tries = 0; tries < 60_000 && (left[0] + left[1] + left[2] + left[3] + left[4]) > 0; tries++) {
			double x;
			double z;
			if (left[2] > 0 && !tatras.isEmpty() && tries % 3 == 0) {
				LandscapeModel.Tatra t = tatras.getFirst();
				double along = r.nextDouble(-1.0, 1.0) * t.halfLength();
				double across = r.nextDouble(-0.6, 0.6) * t.reach();
				x = t.x() + along * t.cos() - across * t.sin();
				z = t.z() + along * t.sin() + across * t.cos();
			} else {
				x = r.nextDouble(-range, range);
				z = r.nextDouble(-range, range);
			}
			int cx = Math.floorDiv((int) Math.floor(x), 16);
			int cz = Math.floorDiv((int) Math.floor(z), 16);
			int mx = cx * 16 + 8;
			int mz = cz * 16 + 8;
			ColumnSample s = model.sample(mx, mz);
			int code = classifier.classify(s, mx, mz);
			HabitatBiome b = Habitat.biome(code);
			boolean wet = b == HabitatBiome.ALDER_CARR || b == HabitatBiome.RAISED_BOG || b == HabitatBiome.FEN
					|| b == HabitatBiome.BOG_WOODLAND || b == HabitatBiome.REEDBED || b == HabitatBiome.WILLOW_POPLAR_FOREST
					|| Habitat.zone(code) == Zone.WILLOW_CARR;
			int kind = -1;
			if (left[0] > 0 && (s.waters().streamOrder() > 0 && s.waters().channelDist() < 12 || s.waters().s() > -4 && s.waters().s() < 6
					&& s.waters().shoreLevel() != ColumnSample.NO_WATER)) {
				kind = 0;
			} else if (left[1] > 0 && wet) {
				kind = 1;
			} else if (left[2] > 0 && s.terrain().rock() != null) {
				kind = 2;
			} else if (left[3] > 0 && s.terrain().coastD() > -30 && s.terrain().coastD() < 60 * kk) {
				kind = 3;
			} else if (left[4] > 0 && tries % 11 == 5) {
				kind = 4;
			}
			if (kind >= 0) {
				left[kind]--;
				out.add(new int[] {cx, cz, kind});
			}
		}
		return out;
	}

	// ------------------------------------------------------------------ anthills

	/** The synthetic site of the anthill test (the Rust test has the same functions). */
	record Site(int[] codes) implements AnthillPlan.Site {
		@Override
		public int code(int x, int z) {
			int h = Math.floorMod((x >> 3) * 31 + (z >> 3) * 17 + ((x >> 5) ^ (z >> 4)), 7);
			return h < 4 ? codes[0] : h < 6 ? codes[1] : codes[2];
		}

		@Override
		public double gapDepth(int x, int z) {
			return (Math.floorMod(x * 7 + z * 13, 11) - 8) / 2.0;
		}

		@Override
		public boolean lightStand(int x, int z) {
			return ((x >> 4) + (z >> 4) & 1) == 0;
		}
	}

	static void anthills(Path file, long seed, double k) throws IOException {
		// Codes of the biomes alone (every other field at ordinal 0).
		int pine = HabitatBiome.FRESH_PINE_FOREST.ordinal();
		int mixed = HabitatBiome.MIXED_FOREST.ordinal();
		int meadow = HabitatBiome.HAY_MEADOW.ordinal();
		Site site = new Site(new int[] {pine, mixed, meadow});
		try (PrintWriter w = GoldenDump.writer(file)) {
			w.println("# GoldenDump anthill: codes pine mixed meadow | cand i j x z size priority light layers... | spaced i j 0/1"
					+ " | sited i j x z | tries i j (x z)... | why i j reason | near ox oz radius (x z)...");
			w.println("codes " + pine + " " + mixed + " " + meadow + " " + GoldenDump.d(k));
			for (int i = -12; i <= 12; i++) {
				for (int j = -12; j <= 12; j++) {
					AnthillPlan.Anthill a = AnthillPlan.candidate(seed, i, j);
					if (a == null) {
						continue;
					}
					StringBuilder b = new StringBuilder("cand ").append(i).append(' ').append(j).append(' ').append(a.x()).append(' ')
							.append(a.z()).append(' ').append(a.size().ordinal()).append(' ').append(GoldenDump.d(a.priority())).append(' ')
							.append(a.light() ? 1 : 0);
					for (int l = 0; l < a.width() * a.width(); l++) {
						b.append(' ').append(a.layers(l / a.width(), l % a.width()));
					}
					w.println(b);
					AnthillPlan.Anthill s = AnthillPlan.spaced(seed, i, j);
					w.println("spaced " + i + " " + j + " " + (s != null ? 1 : 0));
					AnthillPlan.Anthill p = AnthillPlan.sited(seed, i, j, site, k);
					w.println("sited " + i + " " + j + " " + (p == null ? "-" : p.x() + " " + p.z()));
					if (s != null) {
						StringBuilder t = new StringBuilder("tries ").append(i).append(' ').append(j);
						for (AnthillPlan.Anthill q : AnthillPlan.sitedTries(seed, i, j, s, site, k)) {
							t.append(' ').append(q.x()).append(' ').append(q.z());
						}
						w.println(t);
						AnthillPlan.Reason why = AnthillPlan.whyNot(seed, i, j, s, site, k);
						w.println("why " + i + " " + j + " " + (why == null ? -1 : why.ordinal()));
					}
				}
			}
			double[][] origins = {{0, 0}, {123.5, -77.25}, {-300, 210}, {41, 41}};
			for (double[] o : origins) {
				List<AnthillPlan.Anthill> near = AnthillPlan.nearest(seed, site, k, o[0], o[1], 200, 3, () -> false);
				StringBuilder b = new StringBuilder("near ").append(GoldenDump.d(o[0])).append(' ').append(GoldenDump.d(o[1])).append(" 200");
				for (AnthillPlan.Anthill a : near) {
					b.append(' ').append(a.x()).append(' ').append(a.z());
				}
				w.println(b);
			}
		}
	}
}
