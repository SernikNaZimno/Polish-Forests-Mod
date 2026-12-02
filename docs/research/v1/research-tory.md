# Tory pracy równoległej i testy na tej maszynie (badanie do planu 1.0)

Stan 2026-12-02. Badanie do `docs/06-wersja-1-0.md` (prośba użytkownika, `docs/00` I.1). Nic nie uruchamiano poza krótkimi pomiarami tylko do odczytu. W tym czasie w tym samym drzewie szedł gametest `determinism` z C2ME kroku DR1.

**Źródła** (oznaczenie [Ź n]):
- [Ź1] `build/test-logs/index`: 362 przebiegi `tools/dev/run-tests` od 2026-10-05;
- [Ź2] `build/fa9_*.out`: 83 logi uruchamiacza ze strażnikiem gry (wiersz `BUILD … in`);
- [Ź3] `docs/05-m3-drzewa.md`, „Stan po DR0”;
- [Ź4] pomiary z 2026-12-02 (`du`, PowerShell `Measure-Object`, `Win32_Process`, `Win32_OperatingSystem`);
- [Ź5] `git log --since=2026-11-01 --name-only` (143 commity);
- [Ź6] `build.gradle`, `gradle.properties`;
- [Ź7] `build/fa9_waits.log`;
- [Ź8] `docs/05` §5.4 i §7;
- [Ź9] `.dev-handoff/slice2/make_p16.py` i `_p15_tmp.js` (`step()`, `pack()`).

[S] oznacza szacunek.

## 0. Najważniejsze wnioski

1. **Dysk nie ogranicza.** Worktree bez gier kosztuje 0,6–1,1 GB [Ź4, S]. Przy 41 GB wolnego zmieści się 10 worktree i zostanie ponad 25 GB zapasu. Wspólne cache Gradle i Loom (ok. 4,9 GB) już są na dysku i nie rosną z każdym worktree.
2. **Wąskim gardłem jest RAM i jedna kolejka maszyny, a nie procesor ani dysk.** Klient gametestu ma domyślną stertę i zajmuje ok. 8,9 GB. W trakcie `determinism` z C2ME procesor był obciążony w 94%, a wolnego RAM-u zostało 1,8 GB z 32 GB, bo równolegle działały programy użytkownika: Unreal 5 GB, WSL, emulator i przeglądarka [Ź4]. Pełny `test` to 3 forki po 3 GB i demon (do ok. 12 GB [Ź6]), więc **nie mieści się obok gametestu**. Pełne testy, gametesty i pomiary tworzą zatem jedną kolejkę szeregową.
3. **Testy są dłuższe, niż mówią komentarze.** `fastTest` trwa 22–30 min (komentarz w `build.gradle` mówi „about 1 min”), pełny `test` 39–50 min [Ź1]. Zestaw końcowy kroku drzewostanu (test_plan `--end`) zajmuje maszynę na 3–4,5 h [Ź2, Ź3].
4. **Realnie 10–12 h maszyny dziennie** [S, Ź7]. Użytkownik gra wieczorami; zanotowane przerwy trwały 42–112 min, czasem także w dzień. Do tego dochodzą przerwy między agentami i przerwane przebiegi. W tydzień daje to ok. 70 h maszyny. Przegląd przed wydaniem zajmuje ok. 6–6,5 h, a jedna sesja A/B 4,5–5 h.
5. **Wniosek dla planu:** 3 tory kodu, które nie uruchamiają gier, i 1 tor integracji. Tylko tor integracji scala do `main` i jako jedyny korzysta z kolejki maszyny: partie po 2–3 kroki, jedna partia zajmuje ok. 3–3,5 h maszyny. Więcej niż 3 tory kodu wytworzą więcej kroków, niż kolejka zdąży sprawdzić. Czwarty tor ma sens tylko dla pracy bez Gradle: Modrinth, opisy, przepisy `tools/art`.

## 1. Koszt worktree (dysk)

