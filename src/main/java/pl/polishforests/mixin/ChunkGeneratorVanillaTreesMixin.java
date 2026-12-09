package pl.polishforests.mixin;

import com.llamalad7.mixinextras.injector.wrapoperation.Operation;
import com.llamalad7.mixinextras.injector.wrapoperation.WrapOperation;
import com.llamalad7.mixinextras.sugar.Local;
import net.minecraft.core.BlockPos;
import net.minecraft.util.RandomSource;
import net.minecraft.world.level.WorldGenLevel;
import net.minecraft.world.level.chunk.ChunkGenerator;
import net.minecraft.world.level.levelgen.placement.FeaturePlacer;
import net.minecraft.world.level.levelgen.placement.PlacedFeature;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import pl.polishforests.worldgen.vanilla.VanillaForestsBiomeSource;
import pl.polishforests.worldgen.vanilla.VanillaTrees;

/**
 * Steps DR4-lite and DR4R: in the world type "Default + Polish Forests" every vanilla tree feature gives way to the trees of
 * the planner ({@link VanillaTrees}; since DR4R also the meadow trees with the bee nests, V11-2 b). Only a generator with
 * that biome source is affected; the plain Default world, with or without the mod, decorates as vanilla (no
 * {@code BiomeModifications}).
 */
@Mixin(ChunkGenerator.class)
abstract class ChunkGeneratorVanillaTreesMixin {
	@WrapOperation(method = "applyBiomeDecoration", at = @At(value = "INVOKE",
			target = "Lnet/minecraft/world/level/levelgen/placement/FeaturePlacer;placeWithBiomeCheck(Lnet/minecraft/world/level/levelgen/placement/PlacedFeature;Lnet/minecraft/util/RandomSource;Lnet/minecraft/core/BlockPos;)Z"))
	private boolean polishforests$plannerTrees(FeaturePlacer placer, PlacedFeature feature, RandomSource random, BlockPos origin,
			Operation<Boolean> original, @Local(argsOnly = true) WorldGenLevel level) {
		ChunkGenerator self = (ChunkGenerator) (Object) this;
		if (self.getBiomeSource() instanceof VanillaForestsBiomeSource && VanillaTrees.skip(level, feature)) {
			return VanillaTrees.plant(level, self, random, origin);
		}
		return original.call(placer, feature, random, origin);
	}
}
