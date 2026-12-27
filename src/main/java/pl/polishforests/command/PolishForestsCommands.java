package pl.polishforests.command;

import com.mojang.brigadier.CommandDispatcher;
import com.mojang.brigadier.arguments.IntegerArgumentType;
import com.mojang.brigadier.arguments.StringArgumentType;
import com.mojang.brigadier.context.CommandContext;
import java.util.Arrays;
import java.util.EnumSet;
import java.util.List;
import java.util.Locale;
import java.util.concurrent.CompletableFuture;
import java.util.concurrent.ForkJoinPool;
import java.util.concurrent.ForkJoinWorkerThread;
import java.util.function.IntPredicate;
import java.util.function.Predicate;
import java.util.function.BooleanSupplier;
import java.util.function.Function;
import java.util.stream.Collectors;
import java.util.stream.Stream;
import net.fabricmc.fabric.api.command.v2.CommandRegistrationCallback;
import net.minecraft.ChatFormatting;
import net.minecraft.commands.CommandSourceStack;
import net.minecraft.commands.Commands;
import net.minecraft.commands.SharedSuggestionProvider;
import net.minecraft.network.chat.ClickEvent;
import net.minecraft.network.chat.Component;
import net.minecraft.network.chat.ComponentUtils;
import net.minecraft.network.chat.HoverEvent;
import net.minecraft.network.chat.MutableComponent;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.world.level.levelgen.Heightmap;
import net.minecraft.world.phys.Vec3;
import org.jspecify.annotations.Nullable;
import pl.polishforests.PolishForests;
import pl.polishforests.worldgen.chunk.PolandChunkGenerator;
import pl.polishforests.worldgen.feature.AnthillFeature;
import pl.polishforests.worldgen.feature.plan.AnthillPlan;
import pl.polishforests.worldgen.feature.tatra.TatraSites;
import pl.polishforests.worldgen.habitat.AltitudinalBelts;
import pl.polishforests.worldgen.habitat.Calibration;
import pl.polishforests.worldgen.habitat.Habitat;
import pl.polishforests.worldgen.habitat.HabitatBiome;
import pl.polishforests.worldgen.habitat.HabitatClassifier;
import pl.polishforests.worldgen.habitat.Zone;
import pl.polishforests.worldgen.landscape.ColumnSample;
import pl.polishforests.worldgen.landscape.LandscapeModel;
import pl.polishforests.worldgen.landscape.LandscapeScale;
import pl.polishforests.worldgen.landscape.LandscapeType;
import pl.polishforests.worldgen.landscape.Landform;
import pl.polishforests.worldgen.landscape.Substrate;
import pl.polishforests.worldgen.landscape.TatraPart;
import pl.polishforests.worldgen.landscape.WaterKind;
import pl.polishforests.worldgen.tree.StandComposition;

/**
 * Diagnostic commands of the "Poland" world:
 * <ul>
 * <li>{@code /polishforests find <target>} – the nearest landscape type or landform;</li>
 * <li>{@code /polishforests find biome <id>} and {@code find zone <id>} (step S9) – the nearest biome or zone of the
 * habitat classifier ({@link HabitatTargets});</li>
 * <li>{@code /polishforests elevation <from> <to>} – the nearest terrain with an elevation in the given range (m a.s.l.);</li>
 * <li>{@code /polishforests highest [radius_km]} – the highest point in the area;</li>
 * <li>{@code /polishforests list} – available targets;</li>
 * <li>{@code /polishforests here} – description of the terrain at the player's position and (step S9) its habitat
 * ({@link HabitatInfo}).</li>
 * </ul>
 */
public final class PolishForestsCommands {
	private PolishForestsCommands() {
	}

	/** Target kind: landscape type, belt, water, coast or landform. */
	private enum Kind {
		LANDSCAPE, BELT, WATER, COAST, LANDFORM,
		/** Step TT1: the parts of the Tatra complexes, searched around the Tatra massifs ({@link #searchTatra}). */
		TATRA,
		/** Step TT6: the anchors of the Tatra details ({@link TatraSites}), searched in rings of cells around the massifs. */
		SITE,
		/** Step FA8: the anthills of the plan ({@link AnthillPlan}), searched in rings of its cells. */
		ANTHILL
	}

	/**
	 * Search targets. {@code fine} marks small objects (searched more densely, over a smaller area),
	 * {@code forms} – the need for a full terrain description instead of just the column sample, and
	 * {@code coastal} – objects in a narrow coastal strip, first searched coarsely by distance from the
	 * coastline.
	 */
	public enum Target {
		OUTWASH_PLAIN(Kind.LANDSCAPE, false, false, d -> d.sample().type() == LandscapeType.OUTWASH_PLAIN),
		MORAINE_PLATEAU(Kind.LANDSCAPE, false, false, d -> d.sample().type() == LandscapeType.MORAINE_PLATEAU),
		OLD_GLACIAL_PLAIN(Kind.LANDSCAPE, false, false, d -> d.sample().type() == LandscapeType.OLD_GLACIAL_PLAIN),
		FOOTHILLS(Kind.LANDSCAPE, false, false, d -> d.sample().type() == LandscapeType.FOOTHILLS),
		BESKIDS(Kind.LANDSCAPE, false, false, d -> d.sample().type() == LandscapeType.BESKIDS),
		SEA(Kind.LANDSCAPE, false, false, true, d -> d.sample().type() == LandscapeType.SEA),
		COASTLAND(Kind.LANDSCAPE, true, false, true, d -> d.sample().type() == LandscapeType.COASTLAND),
		// Belts by the nominal boundary from habitat/AltitudinalBelts (no aspect correction, like the terrain description).
		LOWER_MONTANE(Kind.BELT, false, false,
				d -> d.sample().type() == LandscapeType.BESKIDS && !AltitudinalBelts.isUpperMontane(d.sample().surface())),
		UPPER_MONTANE(Kind.BELT, false, false,
				d -> d.sample().type() == LandscapeType.BESKIDS && AltitudinalBelts.isUpperMontane(d.sample().surface())),
		RIVER(Kind.WATER, true, false, d -> d.sample().waterKind() == WaterKind.RIVER && d.sample().hasWater()),
		LAKE(Kind.WATER, true, false, d -> d.sample().waterKind().isLake() && d.sample().hasWater()),
		TUNNEL_VALLEY_LAKE(Kind.WATER, true, false,
				d -> d.sample().waterKind() == WaterKind.LAKE && d.sample().hasWater()),
		KETTLE_POND(Kind.WATER, true, false, d -> d.sample().waterKind() == WaterKind.KETTLE && d.sample().hasWater()),
		// Step S9: the peatland from the habitat (raised bog, fen and transition mire), not from the peat substrate of the
		// model, which also lies under bog woodlands and alder carrs.
		PEATLAND(Kind.WATER, code -> Habitat.biome(code) == HabitatBiome.RAISED_BOG || Habitat.biome(code) == HabitatBiome.FEN,
				true),
		STREAM(Kind.WATER, true, true, d -> d.forms().contains(Landform.STREAM)),
		HEADWATERS(Kind.WATER, true, true, d -> d.forms().contains(Landform.HEADWATERS)),
		OXBOW_LAKE(Kind.WATER, true, false, d -> d.sample().waterKind() == WaterKind.OXBOW && d.sample().hasWater()),
		LAGOON(Kind.WATER, true, true, true, d -> d.forms().contains(Landform.LAGOON)),
		RIVER_MOUTH(Kind.WATER, true, true, true, d -> d.forms().contains(Landform.RIVER_MOUTH)),
		BEACH(Kind.COAST, true, true, true, d -> d.forms().contains(Landform.BEACH)),
		COASTAL_DUNES(Kind.COAST, true, true, true, d -> d.forms().contains(Landform.COASTAL_DUNES)),
		// Step K8b2: a cliff of a high shore (not the high foredune of a low shore, which also gets the CLIFF landform), at
		// least CLIFF_MIN_HEIGHT high; the seaward wall is checked in matches (it needs the model).
		CLIFF(Kind.COAST, true, true, true, d -> d.forms().contains(Landform.CLIFF)
				&& d.sample().terrain().lowShore() < Calibration.LOW_SHORE
				&& d.sample().terrain().cliffHeight() >= CLIFF_MIN_HEIGHT),
		RIVER_VALLEY(Kind.LANDFORM, true, false,
				d -> d.sample().substrate() == Substrate.ALLUVIUM || d.sample().waterKind() == WaterKind.RIVER),
		VALLEY_SLOPE(Kind.LANDFORM, true, true, d -> d.forms().contains(Landform.VALLEY_SLOPE)),
		TUNNEL_VALLEY(Kind.LANDFORM, true, true, d -> d.forms().contains(Landform.TUNNEL_VALLEY)),
		INLAND_DUNES(Kind.LANDFORM, true, true, d -> d.forms().contains(Landform.INLAND_DUNES)),
		END_MORAINE(Kind.LANDFORM, true, true, d -> d.forms().contains(Landform.END_MORAINE)),
		RIDGE(Kind.LANDFORM, true, true, d -> d.forms().contains(Landform.RIDGE)),
		SUMMIT(Kind.LANDFORM, true, true, d -> d.forms().contains(Landform.SUMMIT)),
		MOUNTAIN_PASS(Kind.LANDFORM, true, true, d -> d.forms().contains(Landform.MOUNTAIN_PASS)),
		MOUNTAIN_VALLEY(Kind.LANDFORM, true, true, d -> d.forms().contains(Landform.MOUNTAIN_VALLEY)),
		// Step TT1: the Tatra complexes (only in a world with the Tatras), searched around the Tatra massifs.
		TATRA(Kind.TATRA, false, false, d -> d.sample().type() == LandscapeType.TATRA),
		HIGH_TATRA(Kind.TATRA, false, false, d -> d.sample().terrain().tatraPart().high()),
		WESTERN_TATRA(Kind.TATRA, false, false, d -> d.sample().terrain().tatraPart() == TatraPart.WESTERN_TATRA),
		PODHALE(Kind.TATRA, false, false, d -> d.sample().terrain().tatraPart() == TatraPart.PODHALE_BASIN),
		CIRQUE(Kind.TATRA, true, false, d -> d.sample().terrain().has(Landform.CIRQUE)),
		U_VALLEY(Kind.TATRA, true, false, d -> d.sample().terrain().has(Landform.U_VALLEY)),
		// Step TT2: the tarns and the fine relief of the Tatras, and the perennial snow patches (a habitat zone).
		TARN(Kind.TATRA, true, false, d -> d.sample().waterKind() == WaterKind.TARN),
		PINNACLE(Kind.TATRA, true, false, d -> d.sample().terrain().has(Landform.PINNACLE)),
		GULLY(Kind.TATRA, true, false, d -> d.sample().terrain().has(Landform.GULLY)),
		SCREE(Kind.TATRA, true, false, d -> d.sample().terrain().has(Landform.SCREE)),
		MORAINE(Kind.TATRA, true, false, d -> d.sample().terrain().has(Landform.MORAINE)),
		SNOW_PATCH(Kind.TATRA, code -> Habitat.zone(code) == Zone.SNOW_PATCH, true),
		// Step TT6: the details of the Tatras (anchors, TatraSites): a karst spring, the mouth of a cave in a limestone slope,
		// a waterfall and (only in the present-day mode) a shepherd's hut.
		KARST_SPRING(TatraSites.Kind.SPRING),
		CAVE_MOUTH(TatraSites.Kind.CAVE_MOUTH),
		WATERFALL(TatraSites.Kind.WATERFALL),
		SHEPHERD_HUT(TatraSites.Kind.SHEPHERD_HUT),
		// Step TT7: the foreland north of the Podhale (a Gorce-type flysch ridge) and a river in a gorge through it.
		TATRA_FORELAND(Kind.TATRA, false, false, d -> d.sample().terrain().tatraPart() == TatraPart.FORELAND),
		FORELAND_GORGE(Kind.TATRA, true, false,
				d -> d.sample().terrain().tatraPart() == TatraPart.FORELAND && d.sample().waterKind() == WaterKind.RIVER),
		// Step FA8: a mound of the red wood ant on a forest edge or in a canopy gap (both world types).
		ANTHILL(Kind.ANTHILL, true, false, d -> false);