| Element | Rozmiar | Uwagi |
|---|---|---|
| Kod i dokumenty w worktree (`pl-pre-dr1`, bez `build`) | 443 MB [Ź4] | `docs` 422 MB (`docs/wycinek` 291 MB, `docs/m2` 114 MB: zrzuty i CSV), `src` 20 MB, `tools` 0,8 MB, `migawki` 0,6 MB. `.git` w worktree to plik (1 KB): historia jest wspólna |
| To samo z wyłączeniem `docs/wycinek` i `docs/m2` (sparse-checkout) | ok. 40 MB [S] | agentom wystarczają teksty docs; zrzuty są dla użytkownika |
| `.gradle` projektu (`loom-cache`, cache konfiguracji) | 81 MB (fauna, październik), 413 MB (`main`) [Ź4] | Loom przemapowuje zależności moda per projekt |
| `build` po kompilacji i JUnit, bez gier | ok. 50–200 MB [Ź4, S] | `build` fauny: 54 MB; w `main` same `classes`, `resources` i `tmp` mają ok. 22 MB, a `libs` 195 MB to 50+ starych jarów dev |
| `build/run/clientGameTest` po gametestach | do 1,6 GB [Ź4] | `saves` 1592 MB w trakcie `determinism` z C2ME; `build/determinism` 474 MB |
| **Worktree toru kodu (bez gier)** | **0,6–1,1 GB** [S] | ze sparse-checkout 0,2–0,6 GB |
| Worktree z gametestami | 2,5–3,5 GB [S] | dlatego gametesty idą tylko w jednym checkoucie (integracja = `main`) |
| Wspólne `~/.gradle` | ok. 4,9 GB [Ź4] | `caches/fabric-loom` 1748 MB, `caches/9.8.2` 1762 MB, `modules-2` 566 MB, `wrapper` 325 MB, `build-cache-1` 266 MB, `daemon` 133 MB, `caches/9.7.1` 104 MB |
| `.git` wspólne | 978 MB [Ź4] | |
| `build` w `main` dziś | 3,86 GB [Ź4] | stare przebiegi: kopie referencji `*_detref` po 33–57 MB, `reports` 446 MB, zrzuty r2 140 MB. Można zwolnić 2–3 GB, ale tylko za zgodą użytkownika |

**Ile worktree zmieści 40 GB:** przy zapasie 15 GB na przebiegi (światy, referencje `determinism`, paczki, logi A/B) i system zostaje 25 GB. To ok. 25 worktree bez gier albo 7–8 z gametestami. Plan potrzebuje 3–4 worktree torów i `main`, czyli **ok. 3–5 GB**. Istniejące worktree (`pl-m2-baseline` 411 MB, `pl-pre-dr1` 443 MB, `polishforests-fauna` 363 MB i 5 w katalogach tymczasowych) zostają. Ich usunięcie tylko za zgodą użytkownika.

**Czas pierwszej kompilacji w nowym worktree.** W logach nie ma pomiaru (worktree budowane do referencji nie zostawiły logów z czasem). Szacunek [S]:
- konfiguracja Loom z gotowym cache `~/.gradle` (bez pobierania Minecrafta; przemapowanie zależności do `.gradle/loom-cache`, 80–400 MB): 3–6 min;
- `compileJava` i `compileClientJava` (311 plików, ok. 74 tys. linii), `compileTestJava` (192 pliki, 48 tys.) i `compileGametestJava` (70 plików, 30 tys.): 2–4 min;
- **razem 5–10 min**, a z pierwszym `fastTest` 30–40 min.

Pierwsze buildy nowych worktree warto uruchamiać po kolei, bo równoległe wywołania Loom czekają na blokady wspólnego cache [S].

## 2. Procesor i pamięć: co zmieści się obok gametestu

Sprzęt: Ryzen 5 5500 (6 rdzeni, 12 wątków), 32 GB RAM. Ustawienia: `org.gradle.jvmargs=-Xmx3G`, `org.gradle.parallel=true`, `test` i `fastTest` w 3 forkach po `maxHeapSize = '3G'` [Ź6].

**Pomiar w trakcie `determinism` z C2ME** (2026-12-02, ok. 21:45) [Ź4]:

| Proces | RAM |
|---|---|
| klient gametestu (bez `-Xmx`, domyślnie 1/4 RAM) | 8,9 GB |
| demon Gradle | 0,5 GB |
| programy użytkownika (UnrealEditor 5,1 GB, vmmemWSL 1,1, qemu 0,9, Firefox ok. 1,5, Defender 0,5, claude 0,7) | ok. 10 GB |
| **wolne** | **1,8 GB z 31,8 GB** |
| obciążenie procesora | **94%** (C2ME używa wszystkich wątków) |

