package pl.polishforests.gametest;

import static org.junit.jupiter.api.Assertions.assertEquals;

import java.util.Map;
import org.junit.jupiter.api.Test;

/**
 * The log check of the game test {@code old_world} ({@link OldWorldLog}) in both formats: the development environment names
 * the logger, the finished pack does not.
 */
class OldWorldLogTest {
	private static Map<String, Integer> kinds(String... lines) {
		return OldWorldLog.kinds(String.join("\n", lines));
	}

	@Test
	void anErrorOfTheModFailsInTheDevelopmentEnvironment() {
		assertEquals(Map.of("FAILS ERROR] (polishforests) No soil for this forest", 2),
				kinds("[06:15:11] [Server thread/ERROR] (polishforests) No soil for this forest",
						"[06:15:12] [Server thread/ERROR] (polishforests) No soil for this forest"));
	}

	@Test
	void anErrorOfTheModFailsInAFinishedPackByItsMessage() {
		assertEquals(Map.of("FAILS ERROR]: No soil for polishforests:oak_hornbeam_forest", 1),
				kinds("[06:15:11] [Server thread/ERROR]: No soil for polishforests:oak_hornbeam_forest"));
	}

	@Test
	void anErrorOfTheModFailsInAFinishedPackByItsStackTrace() {
		assertEquals(Map.of("FAILS ERROR]: Encountered an unexpected exception", 1),
				kinds("[06:15:11] [Server thread/ERROR]: Encountered an unexpected exception",
						"java.lang.NullPointerException: null",
						"\tat knot//net.minecraft.server.MinecraftServer.tickServer(MinecraftServer.java:100)",
						"\tat knot//pl.polishforests.season.Seasons.tick(Seasons.java:50)",
						"\tat knot//pl.polishforests.season.Seasons.all(Seasons.java:40)",
						"[06:15:11] [Server thread/INFO]: Saving"));
	}

	@Test
	void anErrorOfAnotherModIsOnlyListed() {
		Map<String, Integer> other = Map.of("other ERROR]: Couldn't connect to realms", 1);
		assertEquals(other, kinds("[06:15:11] [Download-2/ERROR]: Couldn't connect to realms",
				"com.mojang.realmsclient.exception.RealmsServiceException: 401",
				"\tat knot//com.mojang.realmsclient.client.RealmsClient.execute(RealmsClient.java:400)",
				"[06:15:12] [Server thread/INFO]: polishforests is fine",
				"\tat knot//pl.polishforests.season.Seasons.tick(Seasons.java:50)"));
	}

	@Test
	void aTestInTheStackTraceIsNotTheMod() {
		assertEquals(Map.of("other ERROR]: Client gametests failed with an exception", 1),
				kinds("[07:24:44] [Test thread/ERROR]: Client gametests failed with an exception",
						"\tat knot//pl.polishforests.gametest.OldWorldClientGameTest.open(OldWorldClientGameTest.java:379)"));
	}

	@Test
	void aMessageAboutLostDataFailsAtEveryLevelAndInBothFormats() {
		assertEquals(Map.of("FAILS WARN]: Missing data pack some_pack", 1,
						"FAILS WARN] (Minecraft) Missing data pack some_pack", 1,
						"FAILS WARN]: Skipping Entity with id polishforests:wild_boar", 1),
				kinds("[07:21:27] [Render thread/WARN]: Missing data pack some_pack",
						"[07:21:27] [Render thread/WARN] (Minecraft) Missing data pack some_pack",
						"[07:21:28] [Server thread/WARN]: Skipping Entity with id polishforests:wild_boar"));
	}

	@Test
	void theTestsOwnMessagesAreNoFinding() {
		assertEquals(Map.of(), kinds(
				"[07:21:28] [Test thread/INFO] (polishforests) [old_world] screen: Unknown registry",
				"Failed to load, quoted by the report of the test",
				"[07:21:28] [Test thread/INFO]: [old_world] screen: Unknown registry",
				"Failed to load, quoted by the report of the test",
				"[07:21:29] [PolishForests gametest watchdog/INFO]: [watchdog] alive: Failed to load",
				"[07:21:29] [Server thread/INFO]: Saving"));
	}
}
