package pl.polishforests.worldgen.surface;

import pl.polishforests.worldgen.chunk.LooseCover;
import pl.polishforests.worldgen.chunk.VerticalScale;
import pl.polishforests.worldgen.habitat.Habitat;
import pl.polishforests.worldgen.habitat.HabitatBiome;
import pl.polishforests.worldgen.habitat.Soil;
import pl.polishforests.worldgen.habitat.Zone;
import pl.polishforests.worldgen.landscape.ColumnSample;
import pl.polishforests.worldgen.landscape.LandscapeModel;
import pl.polishforests.worldgen.landscape.Noise;
import pl.polishforests.worldgen.landscape.Substrate;
import pl.polishforests.worldgen.landscape.WaterKind;

/**
 * Builds the surface plan of a chunk ({@link ChunkSurface}, docs/03-m2-biomy.md §7) from the 256 column samples and
 * habitat codes that {@code fill()} already has: soil profile once per column ({@link SoilBlocks}), the bank shelf and
 * the shore belt of the bed ({@link BankShelf}), the micro-relief ({@link Microrelief}) and the loose cover above the
 * rock. Pure Java and deterministic: a pure function of the world seed, the settings and the samples; the only samples it
 * takes itself are columns outside the chunk within the shelf's reach of the border, read from a cache shared by the
 * chunks of the seed ({@link ColumnCache}: each plan publishes its border columns, and the generator reuses the samples
 * that a neighbor's plan took, so each column is sampled about once).
 *
 * <p><b>Cover in blocks (§7.1).</b> The cover of loose deposits is {@code coverDepth} meters thick. Before S6 the generator
 * compared it with the depth in blocks, so in the gameplay scale (about 0.4 block per meter in the lowland) the cover was
 * 2.5–4 times too thick. With {@code coverInBlocks} the rock starts at {@code vertical.topBlockY(surface − coverDepth)}
 * (world setting {@code cover_in_blocks}; missing in older worlds, which keep the old cover).
 *
 * <p><b>Thin cover (step K1, docs/04-pionowy-wycinek.md).</b> With {@link LooseCover#THIN} (world setting
 * {@code loose_cover}, the default of new worlds) a column whose model cover is thicker than {@value #THIN_FROM_METERS} m
 * (the lowland and the sea floor: 40–100 m; the foothills and mountains have at most 7 m and keep their cover) has a loose
 * cover of only {@value #THIN_MIN_COVER}–{@value #THIN_MAX_COVER} blocks: its soil or bed profile, under it at least
 * {@value #THIN_MIN_DEPOSIT} blocks of the deposits of its substrate ({@link ChunkSurface#deposit}: sand, clay under the
 * till, alluvium, mud and clay under peat and lake beds), then stone. The thickness follows a noise of its own (two
 * wavelengths, {@value #THIN_WAVELENGTH} and {@value #THIN_MINOR_WAVELENGTH} blocks), so the rock top has no straight
 * edges (rule Z10).
 * A column never shows rock in its side face: its rock stays below the top of its lowest neighbor (river bluffs, dune
 * flanks, cliffs and channel banks keep loose material in sight). The landscape model and {@code coverDepth} are the same
 * in both settings; only their conversion to blocks differs.
 *
 * <p><b>Diagnostic mode.</b> With {@code -D}{@value #DEBUG_PROPERTY}{@code =true} the top block of every column shows
 * its zone, or its biome when it has no zone, so narrow belts can be checked in the game at a glance; every zone and
 * every biome has its own block ({@link Material#zoneColor}, {@link Material#biomeColor}).
 */