**Budżet pamięci** [S, na podstawie liczb wyżej]:
- tło użytkownika i system: 12–13 GB;
- klient gry: ok. 9 GB;
- jedna kompilacja z JUnit w 1 forku: ok. 5 GB (demon 3 GB i fork 3 GB, realnie mniej);
- pełny `test` (3 forki i demon): do 12 GB.

| Sytuacja | Co się mieści | Czego nie wolno |
|---|---|---|
| gametest działa | **1 lekki przebieg:** kompilacja, wybrane klasy JUnit z `-PtestForks=1`, `python tools/norms/table.py` i skrypty | pełny `test`, `fastTest` w 3 forkach, drugi klient, `runDatagen` razem z JUnit [S] |
| brak gametestu | **1 ciężki** (pełny `test` albo `fastTest`, 3 forki) **i 1 lekki** albo **2 przebiegi `fastTest -PtestForks=2`** | trzeci przebieg Gradle (ryzyko przekroczenia pamięci) |
| pomiar (bramka `StandCostTest` ABBA, `costTest`, A/B `load`, `stages` i jaskinie, przeloty FPS, `FaunaMspt` bez `-PtimingsReportOnly`) | **nic innego**: zero Gradle w torach, żadnych gier użytkownika, cisza GPU i CPU (warunek z „Stan po DR0”: CPU 6%, GPU 2%) | wszystko |

**Testy zależne od czasu.** W JUnit tylko `TreeShapePlanCostTest` sprawdza budżet czasu (tag `cost`, więc biegnie w `costTest`, w jednym forku, `mustRunAfter`). Pozostałe testy z `nanoTime` (`StandMapTest`, `TerrainLocalityTest`, `GridSearchTest` i inne) czas tylko wypisują. Zwykłe JUnit są więc odporne na tłok; zwalnia się tylko ściana czasu. W grze czas sprawdzają `HabitatsClientGameTest`, `FaunaTrials`, `BoarTrials`, `SquirrelTrials`, `JayTrials`, `FaunaMspt` i `FellingSamples`. Gdy maszyna nie jest spokojna, uruchamia się je z `-PtimingsReportOnly`. `determinism` i karta porównują bloki i liczby, więc tłok ich nie unieważnia, tylko wydłuża. Przy dużym tłoku grozi jednak przekroczenie `-PgametestStall=120` [S].

**Przebiegi, które muszą iść same:**
- bramka `StandCostTest` ABBA (§5.3, ok. 0,5 h);
- `costTest -PstandCostSet=all`;
- sesje A/B (4,5–5 h każda);
- przebieg kontrolny `load`;
- przeloty FPS;
- `FaunaMspt` jako werdykt;
- `performance` / `stages`.

Pełny `test` nie wymaga ciszy, ale z powodu RAM-u nie może iść obok gametestu.

## 3. Czasy testów (minuty)

Mediana z ostatnich przebiegów. Liczba w nawiasie to rozrzut.