		final Kind kind;
		final boolean fine;
		final boolean forms;
		final boolean coastal;
		final Predicate<LandscapeModel.Description> test;
		/** Step S9: a test on the habitat code of the column instead of the terrain description (null: none). */
		final IntPredicate habitat;
		/** Step TT6: the kind of detail of a {@link Kind#SITE} target (null: another kind of target). */
		final TatraSites.Kind site;

		Target(Kind kind, boolean fine, boolean forms, Predicate<LandscapeModel.Description> test) {
			this(kind, fine, forms, false, test);
		}

		Target(Kind kind, boolean fine, boolean forms, boolean coastal, Predicate<LandscapeModel.Description> test) {
			this.kind = kind;
			this.fine = fine;
			this.forms = forms;
			this.coastal = coastal;
			this.test = test;
			this.habitat = null;
			this.site = null;
		}

		Target(TatraSites.Kind site) {
			this.kind = Kind.SITE;
			this.fine = false;
			this.forms = false;
			this.coastal = false;
			this.test = d -> false;
			this.habitat = null;
			this.site = site;
		}

		Target(Kind kind, IntPredicate habitat, boolean fine) {
			this.kind = kind;
			this.fine = fine;
			this.forms = false;
			this.coastal = false;
			this.test = d -> false;
			this.habitat = habitat;
			this.site = null;
		}

		public String id() {
			return name().toLowerCase(Locale.ROOT);
		}

		public Component displayName() {
			return Component.translatable("polishforests.target." + id());
		}
	}

	public static void register() {
		CommandRegistrationCallback.EVENT.register((dispatcher, context, selection) -> register(dispatcher));
	}

	/**
	 * The command tree. Step HG1 of docs/06-wersja-1-0.md (V1-d4): {@code find}, {@code elevation}, {@code highest} and
	 * {@code fauna} need the game master level, {@code list} and {@code here} stay open to every player
	 * ({@code CommandPermissionsTest}).
	 */
	static void register(CommandDispatcher<CommandSourceStack> dispatcher) {
		dispatcher.register(Commands.literal("polishforests")
				.then(Commands.literal("find")
						.requires(Commands.hasPermission(Commands.LEVEL_GAMEMASTERS))
						// Step S9: biomes and zones of the habitat classifier, with suggestions from the enums.
						.then(Commands.literal("biome")
								.then(Commands.argument("biome", StringArgumentType.word())
										.suggests((ctx, builder) -> SharedSuggestionProvider.suggest(
												Arrays.stream(HabitatBiome.values()).map(HabitatBiome::id), builder))
										.executes(PolishForestsCommands::findBiome)))
						.then(Commands.literal("zone")
								.then(Commands.argument("zone", StringArgumentType.word())
										.suggests((ctx, builder) -> SharedSuggestionProvider.suggest(zoneIds(), builder))
										.executes(PolishForestsCommands::findZone)))
						// Step DR1 of docs/05-m3-drzewa.md: the composition types of the managed stands.
						.then(Commands.literal("stand")
								.then(Commands.argument("stand", StringArgumentType.word())
										.suggests((ctx, builder) -> SharedSuggestionProvider.suggest(standIds(), builder))
										.executes(PolishForestsCommands::findStand)))
						.then(Commands.argument("target", StringArgumentType.word())
								.suggests((ctx, builder) -> SharedSuggestionProvider.suggest(
										Arrays.stream(Target.values()).map(Target::id), builder))
								.executes(PolishForestsCommands::find)))
				.then(Commands.literal("elevation")
						.requires(Commands.hasPermission(Commands.LEVEL_GAMEMASTERS))
						.then(Commands.argument("from", IntegerArgumentType.integer(-100, 3_000))
								.then(Commands.argument("to", IntegerArgumentType.integer(-100, 3_000))
										.executes(PolishForestsCommands::findElevation))))
				.then(Commands.literal("highest")
						.requires(Commands.hasPermission(Commands.LEVEL_GAMEMASTERS))
						.executes(ctx -> highest(ctx, -1))
						.then(Commands.argument("radius_km", IntegerArgumentType.integer(1, 200))
								.executes(ctx -> highest(ctx, IntegerArgumentType.getInteger(ctx, "radius_km")))))
				.then(Commands.literal("list").executes(PolishForestsCommands::list))
				.then(Commands.literal("here").executes(PolishForestsCommands::here))
				// Step FA1: the animals around the player by species and state.
				.then(FaunaCommand.node()));
	}

