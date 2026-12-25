package pl.polishforests.gametest;

import com.google.gson.JsonArray;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.HashSet;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Set;
import java.util.TreeMap;
import java.util.TreeSet;
import java.util.function.IntFunction;
import net.minecraft.commands.arguments.blocks.BlockStateParser;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.nbt.ListTag;
import net.minecraft.nbt.Tag;
import net.minecraft.resources.Identifier;
import pl.polishforests.PolishForests;

/**
 * The comparison of R-13: the manifest the older version wrote of its world ({@link OldWorldManifest}) against what the same
 * world holds after another version opened it. Every block, biome cell, block entity, item stack, chunk attachment, entity,
 * player field and setting of the manifest must be there unchanged; whatever is missing or different is a loss and fails the
 * test. Things only the opened world has (a new block property with its default value, a new field, a new game rule) are
 * reported.
 *
 * <p>Two kinds of change are no loss, and both stay in the report:
 * <ol>
 * <li>a changed value that the older version changes in its own world as well. The baseline is the same world opened by the
 * older version itself with this same test; a change counts as its own only when the baseline has the very same one, at the
 * same place, in the same field, from the same to the same value (for example the bilberries of the board, which both
 * versions bring to the season of the world when it is loaded). Something that is gone, another block, biome or animal and
 * any change of an item stack are losses even then ({@link #mayChange}). Without a baseline every change is a loss;</li>
 * <li>the few named fields that go on by themselves ({@link #CLOCKS}, {@link #DROPPED}, {@link #COUNTER}, {@link #DRAWN},
 * {@link #MOVING}), each only in its own part and only as far as described there.</li>
 * </ol>
 *
 * <p>Some lists of a save have no order: the game writes them from maps and sets that hash by object identity, so they come
 * out in another order in every run of Java ({@link #BY_ID}, {@link #SETS}). They are compared by id, not by position.
 */
final class OldWorldDiff {
	/** Lists of things with an {@code id}, one of each: the attributes of an entity and the modifiers of an attribute. */
	private static final Set<String> BY_ID = Set.of("attributes", "modifiers");
	/** Lists of plain names, one of each: the known and the highlighted recipes of a player. */
	private static final Set<String> SETS = Set.of("recipes", "toBeDisplayed");

	/** Numbers in game time that only grow while a world runs (part and field): a smaller or a missing one is a loss. */
	private static final Set<String> CLOCKS = Set.of("settings game_time",
			// When a vault of the trial chambers looks for players again.
			"block entities server_data.state_updating_resumes_at");
	/**
	 * An item that lies on the ground: its {@code Age} counts the ticks since it fell, and the game removes it at 6,000. A
	 * negative one stands for an item that never vanishes. The {@code Age} of an animal is no clock (young, or ready to breed).
	 */
	private static final String DROPPED = "minecraft:item ";
	/** Ticks since a warden last warned the player; the game counts them up to 12,000 and begins again. */
	private static final String COUNTER = "player fields warden_spawn_tracker.ticks_since_last_warning";
	/** The seed of the enchanting table; the game draws one when it loads a player who has none yet (0), and only then. */
	private static final String DRAWN = "player fields XpSeed";
	/** How an entity moves at this moment. */
	private static final Set<String> MOVING = Set.of("Motion", "OnGround", "fall_distance");
	/** Where saved data hold an item outside the lists of {@link #items}: item frames, armor and hands, pots, jukeboxes, lecterns. */
	private static final Set<String> STACKS = Set.of("Item", "equipment", "item", "RecordItem", "Book");

	/** Changes of one part kept for the look at the baseline; any beyond them are losses. */
	private static final int KEPT = 20_000;
	private static final int EXAMPLES = 25;
	private static final int WIDTH = 160;

	private OldWorldDiff() {
	}

	/**
	 * One difference. {@code before} is null for something only the opened world has, {@code after} for something it no longer
	 * has.
	 */
	record Change(String place, String field, String before, String after) {
		private String text() {
			String what = place + (place.isEmpty() || field.isEmpty() ? "" : ": ") + field;
			if (before == null) {
				return what + " = " + cut(after);
			}
			return what + (after == null ? " is missing, was " + cut(before) : ": " + cut(before) + " -> " + cut(after));
		}
	}