| Przebieg | Minuty | Źródło |
|---|---|---|
| `fastTest` (3 forki) | **22–30** (22,4; 26,4; 27,8; 29,6; 23,5) | [Ź1] 2026-11-26 … 12-02 |
| pełny `tools/dev/run-tests test` | **39–50** (40,4; 42,9; 43,6; 50,5; 38,6) | [Ź1]; „Stan po DR0”: 2316 s i 3033 s [Ź3] |
| `run-tests --reuse` (to samo drzewo) | 0 | [Ź1] |
| wybrane klasy `stand` (`ForestIsolationTest` ok. 2 min od DR1, `StandCensusVerdictTest` 4 min i inne) | 4,5–7 (`dr1_j1` 6,7, `dr1_j2` 4,4) | [Ź2] |
| `checkArt` + lint | 3 | [Ź2] |
| `GoldenTerrainTest` sam | 0,5 | [Ź2] |
| `checkDatagen` (`runDatagen`, 4638 plików) | 2–4 | [S] |
| `costTest` (zestaw `all` / bramki, jeden przebieg) | 1,4 / 0,5 | [Ź2]; bramka ABBA ok. 30 min [Ź8] |
| **`slice -Psites=none` (karta norm)** | **31** (DR0: 31,4 i 31,3; przed BMśw/LMśw 22,7–23,5) | [Ź2] |
| karta jednego lasu (`-PnormsForests=…`) | 3,5 | [Ź2, Ź3] |
| **`determinism` bez paczki** | **30–36** (DR0 35,6, DR1 29,7; przed DR0 przy 12 obszarach 22–25) | [Ź2] |
| **`determinism` z C2ME** | **19–33** (DR0 19 i 32,6; PD1 16,6; OP 15–18) | [Ź2] |
| `determinism -PdeterminismSpawnMobs` | 24 | [Ź2] |
| `vanilla_forests` | 2–2,5 | [Ź2] |
| `habitats` | 21 | [Ź2] |
| `ecotones` | 6 | [Ź2] (11-20) |
| `present_day` | 4,5–6,5 | [Ź2] |
| `vegetation` | 7 | [Ź2] |
| `tatra` | 42 | [Ź2] (11-20) |
| `caves` / `cave_biomes` | 8,5 / 3,5 | [Ź2] |
| `ui` | 1,7 | [Ź2] |
| `probes` (render mixinów) | 3,5 | [Ź2] |
| `fauna -Psites=model` / `sound` / `habitats` / MSPT | 1,5 / 26 / 48 / 11 | [Ź2] |
| `fauna` pełny spis (census) | **276** (4 h 36 min) | [Ź2] |
| `performance`: przebieg kontrolny `load` (1 sesja, 2 rundy) | ok. 60 | [Ź8] |
| `performance`: A/B nr 1 (2 sesje: `load`, jaskinie, `stages`) | 540–600 | [Ź8] |

**Zestawy:**

| Zestaw | Minuty maszyny |
|---|---|
| „w trakcie kroku” drzewostanu (`fastTest`, klasy `stand`, `determinism`, karta jednego lasu) | 60–75 |
| „na koniec kroku” drzewostanu (pełny `test`, `determinism` bez paczki i z C2ME, karta, `vanilla_forests`, bramka ABBA) | **180–270** (DR0 ok. 4,5 h z powtórką [Ź3]) |
| przegląd przed wydaniem (§4) | ok. 360–390 |

## 4. Lekki reżim testów

**Zasada:** gametesty i pełny `test` uruchamia tylko tor integracji, na scalonym `main`. Tor kodu sprawdza swój krok tanio. Dowody, które zależą od świata, powstają raz na partię, a nie raz na krok.

| Kiedy | Co | Czas [S] |
|---|---|---|
| **Po kroku w torze** (worktree, bez okna gry) | kompilacja; `python tools/dev/test_plan.py <baza kroku>`, z tego **tylko JUnit**: wybrane klasy (`stand`, `vanilla_world`, `tatra`, `season`, `RegistrySnapshotTest`, `MixinTargetsTest`) i `checkArt`/lint, gdy krok dotyka `tools/art`; na koniec kroku `fastTest -PtestForks=2` przez `run-tests` (tylko w wolnym ciężkim slocie). Gametesty z planu tor zapisuje w `runs.md` jako zamówienie dla integracji. Wyjątek: krok, który wymaga liczby z gry do iteracji (np. karta jednego lasu 3,5 min), dostaje jeden krótki przebieg z kolejki z priorytetem | 15–35 min Gradle na krok |
| **W torze integracji co 2–3 kroki** (partia) | scalenie gałęzi torów w stałej kolejności (§5); `runDatagen` i `checkDatagen`; `RegistrySnapshotTest` (tylko dopisane linie); **jeden** pełny `run-tests test`; suma obszarów z `test_plan.py <main przed partią> --end`: `determinism` bez paczki (nowa referencja), z C2ME wobec niej, karta pełna albo dzielona po lasach partii, `vanilla_forests`, `habitats` tylko gdy partia zmienia świat poza lasem, `tatra` tylko przy obszarze `tatra`, `fauna -Psites=…` tylko przy obszarze `fauna`; bramka ABBA tylko, gdy partia ma krok z bramką (w ciszy); paczka `.mrpack` | 3–3,5 h maszyny |
| **Raz przed wydaniem** | pełny `test` 45; `determinism` bez paczki 35 i z C2ME 25 (i `SpawnMobs` 24, jeśli fauna się zmieniła); karta 31; `vanilla_forests` 2,5; `habitats` 21; `ecotones` 6; `present_day` 6,5; `vegetation` 7; `tatra` 42; `caves` 8,5 i `cave_biomes` 3,5; `ui` 1,7; `probes` 3,5; `fauna -Psites=habitats` 48 i `sound` 26; MSPT 11 (w ciszy); `costTest` z bramką 32; `checkDatagen`, `checkArt`, `checkSound` 6. **Razem ok. 6–6,5 h.** Pełny spis fauny (4,6 h) tylko wtedy, gdy 1.0 zmienia faunę. Do tego jedna sesja A/B 4,5–5 h w nocy, jeśli plan 1.0 wymaga werdyktu wydajności | 6–6,5 h (+ 5 h A/B) |

