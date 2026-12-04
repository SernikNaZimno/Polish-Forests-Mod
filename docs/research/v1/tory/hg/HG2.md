stan: zamknięty
commit: 7bc08de

# HG2 — zapis, serwer, testy wydania (tor HG, propozycja dla INT)

- **Krok:** HG2 planu `docs/06-wersja-1-0.md` (§2.1, §3, §6 R-10, R-12, S-1 … S-3; tier high), gałąź `v1/hg`, worktree `pl-v1-hg`.
- **Baza kroku:** `9f5575d` (po `git merge origin/main`, czubek `main` `64c6ace`).
- **Kod kroku:** `9b78fa2` (kod i testy; po nim tylko ta propozycja).

## Stan kroku (do „Stan po HG2” w `docs/06`)

| Punkt | Co zrobiono | Pliki |
|---|---|---|
| S-1 (DP-185) | Żaby spawnera (znacznik `polishforests.forest_frog`) nie trafiają już do zapisu z chunkami, które gracz opuścił. Nowy mixin `PersistentEntitySectionManagerMixin` na HEAD `processChunkUnload(long)` (zapis i zrzut encji chunka, który żaden gracz już nie trzyma; także autozapis ukrytych chunków i zapis przy zatrzymaniu serwera) zbiera żaby z sekcji chunka i usuwa te, dla których `FrogSpawner.dropsOnUnload` mówi tak: żaba spawnera bez nazwy, smyczy, jazdy (pasażer, pojazd) i `persistenceRequired`, gdy na serwerze jest co najmniej jeden gracz. Zbiera najpierw, usuwa potem (usunięcie zdejmuje encję z sekcji). Bez graczy na serwerze (ostatni wyszedł, zatrzymanie serwera: `PlayerList.removeAll` jest przed `saveAllChunks`) żaba zapisuje się jak dotąd i po powrocie gracza liczy się do `frogsNear`. Chunk zrzuca się tylko z dala od graczy, więc nikt nie widzi znikania; spawner uzupełnia żaby przy graczu (1–3 na 400 ticków). Licznik `FrogSpawner.UNLOADED`. Javadoc klasy poprawiony (było: „zostają w zapisie, DP-185”). Wariant z DP-185 „usuwać przy `ENTITY_LOAD`” odrzucony: przy wczytaniu gracz jest zwykle w zasięgu `DESPAWN`, więc niczego by nie usuwał; wariant „`shouldBeSaved` false” odrzucony: niezapisana encja przy zrzucie chunka zostaje w pamięci w ukrytej sekcji, poza `getEntities` (wyciek) | `entity/spawn/FrogSpawner`, `mixin/PersistentEntitySectionManagerMixin` (nowy), `polishforests.mixins.json` |
| S-2 (DP-186) | `ForestAmbience.LISTENERS` to `ConcurrentHashMap`; wpis gracza znika w `ServerPlayConnectionEvents.DISCONNECT` (`forget(UUID)`), więc serwer dedykowany trzyma stan tylko graczy obecnych. Gracz, który wraca, zaczyna nowy harmonogram (jak po restarcie serwera; losowanie z tej samej soli, dźwięk tylko u niego). Reguła gry wydzielona do `registerRule()` (idempotentna, używa jej też migawka w JUnit) | `sound/ForestAmbience` |
| S-3 (DP-175) | `NoiseBasedChunkGeneratorMixin`: HEAD `spawnOriginalMobs` zawsze ustawia `HELD_HABITATS` (siedliska chunka „Domyślny + polskie lasy”) albo je czyści (`remove()`) dla każdego innego generatora, więc wyjątek w `spawnOriginalMobs` (pomija RETURN) nie zostawia siedlisk jednego chunka dla następnego chunka Netheru albo Endu na tym samym wątku | `mixin/NoiseBasedChunkGeneratorMixin` |
| R-10 | Nowy JUnit `LanguageParityTest` (klasa szybka, `fastTest`): te same klucze w `en_us.json` i `pl_pl.json` (wygenerowane), jedyny wyjątek `modmenu.descriptionTranslation.polishforests` tylko w `pl_pl` (test pada też, gdy klucz pojawi się w `en_us`); każdy tekst niepusty; ta sama liczba argumentów formatu (`%s`, `%d`, pozycyjne `%2$s`, `%%` to znak procentu) w obu językach. Stan dziś: 878 i 879 kluczy, 0 różnic, 33 teksty z argumentami, wszystkie zgodne | `src/test/.../LanguageParityTest` (nowy) |
| R-12 | `RegistrySnapshot.lines()` dopisuje po typach encji (stare wiersze bez zmian): `biome` (38, z `ModBiomeKeys`), `dimension_type` (2, z `PolandScale`), `world_preset` (3, stała `WORLD_PRESETS`), `gamerule` (3, z `BuiltInRegistries.GAME_RULE`, przestrzeń `polishforests`, z typem i wartością domyślną) i `attachment` (3, stała `ATTACHMENTS`: `chunk_habitats`, `berry_season`, `column_climate` — wszystkie trwałe, więc wszystkie w zapisie). Biomy, typy wymiaru i presety to dane paczki danych (żaden rejestr wbudowany ich nie ma), a typu załącznika Fabric nie da się utworzyć w JUnit (potrzebuje mixinów gry), więc nazwy pochodzą z kodu, a nowy test `RegistrySnapshotTest.savedDataNamesAreThoseOfTheMod` sprawdza, że to dokładnie pliki moda (`worldgen/biome` w `src/main/generated`, `dimension_type` i `worldgen/world_preset` w `src/main/resources`), że reguł gry jest tyle, ile wywołań `buildAndRegister(` w `src/main/java`, a załączniki to dokładnie te z `AttachmentRegistry.create(PolishForests.id("…"), …persistent(…))`. `GameRegistries` (JUnit) rejestruje teraz reguły gry moda (rejestr bez uchwytów intruzyjnych: tylko flaga `frozen`, potem wiązanie wartości jak w `freeze`) | `block/RegistrySnapshot`, `src/test/.../block/GameRegistries`, `src/test/.../block/RegistrySnapshotTest` |

