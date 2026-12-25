package pl.polishforests.block;

import java.util.Map;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Direction;
import net.minecraft.world.level.BlockGetter;
import net.minecraft.world.level.block.Blocks;
import net.minecraft.world.level.block.entity.BlockEntity;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.material.FluidState;
import org.jspecify.annotations.Nullable;

/** Worlds of the trunk tests: block getters over a map of states, not a level (as a region of world generation). */
final class TrunkWorlds {
	private TrunkWorlds() {
	}

	/** The states of the map, air elsewhere; the map may change afterwards. */
	static BlockGetter getter(Map<BlockPos, BlockState> states) {
		return getter(states, null);
	}

	/**
	 * What the views that mesh the section of {@code meshed} read of the map (Sodium: that section grown by 2 blocks, vanilla by
	 * 16); a block further away is an error.
	 */
	static BlockGetter window(Map<BlockPos, BlockState> states, BlockPos meshed) {
		return getter(states, meshed);
	}

	private static BlockGetter getter(Map<BlockPos, BlockState> states, @Nullable BlockPos meshed) {
		return new BlockGetter() {
			@Override
			public @Nullable BlockEntity getBlockEntity(BlockPos pos) {
				return null;
			}

			@Override
			public BlockState getBlockState(BlockPos pos) {
				for (Direction.Axis a : Direction.Axis.VALUES) {
					int from = meshed == null ? 0 : meshed.get(a) >> 4 << 4;
					if (meshed != null && (pos.get(a) < from - 2 || pos.get(a) > from + 17)) {
						throw new IllegalStateException(pos.toShortString() + " is read for the section of " + meshed.toShortString());
					}
				}
				return states.getOrDefault(pos.immutable(), Blocks.AIR.defaultBlockState());
			}

			@Override
			public FluidState getFluidState(BlockPos pos) {
				return getBlockState(pos).getFluidState();
			}

			@Override
			public int getHeight() {
				return 384;
			}

			@Override
			public int getMinY() {
				return -64;
			}
		};
	}
}
