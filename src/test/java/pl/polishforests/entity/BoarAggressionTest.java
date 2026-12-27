package pl.polishforests.entity;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.lang.reflect.Field;
import java.util.List;
import net.minecraft.world.entity.Mob;
import net.minecraft.world.entity.ai.attributes.AttributeSupplier;
import net.minecraft.world.entity.ai.attributes.Attributes;
import net.minecraft.world.phys.AABB;
import org.junit.jupiter.api.Test;
import pl.polishforests.block.GameRegistries;
import pl.polishforests.block.RegistrySnapshot;
import pl.polishforests.entity.wildboar.BoarAggression;
import pl.polishforests.entity.wildboar.WarnCharge;
import pl.polishforests.entity.wildboar.WildBoar;

/**
 * Track HG, step FA-A of the 1.1 plan (docs/07 §2.5, docs/00 I.22): the rules of the moderate aggression of the wild boar
 * that need no world ({@link BoarAggression}); the boars in a world are the fauna game test's aggression trials
 * ({@code -Psites=aggression}).
 */
class BoarAggressionTest {
	static {
		GameRegistries.bootstrap();
	}

	private static final float MAX = 20.0F;

	@Test
	void onlyAGrownHealthyBoarWithTheRuleOnAndNotOnPeacefulAttacks() {
		long calm = BoarAggression.COOLDOWN;
		assertTrue(BoarAggression.mayAttack(true, false, false, MAX, MAX, calm));
		// The game rule off: as in 1.0, never.
		assertFalse(BoarAggression.mayAttack(false, false, false, MAX, MAX, calm));
		// Peaceful: never.
		assertFalse(BoarAggression.mayAttack(true, true, false, MAX, MAX, calm));
		// The young never attack.
		assertFalse(BoarAggression.mayAttack(true, false, true, MAX, MAX, calm));
		// At half of its health a boar only flees; just above it still attacks.
		assertFalse(BoarAggression.mayAttack(true, false, false, MAX * BoarAggression.FLEE_HEALTH, MAX, calm));
		assertTrue(BoarAggression.mayAttack(true, false, false, MAX * BoarAggression.FLEE_HEALTH + 0.5F, MAX, calm));
		// After an attack only flight for the cooldown.
		assertFalse(BoarAggression.mayAttack(true, false, false, MAX, MAX, BoarAggression.COOLDOWN - 1));
	}

	@Test
	void anAttackAfterAHitOnAGrownBoarIsOneOrTwoStrikes() {
		assertEquals(1, BoarAggression.plannedStrikes(false, 0.0F));
		assertEquals(1, BoarAggression.plannedStrikes(false, 0.49F));
		assertEquals(2, BoarAggression.plannedStrikes(false, 0.5F));
		assertEquals(2, BoarAggression.plannedStrikes(false, 0.999F));
		assertEquals(2, BoarAggression.MAX_STRIKES);
	}

	@Test
	void aBoarThatDefendsAYoungOneStrikesOnce() {
		// The user's decision of 2026-12-26 (docs/00 I.52, DP-264): at most 3 strikes for a hit piglet, not 6.
		for (float roll : new float[] {0.0F, 0.49F, 0.5F, 0.999F}) {
			assertEquals(1, BoarAggression.plannedStrikes(true, roll), "roll " + roll);
		}
	}

