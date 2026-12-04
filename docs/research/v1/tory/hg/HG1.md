stan: zamknięty
commit: d2f8c1a

# HG1 — higiena gracza (tor HG, propozycja dla INT)

- **Krok:** HG1 planu `docs/06-wersja-1-0.md` (§2.1, §3; tier low), gałąź `v1/hg`, worktree `pl-v1-hg`.
- **Baza kroku:** `542777a` (po `git merge origin/main`).
- **Commit kroku:** `d2f8c1a` (czubek `v1/hg` przed commitem „docs: HG1 lane proposal”; kod kroku to `48181d6`, `1af5725`, `d2f8c1a`).

## Stan kroku (do „Stan po HG1” w `docs/06` albo `docs/04`)

| Punkt | Co zrobiono | Pliki |
|---|---|---|
| U-1 (V1-d3) | Przycisk „Alien & Invasive Species” ukryty na ekranie „Dostosuj” świata „Polska”. Pole `alienSpecies` ekranu jest teraz `final` i przechodzi bez zmian do nowych `PolandSettings`, więc pole kodeka `alien_species` zachowuje wartość starego świata. Klucze `polishforests.options.alien_species*` zostają w obu językach (wracają w M8). Kolumna ma 6 wierszy zamiast 7 (`contentsFit` dalej obowiązuje) | `client/screen/PolandWorldOptionsScreen` |
| U-2 | Podpowiedź suwaka „Managed Forests” mówi o lasach wszystkich siedlisk (suwak działa przez `TreeStandFeature`/`ForestStandMap` w całym planerze od F1), nie tylko o grądach i borach. EN: „The share of managed stands in the forests of every habitat; the rest grow as natural forest.” PL: „Udział drzewostanów gospodarczych w lasach wszystkich siedlisk; pozostałe rosną jak las naturalny.” | `client/datagen/ModLanguageProvider` |
| U-3 (V1-d4) | `/polishforests fauna` wymaga `LEVEL_GAMEMASTERS` (jak `find`). `list` i `here` zostają dla wszystkich. Nowy JUnit `CommandPermissionsTest` sprawdza całe drzewo komendy: bez uprawnień tylko `list` i `here`, mistrz gry wszystko. `PolishForestsCommands.register(dispatcher)` jest teraz pakietowy (dla testu) | `command/FaunaCommand`, `command/PolishForestsCommands`, `src/test/.../command/CommandPermissionsTest` |
| U-4 (DP-196) | `polishforests.fauna.state.perched` w `pl_pl`: „siedzi w koronie” (było „siedzi na gałęzi”). Do zamknięcia DP-196 w `docs/04` | `client/datagen/ModLanguageProvider` |
| U-5 (DP-169, V1-d5) | **Znany problem, bez poprawki.** Odrzucenie miejsca zapada dopiero przy budowie szczegółu na prawdziwych blokach chunka (`TatraDetailsFeature.build`: `WaterPlan`/`MouthPlan` na `Region` z `WorldGenLevel`), a `TatraSites.find` widzi tylko model. Poprawka wymagałaby generowania chunków kandydatów w komendzie (pełny status, kilka chunków na kotwicę) albo pamięci wyników budowy (nie działa dla chunków z poprzedniej sesji). Oba warianty przekraczają 2 h i dotykają `worldgen/feature` (poza plikami HG). Skala problemu jest mała: `DetailPlansOnModelTest` w fastTest tego kroku przyjął na ziemi modelu 29/29 i 27/27 wodospadów, 23/23 źródeł, 11/11 i 5/6 wylotów jaskiń (dwa masywy GAMEPLAY), a odrzucenia na prawdziwych blokach chunka są rzadkie. Proponowany wpis znanych problemów niżej | — |
| S-7 | Szkic listy dozwolonych ostrzeżeń: `tools/dev/log-allowlist.txt` (sekcje `dev`, `env`, `vanilla`, `cond`, z uzasadnieniem w każdej linii, i lista ostrzeżeń moda, które dozwolone **nie** są) oraz narzędzie `python tools/dev/release_check.py log <latest.log> [--conditional]` (grupuje niedozwolone wpisy WARN/ERROR z liczbami, wyjście 1, gdy są). Źródło: ostatni log klienta gametestów (`build/run/clientGameTest/logs/latest.log` głównego katalogu, 2026-12-02 22:44, przebieg workflow DR1; tor nie uruchamia gier) i wszystkie `LOG.warn/error` w kodzie. Przy okazji usunięte jedyne ostrzeżenie moda w tym logu: 17 kwiatów sezonowych × 4 kierunki × każde wczytanie zasobów „Condition 1\|2\|3\|4 for property flower_amount … is always true” (warunek modelu 1 bez członu ilości, jak wanilia `FLOWER_BED_MODEL_1_SEGMENT_CONDITION`; ten sam wygląd). **Wymaga `runDatagen` w scaleniu** (zmiana 17 plików `blockstates`) | `tools/dev/log-allowlist.txt`, `tools/dev/release_check.py`, `client/datagen/ModBlockModels` |
| S-9 | Sprawdzone: jar `polishforests-0.3.0-dev.37.jar` z paczki `Polish-Forests-0.3.0-dev.37.mrpack` (5820 wpisów) nie ma klas ani zasobów `src/gametest` (pakiet `pl.polishforests.gametest`, mod `polishforests-gametest`), a `fabric.mod.json` ma tylko `main`, `client`, `fabric-datagen`. `build.gradle` (plik INT) bez zmian: gametesty to osobny zestaw źródeł, który nie wchodzi do `jar`. Kontrola na przyszłość: `python tools/dev/release_check.py jar <jar albo mrpack>` (do listy wydania, G-7) | `tools/dev/release_check.py` |

