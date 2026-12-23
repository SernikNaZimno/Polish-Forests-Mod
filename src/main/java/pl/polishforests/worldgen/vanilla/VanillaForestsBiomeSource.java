package pl.polishforests.worldgen.vanilla;

import com.mojang.serialization.MapCodec;
import com.mojang.serialization.codecs.RecordCodecBuilder;
import java.util.IdentityHashMap;
import java.util.List;
import java.util.Map;
import java.util.stream.Stream;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Holder;
import net.minecraft.core.HolderGetter;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.RegistryOps;
import net.minecraft.resources.ResourceKey;
import net.minecraft.world.level.biome.Biome;
import net.minecraft.world.level.biome.BiomeResolver;
import net.minecraft.world.level.biome.BiomeSource;
import net.minecraft.world.level.biome.Climate;
import net.minecraft.world.level.levelgen.RandomState;
import org.jspecify.annotations.Nullable;
import pl.polishforests.worldgen.chunk.ModBiomeKeys;
import pl.polishforests.worldgen.habitat.HabitatBiome;

/**
 * Biome source {@code polishforests:vanilla_forests} of the world type "Default + Polish Forests" (step W1 of
 * docs/04-pionowy-wycinek.md, decision G.36 U-3): the biomes of another source (the vanilla overworld multi-noise source
 * in the world preset) with the vanilla forests replaced by the habitat biomes of the mod ({@link VanillaForests}). The
 * climate, the terrain, the caves, the cave biomes and every other biome stay vanilla; a replaced biome keeps the climate
 * point of the vanilla forest, so the forests of the mod lie where the vanilla ones would. The replacement is a pure
 * function of the source's biome, so {@code /locate biome}, the structures (by the biome tags, which hold the habitat
 * biomes) and the chunks see the same biomes.
 *
 * <p>The carvers (caves and canyons) of a source chunk are those of the vanilla biome before the swap
 * ({@link #carverBiome}, mixin {@code NoiseBasedChunkGeneratorMixin}), so the carved terrain is vanilla too.
 *
 * <p>The source also carries the forests of that world ({@link #world()}: the chunk habitats from the vanilla terrain,
 * the stand map, the blend of the slice forests).
 */
public final class VanillaForestsBiomeSource extends BiomeSource {
	/**
	 * Step W1S: the options of the world ({@link W1Options}, the field {@code mod_soils}) are saved with the biome source in
	 * the world's data, as the settings of a "Poland" world with its generator; a world saved without the field (made
	 * before W1S) reads the option as off.
	 */
	public static final MapCodec<VanillaForestsBiomeSource> CODEC = RecordCodecBuilder.mapCodec(i -> i.group(
			BiomeSource.CODEC.fieldOf("source").forGetter(VanillaForestsBiomeSource::source),
			RegistryOps.retrieveGetter(Registries.BIOME),
			W1Options.MAP_CODEC.forGetter(VanillaForestsBiomeSource::options)
	).apply(i, i.stable(VanillaForestsBiomeSource::new)));

	private final BiomeSource source;
	private final HolderGetter<Biome> biomes;
	private final W1Options options;
	private final VanillaForestWorld world;
	private volatile @Nullable Map<Holder<Biome>, Holder<Biome>> swaps;
	private volatile @Nullable Map<Holder<Biome>, Float> replacedBases;
	/** Step W1S2: the R-tree hint of the wrapped source ({@link StableClimateTies}), read on first use. */
	private volatile @Nullable ThreadLocal<?> tieHint;
	private volatile boolean tieHintKnown;

	public VanillaForestsBiomeSource(BiomeSource source, HolderGetter<Biome> biomes) {
		this(source, biomes, W1Options.OLD_WORLD);
	}

	/** Step W1S: a source with the options of the world. */
	public VanillaForestsBiomeSource(BiomeSource source, HolderGetter<Biome> biomes, W1Options options) {
		this.source = source;
		this.biomes = biomes;
		this.options = options;
		this.world = new VanillaForestWorld(this);
	}

	/** Step W1S: the options of the world of this source. */
	public W1Options options() {
		return options;
	}

