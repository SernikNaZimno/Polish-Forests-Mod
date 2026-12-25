package pl.polishforests.gametest;

import java.lang.reflect.Field;
import java.lang.reflect.Modifier;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
import java.util.Set;
import java.util.concurrent.atomic.AtomicBoolean;
import net.fabricmc.fabric.api.client.gametest.v1.context.ClientGameTestContext;
import net.fabricmc.fabric.api.client.gametest.v1.context.TestSingleplayerContext;
import net.fabricmc.fabric.api.client.screen.v1.ScreenEvents;
import net.fabricmc.fabric.impl.client.gametest.context.TestSingleplayerContextImpl;
import net.fabricmc.fabric.impl.client.gametest.world.TestWorldSaveImpl;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.components.AbstractButton;
import net.minecraft.client.gui.components.AbstractWidget;
import net.minecraft.client.gui.components.events.GuiEventListener;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.resources.language.ClientLanguage;
import net.minecraft.locale.Language;
import net.minecraft.network.chat.Component;
import net.minecraft.network.chat.contents.TranslatableContents;
import net.minecraft.world.level.storage.LevelStorageSource;
import net.minecraft.world.level.storage.LevelSummary;
import pl.polishforests.PolishForests;

/**
 * Opens a save as the button of the world list does ({@code createWorldOpenFlows().openWorld}) and writes down every screen
 * between the list and the world, in English and in Polish: class, title, text and buttons. On a screen with a choice it
 * presses the button that leads into the world; a screen it does not know is an error with its whole description, never a
 * silent wait (the older script {@code r13.sh} stopped there without a word).
 */
final class OldWorldScreens {
	static final String BACKUP_AND_JOIN = "selectWorld.backupJoinConfirmButton";
	static final String JOIN = "selectWorld.backupJoinSkipButton";
	/** The buttons of the other screens of the way that go on into the world (low disk space, a resource pack of the world). */
	private static final List<String> GO_ON = List.of("gui.continue", "gui.proceed", "gui.yes");
	/** Screens without a choice, shown while the game works. */
	private static final Set<String> WAITING = Set.of("GenericMessageScreen", "GenericWaitingScreen", "LevelLoadingScreen", "ProgressScreen",
			"FileFixerProgressScreen", "ConnectScreen");
	private static final long LIMIT_NANOS = 600_000_000_000L;
	private static final List<String> SEEN = Collections.synchronizedList(new ArrayList<>());
	private static volatile boolean recording;
	private static Language polish;

	private OldWorldScreens() {
	}

	/** What the player went through: the lines of the report, the titles of the screens with a choice, and the open world. */
	record Opened(List<String> lines, List<String> choices, TestSingleplayerContext world) {
	}

	/** Call once per run: from here on every screen the game opens is seen, also one that lasts less than a tick. */
	static void register() {
		ScreenEvents.AFTER_INIT.register((mc, screen, width, height) -> {
			if (recording) {
				String line = name(screen) + " \"" + screen.getTitle().getString() + "\"";
				if (SEEN.isEmpty() || !SEEN.getLast().equals(line)) {
					SEEN.add(line);
				}
			}
		});
	}

	/** The entry of the world list as the player reads it. */
	static List<String> listEntry(ClientGameTestContext context, String folder) {
		return context.computeOnClient(mc -> {
			LevelStorageSource source = mc.getLevelSource();
			for (LevelSummary s : source.loadLevelSummaries(source.findLevelCandidates()).join()) {
				if (s.getLevelId().equals(folder)) {
					return List.of("world list: \"" + s.getLevelName() + "\", " + both(mc, s.getInfo()),
							"  button of the list: " + both(mc, s.primaryActionMessage()) + (s.primaryActionActive() ? "" : " (NOT ACTIVE)")
									+ "; experimental " + s.isExperimental() + ", older game version " + s.shouldBackup()
									+ ", needs a conversion " + (s.requiresManualConversion() || s.requiresFileFixing()));
				}
			}
			throw new AssertionError("The world list has no entry for " + folder);
		});
	}