	/** One kind of thing: how many were compared and what became of them. */
	static final class Part {
		final String name;
		private long compared;
		/** Changes beyond {@link #KEPT}. */
		private long more;
		private final List<Change> changes = new ArrayList<>();
		private final List<Change> additions = new ArrayList<>();
		private final Map<String, Integer> properties = new TreeMap<>();
		private final List<String> lost = new ArrayList<>();
		private final List<String> older = new ArrayList<>();
		private final List<String> running = new ArrayList<>();
		private final List<String> added = new ArrayList<>();

		private Part(String name) {
			this.name = name;
		}

		private void differ(String place, String field, String before, String after) {
			if (changes.size() < KEPT) {
				changes.add(new Change(place, field, before, after));
			} else {
				more++;
			}
		}

		private void add(String place, String field, String value) {
			if (additions.size() < KEPT) {
				additions.add(new Change(place, field, null, value));
			}
		}

		/** Sorts the changes into losses, changes of the older version itself and fields that go on by themselves. */
		private void judge(Part baseline) {
			Set<Change> same = baseline == null ? Set.of() : new HashSet<>(baseline.changes);
			for (Change c : changes) {
				String why = running(name, c);
				if (why != null) {
					running.add(why + ": " + c.text());
				} else if (same.contains(c) && mayChange(name, c)) {
					older.add(c.text());
				} else {
					lost.add(c.text() + (same.contains(c) ? " (the older version does the same)" : ""));
				}
			}
			Set<Change> sameAdditions = baseline == null ? Set.of() : new HashSet<>(baseline.additions);
			for (Change c : additions) {
				added.add(c.text() + (sameAdditions.contains(c) ? " (the older version adds it too)" : ""));
			}
			properties.forEach((text, n) -> added.add("block property with its default value: " + text + " at " + n + " places"));
		}

		/** How many things are missing or different, without the changes of the older version itself. */
		long lost() {
			return lost.size() + more;
		}

		/** How many changes the older version makes in the same way. */
		int older() {
			return older.size();
		}
	}

	/** Whether a change is no loss when the older version makes it too: the thing is still there, only a value of it changed. */
	private static boolean mayChange(String part, Change c) {
		return c.after != null && switch (part) {
			case "item stacks", "biome cells" -> false;
			case "blocks" -> OldWorldManifest.id(c.before).equals(OldWorldManifest.id(c.after));
			case "entities" -> !c.field.equals("type") && !STACKS.contains(c.field.split("[.\\[]", 2)[0]);
			case "block entities", "player fields" -> !STACKS.contains(c.field.split("[.\\[]", 2)[0]);
			default -> true;
		};
	}

	/** Why a changed field is no loss by itself, or null. */
	private static String running(String part, Change c) {
		if (c.after == null) {
			return null;
		}
		String key = part + " " + c.field;
		if (CLOCKS.contains(key)) {
			return number(c.before) <= number(c.after) ? "clock" : null;
		}
		if (key.equals("entities Age") && c.place.startsWith(DROPPED)) {
			return number(c.before) >= 0 && number(c.before) <= number(c.after) ? "clock" : null;
		}
		if (COUNTER.equals(key)) {
			return "counter";
		}
		if (DRAWN.equals(key)) {
			return number(c.before) == 0 ? "drawn by the game at the first load" : null;
		}
		return part.equals("entities") && MOVING.stream().anyMatch(m -> c.field.equals(m) || c.field.startsWith(m + "[")) ? "movement" : null;
	}

	/** The number of a saved value; long and short ones carry a letter that Java does not read (f and d it does). */
	private static double number(String text) {
		try {
			return Double.parseDouble(text.endsWith("L") || text.endsWith("s") ? text.substring(0, text.length() - 1) : text);
		} catch (NumberFormatException e) {
			return Double.NaN;
		}
	}

	record Result(List<Part> parts, boolean withBaseline) {
		/** What must not happen: things of the older version that are missing or different. */
		List<String> failures(String when) {
			List<String> out = new ArrayList<>();
			for (Part p : parts) {
				if (p.lost() > 0) {
					out.add(when + ": " + p.lost() + " of " + p.compared + " " + p.name + " differ, first: "
							+ (p.lost.isEmpty() ? "none of the first " + KEPT + " changes" : p.lost.getFirst()));
				}
			}
			return out;
		}

