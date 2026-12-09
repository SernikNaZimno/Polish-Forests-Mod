package pl.polishforests.worldgen.feature.config;

import com.mojang.serialization.Codec;
import com.mojang.serialization.DataResult;
import com.mojang.serialization.codecs.RecordCodecBuilder;
import java.util.Arrays;
import java.util.List;
import java.util.Optional;
import net.minecraft.core.Holder;
import net.minecraft.world.level.levelgen.placement.PlacedFeature;
import pl.polishforests.worldgen.habitat.Species;

/**
 * Tree palette of the tree stand dispatcher (JSON from datagen, docs/03-m2-biomy.md §8.2 and §8.5): rules with a habitat
 * condition (biomes, zones, forest site types, associations, soils; {@link HabitatCondition}), the number of trees per
 * chunk and the species with their weights. The first rule whose condition matches a column applies, so the rules of
 * zones (no trees on willow scrub and herb fringes, stunted spruces at the timberline) and of associations (Populetum
 * albae, Abieti-Piceetum) come before the rule of their biome. A species with a range flag (beech, fir, native spruce,
 * hornbeam) grows only in columns whose habitat code has the flag, with its weight times the range ramp (§9).
 *
 * @param rules rules in order
 */
public record TreePalette(List<Rule> rules) {
	/**
	 * Step S9: the tree species of the first rule matching a habitat code, in rule order (with the layers of a stand of the
	 * vertical slice, step V9), as the stand grows them there:
	 * a species with a range flag outside its range ({@link pl.polishforests.worldgen.habitat.Habitat#has}) is replaced
	 * by its alternative or left out (for {@code /polishforests here}; ecotones and the range ramp are not considered).
	 */
	public List<Species> species(int code) {
		for (Rule r : rules) {
			if (!r.condition().match().matches(code)) {
				continue;
			}
			List<Species> out = new java.util.ArrayList<>();
			List<Entry> entries = new java.util.ArrayList<>(r.trees());
			// Step V9: the layers of the stand too (managed canopy, subcanopy, regeneration).
			r.stand().ifPresent(st -> {
				entries.addAll(st.managedCanopy());
				entries.addAll(st.subcanopy());
				entries.addAll(st.regeneration());
				entries.addAll(st.gapRegeneration());
				// Step DR1: the canopies of the composition types and the admixture.
				st.compositions().forEach(c -> entries.addAll(c.canopy()));
				st.admixture().ifPresent(a -> entries.addAll(a.trees()));
				// Step DR2: the aspen of the clonal groups and the sessile oak of the split.
				st.clones().ifPresent(c -> entries.addAll(c.trees()));
				st.split().ifPresent(sp -> entries.add(sp.to()));
			});
			for (Entry e : entries) {
				Species s = e.species();
				if (e.rangeRamp() && s.flag() != 0 && !pl.polishforests.worldgen.habitat.Habitat.has(code, s)) {
					s = e.alternative().map(Alternative::species).orElse(null);
					if (s != null && s.flag() != 0 && !pl.polishforests.worldgen.habitat.Habitat.has(code, s)) {
						s = null;
					}
				}
				if (s != null && !out.contains(s)) {
					out.add(s);
				}
			}
			return out;
		}
		return List.of();
	}

	public static final Codec<Species> SPECIES_CODEC = Codec.STRING.comapFlatMap(id -> Arrays.stream(Species.values())
			.filter(s -> s.id().equals(id)).findFirst().map(DataResult::success)
			.orElseGet(() -> DataResult.error(() -> "Unknown species: " + id)), Species::id);

	/**
	 * A tree species in a rule.
	 *
	 * @param species       species (range flag, §9)
	 * @param tree          placed feature of the tree, {@code polishforests:tree/<species>} or a variant of it (§8.4)
	 * @param weight        share weight
	 * @param alternative   species that takes the weight where {@code species} is out of its range ("beech or spruce",
	 *                      §8.5); without it the weight is shared among the other species
	 * @param maxWaterDepth deepest water (blocks) the tree may stand in: 0 for dry columns only, 1–2 for willows and alders
	 * @param rangeRamp     whether the species' range flag and ramp apply (false: full weight, for a biome that lies
	 *                      within the species' range by definition, such as beech in the beech forests)
	 */
	public record Entry(Species species, Holder<PlacedFeature> tree, int weight, Optional<Alternative> alternative,
			int maxWaterDepth, boolean rangeRamp) {
		public static final Codec<Entry> CODEC = RecordCodecBuilder.create(i -> i.group(
				SPECIES_CODEC.fieldOf("species").forGetter(Entry::species),
				PlacedFeature.CODEC.fieldOf("tree").forGetter(Entry::tree),
				Codec.intRange(1, 10_000).fieldOf("weight").forGetter(Entry::weight),
				Alternative.CODEC.optionalFieldOf("alternative").forGetter(Entry::alternative),
				Codec.intRange(0, 2).optionalFieldOf("max_water_depth", 0).forGetter(Entry::maxWaterDepth),
				Codec.BOOL.optionalFieldOf("range_ramp", true).forGetter(Entry::rangeRamp)
		).apply(i, Entry::new));

		public Entry(Species species, Holder<PlacedFeature> tree, int weight) {
			this(species, tree, weight, Optional.empty(), 0, true);
		}

		public Entry(Species species, Holder<PlacedFeature> tree, int weight, Optional<Alternative> alternative,
				int maxWaterDepth) {
			this(species, tree, weight, alternative, maxWaterDepth, true);
		}
	}

