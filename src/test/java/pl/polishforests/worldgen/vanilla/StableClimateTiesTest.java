package pl.polishforests.worldgen.vanilla;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNotEquals;
import static org.junit.jupiter.api.Assertions.assertNotNull;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertSame;
import static org.junit.jupiter.api.Assertions.assertTrue;

import com.mojang.datafixers.util.Pair;
import java.util.ArrayList;
import java.util.List;
import net.minecraft.core.Holder;
import net.minecraft.core.HolderOwner;
import net.minecraft.core.registries.Registries;
import net.minecraft.data.registries.VanillaRegistries;
import net.minecraft.resources.Identifier;
import net.minecraft.resources.ResourceKey;
import net.minecraft.world.level.biome.Biome;
import net.minecraft.world.level.biome.BiomeResolver;
import net.minecraft.world.level.biome.Climate;
import net.minecraft.world.level.biome.MultiNoiseBiomeSource;
import net.minecraft.world.level.levelgen.NoiseGeneratorSettings;
import net.minecraft.world.level.levelgen.RandomState;
import org.junit.jupiter.api.BeforeAll;
import org.junit.jupiter.api.Test;
import pl.polishforests.block.GameRegistries;

/**
 * Step W1S2, stage 2 (docs/00 I.33 Q3-g, docs/04 DP-270): the vanilla R-tree of a climate parameter list keeps the leaf
 * the thread found last on a tie, so a climate point at the same distance from two biomes gets the biome of the thread's
 * previous lookup (in the plains window of the determinism test a lattice point of the forest blend tied {@code forest}
 * and {@code plains}, and one world in five read {@code plains}). The test builds such a tie, shows that the plain lookup
 * depends on the order of the lookups (so it catches a lookup that keeps the hint again), and that the lookup of
 * {@link StableClimateTies} gives the same biome in any order and on any thread.
 */
class StableClimateTiesTest {
	@BeforeAll
	static void bootstrap() {
		GameRegistries.bootstrap();
	}

	/** Two biomes whose temperature ranges touch at 0, so a point at temperature 0 lies in both (fitness 0 for both). */
	private static Climate.ParameterList<String> tiedList() {
		List<Pair<Climate.ParameterPoint, String>> values = new ArrayList<>();
		values.add(Pair.of(Climate.parameters(Climate.Parameter.span(-1.0F, 0.0F), Climate.Parameter.point(0), Climate.Parameter.point(0),
				Climate.Parameter.point(0), Climate.Parameter.point(0), Climate.Parameter.point(0), 0), "forest"));
		values.add(Pair.of(Climate.parameters(Climate.Parameter.span(0.0F, 1.0F), Climate.Parameter.point(0), Climate.Parameter.point(0),
				Climate.Parameter.point(0), Climate.Parameter.point(0), Climate.Parameter.point(0), 0), "plains"));
		// A few more biomes elsewhere, so the tree has inner nodes.
		for (int i = 0; i < 12; i++) {
			float h = -1 + i / 6.0F;
			values.add(Pair.of(Climate.parameters(Climate.Parameter.point(0), Climate.Parameter.span(h, h + 0.1F), Climate.Parameter.point(1),
					Climate.Parameter.point(0), Climate.Parameter.point(0), Climate.Parameter.point(0), 0), "other" + i));
		}
		return new Climate.ParameterList<>(values);
	}

	/** A holder of a biome that no forest of the mod replaces, without a value (only its key is read). */
	private static Holder<Biome> biome(String path) {
		HolderOwner<Biome> owner = new HolderOwner<>() {
		};
		return Holder.Reference.createStandAlone(owner, ResourceKey.create(Registries.BIOME, Identifier.withDefaultNamespace(path)));
	}

	private static final Holder<Biome> COLD_BIOME = biome("plains");
	private static final Holder<Biome> WARM_BIOME = biome("desert");

	/** The vanilla multi-noise source over {@link #tiedList}: the cold and the warm biome tie at {@link #TIE}. */
	private static MultiNoiseBiomeSource tiedSource() {
		List<Pair<Climate.ParameterPoint, Holder<Biome>>> values = new ArrayList<>();
		for (Pair<Climate.ParameterPoint, String> v : tiedList().values()) {
			values.add(Pair.of(v.getFirst(), "plains".equals(v.getSecond()) ? WARM_BIOME : COLD_BIOME));
		}
		return MultiNoiseBiomeSource.createFromList(new Climate.ParameterList<>(values));
	}

	private static final Climate.TargetPoint TIE = Climate.target(0, 0, 0, 0, 0, 0);
	private static final Climate.TargetPoint COLD = Climate.target(-0.5F, 0, 0, 0, 0, 0);
	private static final Climate.TargetPoint WARM = Climate.target(0.5F, 0, 0, 0, 0, 0);

	@Test
	void tieIsATie() {
		Climate.ParameterList<String> list = tiedList();
		long forest = list.values().get(0).getFirst().fitness(TIE);
		long plains = list.values().get(1).getFirst().fitness(TIE);
		assertEquals(forest, plains, "the test point must tie the two biomes");
	}