**Migawka (plik tylko INT):** `src/test/resources/registry_snapshot.txt` nie jest w tym kroku zmieniana, więc `RegistrySnapshotTest.registryMatchesSnapshot` (JUnit, `fastTest`) i sprawdzenie rejestru w gametescie `slice -Psites=samples` (`TrunkSamples.checkRegistry`) padają w torze, dopóki INT nie przegeneruje pliku: `./gradlew test --tests '*RegistrySnapshotTest*' -PwriteRegistrySnapshot`, potem `git diff --stat src/test/resources/registry_snapshot.txt` = **+49, −0**. Oczekiwane dopisane wiersze (z komunikatu testu w torze, same `+`):

```
biome polishforests:alder_carr … biome polishforests:willow_scrub   (38 wierszy, alfabetycznie)
dimension_type polishforests:poland
dimension_type polishforests:poland_gameplay
world_preset polishforests:default_polish_forests
world_preset polishforests:poland
world_preset polishforests:poland_gameplay
gamerule polishforests:boar_rooting type=boolean default=true
gamerule polishforests:forest_ambience type=boolean default=true
gamerule polishforests:forest_fauna type=boolean default=true
attachment polishforests:berry_season
attachment polishforests:chunk_habitats
attachment polishforests:column_climate
```

## Testy (lekki reżim V1-3 a)

- Slot light: kompilacja `main`, `client`, `gametest`, `test`; klasy z `python tools/dev/test_plan.py 9f5575d` (obszary unit, generation, vanilla_world, blocks, mixins, fauna, sound): `MixinTargetsTest` (nowy test celu `processChunkUnload`), `ForestAmbienceTest` (nowy test S-2), `CommonFrogTest` (nowy test S-1), `LanguageParityTest` (nowy), `FaunaProfileTest`, `FaunaModelTest`, `ModSoundsTest`, `VanillaForestsTest`, `VanillaClimateTest`, `BorderFreezeTest`, `W1WindowsTest`, `RegistrySnapshotTest`, `TreeWoodTest`, `WoodSetTest`: zielone poza `RegistrySnapshotTest.registryMatchesSnapshot` (oczekiwane, wyżej).
- Slot heavy: `tools/dev/run-tests fastTest -PtestForks=2` (drzewo `bed518e32c6b`, log `build/test-logs/bed518e32c6b-fastTest-c49655ce7c.log`, 32 min 29 s): **668 testów, 4 błędy, 8 pominiętych**, wszystkie 4 błędy znane i poza kodem kroku: `RegistrySnapshotTest.registryMatchesSnapshot` (migawka do przegenerowania przez INT, same `+`) i 3 × `PerformanceThresholdsTest` (sparse checkout bez `docs/wycinek/`). HG1 miało 651 testów i 3 błędy; +17 testów to nowe klasy i testy HG2 oraz testy scalone z `main` (DR4a, W1).
- Bez `checkDatagen`, `checkSound`, `checkArt` (krok nie zmienia datagen, dźwięków ani `tools/`), bez `runDatagen` (bez nowych kluczy językowych).
- Czekanie na grę użytkownika: 0 min (strażnik przed slotem heavy o 01:39: użytkownik nie grał). Reguła DR1 nie blokowała (plik `.dev-handoff/sprawdz/DR1.md` istnieje).

