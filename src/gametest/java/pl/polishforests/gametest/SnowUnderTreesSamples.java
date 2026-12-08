package pl.polishforests.gametest;

import java.io.IOException;
import java.io.UncheckedIOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import net.fabricmc.fabric.api.client.gametest.v1.context.ClientGameTestContext;
import net.fabricmc.fabric.api.client.gametest.v1.context.TestSingleplayerContext;
import net.fabricmc.loader.api.FabricLoader;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Direction;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.ResourceKey;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.tags.BlockTags;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.Blocks;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.levelgen.Heightmap;
import net.minecraft.world.level.levelgen.presets.WorldPreset;
import pl.polishforests.PolishForests;
import pl.polishforests.compat.SnowUnderTreesCompat;

/**
 * Step F3 of the 1.0 plan (CP1-e, batch P6): Snow Under Trees in the forests of this mod, by block counts (no screenshots).
 * {@code -Pgametest=slice -Psites=snow_under_trees}, with the whole pack ({@code -Poptimization -PtreeFelling=fallingtree
 * -PfullPack}, which brings Snow Under Trees and Serene Seasons).
 *
 * <p>In the world type "Polish Forests" (gameplay scale), at two sample plots ({@link #PLOTS}): a census of the columns of
 * {@link #HALF} × 2 blocks square whose top {@code MOTION_BLOCKING} block is a leaf block of this mod (the canopy columns)
 * and of the spot under the crown where Snow Under Trees would lay its snow (the first block down through air, leaves and
 * logs: a replaceable plant there, else the air above the ground). Then mid winter of Serene Seasons and rain for
 * {@link #WINTER_TICKS}: snow must lie at some spots under the crowns, no block of this mod at a spot may become snow (the
 * hook {@code SnowUnderTreesSnowMixin}), and the hook must have turned away a placement when there were enough plants of
 * this mod at the spots. Then late spring for {@link #SPRING_TICKS} (clear weather, fast random ticks): the snow left under
 * the crowns and the plants of this mod still at their spots are reported only (the melt is the business of the two mods).
 * The report goes to {@code build/snow_under_trees/report.txt}.
 */
final class SnowUnderTreesSamples {
	private static final List<String> PLOTS = List.of("fresh_pine_natural_1", "oak_hornbeam_natural_1");
	/** Half the side of the census square, blocks (64 × 64 around the plot center). */
	private static final int HALF = 32;
	private static final int LOAD_TICKS = 20 * 25;
	private static final int WINTER_TICKS = 20 * 120;
	private static final int SPRING_TICKS = 20 * 60;
	/** Plants of this mod at the spots from which on the hook must have run at least once. */
	private static final int MIN_MOD_SPOTS = 20;

	private SnowUnderTreesSamples() {
	}

	/** A canopy column: the spot under the crown and the block standing there before the snow. */
	private record Spot(int x, int y, int z, Block before) {
	}

	/** The counts of one plot. */
	private record Counts(int columns, int canopy, int spotsAir, int spotsMod, int spotsOther, int snowed, int modToSnow,
			int modGone, int openSnow) {
		String line() {
			return String.format(Locale.ROOT,
					"columns %d, canopy %d (%.1f%%), spots air %d / mod plant %d / other plant %d; snow under the crowns %d (%.1f%% of"
							+ " the canopy), mod blocks turned to snow %d, mod blocks gone %d; open columns with snow on top %d",
					columns, canopy, 100.0 * canopy / Math.max(1, columns), spotsAir, spotsMod, spotsOther, snowed,
					100.0 * snowed / Math.max(1, canopy), modToSnow, modGone, openSnow);
		}
	}