**Oszczędność:** partia 3 kroków drzewostanu z jednym zestawem końcowym kosztuje ok. 3,5 h zamiast ok. 9–12 h przy zestawie po każdym kroku [S z §3]. Ryzyko: błąd z kroku 1 wychodzi dopiero po scaleniu kroku 3. Ograniczają je dwie rzeczy. Po pierwsze tańsze dowody w torze: hasz planów (`StandPlanHashTest`), `ForestIsolationTest` i spis struktury (to JUnit). Po drugie zasada, że krok zmieniający generację wspólną dla wszystkich lasów (sól, kolejność rejestru, mixin generacji) idzie w partii sam.

**Kolejka jednego klienta gry (wąskie gardło)** [S, z Ź7 i Ź2]:
- 24 h minus gra użytkownika: wieczorem 1–3 h dziennie, zanotowane czekania 42–112 min, przerwania o 18:19, 20:15, 21:19, 16:14, a 11-20 także rano (Fortnite);
- minus przerwy między agentami (uruchamiacz na Sonnecie, czekanie na etap 2): ok. 20–30% czasu;
- minus straty przerwanych przebiegów: przerwany przebieg traci czas, który już upłynął (karta przerwana po 25 min to 25 min straty);
- wynik: **10–12 h maszyny dziennie**, a w dniu „wieczoru gry przed wydaniem” 7–9 h.

Pojemność na 7 dni: ok. 65–75 h. To mieści 2–3 partie dziennie po 3–3,5 h albo 1–2 partie i noc pomiaru.

Zasady kolejki:
- długie przebiegi (karta 31, `determinism` 30–36, `tatra` 42, A/B) w nocy i rano;
- wieczorem (17–23) tylko krótkie: `vanilla_forests`, `ui`, karta jednego lasu, `present_day`, JUnit; wtedy przerwanie przez grę kosztuje mało;
- pomiary tylko w nocy i tylko bez drugiej pracy (Unreal i qemu też obciążają maszynę).

## 5. Gorące pliki konfliktów i własność plików

**Najczęściej zmieniane pliki** (143 commity od 2026-11-01 [Ź5]):

| Plik | Commity | Rodzaj konfliktu |
|---|---|---|
| `docs/04-pionowy-wycinek.md` | 114 | dopisywanie na końcu sekcji i list (DP) |
| `docs/00-decyzje-do-podjecia.md` | 96 | nowe podsekcje G/H/I na końcu |
| `docs/BRIEF.md` | 83 | linie stanu |
| `ModLanguageProvider.java` (779 linii) i `src/main/generated/.../lang/{en_us,pl_pl}.json` | 30 / 29 | klucze dopisywane w tych samych miejscach |
| `DeterminismClientGameTest.java` | 26 | obszary, tryby |
| `docs/mapa-testow.md` / `tools/dev/test_plan.py` | 23 / 15 | wpisy mapy |
| `build.gradle` | 21 | flagi `-P…` |
| `src/test/resources/registry_snapshot.txt` (1956 linii) | 18 | dopisywanie na końcu (PW-11), kolejność rejestracji |
| `HabitatsClientGameTest.java` | 17 | |
| `ModVegetation.java` (1771 linii) / `ModBlockModels.java` | 16 / 16 | datagen bloków |
| `PolishForestsCommands.java` (1196 linii) | 14 | cele `find` |
| `VanillaForestsClientGameTest.java`, `TatraClientGameTest.java` | 14 / 13 | |
| `ForestNorms.java` (1174), `TreeStandFeature.java`, `ModBlocks.java` (733) | 11 / 11 / 10 | stałe enumów na końcu, rejestracja bloków |
| `src/main/generated/data/.../feature/*.json` | 10–11 | wynik datagenu |
| `ForestStandMap.java` (663) / `StandMap.java` (66) | 6 / 1 | rdzeń planera M3 |
| `docs/05-m3-drzewa.md` | (M3) | „Projekt/Stan po DRn” |