public final class SurfaceBuilder {
	/** System property of the diagnostic mode. */
	public static final String DEBUG_PROPERTY = "polishforests.debug.habitats";
	/** Wavelengths of the soil patch noises (blocks). */
	static final double SOIL_WAVELENGTH = 7;
	static final double SOIL_MINOR_WAVELENGTH = 5;
	/** Noise for small gravel patches of the channel deposit; independent of the world seed (as before S6). */
	private static final Noise DETAIL = new Noise(0x5EED_DE7A_11L);
	/** Step TT2: the boulders of the Tatra valley floors, a new noise field with its own seed. */
	private static final Noise BOULDERS = new Noise(0x5EED_B0_1D_E25L);
	/** Step TT2: the share of the boulder noise (its top) that shows a boulder on a valley floor, and its wavelength. */
	static final double BOULDER_FROM = 0.72;
	static final double BOULDER_WAVELENGTH = 2.5;
	/**
	 * Step C1 (CP-D.9): the turf clumps of the subnival belt. A column is turf where the clump noise (wavelength
	 * {@value #TURF_WAVELENGTH} blocks: clumps of one to a few blocks) lies below the local share, which a second noise
	 * (wavelength {@value #TURF_GROUP_WAVELENGTH}) moves between {@value #TURF_SHARE_MIN} and {@value #TURF_SHARE_MAX}, so
	 * the clumps gather in groups and leave stretches of bare scree (the mean share is their mean, about 18%).
	 */
	static final double TURF_WAVELENGTH = 3;
	static final double TURF_GROUP_WAVELENGTH = 29;
	static final double TURF_SHARE_MIN = 0.02;
	static final double TURF_SHARE_MAX = 0.34;
	/** Step C1: the salt of the turf clump noise (a new field; the old salts stay). */
	public static final String TURF_SALT = "surface.subnival_turf";
	private static final WaterKind[] KINDS = WaterKind.values();
	/** Least loose cover of a dry column in blocks: its soil top block. */
	static final int MIN_SOIL = 1;
	/** Thin cover (step K1): the model cover above which a column gets it (meters; lowland 40–100, foothills ≤ 7). */
	static final double THIN_FROM_METERS = 20;
	/** Thin cover: the range of the loose cover, soil or bed profile included (blocks). */
	static final int THIN_MIN_COVER = 4;
	static final int THIN_MAX_COVER = 10;
	/** Thin cover: least deposits under the soil or bed profile (blocks). */
	static final int THIN_MIN_DEPOSIT = 2;
	/** Thin cover: wavelengths of the thickness noise (blocks). */
	static final double THIN_WAVELENGTH = 47;
	static final double THIN_MINOR_WAVELENGTH = 13;
	/** Thin cover: distance from water (blocks, by the column's fields) within which the side faces look across chunks. */
	static final double THIN_WATER_REACH = 4;
	/** Thin cover: weight of the minor wavelength in the thickness. */
	private static final double THIN_MINOR_WEIGHT = 0.3;

	/** Number of neighbor columns outside the chunk sampled from the model for the shelf (diagnostics). */
	public static final java.util.concurrent.atomic.LongAdder OUTSIDE_SAMPLES = ColumnCache.MISSES;
	/** Number of neighbor columns outside the chunk read from the shared cache instead (diagnostics). */
	public static final java.util.concurrent.atomic.LongAdder OUTSIDE_HITS = ColumnCache.HITS;
	/** Number of columns whose sample the generator took from the cache instead of sampling them again (diagnostics). */
	public static final java.util.concurrent.atomic.LongAdder REUSED_SAMPLES = ColumnCache.REUSED;

	/** Samples a column of the landscape model (for neighbors outside the chunk). */
	@FunctionalInterface
	public interface Sampler {
		ColumnSample sample(int x, int z);
	}

	private final VerticalScale vertical;
	/** Summaries of the columns near chunk borders, shared by the chunks of the world seed (review of S6, round 1). */
	private final ColumnCache cache = new ColumnCache(1 << 18);
	private final boolean coverInBlocks;
	private final boolean thinCover;
	private final boolean debug;
	private final Noise soil;
	private final Noise micro;
	private final Noise thin;
	private final Noise turf;

	/** A builder with the realistic loose cover ({@link LooseCover#REALISTIC}, the cover of worlds from before K1). */
	public SurfaceBuilder(long seed, VerticalScale vertical, boolean coverInBlocks, boolean debug) {
		this(seed, vertical, coverInBlocks, LooseCover.REALISTIC, debug);
	}

	/**
	 * @param seed          world seed
	 * @param coverInBlocks the loose cover in blocks ({@code cover_in_blocks}); false: the pre-S6 cover
	 * @param looseCover    thickness of the lowland cover ({@code loose_cover}, step K1)
	 * @param debug         diagnostic mode (zones and biomes painted on the top)
	 */
	public SurfaceBuilder(long seed, VerticalScale vertical, boolean coverInBlocks, LooseCover looseCover, boolean debug) {
		this.vertical = vertical;
		this.coverInBlocks = coverInBlocks;
		this.thinCover = looseCover == LooseCover.THIN;
		this.debug = debug;
		Noise root = new Noise(seed);
		this.soil = root.derive("surface.soil");
		this.micro = root.derive("surface.microrelief");
		this.thin = root.derive("surface.thin_cover");
		this.turf = root.derive(TURF_SALT);
	}

	/**
	 * Step C1 (CP-D.9): whether the column (x, z) lies in a turf clump of the subnival belt (read only on the subnival rocks,
	 * {@link SoilBlocks#subnival}); a pure function of the world seed and the column.
	 */
	public boolean subnivalTurf(int x, int z) {
		double share = TURF_SHARE_MIN + (TURF_SHARE_MAX - TURF_SHARE_MIN)
				* LandscapeModel.noiseQuantile(turf.at(x + 3_571.0, z - 2_203.0, TURF_GROUP_WAVELENGTH));
		return LandscapeModel.noiseQuantile(turf.at(x, z, TURF_WAVELENGTH)) < share;
	}

	/** Step C1: the turf clump of a column of the code, read only on the subnival rocks (false elsewhere, no noise). */
	private boolean turf(int code, int x, int z) {
		return Habitat.biome(code) == HabitatBiome.SUBNIVAL_ROCKS && subnivalTurf(x, z);
	}

