package pl.polishforests.worldgen.vanilla;

import java.lang.ref.WeakReference;
import java.util.Collections;
import java.util.IdentityHashMap;
import java.util.Set;
import java.util.concurrent.atomic.LongAdder;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Registry;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.Identifier;
import net.minecraft.util.RandomSource;
import net.minecraft.world.level.WorldGenLevel;
import net.minecraft.world.level.chunk.ChunkAccess;
import net.minecraft.world.level.chunk.ChunkGenerator;
import net.minecraft.world.level.levelgen.placement.PlacedFeature;
import org.jspecify.annotations.Nullable;
import pl.polishforests.PolishForests;
import pl.polishforests.worldgen.chunk.ChunkHabitats;
import pl.polishforests.worldgen.feature.BiomeDecoration;
import pl.polishforests.worldgen.feature.ModFeatures;
import pl.polishforests.worldgen.feature.TopOfWorldPlacement;

/**
 * Step DR4-lite (docs/05 "Projekt DR4-lite", docs/06 §2.1): the trees of the vanilla plains, sunflower plains, meadows and
 * groves of the world type "Default + Polish Forests" are trees of the planner. {@code ChunkGeneratorVanillaTreesMixin}
 * hands every placed feature of the decoration of such a world to {@link #skip}; the vanilla tree features of those biomes
 * ({@link VanillaForests#REPLACED_TREE_FEATURES}) are skipped, and in their place {@link #plant} runs the tree stand of the
 * mod once in a chunk with open land with trees and no forest column of the mod (where a forest column is, the tree stand
 * runs anyway, from the dispatchers of the habitat biome, and plants the open land too).
 *
 * <p>Skipping a placed feature draws no random number, and every feature has its own seed from the decoration seed, its
 * index and its step, so the other vanilla features of the chunk place exactly as before; the tree stand draws no number
 * of the decoration random either (its own seeds by chunk and column). Neither depends on the order of the chunks: the
 * chunk has a forest column of the mod or not by its own habitats, and the trees are a pure function of the habitats.
 */
public final class VanillaTrees {
	/** Skipped vanilla tree features, and the chunks planted by {@link #plant} (diagnostics of the game test). */
	public static final LongAdder SKIPPED = new LongAdder();
	public static final LongAdder PLANTED_CHUNKS = new LongAdder();

	/** The skipped placed features and the tree stand of the placed feature registry seen last. */
	private record Lookup(Registry<PlacedFeature> registry, Set<PlacedFeature> replaced, Set<PlacedFeature> beeTrees,
			@Nullable PlacedFeature treeStand) {
	}

	private static volatile @Nullable Lookup lookup;
	/** The chunk the tree stand ran in last on this thread (once per chunk, whichever replaced feature comes first). */
	private static final ThreadLocal<WeakReference<ChunkAccess>> PLANTED = ThreadLocal.withInitial(() -> new WeakReference<>(null));

	private VanillaTrees() {
	}

	private static Lookup lookup(WorldGenLevel level) {
		Registry<PlacedFeature> registry = level.registryAccess().lookupOrThrow(Registries.PLACED_FEATURE);
		Lookup l = lookup;
		if (l != null && l.registry() == registry) {
			return l;
		}
		Set<PlacedFeature> replaced = Collections.newSetFromMap(new IdentityHashMap<>());
		for (String path : VanillaForests.REPLACED_TREE_FEATURES) {
			registry.getOptional(Identifier.withDefaultNamespace(path)).ifPresent(replaced::add);
		}
		Set<PlacedFeature> beeTrees = Collections.newSetFromMap(new IdentityHashMap<>());
		for (String path : VanillaForests.BEE_TREE_FEATURES) {
			registry.getOptional(Identifier.withDefaultNamespace(path)).ifPresent(beeTrees::add);
		}
		PlacedFeature treeStand = registry.getOptional(PolishForests.id(BiomeDecoration.Dispatcher.TREE_STAND.path())).orElse(null);
		l = new Lookup(registry, replaced, beeTrees, treeStand);
		lookup = l;
		return l;
	}

	/** Whether the placed feature is a vanilla tree feature replaced by the planner's trees in that world type. */
	public static boolean skip(WorldGenLevel level, PlacedFeature feature) {
		return lookup(level).replaced().contains(feature);
	}

	/**
	 * Whether the vanilla placed feature still runs after the planner's trees ({@link VanillaForests#BEE_TREE_FEATURES}: the
	 * meadow trees, the natural bee nests of the meadow).
	 */
	public static boolean keepsVanilla(WorldGenLevel level, PlacedFeature feature) {
		return lookup(level).beeTrees().contains(feature);
	}

	/**
	 * In place of a skipped vanilla tree feature: the tree stand of the mod in the decorated chunk (the chunk of
	 * {@code origin}), once, when the chunk has open land with trees and no forest column of the mod. Returns whether a tree
	 * was placed.
	 */
	public static boolean plant(WorldGenLevel level, ChunkGenerator generator, RandomSource random, BlockPos origin) {
		SKIPPED.increment();
		ChunkAccess chunk = level.getChunk(origin.getX() >> 4, origin.getZ() >> 4);
		if (PLANTED.get().get() == chunk) {
			return false;
		}
		ChunkHabitats habitats = chunk.getAttached(ModFeatures.CHUNK_HABITATS);
		if (habitats == null || !habitats.anyOpenTrees() || TopOfWorldPlacement.firstForest(habitats) >= 0) {
			return false;
		}
		PlacedFeature treeStand = lookup(level).treeStand();
		if (treeStand == null) {
			return false;
		}
		PLANTED.set(new WeakReference<>(chunk));
		PLANTED_CHUNKS.increment();
		// The dispatcher reads only X and Z of its position (the chunk); its placement (the top of the world, the biome filter)
		// would look for a forest column, so the feature is placed directly.
		return treeStand.feature().value().place(level, generator, random, origin);
	}
}