**Strategia:**
1. **Tylko tor integracji scala do `main`** (checkout `main` w głównym katalogu; dziś pracuje tam workflow DR1). Tory pracują na gałęziach `v1/<tor>` w osobnych worktree i pushują tylko je (bez force). Integracja: `git merge --no-ff v1/<tor>` w stałej kolejności, na przykład świat → bloki i grafika → interfejs i polecenia → wydanie (zasada ZW-11 „A przed B”). Każdy tor na początku kolejnego kroku robi `git merge main`; bez rebase, bo gałęzie są opublikowane.
2. **Pliki tylko integracji.** Tory ich nie edytują, tylko składają propozycję w `docs/research/v1/tory/<tor>/<krok>.md`: stan kroku, drobne wybory, wpisy mapy testów, linia BRIEF, zamówione gametesty. Integrator przenosi to do właściwych plików. Lista: `docs/BRIEF.md`, `docs/00` (I/H), `docs/06`, `docs/04` (lista DP), `docs/mapa-testow.md`, `tools/dev/test_plan.py`, `build.gradle`, `gradle.properties`, `src/test/resources/registry_snapshot.txt`, `CHANGELOG.md`, gametesty świata (`DeterminismClientGameTest`, `TerrainBlocks`, `HabitatsClientGameTest`, `VanillaForestsClientGameTest`).
3. **Pliki z jednym właścicielem w torach** (inne tory nie dotykają, a potrzebę zgłaszają w propozycji):

| Tor | Pliki |
|---|---|
| tor świata i drzew (M3) | `worldgen/tree/` (`StandMap`, `ForestStandMap`, `TreeShapePlan`), `worldgen/feature/` (`TreeStandFeature`), `worldgen/norms/` (`ForestNorms`, `ForestCensus`), testy `feature/plan/`, `stand_census_verdicts.txt`, `docs/05` |
| tor bloków i grafiki | `tools/art/`, `assets/` (tekstury i modele), `ModBlockModels`, `ModVegetation`, `ModBlockLoot`, `ModBlockTagProvider`, `src/client/`; dopisywanie w `ModBlocks` i `ModItems` **tylko w jego własnym bloku na końcu** (kolejność rejestracji: zob. pkt 5) |
| tor interfejsu i poleceń | `PolishForestsCommands`, `command/`, ekrany i konfiguracja, `ModLanguageProvider`. Inne tory zgłaszają klucze językowe jako listę `klucz → en_us / pl_pl` w propozycji; właściciel albo integrator je dopisuje |
| tor wydania (bez Gradle) | `docs/modrinth/`, `README.md`, `CREDITS.md`, `LICENSE*`, szkice changeloga (w propozycji) |

4. **Datagen przy scalaniu.** Plików `src/main/generated/**` nigdy nie scala się ręcznie. Przy konflikcie: `git checkout --ours -- src/main/generated`, potem `./gradlew runDatagen` i `checkDatagen`; wynik idzie w commicie scalenia. Tory nie commitują `src/main/generated`, chyba że krok tego wymaga (wtedy integrator i tak regeneruje).
5. **Migawka rejestru** (PW-11): tylko integracja, po scaleniu partii, przez `-PwriteRegistrySnapshot`. `git diff` migawki musi pokazywać tylko dopisane linie, z liczbą w opisie commita. Kolejność nowych bloków w jednej partii wynika z kolejności scalania torów. Przed wydaniem 1.0 to nieistotne dla starych światów, bo nowe identyfikatory dopisuje się na końcu. Po 1.0 kolejność jest zamrożona.
6. **Mały krok przygotowawczy integracji (dzień 0, opcja):** podzielić `ModLanguageProvider` na metody według obszarów, np. `addTrees()`, `addUi()`, `addFauna()`, bez zmiany wyniku: `checkDatagen` 0 różnic, a kolejność wpisów w JSON-ie jest sortowana przez generator, co trzeba sprawdzić. Konflikty kluczy schodzą wtedy z jednego miejsca do kilku. `ModBlocks` **nie dzielić** (kolejność rejestracji).
7. **Sole i enumy** (bez zmian): nowe stałe enumów tylko na końcu. Przy dwóch torach dopisujących do tego samego enuma (`ForestNorms.Forest`) integrator ustala kolejność według kolejności scalania. Enum ma jednego właściciela (tor świata), więc to rzadkie.