	private static LandscapeModel modelOrNull(ServerLevel level) {
		if (level.getChunkSource().getGenerator() instanceof PolandChunkGenerator gen) {
			return gen.model(level.getSeed());
		}
		return null;
	}

	private static LandscapeModel requireModel(CommandSourceStack source) {
		LandscapeModel model = modelOrNull(source.getLevel());
		if (model == null) {
			source.sendFailure(Component.translatable("polishforests.command.not_poland"));
		}
		return model;
	}

	// ------------------------------------------------------------------ list and here

	private static int list(CommandContext<CommandSourceStack> ctx) {
		CommandSourceStack source = ctx.getSource();
		for (Kind kind : Kind.values()) {
			MutableComponent line = Component.translatable("polishforests.kind." + kind.name().toLowerCase(Locale.ROOT))
					.withStyle(ChatFormatting.GOLD).append(": ");
			boolean first = true;
			for (Target t : Target.values()) {
				if (t.kind != kind) {
					continue;
				}
				if (!first) {
					line.append(", ");
				}
				first = false;
				line.append(Component.literal(t.id()).withStyle(s -> s.withColor(ChatFormatting.GREEN)
						.withClickEvent(new ClickEvent.SuggestCommand("/polishforests find " + t.id()))
						.withHoverEvent(new HoverEvent.ShowText(t.displayName()))));
			}
			source.sendSuccess(() -> line, false);
		}
		// Step S9: the biomes and zones of find biome and find zone.
		MutableComponent biomes = Component.translatable("polishforests.kind.biome").withStyle(ChatFormatting.GOLD).append(": ");
		for (HabitatBiome b : HabitatBiome.values()) {
			if (b.ordinal() > 0) {
				biomes.append(", ");
			}
			biomes.append(listEntry(b.id(), "/polishforests find biome " + b.id(), biomeName(b)));
		}
		source.sendSuccess(() -> biomes, false);
		MutableComponent zones = Component.translatable("polishforests.kind.zone").withStyle(ChatFormatting.GOLD).append(": ");
		List<String> ids = zoneIds().toList();
		for (int i = 0; i < ids.size(); i++) {
			if (i > 0) {
				zones.append(", ");
			}
			zones.append(listEntry(ids.get(i), "/polishforests find zone " + ids.get(i), HabitatInfo.zone(ids.get(i))));
		}
		source.sendSuccess(() -> zones, false);
		return Target.values().length + HabitatBiome.values().length + ids.size();
	}

	private static Component listEntry(String id, String command, Component name) {
		return Component.literal(id).withStyle(s -> s.withColor(ChatFormatting.GREEN)
				.withClickEvent(new ClickEvent.SuggestCommand(command)).withHoverEvent(new HoverEvent.ShowText(name)));
	}

	private static Component biomeName(HabitatBiome b) {
		return Component.translatable("biome.polishforests." + b.id());
	}

	/** Ids of the zones a player can search for (every zone except NONE). */
	static Stream<String> zoneIds() {
		return Arrays.stream(Zone.values()).filter(z -> z != Zone.NONE).map(Zone::id);
	}

	/** Step TT6: how far {@code here} looks for an anchor of a Tatra detail (blocks). */
	static final double HERE_DETAIL = 24;

	private static int here(CommandContext<CommandSourceStack> ctx) {
		CommandSourceStack source = ctx.getSource();
		pl.polishforests.worldgen.vanilla.VanillaForestWorld vanilla = VanillaTargets.of(source.getLevel());
		if (vanilla != null) {
			return hereVanilla(source, vanilla);
		}
		LandscapeModel model = requireModel(source);
		if (model == null) {
			return 0;
		}
		Vec3 pos = source.getPosition();
		LandscapeModel.Description d = model.describe(pos.x, pos.z);
		ColumnSample s = d.sample();
		String water = s.hasWater() ? s.waterKind().name().toLowerCase(Locale.ROOT) + " " + s.waterLevel() + " m" : "-";
		String forms = d.forms().isEmpty() ? "-"
				: d.forms().stream().map(f -> f.name().toLowerCase(Locale.ROOT)).collect(Collectors.joining(", "));
		source.sendSuccess(() -> Component.translatable("polishforests.command.here",
				s.type().name().toLowerCase(Locale.ROOT), String.format(Locale.ROOT, "%.1f", s.surface()),
				s.substrate().name().toLowerCase(Locale.ROOT), water, forms), false);
		// Step TT1: in a Tatra complex the part, the rock and the height in meters and in blocks.
		TatraPart part = s.terrain().tatraPart();
		if (part != TatraPart.NONE) {
			Substrate rock = s.terrain().rock();
			int y = generator(source).vertical().topBlockY(s.surface());
			source.sendSuccess(() -> Component.translatable("polishforests.command.here_tatra",
					Component.translatable("polishforests.tatra_part." + part.name().toLowerCase(Locale.ROOT)),
					rock == null ? Component.translatable("polishforests.tatra_rock.none")
							: Component.translatable("polishforests.tatra_rock." + rock.name().toLowerCase(Locale.ROOT)),
					String.format(Locale.ROOT, "%.0f", s.surface()), y), false);
		}
		// Step TT6: an anchor of a Tatra detail within 24 blocks (a waterfall, a karst spring, a cave mouth, a hut).
		if (part != TatraPart.NONE) {
			HabitatClassifier hc = generator(source).classifier(source.getLevel().getSeed());
			TatraSites.Site near = TatraSites.nearest(model, pos.x, pos.z, HERE_DETAIL, hc.mode() == HabitatClassifier.Mode.PRESENT_DAY,
					(x, z) -> hc.classify(model.sample(x, z), x, z));
			if (near != null) {
				int distance = (int) Math.round(Math.hypot(near.x() - pos.x, near.z() - pos.z));
				source.sendSuccess(() -> Component.translatable("polishforests.command.here_detail",
						Component.translatable("polishforests.target." + near.kind().targetId()), distance, near.x(), near.z()), false);
			}
		}
		// Step TT3: in the mountains the altitudinal belt of the column and its belt profile (Beskids, Tatras or their blend).
		{
			HabitatClassifier classifier = generator(source).classifier(source.getLevel().getSeed());
			pl.polishforests.worldgen.habitat.AltitudinalBelts.Belt belt = classifier.belt(s, pos.x, pos.z);
			if (belt != pl.polishforests.worldgen.habitat.AltitudinalBelts.Belt.NONE) {
				String profile = classifier.beltProfile(s, pos.x, pos.z);
				source.sendSuccess(() -> Component.translatable("polishforests.command.here_belt",
						Component.translatable("polishforests.belt." + belt.id()),
						Component.translatable("polishforests.belt_profile." + profile)), false);
			}
		}
		// Step DR1: the stand of the column (managed or natural, the age class, the composition type of a managed stand).
		{
			int bx = (int) Math.floor(pos.x);
			int bz = (int) Math.floor(pos.z);
			HabitatClassifier classifier = generator(source).classifier(source.getLevel().getSeed());
			int code = classifier.classify(s, pos.x, pos.z);
			if (pl.polishforests.worldgen.habitat.Habitat.biome(code).group() == pl.polishforests.worldgen.habitat.HabitatBiome.Group.FOREST) {
				pl.polishforests.worldgen.tree.ForestStandMap stands = generator(source).standMap(source.getLevel().getSeed());
				pl.polishforests.worldgen.tree.ForestStandMap.Stand stand = stands.stand(bx, bz);
				StandComposition type = stands.composition(bx, bz, code);
				pl.polishforests.worldgen.tree.AgeClass age = pl.polishforests.worldgen.feature.plan.YoungStandPlan.ageAt(stands,
						source.getLevel().getSeed(), code, bx, bz);
				source.sendSuccess(() -> Component.translatable("polishforests.command.here_stand",
						Component.translatable(stand.natural() ? "polishforests.stand.natural" : "polishforests.stand.managed"),
						// Step DR3: the young stage of a managed stand (clearcut, plantation, thicket) in place of its class, where the
						// old trees are gone (DP-259).
						Component.translatable("polishforests.age." + age.id()),
						Component.translatable("polishforests.composition." + type.id())), false);
			}
		}
		// Step S9: the second line, the habitat of the column (biome, STL, association, zone, soil, DGW, O, P, T and the
		// trees of the stand, the pale-bark stand-ins marked as placeholders until M3).
		HabitatInfo info = HabitatInfo.of(source.getLevel(), (int) Math.floor(pos.x), (int) Math.floor(pos.y),
				(int) Math.floor(pos.z));
		if (info != null) {
			source.sendSuccess(info::line, false);
		}
		return 1;
	}