## Testy (lekki reżim V1-3 a)

- Slot light: kompilacja `main`, `client`, `gametest`, `test`; `CommandPermissionsTest` (1/1) i `PolandSettingsTest` zielone.
- Slot heavy: lokalny `runDatagen` (17 plików `blockstates` bez członu `flower_amount 1|2|3|4` w modelu 1, 2 linie `pl_pl`; potem `git checkout -- src/main/generated`), `tools/dev/run-tests fastTest -PtestForks=2`: 651 testów, **3 błędy poza krokiem**: `PerformanceThresholdsTest` (`theVerdictsOfStepF7AreThoseOfCheckpointD`, `theVerdictSectionSumsUpEveryRow`, `theTablesOfStepF7AreReadWhole`) z `NoSuchFileException: docs/wycinek/f7/ab_f7.md`, bo worktree `pl-v1-hg` ma sparse checkout `!/docs/wycinek/` (plik jest w gicie). Na pełnym katalogu (`main`, INT) test czyta plik normalnie. Do decyzji INT: wyłączyć `docs/wycinek/f7` z wykluczeń sparse w worktree torów albo przyjąć te 3 błędy jako znane w torach.
- `python tools/dev/release_check.py log` na logu DR1 (2026-12-02 22:44): dozwolone dev 8, env 25, vanilla 1; niedozwolone tylko 68 × `flower_amount` (17 kinds), usunięte w tym kroku po `runDatagen`. `release_check.py jar` na `Polish-Forests-0.3.0-dev.37.mrpack`: OK.
- Czekanie: Gradle nie startował od 22:58 do 03:22 (reguła DR1: 23–8 bez Gradle, do pojawienia się `.dev-handoff/sprawdz/DR1.md`); strażnik gry przed slotem heavy: użytkownik nie grał, 0 min czekania.

## Drobne wybory (do `docs/00` I, termin CP-1.0-1)

1. HG1-a: klucze językowe `alien_species` zostają (nieużywane do M8), żeby powrót przycisku nie zmieniał napisów i parzystości języków.
2. HG1-b: test uprawnień jako JUnit na drzewie Brigadiera (`Commands.createCompilationContext`), bez zmian w gametescie `ui` (gametest działa jako operator świata, więc i tak nie sprawdziłby odmowy).
3. HG1-c: S-7 jako plik listy i narzędzie w `tools/dev/` (nie w `build.gradle`): INT uruchamia je na logu `ui` z P1 i na logach R-14/R-17.
4. HG1-d: ostrzeżenie `flower_amount` poprawione w kodzie zamiast dopisania do listy (dotyczy 17 bloków moda; `ModBlockModels` nie należy do toru HG w `docs/06` §3, wyjątek własności plików; INT uruchamia `runDatagen` i `checkDatagen` przy scaleniu).
5. HG1-e: wpis `vanilla` „Requested post effect does not exist: minecraft:end_of_frame” przyjęty jako wanilia 26.3 do potwierdzenia przez INT (nie ma go w kodzie moda).