## 6. Przeróbka makerów na tory

**Stan dziś** [Ź9]:
- `make_p16.py` składa skrypt z prefiksu `make_p15.py` (`RULES`, `RUNGUARD`, `baseFor(root, branch)`, `commitsFor(branch)`) i pętli kroków;
- `step(tor, id, tier, task, reviewFocus, visualRole, runNote)` robi kolejno:
  1. `wykonanie-1` (Opus, high) zapisuje `handoff/<id>/runs.md`;
  2. `przebiegi` (Sonnet, medium) wykonuje runs.md ze strażnikiem;
  3. `wykonanie-2`;
  4. recenzje równolegle (`parallel`);
  5. do 2 rund `poprawki` i `ponowna-recenzja` (Sonnet);
  6. `eskalacja` (B3);
  7. `kontrola-git` (Sonnet, low);
- `pack(r)` po każdym kroku buduje `0.3.0-dev.N`.

Obiekt `tor` ma już `root` i `branch`. Wcześniej był `ROOTB` dla worktree fauny, więc **`step()` jest gotowy na wiele torów**. Dziś wszystko jest szeregowe.

**Zmiany** [S]:
1. **Tory jako jawne worktree, nie `isolation`.** Krok to 5–9 agentów, a każdy z nich musi widzieć ten sam worktree. `isolation` daje worktree na jednego agenta, więc nadaje się do zadań jednorazowych: badania, przepisy `tools/art` bez Gradle, szkice tekstów Modrinth. Agent przygotowania (Sonnet, low) robi `git worktree add "C:/Users/henke/Desktop/code/pl-v1-<tor>" -b v1/<tor> main`, opcjonalnie sparse-checkout bez `docs/wycinek` i `docs/m2`, a potem jeden po drugim pierwszy build (`compileJava compileTestJava`). Sprawdza wolne miejsce (≥ 15 GB zapasu). Worktree zostają po pracy; usunięcie tylko za zgodą użytkownika.
2. **Pętla toru:** `const LANES = [{ root, branch: 'v1/swiat', steps: [...] }, …]` i `await parallel(LANES.slice(0, MAXLANES).map(l => () => laneLoop(l)))`. `laneLoop` wywołuje `step()` dla kolejnych kroków. Eskalacja zatrzymuje tylko swój tor (`halted(l)` zamiast globalnego `halted()`).
3. **Wspólna kolejka maszyny.** W JS łańcuch obietnic jako mutex: `let machine = Promise.resolve(); const onMachine = f => (machine = machine.then(f, f))`. Przez `onMachine` idą agent `przebiegi` (gametesty, pełny `test`, pomiary) i integracja. Kolejka ma priorytety: krótkie zamówienia torów (karta jednego lasu) przed partią integracji, a pomiary tylko w oknie nocnym. Dla bezpieczeństwa także blokada plikowa niezależna od JS, bo agent sam uruchamia Bash. Proponowane narzędzie `tools/dev/slot` (`mkdir` w `%TEMP%/polishforests-slots/{machine,heavy1,heavy2}`): `run_gt.sh` bierze `machine`, `run-tests` z 3 forkami bierze `heavy*`, a przy zajętym `machine` czeka albo przechodzi na `-PtestForks=1`. Strażnik gry użytkownika zostaje bez zmian, w `run_gt.sh`.
4. **`step()` w torze bez gier.** Etap 1 w torze robi kod, JUnit i `runs.md`. Agent `przebiegi` uruchamia w worktree toru tylko JUnit i `checkArt` (lekki slot). Zamówienia gametestów trafiają do partii integracji. Gdy krok nie potrzebuje liczb z gry do iteracji, etapy 1 i 2 łączą się w jednego agenta (mniej tur i tokenów). Zostaje recenzja poprawności. Poprawki: 1 runda dla `low`, 2 dla `high`. Ponowna recenzja na Sonnecie.
5. **`integrate(batch)`** (Opus, high, w `main`, przez `onMachine`):
   - scalanie w stałej kolejności (§5) z regułami własności;
   - `runDatagen`, `checkDatagen` i migawka;
   - przeniesienie propozycji torów do docs;
   - suma `test_plan.py <main przed partią> --end`;
   - agent `przebiegi`;
   - jedna runda poprawek na `main` albo, przy błędzie w gałęzi, zwrot do toru (`git revert -m 1` scalenia, gdy już wypchnięte; nigdy reset ani force-push);
   - `pack()`;
   - `kontrola-git`.