	/** Loose cover of this builder ({@code loose_cover}). */
	public LooseCover looseCover() {
		return thinCover ? LooseCover.THIN : LooseCover.REALISTIC;
	}

	/**
	 * Thin cover (step K1): the loose cover in blocks at world (x, z), soil or bed profile included, from
	 * {@value #THIN_MIN_COVER} to {@value #THIN_MAX_COVER}, smooth along the ground (one block of change at a time).
	 */
	public int thinCover(int x, int z) {
		double q = (1 - THIN_MINOR_WEIGHT) * LandscapeModel.noiseQuantile(thin.at(x, z, THIN_WAVELENGTH))
				+ THIN_MINOR_WEIGHT * LandscapeModel.noiseQuantile(thin.at(x - 2_741.0, z + 1_399.0, THIN_MINOR_WAVELENGTH));
		return Math.min(THIN_MAX_COVER, THIN_MIN_COVER + (int) Math.floor(q * (THIN_MAX_COVER - THIN_MIN_COVER + 1)));
	}

	/** Whether the diagnostic mode is on in this process. */
	public static boolean debugFromSystem() {
		return Boolean.getBoolean(DEBUG_PROPERTY);
	}

	/** Whether this builder paints zones and biomes on the top (diagnostic mode). */
	public boolean debug() {
		return debug;
	}

	/**
	 * Top block of the soil profile of a dry column at world (x, z) for the habitat code {@code code}, with the same patch
	 * noises as {@link #build} (without the micro-relief; beaches as not stony): the soil ecotones ({@link SoilBlend})
	 * compare the top of a column's own code with the top of the code it takes across a border.
	 */
	public Material soilTop(int code, int x, int z) {
		double q1 = LandscapeModel.noiseQuantile(soil.at(x, z, SOIL_WAVELENGTH));
		double q2 = LandscapeModel.noiseQuantile(soil.at(x + 1_013.0, z - 517.0, SOIL_MINOR_WAVELENGTH));
		return soilTop(code, q1, q2, turf(code, x, z));
	}

	/**
	 * Step W1S: the soil profile ({@link SoilBlocks}) of a dry column at world (x, z) for the habitat code {@code code}, with
	 * the same patch noises as {@link #soilTop(int, int, int)}, whose block is the profile's top.
	 */
	public int soilProfile(int code, int x, int z) {
		double q1 = LandscapeModel.noiseQuantile(soil.at(x, z, SOIL_WAVELENGTH));
		double q2 = LandscapeModel.noiseQuantile(soil.at(x + 1_013.0, z - 517.0, SOIL_MINOR_WAVELENGTH));
		return SoilBlocks.dry(Habitat.soil(code), Habitat.zone(code), Habitat.biome(code), q1, q2, turf(code, x, z), 1);
	}

	/**
	 * The tops of the soil profiles of two codes at world (x, z) ({@link #soilTop(int, int, int)} with the patch noises
	 * evaluated once), packed as {@code own << 8 | other} ({@link Material} ordinals), or -1 when they are the same block.
	 */
	public int soilTops(int own, int other, int x, int z) {
		double q1 = LandscapeModel.noiseQuantile(soil.at(x, z, SOIL_WAVELENGTH));
		double q2 = LandscapeModel.noiseQuantile(soil.at(x + 1_013.0, z - 517.0, SOIL_MINOR_WAVELENGTH));
		Material a = soilTop(own, q1, q2, turf(own, x, z));
		Material b = soilTop(other, q1, q2, turf(other, x, z));
		return a == b ? -1 : a.ordinal() << 8 | b.ordinal();
	}

	private static Material soilTop(int code, double q1, double q2, boolean turf) {
		return SoilBlocks.top(SoilBlocks.dry(Habitat.soil(code), Habitat.zone(code), Habitat.biome(code), q1, q2, turf, 1));
	}

	public VerticalScale vertical() {
		return vertical;
	}

	/** Y of the top ground block for a sample (the model top). */
	public int topY(ColumnSample s, int minY, int maxY) {
		return Math.clamp(vertical.topBlockY(s.surface()), minY + 1, maxY);
	}

	/** Y of the top water block for a sample, or {@link ChunkSurface#NO_WATER}. */
	public int waterTopY(ColumnSample s, int maxY) {
		return s.hasWater() ? Math.min(vertical.topBlockY(s.waterLevel()), maxY) : ChunkSurface.NO_WATER;
	}

	/**
	 * Packed summary of a column for the plans of its neighbors: model top and water top (blocks, +64), water kind and
	 * whether its own fields put water near ({@link BankShelf#waterMayBeNear}).
	 */
	public int summary(ColumnSample s, int minY, int maxY) {
		int top = topY(s, minY, maxY);
		int water = waterTopY(s, maxY);
		int w = water > top ? water + Y_OFFSET : NO_WATER_CODE;
		return (top + Y_OFFSET) | w << 12 | s.waterKind().ordinal() << 24 | (BankShelf.waterMayBeNear(s) ? 1 << 27 : 0);
	}

