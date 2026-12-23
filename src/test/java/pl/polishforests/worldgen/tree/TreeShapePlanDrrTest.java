package pl.polishforests.worldgen.tree;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.util.ArrayList;
import java.util.Arrays;
import java.util.EnumMap;
import java.util.List;
import java.util.Map;
import java.util.Random;
import org.junit.jupiter.api.Tag;
import org.junit.jupiter.api.Test;
import pl.polishforests.worldgen.habitat.Species;
import pl.polishforests.worldgen.landscape.Noise;

/**
 * Step DR-R of docs/05-m3-drzewa.md (a faster tree shape without a change of the world): the planner gives the same tree,
 * block by block (wood with its radii, parents and barks, leaves with their distances and their order, the height, the
 * suppressed trees), as the planner before the step ({@link TreeShapePlanBeforeDrr}), on random requests: every species,
 * layer, age class and growth form; trees of a stand with the territories of the game (both scales, vacant candidates
 * and open land beside them, so edge trees with low branches and leaning crowns), the trunks around them, sloping
 * ground with water and unknown columns; territories cut by a structure mask or down to a few columns; lone trees of every
 * sapling size; the requests of the dead wood planner (a uniform stand map). The requests are planned by one workspace of
 * each planner one after another, so a state left behind by a tree shows in the next one.
 */
class TreeShapePlanDrrTest {
	/** The world seeds of the stands (the first is the one of the other planner tests). */
	private static final long[] SEEDS = {20260927L, -7_345_123_987L, 42L};

	@Test
	void theSameTreesAsBefore() {
		compare(3_000, 11);
	}

	/** At least 24 000 trees of stands and a quarter as many lone ones. */
	@Test
	@Tag("slow")
	void theSameTreesAsBeforeInFull() {
		compare(24_000, 12);
	}

	private static void compare(int trees, long draw) {
		TreeShapePlan.Workspace now = TreeShapePlan.workspace();
		TreeShapePlanBeforeDrr.Workspace before = TreeShapePlanBeforeDrr.workspace();
		Map<Species, Integer> species = new EnumMap<>(Species.class);
		Map<TreeForm.Kind, Integer> forms = new EnumMap<>(TreeForm.Kind.class);
		int edges = 0;
		int suppressed = 0;
		int leaves = 0;
		List<TreeRequest> requests = requests(trees, draw);
		assertTrue(requests.size() >= trees, "requests " + requests.size());
		List<TreeVoxels> planned = new ArrayList<>();
		for (TreeRequest r : requests) {
			TreeVoxels expected = before.plan(r);
			TreeVoxels actual = now.plan(r);
			same(expected, actual, r);
			planned.add(actual);
			species.merge(r.species(), 1, Integer::sum);
			forms.merge(r.form().kind(), 1, Integer::sum);
			edges += r.territory() != null && r.territory().edge() ? 1 : 0;
			suppressed += actual.suppressed() ? 1 : 0;
			leaves += actual.leafCount();
		}
		System.out.printf("[tree shape DR-R] %d trees equal: %d with an open edge, %d suppressed, %d leaves, species %s, forms %s%n",
				requests.size(), edges, suppressed, leaves, species, forms);
		// The requests reach what the step changed.
		assertEquals(SpeciesShape.species(), species.keySet());
		assertEquals(TreeForm.Kind.values().length, forms.size());
		assertTrue(edges > requests.size() / 20, "edge trees " + edges);
		assertTrue(suppressed > requests.size() / 200, "suppressed trees " + suppressed);
		// Many threads with their own workspaces, the requests in another order.
		List<Integer> order = new ArrayList<>();
		for (int i = requests.size() - 1; i >= 0; i -= 3) {
			order.add(i);
		}
		order.parallelStream().forEach(i -> same(planned.get(i), TreeShapePlan.plan(requests.get(i)), requests.get(i)));
	}

	/** Asserts two plans equal, block by block. */
	private static void same(TreeVoxels expected, TreeVoxels actual, TreeRequest r) {
		if (expected.equals(actual) && expected.suppressed() == actual.suppressed()) {
			return;
		}
		assertEquals(expected.suppressed(), actual.suppressed(), () -> "suppressed: " + r);
		assertEquals(expected.height(), actual.height(), () -> "height: " + r);
		assertEquals(wood(expected), wood(actual), () -> "wood: " + r);
		assertEquals(leaves(expected), leaves(actual), () -> "leaves: " + r);
		assertEquals(expected, actual, r::toString);
	}

	private static List<String> wood(TreeVoxels v) {
		List<String> out = new ArrayList<>();
		for (int i = 0; i < v.woodCount(); i++) {
			out.add(v.woodX(i) + " " + v.woodY(i) + " " + v.woodZ(i) + " r" + v.radius(i) + " p" + v.parent(i) + " #" + v.parentIndex(i)
					+ " b" + v.bark(i));
		}
		return out;
	}

	private static List<String> leaves(TreeVoxels v) {
		List<String> out = new ArrayList<>();
		for (int i = 0; i < v.leafCount(); i++) {
			out.add(v.leafX(i) + " " + v.leafY(i) + " " + v.leafZ(i) + " d" + v.leafDistance(i));
		}
		return out;
	}