6. **`pack()` tylko po integracji** (2–3 razy dziennie), z jednym licznikiem `packNo`, np. `1.0.0-rc.N` albo dalej `0.3.0-dev.N`, do decyzji w planie. Na koniec dnia zbiorcza lista „Do sprawdzenia w grze” z partii.
7. **Recenzje równolegle:** recenzja kroku N toru idzie razem z etapem 1 kroku N+1 tego samego toru (gałąź się nie zmienia, recenzent czyta `git diff base..<commit kroku N>`). Poprawki wchodzą jako osobne commity przed scaleniem do partii.
8. **Liczba agentów naraz** (limit silnika 10):

| Tryb | Tory kodu | Agenci naraz (szczyt / zwykle) | Kiedy |
|---|---|---|---|
| pełny | 3 tory kodu, integracja i 1 tor bez Gradle (wydanie) | 8–9 / 5–6 | gdy limity zużycia pozwalają; więcej nie ma sensu, bo kolejka maszyny (10–12 h dziennie, ok. 3,5 h na partię) sprawdzi najwyżej 6–9 kroków dziennie |
| **zalecany start** | **3 tory kodu i integracja** | **6–8 / 4–5** | tor: 1 wykonawca i 1 recenzent poprzedniego kroku; do tego integrator albo uruchamiacz |
| oszczędny | 2 tory i integracja | 4–5 / 3 | po pierwszym ostrzeżeniu o zużyciu albo gdy agent zwraca `null` |
| minimalny | 1 tor, integracja co 2 kroki | 2–3 / 2 | dzisiejszy przebieg, tylko z partiami |

Przejścia między trybami w skrypcie: `MAXLANES` jako parametr. Gdy dwa wywołania `agent()` z rzędu zwrócą `null` (limit, przerwanie), tor czeka (dłuższa przerwa), a `MAXLANES` spada o 1. Kroki toru, który się zatrzymał, przechodzą do kolejki pozostałych torów; kolejność kroków jest w `LANES[].steps`, więc można je przenieść.

9. **Koszt tokenów na krok:**
   - dziś: 6–9 agentów (wykonanie ×2, przebiegi, recenzja, poprawki ×≤2, ponowna recenzja ×≤2, kontrola-git, paczka);
   - po zmianie: 4–6 agentów (etapy połączone, paczka i pełne przebiegi przeniesione do partii) i ok. 3 agenci integracji na partię.

## 7. Ryzyka toru i testów

| Ryzyko | Skutek | Środek |
|---|---|---|
| partia wykrywa błąd późno | poprawka w kroku sprzed 2 kroków | tanie dowody JUnit w torze (hasz planów, izolacja, spis); krok zmieniający wspólną generację idzie w partii sam |
| RAM przy gametestach i JUnit naraz | przebieg zwalnia (pamięć wymiany), `gametestStall` | sloty `machine` i `heavy`; obok gry tylko `-PtestForks=1` |
| gra użytkownika przerywa długi przebieg | strata 20–35 min | długie przebiegi w nocy i rano; strażnik bez zmian; czekanie w raporcie |
| konflikty w `ModLanguageProvider`, `ModVegetation`, `PolishForestsCommands` | ręczne scalanie, błędy | właściciel pliku i propozycje kluczy; opcjonalny podział na metody (dzień 0) |
| rozjazd `src/main/generated` | czerwony `checkDatagen` | tylko regeneracja przy scaleniu |
| druga praca użytkownika (Unreal, emulator) w dzień | brak ciszy do pomiarów, mniej RAM | pomiary w nocy; `-PtimingsReportOnly` w dzień |
| nieznany limit zużycia | tory stają | tryby z §6 pkt 8, automatyczne zmniejszanie `MAXLANES` |
| równoległy workflow DR1 w `main` | integracja v1 koliduje z DR1 | integracja 1.0 startuje po zakończeniu bieżącego kroku DR1 (albo DR1 staje się torem świata v1 na gałęzi) |
