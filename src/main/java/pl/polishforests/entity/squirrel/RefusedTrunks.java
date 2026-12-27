package pl.polishforests.entity.squirrel;

import java.util.LinkedHashMap;
import java.util.Map;
import pl.polishforests.entity.squirrel.TreeSpace.Trunk;

/**
 * The trunks a red squirrel could not take, each left out of its choices for a while (DP-290). It remembers all of them: with
 * only the last one a squirrel under a step of the ground, whose trunks are all out of its reach, tried two of them in turn
 * for minutes; with all of them left out it has no trunk to choose and feeds on the ground instead.
 */
final class RefusedTrunks {
	/** Most trunks it holds, more than a run chooses among ({@link SquirrelMind#CHOICES}); past them it forgets the oldest. */
	static final int MOST = 8;

	/** The trunks in the order they refused, each with the tick from which it may be chosen again. */
	private final Map<Trunk, Long> until = new LinkedHashMap<>();

	/** Leaves the trunk out until the tick. */
	void add(Trunk t, long untilTick) {
		until.remove(t);
		until.put(t, untilTick);
		if (until.size() > MOST) {
			until.remove(until.keySet().iterator().next());
		}
	}

	/** Whether the trunk is left out now. */
	boolean has(Trunk t, long now) {
		Long tick = until.get(t);
		return tick != null && now < tick;
	}
}