		Part part(String name) {
			return parts.stream().filter(p -> p.name.equals(name)).findFirst().orElseThrow();
		}

		String text(String indent) {
			StringBuilder out = new StringBuilder();
			for (Part p : parts) {
				out.append(String.format(Locale.ROOT, "%s%-15s compared %8d, different %d", indent, p.name, p.compared, p.lost()));
				out.append(withBaseline ? ", changed in the same way by the older version itself " + p.older.size() : "");
				out.append(p.running.isEmpty() ? "" : ", running on " + p.running.size());
				out.append(p.added.isEmpty() ? "" : ", new " + p.added.size()).append('\n');
				list(out, indent + "    DIFFERENT ", p.lost, p.lost());
				list(out, indent + "    as in the older version: ", p.older, p.older.size());
				list(out, indent + "    ", p.running, p.running.size());
				list(out, indent + "    new: ", p.added, p.added.size());
			}
			return out.toString();
		}

		private static void list(StringBuilder out, String start, List<String> lines, long all) {
			lines.stream().limit(EXAMPLES).forEach(line -> out.append(start).append(line).append('\n'));
			if (all > EXAMPLES) {
				out.append(start).append("… and ").append(all - Math.min(EXAMPLES, lines.size())).append(" more\n");
			}
		}
	}

	/**
	 * Compares the manifest of the older version with what the opened world holds now.
	 *
	 * @param baseline what the same world held after the older version itself opened it, or null
	 */
	static Result compare(JsonObject old, JsonObject now, JsonObject baseline) {
		if (baseline != null && !sameWorld(old, baseline)) {
			throw new IllegalArgumentException("The baseline is of another world than the manifest");
		}
		List<Part> parts = parts(old, now);
		List<Part> older = baseline == null ? null : parts(old, baseline);
		for (int i = 0; i < parts.size(); i++) {
			parts.get(i).judge(older == null ? null : older.get(i));
		}
		return new Result(parts, baseline != null);
	}

	/** The same place and at least one entity in common (their UUIDs are random, so another world made anew has none). */
	private static boolean sameWorld(JsonObject old, JsonObject other) {
		Set<String> entities = entities(old).keySet();
		return old.get("chunk_x").getAsInt() == other.get("chunk_x").getAsInt() && old.get("chunk_z").getAsInt() == other.get("chunk_z").getAsInt()
				&& (entities.isEmpty() || entities(other).keySet().stream().anyMatch(entities::contains));
	}

	private static List<Part> parts(JsonObject old, JsonObject now) {
		Part blocks = new Part("blocks");
		Part biomes = new Part("biome cells");
		Part blockEntities = new Part("block entities");
		Part items = new Part("item stacks");
		Part attachments = new Part("chunk data");
		Part entities = new Part("entities");
		Part player = new Part("player fields");
		Part settings = new Part("settings");
		Map<String, JsonObject> chunksNow = new HashMap<>();
		now.getAsJsonArray("chunks").forEach(c -> chunksNow.put(chunkName(c.getAsJsonObject()), c.getAsJsonObject()));
		for (JsonElement c : old.getAsJsonArray("chunks")) {
			JsonObject before = c.getAsJsonObject();
			String name = chunkName(before);
			JsonObject after = chunksNow.get(name);
			if (after == null) {
				blocks.differ("chunk " + name, "", "saved", null);
				continue;
			}
			sections(before, after, blocks, biomes);
			saved("", before.getAsJsonObject("block_entities"), after.getAsJsonObject("block_entities"), blockEntities);
			saved("chunk " + name + " ", before.getAsJsonObject("attachments"), after.getAsJsonObject("attachments"), attachments);
			for (Map.Entry<String, JsonElement> e : before.getAsJsonObject("block_entities").entrySet()) {
				JsonElement other = after.getAsJsonObject("block_entities").get(e.getKey());
				items(e.getKey(), OldWorldManifest.parse(e.getValue().getAsString()),
						other == null ? new CompoundTag() : OldWorldManifest.parse(other.getAsString()), items);
			}
		}
		Map<String, JsonObject> entitiesNow = entities(now);
		entities(old).forEach((uuid, before) -> {
			String name = before.get("type").getAsString() + " " + uuid;
			JsonObject after = entitiesNow.remove(uuid);
			CompoundTag tag = OldWorldManifest.parse(before.get("data").getAsString());
			entities.compared++;
			if (after == null) {
				entities.differ(name, "", "at " + before.get("pos").getAsString(), null);
				items(name, tag, new CompoundTag(), items);
				return;
			}
			for (String key : List.of("type", "pos")) {
				if (!before.get(key).equals(after.get(key))) {
					entities.differ(name, key, before.get(key).getAsString(), after.get(key).getAsString());
				}
			}
			CompoundTag tagNow = OldWorldManifest.parse(after.get("data").getAsString());
			compound(name, "", tag, tagNow, entities, Set.of("Pos", "UUID"));
			items(name, tag, tagNow, items);
		});
		entitiesNow.values().forEach(e -> entities.add("entity " + e.get("type").getAsString(), "pos", e.get("pos").getAsString()));
		CompoundTag playerBefore = OldWorldManifest.parse(old.get("player").getAsString());
		CompoundTag playerNow = OldWorldManifest.parse(now.get("player").getAsString());
		player.compared += playerBefore.size();
		compound("", "", playerBefore, playerNow, player, Set.of());
		items("player", playerBefore, playerNow, items);
		json("", old.get("settings"), now.get("settings"), settings);
		return List.of(blocks, biomes, blockEntities, items, attachments, entities, player, settings);
	}