	static void run(ClientGameTestContext context) {
		if (!FabricLoader.getInstance().isModLoaded(SnowUnderTreesCompat.MOD_ID)) {
			throw new AssertionError("[snow_under_trees] Snow Under Trees is not loaded: run with -Poptimization -PfullPack");
		}
		if (!FabricLoader.getInstance().isModLoaded("sereneseasons")) {
			throw new AssertionError("[snow_under_trees] Serene Seasons is not loaded (no -PnoSeasons)");
		}
		String version = FabricLoader.getInstance().getModContainer(SnowUnderTreesCompat.MOD_ID)
				.map(c -> c.getMetadata().getVersion().getFriendlyString()).orElse("?");
		context.runOnClient(mc -> mc.options.renderDistance().set(8));
		List<String> lines = new ArrayList<>();
		lines.add("# Step F3 (CP1-e): Snow Under Trees " + version + " in the forests of this mod (gameplay scale, "
				+ (2 * HALF) + " x " + (2 * HALF) + " columns per plot)");
		long sparedBefore = SnowUnderTreesCompat.SPARED.sum();
		int snowed = 0;
		int modToSnow = 0;
		int modSpots = 0;
		ResourceKey<WorldPreset> preset = ResourceKey.create(Registries.WORLD_PRESET, PolishForests.id("poland_gameplay"));
		try (TestSingleplayerContext sp = context.worldBuilder().adjustSettings(ui -> SliceClientGameTest.select(ui, preset, false))
				.create()) {
			FellingSamples.setUp(sp);
			FellingSamples.hideHud(context);
			List<SlicePlots.Plot> plots = SlicePlots.of(false).stream().filter(p -> PLOTS.contains(p.name())).toList();
			if (plots.size() != PLOTS.size()) {
				throw new AssertionError("[snow_under_trees] plots not found in slice_plots.txt: " + PLOTS);
			}
			for (SlicePlots.Plot plot : plots) {
				sp.getServer().runCommand("season set mid_summer");
				sp.getServer().runCommand("weather clear");
				sp.getServer().runCommand("gamerule random_tick_speed 3");
				FellingSamples.stand(sp, plot.x() + 0.5, 200, plot.z() + 0.5);
				context.waitTicks(LOAD_TICKS);
				List<Spot> spots = sp.getServer().computeOnServer(s -> census(s.overworld(), plot));
				sp.getServer().runCommand("season set mid_winter");
				sp.getServer().runCommand("weather rain");
				context.waitTicks(WINTER_TICKS);
				Counts winter = sp.getServer().computeOnServer(s -> count(s.overworld(), plot, spots));
				String w = plot.name() + " (" + plot.biome() + ") after " + WINTER_TICKS / 20 + " s of mid winter rain: " + winter.line();
				lines.add(w);
				PolishForests.LOG.info("[snow_under_trees] {}", w);
				snowed += winter.snowed();
				modToSnow += winter.modToSnow();
				modSpots += winter.spotsMod();
				sp.getServer().runCommand("season set late_spring");
				sp.getServer().runCommand("weather clear");
				sp.getServer().runCommand("gamerule random_tick_speed 300");
				context.waitTicks(SPRING_TICKS);
				Counts spring = sp.getServer().computeOnServer(s -> count(s.overworld(), plot, spots));
				String l = plot.name() + " after " + SPRING_TICKS / 20 + " s of late spring (random tick speed 300; report): "
						+ spring.line();
				lines.add(l);
				PolishForests.LOG.info("[snow_under_trees] {}", l);
				sp.getServer().runCommand("gamerule random_tick_speed 3");
			}
		}
		long spared = SnowUnderTreesCompat.SPARED.sum() - sparedBefore;
		String summary = String.format(Locale.ROOT,
				"Snow Under Trees %s: snow under the crowns %d, mod blocks turned to snow %d, mod plants at the spots %d, placements"
						+ " turned away by the hook %d",
				version, snowed, modToSnow, modSpots, spared);
		lines.add("# " + summary);
		write(lines);
		PolishForests.LOG.info("[snow_under_trees] {}", summary);
		if (snowed == 0) {
			throw new AssertionError("[snow_under_trees] no snow under the crowns of this mod's trees in mid winter rain; " + summary);
		}
		if (modToSnow > 0) {
			throw new AssertionError("[snow_under_trees] " + modToSnow + " blocks of this mod turned to snow (the hook did not run?); "
					+ summary);
		}
		if (modSpots >= MIN_MOD_SPOTS && spared == 0) {
			throw new AssertionError("[snow_under_trees] the hook never turned a placement away (a changed method of the mod?); "
					+ summary);
		}
	}