## Wpisy mapy testów

- `tools/dev/release_check.py`, `tools/dev/log-allowlist.txt`: obszar bez testów (jak `tools/`); opcjonalnie w `test_plan.py` pozycja „release” z poleceniem `python tools/dev/release_check.py jar build/libs/polishforests-*.jar` przy zmianach `build.gradle`.
- `CommandPermissionsTest`: obszar `unit` (klasa szybka, bez taga `slow`).

## Zamówione gametesty (kolejka INT, P1)

- `ui` (`./gradlew runClientGameTest -Pgametest=ui`): ekran opcji bez wiersza gatunków obcych (`contentsFit`), komendy. Po przebiegu: `python tools/dev/release_check.py log build/run/clientGameTest/logs/latest.log` — oczekiwane 0 niedozwolonych wpisów po `runDatagen` (bez `flower_amount`); każdy inny wpis INT dopisuje do listy albo zgłasza.
- Zrzuty: nie (render bez zmian; modele te same, inny tylko zapis warunku).

## Znany problem (do `CHANGELOG.md`, `## [1.0.0]`)

- EN: „`/polishforests find waterfall`, `karst_spring` and `cave_mouth` can point to a place where the ground did not hold the detail, so there may be nothing there; try another one nearby.”
- PL (dokumentacja): `find waterfall`, `karst_spring`, `cave_mouth` mogą wskazać miejsce, w którym teren nie przyjął szczegółu (DP-169).

## Linia BRIEF

HG1 (tor HG): przycisk gatunków obcych ukryty, podpowiedź suwaka lasów gospodarczych, `fauna` tylko dla operatorów, DP-196, DP-169 jako znany problem, lista ostrzeżeń logu (`tools/dev/release_check.py log`), jar bez gametestów (`release_check.py jar`).

## Do sprawdzenia w grze

1. Nowy świat → typ „Polska” → „Dostosuj”: brak przycisku „Gatunki obce i inwazyjne”, sześć wierszy mieści się na ekranie; podpowiedź suwaka „Lasy gospodarcze” mówi o lasach wszystkich siedlisk.
2. Świat bez kodów (albo serwer, gracz bez operatora): `/polishforests fauna` niedostępne, `/polishforests here` i `/polishforests list` działają; z kodami `fauna` działa jak dotąd.
3. W lesie z sójkami (`/polishforests find biome oak_hornbeam_forest`, potem `/polishforests fauna`): stan sójki po polsku „siedzi w koronie”.
4. Po wczytaniu świata w `latest.log` nie ma już ostrzeżeń „flower_amount … is always true” (kwiaty runa, np. po `/polishforests find biome oak_hornbeam_forest` wiosną, wyglądają jak wcześniej).

## Otwarte sprawy

- DP-169 (U-5): znany problem, bez poprawki (patrz wyżej).
- INT: w scaleniu `runDatagen` + `checkDatagen` (17 plików `blockstates`); bez tego `checkDatagen` pada i ostrzeżenie zostaje w logu.
- INT: 3 błędy `PerformanceThresholdsTest` w worktree torów (sparse checkout bez `docs/wycinek/`): przestać wykluczać `docs/wycinek/f7` albo uznać za znane w torach.
- INT, P1: potwierdzić listę `tools/dev/log-allowlist.txt` na logu `ui` (szkic powstał z logu DR1; wpis `end_of_frame` i wpisy `env` niepotwierdzone, `docs/06` §6).

## Problemy blokujące

[]

## Drobne do kroku porządkowego

- minor, `src/client/java/pl/polishforests/client/datagen/ModBlockModels.java:337`: poprawka S-7 poza torem HG; model 1 ma warunek tożsamościowy jak wanilla, modele bez zmian. Fix: INT `runDatagen` + `checkDatagen`, wyjątek zapisać jako HG1-d w `docs/00` I.
- minor, `docs/research/v1/tory/hg/HG1.md`: 3 błędy fastTest w worktree (sparse checkout). Fix: jak wyżej.
- minor, `tools/dev/log-allowlist.txt`: szkic z logu DR1, nie `ui`. Fix: INT na logu `ui` z P1 dopisuje wpisy albo zgłasza.