	/**
	 * Step W1: {@code here} in the world type "Default + Polish Forests": the surface biome of the column, and for a habitat
	 * biome the habitat line (its canonical code, O and P of that world, the trees of the stand rule).
	 */
	private static int hereVanilla(CommandSourceStack source, pl.polishforests.worldgen.vanilla.VanillaForestWorld world) {
		Vec3 pos = source.getPosition();
		int x = (int) Math.floor(pos.x);
		int z = (int) Math.floor(pos.z);
		var biome = source.getLevel().getBiome(net.minecraft.core.BlockPos.containing(pos));
		String id = biome.unwrapKey().map(k -> k.identifier().toString()).orElse("?");
		source.sendSuccess(() -> Component.translatable("polishforests.command.vanilla_here",
				Component.literal(id).withStyle(ChatFormatting.GREEN)), false);
		// Step C2: the temperature at the point (the column's vanilla biome, the height, the season) and its precipitation.
		PointClimate climate = PointClimate.of(source.getLevel(), biome, net.minecraft.core.BlockPos.containing(pos));
		source.sendSuccess(climate::line, false);
		int code = world.code(biome);
		// Step DR4R: on a vanilla wooded biome with the stand of a forest of the mod (stage 1) the habitat of that stand.
		int stand = world.standCode(biome);
		if (pl.polishforests.worldgen.vanilla.VanillaForestWorld.forest(code) || stand != 0) {
			HabitatInfo info = HabitatInfo.vanilla(source.getLevel(), stand != 0 ? stand : code, x, (int) Math.floor(pos.y), z);
			source.sendSuccess(info::line, false);
		}
		return 1;
	}

	// ------------------------------------------------------------------ search

	private static int find(CommandContext<CommandSourceStack> ctx) {
		CommandSourceStack source = ctx.getSource();
		pl.polishforests.worldgen.vanilla.VanillaForestWorld vanilla = VanillaTargets.of(source.getLevel());
		if (vanilla != null) {
			return findVanilla(source, vanilla, StringArgumentType.getString(ctx, "target").toUpperCase(Locale.ROOT));
		}
		LandscapeModel model = requireModel(source);
		if (model == null) {
			return 0;
		}
		HabitatTargets.World world = new HabitatTargets.World(model, generator(source).classifier(source.getLevel().getSeed()));
		String arg = StringArgumentType.getString(ctx, "target").toUpperCase(Locale.ROOT);
		Target target;
		try {
			target = Target.valueOf(arg);
		} catch (IllegalArgumentException e) {
			source.sendFailure(Component.translatable("polishforests.command.unknown_target", arg.toLowerCase(Locale.ROOT)));
			return 0;
		}
		Vec3 origin = source.getPosition();
		source.sendSuccess(() -> Component.translatable("polishforests.command.searching", target.displayName()), false);
		if (target.kind == Kind.ANTHILL) {
			PolandChunkGenerator generator = generator(source);
			long seed = source.getLevel().getSeed();
			AnthillPlan.Site site = anthillSite((x, z) -> world.code(x, z), generator.standMap(seed));
			runAnthillSearch(source, origin, seed, site, generator.localScale(), target.displayName());
			return 1;
		}
		double[][] phases = phases(model, target.fine);
		if ((target.kind == Kind.TATRA || target.kind == Kind.SITE) && !model.hasTatra()) {
			source.sendFailure(Component.translatable("polishforests.command.no_tatra"));
			return 0;
		}
		// Step TT6: the huts are built only in the present-day mode.
		if (target.site != null && !TatraSites.exists(target.site, presentDay(world))) {
			source.sendFailure(Component.translatable("polishforests.command.not_in_mode", target.displayName(), modeName(world)));
			return 0;
		}
		double radius = target.coastal ? coastalRadius(model) : target.kind == Kind.TATRA || target.kind == Kind.SITE
				? tatraRadius(model) : phases[phases.length - 1][1];
		runSearch(source, origin, cancelled -> locate(world, target, origin.x, origin.z, cancelled), radius,
				target.displayName());
		return 1;
	}

	/** Step W1: {@code find <target>} in the world type "Default + Polish Forests" (sea, river, beach). */
	private static int findVanilla(CommandSourceStack source, pl.polishforests.worldgen.vanilla.VanillaForestWorld world, String arg) {
		Target target;
		try {
			target = Target.valueOf(arg);
		} catch (IllegalArgumentException e) {
			source.sendFailure(Component.translatable("polishforests.command.unknown_target", arg.toLowerCase(Locale.ROOT)));
			return 0;
		}
		if (target.kind == Kind.ANTHILL) {
			// Step FA8: the plan on the surface codes of the world's biome source and the stand map of the world type.
			Vec3 origin = source.getPosition();
			source.sendSuccess(() -> Component.translatable("polishforests.command.searching", target.displayName()), false);
			long seed = source.getLevel().getSeed();
			AnthillPlan.Site site = anthillSite(world::surfaceCode, world.standMap(seed));
			runAnthillSearch(source, origin, seed, site, world.localScale(), target.displayName());
			return 1;
		}
		IntPredicate test = VanillaTargets.target(target);
		if (test == null) {
			source.sendFailure(Component.translatable("polishforests.command.vanilla_no_target", target.displayName()));
			return 0;
		}
		Vec3 origin = source.getPosition();
		source.sendSuccess(() -> Component.translatable("polishforests.command.searching", target.displayName()), false);
		runSearch(source, origin, cancelled -> VanillaTargets.locate(world, test, origin.x, origin.z, cancelled),
				VanillaTargets.radius(), target.displayName());
		return 1;
	}

	/** Step S9: {@code find biome <id>}. */
	private static int findBiome(CommandContext<CommandSourceStack> ctx) {
		CommandSourceStack source = ctx.getSource();
		pl.polishforests.worldgen.vanilla.VanillaForestWorld vanilla = VanillaTargets.of(source.getLevel());
		if (vanilla != null) {
			return findBiomeVanilla(source, vanilla, StringArgumentType.getString(ctx, "biome").toLowerCase(Locale.ROOT));
		}
		HabitatTargets.World world = requireWorld(source);
		if (world == null) {
			return 0;
		}
		String arg = StringArgumentType.getString(ctx, "biome").toLowerCase(Locale.ROOT);
		HabitatBiome biome = HabitatBiome.byId(arg);
		if (biome == null) {
			source.sendFailure(Component.translatable("polishforests.command.unknown_biome", arg));
			return 0;
		}
		Component name = biomeName(biome);
		if (!HabitatTargets.occurs(biome, world.classifier().mode())) {
			source.sendFailure(Component.translatable("polishforests.command.not_in_mode", name, modeName(world)));
			return 0;
		}
		if (HabitatTargets.tatraOnly(biome) && !world.model().hasTatra()) {
			source.sendFailure(Component.translatable("polishforests.command.no_tatra"));
			return 0;
		}
		Vec3 origin = source.getPosition();
		source.sendSuccess(() -> Component.translatable("polishforests.command.searching", name), false);
		runSearch(source, origin, cancelled -> HabitatTargets.locate(world, biome, origin.x, origin.z, cancelled),
				HabitatTargets.radius(world, biome), name);
		return 1;
	}

	/** Step W1: {@code find biome <id>} in the world type "Default + Polish Forests". */
	private static int findBiomeVanilla(CommandSourceStack source, pl.polishforests.worldgen.vanilla.VanillaForestWorld world,
			String arg) {
		HabitatBiome biome = HabitatBiome.byId(arg);
		if (biome == null) {
			source.sendFailure(Component.translatable("polishforests.command.unknown_biome", arg));
			return 0;
		}
		Component name = biomeName(biome);
		IntPredicate test = VanillaTargets.biome(biome);
		if (test == null) {
			source.sendFailure(Component.translatable("polishforests.command.vanilla_absent", name, VanillaTargets.presentIds()));
			return 0;
		}
		Vec3 origin = source.getPosition();
		source.sendSuccess(() -> Component.translatable("polishforests.command.searching", name), false);
		runSearch(source, origin, cancelled -> VanillaTargets.locate(world, test, origin.x, origin.z, cancelled),
				VanillaTargets.radius(), name);
		return 1;
	}

