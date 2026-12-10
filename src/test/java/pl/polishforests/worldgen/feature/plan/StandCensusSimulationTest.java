package pl.polishforests.worldgen.feature.plan;

import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Optional;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.condition.EnabledIfSystemProperty;
import pl.polishforests.worldgen.habitat.Association;
import pl.polishforests.worldgen.habitat.ForestSiteType;
import pl.polishforests.worldgen.habitat.HabitatBiome;
import pl.polishforests.worldgen.habitat.Species;
import pl.polishforests.worldgen.norms.CensusGrid;
import pl.polishforests.worldgen.norms.ForestCensus;
import pl.polishforests.worldgen.norms.ForestNorms;
import pl.polishforests.worldgen.landscape.Noise;
import pl.polishforests.worldgen.tree.AgeClass;
import pl.polishforests.worldgen.tree.DeadwoodGrid;
import pl.polishforests.worldgen.tree.DeadwoodPlan;
import pl.polishforests.worldgen.tree.StandMap;
import pl.polishforests.worldgen.tree.TreeShapePlan;
import pl.polishforests.worldgen.tree.TreeVoxels;

/**
 * Calibration of the stands of the vertical slice against the norms card without the game (step V9 of
 * docs/04-pionowy-wycinek.md §6): an area of uniform oak-hornbeam or fresh pine forest in one stand (managed or natural,
 * one age class, the canopy gaps of the stand map in a natural stand) is planned and written as the tree stand writes it
 * (procedural trees only; the placeholder shrubs and small trees of the regeneration, the understory, the ground layer
 * and the dead wood are not simulated), read into a census grid and counted on many 1 ha plots: the spread of N1–N6 over
 * the plots. A report ({@code -Dpolishforests.slice.calibrate=true}); the in-game census of {@code slice} is the measure.
 */
@EnabledIfSystemProperty(named = "polishforests.slice.calibrate", matches = "true")
public class StandCensusSimulationTest {
	private static final int CHUNKS = 24;
	private static final int GROUND = SimulatedStands.GROUND;
	static final String[] KEYS = {ForestNorms.TREES_PER_CHUNK, ForestNorms.A1_PER_CHUNK, ForestNorms.A2_PER_CHUNK,
			ForestNorms.A1_HEIGHT, ForestNorms.A2_HEIGHT, ForestNorms.A2_SHARE, ForestNorms.COMPOSITION + "oak",
			ForestNorms.COMPOSITION + "linden", ForestNorms.COMPOSITION + "maple_ash", ForestNorms.COMPOSITION + "scots_pine",
			ForestNorms.COMPOSITION + "birch", ForestNorms.COMPOSITION + "hornbeam", ForestNorms.COMPOSITION + "beech",
			ForestNorms.COMPOSITION + "black_alder", ForestNorms.COMPOSITION + "elm", ForestNorms.COMPOSITION + "fir",
			ForestNorms.COMPOSITION + "white_willow", ForestNorms.COMPOSITION + "poplar", ForestNorms.COMPOSITION + "spruce",
			ForestNorms.COMPOSITION + "gray_alder", ForestNorms.COMPOSITION + "rowan",
			ForestNorms.COMPOSITION + "stone_pine", ForestNorms.COMPOSITION + "larch", ForestNorms.UNDERSTORY, ForestNorms.CANOPY, ForestNorms.GAP_SHARE, ForestNorms.GAP_DIAMETER,
			ForestNorms.REGENERATION_RATIO, ForestNorms.OAK_REGENERATION, ForestNorms.PINE_REGENERATION_UNDER_CANOPY,
			ForestNorms.TOP_HEIGHT, ForestNorms.BARE_WOOD, ForestNorms.EXPOSED_WOOD, ForestNorms.BARE_ARMS,
			ForestNorms.DEADWOOD_PER_CHUNK, ForestNorms.PIECES_PER_CHUNK, ForestNorms.LOGS_PER_CHUNK, ForestNorms.SNAGS_PER_CHUNK,
			ForestNorms.STUMPS_PER_CHUNK, ForestNorms.DEADWOOD_VOLUME, ForestNorms.COARSE_PIECES};

