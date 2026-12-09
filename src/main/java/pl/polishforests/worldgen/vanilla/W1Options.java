package pl.polishforests.worldgen.vanilla;

import com.mojang.serialization.Codec;
import com.mojang.serialization.MapCodec;
import com.mojang.serialization.codecs.RecordCodecBuilder;
import java.util.Optional;

/**
 * The options of a world of the type "Default + Polish Forests" (step W1S of docs/07-wersja-1-1.md §2.5), saved with its
 * biome source ({@link VanillaForestsBiomeSource#CODEC}) in the world's data, as the settings of a "Poland" world are saved
 * with its generator.
 *
 * @param modSoils the full soil profiles of the mod ({@link W1Soils}) in every column of that world with a habitat code:
 *                 on in new worlds (the preset {@code polishforests:default_polish_forests} writes it); a world saved
 *                 without the field (made before W1S) reads it as off, so its new chunks keep the soil of 1.0 and meet the
 *                 old ones without a seam
 */
public record W1Options(boolean modSoils) {
	/** The options of a world saved before step W1S (no field): the mod soils off. */
	public static final W1Options OLD_WORLD = new W1Options(false);
	/** The options of a new world (the preset and the "Customize" screen start from them): the mod soils on. */
	public static final W1Options NEW_WORLD = new W1Options(true);

	/**
	 * The fields of the options inside the biome source. Every field is written, also when it equals the value of a missing
	 * field (a later change of that value must not change saved worlds), as {@code PolandSettings.CODEC} does.
	 */
	public static final MapCodec<W1Options> MAP_CODEC = RecordCodecBuilder.mapCodec(i -> i.group(
			Codec.BOOL.optionalFieldOf("mod_soils").forGetter(o -> Optional.of(o.modSoils()))
	).apply(i, modSoils -> new W1Options(modSoils.orElse(OLD_WORLD.modSoils()))));

	/** The same options with the mod soils on or off. */
	public W1Options withModSoils(boolean on) {
		return new W1Options(on);
	}
}
