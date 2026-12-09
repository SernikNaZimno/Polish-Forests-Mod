package pl.polishforests.worldgen.surface;

import pl.polishforests.worldgen.habitat.HabitatBiome;
import pl.polishforests.worldgen.habitat.Soil;
import pl.polishforests.worldgen.habitat.Zone;

/**
 * Soil blocks (docs/03-m2-biomy.md §7.4): the top block and the soil layers under it for a {@link Soil}, with the
 * vanilla substitutes of the mod's own blocks (decision M2-D, own blocks in M4): peat and muck are {@code mud}, the
 * sphagnum carpet is {@code moss_block}. Below the soil layers the generator continues with the deposits of the
 * substrate ({@link ChunkSurface}). A profile is packed into an {@code int}: top, first layer and its depth, second
 * layer and its depth.
 *
 * <p>Seedling rule (§7.4): the top of every soil of a forest biome belongs to {@code #minecraft:supports_vegetation},
 * except on point bars and gravel bars (zones {@link Zone#POINT_BAR}, {@link Zone#GRAVEL_BAR}); {@code SoilTest} checks
 * it. Deviation from §7.4: no {@code mossy_cobblestone} patches on the mountain podzol (not a vegetation block; stones
 * come with the decoration).
 */
public final class SoilBlocks {
	private SoilBlocks() {
	}

	/** Share of coarse dirt on the initial podzol (60%, the rest podzol). */
	static final double INITIAL_PODZOL_COARSE = 0.60;
	/** Water deeper than this (m) has a mud bottom at sea instead of sand. */
	static final double SEA_MUD_DEPTH = 20;
	/** Below this low-shore share the beach is stony (gravel with sand patches), at the foot of a cliff. */
	static final double STONY_BEACH = 0.5;

	// ------------------------------------------------------------------ packed profile

	/** Bits of a material in a packed profile (up to 128 materials). */
	private static final int M = 7;
	private static final int M_MASK = (1 << M) - 1;

	static {
		if (Material.values().length > 1 << M) {
			throw new IllegalStateException("Too many materials for a packed profile");
		}
	}

	static int profile(Material top, Material l1, int l1Depth, Material l2, int l2Depth) {
		return top.ordinal() | l1.ordinal() << M | l1Depth << 2 * M | l2.ordinal() << 2 * M + 4 | l2Depth << 3 * M + 4;
	}

	static int profile(Material top, Material l1, int l1Depth) {
		return profile(top, l1, l1Depth, Material.AIR, 0);
	}

	static int profile(Material top) {
		return profile(top, Material.AIR, 0, Material.AIR, 0);
	}

	public static Material top(int profile) {
		return Material.of(profile & M_MASK);
	}

	static Material layer1(int profile) {
		return Material.of(profile >>> M & M_MASK);
	}

	static int layer1Depth(int profile) {
		return profile >>> 2 * M & 15;
	}

	static Material layer2(int profile) {
		return Material.of(profile >>> 2 * M + 4 & M_MASK);
	}

	static int layer2Depth(int profile) {
		return profile >>> 3 * M + 4 & 15;
	}

	/**
	 * Step W1S: the block of a dry column {@code depth} blocks under its top (0: the top block): the soil profile, then the
	 * deposits of {@code deposit}, as {@code ChunkSurface.material} gives them above the rock (no gravel patch).
	 */
	public static Material at(int profile, int depth, pl.polishforests.worldgen.landscape.Substrate deposit) {
		if (depth == 0) {
			return top(profile);
		}
		int l1 = layer1Depth(profile);
		if (depth <= l1) {
			return layer1(profile);
		}
		if (depth <= l1 + layer2Depth(profile)) {
			return layer2(profile);
		}
		return ChunkSurface.deposit(deposit, depth, false);
	}

	/** Blocks of the soil profile: the top block and both layers. */
	static int depth(int profile) {
		return 1 + layer1Depth(profile) + layer2Depth(profile);
	}

	// ------------------------------------------------------------------ dry columns