## Drobne wybory (do `docs/00` I, termin CP-1.0-1)

1. HG2-a: S-1 przez usuwanie żab przy zrzucie chunka (mixin `processChunkUnload`), nie przy `ENTITY_LOAD` (nie działałoby: przy wczytaniu gracz jest blisko) ani przez `shouldBeSaved` (wyciek encji w ukrytych sekcjach). Warunek „gracz na serwerze”, nie „gracz w wymiarze”: żaby świata zwykłego, gdy gracz jest w Netherze, też znikają przy zrzucie.
2. HG2-b: żaba z nazwą, na smyczy, w łódce albo z `persistenceRequired` zostaje w zapisie (jak w `removeFar`).
3. HG2-c: S-2 przez `DISCONNECT` i `ConcurrentHashMap` (zdarzenie nie musi przyjść na wątku ticku poziomu); powrót gracza = nowy harmonogram dźwięków.
4. HG2-d: R-10 sprawdza też niepuste teksty i liczbę argumentów formatu (tanie, chroni przed zepsutym komunikatem); wyjątek `modmenu.descriptionTranslation.polishforests` wymuszony w obie strony.
5. HG2-e: R-12 obejmuje oprócz biomów, presetów, reguł gry i `column_climate` także typy wymiaru `poland`, `poland_gameplay` (są w `level.dat`) oraz dwa pozostałe trwałe załączniki `chunk_habitats` i `berry_season` (też w zapisie chunka). Presetów są 3, nie 2 jak w §2.1 (`poland_gameplay`). Kategorii reguły gry migawka nie zapisuje (nie jest w zapisie), typ i wartość domyślna tak.
6. HG2-f: nazwy danych w migawce pochodzą z kodu (`ModBiomeKeys`, `PolandScale`, stałe `WORLD_PRESETS`, `ATTACHMENTS`), a zgodność z plikami pilnuje JUnit; dzięki temu `lines()` daje to samo w JUnit i w grze (gametest `TrunkSamples` nie ma ścieżek do `src/`).

## Wpisy mapy testów

- `LanguageParityTest`: obszar `unit` (klasa szybka) i obszar zmian `ModLanguageProvider` / `src/main/generated/assets/polishforests/lang` (np. przy `blocks`/datagen: `./gradlew test --tests '*LanguageParityTest*'`).
- `mixin/PersistentEntitySectionManagerMixin`: obszary `mixins` (`MixinTargetsTest`) i `fauna`/`sound` (jak `FrogSpawner`).
- `block/RegistrySnapshot`, `GameRegistries`: obszar `blocks` bez zmian (`RegistrySnapshotTest`).

## Zamówione gametesty (kolejka INT, P2/P3)

Według V1-3 (odstępstwo od mapy: bez pełnego spisu fauny):

- `./gradlew runClientGameTest -Pgametest=fauna -Psites=sound` — S-1 i S-2: spis żab i zdarzeń pejzażu (`build/fauna/sound.txt`); żaby po teleportach między miejscami nie powinny rosnąć (licznik `FrogSpawner.UNLOADED` jest, gametest go nie wypisuje).
- `./gradlew runClientGameTest -Pgametest=fauna -Psites=habitats` — S-1, S-3 (siedliska przy generacji „Domyślny + polskie lasy”).
- `./gradlew runClientGameTest -Pgametest=determinism -PdeterminismSpawnMobs` — S-3 (siedliska trzymane przez wątek przy `spawnOriginalMobs`), zrzut żab bez wpływu na bloki.
- Po przegenerowaniu migawki: `slice -Psites=samples` (sprawdzenie rejestru gry z plikiem, `TrunkSamples.checkRegistry`) albo pełny `test` partii z `RegistrySnapshotTest`.
- Zrzuty: nie (render bez zmian).

