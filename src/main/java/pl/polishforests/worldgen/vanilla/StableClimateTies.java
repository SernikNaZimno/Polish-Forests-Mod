package pl.polishforests.worldgen.vanilla;

import java.lang.reflect.Field;
import java.lang.reflect.Method;
import net.minecraft.world.level.biome.BiomeSource;
import net.minecraft.world.level.biome.Climate;
import net.minecraft.world.level.biome.MultiNoiseBiomeSource;
import org.jspecify.annotations.Nullable;
import pl.polishforests.PolishForests;

/**
 * Step W1S2 (stage 2): biome lookups of a multi-noise source whose ties do not depend on the thread's history.
 *
 * <p>The vanilla R-tree of a parameter list ({@code Climate.RTree.search}) starts each search from the leaf the same
 * thread found last ({@code lastResult}, a thread-local hint) and keeps it on a tie, so where a climate point lies at the
 * same distance from two biomes (their parameter boxes overlap or touch) the biome depends on the column the thread
 * looked up before. In W1 that made the world depend on which generation thread computed what: in the plains window of
 * the determinism test the forest blend sampled two lattice points at Y 319 with a tie of {@code forest} and
 * {@code plains} (the same fitness), and one of five worlds read {@code plains}, so a chunk of that window got other
 * ecotone codes (other trees and floor plants) than the others (docs/00 I.33 Q3-g, DP-270).
 *
 * <p>{@link #clear} forgets the hint before a lookup, so the search runs from the root and a tie goes to the first leaf
 * of the tree's fixed order: the result is a function of the climate point alone. The hint field is read by reflection
 * once per parameter list (the names are those of the unobfuscated game; the JUnit test pins them).
 *
 * <p><b>What still depends on the thread</b> (DP-275): the biomes a chunk is filled with come from the vanilla chunk
 * resolver ({@code createResolverForChunk}), which keeps the hint, so the terrain and the biomes stay vanilla. At an exact
 * tie the biome a chunk holds may therefore depend on what its generation thread looked up before. The forests read a
 * chunk's own quarts from the chunk ({@code getNoiseBiome}) and its neighbors' from the stable resolver, so at such a tie
 * the codes of a chunk may differ from the view its neighbor has of it. It is rarer than the case above (three runs of the
 * determinism test found none); when the determinism test in a fixed order differs again, look first for ties in the biomes
 * the chunks hold.
 */
public final class StableClimateTies {
	private StableClimateTies() {
	}

	/** What the player gets without the hint (DP-277), the end of every error message; a constant, so set before the fields below. */
	static final String EFFECT = "biome ties may differ between runs: at the borders of some biomes a new chunk of a world with"
			+ " the mod soils may get other trees and floor plants than in another run (another mod may have changed the biome lookup)";

	private static final @Nullable Method PARAMETERS = method(MultiNoiseBiomeSource.class, "parameters");
	private static final @Nullable Field INDEX = field(Climate.ParameterList.class, "index");
	/** The hint field of {@code Climate.RTree} (a protected class: reached through the type of the list's index). */
	private static final @Nullable Field LAST_RESULT = INDEX == null ? null : field(INDEX.getType(), "lastResult");

	/** The hint of the R-tree of a multi-noise source's parameter list, or null for another source (or no access). */
	public static @Nullable ThreadLocal<?> hint(BiomeSource source) {
		if (!(source instanceof MultiNoiseBiomeSource) || PARAMETERS == null) {
			return null;
		}
		try {
			return hint((Climate.ParameterList<?>) PARAMETERS.invoke(source));
		} catch (ReflectiveOperationException | RuntimeException e) {
			PolishForests.LOG.error("Polish Forests: no stable biome ties for {} ({}); {}", source, e.toString(), EFFECT);
			return null;
		}
	}

	/** The hint of the R-tree of a parameter list, or null without access. */
	public static @Nullable ThreadLocal<?> hint(Climate.ParameterList<?> list) {
		if (INDEX == null || LAST_RESULT == null) {
			return null;
		}
		try {
			return (ThreadLocal<?>) LAST_RESULT.get(INDEX.get(list));
		} catch (ReflectiveOperationException | RuntimeException e) {
			PolishForests.LOG.error("Polish Forests: no stable biome ties ({}); {}", e.toString(), EFFECT);
			return null;
		}
	}

	/** Forgets the calling thread's hint (null: nothing to forget). */
	@SuppressWarnings("unchecked")
	public static void clear(@Nullable ThreadLocal<?> hint) {
		if (hint != null) {
			((ThreadLocal<Object>) hint).set(null);
		}
	}

	/** The value of a parameter list at a climate point, from the root of its R-tree (ties in the tree's fixed order). */
	public static <T> T find(Climate.ParameterList<T> list, @Nullable ThreadLocal<?> hint, Climate.TargetPoint target) {
		clear(hint);
		return list.findValue(target);
	}

	private static @Nullable Method method(Class<?> owner, String name) {
		try {
			Method m = owner.getDeclaredMethod(name);
			m.setAccessible(true);
			return m;
		} catch (ReflectiveOperationException | RuntimeException e) {
			PolishForests.LOG.error("Polish Forests: no method {}.{} for stable biome ties ({}); {}", owner.getName(), name, e.toString(), EFFECT);
			return null;
		}
	}

	private static @Nullable Field field(Class<?> owner, String name) {
		try {
			Field f = owner.getDeclaredField(name);
			f.setAccessible(true);
			return f;
		} catch (ReflectiveOperationException | RuntimeException e) {
			PolishForests.LOG.error("Polish Forests: no field {}.{} for stable biome ties ({}); {}", owner.getName(), name, e.toString(), EFFECT);
			return null;
		}
	}
}
