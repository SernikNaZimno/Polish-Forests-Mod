package pl.polishforests.worldgen.tree;

import java.util.Locale;
import org.jspecify.annotations.Nullable;
import pl.polishforests.worldgen.habitat.HabitatBiome;

/**
 * The composition type of a managed stand (step DR1 of docs/05-m3-drzewa.md, decision M3-12): the stands of a managed
 * forest are not all of the composition of its site (the "basic" stand, the palette's managed canopy); some are birch
 * stands (both vegetation modes) and, in the present-day mode only, pine stands on broadleaved sites (pinetization) and
 * planted spruce stands outside the native range of the spruce (picetization) [S R-eko §2.6, §4.4]. Pure worldgen data,
 * not stored in saved worlds; new constants only at the end (rule ZM-2).
 *
 * <p>The type of a stand is a pure function of the world: a uniform draw of the stand
 * ({@link ForestStandMap#compositionDraw}, salt {@value ForestStandMap#COMPOSITION_SALT}) against the shares of the
 * forest of the column ({@link #shares}), in the order of the constants, each type taking its band of the draw. A band of
 * a type that cannot grow at the column (the present-day types in the natural mode, the planted spruce within the spruce
 * range) is not handed to another type: its stands stay basic, so the share of every other type is the same in both
 * modes and the stands of the basic type are those of the build before DR1 wherever no type is drawn. The stand borders,
 * with their ramp mixing column by column (ZW-6, Z10), are the borders of the types.
 */
public enum StandComposition {
	/** The composition of the site: the palette's managed canopy (the stands of the build before DR1). */
	BASIC("basic", false, false),
	/** Birch stand: birch 50–80%, pine 10–30%, spruce 0–30% in the north-east [S R-eko §2.6]. */
	BIRCH("birch", false, false),
	/** Pine stand on a broadleaved or mixed broadleaved site (pinetization; present-day mode only) [S R-eko §4.4]. */
	PINE_PLANTED("pine_planted", true, false),
	/** Planted spruce stand outside the native range of the spruce (picetization; present-day mode only) [S R-eko §4.4]. */
	SPRUCE_PLANTED("spruce_planted", true, true);

	private final String id;
	private final boolean presentDayOnly;
	private final boolean outsideSpruceRange;

	StandComposition(String id, boolean presentDayOnly, boolean outsideSpruceRange) {
		this.id = id;
		this.presentDayOnly = presentDayOnly;
		this.outsideSpruceRange = outsideSpruceRange;
	}

	/** The identifier of the type (palettes, {@code /polishforests find stand <id>}). */
	public String id() {
		return id;
	}

	/** Whether the type grows only in the present-day mode ("dzisiejsza Polska"). */
	public boolean presentDayOnly() {
		return presentDayOnly;
	}

	/** Whether the type grows only outside the native range of the spruce (columns without the spruce flag). */
	public boolean outsideSpruceRange() {
		return outsideSpruceRange;
	}

	/** The type of an identifier, or null. */
	public static @Nullable StandComposition byId(String id) {
		String key = id.toLowerCase(Locale.ROOT);
		for (StandComposition c : values()) {
			if (c.id.equals(key)) {
				return c;
			}
		}
		return null;
	}

	/** Birch stands: share of the managed stands of the pine and mixed forests (8–10% [S R-eko §2.6]). */
	public static final double BIRCH_SHARE = 0.09;
	/** Pine stands: share of the managed stands of the mixed forest and the oak-hornbeam forest (20–30% [S R-eko §4.4]). */
	public static final double PINE_PLANTED_SHARE = 0.25;
	/** Planted spruce stands: share of the managed stands of the mixed pine-oak and the mixed forest (5–10% [S R-eko §4.4]). */
	public static final double SPRUCE_PLANTED_SHARE = 0.08;

	/**
	 * The shares of the types in the managed stands of a forest, by ordinal ({@link #BASIC} 0: the rest); a forest without
	 * types: all 0. Rule ZM-9: the shares without a source in one place.
	 */
	public static double share(@Nullable HabitatBiome forest, StandComposition type) {
		if (forest == null) {
			return 0;
		}
		return switch (type) {
			case BASIC -> 0;
			case BIRCH -> switch (forest) {
				case FRESH_PINE_FOREST, MIXED_PINE_FOREST, MIXED_FOREST, MOIST_PINE_FOREST -> BIRCH_SHARE;
				default -> 0;
			};
			case PINE_PLANTED -> forest == HabitatBiome.MIXED_FOREST || forest == HabitatBiome.OAK_HORNBEAM_FOREST
					? PINE_PLANTED_SHARE : 0;
			case SPRUCE_PLANTED -> forest == HabitatBiome.MIXED_PINE_FOREST || forest == HabitatBiome.MIXED_FOREST
					? SPRUCE_PLANTED_SHARE : 0;
		};
	}

	/** Whether any type other than the basic one grows in the managed stands of a forest. */
	public static boolean any(@Nullable HabitatBiome forest) {
		for (StandComposition c : values()) {
			if (share(forest, c) > 0) {
				return true;
			}
		}
		return false;
	}

	/**
	 * The type of a managed stand of a forest from its draw in [0, 1): the band of the draw in the order of the constants;
	 * a band of a type that cannot grow at the column (the mode, the spruce range) and the rest of the draw: {@link #BASIC}.
	 *
	 * @param draw        the stand's composition draw ({@link ForestStandMap#compositionDraw})
	 * @param forest      the forest of the column
	 * @param presentDay  whether the world is in the present-day mode
	 * @param spruceRange whether the column lies within the native range of the spruce (its habitat code has the flag)
	 */
	public static StandComposition of(double draw, @Nullable HabitatBiome forest, boolean presentDay, boolean spruceRange) {
		double from = 0;
		for (StandComposition c : values()) {
			double share = share(forest, c);
			if (share <= 0) {
				continue;
			}
			if (draw >= from && draw < from + share) {
				boolean grows = (!c.presentDayOnly || presentDay) && (!c.outsideSpruceRange || !spruceRange);
				return grows ? c : BASIC;
			}
			from += share;
		}
		return BASIC;
	}
}