## Linia BRIEF

HG2 (tor HG): żaby spawnera nie zostają w zapisie (zrzut chunka przy graczu na serwerze, DP-185), stan pejzażu znika przy rozłączeniu (DP-186), `HELD_HABITATS` czyszczone w HEAD (DP-175), test parzystości języków (R-10), migawka PW-11 z biomami, typami wymiaru, presetami, regułami gry i załącznikami (R-12, plik migawki do przegenerowania przez INT: +49, −0).

## Do sprawdzenia w grze

1. Wilgotny las wiosną–jesienią (`/polishforests find biome alder_carr`, potem `/polishforests fauna`): żaby (wariant żaby trawnej) pojawiają się przy wodzie jak dotąd; po `/polishforests find biome oak_hornbeam_forest` i teleporcie z powrotem do olsu żab jest tyle co wcześniej, nie więcej.
2. Żaba nazwana metką przy olsie (`/polishforests find biome alder_carr`): po odejściu daleko (teleport) i powrocie nadal jest.
3. Zapis i wyjście do menu tuż obok żab (`/polishforests find biome alder_carr`), ponowne wczytanie świata: żaby przy graczu zostają.
5. Żaba uwiązana na smyczy do płotu w olsie (`/polishforests find biome alder_carr`): po teleporcie daleko i powrocie (także tylko na tyle blisko, by chunk się wczytał) żaba nadal jest przy płocie.
4. Pejzaż lasu (`/polishforests find biome oak_hornbeam_forest`): głosy ptaków jak dotąd; po wyjściu do menu i powrocie do świata dźwięki wracają po kilkunastu sekundach.

## Znane skutki w torze

- `RegistrySnapshotTest.registryMatchesSnapshot` czerwony do przegenerowania migawki przez INT (wyżej).
- `PerformanceThresholdsTest` (3 testy) czerwony w worktree toru przez sparse checkout bez `docs/wycinek/` (znany skutek, jak w HG1).

## Otwarte sprawy

- INT: przegenerować `src/test/resources/registry_snapshot.txt` (`-PwriteRegistrySnapshot`) i sprawdzić +49, −0 (G-4).
- INT: rozważyć w `test_plan.py` wpis `LanguageParityTest` przy zmianach języków.
- Po 1.0 (pomysł, nie w zakresie): identyfikatory kodeków `ChunkGenerator` i `BiomeSource` (`polishforests:poland` w `level.dat`) też w migawce; w JUnit nie są rejestrowane (rejestruje je inicjalizator moda).
- Merge w P2/P3: `polishforests.mixins.json` (krok HG2 dopisał mixiny; tor W1 doda własny mixin dekoracji) - INT zostawia oba wpisy w kolejności alfabetycznej. Krok dotknął też plików spoza listy toru HG: `NoiseBasedChunkGeneratorMixin` (S-3), `GameRegistries`, `CommonFrogTest`, `ForestAmbienceTest`, `MixinTargetsTest`.
- Znane ograniczenia 1.0 (do notatek wydania/DP): żaba z spawnera, nakarmiona lub rozmnożona, ale bez nazwy, znika przy wyładowaniu chunku (jak przy istniejącym despawnie) - nazwij ją name tagiem; mody podmieniające entity manager (np. Moonrise) omijają `processChunkUnload`, więc S-1 nie działa (DP-185); stare światy czyszczą się stopniowo.
- Do kroku porządkowego: `RegistrySnapshotTest` (linie ok. 125-140) liczy `buildAndRegister(` i `AttachmentRegistry.create(` w surowym tekście, także w komentarzach/javadoc, a `createdAttachments()` wymaga, by każdy attachment był persistent - pomijać komentarze, dopasowywać instrukcje regexem i pomijać (zamiast oblewać) attachmenty nietrwałe. Dopisać do listy kroku porządkowego w docs/04.

## Problemy blokujące

[]
