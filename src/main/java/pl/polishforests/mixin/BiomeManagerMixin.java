package pl.polishforests.mixin;

import com.llamalad7.mixinextras.injector.wrapoperation.Operation;
import com.llamalad7.mixinextras.injector.wrapoperation.WrapOperation;
import net.minecraft.core.Holder;
import net.minecraft.server.level.WorldGenRegion;
import net.minecraft.world.level.biome.Biome;
import net.minecraft.world.level.biome.BiomeManager;
import net.minecraft.world.level.biome.BiomeResolver;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import pl.polishforests.worldgen.vanilla.VanillaForestWorld;

/**
 * Step DR4R, stage 2 (docs/07 §2.1, V11-3 a): the site forests of the world type "Default + Polish Forests"
 * ({@code VanillaSites}) in the biomes a feature reads during the decoration of a chunk. A chunk holds the biomes of the
 * biome source until its own decoration ({@code VanillaForestWorld.writeSites}), so a feature of a neighbor decorated
 * earlier would read the biome of the source there, one decorated later the site forest. While a thread decorates a chunk
 * of that world type, the biome manager of the generation region returns the site forest in both cases
 * ({@link VanillaForestWorld#decorationBiome}); outside that decoration (the terrain of the chunks, any other level, the
 * client) nothing changes.
 */
@Mixin(BiomeManager.class)
abstract class BiomeManagerMixin {
	@WrapOperation(method = {"getBiome(III)Lnet/minecraft/core/Holder;", "getNoiseBiomeAtQuart"},
			at = @At(value = "INVOKE",
			target = "Lnet/minecraft/world/level/biome/BiomeResolver;getNoiseBiome(III)Lnet/minecraft/core/Holder;"))
	private Holder<Biome> polishforests$siteForests(BiomeResolver resolver, int quartX, int quartY, int quartZ,
			Operation<Holder<Biome>> original) {
		Holder<Biome> biome = original.call(resolver, quartX, quartY, quartZ);
		return resolver instanceof WorldGenRegion ? VanillaForestWorld.decorationBiome(biome, quartX, quartZ) : biome;
	}
}
