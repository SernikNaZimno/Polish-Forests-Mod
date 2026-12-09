package pl.polishforests.worldgen.vanilla;

import pl.polishforests.worldgen.habitat.Habitat;
import pl.polishforests.worldgen.habitat.Soil;
import pl.polishforests.worldgen.landscape.Substrate;
import pl.polishforests.worldgen.surface.Material;
import pl.polishforests.worldgen.surface.SoilBlocks;

/**
 * Step W1S (docs/07-wersja-1-1.md §2.5, docs/00 I.22): the full soil profiles of the mod in the world type "Default +
 * Polish Forests" with the option {@link W1Options#modSoils}. A column with a habitat code ({@link #eligible}: a forest of
 * the mod, a site forest, a stand or the open land of the vanilla biomes that stay) whose top is vanilla loose ground gets
 * the profile of a dry column of its soil as in a "Poland" world ({@code SoilBlocks.dry}: the top and the soil layers),
 * then the deposits of the substrate the soil lies on in that world ({@link #deposit}: sands under the pine forests, till
 * (loam with clay) under the brown soils of the oak-hornbeam, mixed and beech forests, peat (mud on clay) under the alder
 * carrs and bog woodlands, alluvium under the floodplain forests), down to {@link #MAX_DEPTH} blocks. Only the blocks of
 * the vanilla loose ground of the column change: the walk from the top stops at the first other block (stone, terracotta,
 * air of a cave, water), so the shape of the terrain, the rock, the caves and the structures stay vanilla, and a column
 * whose top is sand, snow, ice, stone or mycelium (the deserts, beaches, snowy slopes, peaks, mushroom fields) keeps it.
 *
 * <p>The functions here are pure (the world writes the blocks, {@code VanillaForestWorld}); {@code W1SoilsTest} checks them.
 */
public final class W1Soils {
	private W1Soils() {
	}

	/**
	 * Deepest block (counted from the top, which is depth 0) the profile may write, plus one: the soil layers of every soil
	 * (the raised bog: the sphagnum carpet, up to 6 blocks of peat and 2 of sand) and a few blocks of the deposits. The
	 * vanilla loose ground is usually 3–6 blocks deep, so the walk mostly stops at the rock before this depth.
	 */
	public static final int MAX_DEPTH = 8;

	/**
	 * Whether a column with this code gets the soil profile of the mod: a forest of the mod (also a site forest, step DR4R),
	 * a stand of a forest on a vanilla wooded biome, or the open land (the plain foreign land, a copse, a grove, the heath).
	 * Not the foreign rivers, seas and beaches (their beds and sands stay vanilla).
	 */
	public static boolean eligible(int code) {
		return VanillaForests.forestCode(code) || VanillaForests.standCode(code) || VanillaForests.openLandCode(code);
	}

	/**
	 * The substrate under the soil profile in that world: the substrate that soil lies on in a "Poland" world (the deposits of
	 * {@code ChunkSurface}): sand under the podzols, rusty soils and gleysols of the pine forests and the heath, peat under
	 * the bog, fen and muck soils, alluvium under the alluvial soils of the floodplains, flysch (weathered rock: dirt, coarse
	 * dirt) under the mountain soils, glacial till (dirt, then clay) under the brown soils and the rest.
	 */
	public static Substrate deposit(Soil soil) {
		return switch (soil) {
			case INITIAL_PODZOL, PODZOL, RUSTY_SOIL, SANDY_GLEYSOL, DUNE_SAND, BEACH_SAND, CHANNEL_BED -> Substrate.SAND;
			case BOG_PEAT, FEN_PEAT, MUCK, LAKE_BED, DYSTROPHIC_LAKE_BED -> Substrate.PEAT;
			case LIGHT_ALLUVIAL_SOIL, HEAVY_ALLUVIAL_SOIL, GRAVELLY_ALLUVIAL_SOIL, STREAM_BED -> Substrate.ALLUVIUM;
			case MOUNTAIN_BROWN_SOIL, MOUNTAIN_PODZOL, RANKER, RENDZINA, GRANITE_SCREE, LIMESTONE_SCREE, SNOW -> Substrate.FLYSCH;
			case ACID_BROWN_SOIL, BROWN_SOIL, BEECH_BROWN_SOIL, TILL, SEA_BED, LAGOON_BED -> Substrate.GLACIAL_TILL;
		};
	}

	/** Whether a material of the profile falls without a block under it (the sand and the gravel). */
	public static boolean falls(Material m) {
		return m == Material.SAND || m == Material.GRAVEL;
	}

	/**
	 * The new blocks of a column of the code {@code code} whose soil profile ({@code SurfaceBuilder.soilProfile}) is
	 * {@code profile}, from the top (index 0) down: {@code run} blocks of vanilla loose ground lie on top of the column (1 to
	 * {@link #MAX_DEPTH}), and the block under them carries a falling block or not ({@code supported}: not the air of a cave
	 * or a fluid). A null entry keeps the vanilla block: the lowest block where it would be sand or gravel over a cave (it
	 * would fall into the cave at the first block update).
	 */
	public static Material[] column(int code, int profile, int run, boolean supported) {
		if (run < 1 || run > MAX_DEPTH) {
			throw new IllegalArgumentException("run " + run);
		}
		Substrate substrate = deposit(Habitat.soil(code));
		Material[] out = new Material[run];
		for (int d = 0; d < run; d++) {
			out[d] = SoilBlocks.at(profile, d, substrate);
		}
		if (!supported && falls(out[run - 1])) {
			out[run - 1] = null;
		}
		return out;
	}
}
