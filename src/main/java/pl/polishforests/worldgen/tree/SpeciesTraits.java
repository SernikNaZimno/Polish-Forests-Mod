package pl.polishforests.worldgen.tree;

import java.util.EnumMap;
import java.util.Map;

import org.jspecify.annotations.Nullable;

import pl.polishforests.worldgen.habitat.Species;

/**
 * Step DR2 of docs/05-m3-drzewa.md (rule ZM-8, DP-10): the traits of a species in one place. Before DR2 they were spread
 * over the code as {@code species == X} checks and switches (the needles of {@code TreeFoliage}, the conifers of the dead
 * wood and of the census, the stool shoots, the low fork, the understory tree and the long crown of {@link SpeciesShape},
 * the marcescence chances of {@code ProceduralTreeFeature}, the ways of dying and the break heights of {@link DeadwoodPlan},
 * the fruit of {@code TreeFruit}); a new trait of a species goes here and nowhere else ({@code SpeciesTraitsTest} keeps
 * the count of such checks outside this table from rising). Every constant of {@link Species} has an entry, shrubs too.
 *
 * <p>The values are exactly those of the code before DR2 (the generated world is the same block for block); the aspen
 * (step DR2) is the first species written only here.
 */
public final class SpeciesTraits {
	/**
	 * The marcescence of a species (step Z2): the chance that a pole-stage tree keeps dead leaves over the winter and the
	 * share of its crown (from the lowest leaf up) that keeps them, and the chance for a mature or old canopy tree (whose
	 * lowest {@link #CANOPY_SHARE} of the crown keeps them).
	 */
	public record Marcescence(double poleChance, double poleShare, double canopyChance) {
		/** The share of the crown of a canopy tree that keeps dead leaves (step Z2). */
		public static final double CANOPY_SHARE = 0.15;
	}

	/** The ways of dying of a natural stand without an entry of its own: lying log, snag, broken tree, windthrow [S]. */
	private static final double[] DEFAULT_DEATH = {0.60, 0.15, 0.15, 0.10};
	/** The break height of a snag without an entry of its own, a share of the tree's height (low, high). */
	private static final double[] DEFAULT_BREAK = {0.3, 0.65};

	private final boolean conifer;
	private final boolean evergreen;
	private final @Nullable Marcescence marcescence;
	private final double stoolChance;
	private final boolean lowFork;
	private final boolean understory;
	private final boolean longCrown;
	private final boolean fruiting;
	private final boolean suckers;
	private final double[] deathForms;
	private final double[] snagBreak;
	private final boolean stagHead;

	private SpeciesTraits(Builder b) {
		this.conifer = b.conifer;
		this.evergreen = b.evergreen;
		this.marcescence = b.marcescence;
		this.stoolChance = b.stoolChance;
		this.lowFork = b.lowFork;
		this.understory = b.understory;
		this.longCrown = b.longCrown;
		this.fruiting = b.fruiting;
		this.suckers = b.suckers;
		this.deathForms = b.deathForms;
		this.snagBreak = b.snagBreak;
		this.stagHead = b.stagHead;
	}

	private static final Map<Species, SpeciesTraits> TRAITS = new EnumMap<>(Species.class);