	/** A simulated column of the card: a forest in one site variant (forest site type and association). */
	public record Variant(ForestNorms.Forest forest, ForestSiteType site, Association association) {
		public String name() {
			HabitatBiome biome = forest.biome();
			return biome.id() + (forest.composition() == pl.polishforests.worldgen.tree.StandComposition.BASIC ? ""
					: " " + forest.composition().id())
					+ (site == ForestSiteType.NONE ? "" : " " + site.name().toLowerCase(Locale.ROOT))
					+ (association == Association.TYPICAL ? "" : " " + association.name().toLowerCase(Locale.ROOT)) + " "
					+ (forest.natural() ? "natural" : "managed");
		}
	}

	/**
	 * Every simulated column of the card (step F1: a forest of the tree planner, natural or managed; the beech forest in
	 * its fertile and acid forms, forest site types Lśw and LMśw; step DR0: shared by {@code StandCensusVerdictTest}).
	 */
	public static List<Variant> variants() {
		List<Variant> out = new ArrayList<>();
		for (ForestNorms.Forest forest : ForestNorms.Forest.values()) {
			HabitatBiome biome = forest.biome();
			boolean natural = forest.natural();
			if (biome.group() != HabitatBiome.Group.FOREST || forest.young() != null) {
				// Step F5: the osier scrub is no stand of the planner (its shrubs are a plant layer). Step DR3: the young
				// stages are simulated by YoungStandPlanTest (their trees are no trees of the planner's classes).
				continue;
			}
			if (forest.composition() != pl.polishforests.worldgen.tree.StandComposition.BASIC) {
				// Step DR1: a composition type in the typical form of its forest.
				out.add(new Variant(forest, ForestSiteType.NONE, Association.TYPICAL));
				continue;
			}
			// Step F2: the alder carr in its eutrophic and its sphagnum form (Ol and LMb).
			ForestSiteType[] sites = biome == HabitatBiome.LOWLAND_BEECH_FOREST
					? new ForestSiteType[] {ForestSiteType.FRESH_BROADLEAVED, ForestSiteType.FRESH_MIXED_BROADLEAVED}
					: biome == HabitatBiome.ALDER_CARR
							? new ForestSiteType[] {ForestSiteType.ALDER_SWAMP, ForestSiteType.BOGGY_MIXED_BROADLEAVED}
							// Step F3: the poor and the mesotrophic fir forest (BMwyż, LMwyż), the fertile, the acid and the
							// ravine form of the Carpathian beech forest (LG typical, LMG acidophilous, LG ravine).
							: biome == HabitatBiome.UPLAND_FIR_FOREST
									? new ForestSiteType[] {ForestSiteType.UPLAND_MIXED_CONIFEROUS, ForestSiteType.UPLAND_MIXED_BROADLEAVED}
									: biome == HabitatBiome.MONTANE_BEECH_FOREST
											? new ForestSiteType[] {ForestSiteType.MOUNTAIN_BROADLEAVED, ForestSiteType.MOUNTAIN_MIXED_BROADLEAVED,
													ForestSiteType.MOUNTAIN_BROADLEAVED}
											// Step F4: the pine bog woodland and the birch bog woodland (Bb, BMb).
											: biome == HabitatBiome.BOG_WOODLAND
													? new ForestSiteType[] {ForestSiteType.BOGGY_CONIFEROUS, ForestSiteType.BOGGY_MIXED_CONIFEROUS}
													// Step F5: the willow forest and the white poplar forest (Populetum albae).
													// Step F6: the montane spruce forest in its typical and its fir form (Abieti-Piceetum).
													// Step TT4: and its stone pine form (Pino cembrae-Piceetum, natural only).
													: biome == HabitatBiome.MONTANE_SPRUCE_FOREST
															? natural ? new ForestSiteType[] {ForestSiteType.NONE, ForestSiteType.NONE, ForestSiteType.NONE}
																	: new ForestSiteType[] {ForestSiteType.NONE, ForestSiteType.NONE}
															: biome == HabitatBiome.WILLOW_POPLAR_FOREST
																	? new ForestSiteType[] {ForestSiteType.NONE, ForestSiteType.NONE}
																	: new ForestSiteType[] {ForestSiteType.NONE};
			for (int i = 0; i < sites.length; i++) {
				Association association = biome == HabitatBiome.WILLOW_POPLAR_FOREST && i == 1 ? Association.POPULETUM_ALBAE
						: biome == HabitatBiome.MONTANE_SPRUCE_FOREST && i == 1 ? Association.ABIETI_PICEETUM
						: biome == HabitatBiome.MONTANE_SPRUCE_FOREST && i == 2 ? Association.PINO_CEMBRAE_PICEETUM
						: biome != HabitatBiome.MONTANE_BEECH_FOREST ? Association.TYPICAL
								: i == 1 ? Association.ACIDOPHILOUS : i == 2 ? Association.SYCAMORE_RAVINE_FOREST : Association.TYPICAL;
				out.add(new Variant(forest, sites[i], association));
			}
		}
		return out;
	}

