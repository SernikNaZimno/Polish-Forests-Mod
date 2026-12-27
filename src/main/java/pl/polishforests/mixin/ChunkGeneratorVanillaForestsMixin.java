package pl.polishforests.mixin;

import com.llamalad7.mixinextras.injector.wrapmethod.WrapMethod;
import com.llamalad7.mixinextras.injector.wrapoperation.Operation;
import com.llamalad7.mixinextras.injector.wrapoperation.WrapOperation;
import java.util.Collection;
import java.util.Set;
import net.minecraft.core.Holder;
import net.minecraft.world.level.biome.Biome;
import net.minecraft.world.level.LevelReader;
import net.minecraft.world.level.StructureManager;
import net.minecraft.world.level.WorldGenLevel;
import net.minecraft.world.level.chunk.ChunkAccess;
import net.minecraft.world.level.chunk.ChunkGenerator;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;
import pl.polishforests.climate.ColumnClimates;
import pl.polishforests.worldgen.vanilla.BorderFreeze;
import pl.polishforests.worldgen.vanilla.VanillaForestWorld;
import pl.polishforests.worldgen.vanilla.VanillaForestsBiomeSource;

/**
 * Soil ecotones of the world type "Default + Polish Forests" (step W1, rule Z10): before the decoration of a chunk the
 * soil tops of the habitat biomes blend across their borders ({@code VanillaForestWorld.blendSoil}), as the "Poland"
 * generator does in its own {@code applyBiomeDecoration}. Without that biome source nothing changes.
 *
 * <p>Step C2: during the decoration of such a chunk the thread reads the column climates of its generation region
 * ({@link ColumnClimates#decorating}), so {@code freeze_top_layer} lays snow and ice by the temperature of the column's
 * vanilla biome. A wrapper, so the mark is removed also when the decoration throws. After the decoration the same rule
 * covers the habitat columns of the neighbors decorated earlier ({@link BorderFreeze}: crowns of this chunk's trees over
 * them).
 */
@Mixin(ChunkGenerator.class)
abstract class ChunkGeneratorVanillaForestsMixin {
	@WrapMethod(method = "applyBiomeDecoration")
	private void polishforests$columnClimates(WorldGenLevel level, ChunkAccess chunk, StructureManager structureManager,
			Operation<Void> original) {
		if (!(((ChunkGenerator) (Object) this).getBiomeSource() instanceof VanillaForestsBiomeSource)) {
			original.call(level, chunk, structureManager);
			return;
		}
		LevelReader previous = ColumnClimates.decorating(level);
		VanillaForestWorld previousWorld = ((VanillaForestsBiomeSource) ((ChunkGenerator) (Object) this).getBiomeSource()).world()
				.decorating();
		try {
			original.call(level, chunk, structureManager);
			BorderFreeze.apply(level, chunk);
		} finally {
			VanillaForestWorld.doneDecorating(previousWorld);
			ColumnClimates.done(previous);
		}
	}

	/**
	 * First the habitats of a chunk saved by an older version are computed again ({@code VanillaForestWorld.renew}, DP-225;
	 * from the biomes of the source). Step DR4R, stage 2: then the chunk's biomes become the site forests
	 * ({@code VanillaForestWorld.writeSites}: its neighbors all hold their terrain), then the soil blends.
	 */
	@Inject(method = "applyBiomeDecoration", at = @At("HEAD"))
	private void polishforests$blendSoil(WorldGenLevel level, ChunkAccess chunk, StructureManager structureManager,
			CallbackInfo ci) {
		if (((ChunkGenerator) (Object) this).getBiomeSource() instanceof VanillaForestsBiomeSource source) {
			source.world().renew(level, chunk);
			source.world().writeSites(chunk);
			source.world().blendSoil(level, chunk);
		}
	}

	/**
	 * Step DR4R, stage 2: the biomes whose features the decoration tries are those of the 3 × 3 chunks around it, which hold
	 * the site forests only once decorated themselves ({@code VanillaForestWorld.writeSites}); with the site forests always
	 * among them the features tried do not depend on the order in which the neighbors were decorated. The site forests list
	 * only features of the habitat biomes, and a feature places only where the biome filter finds its biome.
	 */
	@WrapOperation(method = "applyBiomeDecoration", at = @At(value = "INVOKE", target = "Ljava/util/Set;retainAll(Ljava/util/Collection;)Z"))
	private boolean polishforests$siteBiomes(Set<Holder<Biome>> biomes, Collection<?> possible, Operation<Boolean> original) {
		if (((ChunkGenerator) (Object) this).getBiomeSource() instanceof VanillaForestsBiomeSource source) {
			biomes.addAll(source.world().siteHolders());
		}
		return original.call(biomes, possible);
	}
}
