package pl.polishforests.worldgen.vanilla;

import java.util.Collections;
import java.util.EnumMap;
import java.util.LinkedHashMap;
import java.util.Map;
import java.util.Set;
import org.jspecify.annotations.Nullable;
import pl.polishforests.worldgen.habitat.Association;
import pl.polishforests.worldgen.habitat.ForestSiteType;
import pl.polishforests.worldgen.habitat.Habitat;
import pl.polishforests.worldgen.habitat.HabitatBiome;
import pl.polishforests.worldgen.habitat.LandCover;
import pl.polishforests.worldgen.habitat.Soil;
import pl.polishforests.worldgen.habitat.Species;
import pl.polishforests.worldgen.habitat.Zone;
import pl.polishforests.worldgen.landscape.Noise;

/**
 * The world type "Default + Polish Forests" (step W1 of docs/04-pionowy-wycinek.md, decision G.36 U-3): which vanilla
 * biomes are forests replaced by a habitat biome of the mod ({@link #REPLACEMENTS}, the table of docs/00 G.40), and the
 * habitat code a column of each biome carries in the chunk habitats of that world (pure Java, no game classes, so the
 * unit tests check the table without the registries).
 *
 * <p>A replaced column carries the canonical code of its habitat biome ({@link #code}): no zone, the fresh site type of
 * the biome, the typical association, the biome's soil and the range flags of the species the forest has in Poland
 * ({@link #flags}; the species ramp is full in that world, {@link #OCEANICITY}, {@link #MOUNTAIN_INFLUENCE}). A column of
 * any other vanilla biome is "foreign": its code ({@link #foreignCode}) only tells the forest edges of the mod what lies
 * beyond them (open land, a river, the sea, a beach), and the mod places nothing on it (the blocked mask of
 * {@code ChunkHabitats}).
 */
public final class VanillaForests {
	/**
	 * Vanilla forest biome (path in the {@code minecraft} namespace) → habitat biome of the mod. The forests of
	 * {@link #KEPT} stay vanilla (W1-a).
	 */
	public static final Map<String, HabitatBiome> REPLACEMENTS = replacements();

	/**
	 * Vanilla forests and wooded biomes that are not replaced (W1-a): the jungles and the mangrove swamp (tropical), the
	 * pale garden, the cherry grove and the grove (no Polish counterpart), and the dappled forest of 26.3 (an autumn poplar
	 * forest away from the rivers: the poplars of the mod grow in the floodplain willow-poplar forest only). Step DR4-lite:
	 * the grove stays as a biome (its snowy surface, the terrain of the W1 window unchanged), but its spruces are the
	 * planner's ({@link #openLand}).
	 */
	public static final Set<String> KEPT = Set.of("jungle", "sparse_jungle", "bamboo_jungle", "mangrove_swamp", "pale_garden",
			"cherry_grove", "grove", "dappled_forest");

	/** Oceanicity O of the chunk habitats of that world: between the beech and spruce thresholds (the flags decide). */
	public static final float OCEANICITY = 0.45F;
	/**
	 * Mountain influence P of the chunk habitats: high enough that the range ramp of every flagged species is full
	 * ({@code SpeciesRamp}: beech, fir and spruce from P 0.40–0.50 plus the ramp width 0.10 and the jitter 0.05); the
	 * glacial erratics (P ≤ 0.3) do not appear in that world.
	 */
	public static final float MOUNTAIN_INFLUENCE = 0.65F;

	private static final Map<HabitatBiome, Integer> CODES = codes();

	private VanillaForests() {
	}

	private static Map<String, HabitatBiome> replacements() {
		Map<String, HabitatBiome> m = new LinkedHashMap<>();
		m.put("forest", HabitatBiome.OAK_HORNBEAM_FOREST);
		m.put("flower_forest", HabitatBiome.OAK_HORNBEAM_FOREST);
		m.put("birch_forest", HabitatBiome.MIXED_FOREST);
		m.put("old_growth_birch_forest", HabitatBiome.MIXED_FOREST);
		m.put("dark_forest", HabitatBiome.LOWLAND_BEECH_FOREST);
		m.put("taiga", HabitatBiome.MIXED_PINE_FOREST);
		m.put("old_growth_pine_taiga", HabitatBiome.FRESH_PINE_FOREST);
		m.put("old_growth_spruce_taiga", HabitatBiome.MONTANE_SPRUCE_FOREST);
		m.put("snowy_taiga", HabitatBiome.MONTANE_SPRUCE_FOREST);
		m.put("windswept_forest", HabitatBiome.MONTANE_BEECH_FOREST);
		m.put("swamp", HabitatBiome.ALDER_CARR);
		return Collections.unmodifiableMap(m);
	}

	/** The habitat biome replacing the vanilla biome with this path, or null when the biome stays. */
	public static @Nullable HabitatBiome replacement(String vanillaPath) {
		return REPLACEMENTS.get(vanillaPath);
	}

	/** Whether a habitat biome replaces some vanilla forest in that world. */
	public static boolean present(HabitatBiome biome) {
		return CODES.containsKey(biome);
	}