	/** Step S9: {@code find zone <id>}. */
	private static int findZone(CommandContext<CommandSourceStack> ctx) {
		CommandSourceStack source = ctx.getSource();
		if (VanillaTargets.of(source.getLevel()) != null) {
			source.sendFailure(Component.translatable("polishforests.command.vanilla_no_zones"));
			return 0;
		}
		HabitatTargets.World world = requireWorld(source);
		if (world == null) {
			return 0;
		}
		String arg = StringArgumentType.getString(ctx, "zone").toLowerCase(Locale.ROOT);
		Zone zone = Arrays.stream(Zone.values()).filter(z -> z != Zone.NONE && z.id().equals(arg)).findFirst().orElse(null);
		if (zone == null) {
			source.sendFailure(Component.translatable("polishforests.command.unknown_zone", arg));
			return 0;
		}
		Component name = HabitatInfo.zone(zone.id());
		if (!HabitatTargets.occurs(zone, world.classifier().mode())) {
			source.sendFailure(Component.translatable("polishforests.command.not_in_mode", name, modeName(world)));
			return 0;
		}
		if (!HabitatTargets.occurs(zone, world.model().scale())) {
			source.sendFailure(Component.translatable("polishforests.command.not_in_scale", name));
			return 0;
		}
		if (HabitatTargets.tatraOnly(zone) && !world.model().hasTatra()) {
			source.sendFailure(Component.translatable("polishforests.command.no_tatra"));
			return 0;
		}
		Vec3 origin = source.getPosition();
		source.sendSuccess(() -> Component.translatable("polishforests.command.searching", name), false);
		runSearch(source, origin, cancelled -> HabitatTargets.locate(world, zone, origin.x, origin.z, cancelled),
				HabitatTargets.radius(world, zone), name);
		return 1;
	}

	/**
	 * Step DR1: the composition types of {@code find stand} (every type but the basic one); step DR3: and the young stages
	 * of the managed stands ({@code clearcut}, {@code plantation}, {@code thicket}).
	 */
	static Stream<String> standIds() {
		return Stream.concat(Arrays.stream(StandComposition.values()).filter(c -> c != StandComposition.BASIC).map(StandComposition::id),
				Arrays.stream(pl.polishforests.worldgen.tree.AgeClass.young()).map(pl.polishforests.worldgen.tree.AgeClass::id));
	}

	/**
	 * Step DR1: {@code find stand <type>}: the nearest managed stand of a composition type (a birch stand, in the
	 * present-day mode a pine stand on a broadleaved site or a planted spruce stand), from the world's stand map and the
	 * habitat codes, as the tree stand plants it.
	 */
	private static int findStand(CommandContext<CommandSourceStack> ctx) {
		CommandSourceStack source = ctx.getSource();
		if (VanillaTargets.of(source.getLevel()) != null) {
			source.sendFailure(Component.translatable("polishforests.command.vanilla_no_stands"));
			return 0;
		}
		HabitatTargets.World world = requireWorld(source);
		if (world == null) {
			return 0;
		}
		String arg = StringArgumentType.getString(ctx, "stand").toLowerCase(Locale.ROOT);
		pl.polishforests.worldgen.tree.AgeClass young = pl.polishforests.worldgen.tree.AgeClass.byId(arg);
		if (young != null && young.isYoung()) {
			// Step DR3: the nearest stand of a young stage (the clearcut without the fellings in nests of the beech and fir
			// forests), from the world's stand map and the habitat codes, as the tree stand clears and plants it.
			Component stage = Component.translatable("polishforests.age." + young.id());
			long worldSeed = source.getLevel().getSeed();
			pl.polishforests.worldgen.tree.ForestStandMap map = generator(source).standMap(worldSeed);
			Vec3 at = source.getPosition();
			source.sendSuccess(() -> Component.translatable("polishforests.command.searching", stage), false);
			runSearch(source, at, cancelled -> HabitatTargets.locate(world, worldSeed, map, young, at.x, at.z, cancelled),
					HabitatTargets.radius(world, StandComposition.BIRCH), stage);
			return 1;
		}
		StandComposition type = StandComposition.byId(arg);
		if (type == null || type == StandComposition.BASIC) {
			source.sendFailure(Component.translatable("polishforests.command.unknown_stand", arg));
			return 0;
		}
		Component name = Component.translatable("polishforests.composition." + type.id());
		if (type.presentDayOnly() && world.classifier().mode() != HabitatClassifier.Mode.PRESENT_DAY) {
			source.sendFailure(Component.translatable("polishforests.command.not_in_mode", name, modeName(world)));
			return 0;
		}
		pl.polishforests.worldgen.tree.ForestStandMap stands = generator(source).standMap(source.getLevel().getSeed());
		Vec3 origin = source.getPosition();
		source.sendSuccess(() -> Component.translatable("polishforests.command.searching", name), false);
		runSearch(source, origin, cancelled -> HabitatTargets.locate(world, stands, type, origin.x, origin.z, cancelled),
				HabitatTargets.radius(world, type), name);
		return 1;
	}

	private static Component modeName(HabitatTargets.World world) {
		return Component.translatable(world.classifier().mode() == HabitatClassifier.Mode.PRESENT_DAY
				? "polishforests.options.landscape.today" : "polishforests.options.landscape.natural");
	}

	private static PolandChunkGenerator generator(CommandSourceStack source) {
		return (PolandChunkGenerator) source.getLevel().getChunkSource().getGenerator();
	}

	private static HabitatTargets.World requireWorld(CommandSourceStack source) {
		HabitatTargets.World world = HabitatTargets.World.of(source.getLevel());
		if (world == null) {
			source.sendFailure(Component.translatable("polishforests.command.not_poland"));
		}
		return world;
	}

	/** The nearest location of a target that does not need the habitat (every target but the peatland), {x, z} or null. */
	public static double[] locate(LandscapeModel model, Target target, double ox, double oz) {
		if (target.habitat != null) {
			throw new IllegalArgumentException("The target " + target.id() + " needs the habitat classifier");
		}
		return locate(new HabitatTargets.World(model, null), target, ox, oz);
	}

	/** The nearest location of the target from point {@code (ox, oz)}: {x, z} or null. */
	public static double[] locate(HabitatTargets.World world, Target target, double ox, double oz) {
		return locate(world, target, ox, oz, () -> false);
	}

	/** As {@link #locate(HabitatTargets.World, Target, double, double)}; true from {@code cancelled} stops with null. */
	static double[] locate(HabitatTargets.World world, Target target, double ox, double oz, BooleanSupplier cancelled) {
		Predicate<double[]> test = p -> matches(world, target, p);
		LandscapeModel model = world.model();
		if (target.kind == Kind.SITE) {
			return TatraSites.find(model, target.site, ox, oz, tatraRadius(model), presentDay(world),
					world.classifier() == null ? null : world::code, cancelled);
		}
		if (target.kind == Kind.ANTHILL) {
			// Step FA8, without the generator (the tests of the plan): the stand map of the uniform stand profiles and the
			// default share of managed stands (D9), close to the world's (whose profiles come from the forest blend).
			if (world.classifier() == null) {
				throw new IllegalArgumentException("The target " + target.id() + " needs the habitat classifier");
			}
			return AnthillPlan.nearest(model.seed(), anthillSite(world), model.scale().local(), ox, oz, ANTHILL_RADIUS, cancelled);
		}
		if (target.kind == Kind.TATRA) {
			return searchTatra(model, test, ox, oz, target.fine ? TATRA_FINE_STEP : TATRA_STEP, cancelled);
		}
		return target.coastal ? searchCoastal(model, test, ox, oz, cancelled)
				: search(phases(model, target.fine), test, ox, oz, cancelled);
	}