	/**
	 * Step W1S: a new source of the same wrapped source and biomes with other options (the "Customize" screen of the world
	 * type; a new source, because the source carries the forests of one world).
	 */
	public VanillaForestsBiomeSource withOptions(W1Options newOptions) {
		return new VanillaForestsBiomeSource(source, biomes, newOptions);
	}

	/** The source whose forests are replaced. */
	public BiomeSource source() {
		return source;
	}

	/**
	 * Step W1S2 (stage 2): before a lookup of the forests' own resolvers ({@link #stableResolver}), a world with the mod
	 * soils forgets the thread's hint of the vanilla R-tree ({@link StableClimateTies}), so a climate point that ties two
	 * biomes gives the forests the same biome in every thread and in any order of the chunks: the biomes they read around
	 * a chunk and at Y 319 (the forest blend, the soil blend, the site forests, the vanilla base). The biomes the chunks
	 * hold and their carvers stay those of the vanilla lookups (their resolvers keep the hint), so the terrain and the
	 * biomes of the world are vanilla. A world without the mod soils (made before W1S, or with the option switched off)
	 * keeps the lookups of 1.0, so its new chunks meet its saved ones as before (minor choice W1S2-d).
	 */
	void stableTie() {
		if (!options.modSoils()) {
			return;
		}
		ThreadLocal<?> h = tieHint;
		if (!tieHintKnown) {
			h = StableClimateTies.hint(source);
			tieHint = h;
			tieHintKnown = true;
		}
		StableClimateTies.clear(h);
	}

	/** The forests of the world of this source. */
	public VanillaForestWorld world() {
		return world;
	}

	/** The holder of a habitat biome. */
	public Holder<Biome> holder(HabitatBiome biome) {
		return biomes.getOrThrow(ModBiomeKeys.key(biome));
	}

	/** The replacement of each vanilla forest of the source (identity map of the source's holders). */
	private Map<Holder<Biome>, Holder<Biome>> swaps() {
		Map<Holder<Biome>, Holder<Biome>> m = swaps;
		if (m == null) {
			synchronized (this) {
				m = swaps;
				if (m == null) {
					m = new IdentityHashMap<>();
					for (Holder<Biome> h : source.possibleBiomes()) {
						HabitatBiome target = replacement(h);
						if (target != null) {
							m.put(h, holder(target));
						}
					}
					swaps = m;
				}
			}
		}
		return m;
	}

	/** The habitat biome replacing a vanilla biome, or null when it stays. */
	static @Nullable HabitatBiome replacement(Holder<Biome> biome) {
		ResourceKey<Biome> key = biome.unwrapKey().orElse(null);
		if (key == null || !"minecraft".equals(key.identifier().getNamespace())) {
			return null;
		}
		return VanillaForests.replacement(key.identifier().getPath());
	}

	/** The biome of this source for a biome of the wrapped source. */
	public Holder<Biome> swap(Holder<Biome> biome) {
		Holder<Biome> s = swaps().get(biome);
		return s != null ? s : biome;
	}

	/**
	 * Step C2: the base temperature of the vanilla biome behind a biome of this source: for a habitat biome the base
	 * temperature shared by every vanilla forest it replaces, or NaN when they differ (the montane spruce forest replaces
	 * the old growth spruce taiga, 0.25, and the snowy taiga, -0.5); for any other biome its own.
	 */
	public float replacedBase(Holder<Biome> biome) {
		Map<Holder<Biome>, Float> m = replacedBases;
		if (m == null) {
			m = replacedBases(swaps());
			replacedBases = m;
		}
		Float t = m.get(biome);
		return t != null ? t : biome.value().getBaseTemperature();
	}

	/** For each replacement: the base temperature shared by the vanilla biomes it replaces, NaN when they differ. */
	public static Map<Holder<Biome>, Float> replacedBases(Map<Holder<Biome>, Holder<Biome>> swaps) {
		Map<Holder<Biome>, Float> m = new IdentityHashMap<>();
		for (Map.Entry<Holder<Biome>, Holder<Biome>> e : swaps.entrySet()) {
			float t = e.getKey().value().getBaseTemperature();
			Float old = m.get(e.getValue());
			m.put(e.getValue(), old == null || Float.floatToIntBits(old) == Float.floatToIntBits(t) ? t : Float.NaN);
		}
		return m;
	}