	/**
	 * Profile of a dry column.
	 *
	 * @param q1       uniform patch quantile 0–1 (main mixture of the top, e.g. coarse dirt and podzol)
	 * @param q2       an independent uniform patch quantile 0–1 (minor patches, e.g. mud)
	 * @param turf     step C1: the column lies in a turf clump of the subnival belt ({@code SurfaceBuilder.subnivalTurf}); read
	 *                 only on the subnival rocks
	 * @param lowShore low sea shore 0–1 of the column ({@code Terrain.lowShore}); a beach below {@link #STONY_BEACH} is stony
	 */
	public static int dry(Soil soil, Zone zone, HabitatBiome biome, double q1, double q2, boolean turf, double lowShore) {
		return switch (soil) {
			case INITIAL_PODZOL -> profile(q1 < INITIAL_PODZOL_COARSE ? Material.COARSE_DIRT : Material.PODZOL);
			case PODZOL -> profile(Material.PODZOL, Material.COARSE_DIRT, 1);
			case RUSTY_SOIL -> profile(q1 < 0.5 ? Material.PODZOL : Material.GRASS_BLOCK, Material.DIRT, 1);
			case SANDY_GLEYSOL -> profile(q2 < 0.15 ? Material.MUD : Material.PODZOL, Material.SAND, 1, Material.CLAY, 2);
			// Raised bog peat 3–6 blocks under the sphagnum carpet (the peat of Polish raised bogs is mostly 3–8 m thick),
			// sand under the peat (§7.4).
			case BOG_PEAT -> profile(Material.MOSS_BLOCK, Material.MUD, 3 + (int) (q2 * 3.999), Material.SAND, 2);
			// Muck on peat 2 blocks, mud under it (§7.4).
			case FEN_PEAT -> profile(Material.MUD, Material.MUD, 2, Material.MUD, 1);
			case ACID_BROWN_SOIL -> profile(q1 < 0.6 ? Material.GRASS_BLOCK : Material.PODZOL, Material.DIRT, 2);
			case BROWN_SOIL -> profile(Material.GRASS_BLOCK, Material.ROOTED_DIRT, 1, Material.DIRT, 2);
			// Beech forest: bare litter without grass. Not plain dirt: in 26.3 a grass block within 3 × 5 × 3 turns lit dirt
			// into grass (SpreadingSnowyBlock.randomTick), coarse dirt, podzol and rooted dirt stay (review of S6, round 1).
			case BEECH_BROWN_SOIL -> profile(q1 < 0.45 ? Material.PODZOL : q1 < 0.8 ? Material.COARSE_DIRT : Material.ROOTED_DIRT,
					Material.DIRT, 2);
			// Muck 40% (mud), rooted dirt 40%, mud 20%.
			case MUCK -> profile(q1 < 0.4 ? Material.ROOTED_DIRT : Material.MUD, Material.DIRT, 1, Material.MUD, 1);
			case LIGHT_ALLUVIAL_SOIL -> zone == Zone.POINT_BAR
					? profile(q2 < 0.25 ? Material.MUD : Material.SAND, Material.SAND, 2)
					: profile(q2 < 0.10 ? Material.MUD : q1 < 0.7 ? Material.GRASS_BLOCK : Material.COARSE_DIRT,
							Material.SAND, 1, Material.DIRT, 1);
			case HEAVY_ALLUVIAL_SOIL -> profile(Material.GRASS_BLOCK, Material.DIRT, 3, Material.CLAY, 1);
			case GRAVELLY_ALLUVIAL_SOIL -> zone == Zone.GRAVEL_BAR
					? profile(q2 < 0.2 ? Material.COARSE_DIRT : Material.GRAVEL, Material.GRAVEL, 2)
					: profile(q1 < 0.5 ? Material.COARSE_DIRT : Material.GRASS_BLOCK, Material.GRAVEL, 2);
			case MOUNTAIN_BROWN_SOIL -> profile(q1 < 0.7 ? Material.GRASS_BLOCK : Material.COARSE_DIRT, Material.COARSE_DIRT, 1);
			case MOUNTAIN_PODZOL -> profile(q2 < 0.2 ? Material.MOSS_BLOCK : Material.PODZOL, Material.COARSE_DIRT, 1);
			// Step C1 (CP-D.9): the subnival belt of the Tatras is scree with turf only in clumps (its ranker of the code
			// stays, shared with the alpine grassland and the dwarf pine, whose soils do not change).
			case RANKER -> biome == HabitatBiome.SUBNIVAL_ROCKS ? subnival(turf, Material.GRANITE_SCREE, Material.COARSE_DIRT)
					: profile(q1 < 0.5 ? Material.COARSE_DIRT : Material.GRASS_BLOCK, Material.COARSE_DIRT, 1, Material.GRAVEL, 1);
			case DUNE_SAND -> biome == HabitatBiome.GRAY_DUNE && q1 >= 0.6 ? profile(Material.COARSE_DIRT)
					: profile(Material.SAND);
			case BEACH_SAND -> lowShore < STONY_BEACH ? profile(q2 < 0.3 ? Material.SAND : Material.GRAVEL, Material.GRAVEL, 1)
					: profile(Material.SAND);
			// Bare till of an active cliff face.
			case TILL -> profile(Material.COARSE_DIRT, Material.DIRT, 1);
			// Dry beds (a dry channel stretch, the shore of a lake bed): the bare deposit.
			case CHANNEL_BED -> profile(Material.SAND);
			case STREAM_BED -> profile(Material.GRAVEL);
			case LAKE_BED, DYSTROPHIC_LAKE_BED, LAGOON_BED -> profile(Material.MUD);
			case SEA_BED -> profile(Material.SAND);
			// Step TT2: the Tatra soils. Rendzina: turf with patches of the bare black humus and coarse dirt, the humus over
			// limestone scree; the scree and the perennial snow without soil.
			case RENDZINA -> biome == HabitatBiome.SUBNIVAL_ROCKS ? subnival(turf, Material.LIMESTONE_SCREE, Material.RENDZINA)
					: profile(q1 < 0.55 ? Material.GRASS_BLOCK : q1 < 0.85 ? Material.RENDZINA : Material.COARSE_DIRT,
							Material.RENDZINA, 1, Material.LIMESTONE_SCREE, 1);
			case GRANITE_SCREE -> profile(Material.GRANITE_SCREE, Material.GRANITE_SCREE, 2);
			case LIMESTONE_SCREE -> profile(Material.LIMESTONE_SCREE, Material.LIMESTONE_SCREE, 2);
			case SNOW -> profile(Material.SNOW_BLOCK, Material.SNOW_BLOCK, 1, Material.GRAVEL, 1);
		};
	}