	private static final int Y_OFFSET = 64;
	private static final int NO_WATER_CODE = 0xFFF;

	public static int summaryTop(int summary) {
		return (summary & 0xFFF) - Y_OFFSET;
	}

	public static int summaryWater(int summary) {
		int w = summary >>> 12 & 0xFFF;
		return w == NO_WATER_CODE ? ChunkSurface.NO_WATER : w - Y_OFFSET;
	}

	static WaterKind summaryKind(int summary) {
		return KINDS[summary >>> 24 & 7];
	}

	public static boolean summaryNear(int summary) {
		return (summary & 1 << 27) != 0;
	}

	/**
	 * Summary of world column (x, z) ({@link #summary}) from the cache shared by the chunks of the seed, or sampled with
	 * {@code outside} and stored (step J1: the model tops and water of the caves, which look beyond the chunk). A pure
	 * function of the column, whichever chunk asks first.
	 */
	public int cachedSummary(int x, int z, Sampler outside, int minY, int maxY) {
		return cache.summary(x, z, this, outside, minY, maxY);
	}

	/**
	 * Sample of a column that the plan of a neighboring chunk already took from the model (and kept), or null; the
	 * generator uses it instead of sampling the column again.
	 */
	public ColumnSample reuse(int x, int z) {
		return cache.takeSample(x, z);
	}

	/**
	 * Surface plan of a chunk.
	 *
	 * @param columns   samples of the 256 columns, index {@code x * 16 + z}
	 * @param codes     habitat codes of the columns
	 * @param deepRockY Y below which the rock is deepslate (plus 0–7 by the column)
	 * @param outside   sampler for neighbors outside the chunk
	 */
	public ChunkSurface build(ColumnSample[] columns, int[] codes, int minX, int minZ, int minY, int maxY, int deepRockY,
			Sampler outside) {
		ChunkSurface out = new ChunkSurface();
		Work w = new Work(this, columns, codes, minX, minZ, minY, maxY, outside);
		for (int i = 0; i < 256; i++) {
			ColumnSample s = columns[i];
			int wx = minX + (i >> 4);
			int wz = minZ + (i & 15);
			int top = w.modelTop[i];
			out.top[i] = top;
			out.modelTop[i] = top;
			out.modelWater[i] = w.modelWater[i];
			out.waterTop[i] = w.modelWater[i];
			out.rockTop[i] = coverInBlocks ? Math.min(top, vertical.topBlockY(s.surface() - s.coverDepth()))
					: top - (int) Math.ceil(s.coverDepth());
			out.bedrockTop[i] = minY + (int) (Noise.mix(wx * 341873128712L + wz * 132897987541L) >>> 62);
			out.deepRockY[i] = deepRockY + ((wx * 31 + wz * 17) & 7);
			out.substrate[i] = (byte) s.substrate().ordinal();
			out.rock[i] = Material.tatraRock(s.terrain().rock());
			out.bandOffset[i] = (wx >> 5) - (wz >> 6);
			out.gravelPatch[i] = s.substrate() == Substrate.RIVERBED && DETAIL.at(wx, wz, 7) > 0.15;
		}
		BankShelf.apply(w, out);
		Microrelief.apply(w, out, micro, minX, minZ, maxY);
		for (int i = 0; i < 256; i++) {
			// Every column always has its soil or bed top, also where the model has no loose cover (thin regolith on the
			// ridges of the Beskids, mountain stream beds in the gameplay scale): before S6 such a dry column had bare
			// stone, so trees could not grow there, and with the cover in blocks (S6) a stream bed could be stone.
			out.rockTop[i] = Math.min(out.rockTop[i], out.top[i] - MIN_SOIL);
		}
		for (int i = 0; i < 256; i++) {
			ColumnSample s = columns[i];
			int code = codes[i];
			int wx = minX + (i >> 4);
			int wz = minZ + (i & 15);
			int flags = out.flags[i];
			double q2 = LandscapeModel.noiseQuantile(soil.at(wx + 1_013.0, wz - 517.0, SOIL_MINOR_WAVELENGTH));
			int profile;
			if ((flags & ChunkSurface.PUDDLE) != 0 || (flags & ChunkSurface.PUDDLE_MUD) != 0) {
				profile = SoilBlocks.bed(SoilBlocks.Bed.PUDDLE, false, q2, 1);
			} else if (w.wet(i)) {
				boolean belt = BankShelf.shoreBed(w, i);
				if (belt) {
					out.flags[i] |= ChunkSurface.SHORE_BED;
				}
				profile = SoilBlocks.bed(bed(s, code), belt, q2, s.waterLevel() - s.surface());
			} else {
				double q1 = LandscapeModel.noiseQuantile(soil.at(wx, wz, SOIL_WAVELENGTH));
				Soil soilType = Habitat.soil(code);
				profile = SoilBlocks.dry(soilType, Habitat.zone(code), Habitat.biome(code), q1, q2, turf(code, wx, wz),
						s.terrain().lowShore());
				if (soilType == Soil.BOG_PEAT || soilType == Soil.FEN_PEAT) {
					// The whole peat profile lies on the loose cover, also where the model cover is thin.
					out.rockTop[i] = Math.min(out.rockTop[i], out.top[i] - SoilBlocks.depth(profile));
				}
				if ((flags & ChunkSurface.HUMMOCK) != 0) {
					// The hummock on top, the former top block under it.
					profile = SoilBlocks.profile(Microrelief.hummock(Habitat.biome(code)), SoilBlocks.top(profile), 1,
							SoilBlocks.layer1(profile), SoilBlocks.layer1Depth(profile));
				}
			}
			if (thinCover && s.coverDepth() > THIN_FROM_METERS) {
				// Step K1: the profile, a few blocks of deposits, then the rock, but never rock in the side face.
				int cover = Math.max(thinCover(wx, wz), SoilBlocks.depth(profile) + THIN_MIN_DEPOSIT);
				int rock = Math.min(out.top[i] - cover, w.lowestNeighborTop(i, out) - 1);
				out.rockTop[i] = Math.max(out.rockTop[i], rock);
			}
			if (out.rock[i] != null && !w.wet(i) && (flags & (ChunkSurface.PUDDLE | ChunkSurface.PUDDLE_MUD)) == 0
					&& (bareRock(Habitat.zone(code), out.top[i] - w.lowestNeighborTop(i, out)) || boulder(s, wx, wz))) {
				// Step TT2: the bare Tatra rock on the walls, pinnacles and ridges (the zone) and on every face of a step
				// of BARE_DROP blocks or more (a wall too steep for soil), never on the scree and snow; and the boulders
				// of the valley floors.
				out.rockTop[i] = out.top[i];
			}
			if (debug) {
				Zone zone = Habitat.zone(code);
				Material paint = zone != Zone.NONE ? Material.zoneColor(zone.ordinal() - 1)
						: Material.biomeColor(Habitat.biome(code).ordinal());
				profile = SoilBlocks.profile(paint, SoilBlocks.layer1(profile), SoilBlocks.layer1Depth(profile),
						SoilBlocks.layer2(profile), SoilBlocks.layer2Depth(profile));
				out.rockTop[i] = Math.min(out.rockTop[i], out.top[i] - 1);
			}
			out.profile[i] = profile;
		}
		// The columns that the plans of the neighboring chunks may look up: within the ramp's reach of the border, and
		// near water also farther, within the guard's reach (BankShelf.GUARD_REACH covers the whole chunk).
		int r = BankShelf.RAMP;
		for (int i = 0; i < 256; i++) {
			int x = i >> 4;
			int z = i & 15;
			if (x < r || x > 15 - r || z < r || z > 15 - r
					|| BankShelf.waterMayBeWithin(columns[i], 2 * BankShelf.GUARD_REACH)) {
				cache.publish(minX + x, minZ + z, summary(columns[i], minY, maxY));
			}
		}
		return out;
	}