	/**
	 * Alternative species of an entry.
	 *
	 * @param species species (range flag, §9)
	 * @param tree    placed feature of the tree
	 */
	public record Alternative(Species species, Holder<PlacedFeature> tree) {
		public static final Codec<Alternative> CODEC = RecordCodecBuilder.create(i -> i.group(
				SPECIES_CODEC.fieldOf("species").forGetter(Alternative::species),
				PlacedFeature.CODEC.fieldOf("tree").forGetter(Alternative::tree)
		).apply(i, Alternative::new));
	}

	/**
	 * The stand of a rule of the vertical slice (step V9 of docs/04-pionowy-wycinek.md): the rule's trees become the
	 * layered stand of the stand map ({@code ForestStandMap}): every kept candidate of the M2 pattern has a crown layer
	 * (canopy a1, subcanopy a2 or regeneration; {@code CrownTerritories}) and becomes a tree with the chance of its stand
	 * (managed or natural, by age class; in a canopy gap {@code gap_chance}), of a species from the list of its layer.
	 * The canopy takes {@link Rule#trees} ({@code managed_canopy} instead in managed stands, when given), the subcanopy
	 * {@code subcanopy}, the regeneration under the canopy {@code regeneration} and in the inner part of a canopy gap
	 * {@code gap_regeneration}. The trees per chunk of the rule are then only nominal; the M2 gap noise does not apply
	 * (natural stands have canopy gaps, managed ones none).
	 *
	 * @param managedCanopy   canopy species of managed stands (empty: the rule's trees)
	 * @param subcanopy       species of the subcanopy
	 * @param regeneration    species of the regeneration under the canopy
	 * @param gapRegeneration species of the regeneration in canopy gaps
	 * @param managedChance   chance of a candidate to grow a tree in a managed stand, by age class (pole stage, mature,
	 *                        old growth)
	 * @param naturalChance   the same in a natural stand
	 * @param gapChance       chance in a canopy gap
	 * @param subcanopyChance factor on the chance of a candidate of the subcanopy (step F1: a weak a2 layer, the lowland
	 *                        beech forest; 1, the default, leaves the field out of the JSON)
	 * @param compositions    step DR1: the canopies of the composition types of the managed stands (empty: none)
	 * @param admixture       step DR1: the admixture of the canopy (the larch), or empty
	 * @param clones          step DR2: the clonal groups of the aspen, or empty
	 * @param split           step DR2: the sessile oak's share of the oaks, or empty
	 */
	public record Stand(List<Entry> managedCanopy, List<Entry> subcanopy, List<Entry> regeneration, List<Entry> gapRegeneration,
			List<Float> managedChance, List<Float> naturalChance, float gapChance, float subcanopyChance,
			List<CompositionCanopy> compositions, Optional<Admixture> admixture, Optional<Clones> clones, Optional<Split> split) {
		private static final Codec<List<Float>> CHANCES = Codec.floatRange(0, 1).listOf(3, 3);
		public static final Codec<Stand> CODEC = RecordCodecBuilder.create(i -> i.group(
				Entry.CODEC.listOf().optionalFieldOf("managed_canopy", List.of()).forGetter(Stand::managedCanopy),
				Entry.CODEC.listOf().fieldOf("subcanopy").forGetter(Stand::subcanopy),
				Entry.CODEC.listOf().fieldOf("regeneration").forGetter(Stand::regeneration),
				Entry.CODEC.listOf().fieldOf("gap_regeneration").forGetter(Stand::gapRegeneration),
				CHANCES.fieldOf("managed_chance").forGetter(Stand::managedChance),
				CHANCES.fieldOf("natural_chance").forGetter(Stand::naturalChance),
				Codec.floatRange(0, 1).fieldOf("gap_chance").forGetter(Stand::gapChance),
				Codec.floatRange(0, 1).optionalFieldOf("subcanopy_chance", 1.0F).forGetter(Stand::subcanopyChance),
				// Step DR1 of docs/05-m3-drzewa.md: the canopies of the composition types and the admixture (optional, so the
				// palettes before DR1 and the rules without them read as before).
				CompositionCanopy.CODEC.listOf().optionalFieldOf("compositions", List.of()).forGetter(Stand::compositions),
				Admixture.CODEC.optionalFieldOf("admixture").forGetter(Stand::admixture),
				// Step DR2: the clonal groups of the aspen and the split of the oaks (optional, as the fields of step DR1).
				Clones.CODEC.optionalFieldOf("clones").forGetter(Stand::clones),
				Split.CODEC.optionalFieldOf("split").forGetter(Stand::split)
		).apply(i, Stand::new));

		/** A stand of step DR1 (without the clonal groups and the split of step DR2). */
		public Stand(List<Entry> managedCanopy, List<Entry> subcanopy, List<Entry> regeneration, List<Entry> gapRegeneration,
				List<Float> managedChance, List<Float> naturalChance, float gapChance, float subcanopyChance,
				List<CompositionCanopy> compositions, Optional<Admixture> admixture) {
			this(managedCanopy, subcanopy, regeneration, gapRegeneration, managedChance, naturalChance, gapChance, subcanopyChance,
					compositions, admixture, Optional.empty(), Optional.empty());
		}

		/** A stand without composition types and admixture (every stand before step DR1). */
		public Stand(List<Entry> managedCanopy, List<Entry> subcanopy, List<Entry> regeneration, List<Entry> gapRegeneration,
				List<Float> managedChance, List<Float> naturalChance, float gapChance, float subcanopyChance) {
			this(managedCanopy, subcanopy, regeneration, gapRegeneration, managedChance, naturalChance, gapChance, subcanopyChance,
					List.of(), Optional.empty(), Optional.empty(), Optional.empty());
		}
	}

