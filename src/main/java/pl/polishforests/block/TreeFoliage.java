package pl.polishforests.block;

import pl.polishforests.worldgen.habitat.Species;
import pl.polishforests.worldgen.tree.SpeciesTraits;

/**
 * The leaf block and the sapling of every species of the vertical slice (step V7 of docs/04-pionowy-wycinek.md, §1.1
 * and decision D2 (b)): {@code polishforests:<species>_leaves} ({@link SpeciesLeavesBlock}), the sapling
 * {@code polishforests:<species>_sapling} ({@link SpeciesSaplingBlock}) and its flower pot
 * {@code polishforests:potted_<species>_sapling}. The ids go into the saved worlds and are frozen after checkpoint CP-B
 * by the registry snapshot test; new species only at the end.
 *
 * <p>Textures (D2, V7): the Scots pine has its own needles and sapling, the broadleaf species share the own broadleaf
 * leaves texture (their color curves tell them apart) and have their own saplings; birch and spruce take the vanilla
 * leaves textures by id, and oak, birch and spruce the vanilla sapling textures by id (no copy of the files).
 */
public enum TreeFoliage {
	SCOTS_PINE(Species.SCOTS_PINE, "Scots Pine", "sosny zwyczajnej"),
	SPRUCE(Species.SPRUCE, "Norway Spruce", "świerka pospolitego"),
	BIRCH(Species.BIRCH, "Birch", "brzozy"),
	OAK(Species.OAK, "Pedunculate Oak", "dębu szypułkowego"),
	HORNBEAM(Species.HORNBEAM, "Hornbeam", "grabu zwyczajnego"),
	LINDEN(Species.LINDEN, "Small-leaved Linden", "lipy drobnolistnej"),
	BEECH(Species.BEECH, "European Beech", "buka zwyczajnego"),
	ASH(Species.ASH, "European Ash", "jesionu wyniosłego"),
	NORWAY_MAPLE(Species.NORWAY_MAPLE, "Norway Maple", "klonu zwyczajnego"),
	/** Step F2. */
	BLACK_ALDER(Species.BLACK_ALDER, "Black Alder", "olszy czarnej"),
	/** Step F2. */
	ELM(Species.ELM, "Elm", "wiązu"),
	/** Step F2: the leaves and sapling of the bird cherry shrub (its sapling grows into the shrub, not a planner tree). */
	BIRD_CHERRY(Species.BIRD_CHERRY, "Bird Cherry", "czeremchy zwyczajnej"),
	/** Step F3: the needles of the silver fir (evergreen, dark green above with two pale bands below). */
	FIR(Species.FIR, "Silver Fir", "jodły pospolitej"),
	/** Step F3. */
	SYCAMORE_MAPLE(Species.SYCAMORE_MAPLE, "Sycamore Maple", "jaworu"),
	/** Step F5: narrow lanceolate leaves, silvery white beneath (the silky hairs of Salix alba). */
	WHITE_WILLOW(Species.WHITE_WILLOW, "White Willow", "wierzby białej"),
	/** Step F5: the triangular to rhombic leaves of the floodplain poplar (one species until M3). */
	POPLAR(Species.POPLAR, "Poplar", "topoli"),
	/** Step F5: the leaves and sapling of the osier shrub (Salix viminalis, S. triandra; its sapling grows into the shrub). */
	OSIER(Species.OSIER, "Osier", "wikliny"),
	/** Step F6: the dull, gray green, lobed-serrate leaves of the gray alder, gray and hairy beneath. */
	GRAY_ALDER(Species.GRAY_ALDER, "Gray Alder", "olszy szarej"),
	/** Step F6: the pinnate leaves of the rowan (11-19 leaflets) and, from August, its orange-red fruit clusters. */
	ROWAN(Species.ROWAN, "Rowan", "jarzębu pospolitego"),
	/**
	 * Step F6: the needles of the dwarf mountain pine (in pairs, 3-8 cm, dark green, dense tufts at the raised shoot ends);
	 * the leaves and sapling of the creeping shrub (its sapling grows into the shrub).
	 */
	DWARF_MOUNTAIN_PINE(Species.DWARF_MOUNTAIN_PINE, "Dwarf Mountain Pine", "kosodrzewiny"),
	/** Step TT4: the needles of the Swiss stone pine (in fives, 5-12 cm, stiff, dark blue-green, dense brush-like tufts). */
	STONE_PINE(Species.STONE_PINE, "Stone Pine", "limby"),
	/**
	 * Step TT4: the needles of the European larch (soft, 2-3 cm, in clusters of 20-40 on short shoots), light green in
	 * spring, golden yellow in autumn, shed for the winter (the bare twigs of the leafless window).
	 */
	LARCH(Species.LARCH, "Larch", "modrzewia europejskiego"),
	/**
	 * Step DR2: the round, finely toothed leaves of the aspen on long flattened stalks (they tremble in the slightest
	 * wind), yellow to red-orange in autumn.
	 */
	ASPEN(Species.ASPEN, "Aspen", "osiki"),
	/**
	 * Step DR2: the leaves of the sessile oak (longer stalked, evenly lobed, crowded at the shoot tips), brown in autumn
	 * and kept dry over the winter by the young trees (marcescence as the pedunculate oak's).
	 */
	SESSILE_OAK(Species.SESSILE_OAK, "Sessile Oak", "dębu bezszypułkowego");