	/** Step TT6: whether the world is in the present-day mode (a world without a classifier counts as in it: the huts exist). */
	private static boolean presentDay(HabitatTargets.World world) {
		return world.classifier() == null || world.classifier().mode() == HabitatClassifier.Mode.PRESENT_DAY;
	}

	/** Step TT1: lattice spacing of the search around a Tatra massif (m), for the cirques and U-shaped valleys. */
	static final double TATRA_STEP = 60;
	static final double TATRA_FINE_STEP = 24;
	/** Step TT1: {@code elevation} searches the Tatra massifs first from this lower bound (above the Beskids, m). */
	static final int TATRA_ELEVATION = 1_800;

	/**
	 * Step TT1: largest distance of a Tatra massif searched by the Tatra targets (m): the radius of the wide search, 300 km
	 * at gameplay scale and (step TT5) 2000 km at realistic scale, where the deep mountain belt is rare and the nearest
	 * massifs of the test seeds lie 370–1260 km from the origin.
	 */
	public static double tatraRadius(LandscapeModel model) {
		double[][] p = phases(model, false);
		return p[p.length - 1][1];
	}

	/**
	 * Step TT5: how many times the Tatra forms of the model are larger than those of the gameplay scale (1 there, 3.33 in
	 * the realistic scale): the factor of the search lattice around a massif.
	 */
	public static double tatraFormScale(LandscapeModel model) {
		return Math.max(1.0, model.scale().mountainSpacing() / LandscapeScale.GAMEPLAY.mountainSpacing());
	}

	/**
	 * Step TT1: the Tatra massifs within {@link #tatraRadius} in the order of the distance of their centers from the
	 * player, each searched in rings around its center (the middle of the main ridge) up to its reach; the first hit
	 * (the one nearest that center in the nearest massif with one) or null. A massif is rare (one per cell of about
	 * 64 km in the gameplay scale), so a lattice around the player would need a fine spacing over hundreds of kilometers.
	 */
	static double[] searchTatra(LandscapeModel model, Predicate<double[]> test, double ox, double oz, double step,
			BooleanSupplier cancelled) {
		double r = tatraRadius(model);
		// Step TT5: the lattice grows with the forms (the realistic massif is 3.33 times larger than the gameplay one), so a
		// search around a realistic massif takes as many points as around a gameplay one.
		step *= tatraFormScale(model);
		List<LandscapeModel.Tatra> massifs = new java.util.ArrayList<>(model.tatras(ox - r, oz - r, ox + r, oz + r));
		massifs.removeIf(t -> Math.hypot(t.x() - ox, t.z() - oz) > r);
		massifs.sort(java.util.Comparator.comparingDouble(t -> Math.hypot(t.x() - ox, t.z() - oz)));
		for (LandscapeModel.Tatra t : massifs) {
			if (cancelled.getAsBoolean()) {
				return null;
			}
			double[] hit = search(new double[][] {{step, t.reach()}}, test, t.x(), t.z(), cancelled);
			if (hit != null) {
				return hit;
			}
		}
		return null;
	}

	/**
	 * Whether the place {@code p} = {x, z} is the target: its test on the sample, the terrain description or (step S9)
	 * the habitat, and for a {@link Target#CLIFF} also a seaward wall ({@link #hasSeawardWall}).
	 */
	public static boolean matches(HabitatTargets.World world, Target target, double[] p) {
		LandscapeModel model = world.model();
		if (target.habitat != null) {
			return target.habitat.test(world.code(p[0], p[1]));
		}
		if (target.kind == Kind.ANTHILL) {
			// Step FA8: p is the center of a sited mound (the site of a search without the generator).
			return world.classifier() != null && AnthillPlan.sitedAt(model.seed(), anthillSite(world), model.scale().local(), p[0], p[1]);
		}
		if (target.site != null) {
			// Step TT6: p is the anchor of a detail of the kind.
			int x = (int) Math.round(p[0]);
			int z = (int) Math.round(p[1]);
			return TatraSites.inChunk(model, x >> 4, z >> 4, presentDay(world), world.classifier() == null ? null : world::code).stream()
					.anyMatch(s -> s.kind() == target.site && s.x() == x && s.z() == z);
		}
		boolean found = target.test.test(target.forms ? model.describe(p[0], p[1])
				: new LandscapeModel.Description(model.sample(p[0], p[1]), EnumSet.noneOf(Landform.class)));
		return found && (target != Target.CLIFF || hasSeawardWall(model, p[0], p[1]));
	}

	/** Step FA8: the radius of {@code find anthill}, blocks. */
	static final double ANTHILL_RADIUS = 2_000;
	/** Step FA8: the default share of managed stands (D9) of the stand map of a search without the generator. */
	static final double DEFAULT_MANAGED_SHARE = 0.85;

	/**
	 * Step FA8: the site of the anthill plan of a world without the generator (the tests of the plan): its habitat codes and
	 * the stand map of the uniform stand profiles with the default share of managed stands (D9), close to the world's
	 * (whose profiles come from the forest blend).
	 */
	static AnthillPlan.Site anthillSite(HabitatTargets.World world) {
		LandscapeModel model = world.model();
		return anthillSite((x, z) -> world.code(x, z),
				new pl.polishforests.worldgen.tree.ForestStandMap(model.seed(), model.scale().local(), DEFAULT_MANAGED_SHARE));
	}

	/** Step FA8: the site of the anthill plan from a habitat code function and the stand map (null: no gaps). */
	static AnthillPlan.Site anthillSite(java.util.function.IntBinaryOperator code, pl.polishforests.worldgen.tree.@Nullable StandMap stands) {
		return new AnthillPlan.Site() {
			@Override
			public int code(int x, int z) {
				return code.applyAsInt(x, z);
			}

			@Override
			public double gapDepth(int x, int z) {
				return stands == null ? 0 : stands.gapDepth(x, z);
			}

			@Override
			public boolean lightStand(int x, int z) {
				return stands != null && stands.ageClass(x, z) != pl.polishforests.worldgen.tree.AgeClass.POLE_STAGE;
			}
		};
	}

	/** Step K8b2: least height of a cliff found by {@code find cliff} (m). */

	static final double CLIFF_MIN_HEIGHT = 12;
	/** Step K8b2: the ground {@value #CLIFF_RUN} m seaward of a cliff lies at least {@value #CLIFF_MIN_DROP} m lower. */
	static final double CLIFF_RUN = 4;
	static final double CLIFF_MIN_DROP = 6;

	/**
	 * Step K8b2: a steep seaward wall at (x, z): the valley-free terrain {@link #CLIFF_RUN} m towards the sea (along the
	 * gradient of the coast distance) lies at least {@link #CLIFF_MIN_DROP} m lower (the cliff wall of the model is
	 * 2.5 : 1; a foredune rises at most about 1 m per meter).
	 */
	static boolean hasSeawardWall(LandscapeModel model, double x, double z) {
		double gx = model.coastDistance(x + 2, z) - model.coastDistance(x - 2, z);
		double gz = model.coastDistance(x, z + 2) - model.coastDistance(x, z - 2);
		double len = Math.hypot(gx, gz);
		if (!(len > 1e-9)) {
			return false;
		}
		double sx = x - CLIFF_RUN * gx / len;
		double sz = z - CLIFF_RUN * gz / len;
		return model.landElevation(x, z) - model.landElevation(sx, sz) >= CLIFF_MIN_DROP;
	}

	/** Coastline search range in meters. */
	static double coastalRadius(LandscapeModel model) {
		return model.scale() == LandscapeScale.REALISTIC ? 2_000_000 : 300_000;
	}

	/**
	 * Stretches of the coast searched densely before giving up (step K8b2: 12 → 24, so that {@code find cliff} reaches
	 * a full cliff of the realistic scale; targets found within 12 stretches are found at the same place).
	 */
	static final int COASTAL_TRIES = 24;

	/**
	 * Coastal objects: first successive stretches of the coastline farther and farther from the player
	 * (coarsely, by the analytic distance from the shore), then a dense search around each of them.
	 */
	static double[] searchCoastal(LandscapeModel model, Predicate<double[]> test, double ox, double oz) {
		return searchCoastal(model, test, ox, oz, () -> false);
	}

