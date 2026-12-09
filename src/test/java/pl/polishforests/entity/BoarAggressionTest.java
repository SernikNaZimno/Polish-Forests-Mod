package pl.polishforests.entity;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.util.List;
import net.minecraft.world.entity.ai.attributes.AttributeSupplier;
import net.minecraft.world.entity.ai.attributes.Attributes;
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
	void anAttackIsOneOrTwoStrikes() {
		assertEquals(1, BoarAggression.plannedStrikes(0.0F));
		assertEquals(1, BoarAggression.plannedStrikes(0.49F));
		assertEquals(2, BoarAggression.plannedStrikes(0.5F));
		assertEquals(2, BoarAggression.plannedStrikes(0.999F));
		assertEquals(2, BoarAggression.MAX_STRIKES);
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
}
