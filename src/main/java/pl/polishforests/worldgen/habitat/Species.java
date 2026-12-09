package pl.polishforests.worldgen.habitat;

/**
 * Tree and shrub species: placed feature identifiers {@code polishforests:tree/<id>} (the procedural tree of the tree
 * planner, step V9; only for the species with a planner shape) and {@code polishforests:shrub/<id>} (§8.4) and range rules
 * ({@link SpeciesRanges}); the traits of a species are in {@code SpeciesTraits} (step DR2, rule ZM-8). The placeholder
 * trees of M2 ({@code tree_substitute/<id>}, decision PW-3) left the palettes in step F7 and their path with step DR2
 * (M3-26).
 * Four species have a flag in the habitat code (4 bits): beech, fir, native spruce and hornbeam. New constants only at
 * the end.
 */
public enum Species {
	SCOTS_PINE("scots_pine", false, -1),
	SPRUCE("spruce", false, 2),
	FIR("fir", false, 1),
	BIRCH("birch", false, -1),
	OAK("oak", false, -1),
	BEECH("beech", false, 0),
	HORNBEAM("hornbeam", false, 3),
	LINDEN("linden", false, -1),
	ASH("ash", false, -1),
	ELM("elm", false, -1),
	NORWAY_MAPLE("norway_maple", false, -1),
	SYCAMORE_MAPLE("sycamore_maple", false, -1),
	BLACK_ALDER("black_alder", false, -1),
	GRAY_ALDER("gray_alder", false, -1),
	WHITE_WILLOW("white_willow", false, -1),
	POPLAR("poplar", false, -1),
	ROWAN("rowan", false, -1),
	/** Sessile oak (range separate from pedunculate oak; used from M3). */
	SESSILE_OAK("sessile_oak", false, -1),
	LARCH("larch", false, -1),
	YEW("yew", false, -1),
	DWARF_MOUNTAIN_PINE("dwarf_mountain_pine", true, -1),
	OSIER("osier", true, -1),
	HAZEL("hazel", true, -1),
	JUNIPER("juniper", true, -1),
	IVY("ivy", true, -1),
	/** Alder buckthorn, Frangula alnus (the shrub layer of the pine forests, step V9). */
	ALDER_BUCKTHORN("alder_buckthorn", true, -1),
	/** Bird cherry, Prunus padus (the shrub layer and a2 of the ash-alder and alder forests, step F2). */
	BIRD_CHERRY("bird_cherry", true, -1),
	/** Swiss stone pine, Pinus cembra (the spruce-stone pine forest of the upper Tatra regiel and single trees in the dwarf pine, step TT4). */
	STONE_PINE("stone_pine", false, -1),
	/** Aspen, Populus tremula (step DR2 of docs/05-m3-drzewa.md: the pioneer of the edges and gaps in clonal groups). */
	ASPEN("aspen", false, -1);

	/** Species flags in the habitat code: bit 0 beech, 1 fir, 2 native spruce, 3 hornbeam. */
	public static final int FLAG_BEECH = 1;
	public static final int FLAG_FIR = 1 << 1;
	public static final int FLAG_SPRUCE = 1 << 2;
	public static final int FLAG_HORNBEAM = 1 << 3;

	private final String id;
	private final boolean shrub;
	private final int flagBit;

	Species(String id, boolean shrub, int flagBit) {
		this.id = id;
		this.shrub = shrub;
		this.flagBit = flagBit;
	}

	public String id() {
		return id;
	}

	/** Whether the species is a shrub ({@code shrub/<id>}). */
	public boolean shrub() {
		return shrub;
	}

	/** Placed feature path: {@code tree/<id>} or {@code shrub/<id>}. */
	public String path() {
		return (shrub ? "shrub/" : "tree/") + id;
	}

	/** Flag mask in the habitat code, or 0 when the species has no flag. */
	public int flag() {
		return flagBit < 0 ? 0 : 1 << flagBit;
	}
}
