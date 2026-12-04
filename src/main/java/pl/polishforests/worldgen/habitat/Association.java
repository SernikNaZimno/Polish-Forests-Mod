package pl.polishforests.worldgen.habitat;

/**
 * Variant within a biome (association, subassociation, form): a habitat field read by the tree stand
 * and ground layer palettes (M3, M4) and by fauna. At most 32 entries; the order is fixed, new ones go at the end only.
 */
public enum Association {
	TYPICAL,
	/** White willow riparian forest, Salicetum albae. */
	SALICETUM_ALBAE,
	/** White poplar riparian forest, Populetum albae. */
	POPULETUM_ALBAE,
	/** Submontane ash riparian forest, Carici remotae-Fraxinetum. */
	CARICI_REMOTAE_FRAXINETUM,
	/** Spring-fed riparian forest (cardaminetosum amarae). */
	SPRING_FED,
	/** Spring fen (swamp alder wood, Caltho laetae-Alnetum). */
	SPRING_FEN,
	/** Sycamore ravine forest on steep rubble (Lunario-Aceretum). */
	SYCAMORE_RAVINE_FOREST,
	/** Tall-herb communities in gullies of the upper montane belt. */
	GULLY_TALL_HERBS,
	/** Lower montane fir-spruce forest, Abieti-Piceetum. */
	ABIETI_PICEETUM,
	/** Acidophilous form (beech forests on poor sites). */
	ACIDOPHILOUS,
	/** Stunted crowberry pine forest (wind belt). */
	STUNTED,
	/** Shingle beach below a cliff. */
	SHINGLE,
	/** Windswept forest behind the cliff edge. */
	WINDSWEPT,
	/** Slope oak-hornbeam forest on a valley side. */
	SLOPE,
	/** Willow carr and alder carr by an oxbow lake. */
	OXBOW_LAKE,
	/** Pine forest on a spit or by a lagoon. */
	SPIT,
	/** Lobelia lake (oligotrophic, outwash plain). */
	LOBELIA_LAKE,
	/** Backswamp on the floor of a large valley. */
	BACKSWAMP,
	/**
	 * Step TT3: the alpine grassland of the Tatra granite and gneiss (Oreochloo distichae-Juncetum trifidi): the
	 * three-leaved rush, rusty in autumn, and the two-rowed oreochloa.
	 */
	ALPINE_SILICATE,
	/**
	 * Step TT3: the alpine grassland of the Tatra limestone and dolomite (Seslerion tatrae, Festucetum versicoloris): the
	 * Tatra moor-grass, the variegated fescue, the edelweiss and the gentians.
	 */
	ALPINE_CALCAREOUS,
	/** Step TT3: snowbeds (wyleżyska) in the north-facing hollows of the alpine belt: the least willow and mosses. */
	SNOWBED,
	/** Step TT3: rock grasslands (murawy naskalne) of the steep slopes and the pinnacles: tufts in the crevices, lichens. */
	ROCK_GRASSLAND,
	/** Step TT3: the upper montane spruce forest on the Tatra limestone (Polysticho-Piceetum). */
	POLYSTICHO_PICEETUM,
	/**
	 * Step TT4: the stone pine series of the Tatra granite and gneiss. In the montane spruce forest the spruce-stone pine
	 * forest of the upper part of the upper regiel (Pino cembrae-Piceetum: spruce 40-60%, stone pine 20-40%, larch 5-20%,
	 * rowan); in the dwarf pine scrub its lower part with single stone pines among the dwarf pines.
	 */
	PINO_CEMBRAE_PICEETUM,
	/**
	 * Step TT4: the Tatra regiel on granite and gneiss on the sunny (south-facing) slopes, in patches, with the European
	 * larch as an admixture: in the lower regiel the fir-spruce forest, in the upper regiel the spruce forest with larch.
	 */
	LARCH_SLOPE,
	/**
	 * Step DR4-lite: a copse of the open land of the world type "Default + Polish Forests" (a small group of trees on the
	 * vanilla plains and meadows, in rounded patches); never in a "Poland" world.
	 */
	FIELD_COPSE,
	/**
	 * Step DR4-lite: the spruces of the vanilla grove in the world type "Default + Polish Forests" (the planner's spruces in
	 * place of the vanilla ones, the biome and its snowy ground stay); never in a "Poland" world.
	 */
	GROVE_SPRUCES;

	private static final Association[] VALUES = values();

	public static Association of(int ordinal) {
		return VALUES[ordinal];
	}
}
