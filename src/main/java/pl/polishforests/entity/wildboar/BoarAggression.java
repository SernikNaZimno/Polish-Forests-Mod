package pl.polishforests.entity.wildboar;

import net.minecraft.world.phys.AABB;

/**
 * The rules of the moderate aggression of the wild boar (track HG, step FA-A of the 1.1 plan, docs/07 §2.5; docs/00 I.22
 * changes C6 of G.3), in plain numbers so that JUnit checks them without a world.
 *
 * <ul>
 * <li>The boar is <b>neutral</b>: a grown boar attacks a player who hit it, and a grown sow attacks a player who hit an
 * animal of her sounder, when the player is within {@value #PROVOKE_RADIUS} blocks; at most {@value #DEFENDERS} boars of
 * one sounder take part (the hit animal, the mother of a hit young one, then the nearest). A lone male (odyniec) attacks
 * only when it is hit itself. The young never attack. No attack on other animals.
 * <li>An attack is {@linkplain #plannedStrikes 1 or 2 strikes}, always 1 in defence of a young one (the user's decision,
 * docs/00 I.52: at most {@value #DEFENDERS} strikes for a hit piglet); the boar breaks off after them, when its health falls to
 * {@value #FLEE_HEALTH} of the maximum, when the player is beyond {@value #GIVE_UP} blocks, or after {@value #ANGER_TICKS}
 * ticks, and then flees with its sounder as in 1.0. For {@value #COOLDOWN} ticks after an attack it only flees.
 * <li>A <b>sow with young</b> (March to June) still warns first ({@link WarnCharge}, unchanged); if the warned player then
 * comes closer than {@value #CHARGE_DISTANCE} blocks, she charges for real: one strike with knockback, then flight.
 * <li>The damage is {@value #ATTACK_DAMAGE} (1.5 hearts) on Normal; vanilla scales the attack of a mob with the difficulty
 * (Easy 2.5, Hard 4.5); on Peaceful the boar never attacks. With the game rule {@code polishforests:boar_aggression} off the
 * boar behaves as in 1.0 (no attack at all).
 * </ul>
 */
public final class BoarAggression {
	/** Distance (blocks) from a boar to the player within which a hit provokes it (and its sounder). */
	public static final double PROVOKE_RADIUS = 20;
	/**
	 * Distance (blocks) of the player at which an attacking boar gives up: a little beyond {@value #PROVOKE_RADIUS}, so that a
	 * boar provoked near the edge (and pushed back by the hit) does not give up at once.
	 */
	public static final double GIVE_UP = 24;
	/** Most boars of one sounder that attack after one hit. */
	public static final int DEFENDERS = 3;
	/** Most strikes of one attack. */
	public static final int MAX_STRIKES = 2;
	/** Share of the maximum health at or below which a boar does not attack (and an attacking one breaks off). */
	public static final float FLEE_HEALTH = 0.5F;
	/** Longest attack (ticks): a boar that cannot reach the player gives up. */
	public static final int ANGER_TICKS = 200;
	/** Ticks between two strikes of one attack. */
	public static final int STRIKE_INTERVAL = 20;
	/** Ticks after an attack during which the boar only flees (no new attack). */
	public static final int COOLDOWN = 600;
	/** The speed modifier of the attack run (a running boar is faster than a sprinting player). */
	public static final float SPEED = 1.8F;
	/** Distance (blocks, horizontal) within which an attacking boar runs straight at the player, without a path. */
	public static final double RUSH = 4.0;
	/** The attack damage on Normal (vanilla scales it with the difficulty) and the knockback of a strike. */
	public static final double ATTACK_DAMAGE = 3.0;
	public static final double ATTACK_KNOCKBACK = 1.0;
	/** Distance (blocks) from a warning sow closer than which the warned player provokes a real charge. */
	public static final double CHARGE_DISTANCE = 2.5;
	/**
	 * How much closer (blocks) the warned player must have come to the place where the sow stood after her warning charge:
	 * the sow's own run-out (she may slide a little closer than she stops) never provokes a charge.
	 */
	public static final double APPROACH_MIN = 0.5;
	/**
	 * Vanilla's melee reach of a mob (blocks) around its box, sideways ({@code Mob.DEFAULT_ATTACK_REACH}, private there): a
	 * mob strikes a target whose box meets its own box grown by this much to the sides.
	 */
	public static final double REACH = Math.sqrt(2.04F) - 0.6F;
	/**
	 * Step H2 of track HG (1.1, DP-269): how far above the top of its box a boar reaches. Vanilla grows the box of a mob only
	 * to the sides, so a mob of player height reaches a player standing one block higher, but the boar (15 px high) does
	 * not: its real charge at a player on a step of one block ended with no strike. With this a boar reaches a player
	 * whose feet are less than 1.5 blocks above its own (a step of one block), never one on a block and a slab or higher.
	 */
	public static final double REACH_UP = 0.55;
	/** Ticks from the end of the warning charge during which a closer approach provokes the real charge. */
	public static final int WARN_WATCH = WarnCharge.STAND_TICKS + 60;