	@Test
	void plainLookupDependsOnTheOrder() {
		Climate.ParameterList<String> list = tiedList();
		assertEquals("forest", list.findValue(COLD));
		String afterCold = list.findValue(TIE);
		assertEquals("plains", list.findValue(WARM));
		String afterWarm = list.findValue(TIE);
		assertNotEquals(afterCold, afterWarm, "the vanilla R-tree no longer keeps its hint on a tie: StableClimateTies may go");
	}

	@Test
	void stableLookupIsTheSameInAnyOrder() throws Exception {
		Climate.ParameterList<String> list = tiedList();
		ThreadLocal<?> hint = StableClimateTies.hint(list);
		assertNotNull(hint, "the hint of the R-tree is reachable (field names of the game)");
		String reference = StableClimateTies.find(list, hint, TIE);
		for (Climate.TargetPoint before : List.of(COLD, WARM, TIE, COLD, WARM)) {
			list.findValue(before);
			assertEquals(reference, StableClimateTies.find(list, hint, TIE), "after a lookup at " + before);
		}
		// Another thread, after its own lookups, gets the same biome.
		String[] other = new String[2];
		Thread t = new Thread(() -> {
			list.findValue(WARM);
			other[0] = StableClimateTies.find(list, hint, TIE);
			list.findValue(COLD);
			other[1] = StableClimateTies.find(list, hint, TIE);
		});
		t.start();
		t.join();
		assertEquals(reference, other[0]);
		assertEquals(reference, other[1]);
	}

	/** DP-278: the path of the game, the hint through the private {@code MultiNoiseBiomeSource.parameters()}. */
	@Test
	void theHintIsReachedThroughTheBiomeSource() throws ReflectiveOperationException {
		assertEquals(Climate.ParameterList.class, MultiNoiseBiomeSource.class.getDeclaredMethod("parameters").getReturnType());
		MultiNoiseBiomeSource source = tiedSource();
		ThreadLocal<?> hint = StableClimateTies.hint(source);
		assertNotNull(hint, "the hint through the biome source");
		assertSame(hint, StableClimateTies.hint(source), "the same R-tree each time");
		source.getNoiseBiome(COLD);
		assertNotNull(hint.get(), "a lookup of the source sets this hint");
		StableClimateTies.clear(hint);
		assertNull(hint.get());
		assertTrue(StableClimateTies.EFFECT.contains("biome ties may differ between runs"));
	}

	/** The biome at the tie after a cold and after a warm lookup of the same thread, through a resolver of the mod's source. */
	private static List<Holder<Biome>> tieAfterColdAndWarm(boolean modSoils, boolean stable) {
		MultiNoiseBiomeSource source = tiedSource();
		VanillaForestsBiomeSource forests = new VanillaForestsBiomeSource(source, null, new W1Options(modSoils));
		BiomeResolver resolver = new VanillaForestsBiomeSource.SwappedResolver(forests, (x, y, z) -> source.getNoiseBiome(TIE), stable);
		source.getNoiseBiome(COLD);
		Holder<Biome> afterCold = resolver.getNoiseBiome(0, 0, 0);
		source.getNoiseBiome(WARM);
		return List.of(afterCold, resolver.getNoiseBiome(0, 0, 0));
	}

	/** DP-278: the stable resolver forgets the hint in a world with the mod soils only; the chunk resolvers always keep it. */
	@Test
	void onlyTheStableResolverOfAWorldWithTheModSoilsForgetsTheHint() {
		List<Holder<Biome>> on = tieAfterColdAndWarm(true, true);
		assertSame(on.get(0), on.get(1), "the option on: the tie does not depend on the lookup before");
		for (List<Holder<Biome>> kept : List.of(tieAfterColdAndWarm(false, true), tieAfterColdAndWarm(true, false))) {
			assertSame(COLD_BIOME, kept.get(0));
			assertSame(WARM_BIOME, kept.get(1), "the hint is kept as in vanilla");
		}
	}

	/** DP-278: {@code stableResolver} is the stable kind and forgets the hint before its lookup, the plain one is not. */
	@Test
	void theSourceWiresItsResolvers() {
		var registries = VanillaRegistries.createWorldLookup();
		RandomState state = RandomState.create(registries.lookupOrThrow(Registries.NOISE), 1L, registries.lookupOrThrow(
				Registries.NOISE_SETTINGS).getOrThrow(NoiseGeneratorSettings.OVERWORLD).value());
		VanillaForestsBiomeSource forests = new VanillaForestsBiomeSource(tiedSource(), null, W1Options.NEW_WORLD);
		var stable = (VanillaForestsBiomeSource.SwappedResolver) forests.stableResolver(state);
		assertTrue(stable.stable());
		assertSame(forests, stable.owner());
		assertNotNull(stable.getNoiseBiome(0, 0, 0));
		var plain = (VanillaForestsBiomeSource.SwappedResolver) forests.createResolver(state.createClimateSampler(
				net.minecraft.world.level.levelgen.densityfunction.SamplerContext.EMPTY_UNCACHED));
		assertEquals(false, plain.stable());
	}
}
