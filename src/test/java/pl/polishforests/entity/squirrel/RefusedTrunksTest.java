package pl.polishforests.entity.squirrel;

import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertTrue;

import org.junit.jupiter.api.Test;
import pl.polishforests.entity.squirrel.TreeSpace.Trunk;

/**
 * DP-290 (1.1, the control census of rc.2): a red squirrel leaves every trunk it could not take out of its choices for a
 * while, not only the last one: under a step of the ground with two trunks on it, it tried the two in turn for minutes.
 */
class RefusedTrunksTest {
	private static final int TICKS = 200;

	@Test
	void everyRefusedTrunkIsLeftOutUntilItsTimeIsOver() {
		Trunk a = new Trunk(10, 20, 66, 80);
		Trunk b = new Trunk(12, 20, 66, 74);
		RefusedTrunks refused = new RefusedTrunks();
		assertFalse(refused.has(a, 1000));
		refused.add(a, 1000 + TICKS);
		refused.add(b, 1010 + TICKS);
		// the second refusal does not bring the first trunk back
		assertTrue(refused.has(a, 1020));
		assertTrue(refused.has(b, 1020));
		assertFalse(refused.has(new Trunk(14, 20, 66, 80), 1020));
		// each its own time
		assertTrue(refused.has(a, 1199));
		assertFalse(refused.has(a, 1200));
		assertTrue(refused.has(b, 1209));
		assertFalse(refused.has(b, 1210));
	}

	@Test
	void anotherRefusalStartsTheTimeAgain() {
		Trunk a = new Trunk(0, 0, 64, 70);
		RefusedTrunks refused = new RefusedTrunks();
		refused.add(a, 100);
		refused.add(a, 300);
		assertTrue(refused.has(a, 299));
		assertFalse(refused.has(a, 300));
	}

	@Test
	void itHoldsEveryTrunkOfAChoiceAndForgetsTheOldestFirst() {
		RefusedTrunks refused = new RefusedTrunks();
		int most = RefusedTrunks.MOST;
		// a run chooses among up to SquirrelMind.CHOICES trunks: all of them may refuse
		assertTrue(most >= SquirrelMind.CHOICES, "holds " + most);
		for (int i = 0; i <= most; i++) {
			refused.add(new Trunk(i, 0, 64, 70), 1000 + i);
		}
		assertFalse(refused.has(new Trunk(0, 0, 64, 70), 500));
		for (int i = 1; i <= most; i++) {
			assertTrue(refused.has(new Trunk(i, 0, 64, 70), 500), "trunk " + i);
		}
	}
}
