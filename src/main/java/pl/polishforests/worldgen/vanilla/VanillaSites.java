package pl.polishforests.worldgen.vanilla;

import java.util.List;
import org.jspecify.annotations.Nullable;
import pl.polishforests.worldgen.habitat.HabitatBiome;

/**
 * Step DR4R, stage 2 (docs/07 §2.1, V11-3 a; docs/05 §3 DR4): the "site forests" of the world type "Default + Polish
 * Forests", the ten forests of the mod that replace no vanilla forest ({@link #FORESTS}). They grow where their forest site
 * type lies on the maps of the vanilla world: by the vanilla rivers, behind the beaches, in the flat wet lowlands, on the dry
 * uplands, in the hills and above the timberline. Each takes part of a vanilla biome that stays (the plains, the windswept
 * hills, the meadow, the snowy slopes) or of a vanilla forest the mod replaces (the taiga, the forest), the host
 * ({@link Host}), by a rule on the climate of the vanilla biome source at the column ({@link #site}): the parameters the
 * vanilla biome builder places its biomes by (temperature, humidity, continentalness, erosion, weirdness) and the base height
 * of the terrain read from the depth parameter ({@link #baseHeight}).
 *
 * <p>Pure Java (no game classes): the unit tests check the rules without a world. The game side
 * ({@link VanillaForestWorld#siteBiome}) applies the rule per quart column, so a site forest is a function of the world seed
 * and the column only. The biome changes only after the terrain of a chunk is built (the surface rules read the vanilla
 * biome), so the terrain stays vanilla; the decoration, the chunk's biomes and {@code /polishforests find biome} see the site
 * forest.
 */
public final class VanillaSites {
	/** The ten forests of the mod that replace no vanilla forest (step DR4R, stage 2). Fixed order; new ones at the end only. */
	public static final List<HabitatBiome> FORESTS = List.of(HabitatBiome.DRY_PINE_FOREST, HabitatBiome.MOIST_PINE_FOREST,
			HabitatBiome.BOG_WOODLAND, HabitatBiome.COASTAL_PINE_FOREST, HabitatBiome.WILLOW_POPLAR_FOREST,
			HabitatBiome.ASH_ALDER_FOREST, HabitatBiome.ELM_ASH_FOREST, HabitatBiome.UPLAND_FIR_FOREST,
			HabitatBiome.GRAY_ALDER_FOREST, HabitatBiome.DWARF_PINE_SCRUB);

	/** Salt of the noise that widens and narrows the bands by the rivers and the coast (a new field, a new salt). */
	public static final String BAND_SALT = "vanilla_forests.site_bands";
	/** Salt of the noise of the patches of the site forests within their hosts (a new field, a new salt). */
	public static final String PATCH_SALT = "vanilla_forests.site_patches";
	/** Wavelength of the band noise (blocks). */
	public static final double BAND_WAVELENGTH = 160;
	/** Wavelength of the patch noise (blocks): patches of a few hundred blocks across. */
	public static final double PATCH_WAVELENGTH = 384;

	/** Half width of the vanilla valleys in weirdness: the vanilla rivers lie where |weirdness| is below it. */
	public static final double VALLEY = 0.05;
	/** Mean width of the riparian band beyond the valley edge (weirdness), about 1–3 river widths on each bank. */
	public static final double RIPARIAN_BAND = 0.07;
	/** Share of the riparian band nearest the water that is the softwood floodplain (willows and poplars). */
	public static final double SOFTWOOD_SHARE = 0.45;
	/** The coast band of continentalness (the beaches and the land just behind them): from, to. */
	public static final double COAST_FROM = -0.19;
	public static final double COAST_TO = -0.11;
	/** Least erosion of the flat wet lowlands (the vanilla swamp band) where the bog woodland grows. */
	public static final double FLAT_EROSION = 0.45;
	/** Humidity of the dry vanilla band (the plains of the dry uplands). */
	public static final double DRY_HUMIDITY = -0.35;
	/** Temperature below which the lowlands are cool (the ash-alder forest instead of the elm-ash and willow-poplar ones). */
	public static final double COOL = -0.15;
	/** Base height (block Y) from which a riparian forest is a gray alder forest of the mountains. */
	public static final int MOUNTAIN_Y = 110;
	/** Base height (block Y) from which a riparian forest of the lowland hosts is an ash-alder forest of the uplands. */
	public static final int UPLAND_Y = 88;
	/** Least base height (block Y) of the dry pine forest on the dry plains (the sandy uplands). */
	public static final int DRY_UPLAND_Y = 76;

