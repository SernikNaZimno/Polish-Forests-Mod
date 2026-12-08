package pl.polishforests.block;

import java.util.ArrayList;
import java.util.Comparator;
import java.util.List;
import java.util.Map;
import java.util.stream.Collectors;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.Identifier;
import net.minecraft.world.item.BlockItem;
import net.minecraft.world.item.Item;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.block.state.properties.Property;
import net.minecraft.world.level.gamerules.GameRule;
import pl.polishforests.PolishForests;
import pl.polishforests.entity.ModEntities;
import pl.polishforests.worldgen.chunk.ModBiomeKeys;
import pl.polishforests.worldgen.chunk.PolandScale;

/**
 * The part of the registries that goes into the saved worlds (rule ZW-4, decision PW-11 of docs/04-pionowy-wycinek.md):
 * every block of the mod with its properties, their values in order and the default state, every item with the
 * block it places, and (from step V8) every entity type with the names of the fields it adds to the saved entity data
 * (the size and category of a type are not saved, so they are not listed: a hitbox change does not break saves).
 * {@code RegistrySnapshotTest} compares these lines with {@code src/test/resources/registry_snapshot.txt}
 * (regenerated on purpose with {@code -PwriteRegistrySnapshot}, like the golden terrain), and the trunk samples game
 * test compares the registry of the running game with the same file. After checkpoint CP-B the file is frozen: new
 * blocks, items and property values only at the end of their lists, new properties with a default matching old saves.
 *
 * <p>Step HG2 (R-12, decision V1-d2 of docs/06-wersja-1-0.md: the freeze holds for the whole 1.x line) adds, after the
 * entity types, the other names the saves hold: the biomes of the mod (the palettes of the saved chunks), the dimension
 * types of the "Poland" world and the world presets (level.dat and {@code level-type} of a server), the game rules
 * {@code polishforests:*} with their type and default (level.dat) and the persistent chunk attachments of the mod.
 * Biomes, dimension types and presets are data pack entries, which no built-in registry holds: their ids come from the
 * code that names them ({@link ModBiomeKeys}, {@link PolandScale}, {@link #WORLD_PRESETS}), and
 * {@code RegistrySnapshotTest} checks that the data files of the mod are exactly those. The attachments are listed by id
 * ({@link #ATTACHMENTS}: creating a Fabric attachment type needs the game's mixins, which unit tests do not have), and the
 * test checks that they are the persistent attachments the sources create.
 */
public final class RegistrySnapshot {
	// The header text of before step V8 (step FA1: the merge of V8 only appends lines to the frozen snapshot; the entity
	// lines explain themselves).
	public static final String HEADER = "# Blocks, properties, values and items of polishforests that go into saved worlds (PW-11). "
			+ "Regenerate on purpose: ./gradlew test --tests '*RegistrySnapshotTest*' -PwriteRegistrySnapshot";

	/** The world presets of the mod ({@code data/polishforests/worldgen/world_preset}). */
	public static final List<Identifier> WORLD_PRESETS = List.of(PolishForests.id("default_polish_forests"), PolishForests.id("poland"),
			PolishForests.id("poland_gameplay"));

	private RegistrySnapshot() {
	}

	/**
	 * The persistent chunk attachments of the mod, whose ids are saved with the chunks: {@code ModFeatures.CHUNK_HABITATS},
	 * {@code BerrySeason.STAMP} and {@code ColumnClimates.TYPE}.
	 */
	public static final List<Identifier> ATTACHMENTS = List.of(PolishForests.id("chunk_habitats"), PolishForests.id("berry_season"),
			PolishForests.id("column_climate"));