	/**
	 * As {@link #searchCoastal(LandscapeModel, Predicate, double, double)}; {@code cancelled} is checked before each
	 * stretch and between the batches of its dense search (S9 review round 1), true stops the search with null (the first
	 * hit is returned at once, so a cancelled search has none).
	 */
	static double[] searchCoastal(LandscapeModel model, Predicate<double[]> test, double ox, double oz,
			BooleanSupplier cancelled) {
		boolean realistic = model.scale() == LandscapeScale.REALISTIC;
		double coarse = realistic ? 1_500 : 150;
		double band = realistic ? 2_500 : 250;
		double[][] local = realistic ? new double[][] {{24, 1_500}, {60, 6_000}} : new double[][] {{6, 200}, {20, 1_000}};
		double max = coastalRadius(model);
		double[] p = new double[2];
		int tries = 0;
		for (double r = 0; r <= max && tries < COASTAL_TRIES; r += coarse) {
			int n = Math.max(8, (int) Math.ceil(2 * Math.PI * r / coarse));
			for (int k = 0; k < n && tries < COASTAL_TRIES; k++) {
				double a = r * 0.618 + k * (2 * Math.PI / n);
				p[0] = ox + r * Math.cos(a);
				p[1] = oz + r * Math.sin(a);
				if (Math.abs(model.coastDistance(p[0], p[1])) < band) {
					if (cancelled.getAsBoolean()) {
						return null;
					}
					tries++;
					double[] found = search(local, test, p[0], p[1], cancelled);
					if (found != null) {
						return found;
					}
					// Next attempt farther out: this stretch of the coast has already been checked.
					r += local[local.length - 1][1];
					break;
				}
			}
		}
		return null;
	}

	private static int findElevation(CommandContext<CommandSourceStack> ctx) {
		CommandSourceStack source = ctx.getSource();
		LandscapeModel model = requireModel(source);
		if (model == null) {
			return 0;
		}
		int from = IntegerArgumentType.getInteger(ctx, "from");
		int to = IntegerArgumentType.getInteger(ctx, "to");
		int lo = Math.min(from, to);
		int hi = Math.max(from, to);
		Component name = Component.translatable("polishforests.command.elevation_range", lo, hi);
		source.sendSuccess(() -> Component.translatable("polishforests.command.searching", name), false);
		double[][] phases = phases(model, false);
		Vec3 origin = source.getPosition();
		Predicate<double[]> test = p -> {
			ColumnSample s = model.sample(p[0], p[1]);
			return !s.hasWater() && s.surface() >= lo && s.surface() <= hi;
		};
		// Step TT1: heights above the Beskids are searched in the Tatra massifs first (their crests are a few hundred
		// meters wide, which the wide lattice of 500 m misses), then on the wide lattice.
		boolean tatra = model.hasTatra() && lo >= TATRA_ELEVATION;
		runSearch(source, origin, cancelled -> {
			double[] hit = tatra ? searchTatra(model, test, origin.x, origin.z, TATRA_FINE_STEP, cancelled) : null;
			return hit != null ? hit : search(phases, test, origin.x, origin.z, cancelled);
		}, phases[phases.length - 1][1], name);
		return 1;
	}

	/** Search phases {spacing, radius} in meters, matched to the world scale. */
	private static double[][] phases(LandscapeModel model, boolean fine) {
		boolean gameplay = model.scale() != LandscapeScale.REALISTIC;
		if (gameplay) {
			return fine ? new double[][] {{24, 3_000}, {80, 20_000}, {300, 100_000}}
					: new double[][] {{100, 20_000}, {500, 300_000}};
		}
		return fine ? new double[][] {{48, 5_000}, {160, 40_000}, {600, 300_000}}
				: new double[][] {{400, 60_000}, {2_000, 2_000_000}};
	}

	/**
	 * Step S9: longest search of {@code find}, {@code find biome}, {@code find zone} and {@code elevation} before it
	 * gives up (ms).
	 */
	static final long SEARCH_LIMIT_MS = 60_000;

	/** Number of the threads of {@link #SEARCH_POOL}, for their names. */
	private static final java.util.concurrent.atomic.AtomicInteger SEARCH_THREADS = new java.util.concurrent.atomic.AtomicInteger();

	/**
	 * S9 review round 1: the searches run in their own pool, not in {@code Util.backgroundExecutor()} ("Worker-Main"), which
	 * also generates, loads and saves chunks: the parallel streams of a search fork into the pool of the thread that runs
	 * them, so a search of 20–60 s there took most of the worldgen workers for its whole run. The pool leaves two
	 * processors to the server and the worldgen, and its threads run below the normal priority (honored on Windows;
	 * Linux ignores it without extra JVM flags). Concurrent searches share the pool. Idle threads end after a minute.
	 */
	static final ForkJoinPool SEARCH_POOL = new ForkJoinPool(
			Math.max(1, Runtime.getRuntime().availableProcessors() - 2), pool -> {
				ForkJoinWorkerThread t = ForkJoinPool.defaultForkJoinWorkerThreadFactory.newThread(pool);
				t.setName("PolishForests-Search-" + SEARCH_THREADS.incrementAndGet());
				t.setDaemon(true);
				t.setPriority(Thread.NORM_PRIORITY - 2);
				return t;
			}, (t, e) -> PolishForests.LOG.error("Uncaught exception in {}", t.getName(), e), false);

	/**
	 * The cancellation check of one search: true after {@link #SEARCH_LIMIT_MS} or when the server stops. It remembers
	 * whether it ever returned true (S9 review round 1), so "gave up after 60 s" is reported only for a search that was
	 * really cut short, not for one that searched its whole radius slowly, and a hit of a cut-short lattice search is
	 * reported as possibly not the nearest.
	 */
	static final class Deadline implements BooleanSupplier {
		private final long deadline;
		private final BooleanSupplier stopped;
		private volatile boolean fired;

		Deadline(long limitMs, BooleanSupplier stopped) {
			this.deadline = System.nanoTime() + limitMs * 1_000_000L;
			this.stopped = stopped;
		}

		@Override
		public boolean getAsBoolean() {
			if (!fired && (System.nanoTime() > deadline || stopped.getAsBoolean())) {
				fired = true;
			}
			return fired;
		}

		/** Whether the search was cancelled. */
		boolean fired() {
			return fired;
		}
	}

	/**
	 * Runs the search off the server thread (in {@link #SEARCH_POOL}) and reports the result on it. Step S9: the search
	 * gets a cancellation check ({@link Deadline}); every search plan checks it (the lattice and massif plans between
	 * rings, the ring and coastline searches between batches and stretches), so no search runs much longer than
	 * {@link #SEARCH_LIMIT_MS}; a search that fails with an exception reports an error instead of staying silent.
	 */
	private static void runSearch(CommandSourceStack source, Vec3 origin, Function<BooleanSupplier, double[]> search,
			double radius, Component name) {
		ServerLevel level = source.getLevel();
		Deadline cancelled = new Deadline(SEARCH_LIMIT_MS, () -> !source.getServer().isRunning());
		String seconds = String.valueOf(SEARCH_LIMIT_MS / 1000);
		CompletableFuture.supplyAsync(() -> search.apply(cancelled), SEARCH_POOL)
				.whenComplete((found, error) -> source.getServer().execute(() -> {
					if (error != null) {
						PolishForests.LOG.error("Search for {} failed", name.getString(), error);
						source.sendFailure(Component.translatable("polishforests.command.search_failed", name));
					} else if (found == null && cancelled.fired()) {
						source.sendFailure(Component.translatable("polishforests.command.search_timeout", name, seconds));
					} else if (found == null) {
						double km = radius / 1000.0;
						source.sendFailure(Component.translatable("polishforests.command.not_found", name,
								String.format(Locale.ROOT, "%.0f", km)));
					} else if (cancelled.fired()) {
						report(source, level, origin, found, "polishforests.command.found_unconfirmed", name, seconds);
					} else {
						report(source, level, origin, found, "polishforests.command.found", name);
					}
				}));
	}

	/** FA8 review round 1: the nearest mounds of the plan {@code find anthill} checks against the loaded chunks. */
	static final int ANTHILL_CHECKED = 16;

