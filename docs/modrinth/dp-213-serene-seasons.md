# DP-213: zgłoszenie dla autorów Serene Seasons (V1-d6)

Tekst do wysłania przez użytkownika (agent niczego nie wysyła): zgłoszenie w repozytorium Serene Seasons na GitHubie (zakładka Issues; adres sprawdzić na stronie moda na Modrinth, sekcja Source). Przed wysłaniem sprawdzić, czy awaria występuje w najnowszej wersji SS, i uzupełnić pola oznaczone `TODO`. Wersję SS i GlitchCore podano z konfiguracji dev moda (`build.gradle`); trzeba je potwierdzić. Stos wywołań dopisać z logu z awarii (nie z pamięci); jeśli logu już nie ma, napisać o tym w zgłoszeniu.

Stan w modzie: nasz kod nie woła tej funkcji (grep po `src/`), więc poprawka po naszej stronie jest tylko obejściem w gametestach (czekanie na pustą kolejkę siatek). W 1.0 to znany problem (CHANGELOG, opis Modrinth).

---

**Title:** NullPointerException in `SeasonColorUtil.applySeasonalGrassColouring` while tessellating a chunk section right after the level is closed

**Body:**

Hi, and thanks for Serene Seasons.

The client crashed once with a `ReportedException: Tesselating block in world`, caused by a `NullPointerException` in `sereneseasons.util.SeasonColorUtil.applySeasonalGrassColouring`. The method reads `Minecraft.getInstance().level`, which was `null` at that moment.

**How it happens:** a section mesh task was still running (or started) just after the player left the world, when the client level was already `null`. It is a race between closing the world and the chunk builder threads. I saw it in an automated test that creates and closes worlds in quick succession (a fresh world is closed within seconds of the first chunks being built); the same run repeated without any change did not crash, so it is rare. A player who uses "Save and Quit to Title" right after joining a world could hit the same race.

**Environment:**

- Minecraft 26.3, Fabric Loader TODO (0.19.5 or newer), Fabric API TODO
- Serene Seasons 26.1.2.0.7 and GlitchCore TODO (version)
- Other mods: Sodium, Lithium and C2ME in some runs (TODO: which ones were loaded in the crashing run), plus a world generation mod

**Stack trace:** TODO (paste the `Caused by: java.lang.NullPointerException` part with the lines from `SeasonColorUtil.applySeasonalGrassColouring` and the callers up to the chunk builder)

**Suggestion:** return the unmodified color when `Minecraft.getInstance().level` is `null` (or use the level that the render region already holds, instead of the global one), so a late mesh task cannot crash the client.

I can test a build if that helps.
