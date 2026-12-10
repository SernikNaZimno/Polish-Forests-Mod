package pl.polishforests.worldgen.tree;

import java.util.Locale;

/**
 * Age class of a stand ({@link StandMap}, decision PW-4 b, docs/04-pionowy-wycinek.md): the three classes of the lite stand
 * map and (step DR3 of docs/05-m3-drzewa.md, appended) the three young stages of a managed stand: the clearcut, the
 * plantation in rows and the thicket. Pure worldgen data, not stored in saved worlds; the constants are only appended to.
 *
 * <p>The tree planner, the crown territories and the dead wood know the three classes of grown trees only ({@link #grown}):
 * a young stage is a separate answer of the stand map ({@link StandMap#youngStage}), and {@link StandMap#ageClass} keeps the
 * class of the grown stand (the previous stand of a young stage, so the trees of the other stands stay as they were).
 */
public enum AgeClass {
	/** Pole stage (drągowina): dense, slender trees with small crowns. */
	POLE_STAGE,
	/** Mature stand (drzewostan dojrzały). */
	MATURE,
	/** Old growth (starodrzew): the largest crowns. */
	OLD_GROWTH,
	/** Step DR3: a fresh clearcut (zrąb): stumps, branch piles, groups of old trees kept. */
	CLEARCUT,
	/** Step DR3: a plantation (uprawa): young trees of 1–3 blocks in straight rows. */
	PLANTATION,
	/** Step DR3: a thicket (młodnik): dense young trees of 3–8 blocks, closed canopy. */
	THICKET;

	private static final AgeClass[] GROWN = {POLE_STAGE, MATURE, OLD_GROWTH};
	private static final AgeClass[] YOUNG = {CLEARCUT, PLANTATION, THICKET};

	/** The age classes of grown trees, in order (the classes of the tree planner and of the stand profiles). */
	public static AgeClass[] grown() {
		return GROWN.clone();
	}

	/** Step DR3: the young stages of a managed stand, in order. */
	public static AgeClass[] young() {
		return YOUNG.clone();
	}

	/** Step DR3: whether this is a young stage (a clearcut, a plantation or a thicket). */
	public boolean isYoung() {
		return ordinal() >= CLEARCUT.ordinal();
	}

	/** The lower-case id (the commands, the language keys {@code polishforests.age.<id>}). */
	public String id() {
		return name().toLowerCase(Locale.ROOT);
	}

	/** The age class of an id ({@link #id}), or null. */
	public static @org.jspecify.annotations.Nullable AgeClass byId(String id) {
		for (AgeClass a : values()) {
			if (a.id().equals(id)) {
				return a;
			}
		}
		return null;
	}
}