	/** The vanilla forests the source replaces (for the tests and the commands). */
	public List<Holder<Biome>> replaced() {
		return List.copyOf(swaps().keySet());
	}

	@Override
	protected MapCodec<? extends BiomeSource> codec() {
		return CODEC;
	}

	/**
	 * The biomes of the wrapped source with the forests swapped and (step DR4R, stage 2) the site forests after them
	 * ({@link VanillaSites}): they are no biome of the source at the BIOMES stage (the terrain stays vanilla), but a chunk
	 * holds them from its decoration on ({@link VanillaForestWorld#writeSites}), so the generator must place their features.
	 * They list the same features as the habitat biomes before them (the bone meal carriers of the forest, the wetlands and
	 * the mountains included), so the feature order, and with it the seed of every feature, stays as before
	 * ({@code VanillaFeatureOrderTest}).
	 */
	@Override
	protected Stream<Holder<Biome>> collectPossibleBiomes() {
		return Stream.concat(source.possibleBiomes().stream().map(this::swap), VanillaSites.FORESTS.stream().map(this::holder))
				.distinct();
	}

	@Override
	public BiomeResolver createResolver(Climate.Sampler sampler) {
		return new SwappedResolver(this, source.createResolver(sampler), false);
	}

	/**
	 * Step W1S2 (stage 2): an uncached resolver for the forests' own lookups, with the stable ties of {@link #stableTie}
	 * (the vanilla chunk resolvers of {@link #createResolver} and {@link #createResolverForChunk} keep the hint, so at an
	 * exact tie the biome a chunk holds may differ from the one this resolver gives its neighbors; DP-275,
	 * {@link StableClimateTies}).
	 */
	public BiomeResolver stableResolver(RandomState randomState) {
		return new SwappedResolver(this, source.createUncachedResolver(randomState), true);
	}

	@Override
	public BiomeResolver createResolverForChunk(Climate.Sampler sampler, int minQuartX, int minQuartY, int minQuartZ,
			int quartSizeX, int quartSizeY, int quartSizeZ) {
		BiomeResolver inner = source.createResolverForChunk(sampler, minQuartX, minQuartY, minQuartZ, quartSizeX, quartSizeY,
				quartSizeZ);
		return new SwappedResolver(this, inner, false);
	}

	/**
	 * A resolver of this source: the biome of the wrapped source's resolver, swapped. The carvers of a chunk are those of
	 * the unswapped (vanilla) biome ({@link #carverBiome}). A stable resolver (step W1S2, {@link #stableResolver}) looks up
	 * with the stable ties of {@link #stableTie}.
	 */
	public record SwappedResolver(VanillaForestsBiomeSource owner, BiomeResolver inner, boolean stable) implements BiomeResolver {
		@Override
		public Holder<Biome> getNoiseBiome(int quartX, int quartY, int quartZ) {
			if (stable) {
				owner.stableTie();
			}
			return owner.swap(inner.getNoiseBiome(quartX, quartY, quartZ));
		}
	}

	/**
	 * The biome whose carvers a source chunk uses (round 1 of the W1 review): for a resolver of this source the vanilla biome
	 * before the swap, so the replaced forests keep the caves and canyons of the vanilla forests (the habitat biomes carry no
	 * carvers, the "Poland" world has its own list); for any other resolver its own biome. Step W1S2: a stable resolver with the
	 * stable ties of {@link #stableTie}.
	 */
	public static Holder<Biome> carverBiome(BiomeResolver resolver, int quartX, int quartY, int quartZ) {
		if (resolver instanceof SwappedResolver swapped) {
			if (swapped.stable()) {
				swapped.owner().stableTie();
			}
			return swapped.inner().getNoiseBiome(quartX, quartY, quartZ);
		}
		return resolver.getNoiseBiome(quartX, quartY, quartZ);
	}

	@Override
	public void addDebugInfo(List<String> result, BlockPos feetPos, Climate.Sampler sampler) {
		source.addDebugInfo(result, feetPos, sampler);
	}
}