	static {
		// Needle-leaved trees (the Scots pine's dying after research-ekologia §5: snags and windthrows of the dry sand).
		put(Species.SCOTS_PINE, evergreenConifer().death(0.40, 0.25, 0.22, 0.13).snagBreak(0.35, 0.8));
		// Spruce windthrows and bark beetle snags.
		put(Species.SPRUCE, evergreenConifer().death(0.30, 0.30, 0.05, 0.35).snagBreak(0.5, 0.9));
		// Step F3: the fir dies standing (the fir dieback) and is thrown less often than the spruce (its tap root).
		put(Species.FIR, evergreenConifer().death(0.35, 0.35, 0.12, 0.18).snagBreak(0.5, 0.9));
		// Step TT4: the larch, the only conifer that sheds its needles; deep-rooted, it dies standing or breaks.
		put(Species.LARCH, new Builder().conifer(true).death(0.40, 0.30, 0.20, 0.10).snagBreak(0.5, 0.9));
		put(Species.YEW, evergreenConifer());
		// Step TT4: the stone pine dies standing (old snags, broken tops of the timberline) and is rarely thrown; its broken
		// tops of the snow and the wind low in its long crown; a canopy tree with a crown down into the subcanopy.
		put(Species.STONE_PINE, evergreenConifer().death(0.30, 0.38, 0.25, 0.07).snagBreak(0.35, 0.75).longCrown());
		put(Species.DWARF_MOUNTAIN_PINE, evergreenConifer());
		put(Species.JUNIPER, evergreenConifer());
		// Broad-leaved trees. Oak and ash: snags that stand long, stag-headed, broken above the crown base among the limbs.
		put(Species.OAK, new Builder().marcescence(0.5, 0.4, 0.0).death(0.45, 0.30, 0.17, 0.08).snagBreak(0.6, 0.85).stagHead());
		put(Species.ASH, new Builder().death(0.40, 0.35, 0.17, 0.08).snagBreak(0.6, 0.85).stagHead());
		// Juvenile marcescence of hornbeam and beech (3 of 4 pole-stage trees), the lower crown of 1 of 4 canopy beeches.
		put(Species.HORNBEAM, new Builder().marcescence(0.75, 0.6, 0.0));
		put(Species.BEECH, new Builder().marcescence(0.75, 0.6, 0.25).death(0.45, 0.10, 0.30, 0.15));
		put(Species.BIRCH, new Builder().death(0.40, 0.20, 0.35, 0.05).snagBreak(0.25, 0.5));
		put(Species.LINDEN, new Builder());
		put(Species.NORWAY_MAPLE, new Builder().death(0.55, 0.20, 0.15, 0.10));
		// Step F2: the black alder of two or three stems from a stool in 30% of the trees, breaks and rots standing in the
		// wet carr; elms die standing of the Dutch elm disease.
		put(Species.BLACK_ALDER, new Builder().stool(0.3).death(0.45, 0.25, 0.20, 0.10));
		put(Species.ELM, new Builder().death(0.35, 0.40, 0.15, 0.10).snagBreak(0.5, 0.8));
		// Step F3: the sycamore mostly falls whole on the scree.
		put(Species.SYCAMORE_MAPLE, new Builder().death(0.50, 0.20, 0.18, 0.12));
		// Step F5: the white willow, of two or three stems from the base in 25% of the trees, forks low; its brittle wood
		// breaks low at the fork and the floods throw it; the poplar breaks along its long bole or falls whole.
		put(Species.WHITE_WILLOW, new Builder().stool(0.25).lowFork().death(0.35, 0.10, 0.27, 0.28).snagBreak(0.2, 0.5));
		put(Species.POPLAR, new Builder().death(0.45, 0.18, 0.25, 0.12).snagBreak(0.35, 0.7));
		// Step F6: the gray alder, of stems from the stool and root suckers in a third of the trees, breaks and rots standing;
		// the rowan, a tree of the lower layers with fruit, breaks under the snow and falls whole.
		put(Species.GRAY_ALDER, new Builder().stool(0.35).death(0.40, 0.25, 0.22, 0.13));
		put(Species.ROWAN, new Builder().understory().fruiting().death(0.50, 0.15, 0.25, 0.10));
		// Step DR2: the sessile oak as the pedunculate oak (the juvenile marcescence, long-standing snags, stag-headed).
		put(Species.SESSILE_OAK, new Builder().marcescence(0.5, 0.4, 0.0).death(0.45, 0.30, 0.17, 0.08).snagBreak(0.6, 0.85)
				.stagHead());
		// Shrubs (broad-leaved, deciduous).
		put(Species.OSIER, new Builder());
		put(Species.HAZEL, new Builder());
		put(Species.IVY, new Builder());
		put(Species.ALDER_BUCKTHORN, new Builder());
		put(Species.BIRD_CHERRY, new Builder());
		// Step DR2: the aspen, a short-lived pioneer (60-90 years) whose soft wood rots from the heart (Phellinus tremulae):
		// most old aspens break along the bole or die standing, few are thrown (a wide, shallow root system with sinkers);
		// it spreads by root suckers into clonal groups of separate stems (the stand planner, stage 2 of DR2), not by stool
		// shoots of one tree [S after research-ekologia §3.2].
		put(Species.ASPEN, new Builder().suckers().death(0.40, 0.20, 0.30, 0.10).snagBreak(0.3, 0.7));
	}

	private static Builder evergreenConifer() {
		return new Builder().conifer(true).evergreen();
	}

	private static void put(Species s, Builder b) {
		if (TRAITS.put(s, new SpeciesTraits(b)) != null) {
			throw new IllegalStateException("two trait entries for " + s);
		}
	}

	/** The traits of a species (every constant of {@link Species} has an entry). */
	public static SpeciesTraits of(Species species) {
		SpeciesTraits t = TRAITS.get(species);
		if (t == null) {
			throw new IllegalArgumentException("no traits for " + species + " (add an entry to SpeciesTraits)");
		}
		return t;
	}