	/** Step TT2: a step to the lowest neighbor (blocks) from which a dry column on the Tatra rock shows the rock. */
	static final int BARE_DROP = 3;

	/**
	 * Step TT2: a boulder lying in the floor of a Tatra valley (U-shaped valley floor, also the moraines): spots of one to a
	 * few blocks of the rock in the turf.
	 */
	static boolean boulder(ColumnSample s, int wx, int wz) {
		ColumnSample.Terrain t = s.terrain();
		return (t.has(pl.polishforests.worldgen.landscape.Landform.U_VALLEY) && t.has(pl.polishforests.worldgen.landscape.Landform.MOUNTAIN_VALLEY)
				|| t.has(pl.polishforests.worldgen.landscape.Landform.MORAINE))
				&& BOULDERS.at(wx, wz, BOULDER_WAVELENGTH) > BOULDER_FROM;
	}

	/** Step TT2: whether a dry column on the Tatra rock shows the bare rock. */
	static boolean bareRock(Zone zone, int drop) {
		return zone == Zone.BARE_ROCK || drop >= BARE_DROP && zone != Zone.SCREE && zone != Zone.SNOW_PATCH;
	}

	/** Bed kind of a water column. */
	private static SoilBlocks.Bed bed(ColumnSample s, int code) {
		HabitatBiome biome = Habitat.biome(code);
		return switch (s.waterKind()) {
			case RIVER -> biome == HabitatBiome.STREAM ? SoilBlocks.Bed.STREAM : SoilBlocks.Bed.CHANNEL;
			case SEA -> biome == HabitatBiome.LAGOON ? SoilBlocks.Bed.LAGOON : SoilBlocks.Bed.SEA;
			// Step TT2: the bed of a Tatra tarn is stony, as a mountain stream's.
			case TARN -> SoilBlocks.Bed.STREAM;
			default -> biome == HabitatBiome.DYSTROPHIC_LAKE ? SoilBlocks.Bed.DYSTROPHIC_LAKE : SoilBlocks.Bed.LAKE;
		};
	}