	/**
	 * Step DR1 of docs/05-m3-drzewa.md: the canopy of the managed stands of a composition type ({@code StandComposition}):
	 * in a managed stand of the type the canopy takes these species instead of the managed canopy (the subcanopy and the
	 * regeneration stay the forest's). A type without a canopy in a rule grows its basic canopy there.
	 *
	 * @param type   the composition type (not {@code basic})
	 * @param canopy the canopy species of its managed stands
	 */
	public record CompositionCanopy(pl.polishforests.worldgen.tree.StandComposition type, List<Entry> canopy) {
		private static final Codec<pl.polishforests.worldgen.tree.StandComposition> TYPE = Codec.STRING.comapFlatMap(id -> {
			pl.polishforests.worldgen.tree.StandComposition c = pl.polishforests.worldgen.tree.StandComposition.byId(id);
			return c == null || c == pl.polishforests.worldgen.tree.StandComposition.BASIC
					? DataResult.error(() -> "Unknown composition type: " + id) : DataResult.success(c);
		}, pl.polishforests.worldgen.tree.StandComposition::id);
		public static final Codec<CompositionCanopy> CODEC = RecordCodecBuilder.create(i -> i.group(
				TYPE.fieldOf("type").forGetter(CompositionCanopy::type),
				Entry.CODEC.listOf().fieldOf("canopy").forGetter(CompositionCanopy::canopy)
		).apply(i, CompositionCanopy::new));
	}

	/**
	 * Step DR1 of docs/05-m3-drzewa.md: an admixture of the canopy of the basic stands (the larch outside the Tatras): a
	 * canopy tree of a managed stand becomes one of {@code trees} with the share {@code managed_share · (1 + d) / 2}, of a
	 * natural stand with {@code natural_share · (1 + d) / 2} times the range factor of {@code range}, where d is the stand's
	 * admixture draw (so the stands differ in the admixture). A tree drawn for the admixture keeps its place (the
	 * admixture changes the species of a tree, never whether it grows).
	 *
	 * @param trees        the species of the admixture
	 * @param managedShare largest share in the canopy of a managed stand
	 * @param naturalShare largest share in the canopy of a natural stand, within the range
	 * @param range        the range of the admixture in the natural stands ({@code none}: everywhere, {@code larch}: the
	 *                     range of the larch, {@code SpeciesRanges.larch} through the range ramp, rule ZM-6)
	 */
	public record Admixture(List<Entry> trees, float managedShare, float naturalShare, Range range) {
		public static final Codec<Admixture> CODEC = RecordCodecBuilder.create(i -> i.group(
				Entry.CODEC.listOf().fieldOf("trees").forGetter(Admixture::trees),
				Codec.floatRange(0, 1).fieldOf("managed_share").forGetter(Admixture::managedShare),
				Codec.floatRange(0, 1).optionalFieldOf("natural_share", 0.0F).forGetter(Admixture::naturalShare),
				Range.CODEC.optionalFieldOf("range", Range.NONE).forGetter(Admixture::range)
		).apply(i, Admixture::new));

