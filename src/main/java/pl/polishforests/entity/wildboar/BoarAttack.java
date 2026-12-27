package pl.polishforests.entity.wildboar;

import java.util.Set;
import java.util.concurrent.atomic.LongAdder;
import net.minecraft.core.BlockPos;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.world.entity.ai.behavior.declarative.MemoryCondition;
import net.minecraft.world.entity.ai.memory.MemoryModuleType;
import net.minecraft.world.entity.ai.memory.WalkTarget;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.level.pathfinder.PathType;
import net.minecraft.world.level.pathfinder.WalkNodeEvaluator;
import net.minecraft.world.phys.AABB;
import net.tslat.smartbrainlib.api.core.behaviour.base.ExtendedBehaviour;
import net.tslat.smartbrainlib.library.object.MemoryTest;
import net.tslat.smartbrainlib.util.BrainUtil;
import org.jspecify.annotations.Nullable;

/**
 * The attack of a provoked wild boar (track HG, step FA-A of the 1.1 plan; the rules in {@link BoarAggression}): while the
 * memory of the attack target ({@link MemoryModuleType#ATTACK_TARGET}, set by {@link WildBoar#provoke}) holds a player, the
 * boar runs at him and strikes when he is within its reach ({@link #inReach}: vanilla's melee reach of a mob, a little
 * higher for the low boar, and the line of sight), once in
 * {@value BoarAggression#STRIKE_INTERVAL} ticks, with the damage and the knockback of its attributes. The attack ends when
 * {@link WildBoar#attackGoesOn} says so (its strikes done, half of its health lost, the player too far or gone, the game rule
 * off or Peaceful) or after {@value BoarAggression#ANGER_TICKS} ticks; then the boar flees ({@link WildBoar#endAttack}).
 */
public class BoarAttack extends ExtendedBehaviour<WildBoar> {
	/** Attacks started, strikes and real charges of sows (for the census of the fauna game test). */
	public static final LongAdder ATTACKS = new LongAdder();
	public static final LongAdder STRIKES = new LongAdder();
	/** Strikes tried in reach, also those that did not land (the player's invulnerable ticks after a hit). */
	public static final LongAdder SWINGS = new LongAdder();
	public static final LongAdder CHARGES = new LongAdder();
	private static final MemoryTest MEMORIES = MemoryTest.builder(2).hasMemory(MemoryModuleType.ATTACK_TARGET)
			.usesMemory(MemoryModuleType.WALK_TARGET);

	private long nextStrike;

	public BoarAttack() {
		runFor(b -> BoarAggression.ANGER_TICKS);
	}

	@Override
	public Set<MemoryCondition<?, ?>> getMemoryRequirements() {
		return MEMORIES;
	}

	/** The player in the boar's memory of the attack target, or null. */
	static @Nullable Player target(WildBoar boar) {
		return BrainUtil.getMemory(boar, MemoryModuleType.ATTACK_TARGET) instanceof Player p ? p : null;
	}

	@Override
	protected boolean checkExtraStartConditions(ServerLevel level, WildBoar boar) {
		Player p = target(boar);
		if (p == null || !boar.attackGoesOn(p)) {
			// A target that is no longer valid (or a provocation the boar cannot follow) is dropped at once, as an attack that
			// ended: with the cooldown and the flight, no planned strikes left over (DP-266).
			boar.endAttack();
			return false;
		}
		return true;
	}

	@Override
	protected void start(WildBoar boar) {
		nextStrike = boar.level().getGameTime();
		aim(boar);
	}

	private static void aim(WildBoar boar) {
		Player p = target(boar);
		if (p != null) {
			BrainUtil.setMemory(boar, MemoryModuleType.WALK_TARGET, new WalkTarget(p, BoarAggression.SPEED, 0));
		}
	}

	@Override
	protected boolean shouldKeepRunning(WildBoar boar) {
		Player p = target(boar);
		return p != null && boar.attackGoesOn(p);
	}

	@Override
	protected void tick(WildBoar boar) {
		Player p = target(boar);
		if (p == null || !(boar.level() instanceof ServerLevel level)) {
			return;
		}
		boar.getLookControl().setLookAt(p, 30.0F, 30.0F);
		long now = level.getGameTime();
		if (now >= nextStrike && inReach(boar, p)) {
			nextStrike = now + BoarAggression.STRIKE_INTERVAL;
			boar.strike(level, p);
		}
		boolean rush = rushes(boar, p);
		boar.noteApproach(p, rush);
		if (rush) {
			// The last blocks straight at him, without a path: a path to the block of a player among plants, stones and roots
			// may end short of him (the FA-A census saw boars stop 2.4 blocks off and give up after 200 ticks).
			if (BrainUtil.hasMemory(boar, MemoryModuleType.WALK_TARGET)) {
				BrainUtil.clearMemory(boar, MemoryModuleType.WALK_TARGET);
				boar.getNavigation().stop();
			}
			boar.getMoveControl().setWantedPosition(p.getX(), p.getY(), p.getZ(), BoarAggression.SPEED);
		} else if (now % 5 == 0 || !boar.getNavigation().isInProgress()) {
			aim(boar);
		}
	}

	/**
	 * Step H2 of track HG (1.1, DP-269): whether the player is within the boar's strike: {@link BoarAggression#inReach} (also
	 * a player on a step of one block, whom vanilla's reach of a mob as low as the boar misses) and in its line of sight, as
	 * vanilla's melee attack (no strike through a block). A boar that never gets in reach gives up after
	 * {@value BoarAggression#ANGER_TICKS} ticks, as before.
	 */
	static boolean inReach(WildBoar boar, Player p) {
		return BoarAggression.inReach(boar.getBoundingBox(), p.getBoundingBox()) && boar.hasLineOfSight(p);
	}

	/**
	 * Whether the boar runs straight at the player: within {@value BoarAggression#RUSH} blocks, about at his height, nothing
	 * in the way (its box, lifted by a step, swept up to him: a trunk or a rock between them keeps it on its path), and
	 * ground that carries it all the way (DP-265: a pit, water or a fire between them keeps it on its path too).
	 */
	private static boolean rushes(WildBoar boar, Player p) {
		double dx = p.getX() - boar.getX();
		double dz = p.getZ() - boar.getZ();
		double len = Math.sqrt(dx * dx + dz * dz);
		if (len > BoarAggression.RUSH || Math.abs(p.getY() - boar.getY()) > 1.0) {
			return false;
		}
		double run = len - (boar.getBbWidth() + p.getBbWidth()) / 2;
		if (run <= 0) {
			return true;
		}
		AABB box = boar.getBoundingBox().move(0, boar.maxUpStep(), 0).deflate(0.05);
		return boar.level().noCollision(boar, box.expandTowards(dx / len * run, 0, dz / len * run)) && BoarAggression.groundHolds(
				(x, y, z) -> holds(boar, x, y, z), boar.getX(), boar.getBlockY(), boar.getZ(), dx / len, dz / len, run);
	}

	/** Whether the boar can stand in the cell, as its paths see it: firm ground, no water, fire, thorns or powder snow. */
	private static boolean holds(WildBoar boar, int x, int y, int z) {
		PathType type = WalkNodeEvaluator.getPathTypeStatic(boar, new BlockPos(x, y, z));
		return type != PathType.OPEN && type != PathType.ON_TOP_OF_POWDER_SNOW && boar.getPathfindingMalus(type) >= 0;
	}

	@Override
	protected void stop(WildBoar boar) {
		boar.endAttack();
	}
}