	private final Species species;
	private final String englishName;
	private final String polishGenitive;

	TreeFoliage(Species species, String englishName, String polishGenitive) {
		this.species = species;
		this.englishName = englishName;
		this.polishGenitive = polishGenitive;
	}

	public Species species() {
		return species;
	}

	public String leavesId() {
		return species.id() + "_leaves";
	}

	public String saplingId() {
		return species.id() + "_sapling";
	}

	public String pottedId() {
		return "potted_" + saplingId();
	}

	/** The configured feature the sapling grows into: {@code polishforests:sapling/<species>}. */
	public String featurePath() {
		return "sapling/" + species.id();
	}

	/** The configured feature of a size of the sapling's tree (step S1): {@code polishforests:sapling/<species>[/<size>]}. */
	public String featurePath(SaplingSize size) {
		return size.featurePath(species.id());
	}

	/** A shrub (step F2: the bird cherry): its sapling grows into the shrub's feature, not a tree of the planner. */
	public boolean shrub() {
		return species.shrub();
	}

	/**
	 * Needle-leaved: the Scots pine, the Norway spruce, (step F3) the silver fir, (step F6) the dwarf mountain pine and
	 * (step TT4) the Swiss stone pine and the European larch ({@link SpeciesTraits#conifer}, step DR2).
	 */
	public boolean conifer() {
		return SpeciesTraits.of(species).conifer();
	}

	/**
	 * Keeps its needles through the winter: every conifer except the larch (step TT4), which sheds them and shows its bare
	 * twigs in the leafless window like a broadleaf tree ({@link SpeciesTraits#evergreen}).
	 */
	public boolean evergreen() {
		return SpeciesTraits.of(species).evergreen();
	}

	/**
	 * Keeps dead leaves over the winter on young trees and lower crowns: oak, hornbeam, beech ({@link MarcescentLeavesBlock},
	 * {@link SpeciesTraits#marcescent}).
	 */
	public boolean marcescent() {
		return SpeciesTraits.of(species).marcescent();
	}

	public String englishName() {
		return englishName;
	}

	/** The species name in the Polish genitive ("liście dębu szypułkowego"). */
	public String polishGenitive() {
		return polishGenitive;
	}

	/** The foliage of a species, or null for a species without a leaf block. */
	public static TreeFoliage of(Species species) {
		for (TreeFoliage f : values()) {
			if (f.species == species) {
				return f;
			}
		}
		return null;
	}
}