	@Test
	void reportNormsOfSimulatedStands() {
		String only = System.getProperty("polishforests.slice.calibrate.only", "");
		for (Variant v : variants()) {
			for (AgeClass age : AgeClass.grown()) {
				if (only.isBlank() || only.contains(v.forest().biome().id() + (v.forest().natural() ? ":natural" : ":managed"))) {
					report(v, age);
				}
			}
		}
	}

	/** The site variant of the norms of a simulated column ({@link ForestNorms#siteOf} of its habitat code). */
	public static ForestNorms.Site siteOf(Variant v) {
		HabitatBiome biome = v.forest().biome();
		return ForestNorms.siteOf(pl.polishforests.worldgen.habitat.Habitat.pack(biome, pl.polishforests.worldgen.habitat.Zone.NONE,
				v.site(), v.association(), pl.polishforests.worldgen.habitat.LandCover.FOREST, 0,
				pl.polishforests.worldgen.habitat.Soil.forBiome(biome, pl.polishforests.worldgen.habitat.Zone.NONE)));
	}

	/**
	 * The census of a simulated column in one age class: the values of {@link #KEYS} on each 1 ha plot of the area (a
	 * pure function of the variant and the age class).
	 */
	static Map<String, List<Double>> values(Variant v, AgeClass age) {
		HabitatBiome biome = v.forest().biome();
		boolean natural = v.forest().natural();
		int side = CHUNKS * 16;
		CensusGrid grid = new CensusGrid(0, 0, side, side, 48);
		for (int x = 0; x < side; x++) {
			for (int z = 0; z < side; z++) {
				grid.setGround(x, z, GROUND, "minecraft:grass_block");
			}
		}
		SimulatedStands.plant(biome, v.site(), v.association(), natural, age, v.forest().composition(), CHUNKS,
				(vox, species, layer) -> write(grid, vox, species));
		// Step V11: the dead wood of the generated palette, as the dead wood layer and DeadwoodFeature place it.
		deadwood(grid, biome, v.association(), SimulatedStands.stand(pl.polishforests.worldgen.tree.StandProfile.of(biome,
				v.association()), age, natural, v.forest().composition()), side);
		ForestCensus.Census census = ForestCensus.of(grid);
		Map<String, List<Double>> values = new LinkedHashMap<>();
		for (int px = 16; px + 100 <= side - 16; px += 40) {
			for (int pz = 16; pz + 100 <= side - 16; pz += 40) {
				Map<String, Double> m = census.measure(ForestCensus.rectangle(grid, px, pz, 100, 100));
				for (String k : KEYS) {
					values.computeIfAbsent(k, key -> new ArrayList<>()).add(m.get(k));
				}
			}
		}
		return values;
	}