	/**
	 * Range flags of the species the forest carries in that world: hornbeam in the oak-hornbeam, mixed and beech forests,
	 * beech in the beech forests, spruce in the mixed pine-oak forest (the boreal-like Polish taiga, NE Poland) and the
	 * mountain forests, fir in the mountain forests.
	 */
	static int flags(HabitatBiome biome) {
		return switch (biome) {
			case OAK_HORNBEAM_FOREST, MIXED_FOREST -> Species.FLAG_HORNBEAM;
			case LOWLAND_BEECH_FOREST -> Species.FLAG_BEECH | Species.FLAG_HORNBEAM;
			case MIXED_PINE_FOREST -> Species.FLAG_SPRUCE;
			case MONTANE_SPRUCE_FOREST -> Species.FLAG_SPRUCE | Species.FLAG_FIR;
			case MONTANE_BEECH_FOREST -> Species.FLAG_BEECH | Species.FLAG_FIR | Species.FLAG_SPRUCE;
			default -> 0;
		};
	}

	/** Forest site type of the canonical code (the fresh sites of the slice forests as {@code ForestBlend.code}). */
	static ForestSiteType siteType(HabitatBiome biome) {
		return switch (biome) {
			case FRESH_PINE_FOREST -> ForestSiteType.FRESH_CONIFEROUS;
			case MIXED_PINE_FOREST -> ForestSiteType.FRESH_MIXED_CONIFEROUS;
			case MIXED_FOREST -> ForestSiteType.FRESH_MIXED_BROADLEAVED;
			case OAK_HORNBEAM_FOREST, LOWLAND_BEECH_FOREST -> ForestSiteType.FRESH_BROADLEAVED;
			case MONTANE_SPRUCE_FOREST -> ForestSiteType.MOUNTAIN_CONIFEROUS;
			case MONTANE_BEECH_FOREST -> ForestSiteType.MOUNTAIN_BROADLEAVED;
			case ALDER_CARR -> ForestSiteType.ALDER_SWAMP;
			default -> ForestSiteType.NONE;
		};
	}

	private static Map<HabitatBiome, Integer> codes() {
		Map<HabitatBiome, Integer> m = new EnumMap<>(HabitatBiome.class);
		for (HabitatBiome b : REPLACEMENTS.values()) {
			m.put(b, Habitat.pack(b, Zone.NONE, siteType(b), Association.TYPICAL, LandCover.forBiome(b), flags(b),
					Soil.forBiome(b, Zone.NONE)));
		}
		return m;
	}

	/** The canonical code of a habitat biome of {@link #REPLACEMENTS}. */
	public static int code(HabitatBiome biome) {
		Integer c = CODES.get(biome);
		if (c == null) {
			throw new IllegalArgumentException(biome + " replaces no vanilla forest");
		}
		return c;
	}

	/** What a foreign column stands for at the forest edges of the mod (its code, {@link #foreignCode}). */
	public enum Foreign {
		/** Any land: plains, meadows, deserts, mountains, the vanilla forests that stay. */
		LAND(HabitatBiome.HAY_MEADOW),
		RIVER(HabitatBiome.RIVER),
		SEA(HabitatBiome.SEA),
		BEACH(HabitatBiome.BEACH);

		private final HabitatBiome biome;

		Foreign(HabitatBiome biome) {
			this.biome = biome;
		}

		public HabitatBiome biome() {
			return biome;
		}
	}

	private static final int[] FOREIGN_CODES = foreignCodes();

	private static int[] foreignCodes() {
		int[] c = new int[Foreign.values().length];
		for (Foreign f : Foreign.values()) {
			HabitatBiome b = f.biome();
			c[f.ordinal()] = Habitat.pack(b, Zone.NONE, ForestSiteType.NONE, Association.TYPICAL, LandCover.forBiome(b), 0,
					Soil.forBiome(b, Zone.NONE));
		}
		return c;
	}

	/** The code of a foreign column of this kind. */
	public static int foreignCode(Foreign kind) {
		return FOREIGN_CODES[kind.ordinal()];
	}

	// ------------------------------------------------------------------ open land with trees (step DR4-lite)

	/**
	 * Step DR4-lite (docs/05 "Projekt DR4-lite", docs/06 §2.1): the vanilla biomes (paths) whose trees are trees of the
	 * planner. Their vanilla tree features ({@link #REPLACED_TREE_FEATURES}) are skipped at the decoration, the biome stays
	 * (its terrain, surface, grass, flowers and mobs are vanilla), and the tree stand of the mod plants on their columns
	 * (the open trees mask of {@code ChunkHabitats}): the lone open-grown trees of the hay meadow and the copses on the
	 * plains and the meadow, the planner's spruces in the grove.
	 */
	public enum OpenLand {
		/** {@code plains}, {@code sunflower_plains}, {@code meadow}: lone trees and copses. */
		MEADOW,
		/** {@code grove}: the planner's montane spruces on the snowy ground. */
		GROVE
	}