	/** Working data of one build: model tops and water, and the neighbors outside the chunk sampled on demand. */
	static final class Work {
		final SurfaceBuilder builder;
		final ColumnSample[] columns;
		final int[] codes;
		final int minX;
		final int minZ;
		final int minY;
		final int maxY;
		final Sampler outside;
		final int[] modelTop = new int[256];
		final int[] modelWater = new int[256];
		final double[] microQ = new double[256];
		/**
		 * Fresh model water of the columns outside the chunk within {@link BankShelf#RAMP} of it (index
		 * {@code (x + RAMP) * RAMP_EDGE + z + RAMP}, chunk-relative coordinates), filled on first use by
		 * {@link #rampBand()}; {@link ChunkSurface#NO_WATER} where dry or not sampled.
		 */
		private int[] rampBand;
		private static final int RAMP_EDGE = 16 + 2 * BankShelf.RAMP;

		Work(SurfaceBuilder builder, ColumnSample[] columns, int[] codes, int minX, int minZ, int minY, int maxY,
				Sampler outside) {
			this.builder = builder;
			this.columns = columns;
			this.codes = codes;
			this.minX = minX;
			this.minZ = minZ;
			this.minY = minY;
			this.maxY = maxY;
			this.outside = outside;
			for (int i = 0; i < 256; i++) {
				modelTop[i] = builder.topY(columns[i], minY, maxY);
				int water = builder.waterTopY(columns[i], maxY);
				modelWater[i] = water > modelTop[i] ? water : ChunkSurface.NO_WATER;
			}
		}

		/** Whether the column has water on its model top. */
		boolean wet(int i) {
			return modelWater[i] != ChunkSurface.NO_WATER;
		}

		/**
		 * Water top of the neighbor of column {@code i} in direction {@code dir} (0: −x, 1: +x, 2: −z, 3: +z), or
		 * {@link ChunkSurface#NO_WATER} when it is dry.
		 */
		int neighborWater(int i, int dir) {
			int n = neighbor(i, dir);
			if (n >= 0) {
				return modelWater[n];
			}
			return summaryWater(outsideSummary(i, dir));
		}

		WaterKind neighborKind(int i, int dir) {
			int n = neighbor(i, dir);
			if (n >= 0) {
				return columns[n].waterKind();
			}
			return summaryKind(outsideSummary(i, dir));
		}

		/**
		 * Lowest top of the four neighbors of column {@code i} (thin cover, step K1): the final tops in the chunk. Outside
		 * the chunk, by water (by the column's own fields, where banks are steep) the model top of the neighbor, and
		 * {@link BankShelf#MAX_DROP} lower for a dry neighbor the shelf may lower; elsewhere the slope of the column
		 * continued across the border ({@code 2 · top − top of the opposite neighbor}), so the plan samples no column
		 * outside the chunk for it (sampling them made the plan about 4 times slower). A pure function of the chunk,
		 * whichever chunks were built before.
		 */
		int lowestNeighborTop(int i, ChunkSurface out) {
			int lowest = Integer.MAX_VALUE;
			boolean byWater = BankShelf.waterMayBeWithin(columns[i], THIN_WATER_REACH);
			for (int dir = 0; dir < 4; dir++) {
				int n = neighbor(i, dir);
				int t;
				if (n >= 0) {
					t = out.top[n];
				} else if (byWater) {
					int summary = outsideSummary(i, dir);
					t = summaryTop(summary);
					if (summaryWater(summary) == ChunkSurface.NO_WATER && summaryNear(summary)) {
						t -= BankShelf.MAX_DROP;
					}
				} else {
					t = 2 * out.top[i] - out.top[neighbor(i, dir ^ 1)];
				}
				lowest = Math.min(lowest, t);
			}
			return lowest;
		}

		/**
		 * Final top of the neighbor of column {@code i} in direction {@code dir} outside the chunk when it is dry and
		 * surely not lowered by the shelf: no water within the ramp's reach in the chunk and none near by its own fields;
		 * otherwise {@link Integer#MIN_VALUE}. Its micro-relief can only keep or raise the wall (a puddle there holds
		 * water only at its model top, a hummock is higher). For the puddles at the chunk edge ({@link Microrelief}).
		 */
		int outsideSafeTop(int i, int dir) {
			int summary = outsideSummary(i, dir);
			if (summaryWater(summary) != ChunkSurface.NO_WATER || summaryNear(summary)) {
				return Integer.MIN_VALUE;
			}
			int x = (i >> 4) + (dir == 0 ? -1 : dir == 1 ? 1 : 0);
			int z = (i & 15) + (dir == 2 ? -1 : dir == 3 ? 1 : 0);
			int r = BankShelf.RAMP;
			for (int nx = Math.max(0, x - r); nx <= Math.min(15, x + r); nx++) {
				for (int nz = Math.max(0, z - r); nz <= Math.min(15, z + r); nz++) {
					if (freshWater(nx << 4 | nz) != ChunkSurface.NO_WATER) {
						return Integer.MIN_VALUE;
					}
				}
			}
			return summaryTop(summary);
		}

