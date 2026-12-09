package pl.polishforests.client;

import java.util.function.Predicate;
import net.fabricmc.fabric.api.client.model.loading.v1.ModelLoadingPlugin;
import net.fabricmc.fabric.api.client.model.loading.v1.wrapper.WrapperBlockStateModel;
import net.fabricmc.fabric.api.client.model.loading.v1.wrapper.WrapperUnbakedRootBlockStateModel;
import net.fabricmc.fabric.api.client.renderer.v1.mesh.QuadEmitter;
import net.fabricmc.fabric.api.client.renderer.v1.mesh.QuadTransform;
import net.minecraft.client.renderer.block.BlockAndTintGetter;
import net.minecraft.client.renderer.block.dispatch.BlockStateModel;
import net.minecraft.client.resources.model.ModelBaker;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Direction;
import net.minecraft.util.RandomSource;
import net.minecraft.world.level.block.state.BlockState;
import org.jspecify.annotations.Nullable;
import pl.polishforests.block.TrunkBlock;
import pl.polishforests.block.TrunkShapes;

/**
 * The model of the thin trunks that lie on the ground (step H1 of version 1.1, docs/07 §2.3; remark of the review of F2): a
 * horizontal trunk with ground under it and a chain that does not hang from an upright stem ({@link TrunkShapes#restingDrop})
 * is drawn {@code 8 - r} px lower, resting on the bottom of its block, and an upright trunk standing on such a log stretches
 * the end of its arm down to the log's lowered center ({@link TrunkShapes#armDrop}). The outline and the collision follow
 * the same rule ({@link TrunkShapes}). Registered for the horizontal and the parent-down states of every thin trunk that
 * {@link TrunkBlock#liesOnGround() lies on the ground} by {@link #register}; the other states keep their static models.
 */
public final class LyingTrunkModel extends WrapperBlockStateModel {
	private static final float PX = 1 / 16f;

	private LyingTrunkModel(BlockStateModel wrapped) {
		super(wrapped);
	}

	@Override
	public void emitQuads(QuadEmitter emitter, BlockAndTintGetter level, BlockPos pos, BlockState s, RandomSource random,
			Predicate<@Nullable Direction> cullTest) {
		boolean upright = s.getValue(TrunkBlock.PARENT) == Direction.DOWN;
		int drop = upright ? TrunkShapes.armDrop(level, pos, s) : TrunkShapes.restingDrop(level, pos, s);
		if (drop == 0) {
			super.emitQuads(emitter, level, pos, s, random, cullTest);
			return;
		}
		float dy = drop * PX;
		// A lying trunk moves down as a whole; an upright one only the end of its arm inside the parent (below its block).
		QuadTransform move = upright ? q -> {
			for (int i = 0; i < 4; i++) {
				if (q.y(i) < -1e-4f) {
					q.pos(i, q.x(i), q.y(i) - dy, q.z(i));
				}
			}
			return true;
		} : q -> {
			for (int i = 0; i < 4; i++) {
				q.pos(i, q.x(i), q.y(i) - dy, q.z(i));
			}
			return true;
		};
		emitter.pushTransform(move);
		super.emitQuads(emitter, level, pos, s, random, cullTest);
		emitter.popTransform();
	}

	/** The geometry depends on the neighbors, so it must not be cached by a key of the wrapped model. */
	@Override
	public @Nullable Object createGeometryKey(BlockAndTintGetter level, BlockPos pos, BlockState s, RandomSource random) {
		return null;
	}

	/** Wraps the models of the horizontal and parent-down states of the thin trunks when they are loaded. */
	static void register() {
		ModelLoadingPlugin.register(ctx -> ctx.modifyBlockModelOnLoad().register((model, context) -> {
			BlockState state = context.state();
			if (state.getBlock() instanceof TrunkBlock t && t.liesOnGround() && state.getValue(TrunkBlock.PARENT) != Direction.UP) {
				return new Root(model);
			}
			return model;
		}));
	}

	private static final class Root extends WrapperUnbakedRootBlockStateModel {
		Root(BlockStateModel.UnbakedRoot wrapped) {
			super(wrapped);
		}

		@Override
		public BlockStateModel bake(BlockState state, ModelBaker baker) {
			return new LyingTrunkModel(super.bake(state, baker));
		}
	}
}