	static Opened open(ClientGameTestContext context, String folder, boolean backup) {
		List<String> lines = new ArrayList<>();
		List<String> choices = new ArrayList<>();
		AtomicBoolean canceled = new AtomicBoolean();
		SEEN.clear();
		recording = true;
		long start = System.nanoTime();
		context.runOnClient(mc -> mc.createWorldOpenFlows().openWorld(folder, () -> canceled.set(true)));
		Screen[] answered = {null};
		while (!context.computeOnClient(OldWorldScreens::loaded)) {
			Choice choice = context.computeOnClient(mc -> choice(mc, answered[0], backup));
			if (choice != null) {
				answered[0] = choice.screen;
				lines.addAll(choice.lines);
				choices.add(choice.title);
				PolishForests.LOG.info("[old_world] screen: " + String.join(" | ", choice.lines));
				if (choice.press == null) {
					throw new AssertionError("No known button leads into the world: " + String.join(" | ", choice.lines));
				}
				lines.add("  pressed: " + choice.press);
				context.clickScreenButton(choice.press);
			}
			if (canceled.get() || System.nanoTime() - start > LIMIT_NANOS) {
				throw new AssertionError((canceled.get() ? "The game went back instead of opening " : "Too long opening ") + folder
						+ ", screens: " + SEEN);
			}
			context.waitTick();
		}
		context.waitTicks(5);
		recording = false;
		String inWorld = context.computeOnClient(mc -> mc.gui.screen() == null ? null : name(mc.gui.screen()) + " " + both(mc, mc.gui.screen().getTitle()));
		if (inWorld != null) {
			lines.add("a screen inside the world: " + inWorld);
		}
		lines.add(choices.isEmpty() ? "no screen with a question, straight into the world" : "then into the world");
		lines.add(String.format(java.util.Locale.ROOT, "all screens in order: %s; in the world after %.1f s", SEEN, (System.nanoTime() - start) / 1e9));
		TestSingleplayerContext world = context.computeOnClient(mc -> new TestSingleplayerContextImpl(context,
				new TestWorldSaveImpl(context, mc.getLevelSource().getBaseDir().resolve(folder)), mc.getSingleplayerServer()));
		return new Opened(lines, choices, world);
	}

	private static boolean loaded(Minecraft mc) {
		return mc.level != null && mc.player != null && mc.getSingleplayerServer() != null
				&& (mc.gui.screen() == null || !WAITING.contains(name(mc.gui.screen())));
	}

	private record Choice(Screen screen, String title, List<String> lines, String press) {
	}

	/** The screen that waits for the player, or null; {@code answered} is the one already answered. */
	private static Choice choice(Minecraft mc, Screen answered, boolean backup) {
		Screen screen = mc.gui.screen();
		if (screen == null || screen == answered || WAITING.contains(name(screen))) {
			return null;
		}
		List<AbstractButton> buttons = new ArrayList<>();
		List<Component> texts = new ArrayList<>(fields(screen));
		for (GuiEventListener child : screen.children()) {
			if (child instanceof AbstractButton b) {
				buttons.add(b);
			} else if (child instanceof AbstractWidget w) {
				texts.add(w.getMessage());
			}
		}
		String press = null;
		for (String key : List.of(backup ? BACKUP_AND_JOIN : JOIN, BACKUP_AND_JOIN, JOIN, GO_ON.get(0), GO_ON.get(1), GO_ON.get(2))) {
			if (press == null && buttons.stream().anyMatch(b -> b.active && b.visible && key.equals(key(b.getMessage())))) {
				press = key;
			}
		}
		List<String> lines = new ArrayList<>();
		lines.add("SCREEN " + name(screen));
		lines.add("  title:  " + both(mc, screen.getTitle()));
		List<String> written = new ArrayList<>();
		for (Component text : texts) {
			String line = both(mc, text);
			if (!text.getString().isBlank() && !written.contains(line) && !text.getString().equals(screen.getTitle().getString())
					&& buttons.stream().noneMatch(b -> b.getMessage().getString().equals(text.getString()))) {
				written.add(line);
				lines.add("  text:   " + line);
			}
		}
		for (AbstractButton b : buttons) {
			String key = key(b.getMessage());
			boolean forward = key != null && (key.equals(BACKUP_AND_JOIN) || key.equals(JOIN) || GO_ON.contains(key));
			lines.add("  button: " + both(mc, b.getMessage()) + (forward ? " -> into the world" : "") + (b.active ? "" : " (not active)"));
		}
		return new Choice(screen, screen.getTitle().getString(), lines, press);
	}

	/** The texts a screen keeps in its own fields (its message is drawn, not a widget). */
	private static List<Component> fields(Screen screen) {
		List<Component> out = new ArrayList<>();
		for (Class<?> c = screen.getClass(); c != null && c != Screen.class; c = c.getSuperclass()) {
			for (Field f : c.getDeclaredFields()) {
				if (!Modifier.isStatic(f.getModifiers()) && Component.class.isAssignableFrom(f.getType())) {
					try {
						f.setAccessible(true);
						if (f.get(screen) instanceof Component text) {
							out.add(text);
						}
					} catch (IllegalAccessException e) {
						throw new AssertionError(e);
					}
				}
			}
		}
		return out;
	}

	private static String name(Screen screen) {
		return screen.getClass().getSimpleName().isEmpty() ? screen.getClass().getName() : screen.getClass().getSimpleName();
	}

	private static String key(Component text) {
		return text.getContents() instanceof TranslatableContents t ? t.getKey() : null;
	}

	/** The text in English and in Polish with its translation key. */
	static String both(Minecraft mc, Component text) {
		if (polish == null) {
			polish = ClientLanguage.loadFrom(mc.getResourceManager(), List.of("en_us", "pl_pl"), false);
		}
		String english = text.getString();
		Language before = Language.getInstance();
		Language.inject(polish);
		try {
			String key = key(text);
			return "\"" + english + "\" / \"" + text.getString() + "\"" + (key == null ? "" : " [" + key + "]");
		} finally {
			Language.inject(before);
		}
	}
}