	private static Map<String, JsonObject> entities(JsonObject manifest) {
		Map<String, JsonObject> out = new LinkedHashMap<>();
		manifest.getAsJsonArray("entities").forEach(e -> out.put(e.getAsJsonObject().get("uuid").getAsString(), e.getAsJsonObject()));
		return out;
	}

	private static String chunkName(JsonObject chunk) {
		return chunk.get("x").getAsInt() + " " + chunk.get("z").getAsInt();
	}

	// Blocks and biomes

	private static void sections(JsonObject before, JsonObject after, Part blocks, Part biomes) {
		Map<Integer, JsonObject> now = new HashMap<>();
		after.getAsJsonArray("sections").forEach(s -> now.put(s.getAsJsonObject().get("y").getAsInt(), s.getAsJsonObject()));
		int cx = before.get("x").getAsInt() << 4;
		int cz = before.get("z").getAsInt() << 4;
		for (JsonElement e : before.getAsJsonArray("sections")) {
			JsonObject s = e.getAsJsonObject();
			int y = s.get("y").getAsInt();
			JsonObject t = now.get(y);
			if (t == null) {
				blocks.differ("section " + y + " of chunk " + chunkName(before), "", "saved", null);
				continue;
			}
			section(s.getAsJsonObject("blocks"), t.getAsJsonObject("blocks"), 4096, blocks,
					i -> (cx + (i & 15)) + " " + ((y << 4) + (i >> 8)) + " " + (cz + (i >> 4 & 15)), true);
			section(s.getAsJsonObject("biomes"), t.getAsJsonObject("biomes"), 64, biomes,
					i -> (cx + (i & 3) * 4) + " " + ((y << 4) + (i >> 4) * 4) + " " + (cz + (i >> 2 & 3) * 4), false);
		}
	}

	private static void section(JsonObject before, JsonObject after, int size, Part part, IntFunction<String> at, boolean states) {
		part.compared += size;
		if (before.get("hash").equals(after.get("hash"))) {
			return;
		}
		String[] a = OldWorldManifest.expand(before, size);
		String[] b = OldWorldManifest.expand(after, size);
		for (int i = 0; i < size; i++) {
			if (a[i].equals(b[i])) {
				continue;
			}
			String added = states ? newProperties(a[i], b[i]) : null;
			if (added == null) {
				part.differ(at.apply(i), "", a[i], b[i]);
			} else {
				part.properties.merge(added, 1, Integer::sum);
			}
		}
	}