		/** Model water top of an in-chunk column when it is not sea water, else {@link ChunkSurface#NO_WATER}. */
		int freshWater(int n) {
			return modelWater[n] != ChunkSurface.NO_WATER && columns[n].waterKind() != WaterKind.SEA ? modelWater[n]
					: ChunkSurface.NO_WATER;
		}

		/**
		 * Drop of the dry column {@code i} by the ramp of the bank shelf ({@link BankShelf#waterDrop}): the largest drop
		 * that any fresh (not sea) model water within Chebyshev {@link BankShelf#RAMP} allows, also outside the chunk
		 * ({@link #rampBand}), or 0 without such water. Every term changes by at most one block between two neighbors on
		 * flat model ground and is at most 0 at the edge of the window, so the drop makes no step there (step S6b: before,
		 * the ramp top and the fade were a minimum and a maximum over different waters, and a water entering the window at
		 * Chebyshev 3 changed the fade by up to 3 blocks).
		 */
		int rampDrop(int i) {
			int x = i >> 4;
			int z = i & 15;
			int a = modelTop[i];
			int r = BankShelf.RAMP;
			boolean border = x < r || x > 15 - r || z < r || z > 15 - r;
			int[] band = border ? rampBand() : null;
			int best = 0;
			for (int dx = -r; dx <= r; dx++) {
				int nx = x + dx;
				for (int dz = -r; dz <= r; dz++) {
					int nz = z + dz;
					int water;
					if (nx >= 0 && nx < 16 && nz >= 0 && nz < 16) {
						water = freshWater(nx << 4 | nz);
					} else {
						water = band[(nx + r) * RAMP_EDGE + nz + r];
					}
					if (water != ChunkSurface.NO_WATER) {
						best = Math.max(best, BankShelf.waterDrop(a - water, Math.max(Math.abs(dx), Math.abs(dz))));
					}
				}
			}
			return best;
		}

		/**
		 * Fresh model water of the columns outside the chunk within {@link BankShelf#RAMP} of it. A column there is sampled
		 * (or read from the shared cache) when the fields of some column of the chunk within {@code RAMP} of it put water
		 * near it ({@link BankShelf#waterReach}, at their Euclidean distance). The decision belongs to the outside column,
		 * so every column of the chunk sees the same outside water (step S6b: before, each column decided by its own fields,
		 * and the fields of an oxbow lake end 2–5 blocks from its shore, so of two neighbors one saw the oxbow lake beyond
		 * the chunk border and went down 2 blocks more than the other).
		 */
		int[] rampBand() {
			if (rampBand != null) {
				return rampBand;
			}
			int r = BankShelf.RAMP;
			double[] reach = new double[256];
			for (int i = 0; i < 256; i++) {
				reach[i] = BankShelf.waterReach(columns[i]);
			}
			int[] band = new int[RAMP_EDGE * RAMP_EDGE];
			java.util.Arrays.fill(band, ChunkSurface.NO_WATER);
			for (int ex = 0; ex < RAMP_EDGE; ex++) {
				int x = ex - r;
				for (int ez = 0; ez < RAMP_EDGE; ez++) {
					int z = ez - r;
					if (x >= 0 && x < 16 && z >= 0 && z < 16) {
						continue;
					}
					boolean sample = false;
					for (int px = Math.max(0, x - r); px <= Math.min(15, x + r) && !sample; px++) {
						for (int pz = Math.max(0, z - r); pz <= Math.min(15, z + r) && !sample; pz++) {
							sample = reach[px << 4 | pz] <= Math.hypot(x - px, z - pz);
						}
					}
					if (sample) {
						band[ex * RAMP_EDGE + ez] = farFreshWater(minX + x, minZ + z);
					}
				}
			}
			rampBand = band;
			return band;
		}

		/** Model water top of a column outside the chunk when it is not sea water, else {@link ChunkSurface#NO_WATER}. */
		private int farFreshWater(int x, int z) {
			int summary = builder.cache.summary(x, z, builder, outside, minY, maxY);
			return summaryKind(summary) != WaterKind.SEA ? summaryWater(summary) : ChunkSurface.NO_WATER;
		}

		/** Summary of the neighbor of column {@code i} outside the chunk in direction {@code dir}. */
		private int outsideSummary(int i, int dir) {
			int x = minX + (i >> 4) + (dir == 0 ? -1 : dir == 1 ? 1 : 0);
			int z = minZ + (i & 15) + (dir == 2 ? -1 : dir == 3 ? 1 : 0);
			return builder.cache.summary(x, z, builder, outside, minY, maxY);
		}

