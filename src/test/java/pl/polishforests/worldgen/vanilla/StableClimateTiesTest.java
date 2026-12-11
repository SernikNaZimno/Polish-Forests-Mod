package pl.polishforests.worldgen.vanilla;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNotEquals;
import static org.junit.jupiter.api.Assertions.assertNotNull;

import com.mojang.datafixers.util.Pair;
import java.util.ArrayList;
import java.util.List;
import net.minecraft.world.level.biome.Climate;
import org.junit.jupiter.api.Test;

/**
 * Step W1S2, stage 2 (docs/00 I.33 Q3-g, docs/04 DP-270): the vanilla R-tree of a climate parameter list keeps the leaf
 * the thread found last on a tie, so a climate point at the same distance from two biomes gets the biome of the thread's
 * previous lookup (in the plains window of the determinism test a lattice point of the forest blend tied {@code forest}
 * and {@code plains}, and one world in five read {@code plains}). The test builds such a tie, shows that the plain lookup
 * depends on the order of the lookups (so it catches a lookup that keeps the hint again), and that the lookup of
 * {@link StableClimateTies} gives the same biome in any order and on any thread.
 */
class StableClimateTiesTest {
	/** Two biomes whose temperature ranges touch at 0, so a point at temperature 0 lies in both (fitness 0 for both). */
	private static Climate.ParameterList<String> tiedList() {
		List<Pair<Climate.ParameterPoint, String>> values = new ArrayList<>();
		values.add(Pair.of(Climate.parameters(Climate.Parameter.span(-1.0F, 0.0F), Climate.Parameter.point(0), Climate.Parameter.point(0),
				Climate.Parameter.point(0), Climate.Parameter.point(0), Climate.Parameter.point(0), 0), "forest"));
		values.add(Pair.of(Climate.parameters(Climate.Parameter.span(0.0F, 1.0F), Climate.Parameter.point(0), Climate.Parameter.point(0),
				Climate.Parameter.point(0), Climate.Parameter.point(0), Climate.Parameter.point(0), 0), "plains"));
		// A few more biomes elsewhere, so the tree has inner nodes.
		for (int i = 0; i < 12; i++) {
			float h = -1 + i / 6.0F;
			values.add(Pair.of(Climate.parameters(Climate.Parameter.point(0), Climate.Parameter.span(h, h + 0.1F), Climate.Parameter.point(1),
					Climate.Parameter.point(0), Climate.Parameter.point(0), Climate.Parameter.point(0), 0), "other" + i));
		}
		return new Climate.ParameterList<>(values);
	}

	private static final Climate.TargetPoint TIE = Climate.target(0, 0, 0, 0, 0, 0);
	private static final Climate.TargetPoint COLD = Climate.target(-0.5F, 0, 0, 0, 0, 0);
	private static final Climate.TargetPoint WARM = Climate.target(0.5F, 0, 0, 0, 0, 0);

	@Test
	void tieIsATie() {
		Climate.ParameterList<String> list = tiedList();
		long forest = list.values().get(0).getFirst().fitness(TIE);
		long plains = list.values().get(1).getFirst().fitness(TIE);
		assertEquals(forest, plains, "the test point must tie the two biomes");
	}

	@Test
	void plainLookupDependsOnTheOrder() {
		Climate.ParameterList<String> list = tiedList();
		assertEquals("forest", list.findValue(COLD));
		String afterCold = list.findValue(TIE);
		assertEquals("plains", list.findValue(WARM));
		String afterWarm = list.findValue(TIE);
		assertNotEquals(afterCold, afterWarm, "the vanilla R-tree no longer keeps its hint on a tie: StableClimateTies may go");
	}

	@Test
	void stableLookupIsTheSameInAnyOrder() throws Exception {
		Climate.ParameterList<String> list = tiedList();
		ThreadLocal<?> hint = StableClimateTies.hint(list);
		assertNotNull(hint, "the hint of the R-tree is reachable (field names of the game)");
		String reference = StableClimateTies.find(list, hint, TIE);
		for (Climate.TargetPoint before : List.of(COLD, WARM, TIE, COLD, WARM)) {
			list.findValue(before);
			assertEquals(reference, StableClimateTies.find(list, hint, TIE), "after a lookup at " + before);
		}
		// Another thread, after its own lookups, gets the same biome.
		String[] other = new String[2];
		Thread t = new Thread(() -> {
			list.findValue(WARM);
			other[0] = StableClimateTies.find(list, hint, TIE);
			list.findValue(COLD);
			other[1] = StableClimateTies.find(list, hint, TIE);
		});
		t.start();
		t.join();
		assertEquals(reference, other[0]);
		assertEquals(reference, other[1]);
	}
}
