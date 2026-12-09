package pl.polishforests.worldgen.vanilla;

import java.util.Collections;
import java.util.EnumMap;
import java.util.LinkedHashMap;
import java.util.List;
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
	 * forest away from the rivers: the poplars of the mod grow in the floodplain willow-poplar forest only). They stay as
	 * biomes (their surface, so the terrain of that world is unchanged), but since step DR4R (V11-2 b) none of them plants
	 * vanilla trees: their trees are the planner's ({@link #openLand}; step DR4-lite did so for the grove).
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

	/**
	 * Whether a habitat biome grows in that world: it replaces some vanilla forest, or (step DR4R, stage 2) it is a site
	 * forest ({@link VanillaSites#FORESTS}).
	 */
	public static boolean present(HabitatBiome biome) {
		return CODES.containsKey(biome);
	}

	/** Step DR4R, stage 2: whether a habitat biome is a site forest of that world ({@link VanillaSites}). */
	public static boolean site(HabitatBiome biome) {
		return VanillaSites.FORESTS.contains(biome);
	}

	/**
	 * Step DR4R, stage 2: the habitat biomes that grow in that world, the replacements of the vanilla forests first, then the
	 * site forests (the 18 forests of the mod).
	 */
	public static List<HabitatBiome> presentBiomes() {
		return java.util.stream.Stream.concat(REPLACEMENTS.values().stream().distinct(), VanillaSites.FORESTS.stream()).toList();
	}

	/**
	 * Range flags of the species the forest carries in that world: hornbeam in the oak-hornbeam, mixed and beech forests,
	 * beech in the beech forests, spruce in the mixed pine-oak forest (the boreal-like Polish taiga, NE Poland) and the
	 * mountain forests, fir in the mountain forests.
	 */
	static int flags(HabitatBiome biome) {
		return switch (biome) {
			case OAK_HORNBEAM_FOREST, MIXED_FOREST, ELM_ASH_FOREST -> Species.FLAG_HORNBEAM;
			case LOWLAND_BEECH_FOREST -> Species.FLAG_BEECH | Species.FLAG_HORNBEAM;
			case MIXED_PINE_FOREST -> Species.FLAG_SPRUCE;
			case MONTANE_SPRUCE_FOREST -> Species.FLAG_SPRUCE | Species.FLAG_FIR;
			case MONTANE_BEECH_FOREST -> Species.FLAG_BEECH | Species.FLAG_FIR | Species.FLAG_SPRUCE;
			// Step DR4R, stage 2: the site forests (minor choice DR4R-i): fir and beech in the upland fir forest, spruce in the
			// moist pine forest, the bog woodland, the gray alder forest and the dwarf pine scrub (as their stands in Poland).
			case UPLAND_FIR_FOREST -> Species.FLAG_FIR | Species.FLAG_BEECH | Species.FLAG_SPRUCE;
			case MOIST_PINE_FOREST, BOG_WOODLAND, GRAY_ALDER_FOREST, DWARF_PINE_SCRUB -> Species.FLAG_SPRUCE;
			default -> 0;
		};
	}

	/**
	 * Forest site type of the canonical code (the site types of the forests of {@code ForestBlend.FORESTS}, as
	 * {@code ForestBlend.code}; step DR4R: all 18 forests, for the stands of the open land, {@link #standCode}).
	 */
	static ForestSiteType siteType(HabitatBiome biome) {
		return switch (biome) {
			case FRESH_PINE_FOREST, COASTAL_PINE_FOREST -> ForestSiteType.FRESH_CONIFEROUS;
			case MIXED_PINE_FOREST -> ForestSiteType.FRESH_MIXED_CONIFEROUS;
			case MIXED_FOREST -> ForestSiteType.FRESH_MIXED_BROADLEAVED;
			case OAK_HORNBEAM_FOREST, LOWLAND_BEECH_FOREST -> ForestSiteType.FRESH_BROADLEAVED;
			case MONTANE_SPRUCE_FOREST -> ForestSiteType.MOUNTAIN_CONIFEROUS;
			case MONTANE_BEECH_FOREST -> ForestSiteType.MOUNTAIN_BROADLEAVED;
			case ALDER_CARR -> ForestSiteType.ALDER_SWAMP;
			case ASH_ALDER_FOREST -> ForestSiteType.ASH_ALDER_SWAMP;
			case UPLAND_FIR_FOREST -> ForestSiteType.UPLAND_MIXED_BROADLEAVED;
			case DRY_PINE_FOREST -> ForestSiteType.DRY_CONIFEROUS;
			case MOIST_PINE_FOREST -> ForestSiteType.MOIST_CONIFEROUS;
			case BOG_WOODLAND -> ForestSiteType.BOGGY_CONIFEROUS;
			case ELM_ASH_FOREST, WILLOW_POPLAR_FOREST -> ForestSiteType.RIPARIAN;
			case GRAY_ALDER_FOREST -> ForestSiteType.MOUNTAIN_RIPARIAN;
			case DWARF_PINE_SCRUB -> ForestSiteType.SUBALPINE_SCRUB;
			default -> ForestSiteType.NONE;
		};
	}

	private static Map<HabitatBiome, Integer> codes() {
		Map<HabitatBiome, Integer> m = new EnumMap<>(HabitatBiome.class);
		for (HabitatBiome b : java.util.stream.Stream.concat(REPLACEMENTS.values().stream(), VanillaSites.FORESTS.stream()).toList()) {
			m.put(b, Habitat.pack(b, Zone.NONE, siteType(b), Association.TYPICAL, LandCover.forBiome(b), flags(b),
					Soil.forBiome(b, Zone.NONE)));
		}
		return m;
	}

	/** The canonical code of a habitat biome of {@link #REPLACEMENTS} or (step DR4R, stage 2) of a site forest. */
	public static int code(HabitatBiome biome) {
		Integer c = CODES.get(biome);
		if (c == null) {
			throw new IllegalArgumentException(biome + " does not grow in the world type Default + Polish Forests");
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

	// ------------------------------------------------------------------ open land with trees (steps DR4-lite, DR4R)

	/**
	 * Steps DR4-lite and DR4R (docs/05 "Projekt DR4-lite", docs/07 §2.1, V11-2 b): how the trees of the planner stand in a
	 * vanilla biome that stays. No vanilla biome of that world type plants vanilla trees ({@link #REPLACED_TREE_FEATURES} are
	 * skipped at the decoration); the biome stays (its terrain, surface, grass, flowers and mobs are vanilla), and the tree
	 * stand of the mod plants on its columns (the open trees mask of {@code ChunkHabitats}), by the code the column gets
	 * ({@link #columnCode}). The constants are fixed in order; new ones go at the end only.
	 */
	public enum OpenLand {
		/**
		 * The lone open-grown trees of the hay meadow and the copses: {@code plains}, {@code sunflower_plains},
		 * {@code meadow}; step DR4R also {@code sparse_jungle}, {@code windswept_hills}, {@code windswept_gravelly_hills}.
		 */
		MEADOW,
		/** {@code grove}: the planner's montane spruces on the snowy ground. */
		GROVE,
		/**
		 * Step DR4R: the lone pines and birches of the heath and sand grassland rule ({@code HEATH}): the savannas and the
		 * snowy plains.
		 */
		HEATH,
		/**
		 * Step DR4R: a stand of a forest of the mod ({@link #standForest}) on a vanilla wooded biome without a Polish
		 * counterpart: the jungles, the mangrove swamp, the cherry grove, the pale garden, the dappled forest and the wooded
		 * badlands. The stand is the forest's planned stand (trees only: the floor, the dead wood and the fauna stay those of
		 * the vanilla biome).
		 */
		STAND
	}

	/**
	 * Step DR4R: the forest of the mod whose stand grows on a vanilla wooded biome of {@link OpenLand#STAND} (minor choice
	 * DR4R-c, docs/research/v11/tory/w1/DR4R.md): the jungles as the elm-ash floodplain forest (the richest broadleaved
	 * stand, a wet terrace), the mangrove swamp as the alder carr, the cherry grove as the oak-hornbeam forest (until the
	 * wild cherry of DR5), the pale garden as the lowland beech forest (a dark, closed stand), the dappled forest (the autumn
	 * poplars of 26.3) as the willow-poplar floodplain forest, the wooded badlands as the dry pine forest.
	 */
	public static final Map<String, HabitatBiome> STANDS = stands();

	private static Map<String, HabitatBiome> stands() {
		Map<String, HabitatBiome> m = new LinkedHashMap<>();
		m.put("jungle", HabitatBiome.ELM_ASH_FOREST);
		m.put("bamboo_jungle", HabitatBiome.ELM_ASH_FOREST);
		m.put("mangrove_swamp", HabitatBiome.ALDER_CARR);
		m.put("cherry_grove", HabitatBiome.OAK_HORNBEAM_FOREST);
		m.put("pale_garden", HabitatBiome.LOWLAND_BEECH_FOREST);
		m.put("dappled_forest", HabitatBiome.WILLOW_POPLAR_FOREST);
		m.put("wooded_badlands", HabitatBiome.DRY_PINE_FOREST);
		return Collections.unmodifiableMap(m);
	}

	/** The open land of a vanilla biome path, or null for a biome without trees of the planner. */
	public static @Nullable OpenLand openLand(String vanillaPath) {
		if (STANDS.containsKey(vanillaPath)) {
			return OpenLand.STAND;
		}
		return switch (vanillaPath) {
			case "plains", "sunflower_plains", "meadow", "sparse_jungle", "windswept_hills", "windswept_gravelly_hills" ->
					OpenLand.MEADOW;
			case "grove" -> OpenLand.GROVE;
			case "savanna", "savanna_plateau", "windswept_savanna", "snowy_plains" -> OpenLand.HEATH;
			default -> null;
		};
	}

	/** The forest whose stand grows on a vanilla biome of {@link OpenLand#STAND}, or null. */
	public static @Nullable HabitatBiome standForest(String vanillaPath) {
		return STANDS.get(vanillaPath);
	}

	/**
	 * The vanilla placed features (paths in the {@code minecraft} namespace) that plant trees (a tree or a fallen tree of
	 * vanilla, also inside a selector): every one the overworld biomes of 26.3 list (the inventory of step DR4R,
	 * {@code VanillaTreeFeaturesTest}), skipped at the decoration of that world type. The giant mushrooms are no trees (the
	 * dark forest's selector holds both, and the dark forest is replaced anyway). The features of the replaced forests never
	 * run there (their biomes are habitat biomes), they are listed so that the set is the whole inventory. Skipping a placed
	 * feature draws no random number, and each feature has its own seed ({@code setFeatureSeed(decorationSeed, index,
	 * step)}), so the other vanilla features place exactly as before.
	 */
	public static final Set<String> REPLACED_TREE_FEATURES = Set.of(
			// The biomes that stay: open land (DR4-lite), the other land biomes and the wooded biomes (DR4R).
			"trees_plains", "trees_meadow", "trees_grove", "trees_snowy", "trees_windswept_hills", "trees_savanna",
			"trees_windswept_savanna", "trees_badlands", "trees_jungle", "trees_sparse_jungle", "bamboo_vegetation",
			"trees_mangrove", "trees_cherry", "pale_garden_vegetation", "trees_dappled_forest",
			// The oaks on the dry columns of the rivers and the oceans, the azalea tree above the lush caves (DR4R).
			"trees_water", "rooted_azalea_tree",
			// The replaced forests (never placed in that world type).
			"trees_birch", "birch_tall", "trees_flower_forest", "trees_birch_and_oak_leaf_litter", "dark_forest_vegetation",
			"trees_taiga", "trees_old_growth_pine_taiga", "trees_old_growth_spruce_taiga", "trees_windswept_forest",
			"trees_swamp");

	/**
	 * The vanilla biomes that stay and list a vanilla tree feature ({@link #REPLACED_TREE_FEATURES}): the biomes whose
	 * decoration steps DR4-lite and DR4R change (zone {@code W} of the W1 windows of {@code determinism}).
	 */
	public static final Set<String> TREE_BIOMES = Set.of("plains", "sunflower_plains", "meadow", "grove", "snowy_plains",
			"ice_spikes", "windswept_hills", "windswept_gravelly_hills", "savanna", "savanna_plateau", "windswept_savanna",
			"wooded_badlands", "jungle", "bamboo_jungle", "sparse_jungle", "mangrove_swamp", "cherry_grove", "pale_garden",
			"dappled_forest", "river", "frozen_river", "ocean", "deep_ocean", "cold_ocean", "deep_cold_ocean", "frozen_ocean",
			"deep_frozen_ocean", "lukewarm_ocean", "deep_lukewarm_ocean", "warm_ocean", "deep_dark", "dripstone_caves",
			"lush_caves");

	/**
	 * The biomes of {@link #TREE_BIOMES} without trees of the planner (minor choice DR4R-b): the ice spikes (packed ice and
	 * snow), the rivers and the oceans (their trees stood on a few dry columns; the willows and alders of the banks come
	 * with the floodplain forests of stage 2), and the cave biomes (the plains trees where the dripstone caves and the deep
	 * dark reach the surface, the azalea tree above the lush caves: the surface biome above decides there).
	 */
	public static final Set<String> TREELESS = Set.of("ice_spikes", "river", "frozen_river", "ocean", "deep_ocean", "cold_ocean",
			"deep_cold_ocean", "frozen_ocean", "deep_frozen_ocean", "lukewarm_ocean", "deep_lukewarm_ocean", "warm_ocean",
			"deep_dark", "dripstone_caves", "lush_caves");

	/**
	 * Code of a copse column of the open land: the hay meadow with {@link Association#FIELD_COPSE} and the hornbeam range
	 * flag (the hornbeam of the copses; the species ramp is full in that world).
	 */
	public static final int COPSE_CODE = openLandCode(Association.FIELD_COPSE, Species.FLAG_HORNBEAM);
	/** Code of a grove column: the hay meadow with {@link Association#GROVE_SPRUCES} and the spruce range flag. */
	public static final int GROVE_CODE = openLandCode(Association.GROVE_SPRUCES, Species.FLAG_SPRUCE);
	/**
	 * Step DR4R: code of a column of {@link OpenLand#HEATH}: the heath and sand grassland (its rule of lone pines and
	 * birches, step F7), no range flags.
	 */
	public static final int HEATH_CODE = Habitat.pack(HabitatBiome.HEATH, Zone.NONE, ForestSiteType.NONE, Association.TYPICAL,
			LandCover.forBiome(HabitatBiome.HEATH), 0, Soil.forBiome(HabitatBiome.HEATH, Zone.NONE));

	private static int openLandCode(Association association, int flags) {
		HabitatBiome b = Foreign.LAND.biome();
		return Habitat.pack(b, Zone.NONE, ForestSiteType.NONE, association, LandCover.forBiome(b), flags, Soil.forBiome(b, Zone.NONE));
	}

	/**
	 * Step DR4R: the code of a stand column of {@link OpenLand#STAND}: the canonical code of the forest (its site type, the
	 * typical association, its soil and range flags), but with the land cover {@link LandCover#OPEN}. The palettes of the
	 * tree stand match the biome, the site type, the association and the soil, not the cover, so the column plants the
	 * forest's planned stand; the cover tells it from a forest column of the mod ({@link #forestCode}): it is blocked (no
	 * floor, dead wood or fauna of the mod), carries no dispatcher and no column climate.
	 */
	public static int standCode(HabitatBiome forest) {
		if (!forest.isForest()) {
			throw new IllegalArgumentException(forest + " is no forest");
		}
		return Habitat.pack(forest, Zone.NONE, siteType(forest), Association.TYPICAL, LandCover.OPEN, flags(forest),
				Soil.forBiome(forest, Zone.NONE));
	}

	/** Step DR4R: whether a code is the code of a stand column of the open land ({@link #standCode}). */
	public static boolean standCode(int code) {
		return Habitat.cover(code) == LandCover.OPEN && Habitat.biome(code).isForest();
	}

	/**
	 * Whether a code is the code of a forest column of the mod in that world (a habitat biome replacing a vanilla forest,
	 * not a stand of the open land): such a column is not blocked, and its chunk runs the dispatchers of its biome.
	 */
	public static boolean forestCode(int code) {
		return present(Habitat.biome(code)) && Habitat.cover(code) != LandCover.OPEN;
	}

	/**
	 * Whether a code is a code of the open land the lone trees of the planner may stand on: the plain foreign land (the lone
	 * trees of the hay meadow rule), a copse, a grove or the heath. A forest code that an ecotone gives to a column of the
	 * open land is not: such a column stays treeless as before DR4-lite (the forest edge keeps its mantle and fringe).
	 */
	public static boolean openLandCode(int code) {
		return code == foreignCode(Foreign.LAND) || code == COPSE_CODE || code == GROVE_CODE || code == HEATH_CODE;
	}

	/**
	 * Whether the tree stand plants a tree of the code {@code effective} (the column's code after the ecotones and the blend)
	 * on a blocked column of the open trees mask whose own code is {@code own}: a code of the open land
	 * ({@link #openLandCode}), or, on a stand column ({@link #standCode}), any forest code (its own stand, or the forest it
	 * blends with near a forest of the mod, rule Z10).
	 */
	public static boolean openTreeCode(int own, int effective) {
		return openLandCode(effective) || standCode(own) && Habitat.biome(effective).isForest();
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
	 * The code of a column of a vanilla biome in the chunk habitats: a grove, heath or stand code on the open land with
	 * trees, a copse code in a copse of {@link OpenLand#MEADOW}, else the code the biome has elsewhere.
	 *
	 * @param open   the open land of the column's vanilla biome, or null
	 * @param copse  whether the column lies in a copse ({@link #copse})
	 * @param plain  the code the biome has elsewhere (canonical or foreign)
	 * @param stand  the stand code of a biome of {@link OpenLand#STAND} ({@link #standCode})
	 */
	public static int columnCode(@Nullable OpenLand open, boolean copse, int plain, int stand) {
		if (open == null) {
			return plain;
		}
		return switch (open) {
			case GROVE -> GROVE_CODE;
			case HEATH -> HEATH_CODE;
			case STAND -> stand;
			case MEADOW -> copse ? COPSE_CODE : plain;
		};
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