	@Test
	void anAttackBreaksOffAfterItsStrikesAtHalfHealthFarOrLate() {
		assertFalse(BoarAggression.breaksOff(0, 2, MAX, MAX, 3, 0));
		assertFalse(BoarAggression.breaksOff(1, 2, MAX, MAX, 3, 40));
		assertTrue(BoarAggression.breaksOff(1, 1, MAX, MAX, 3, 40), "its strikes done");
		assertTrue(BoarAggression.breaksOff(2, 2, MAX, MAX, 3, 40), "its strikes done");
		assertTrue(BoarAggression.breaksOff(0, 2, MAX * BoarAggression.FLEE_HEALTH, MAX, 3, 40), "half of its health");
		assertTrue(BoarAggression.breaksOff(0, 2, MAX, MAX, BoarAggression.GIVE_UP + 0.1, 40), "the player too far");
		assertTrue(BoarAggression.breaksOff(0, 2, MAX, MAX, 3, BoarAggression.ANGER_TICKS), "too long");
		// An attack goes on a little beyond the reach of a provocation (a boar hit at the edge does not give up at once).
		assertTrue(BoarAggression.PROVOKE_RADIUS < BoarAggression.GIVE_UP);
		assertFalse(BoarAggression.breaksOff(0, 2, MAX, MAX, BoarAggression.PROVOKE_RADIUS + 1, 2), "pushed back past the reach");
		assertTrue(BoarAggression.DEFENDERS >= 1 && BoarAggression.DEFENDERS <= 3, "a moderate sounder defence");
	}

	@Test
	void aWarnedPlayerWhoComesCloserGetsTheRealCharge() {
		// The warning stops 2.5-3 blocks short of the player: a player who stays gets no charge (C6 kept for the warning).
		assertTrue(WarnCharge.STOP_SHORT >= BoarAggression.CHARGE_DISTANCE);
		assertEquals(2.5, BoarAggression.CHARGE_DISTANCE);
		assertFalse(BoarAggression.chargesAfterWarning(10, 2.9, 2.9, 2.9), "stays where he was");
		// Her own run-out brings her closer than 2.5, the player has not moved: no charge.
		assertFalse(BoarAggression.chargesAfterWarning(10, 2.3, 3.0, 3.0), "only the sow slid closer");
		// He steps up to her: the charge.
		assertTrue(BoarAggression.chargesAfterWarning(10, 1.8, 1.8, 3.0));
		assertTrue(BoarAggression.chargesAfterWarning(BoarAggression.WARN_WATCH, 2.0, 2.0, 3.0));
		// Closer to her place but still 2.5 or more from her (she has gone): no charge.
		assertFalse(BoarAggression.chargesAfterWarning(10, 2.5, 1.0, 3.0));
		// Too late after the warning, or before it ended.
		assertFalse(BoarAggression.chargesAfterWarning(BoarAggression.WARN_WATCH + 1, 1.8, 1.8, 3.0));
		assertFalse(BoarAggression.chargesAfterWarning(-1, 1.8, 1.8, 3.0));
		assertTrue(BoarAggression.WARN_WATCH > WarnCharge.STAND_TICKS, "the watch outlasts her stand");
	}

	@Test
	void theBoarHasTheDamageAndKnockbackOfItsStrike() {
		AttributeSupplier attributes = WildBoar.createAttributes().build();
		assertEquals(3.0, attributes.getBaseValue(Attributes.ATTACK_DAMAGE), 1e-9, "3 (1.5 hearts) on Normal");
		assertEquals(BoarAggression.ATTACK_KNOCKBACK, attributes.getBaseValue(Attributes.ATTACK_KNOCKBACK), 1e-9);
		assertTrue(BoarAggression.ATTACK_KNOCKBACK > 0, "the charge knocks back");
		// The attack fields are not saved: the saved fields of the boar stay those of 1.0.
		assertEquals(List.of(WildBoar.TAG_MALE, WildBoar.TAG_SENIORITY), WildBoar.SAVED_FIELDS);
	}

	@Test
	void theGameRuleIsOnByDefault() {
		assertTrue(RegistrySnapshot.lines().contains("gamerule polishforests:boar_aggression type=boolean default=true"));
	}

	/** The ground of a run along x from 0.5 at the feet height 64: the height of the feet over the cells x = 0, 1, 2 ..., 0 for no ground. */
	private static boolean holds(double run, int... feet) {
		return BoarAggression.groundHolds((x, y, z) -> z == 0 && x >= 0 && x < feet.length && feet[x] == y, 0.5, 64, 0.5, 1, 0, run);
	}