	/** The mean of the measured (finite) values, NaN without one. */
	static double mean(List<Double> v) {
		return v.stream().mapToDouble(Double::doubleValue).filter(d -> !Double.isNaN(d) && !Double.isInfinite(d)).average()
				.orElse(Double.NaN);
	}

	private static void report(Variant variantOf, AgeClass age) {
		ForestNorms.Forest forest = variantOf.forest();
		ForestNorms.Site variant = siteOf(variantOf);
		Map<String, List<Double>> values = values(variantOf, age);
		StringBuilder sb = new StringBuilder();
		for (String k : KEYS) {
			List<Double> v = values.get(k);
			double min = v.stream().mapToDouble(Double::doubleValue).filter(d -> !Double.isNaN(d)).min().orElse(Double.NaN);
			double max = v.stream().mapToDouble(Double::doubleValue).filter(d -> !Double.isNaN(d)).max().orElse(Double.NaN);
			double mean = mean(v);
			Optional<ForestNorms.Norm> norm = ForestNorms.of(k, forest, ForestNorms.Aspect.SUMMER, age, variant);
			long out = norm.map(n -> v.stream().filter(d -> ForestNorms.verdict(d, n) == ForestNorms.Verdict.OUT).count()).orElse(0L);
			sb.append(String.format(Locale.ROOT, "%n    %-36s %7s..%7s mean %7s%s", k, ForestNorms.number(min), ForestNorms.number(max),
					ForestNorms.number(mean), norm.map(n -> "  norm " + n.range() + (out > 0 ? "  OUT on " + out + " of " + v.size() : ""))
							.orElse("")));
		}
		System.out.printf(Locale.ROOT, "[calibrate] %s %s:%s%n", variantOf.name().replaceFirst(" (natural|managed)$", " $1"), age, sb);
	}

	/**
	 * Places the dead wood of the biome's rule of the generated dead wood palette over the area (step V11): a column is
	 * picked with the rule's coverage (its block standing on the ground free), the plant by weight, and the object of
	 * {@link DeadwoodPlan#request} is planned and written ({@link DeadwoodGrid}).
	 */
	static void deadwood(CensusGrid grid, HabitatBiome biome, StandMap stands, int side) {
		deadwood(grid, biome, Association.TYPICAL, stands, side);
	}