	private static boolean modBlock(BlockState state) {
		return PolishForests.MOD_ID.equals(BuiltInRegistries.BLOCK.getKey(state.getBlock()).getNamespace());
	}

	private static boolean canopy(ServerLevel level, int x, int z) {
		int top = level.getHeight(Heightmap.Types.MOTION_BLOCKING, x, z) - 1;
		BlockState state = level.getBlockState(new BlockPos(x, top, z));
		return state.is(BlockTags.LEAVES) && modBlock(state);
	}

	/**
	 * The spot of a canopy column, as Snow Under Trees finds it: down from the top through air, leaves and logs; a
	 * replaceable block there (a plant, snow) is the spot, else the block above when the ground holds snow; null otherwise.
	 */
	private static BlockPos spot(ServerLevel level, int x, int z) {
		BlockPos.MutableBlockPos pos = new BlockPos.MutableBlockPos(x, level.getHeight(Heightmap.Types.MOTION_BLOCKING, x, z) - 1, z);
		while (pos.getY() > level.getMinY()) {
			BlockState state = level.getBlockState(pos);
			if (!state.isAir() && !state.is(BlockTags.LEAVES) && !state.is(BlockTags.LOGS)) {
				break;
			}
			pos.move(Direction.DOWN);
		}
		BlockState state = level.getBlockState(pos);
		if (state.is(Blocks.SNOW) || (state.canBeReplaced() && state.getFluidState().isEmpty())) {
			return pos.immutable();
		}
		BlockPos above = pos.above();
		return level.getBlockState(above).isAir() && state.isFaceSturdy(level, pos, Direction.UP) ? above : null;
	}

	private static List<Spot> census(ServerLevel level, SlicePlots.Plot plot) {
		List<Spot> spots = new ArrayList<>();
		for (int x = plot.x() - HALF; x < plot.x() + HALF; x++) {
			for (int z = plot.z() - HALF; z < plot.z() + HALF; z++) {
				if (!canopy(level, x, z)) {
					continue;
				}
				BlockPos at = spot(level, x, z);
				if (at != null) {
					spots.add(new Spot(x, at.getY(), z, level.getBlockState(at).getBlock()));
				}
			}
		}
		return spots;
	}

	private static Counts count(ServerLevel level, SlicePlots.Plot plot, List<Spot> spots) {
		int columns = 4 * HALF * HALF;
		int air = 0;
		int mod = 0;
		int other = 0;
		int snowed = 0;
		int modToSnow = 0;
		int modGone = 0;
		for (Spot s : spots) {
			BlockState now = level.getBlockState(new BlockPos(s.x(), s.y(), s.z()));
			boolean wasMod = PolishForests.MOD_ID.equals(BuiltInRegistries.BLOCK.getKey(s.before()).getNamespace());
			if (s.before() == Blocks.AIR || s.before() == Blocks.CAVE_AIR) {
				air++;
			} else if (wasMod) {
				mod++;
			} else {
				other++;
			}
			snowed += now.is(Blocks.SNOW) ? 1 : 0;
			if (wasMod && now.getBlock() != s.before()) {
				modGone++;
				modToSnow += now.is(Blocks.SNOW) ? 1 : 0;
			}
		}
		int openSnow = 0;
		for (int x = plot.x() - HALF; x < plot.x() + HALF; x++) {
			for (int z = plot.z() - HALF; z < plot.z() + HALF; z++) {
				int top = level.getHeight(Heightmap.Types.MOTION_BLOCKING, x, z);
				if (!canopy(level, x, z) && level.getBlockState(new BlockPos(x, top, z)).is(Blocks.SNOW)) {
					openSnow++;
				}
			}
		}
		return new Counts(columns, spots.size(), air, mod, other, snowed, modToSnow, modGone, openSnow);
	}

	private static void write(List<String> lines) {
		Path dir = Path.of(System.getProperty("polishforests.snowUnderTrees.out", "build/snow_under_trees"));
		try {
			Files.createDirectories(dir);
			Files.write(dir.resolve("report.txt"), lines, StandardCharsets.UTF_8);
		} catch (IOException e) {
			throw new UncheckedIOException(e);
		}
	}
}
