package pl.polishforests.worldgen.vanilla;

import static org.junit.jupiter.api.Assertions.assertArrayEquals;
import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNotNull;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import org.junit.jupiter.api.Test;
import pl.polishforests.worldgen.chunk.LooseCover;
import pl.polishforests.worldgen.chunk.PolandScale;
import pl.polishforests.worldgen.habitat.Habitat;
import pl.polishforests.worldgen.habitat.HabitatBiome;
import pl.polishforests.worldgen.habitat.Soil;
import pl.polishforests.worldgen.habitat.Zone;
import pl.polishforests.worldgen.landscape.Substrate;
import pl.polishforests.worldgen.surface.Material;
import pl.polishforests.worldgen.surface.SoilBlocks;
import pl.polishforests.worldgen.surface.SurfaceBuilder;

/** Step W1S: the soil profiles of the mod in the world type "Default + Polish Forests" ({@link W1Soils}). */
class W1SoilsTest {
	private static final Material G = Material.GRASS_BLOCK;
	private static final Material D = Material.DIRT;
	private static final Material S = Material.SAND;
	private static final Material C = Material.CLAY;
	private static final Material M = Material.MUD;

	private static int dryProfile(int code) {
		return SoilBlocks.dry(Habitat.soil(code), Zone.NONE, Habitat.biome(code), 0.5, 0.5, false, 1);
	}

	@Test
	void theColumnsWithAHabitatCodeGetTheSoil() {
		for (HabitatBiome b : VanillaForests.presentBiomes()) {
			assertTrue(W1Soils.eligible(VanillaForests.code(b)), b.id());
		}
		for (HabitatBiome b : VanillaForests.STANDS.values()) {
			assertTrue(W1Soils.eligible(VanillaForests.standCode(b)), b.id());
		}
		assertTrue(W1Soils.eligible(VanillaForests.foreignCode(VanillaForests.Foreign.LAND)));
		assertTrue(W1Soils.eligible(VanillaForests.COPSE_CODE));
		assertTrue(W1Soils.eligible(VanillaForests.GROVE_CODE));
		assertTrue(W1Soils.eligible(VanillaForests.HEATH_CODE));
		// The rivers, seas and beaches keep their vanilla beds and sands.
		assertFalse(W1Soils.eligible(VanillaForests.foreignCode(VanillaForests.Foreign.RIVER)));
		assertFalse(W1Soils.eligible(VanillaForests.foreignCode(VanillaForests.Foreign.SEA)));
		assertFalse(W1Soils.eligible(VanillaForests.foreignCode(VanillaForests.Foreign.BEACH)));
	}

	@Test
	void theDepositsAreThoseOfTheSoilsInPoland() {
		assertEquals(Substrate.SAND, W1Soils.deposit(Soil.PODZOL));
		assertEquals(Substrate.SAND, W1Soils.deposit(Soil.INITIAL_PODZOL));
		assertEquals(Substrate.GLACIAL_TILL, W1Soils.deposit(Soil.BROWN_SOIL));
		assertEquals(Substrate.GLACIAL_TILL, W1Soils.deposit(Soil.BEECH_BROWN_SOIL));
		assertEquals(Substrate.PEAT, W1Soils.deposit(Soil.FEN_PEAT));
		assertEquals(Substrate.PEAT, W1Soils.deposit(Soil.BOG_PEAT));
		assertEquals(Substrate.ALLUVIUM, W1Soils.deposit(Soil.HEAVY_ALLUVIAL_SOIL));
		assertEquals(Substrate.FLYSCH, W1Soils.deposit(Soil.MOUNTAIN_PODZOL));
		for (Soil s : Soil.values()) {
			assertNotNull(W1Soils.deposit(s), s.name());
		}
	}

	@Test
	void sandsUnderThePineForestsLoamsUnderTheBrownSoilsPeatInTheCarrsAlluviumInTheFloodplains() {
		int pine = VanillaForests.code(HabitatBiome.FRESH_PINE_FOREST);
		assertEquals(Soil.PODZOL, Habitat.soil(pine));
		assertArrayEquals(new Material[] {Material.PODZOL, Material.COARSE_DIRT, S, S, S},
				W1Soils.column(pine, dryProfile(pine), 5, true));
		int oak = VanillaForests.code(HabitatBiome.OAK_HORNBEAM_FOREST);
		assertArrayEquals(new Material[] {G, Material.ROOTED_DIRT, D, D, C, C}, W1Soils.column(oak, dryProfile(oak), 6, true));
		int carr = VanillaForests.code(HabitatBiome.ALDER_CARR);
		assertArrayEquals(new Material[] {M, M, M, M, C}, W1Soils.column(carr, dryProfile(carr), 5, true));
		int jungle = VanillaForests.standCode(HabitatBiome.ELM_ASH_FOREST);
		assertArrayEquals(new Material[] {G, D, D, D, C, S}, W1Soils.column(jungle, dryProfile(jungle), 6, true));
		// The run of vanilla loose ground bounds the profile: the rock under it stays.
		assertArrayEquals(new Material[] {G, Material.ROOTED_DIRT}, W1Soils.column(oak, dryProfile(oak), 2, true));
	}

	@Test
	void noSandOrGravelHangsOverACave() {
		int pine = VanillaForests.code(HabitatBiome.FRESH_PINE_FOREST);
		Material[] column = W1Soils.column(pine, dryProfile(pine), 4, false);
		assertArrayEquals(new Material[] {Material.PODZOL, Material.COARSE_DIRT, S, null}, column);
		// Over the rock (or over the deeper loose ground) the sand stays.
		assertEquals(S, W1Soils.column(pine, dryProfile(pine), 4, true)[3]);
		// A block that does not fall stays over a cave too.
		int oak = VanillaForests.code(HabitatBiome.OAK_HORNBEAM_FOREST);
		assertEquals(D, W1Soils.column(oak, dryProfile(oak), 3, false)[2]);
		assertTrue(W1Soils.falls(S) && W1Soils.falls(Material.GRAVEL) && !W1Soils.falls(C) && !W1Soils.falls(M));
	}

	@Test
	void everyProfileStartsWithTheSoilTopOfTheWorld() {
		SurfaceBuilder soil = new SurfaceBuilder(20261104L, PolandScale.GAMEPLAY.vertical(), true, LooseCover.THIN, false);
		for (HabitatBiome b : VanillaForests.presentBiomes()) {
			int code = VanillaForests.code(b);
			for (int x = -64; x <= 64; x += 16) {
				int z = x * 3 + 7;
				int profile = soil.soilProfile(code, x, z);
				// The top of the profile is the soil top of step W1 (the mod soils off), so a forest column away from
				// a site forest keeps its top.
				assertEquals(soil.soilTop(code, x, z), SoilBlocks.top(profile), b.id());
				Material[] column = W1Soils.column(code, profile, W1Soils.MAX_DEPTH, true);
				for (Material m : column) {
					assertNotNull(m, b.id());
					assertTrue(m != Material.AIR && m != Material.WATER && m != Material.STONE, b.id() + " " + m);
				}
			}
		}
		assertThrows(IllegalArgumentException.class, () -> W1Soils.column(0, 0, 0, true));
		assertThrows(IllegalArgumentException.class, () -> W1Soils.column(0, 0, W1Soils.MAX_DEPTH + 1, true));
	}
}