	@Test
	void aBoarRunsStraightOnlyOverGroundThatCarriesIt() {
		assertTrue(holds(3, 64, 64, 64, 64), "flat ground");
		assertTrue(holds(3, 64, 65, 65, 64), "a step up and down again");
		assertTrue(holds(3, 64, 63, 62, 61), "a slope of one block in one block");
		assertFalse(holds(3, 64, 64, 0, 64), "a hole in the middle");
		assertFalse(holds(3, 64, 64, 64, 0), "a hole right in front of the player");
		assertFalse(holds(3, 64, 64, 62, 62), "a drop of two blocks");
		assertFalse(holds(3, 64, 64, 66, 66), "a bank of two blocks");
		assertTrue(holds(2.4, 64, 64, 64, 0), "a hole behind the end of the run does not matter");
		assertTrue(holds(0.2, 64), "the last bit of the way");
		assertFalse(holds(0.7, 64, 0), "also a run shorter than a block is checked to its end");
	}

	@Test
	void theGroundIsCheckedAlongTheDirectionOfTheRun() {
		double d = Math.sqrt(0.5);
		// Diagonal ground: the cells (0, 0), (1, 1), (2, 2) and their neighbours on the line hold, the hole at (2, 2) does not.
		BoarAggression.Ground whole = (x, y, z) -> y == 64 && Math.abs(x - z) <= 1;
		BoarAggression.Ground hole = (x, y, z) -> whole.holds(x, y, z) && !(x == 2 && z == 2);
		assertTrue(BoarAggression.groundHolds(whole, 0.5, 64, 0.5, d, d, 3.5));
		assertFalse(BoarAggression.groundHolds(hole, 0.5, 64, 0.5, d, d, 3.5));
		assertTrue(BoarAggression.groundHolds(whole, 2.5, 64, 2.5, -d, -d, 3), "backwards along both axes");
		assertFalse(BoarAggression.groundHolds(hole, 3.5, 64, 3.5, -d, -d, 3));
	}

	/** A box of width w and height h standing at (x, y, z) (feet in the middle of its bottom). */
	private static AABB box(double x, double y, double z, double w, double h) {
		return new AABB(x - w / 2, y, z - w / 2, x + w / 2, y + h, z + w / 2);
	}

	@Test
	void theStrikeReachesAPlayerOnAStepOfOneBlockButNotHigher() throws ReflectiveOperationException {
		// The sideways reach is vanilla's (Mob.DEFAULT_ATTACK_REACH).
		Field f = Mob.class.getDeclaredField("DEFAULT_ATTACK_REACH");
		f.setAccessible(true);
		assertEquals(f.getDouble(null), BoarAggression.REACH, 1e-12);
		AABB boar = box(0, 64, 0, WildBoar.PROFILE.width(), WildBoar.PROFILE.height());
		// Beside the boar, at its height: in reach up to its box plus the reach plus half of the player's width.
		double edge = 0.45 + BoarAggression.REACH + 0.3;
		assertTrue(BoarAggression.inReach(boar, box(edge - 0.05, 64, 0, 0.6, 1.8)));
		assertFalse(BoarAggression.inReach(boar, box(edge + 0.05, 64, 0, 0.6, 1.8)), "beyond the reach");
		// DP-269: the player on a step of one block right in front of the boar: vanilla's box (grown only sideways) misses him.
		AABB onStep = box(1.2, 65, 0, 0.6, 1.8);
		assertFalse(boar.inflate(BoarAggression.REACH, 0, BoarAggression.REACH).intersects(onStep), "vanilla's reach misses him");
		assertTrue(BoarAggression.inReach(boar, onStep), "the boar reaches him");
		// A block and a slab or two blocks higher: never.
		assertFalse(BoarAggression.inReach(boar, box(1.2, 65.5, 0, 0.6, 1.8)));
		assertFalse(BoarAggression.inReach(boar, box(1.2, 66, 0, 0.6, 1.8)));
		// A player one block lower is reached as by vanilla.
		assertTrue(BoarAggression.inReach(boar, box(1.2, 63, 0, 0.6, 1.8)));
		assertTrue(WildBoar.PROFILE.height() + BoarAggression.REACH_UP < 1.5, "less than a block and a slab above its feet");
	}
}