	/**
	 * Step C1 (CP-D.9): the top of the subnival belt outside the bare rock: the scree of the rock (granite and gneiss, or
	 * limestone and dolomite), in a turf clump a grass block on a block of the humus of the soil (coarse dirt on the
	 * silicate rocks, rendzina on the limestone) over the scree.
	 */
	static int subnival(boolean turf, Material scree, Material humus) {
		return turf ? profile(Material.GRASS_BLOCK, humus, 1, scree, 1) : profile(scree, scree, 2);
	}

	// ------------------------------------------------------------------ water beds

	/** Kind of a water bed. */
	public enum Bed {
		CHANNEL, STREAM, LAKE, DYSTROPHIC_LAKE, SEA, LAGOON, PUDDLE
	}

	/**
	 * Profile of a bed under water (§7.4, §7.2): river sand with gravel patches, stream gravel with cobbles, lake mud with
	 * clay patches, sea sand (mud deeper than {@link #SEA_MUD_DEPTH}), lagoon mud, puddle mud. The belt of 1–2 blocks of
	 * water at the shore of channels and lakes has a mud bottom (gravel in streams), so plants needing
	 * {@code #supports_vegetation} or mud can stand there.
	 *
	 * @param shoreBelt the column lies in the belt by the shore
	 * @param depth     water depth (m)
	 */
	public static int bed(Bed bed, boolean shoreBelt, double q2, double depth) {
		return switch (bed) {
			case CHANNEL -> shoreBelt ? profile(Material.MUD, Material.SAND, 1)
					: profile(q2 < 0.35 ? Material.GRAVEL : Material.SAND, Material.SAND, 1);
			case STREAM -> profile(!shoreBelt && q2 < 0.3 ? Material.COBBLESTONE : Material.GRAVEL, Material.GRAVEL, 1);
			case LAKE -> profile(!shoreBelt && q2 < 0.3 ? Material.CLAY : Material.MUD, Material.MUD, 1);
			case DYSTROPHIC_LAKE, LAGOON, PUDDLE -> profile(Material.MUD, Material.MUD, 1);
			case SEA -> depth > SEA_MUD_DEPTH ? profile(Material.MUD, Material.MUD, 1) : profile(Material.SAND);
		};
	}
}