	private BoarAggression() {
	}

	/**
	 * Whether a boar may start an attack: the game rule on, not Peaceful, a grown boar above {@value #FLEE_HEALTH} of its
	 * health, at least {@value #COOLDOWN} ticks after its last attack.
	 */
	public static boolean mayAttack(boolean rule, boolean peaceful, boolean young, float health, float maxHealth, long sinceLastAttack) {
		return rule && !peaceful && !young && health > maxHealth * FLEE_HEALTH && sinceLastAttack >= COOLDOWN;
	}

	/**
	 * The strikes of an attack after a hit: 1 when the hit animal is a young one ({@code youngHit}), else 1 or 2 (half each);
	 * a real charge of a sow is always 1.
	 */
	public static int plannedStrikes(boolean youngHit, float roll) {
		return youngHit || roll < 0.5F ? 1 : MAX_STRIKES;
	}

	/** Whether an attack ends: its strikes done, the boar's health at {@value #FLEE_HEALTH}, the player too far or the time up. */
	public static boolean breaksOff(int strikes, int planned, float health, float maxHealth, double distance, long ticks) {
		return strikes >= planned || health <= maxHealth * FLEE_HEALTH || distance > GIVE_UP || ticks >= ANGER_TICKS;
	}

	/**
	 * Whether a warned player provokes the real charge of a sow: within {@value #WARN_WATCH} ticks of the end of her warning
	 * charge, closer than {@value #CHARGE_DISTANCE} blocks to her, and at least {@value #APPROACH_MIN} blocks closer to the
	 * place where she stood than he was then (horizontal distances).
	 */
	public static boolean chargesAfterWarning(long sinceStand, double toSow, double toStandNow, double toStandThen) {
		return sinceStand >= 0 && sinceStand <= WARN_WATCH && toSow < CHARGE_DISTANCE && toStandNow <= toStandThen - APPROACH_MIN;
	}

	/** The ground of a straight run ({@link #groundHolds}). */
	@FunctionalInterface
	public interface Ground {
		/** Whether a boar can stand in the cell: firm ground under it and nothing in it that stops, drowns or hurts the boar. */
		boolean holds(int x, int y, int z);
	}

	/**
	 * Whether the ground carries a boar on a straight run at the player (DP-265): {@code run} blocks from (x, y, z), y the cell
	 * of its feet, in the direction (dx, dz) of length 1. The cells under the middle of the boar all hold it, each at most
	 * one block above or below the one before. Otherwise the boar keeps to its path, which goes around a pit and a fire.
	 */
	public static boolean groundHolds(Ground ground, double x, int y, double z, double dx, double dz, double run) {
		int feet = y;
		for (double step = 0.5;; step += 0.5) {
			double at = Math.min(step, run);
			int cx = (int) Math.floor(x + dx * at);
			int cz = (int) Math.floor(z + dz * at);
			if (!ground.holds(cx, feet, cz)) {
				if (ground.holds(cx, feet + 1, cz)) {
					feet++;
				} else if (ground.holds(cx, feet - 1, cz)) {
					feet--;
				} else {
					return false;
				}
			}
			if (step >= run) {
				return true;
			}
		}
	}

	/**
	 * Step H2 of track HG (1.1, DP-269): whether a boar with the box {@code boar} reaches a target with the box {@code target}:
	 * vanilla's melee reach ({@link #REACH} to the sides) and {@link #REACH_UP} above its box. A strike also needs the line
	 * of sight (as vanilla's melee attack), so no strike goes through blocks.
	 */
	public static boolean inReach(AABB boar, AABB target) {
		return new AABB(boar.minX - REACH, boar.minY, boar.minZ - REACH, boar.maxX + REACH, boar.maxY + REACH_UP, boar.maxZ + REACH)
				.intersects(target);
	}
}