	/** The open land of a vanilla biome path, or null for a biome whose trees stay vanilla. */
	public static @Nullable OpenLand openLand(String vanillaPath) {
		return switch (vanillaPath) {
			case "plains", "sunflower_plains", "meadow" -> OpenLand.MEADOW;
			case "grove" -> OpenLand.GROVE;
			default -> null;
		};
	}

	/**
	 * The vanilla placed features (paths in the {@code minecraft} namespace) skipped at the decoration of that world type:
	 * the trees of the plains and the sunflower plains (also listed by the dripstone caves and the deep dark, whose trees
	 * grow only where those biomes reach the surface), of the meadow and of the grove. Skipping a placed feature draws no
	 * random number, and each feature has its own seed ({@code setFeatureSeed(decorationSeed, index, step)}), so the other
	 * vanilla features place exactly as before.
	 */
	public static final Set<String> REPLACED_TREE_FEATURES = Set.of("trees_plains", "trees_meadow", "trees_grove");

	/**
	 * The replaced features that still run after the trees of the planner: the meadow trees of vanilla (one in about a
	 * hundred chunks, a fancy oak with a bee nest), the only natural bee nests of the meadow. The plains trees (a nest on one
	 * in twenty of about 0.05 trees per chunk) are not kept. The feature draws from its own seed, so keeping it changes
	 * nothing else (DR4L-n).
	 */
	public static final Set<String> BEE_TREE_FEATURES = Set.of("trees_meadow");

	/**
	 * Code of a copse column of the open land: the hay meadow with {@link Association#FIELD_COPSE} and the hornbeam range
	 * flag (the hornbeam of the copses; the species ramp is full in that world).
	 */
	public static final int COPSE_CODE = openLandCode(Association.FIELD_COPSE, Species.FLAG_HORNBEAM);
	/** Code of a grove column: the hay meadow with {@link Association#GROVE_SPRUCES} and the spruce range flag. */
	public static final int GROVE_CODE = openLandCode(Association.GROVE_SPRUCES, Species.FLAG_SPRUCE);

	private static int openLandCode(Association association, int flags) {
		HabitatBiome b = Foreign.LAND.biome();
		return Habitat.pack(b, Zone.NONE, ForestSiteType.NONE, association, LandCover.forBiome(b), flags, Soil.forBiome(b, Zone.NONE));
	}

	/**
	 * Whether a code is a code of the open land the trees of the planner may stand on: the plain foreign land (the lone
	 * trees of the hay meadow rule), a copse or a grove. A forest code that an ecotone gives to a column of the open land is
	 * not: such a column stays treeless as before DR4-lite (the forest edge keeps its mantle and fringe).
	 */
	public static boolean openLandCode(int code) {
		return code == foreignCode(Foreign.LAND) || code == COPSE_CODE || code == GROVE_CODE;
	}

	/** Salt of the copse field (a new field, a new salt). */
	public static final String COPSE_SALT = "vanilla_forests.copses";
	/** Wavelength of the copse field (blocks): rounded patches of about 8-15 blocks across. */
	public static final double COPSE_WAVELENGTH = 40;
	/** Least value of the copse field in a copse (about 3% of the open land, {@code VanillaForestsTest}). */
	public static final double COPSE_THRESHOLD = 0.55;

	/**
	 * Whether column (x, z) of the open land {@link OpenLand#MEADOW} lies in a copse: the field of the salt
	 * {@value #COPSE_SALT} (noise of the world seed, {@code copses}) at or above {@value #COPSE_THRESHOLD}, so the copses are
	 * irregular rounded patches (rule Z10) and a pure function of the world seed and the column.
	 */
	public static boolean copse(Noise copses, int x, int z) {
		return copses.at(x, z, COPSE_WAVELENGTH) >= COPSE_THRESHOLD;
	}

	/**
	 * The code of a column of a vanilla biome in the chunk habitats: a replaced forest's canonical code, a copse or a grove
	 * code on the open land with trees, else the foreign code of the biome's kind.
	 *
	 * @param open   the open land of the column's vanilla biome, or null
	 * @param copse  whether the column lies in a copse ({@link #copse})
	 * @param plain  the code the biome has elsewhere (canonical or foreign)
	 */
	public static int columnCode(@Nullable OpenLand open, boolean copse, int plain) {
		if (open == OpenLand.GROVE) {
			return GROVE_CODE;
		}
		return open == OpenLand.MEADOW && copse ? COPSE_CODE : plain;
	}

	/**
	 * The kind of a vanilla biome that is not replaced, from its tags ({@code is_river}, {@code is_ocean},
	 * {@code is_beach}) and, without them, from its path.
	 */
	public static Foreign foreign(String path, boolean river, boolean ocean, boolean beach) {
		if (river || path.contains("river")) {
			return Foreign.RIVER;
		}
		if (ocean || path.contains("ocean")) {
			return Foreign.SEA;
		}
		if (beach || path.contains("beach") || path.equals("stony_shore")) {
			return Foreign.BEACH;
		}
		return Foreign.LAND;
	}
}
