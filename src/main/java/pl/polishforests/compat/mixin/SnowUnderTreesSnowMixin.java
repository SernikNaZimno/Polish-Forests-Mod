package pl.polishforests.compat.mixin;

import net.minecraft.core.BlockPos;
import net.minecraft.world.level.WorldGenLevel;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Pseudo;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;
import pl.polishforests.compat.SnowUnderTreesCompat;

/**
 * Step F3 (CP1-e): Snow Under Trees does not lay snow in place of a block of this mod ({@link SnowUnderTreesCompat}). Its
 * {@code canSnow} decides every placement, both while it snows and at world generation; the target is named by string
 * (the mod is not on the compile class path) and the injection does not require it, so a renamed method in a new version
 * of the mod only turns the hook off.
 */
@Pseudo
@Mixin(targets = "bl4ckscor3.mod.snowundertrees.SnowUnderTrees", remap = false)
abstract class SnowUnderTreesSnowMixin {
	@Inject(method = "canSnow(Lnet/minecraft/world/level/WorldGenLevel;Lnet/minecraft/core/BlockPos;)Z", at = @At("HEAD"),
			cancellable = true, require = 0)
	private static void polishforests$spareOwnBlocks(WorldGenLevel level, BlockPos pos, CallbackInfoReturnable<Boolean> cir) {
		if (SnowUnderTreesCompat.spares(level.getBlockState(pos))) {
			SnowUnderTreesCompat.SPARED.increment();
			cir.setReturnValue(false);
		}
	}
}