	/** Random requests: {@code trees} of stands (at least) and a quarter of them more without a territory. */
	private static List<TreeRequest> requests(int trees, long draw) {
		Random random = new Random(draw);
		Species[] species = SpeciesShape.species().toArray(new Species[0]);
		Arrays.sort(species);
		AgeClass[] ages = AgeClass.grown();
		// Both scales of every seed.
		CrownTerritories[] worlds = new CrownTerritories[2 * SEEDS.length];
		CrownTerritories.Session[] sessions = new CrownTerritories.Session[worlds.length];
		for (int i = 0; i < worlds.length; i++) {
			worlds[i] = new CrownTerritories(SEEDS[i / 2], new ForestStandMap(SEEDS[i / 2], i % 2 == 0 ? 1 : 0.5, 0.85));
			sessions[i] = worlds[i].session();
		}
		List<TreeRequest> out = new ArrayList<>();
		while (out.size() < trees) {
			int world = random.nextInt(worlds.length);
			long seed = SEEDS[world / 2];
			StandMap stands = worlds[world].stands();
			CrownTerritories.Session session = sessions[world];
			int cx = random.nextInt(4_000) - 2_000;
			int cz = random.nextInt(4_000) - 2_000;
			// A share of vacant candidates and a half-plane of open land: from a closed stand to a ragged edge.
			double vacant = random.nextInt(3) == 0 ? 0 : 0.5 * random.nextDouble();
			double nx = random.nextGaussian();
			double nz = random.nextGaussian();
			double off = random.nextInt(3) == 0 ? 1e9 : 40 * (random.nextDouble() - 0.2);
			int x0 = cx * 16 + 8;
			int z0 = cz * 16 + 8;
			long salt = random.nextLong();
			TreeShapePlan.Open open = (x, z) -> (x - x0) * nx + (z - z0) * nz > off;
			Vacancies vacancies = new Vacancies() {
				@Override
				public boolean vacant(int x, int z) {
					return open.open(x, z) || (Noise.key(x, z, salt) >>> 11) * 0x1.0p-53 < vacant;
				}

				@Override
				public boolean surelyVacant(int x, int z) {
					return vacant(x, z);
				}
			};
			double sx = random.nextBoolean() ? 0 : random.nextGaussian() * 0.6;
			double sz = random.nextBoolean() ? 0 : random.nextGaussian() * 0.6;
			boolean gaps = random.nextInt(4) == 0;
			TreeShapePlan.Ground ground = new TreeShapePlan.Ground() {
				@Override
				public int top(int x, int z) {
					return gaps && (Noise.key(x, z, salt + 1) & 15) == 0 ? UNKNOWN
							: 80 + (int) Math.floor(sx * (x - x0) + sz * (z - z0) + 1.2 * Math.sin(x * 0.7 + z * 0.4));
				}

				@Override
				public boolean water(int x, int z) {
					return gaps && (Noise.key(x, z, salt + 2) & 7) == 0;
				}
			};
			for (CrownTerritory t : session.chunk(cx, cz, vacancies)) {
				Species s = species[random.nextInt(species.length)];
				TreeForm form = form(random);
				if (random.nextInt(12) == 0) {
					// A structure beside the tree, or a territory of a few columns.
					int cut = random.nextInt(3) - 1;
					int side = random.nextInt(4);
					t = t.without((x, z) -> switch (side) {
						case 0 -> x - cut > x0;
						case 1 -> z + cut < z0;
						case 2 -> (Noise.key(x, z, salt + 3) & 3) == 0;
						default -> (x + z & 1) == 0;
					});
				}
				AgeClass age = random.nextInt(3) == 0 ? ages[random.nextInt(ages.length)] : stands.ageClass(t.x(), t.z());
				int y = ground.top(t.x(), t.z());
				out.add(new TreeRequest(s, t.layer(), age, seed, t.x(), y == TreeShapePlan.Ground.UNKNOWN ? 81 : y + 1, t.z(), t,
						random.nextInt(8) == 0 ? null : session.trunks(), stands, random.nextInt(6) == 0 ? null : ground,
						random.nextInt(4) == 0 ? null : open, TreeSize.ONE, form));
			}
		}
		int lone = trees / 4;
		for (int i = 0; i < lone; i++) {
			Species s = species[i % species.length];
			CrownLayer layer = CrownLayer.values()[random.nextInt(CrownLayer.values().length)];
			AgeClass age = ages[random.nextInt(ages.length)];
			TreeSize size = switch (random.nextInt(4)) {
				case 0 -> new TreeSize(0.6F, 0.6F, 0.7F);
				case 1 -> new TreeSize(1.3F, 1.4F, 1.25F);
				default -> TreeSize.ONE;
			};
			// Without a stand map: a lone, open-grown tree; with a uniform one: a stand form (the dead wood planner).
			out.add(new TreeRequest(s, layer, age, SEEDS[random.nextInt(SEEDS.length)], random.nextInt(200_000) - 100_000, 64,
					random.nextInt(200_000) - 100_000, null, null, random.nextBoolean() ? null : StandMap.uniform(age, random.nextBoolean()),
					null, null, size, form(random)));
		}
		return out;
	}

	/** The normal form in two of three trees, else any of the others (a windswept tree with a random lee side). */
	private static TreeForm form(Random random) {
		TreeForm.Kind[] kinds = TreeForm.Kind.values();
		TreeForm.Kind kind = random.nextInt(3) > 0 ? TreeForm.Kind.NORMAL : kinds[random.nextInt(kinds.length)];
		TreeForm form = TreeForm.of(kind);
		return kind == TreeForm.Kind.WINDSWEPT ? form.toward(2 * Math.PI * random.nextDouble()) : form;
	}
}
