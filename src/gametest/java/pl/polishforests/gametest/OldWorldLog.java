package pl.polishforests.gametest;

import java.util.Map;
import java.util.TreeMap;
import java.util.regex.Matcher;
import java.util.regex.Pattern;
import pl.polishforests.PolishForests;

/**
 * What a game log says about an opened world ({@link OldWorldClientGameTest}, R-13): the errors, and the messages of every
 * level about saved data that got lost.
 *
 * <p>The development environment writes the logger behind the level ({@code [main/ERROR] (polishforests) text}), so an error
 * of the mod is known by it. A finished pack writes only {@code [main/ERROR]: text}; there an error is one of the mod when its
 * text or its stack trace names the mod.
 */
final class OldWorldLog {
	/** An error of the mod or a message about lost data. */
	static final String FAILS = "FAILS ";
	/** An error of the game or of another mod, only listed. */
	static final String OTHER = "other ";

	/** Messages of the game about saved data it could not read or did not know. */
	private static final Pattern LOST = Pattern.compile("Recoverable errors when loading|Unknown registry|unknown registry|Missing registr"
			+ "|Unable to read or access the world gen settings|Falling back to the default settings|Skipping Entity with id"
			+ "|Skipping BlockEntity|Failed to create block entity|Tried to load invalid|Failed to (load|decode|read|parse|get element)"
			+ "|Couldn't (load|parse|read)|Not a valid|No key |Unknown (block|item|biome|entity|key|element)|Exception (loading|generating|ticking)"
			+ "|Error (loading|upgrading|executing task)|Chunk file at .* is|Missing data pack|Invalid (player data|statistic)"
			+ "|Exception stopping the server");
	private static final Pattern HEADER = Pattern.compile("^\\[[0-9:.]+] \\[[^\\]]*/([A-Z]+)]:? (.*)$");
	/** The messages of the mod itself, in a finished pack those of the tests: they quote what they are about. */
	private static final Pattern OWN = Pattern.compile("^(\\(" + PolishForests.MOD_ID + "\\)|\\[old_world]|\\[watchdog])");
	private static final int LONGEST = 400;

	private OldWorldLog() {
	}

	/** The kinds of errors and messages about lost data with their numbers, each kind after {@link #FAILS} or {@link #OTHER}. */
	static Map<String, Integer> kinds(String text) {
		Map<String, Integer> out = new TreeMap<>();
		boolean own = false;
		// The last error while only its stack trace can still tell that it is one of the mod.
		String open = null;
		for (String line : text.split("\\R")) {
			Matcher header = HEADER.matcher(line);
			boolean error = false;
			if (header.matches()) {
				own = OWN.matcher(header.group(2)).find();
				error = header.group(1).equals("ERROR") || header.group(1).equals("FATAL");
				open = null;
			}
			if (own && !error) {
				continue;
			}
			boolean fails = LOST.matcher(line).find() || error && line.contains(PolishForests.MOD_ID);
			if (error || fails) {
				String kind = line.substring(line.indexOf('/') + 1);
				kind = kind.length() > LONGEST ? kind.substring(0, LONGEST) : kind;
				out.merge((fails ? FAILS : OTHER) + kind, 1, Integer::sum);
				open = fails ? null : kind;
			} else if (open != null && line.contains(PolishForests.MOD_ID) && !line.contains(PolishForests.MOD_ID + ".gametest")) {
				out.computeIfPresent(OTHER + open, (k, n) -> n == 1 ? null : n - 1);
				out.merge(FAILS + open, 1, Integer::sum);
				open = null;
			}
		}
		return out;
	}
}