	/** The new properties when the state is the old one with nothing but new properties at their default, otherwise null. */
	private static String newProperties(String before, String after) {
		String id = OldWorldManifest.id(before);
		if (!id.equals(OldWorldManifest.id(after))) {
			return null;
		}
		Map<String, String> added = properties(after);
		for (Map.Entry<String, String> e : properties(before).entrySet()) {
			if (!e.getValue().equals(added.remove(e.getKey()))) {
				return null;
			}
		}
		Map<String, String> defaults = properties(BlockStateParser.serialize(BuiltInRegistries.BLOCK.getValue(Identifier.parse(id)).defaultBlockState()));
		return added.entrySet().stream().allMatch(e -> e.getValue().equals(defaults.get(e.getKey()))) ? id + " " + added : null;
	}

	private static Map<String, String> properties(String state) {
		Map<String, String> out = new TreeMap<>();
		int bracket = state.indexOf('[');
		if (bracket >= 0) {
			for (String p : state.substring(bracket + 1, state.length() - 1).split(",")) {
				out.put(p.substring(0, p.indexOf('=')), p.substring(p.indexOf('=') + 1));
			}
		}
		return out;
	}

	// Saved data

	/** Saved data as text by name: every entry of the older version must be there with the same contents. */
	private static void saved(String where, JsonObject before, JsonObject after, Part part) {
		for (Map.Entry<String, JsonElement> e : before.entrySet()) {
			part.compared++;
			String text = e.getValue().getAsString();
			JsonElement other = after.get(e.getKey());
			if (other == null) {
				part.differ(where + e.getKey(), "", text, null);
			} else if (!other.getAsString().equals(text)) {
				compound(where + e.getKey(), "", wrap(text), wrap(other.getAsString()), part, Set.of());
			}
		}
		for (String key : after.keySet()) {
			if (!before.has(key)) {
				part.add(where + key, "", after.get(key).getAsString());
			}
		}
	}

	/** Attachments may be a single number or a list, which the parser takes only inside a compound. */
	private static CompoundTag wrap(String text) {
		return OldWorldManifest.parse(text.startsWith("{") ? text : "{value:" + text + "}");
	}

	private static void compound(String place, String path, CompoundTag before, CompoundTag after, Part part, Set<String> skipped) {
		for (String key : before.keySet()) {
			if (!skipped.contains(key)) {
				tag(place, path.isEmpty() ? key : path + "." + key, key, before.get(key), after.get(key), part);
			}
		}
		for (String key : after.keySet()) {
			if (!before.contains(key)) {
				part.add(place, path.isEmpty() ? key : path + "." + key, String.valueOf(after.get(key)));
			}
		}
	}

	private static void tag(String place, String path, String key, Tag before, Tag after, Part part) {
		if (after == null) {
			part.differ(place, path, before.toString(), null);
		} else if (before instanceof CompoundTag a && after instanceof CompoundTag b) {
			compound(place, path, a, b, part, Set.of());
		} else if (before instanceof ListTag a && after instanceof ListTag b) {
			list(place, path, key, a, b, part);
		} else if (!before.equals(after)) {
			part.differ(place, path, before.toString(), after.toString());
		}
	}

	private static void list(String place, String path, String key, ListTag before, ListTag after, Part part) {
		Map<String, Tag> a = named(key, before);
		Map<String, Tag> b = named(key, after);
		if (a != null && b != null) {
			a.forEach((id, element) -> tag(place, path + "[" + id + "]", "", element, b.get(id), part));
			b.forEach((id, element) -> {
				if (!a.containsKey(id)) {
					part.add(place, path + "[" + id + "]", element.toString());
				}
			});
		} else if (before.size() == after.size()) {
			for (int i = 0; i < before.size(); i++) {
				tag(place, path + "[" + i + "]", "", before.get(i), after.get(i), part);
			}
		} else {
			List<Tag> left = new ArrayList<>(after);
			for (Tag t : before) {
				if (!left.remove(t)) {
					part.differ(place, path + "[]", t.toString(), null);
				}
			}
			left.forEach(t -> part.add(place, path + "[]", t.toString()));
		}
	}

	/** The elements by their name when the order of the list means nothing, or null when their positions count. */
	private static Map<String, Tag> named(String key, ListTag list) {
		if (!BY_ID.contains(key) && !SETS.contains(key)) {
			return null;
		}
		Map<String, Tag> out = new LinkedHashMap<>();
		for (Tag t : list) {
			String name = SETS.contains(key) ? t.asString().orElse("") : t instanceof CompoundTag c ? c.getStringOr("id", "") : "";
			if (name.isEmpty() || out.put(name, t) != null) {
				return null;
			}
		}
		return out;
	}