	/**
	 * As {@link #deadwood(CensusGrid, HabitatBiome, StandMap, int)} for an association: step TT4, the rule of the stone pine
	 * forest (the first rule of the biome with the association) when the association has one, else the last rule of the
	 * biome as before.
	 */
	static void deadwood(CensusGrid grid, HabitatBiome biome, Association association, StandMap stands, int side) {
		JsonObject rule = null;
		JsonObject own = null;
		for (JsonElement e : EcotoneSharpnessTest.rules("deadwood")) {
			for (JsonElement b : e.getAsJsonObject().getAsJsonArray("biomes")) {
				if (b.getAsString().equals(biome.id())) {
					rule = e.getAsJsonObject();
					if (own == null && association == Association.PINO_CEMBRAE_PICEETUM && rule.has("associations")
							&& rule.getAsJsonArray("associations").toString().contains(association.name().toLowerCase(Locale.ROOT))) {
						own = rule;
					}
				}
			}
		}
		if (own != null) {
			rule = own;
		}
		if (rule == null) {
			throw new AssertionError("no dead wood rule for " + biome.id());
		}
		double coverage = rule.get("coverage").getAsFloat();
		List<String> paths = new ArrayList<>();
		List<Integer> weights = new ArrayList<>();
		int total = 0;
		for (JsonElement e : rule.getAsJsonArray("plants")) {
			JsonObject p = e.getAsJsonObject();
			paths.add(p.get("feature").getAsString().substring("polishforests:".length()));
			weights.add(p.get("weight").getAsInt());
			total += p.get("weight").getAsInt();
		}
		Noise n = new Noise(SimulatedStands.SEED).derive("test.deadwood.columns");
		TreeShapePlan.Ground ground = (x, z) -> grid.contains(x, z) ? GROUND : TreeShapePlan.Ground.UNKNOWN;
		for (int x = 0; x < side; x++) {
			for (int z = 0; z < side; z++) {
				if (n.unit(x, z, 1) >= coverage || grid.cell(x, 1, z) != CensusGrid.AIR) {
					continue;
				}
				double target = n.unit(x, z, 2) * total;
				int k = 0;
				while (k < paths.size() - 1 && (target -= weights.get(k)) >= 0) {
					k++;
				}
				String path = paths.get(k);
				boolean stump = path.startsWith("stump/");
				// Step F4 (stage 2): the forms of the dead trees and stumps, deadwood/<species>/<form>.
				String[] parts = path.substring(path.indexOf('/') + 1).split("/");
				Species species = java.util.Arrays.stream(Species.values()).filter(s -> s.id().equals(parts[0])).findFirst().orElseThrow();
				pl.polishforests.worldgen.tree.TreeForm.Kind form = parts.length > 1
						? pl.polishforests.worldgen.tree.TreeForm.Kind.valueOf(parts[1].toUpperCase(Locale.ROOT))
						: pl.polishforests.worldgen.tree.TreeForm.Kind.NORMAL;
				// Step DR1: the birches of a birch stand, as DeadwoodFeature.
				if (species != Species.BIRCH && stands.composition(x, z, 0) == pl.polishforests.worldgen.tree.StandComposition.BIRCH
						&& pl.polishforests.worldgen.tree.DeadwoodPlan.birchDraw(SimulatedStands.SEED, x, z)) {
					species = Species.BIRCH;
					form = pl.polishforests.worldgen.tree.TreeForm.Kind.NORMAL;
				}
				DeadwoodPlan.Request r = DeadwoodPlan.request(SimulatedStands.SEED, species, form, stump, stands, x, GROUND + 1, z, ground);
				if (r != null) {
					DeadwoodGrid.write(grid, DeadwoodPlan.plan(r));
				}
			}
		}
	}

	/** Writes a tree into the grid as {@code ProceduralTreeFeature.write} does (wood on air or leaves, leaves on air). */
	private static void write(CensusGrid g, TreeVoxels v, Species species) {
		int n = v.woodCount();
		boolean[] ok = new boolean[n];
		int count = 0;
		for (int i = 0; i < n; i++) {
			int p = v.parentIndex(i);
			if (p >= 0 && !ok[p]) {
				continue;
			}
			int x = v.x() + v.woodX(i);
			int z = v.z() + v.woodZ(i);
			int dy = v.y() + v.woodY(i) - GROUND;
			if (!g.contains(x, z) || dy < 1 || dy > g.height() || g.cell(x, dy, z) == CensusGrid.WOOD_UP
					|| g.cell(x, dy, z) == CensusGrid.WOOD_SIDE) {
				continue;
			}
			int parent = v.parent(i);
			g.setWood(x, dy, z, parent <= 1, CensusGrid.trunk(Math.min(7, v.radius(i)), species, "polishforests:" + species.id()
					+ "_trunk", parent));
			ok[i] = true;
			count++;
		}
		int leaves = v.leafCount();
		boolean[] placeable = new boolean[leaves];
		boolean all = count == n;
		for (int i = 0; i < leaves; i++) {
			int x = v.x() + v.leafX(i);
			int z = v.z() + v.leafZ(i);
			int dy = v.y() + v.leafY(i) - GROUND;
			placeable[i] = g.contains(x, z) && dy >= 1 && dy <= g.height() && g.cell(x, dy, z) == CensusGrid.AIR;
			all &= placeable[i];
		}
		byte[] d = all ? null : v.leafDistances(ok, placeable);
		for (int i = 0; i < leaves; i++) {
			int dist = d == null ? v.leafDistance(i) : d[i];
			if (dist < 1 || !placeable[i]) {
				continue;
			}
			g.set(v.x() + v.leafX(i), v.y() + v.leafY(i) - GROUND, v.z() + v.leafZ(i), CensusGrid.LEAVES);
		}
	}
}