		/** The range of an admixture in the natural stands. */
		public enum Range {
			NONE("none"), LARCH("larch"),
			/** Step DR2: the range of the sessile oak ({@code SpeciesRanges.sessileOak} through the range ramp). */
			SESSILE_OAK("sessile_oak");

			public static final Codec<Range> CODEC = Codec.STRING.comapFlatMap(id -> Arrays.stream(values())
					.filter(r -> r.id.equals(id)).findFirst().map(DataResult::success)
					.orElseGet(() -> DataResult.error(() -> "Unknown admixture range: " + id)), r -> r.id);
			private final String id;

			Range(String id) {
				this.id = id;
			}
		}
	}

	/**
	 * Step DR2 of docs/05-m3-drzewa.md: the clonal groups of the aspen ({@code TreeStandPlan.Clones}): disks of a few to over
	 * a dozen blocks where the trees of the basic canopy and of the inner part of the canopy gaps are one of {@code trees};
	 * the groups take about {@code managed_share} of those trees in the managed stands and {@code natural_share} in the
	 * natural ones. A tree of a group keeps its place (the clones change the species of a tree, never whether it grows).
	 *
	 * @param trees        the species of the clones (the aspen)
	 * @param managedShare share of the trees the groups take in a managed stand
	 * @param naturalShare share in a natural stand
	 */
	public record Clones(List<Entry> trees, float managedShare, float naturalShare) {
		public static final Codec<Clones> CODEC = RecordCodecBuilder.create(i -> i.group(
				Entry.CODEC.listOf().fieldOf("trees").forGetter(Clones::trees),
				Codec.floatRange(0, 0.2F).fieldOf("managed_share").forGetter(Clones::managedShare),
				Codec.floatRange(0, 0.2F).fieldOf("natural_share").forGetter(Clones::naturalShare)
		).apply(i, Clones::new));
	}

	/**
	 * Step DR2 of docs/05-m3-drzewa.md: a share of the trees of {@code from} (the pedunculate oak) in every layer of a rule
	 * becomes {@code to} (the sessile oak): {@code share} times the range factor of {@code range} at the column. A tree
	 * keeps its place.
	 *
	 * @param from  the tree that splits (its placed feature)
	 * @param to    the tree it becomes
	 * @param share largest share of the {@code from} trees that become {@code to}, within the range
	 * @param range the range ({@code sessile_oak}: {@code SpeciesRanges.sessileOak} through the range ramp)
	 */
	public record Split(Entry from, Entry to, float share, Admixture.Range range) {
		public static final Codec<Split> CODEC = RecordCodecBuilder.create(i -> i.group(
				Entry.CODEC.fieldOf("from").forGetter(Split::from),
				Entry.CODEC.fieldOf("to").forGetter(Split::to),
				Codec.floatRange(0, 1).fieldOf("share").forGetter(Split::share),
				Admixture.Range.CODEC.optionalFieldOf("range", Admixture.Range.NONE).forGetter(Split::range)
		).apply(i, Split::new));
	}

	/**
	 * A palette rule.
	 *
	 * @param condition     habitat condition of the columns the rule applies to
	 * @param treesPerChunk mean number of trees per chunk (§8.5); nominal for a rule with a {@code stand}
	 * @param trees         species and weights (empty with 0 trees: a treeless zone); the canopy of a rule with a stand
	 * @param stand         the layered stand of the vertical slice (step V9), or empty for the M2 stand
	 */
	public record Rule(HabitatCondition condition, float treesPerChunk, List<Entry> trees, Optional<Stand> stand) {
		public static final Codec<Rule> CODEC = RecordCodecBuilder.create(i -> i.group(
				HabitatCondition.MAP_CODEC.forGetter(Rule::condition),
				Codec.floatRange(0.0F, 16.0F).fieldOf("trees_per_chunk").forGetter(Rule::treesPerChunk),
				Entry.CODEC.listOf().optionalFieldOf("trees", List.of()).forGetter(Rule::trees),
				Stand.CODEC.optionalFieldOf("stand").forGetter(Rule::stand)
		).apply(i, Rule::new));

		public Rule(HabitatCondition condition, float treesPerChunk, List<Entry> trees) {
			this(condition, treesPerChunk, trees, Optional.empty());
		}
	}
}
