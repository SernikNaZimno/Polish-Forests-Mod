package pl.polishforests.worldgen.tree;

/**
 * Lite stand map (decision PW-4 b, docs/04-pionowy-wycinek.md step V9): stands of 2–30 ha·k² with a managed or natural
 * flag (slider D9), an age class and, in natural stands only, canopy gaps of 18–45 blocks. A pure function of the world
 * seed and the position, without habitat codes, so every chunk sees the same stands (rule ZW-1); the crown territories
 * ({@link CrownTerritories}) depend on it for this reason.
 *
 * <p>Step V5 defined the interface and a uniform map ({@link #uniform}); the real map of the world is
 * {@link ForestStandMap} (step V9, its own salts {@code feature.stand.*}, rule ZW-2).
 */
public interface StandMap {
	/** Age class of the stand at column (x, z). */
	AgeClass ageClass(int x, int z);

	/** Whether the stand at column (x, z) is natural (otherwise managed). */
	boolean natural(int x, int z);

	/** Whether column (x, z) lies in a canopy gap (only in natural stands). */
	boolean canopyGap(int x, int z);

	/**
	 * How deep column (x, z) lies inside a canopy gap (blocks to its outline; 0 or less outside a gap). By default 1 in a
	 * gap and 0 elsewhere.
	 */
	default double gapDepth(int x, int z) {
		return canopyGap(x, z) ? 1 : 0;
	}

	/**
	 * Step DR1 of docs/05-m3-drzewa.md: the composition type of the stand at column (x, z) under the habitat code of the
	 * column ({@link StandComposition}; a natural stand and a forest without types: {@link StandComposition#BASIC}). By
	 * default basic everywhere (tree previews, tests).
	 */
	default StandComposition composition(int x, int z, int code) {
		return StandComposition.BASIC;
	}

	/**
	 * Step DR1: the admixture draw of the stand at column (x, z) in [0, 1): the share of an admixture of the palette
	 * (the larch) in the stand is {@code share · (1 + draw) / 2}, so the stands differ in it. By default one half.
	 */
	default double admixtureDraw(int x, int z) {
		return 0.5;
	}

	/**
	 * Step DR3 of docs/05-m3-drzewa.md: the young stage of the managed stand at column (x, z) ({@link AgeClass#CLEARCUT},
	 * {@link AgeClass#PLANTATION}, {@link AgeClass#THICKET}), or null for a stand of grown trees. {@link #ageClass} stays the
	 * class of the grown stand (the stand before the felling), so the trees of the other stands do not change. By default
	 * none.
	 */
	default @org.jspecify.annotations.Nullable AgeClass youngStage(int x, int z) {
		return null;
	}

	/** Step DR3: the age class of the stand at column (x, z) with its young stage ({@link #youngStage}, else {@link #ageClass}). */
	default AgeClass stage(int x, int z) {
		AgeClass young = youngStage(x, z);
		return young != null ? young : ageClass(x, z);
	}

	/**
	 * Step DR3: whether a young stage may lie in the area of columns [minX, maxX] × [minZ, maxZ] (false only where surely
	 * none; the tree stand then skips the young stages of the chunk). By default none.
	 */
	default boolean youngNear(int minX, int minZ, int maxX, int maxZ) {
		return false;
	}

	/** Step DR3: a number identifying the stand at column (x, z) (its site; by default one stand everywhere). */
	default long standKey(int x, int z) {
		return 0;
	}

	/**
	 * Step DR3: the site point {x, z} of the stand at column (x, z) (the groups of old trees of a clearcut stand around it),
	 * or null (no groups).
	 */
	default double @org.jspecify.annotations.Nullable [] standSite(int x, int z) {
		return null;
	}

	/** One stand everywhere, without gaps (tree previews, tests). */
	static StandMap uniform(AgeClass age, boolean natural) {
		return new StandMap() {
			@Override
			public AgeClass ageClass(int x, int z) {
				return age;
			}

			@Override
			public boolean natural(int x, int z) {
				return natural;
			}

			@Override
			public boolean canopyGap(int x, int z) {
				return false;
			}
		};
	}
}