	/** Every item stack in the saved data (containers, boats with chests, the player), by place and slot. */
	private static void items(String where, CompoundTag before, CompoundTag after, Part part) {
		for (String list : List.of("Items", "Inventory", "EnderItems")) {
			Map<Integer, Tag> now = new HashMap<>();
			after.getListOrEmpty(list).forEach(t -> now.put(slot(t), t));
			for (Tag t : before.getListOrEmpty(list)) {
				part.compared++;
				Tag other = now.get(slot(t));
				if (!t.equals(other)) {
					part.differ(where + " " + list + " slot " + slot(t), "", t.toString(), other == null ? null : other.toString());
				}
			}
		}
	}

	private static int slot(Tag stack) {
		return stack instanceof CompoundTag c ? c.getByteOr("Slot", (byte) 0) & 255 : 0;
	}

	// Settings

	private static void json(String path, JsonElement before, JsonElement after, Part part) {
		if (before instanceof JsonObject a && after instanceof JsonObject b) {
			a.entrySet().forEach(e -> json(path.isEmpty() ? e.getKey() : path + "." + e.getKey(), e.getValue(), b.get(e.getKey()), part));
			for (String key : b.keySet()) {
				if (!a.has(key)) {
					part.add("", path.isEmpty() ? key : path + "." + key, text(b.get(key)));
				}
			}
			return;
		}
		part.compared++;
		if (after == null || !text(before).equals(text(after))) {
			part.differ("", path, text(before), after == null ? null : text(after));
		}
	}

	private static String text(JsonElement e) {
		return e.isJsonPrimitive() ? e.getAsString() : e.toString();
	}

	private static String cut(String text) {
		return text.length() <= WIDTH ? text : text.substring(0, WIDTH) + "… (" + text.length() + " characters)";
	}

	/** The number of things of the mod a manifest holds, for the report. */
	static String contents(JsonObject manifest) {
		Set<String> states = new HashSet<>();
		Set<String> blocks = new HashSet<>();
		Set<String> biomes = new TreeSet<>();
		Set<String> items = new HashSet<>();
		int sections = 0;
		int stacks = 0;
		int blockEntities = 0;
		String mod = PolishForests.MOD_ID + ":";
		for (JsonElement c : manifest.getAsJsonArray("chunks")) {
			JsonArray list = c.getAsJsonObject().getAsJsonArray("sections");
			sections += list.size();
			for (JsonElement s : list) {
				for (JsonElement p : s.getAsJsonObject().getAsJsonObject("blocks").getAsJsonArray("palette")) {
					if (p.getAsString().startsWith(mod)) {
						states.add(p.getAsString());
						blocks.add(OldWorldManifest.id(p.getAsString()));
					}
				}
				s.getAsJsonObject().getAsJsonObject("biomes").getAsJsonArray("palette").forEach(b -> biomes.add(b.getAsString()));
			}
			for (Map.Entry<String, JsonElement> e : c.getAsJsonObject().getAsJsonObject("block_entities").entrySet()) {
				blockEntities++;
				for (Tag t : OldWorldManifest.parse(e.getValue().getAsString()).getListOrEmpty("Items")) {
					stacks++;
					String id = t instanceof CompoundTag stack ? stack.getStringOr("id", "") : "";
					if (id.startsWith(mod)) {
						items.add(id);
					}
				}
			}
		}
		Set<String> types = new HashSet<>();
		manifest.getAsJsonArray("entities").forEach(e -> types.add(e.getAsJsonObject().get("type").getAsString()));
		return String.format(Locale.ROOT, "%d chunks, %d sections; blocks of the mod: %d kinds in %d states; biomes %s; %d block entities "
				+ "with %d item stacks (%d items of the mod); %d entities of %d types", manifest.getAsJsonArray("chunks").size(), sections,
				blocks.size(), states.size(), biomes, blockEntities, stacks, items.size(), manifest.getAsJsonArray("entities").size(), types.size());
	}
}