	/** The snapshot lines of the registries as they are now, sorted by id; the first line is {@link #HEADER}. */
	public static List<String> lines() {
		List<String> out = new ArrayList<>();
		out.add(HEADER);
		List<Map.Entry<Identifier, Block>> blocks = BuiltInRegistries.BLOCK.entrySet().stream()
				.filter(e -> e.getKey().identifier().getNamespace().equals(PolishForests.MOD_ID))
				.map(e -> Map.entry(e.getKey().identifier(), e.getValue()))
				.sorted(Comparator.comparing(e -> e.getKey().toString())).toList();
		for (Map.Entry<Identifier, Block> e : blocks) {
			Block block = e.getValue();
			List<BlockState> states = block.getStateDefinition().getPossibleStates();
			out.add("block " + e.getKey() + " states=" + states.size() + " default=" + describe(block.defaultBlockState()));
			for (Property<?> p : block.getStateDefinition().getProperties().stream()
					.sorted(Comparator.comparing(Property::getName)).toList()) {
				out.add("  property " + p.getName() + ": " + values(p));
			}
		}
		BuiltInRegistries.ITEM.entrySet().stream()
				.filter(e -> e.getKey().identifier().getNamespace().equals(PolishForests.MOD_ID))
				.sorted(Comparator.comparing(e -> e.getKey().identifier().toString()))
				.forEach(e -> {
					Item item = e.getValue();
					String placed = item instanceof BlockItem bi ? " block=" + BuiltInRegistries.BLOCK.getKey(bi.getBlock()) : "";
					out.add("item " + e.getKey().identifier() + placed);
				});
		BuiltInRegistries.ENTITY_TYPE.entrySet().stream()
				.filter(e -> e.getKey().identifier().getNamespace().equals(PolishForests.MOD_ID))
				.sorted(Comparator.comparing(e -> e.getKey().identifier().toString()))
				.forEach(e -> out.add("entity " + e.getKey().identifier() + " saved="
						+ String.join(",", ModEntities.savedFields(e.getValue()))));
		// Step HG2 (R-12): appended after the entity types, so the frozen lines above stay as they were.
		ModBiomeKeys.all().stream().map(k -> k.identifier().toString()).sorted().forEach(id -> out.add("biome " + id));
		java.util.Arrays.stream(PolandScale.values()).map(s -> s.dimensionType().identifier().toString()).sorted()
				.forEach(id -> out.add("dimension_type " + id));
		WORLD_PRESETS.stream().map(Identifier::toString).sorted().forEach(id -> out.add("world_preset " + id));
		BuiltInRegistries.GAME_RULE.entrySet().stream()
				.filter(e -> e.getKey().identifier().getNamespace().equals(PolishForests.MOD_ID))
				.sorted(Comparator.comparing(e -> e.getKey().identifier().toString()))
				.forEach(e -> out.add("gamerule " + e.getKey().identifier() + " " + gameRule(e.getValue())));
		ATTACHMENTS.stream().map(Identifier::toString).sorted().forEach(id -> out.add("attachment " + id));
		return out;
	}

	/** The type and default value of a game rule (what level.dat keeps of it; the category is not saved). */
	private static <T> String gameRule(GameRule<T> rule) {
		return "type=" + rule.gameRuleType().getSerializedName() + " default=" + rule.serialize(rule.defaultValue());
	}

	/** Number of block states of the mod (step V2: 84 per trunk block). */
	public static int stateCount() {
		return BuiltInRegistries.BLOCK.entrySet().stream()
				.filter(e -> e.getKey().identifier().getNamespace().equals(PolishForests.MOD_ID))
				.mapToInt(e -> e.getValue().getStateDefinition().getPossibleStates().size()).sum();
	}

	private static <T extends Comparable<T>> String values(Property<T> p) {
		return p.getPossibleValues().stream().map(p::getName).collect(Collectors.joining(" "));
	}

	private static String describe(BlockState state) {
		return state.getBlock().getStateDefinition().getProperties().stream()
				.sorted(Comparator.comparing(Property::getName))
				.map(p -> p.getName() + "=" + name(state, p)).collect(Collectors.joining(","));
	}

	private static <T extends Comparable<T>> String name(BlockState state, Property<T> p) {
		return p.getName(state.getValue(p));
	}
}