		/**
		 * Guard of the shelf ({@link BankShelf}, review of S6, round 2) for the columns of the chunk marked in
		 * {@code candidates}: the largest {@code min(W, a) − max(0, m − GUARD_FULL)} over the fresh (not sea) model water
		 * within Manhattan distance {@code m ≤ GUARD_REACH} of the column, also outside the chunk (water top {@code W},
		 * model top {@code a} of the column), or {@link ChunkSurface#NO_WATER}. Within {@code GUARD_FULL} blocks of water
		 * the shelf thus never goes below it (water flowing from an open edge of the model spreads 7 blocks, plus a margin
		 * of 2 for higher water spreading over lower water at diagonal level steps), and beyond it the guard fades by one
		 * block per block. Every term changes by at most one block between two neighbors
		 * on flat model ground, and the terms cut off at {@code GUARD_REACH} are at most {@code a − MAX_DROP}, so the guard
		 * never makes a step there, also where the nearest channel switches (confluences, braided channels, seams between
		 * streams), and it is the same whichever chunk computes it. A column outside the chunk is sampled only when it lies
		 * within reach of a candidate and the nearest column of the chunk puts water near it by its own fields
		 * ({@link BankShelf#waterMayBeWithin}).
		 */
		int[] guardField(boolean[] candidates) {
			final int reach = BankShelf.GUARD_REACH;
			final int full = BankShelf.GUARD_FULL;
			final int e = 16 + 2 * reach;
			// Columns outside the chunk within reach of a candidate near the border.
			boolean[] needed = new boolean[e * e];
			for (int i = 0; i < 256; i++) {
				if (!candidates[i]) {
					continue;
				}
				int x = i >> 4;
				int z = i & 15;
				if (Math.min(Math.min(x, 15 - x), Math.min(z, 15 - z)) >= reach) {
					continue;
				}
				for (int dx = -reach; dx <= reach; dx++) {
					int nx = x + dx;
					int rz = reach - Math.abs(dx);
					for (int dz = -rz; dz <= rz; dz++) {
						int nz = z + dz;
						if (nx < 0 || nx > 15 || nz < 0 || nz > 15) {
							needed[(nx + reach) * e + nz + reach] = true;
						}
					}
				}
			}
			int[] f = new int[e * e];
			for (int ex = 0; ex < e; ex++) {
				int x = ex - reach;
				for (int ez = 0; ez < e; ez++) {
					int z = ez - reach;
					int water = ChunkSurface.NO_WATER;
					if (x >= 0 && x < 16 && z >= 0 && z < 16) {
						water = freshWater(x << 4 | z);
					} else if (needed[ex * e + ez]) {
						int nx = Math.clamp(x, 0, 15);
						int nz = Math.clamp(z, 0, 15);
						if (BankShelf.waterMayBeWithin(columns[nx << 4 | nz], Math.hypot(x - nx, z - nz))) {
							water = farFreshWater(minX + x, minZ + z);
						}
					}
					f[ex * e + ez] = water;
				}
			}
			// Maximum within Manhattan distance k: k cross dilations, the valid region shrinking by one per dilation.
			int[][] m = new int[reach - full + 1][];
			int[] g = f;
			for (int k = 1; k <= reach; k++) {
				int[] next = new int[e * e];
				for (int ex = k; ex < e - k; ex++) {
					for (int ez = k; ez < e - k; ez++) {
						int c = ex * e + ez;
						next[c] = Math.max(Math.max(g[c], Math.max(g[c - e], g[c + e])), Math.max(g[c - 1], g[c + 1]));
					}
				}
				g = next;
				if (k >= full) {
					m[k - full] = g;
				}
			}
			int[] out = new int[256];
			for (int i = 0; i < 256; i++) {
				int c = ((i >> 4) + reach) * e + (i & 15) + reach;
				int best = ChunkSurface.NO_WATER;
				for (int k = 0; k < m.length; k++) {
					int water = m[k][c];
					if (water != ChunkSurface.NO_WATER) {
						best = Math.max(best, Math.min(water, modelTop[i]) - k);
					}
				}
				out[i] = best;
			}
			return out;
		}

		/** Whether an in-chunk neighbor is a water column of a lake, kettle pond or oxbow lake. */
		boolean mayTouchLake(int i) {
			for (int dir = 0; dir < 4; dir++) {
				int n = neighbor(i, dir);
				if (n >= 0 && wet(n) && columns[n].waterKind().isLake()) {
					return true;
				}
			}
			return false;
		}

		static int neighbor(int i, int dir) {
			int x = i >> 4;
			int z = i & 15;
			return switch (dir) {
				case 0 -> x > 0 ? i - 16 : -1;
				case 1 -> x < 15 ? i + 16 : -1;
				case 2 -> z > 0 ? i - 1 : -1;
				default -> z < 15 ? i + 1 : -1;
			};
		}
	}
}