	/** The patch noise above which a snowy slope is dwarf pine scrub (round 1 of DR4R: about a third of the slopes). */
	public static final double SLOPE_PATCH = 0.15;

	private VanillaSites() {
	}

	/**
	 * The biome a site forest may take a part of. The constants are fixed in order; new ones go at the end only.
	 */
	public enum Host {
		/** {@code plains}, {@code sunflower_plains}. */
		PLAINS,
		/** The broadleaved forests the mod replaces: {@code forest}, {@code flower_forest}, the birch forests, {@code dark_forest}. */
		BROADLEAF,
		/** The pine forests the mod replaces: {@code taiga}, {@code old_growth_pine_taiga}. */
		PINE,
		/** {@code windswept_hills}, {@code windswept_gravelly_hills} and the windswept forest the mod replaces. */
		WINDSWEPT,
		/** The mountain land: {@code meadow}, {@code grove} and the spruce taigas the mod replaces. */
		MOUNTAIN,
		/** {@code snowy_slopes}: the slopes above the spruces and below the peaks. */
		SLOPE
	}

	/** The host of a vanilla biome that stays (path in the {@code minecraft} namespace), or null. */
	public static @Nullable Host host(String vanillaPath) {
		return switch (vanillaPath) {
			case "plains", "sunflower_plains" -> Host.PLAINS;
			case "windswept_hills", "windswept_gravelly_hills" -> Host.WINDSWEPT;
			case "meadow", "grove" -> Host.MOUNTAIN;
			case "snowy_slopes" -> Host.SLOPE;
			default -> null;
		};
	}

	/** The host of a habitat biome that replaces vanilla forests ({@link VanillaForests#REPLACEMENTS}), or null. */
	public static @Nullable Host host(HabitatBiome replacement) {
		return switch (replacement) {
			case OAK_HORNBEAM_FOREST, MIXED_FOREST, LOWLAND_BEECH_FOREST -> Host.BROADLEAF;
			case MIXED_PINE_FOREST, FRESH_PINE_FOREST -> Host.PINE;
			case MONTANE_BEECH_FOREST -> Host.WINDSWEPT;
			case MONTANE_SPRUCE_FOREST -> Host.MOUNTAIN;
			default -> null;
		};
	}

	/**
	 * The base height of the terrain (block Y) from the depth parameter of the vanilla climate sampled at block Y
	 * {@code y}: the vanilla depth is {@code y_clamped_gradient(-64 → 1.5, 320 → -1.5) + offset}, and the terrain without
	 * its jaggedness lies where the depth is 0, so at Y {@code 128 + 128 · offset} (the global offset −0.50375 is the sea
	 * level, Y 63.52). The peaks rise above it (the jaggedness), which the rules do not need.
	 */
	public static double baseHeight(double depth, int y) {
		double gradient = 1.5 - 3.0 * (Math.clamp(y, -64, 320) + 64) / 384.0;
		return 128 + 128 * (depth - gradient);
	}

