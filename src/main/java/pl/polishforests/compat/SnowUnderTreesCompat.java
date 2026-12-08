package pl.polishforests.compat;

import java.util.concurrent.atomic.LongAdder;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.world.level.block.state.BlockState;
import pl.polishforests.PolishForests;

/**
 * Compatibility with Snow Under Trees (step F3 of the 1.0 plan, CP1-e; mod id {@value #MOD_ID}, optional, never a
 * dependency). That mod lays snow under the leaves of {@code #minecraft:leaves} while it snows (with Serene Seasons: when
 * the season makes the biome cold enough), walking down through {@code #minecraft:leaves} and {@code #minecraft:logs} to
 * the ground; all leaves, thin trunks, root flares and full logs of this mod are in those tags, so it works under this
 * mod's trees without any hook.
 *
 * <p>Its snow replaces any block whose state is replaceable, and the melt of Serene Seasons leaves air, so one winter would
 * clear the herb layer and the litter of this mod's forests (bilberry, bracken, ferns, needle litter) under every crown. The
 * hook of {@code polishforests.compat.mixins.json} keeps the snow off a block of this mod, as vanilla's snowfall in the open
 * only lands on air: the plant stays, the snow covers the bare ground, the grass and the moss around it. Vanilla's own
 * grass under trees is left to Snow Under Trees, as in any world. The mod adds no snow at world generation in this mod's
 * biomes (none is colder than its threshold of 0.15), so the generated world does not change.
 */
public final class SnowUnderTreesCompat {
	public static final String MOD_ID = "snowundertrees";
	/** Snow placements of Snow Under Trees turned away from a block of this mod (game tests check that the hook runs). */
	public static final LongAdder SPARED = new LongAdder();

	private SnowUnderTreesCompat() {
	}

	/** True when Snow Under Trees must not lay snow in place of this block: any block of this mod. */
	public static boolean spares(BlockState state) {
		return !state.isAir() && PolishForests.MOD_ID.equals(BuiltInRegistries.BLOCK.getKey(state.getBlock()).getNamespace());
	}
}