	/** Whether every constant of {@link Species} has an entry (the completeness test). */
	public static boolean complete() {
		return TRAITS.size() == Species.values().length;
	}

	/**
	 * Needle-leaved (the leaf block's name "needles", the needle particles, the conifer share of the census, the dead wood
	 * of the conifers): the Scots pine, the spruce, the fir, the larch, the yew, the stone pine, the dwarf mountain pine and
	 * the juniper.
	 */
	public boolean conifer() {
		return conifer;
	}

	/** Keeps its needles through the winter: every conifer except the larch (step TT4). */
	public boolean evergreen() {
		return evergreen;
	}

	/** Keeps dead leaves over the winter on young trees and lower crowns (oak, hornbeam, beech; {@link #marcescence}). */
	public boolean marcescent() {
		return marcescence != null;
	}

	/** The marcescence of the species, or null when it never keeps dead leaves. */
	public @Nullable Marcescence marcescence() {
		return marcescence;
	}

	/**
	 * The chance that a tree of a stand grows as two or three stems from one stool (steps F2, F5, F6: the black alder 0.3,
	 * the white willow 0.25, the gray alder 0.35; 0 for every other species).
	 */
	public double stoolChance() {
		return stoolChance;
	}

	/** Forks low into its thick limbs, below the floor of the canopy layer of a stand (step F5: the white willow). */
	public boolean lowFork() {
		return lowFork;
	}

	/** A tree of the lower layers that never reaches the canopy's floor in a stand (step F6: the rowan). */
	public boolean understory() {
		return understory;
	}

	/** A canopy tree that keeps a long crown down into the subcanopy's height in a stand (step TT4: the stone pine). */
	public boolean longCrown() {
		return longCrown;
	}

	/** Shows fruit on its leaves (step F6: the rowan). */
	public boolean fruiting() {
		return fruiting;
	}

	/**
	 * Spreads by root suckers into clonal groups of separate stems around a parent tree (step DR2: the aspen; the groups
	 * are drawn by the stand planner in stage 2 of DR2), unlike the stool shoots of {@link #stoolChance}, which are stems
	 * of one tree.
	 */
	public boolean suckers() {
		return suckers;
	}

	/** The share of a way of dying of a natural stand: 0 lying log, 1 snag, 2 broken tree, 3 windthrow [S]. */
	public double deathForm(int kind) {
		return deathForms[kind];
	}

	/** The number of ways of dying ({@link #deathForm}). */
	public int deathForms() {
		return deathForms.length;
	}

	/** The lowest break height of a snag, a share of the tree's height. */
	public double snagBreakLow() {
		return snagBreak[0];
	}

	/** The highest break height of a snag, a share of the tree's height. */
	public double snagBreakHigh() {
		return snagBreak[1];
	}

	/** Dies back from the top and stands "stag-headed" with its thick limbs above the broken leader (oak, ash). */
	public boolean stagHead() {
		return stagHead;
	}

	private static final class Builder {
		private boolean conifer;
		private boolean evergreen;
		private @Nullable Marcescence marcescence;
		private double stoolChance;
		private boolean lowFork;
		private boolean understory;
		private boolean longCrown;
		private boolean fruiting;
		private boolean suckers;
		private double[] deathForms = DEFAULT_DEATH;
		private double[] snagBreak = DEFAULT_BREAK;
		private boolean stagHead;

		Builder conifer(boolean value) {
			conifer = value;
			return this;
		}

		Builder evergreen() {
			evergreen = true;
			return this;
		}

		Builder marcescence(double poleChance, double poleShare, double canopyChance) {
			marcescence = new Marcescence(poleChance, poleShare, canopyChance);
			return this;
		}

		Builder stool(double chance) {
			stoolChance = chance;
			return this;
		}

		Builder lowFork() {
			lowFork = true;
			return this;
		}

		Builder understory() {
			understory = true;
			return this;
		}

		Builder longCrown() {
			longCrown = true;
			return this;
		}

		Builder fruiting() {
			fruiting = true;
			return this;
		}

		Builder suckers() {
			suckers = true;
			return this;
		}

		Builder death(double log, double snag, double broken, double windthrow) {
			deathForms = new double[] {log, snag, broken, windthrow};
			return this;
		}

		Builder snagBreak(double low, double high) {
			snagBreak = new double[] {low, high};
			return this;
		}

		Builder stagHead() {
			stagHead = true;
			return this;
		}
	}
}