	/**
	 * The site forest of a column of a host, or null when the host stays (the rules of minor choice DR4R-g,
	 * docs/research/v11/tory/w1/DR4R.md). In order:
	 * <ol>
	 * <li>the snowy slopes: the dwarf pine scrub on the patches (patch noise above {@value #SLOPE_PATCH}), the rest keeps the
	 * vanilla slopes with their goats and ores;</li>
	 * <li>the riparian band beyond the edge of a vanilla valley (|weirdness| from {@value #VALLEY} to {@value #VALLEY} plus
	 * the band, its width varied by the band noise, inland of the coast): the gray alder forest in the mountains (the
	 * windswept and mountain hosts, or a base height from Y {@value #MOUNTAIN_Y}), the moist pine forest in the pine forests,
	 * the ash-alder forest in the cool lowlands and the uplands (temperature below {@value #COOL} or a base height from Y
	 * {@value #UPLAND_Y}), else the willow-poplar floodplain forest nearest the water and the elm-ash floodplain forest on the
	 * outer terrace;</li>
	 * <li>the coast band behind the beaches (continentalness {@value #COAST_FROM} to about {@value #COAST_TO}): the coastal
	 * crowberry pine forest on the plains and in the lowland forests;</li>
	 * <li>the pine forests: the bog woodland in the flat wet lowlands (erosion from {@value #FLAT_EROSION}) on the wet patches,
	 * the dry pine forest on the dry patches, the moist pine forest on the moist ones;</li>
	 * <li>the plains: the dry pine forest on the dry sandy uplands (humidity below {@value #DRY_HUMIDITY}, base height from Y
	 * {@value #DRY_UPLAND_Y}) on the dry patches, the bog woodland in the cool flat wet lowlands on the wet patches;</li>
	 * <li>the windswept hills and the windswept forest: the upland fir and beech forest on about half of them (the patches).</li>
	 * </ol>
	 *
	 * @param host        the host of the column's biome
	 * @param temperature the vanilla temperature parameter
	 * @param humidity    the vanilla humidity parameter
	 * @param continents  the vanilla continentalness parameter
	 * @param erosion     the vanilla erosion parameter
	 * @param weirdness   the vanilla weirdness parameter
	 * @param baseY       the base height of the terrain ({@link #baseHeight})
	 * @param band        the band noise at the column, roughly in [−1, 1]
	 * @param patch       the patch noise at the column, roughly in [−1, 1]
	 */
	public static @Nullable HabitatBiome site(Host host, double temperature, double humidity, double continents, double erosion,
			double weirdness, double baseY, double band, double patch) {
		if (host == Host.SLOPE) {
			// Round 1: only patches of the slopes (about a third), so that the goats, the emerald ore and the infested stone of
			// the vanilla slopes stay on the rest (the site forest has the habitat feature and spawn lists).
			return patch > SLOPE_PATCH ? HabitatBiome.DWARF_PINE_SCRUB : null;
		}
		double beyond = Math.abs(weirdness) - VALLEY;
		double width = RIPARIAN_BAND * (1 + 0.4 * band);
		if (beyond >= 0 && beyond < width && continents >= COAST_FROM) {
			if (host == Host.WINDSWEPT || host == Host.MOUNTAIN || baseY >= MOUNTAIN_Y) {
				return HabitatBiome.GRAY_ALDER_FOREST;
			}
			if (host == Host.PINE) {
				return HabitatBiome.MOIST_PINE_FOREST;
			}
			if (temperature < COOL || baseY >= UPLAND_Y) {
				return HabitatBiome.ASH_ALDER_FOREST;
			}
			return beyond < SOFTWOOD_SHARE * width ? HabitatBiome.WILLOW_POPLAR_FOREST : HabitatBiome.ELM_ASH_FOREST;
		}
		boolean lowland = host == Host.PLAINS || host == Host.BROADLEAF || host == Host.PINE;
		if (lowland && continents >= COAST_FROM && continents < COAST_TO + 0.03 * band) {
			return HabitatBiome.COASTAL_PINE_FOREST;
		}
		return switch (host) {
			case PINE -> erosion >= FLAT_EROSION && patch > 0 ? HabitatBiome.BOG_WOODLAND
					: patch < -0.3 ? HabitatBiome.DRY_PINE_FOREST : patch > 0.45 ? HabitatBiome.MOIST_PINE_FOREST : null;
			case PLAINS -> humidity < DRY_HUMIDITY && baseY >= DRY_UPLAND_Y && patch < -0.1 ? HabitatBiome.DRY_PINE_FOREST
					: temperature < COOL && erosion >= FLAT_EROSION && patch > 0.3 ? HabitatBiome.BOG_WOODLAND : null;
			case WINDSWEPT -> patch > -0.1 ? HabitatBiome.UPLAND_FIR_FOREST : null;
			default -> null;
		};
	}
}
