package pl.polishforests.compat;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.lang.invoke.MethodType;
import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.util.List;
import net.minecraft.core.BlockPos;
import net.minecraft.world.level.WorldGenLevel;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.Blocks;
import org.junit.jupiter.api.BeforeAll;
import org.junit.jupiter.api.Test;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;
import pl.polishforests.block.GameRegistries;
import pl.polishforests.block.ModBlocks;

/**
 * Step F3 (CP1-e): the Snow Under Trees hook keeps the snow off the blocks of this mod (the herb layer and the litter)
 * and leaves vanilla blocks to that mod, and its injection names {@code canSnow(WorldGenLevel, BlockPos)} returning
 * boolean with a static handler of the same parameters (the mod is not on the test class path, so only the descriptor and
 * the handler can be checked here; the game test of the modpack shows the hook at work).
 */
class SnowUnderTreesCompatTest {
	@BeforeAll
	static void registries() {
		GameRegistries.bootstrap();
	}

	@Test
	void sparesTheBlocksOfThisModOnly() {
		for (Block b : ModBlocks.groundPlants().values()) {
			assertTrue(SnowUnderTreesCompat.spares(b.defaultBlockState()), b.toString());
		}
		for (Block b : List.of(Blocks.AIR, Blocks.CAVE_AIR, Blocks.SNOW, Blocks.SHORT_GRASS, Blocks.FERN, Blocks.LEAF_LITTER,
				Blocks.GRASS_BLOCK)) {
			assertFalse(SnowUnderTreesCompat.spares(b.defaultBlockState()), b.toString());
		}
	}

	@Test
	void injectionMatchesItsHandler() throws ClassNotFoundException {
		Class<?> mixin = Class.forName("pl.polishforests.compat.mixin.SnowUnderTreesSnowMixin");
		int handlers = 0;
		for (Method handler : mixin.getDeclaredMethods()) {
			Inject inject = handler.getAnnotation(Inject.class);
			if (inject == null) {
				continue;
			}
			handlers++;
			assertTrue(Modifier.isStatic(handler.getModifiers()), "canSnow is static");
			assertEquals(List.of(WorldGenLevel.class, BlockPos.class, CallbackInfoReturnable.class),
					List.of(handler.getParameterTypes()));
			String descriptor = MethodType.methodType(boolean.class, WorldGenLevel.class, BlockPos.class).toMethodDescriptorString();
			assertEquals(List.of("canSnow" + descriptor), List.of(inject.method()));
			assertEquals(0, inject.require());
		}
		assertEquals(1, handlers);
	}
}