	/**
	 * FA8 review round 1: {@code find anthill}. The plan's nearest mounds ({@link AnthillPlan#nearest}, off the server
	 * thread), then on the server thread, nearest first: a mound whose home chunk is loaded is reported where it stands
	 * ({@link AnthillFeature#standing}: the feature may write it at a later try, a few blocks from the plan's), or skipped
	 * when the feature did not write it (wood, ground); a mound whose home chunk is not loaded is reported at the plan's
	 * position with {@code found_planned} (it may stand a few blocks away in that chunk, or not at all).
	 */
	private static void runAnthillSearch(CommandSourceStack source, Vec3 origin, long seed, AnthillPlan.Site site, double k,
			Component name) {
		ServerLevel level = source.getLevel();
		Deadline cancelled = new Deadline(SEARCH_LIMIT_MS, () -> !source.getServer().isRunning());
		String seconds = String.valueOf(SEARCH_LIMIT_MS / 1000);
		CompletableFuture.supplyAsync(() -> AnthillPlan.nearest(seed, site, k, origin.x, origin.z, ANTHILL_RADIUS, ANTHILL_CHECKED,
				cancelled), SEARCH_POOL).whenComplete((found, error) -> source.getServer().execute(() -> {
					if (error != null) {
						PolishForests.LOG.error("Search for {} failed", name.getString(), error);
						source.sendFailure(Component.translatable("polishforests.command.search_failed", name));
						return;
					}
					if (found == null) {
						source.sendFailure(Component.translatable("polishforests.command.search_timeout", name, seconds));
						return;
					}
					for (AnthillPlan.Anthill a : found) {
						net.minecraft.world.level.chunk.LevelChunk chunk = level.getChunkSource().getChunkNow(a.chunkX(), a.chunkZ());
						if (chunk == null) {
							report(source, level, origin, new double[] {a.centerX(), a.centerZ()}, "polishforests.command.found_planned", name);
							return;
						}
						int[] m = AnthillFeature.standing(chunk);
						if (m != null) {
							report(source, level, origin, new double[] {m[0] + 0.5, m[2] + 0.5, m[1]}, "polishforests.command.found", name);
							return;
						}
					}
					source.sendFailure(Component.translatable("polishforests.command.not_found", name,
							String.format(Locale.ROOT, "%.0f", ANTHILL_RADIUS / 1000.0)));
				}));
	}

	/** Points of the ring search tested together (step S9: in parallel; the first hit in ring order wins). */
	static final int SEARCH_BATCH = 4_096;

	/**
	 * Search in rings around the player; returns {x, z} or null. Step S9: the points are tested in parallel batches of
	 * {@value #SEARCH_BATCH} (the model and the classifier are thread-safe) and the first hit in ring order wins, so the
	 * result is the same as a sequential search; the test must not keep the point array it gets.
	 */
	static double[] search(double[][] phases, Predicate<double[]> test, double ox, double oz) {
		return search(phases, test, ox, oz, () -> false);
	}

	/**
	 * As {@link #search(double[][], Predicate, double, double)}; {@code cancelled} is checked before each batch (S9 review
	 * round 1), true stops the search with null (a hit is returned at once, so a cancelled search has none).
	 */
	static double[] search(double[][] phases, Predicate<double[]> test, double ox, double oz, BooleanSupplier cancelled) {
		double r = 0;
		double[] xs = new double[SEARCH_BATCH];
		double[] zs = new double[SEARCH_BATCH];
		int count = 0;
		for (double[] phase : phases) {
			double spacing = phase[0];
			double max = phase[1];
			for (; r <= max; r += spacing) {
				int n = Math.max(8, (int) Math.ceil(2 * Math.PI * r / spacing));
				double offset = r * 0.618;
				for (int k = 0; k < n; k++) {
					double a = offset + k * (2 * Math.PI / n);
					xs[count] = ox + r * Math.cos(a);
					zs[count] = oz + r * Math.sin(a);
					if (++count == SEARCH_BATCH) {
						if (cancelled.getAsBoolean()) {
							return null;
						}
						double[] hit = firstHit(test, xs, zs, count);
						if (hit != null) {
							return hit;
						}
						count = 0;
					}
				}
			}
		}
		return count > 0 ? firstHit(test, xs, zs, count) : null;
	}

	/** The first of the {@code n} points (in order) that passes the test, tested in parallel; or null. */
	private static double[] firstHit(Predicate<double[]> test, double[] xs, double[] zs, int n) {
		int first = java.util.stream.IntStream.range(0, n).parallel()
				.filter(i -> test.test(new double[] {xs[i], zs[i]})).findFirst().orElse(-1);
		return first < 0 ? null : new double[] {xs[first], zs[first]};
	}

	// ------------------------------------------------------------------ highest point

	private static int highest(CommandContext<CommandSourceStack> ctx, int radiusKm) {
		CommandSourceStack source = ctx.getSource();
		LandscapeModel model = requireModel(source);
		if (model == null) {
			return 0;
		}
		double radius = radiusKm > 0 ? radiusKm * 1000.0 : model.scale() == LandscapeScale.REALISTIC ? 20_000 : 3_000;
		Vec3 origin = source.getPosition();
		ServerLevel level = source.getLevel();
		Component name = Component.translatable("polishforests.command.highest_name",
				String.format(Locale.ROOT, "%.0f", radius / 1000.0));
		source.sendSuccess(() -> Component.translatable("polishforests.command.searching", name), false);
		CompletableFuture.supplyAsync(() -> highestPoint(model, origin.x, origin.z, radius), SEARCH_POOL)
				.thenAccept(found -> source.getServer().execute(() -> {
					Component title = Component.translatable("polishforests.command.highest_found",
							String.format(Locale.ROOT, "%.0f", found[2]));
					report(source, level, origin, found, "polishforests.command.found", title);
				}));
		return 1;
	}

	/** A grid of about 200 × 200 points, then hill climbing to the local maximum. Returns {x, z, elevation}. */
	static double[] highestPoint(LandscapeModel model, double ox, double oz, double radius) {
		double step = radius / 100.0;
		double bx = ox;
		double bz = oz;
		double bh = model.landElevation(ox, oz);
		for (double dx = -radius; dx <= radius; dx += step) {
			for (double dz = -radius; dz <= radius; dz += step) {
				if (dx * dx + dz * dz > radius * radius) {
					continue;
				}
				double h = model.landElevation(ox + dx, oz + dz);
				if (h > bh) {
					bh = h;
					bx = ox + dx;
					bz = oz + dz;
				}
			}
		}
		for (double s = step / 2; s >= 1; s /= 2) {
			boolean moved = true;
			while (moved) {
				moved = false;
				for (int k = 0; k < 8; k++) {
					double a = k * Math.PI / 4;
					double x = bx + s * Math.cos(a);
					double z = bz + s * Math.sin(a);
					double h = model.landElevation(x, z);
					if (h > bh) {
						bh = h;
						bx = x;
						bz = z;
						moved = true;
					}
				}
			}
		}
		return new double[] {bx, bz, bh};
	}

	// ------------------------------------------------------------------ result

	/** Sends the found message {@code key} with the name, the distance, the clickable coordinates and {@code extra}. */
	private static void report(CommandSourceStack source, ServerLevel level, Vec3 origin, double[] found, String key,
			Component name, Object... extra) {
		int x = (int) Math.floor(found[0]);
		int z = (int) Math.floor(found[1]);
		// FA8 review round 1: a third value is the height of a place found in the world (a standing anthill).
		int y = found.length > 2 ? (int) found[2] : level.getChunkSource().getGenerator().getBaseHeight(x, z,
				Heightmap.Types.WORLD_SURFACE_WG, level, level.getChunkSource().randomState());
		int distance = (int) Math.round(Math.hypot(found[0] - origin.x, found[1] - origin.z));
		Component coords = ComponentUtils.wrapInSquareBrackets(Component.translatable("chat.coordinates", x, y, z))
				.withStyle(s -> s.withColor(ChatFormatting.GREEN)
						.withClickEvent(new ClickEvent.SuggestCommand("/tp @s " + x + " " + y + " " + z))
						.withHoverEvent(new HoverEvent.ShowText(Component.translatable("chat.coordinates.tooltip"))));
		Object[] args = new Object[3 + extra.length];
		args[0] = name;
		args[1] = String.valueOf(distance);
		args[2] = coords;
		System.arraycopy(extra, 0, args, 3, extra.length);
		source.sendSuccess(() -> Component.translatable(key, args), false);
	}
}
