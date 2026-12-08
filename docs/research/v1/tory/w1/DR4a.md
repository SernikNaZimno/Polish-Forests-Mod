stan: zamknięty
commit: 4cc7355e6e2aeb2eee92ec1dd6c308e1377114c0

# Tor W1, krok DR4a: okno W1 w `determinism` (DP-208)

Propozycja toru W1 dla INT (plan `docs/06` §2.1, §3; `docs/05` DR4 „Etap 1 (najpierw zabezpieczenie)”). Plików tylko INT tor nie zmieniał; poniżej wpisy do przeniesienia.

- **commity kroku:** `6c586e8` (kod, test, propozycja), `4cc7355` (poprawka: brak okna W1 w referencji z innego zestawu modów to ostrzeżenie); partia scala je oba
- **baza kroku:** `3144ab4` (`main` z DR1 po `git merge origin/main`)
- **gałąź:** `v1/w1`

## Stan po DR4a

Zrobione (tylko kod gametestu i testu jednostkowego, drzewa i świat bez zmian):

- `DeterminismClientGameTest`: po światach „Polska” piąty zestaw pięciu światów typu „Default + Polish Forests” (W1) z 4 oknami 8 × 8 chunków. Klucze okien `w1 default <i>`, nazwy `forest_edge`, `plains`, `meadow`, `grove`. Każde porównanie jak w obszarach „Polska”: teren przed FEATURES dokładnie we wszystkich 5 światach, dekoracja stałej kolejności dokładnie, kolejność swobodna i odwrócona z limitami udziału, porównanie z referencją (ten sam zestaw modów dokładnie, drugi zestaw raport J1-q). Pętla świata wydzielona do `worldSet` (rekord `WorldSet`); obszary „Polska” liczą się i zapisują dokładnie tak jak przedtem (te same klucze, ta sama kolejność linii i obszarów w pliku blok po bloku).
- Nowa klasa `gametest/W1Windows` (czysta Java): tabela okien, wyszukiwanie z odstępem i ponowieniami, klucze. Okna szuka w każdym świecie wyszukiwanie `/locate biome` (`BiomeSource.findClosestBiome3d`, promień 6400, krok 32/64) w **owiniętym źródle wanilii** (`VanillaForestsBiomeSource.source()`), więc późniejsza zmiana tego, czym mod zastępuje biom wanilii (np. `grove`), okien nie przesuwa. Narożniki idą do pliku haszy jako linie `w1window w1 default <i> <x>,<z>`, każdy świat musi znaleźć te same, a wobec referencji, która je ma, muszą się zgadzać (inaczej porażka z prośbą o nową referencję).
- Strefy okien W1 (`stepzone`, `w1Zones`): `F` biom moda, `W` biom wanilii zmieniany przez DR4-lite (`plains`, `sunflower_plains`, `meadow`, `grove`), w zasięgu `STEP_REACH` od `W`: `f` w lesie moda i `E` poza nim, `B` w zasięgu lasu, `.` reszta. Raport różnic według stref W1 przy porównaniu z referencją.
- Nowa flaga `polishforests.determinism.stepW1` (dla DR4-lite): wobec referencji tego samego zestawu modów kolumny dekoracji okien W1 mogą się różnić tylko w strefach `W`, `E`, `f`; teren okien i wszystkie obszary „Polska” dalej dokładnie. Wymaga linii w `build.gradle` (niżej).
- `-Pscales=w1` uruchamia same okna W1 (istniejąca flaga `-Pscales`, bez zmian w `build.gradle`); pusty `-Pscales` uruchamia „Polska” i W1.
- `select` szuka presetu odporny na wpis listy bez presetu (`e.preset() != null`, jak w `VanillaForestsClientGameTest`).
- Test jednostkowy `W1WindowsTest` (8 testów): tabela okien wobec `VanillaForests` (okno lasu na biomach zastępowanych grądem, pozostałe w `CHANGED`), klucze nie kolidują z „Polska” ani z `TerrainBlocks.KNOWN_TERRAIN`, centrowanie, ponowienia, odstęp okien przy najgorszym przypadku (wszystkie biomy w jednym miejscu), determinizm wyszukiwania, porażka z nazwą okna przy braku biomu.

Odstępstwa: brak. Pomiarów brak (lekki reżim V1-3). Czas dodany do pełnego `determinism`: 5 światów W1 i 4 okna wobec 4 × 5 światów i 17 obszarów „Polska”, szacunek [S] +6–10% czasu przebiegu (ok. +2–5 min).

## Drobne wybory (do `docs/00` I, termin CP-1.0-1)

| Id | Wybór | Uzasadnienie |
|---|---|---|
| DR4a-a | Okna W1 znajdowane w grze wyszukiwaniem biomu wanilii (źródło owinięte), nie stałe w kodzie; narożniki zapisywane w liniach `w1window` i sprawdzane wobec referencji | stałych dla W1 nie da się policzyć bez gry (teren i biomy wanilii); wyszukiwanie jest czystą funkcją ziarna, a źródło owinięte nie zależy od zamian moda |
| DR4a-b | 4 okna: `forest_edge` (`forest`, `flower_forest` → grąd moda), `plains` (`plains`, `sunflower_plains`), `meadow`, `grove`; początki szukania (0, 0), (3072, 0), (0, 3072), (−3072, 0); odstęp ≥ 5 chunków, do 8 ponowień z początkiem przesuniętym o 1024 bloki (wsch., płd., zach., płn., potem dwa razy dalej) | najbliższe miejsce biomu leży na jego brzegu, więc okno wyśrodkowane na trafieniu łapie brzeg lasu i to, co za nim; trzy okna to biomy DR4-lite |
| DR4a-c | Okna W1 biegną po „Polska”, także w domyślnym przebiegu `determinism` | plik blok po bloku czytany po kolei: referencja sprzed DR4a dalej pasuje obszar po obszarze, a W1 bez wpisu w referencji (także w oknie powierzchni przy referencji z innego zestawu modów) daje tylko ostrzeżenie |
| DR4a-d | W oknach W1 runo z dala od obiektów (`FLOOR_FREE`) w kolejności swobodnej i odwróconej liczy się do limitu udziału zamiast limitu 0 (raport według rodzaju zostaje) | dekorację robią tam cechy wanilii, których płaty traw i kwiatów sięgają do 7 bloków w sąsiednie chunki i zajmują wolne miejsca w kolejności chunków (jak w wanilii); własne runo moda w lasach W1 idzie tą samą ścieżką co w „Polska”, gdzie limit 0 zostaje |
| DR4a-e | Bez wpisów `TerrainBlocks.KNOWN_TERRAIN` dla W1 | dopisze INT po pierwszym porównaniu z C2ME, jeśli teren wanilii z C2ME przekroczy 16 bloków J1-q |
| DR4a-f | `-PdeterminismStepW1` (strefy `W`, `E`, `f`) i strefy W1 w `-PdeterminismStepZones` (KF-3: tylko `.` dokładnie) | DR4-lite zmienia dekorację równin, łąk i `grove`, a jego kryterium to teren okien i „Polska” bez zmian |

## Do przeniesienia przez INT

**`build.gradle`** (w bloku `runClientGameTest`, po `determinismSpawnMobs`):

```groovy
	// Step DR4a (docs/06, DP-208): -PdeterminismStepW1 lets the decorated columns of the W1 windows differ from a reference
	// of the same mod set only on the plains, meadows and groves and in their reach (DR4-lite); the terrain of the windows
	// and every area of "Poland" stay exact. -Pscales=w1 runs only the W1 windows.
	if (project.hasProperty('determinismStepW1')) {
		jvmArgs '-Dpolishforests.determinism.stepW1=true'
	}
```

**`docs/mapa-testow.md`** (pkt 3, dopisek): od DR4a `determinism` ma też okna W1 („Default + Polish Forests”, 4 okna `w1 default <i>`, `W1Windows`, szukane w grze wyszukiwaniem biomu wanilii, linie `w1window`); `-Pscales=w1` uruchamia same okna W1; referencja sprzed DR4a nie ma wpisów W1 (ostrzeżenie, bez porażki); zmianę dekoracji równin, łąk i `grove` sprawdza `-PdeterminismStepW1`. Zmiana w `W1Windows`, `worldgen/vanilla/*` albo mixinach W1 wybiera `W1WindowsTest` i gametest `determinism -Pscales=w1` (z referencją W1).

**`tools/dev/test_plan.py`**: obszar `gametest_code` już wypisuje `compileGametestJava` dla zmian w `DeterminismClientGameTest` i `W1Windows`; proponowany dopisek dla obszaru `vanilla` (zmiany `worldgen/vanilla/*`, `ChunkGeneratorVanillaForestsMixin`, `VanillaForests*`): gametest `determinism -Pscales=w1 -PdeterminismReference=<referencja W1>/plain.txt` obok `vanilla_forests`.

**Linia BRIEF:** DR4a (tor W1): okno W1 w `determinism` (4 okna „Default + Polish Forests” szukane biomem wanilii, `-Pscales=w1`, `-PdeterminismStepW1`), referencja okna z P1 na `main` z DR1; DP-208 zamknięty.

**Lista porządkowa (`docs/04`):** DP-208 zamknięty przez DR4a (okna bloków typu „Default + Polish Forests” w `determinism`).

## Zamówione gametesty (kolejka INT, partia P1, na `main` z DR1 i scalonym DR4a, przed zmianą drzew W1)

Strażnik gry przed każdym przebiegiem; slot `machine`; na tej maszynie z `-PgametestStall=120`.

1. Referencja okna W1 bez paczki (to może być zwykły przebieg `determinism` P1; okna W1 są w nim domyślnie):
   ```
   bash ".../slot.sh" run machine -- ./gradlew runClientGameTest -Pgametest=determinism -PgametestStall=120 -PdeterminismReference=<referencja „Polska” z DR1>/plain.txt
   ```
   Oczekiwane: EXIT 0; w logu `[determinism] w1 default window <nazwa>: corner <x> <z>` dla 4 okien, linie `w1 default / <okno>, fixed order …` z 0 różnic terenu i dekoracji, ostrzeżenia „reference … has no entry w1window …” (referencja sprzed DR4a). Skopiować `build/determinism/plain.txt` i `plain_terrain.txt.gz` do `handoff/P1/determinism_w1/` (referencja W1 dla DR4-lite).
2. To samo z C2ME wobec referencji z pkt 1:
   ```
   bash ".../slot.sh" run machine -- ./gradlew runClientGameTest -Pgametest=determinism -Poptimization -PgametestStall=120 -PdeterminismReference=<handoff/P1/determinism_w1>/plain.txt
   ```
   Oczekiwane: raport zestawów modów także dla `w1 default <i>` (teren w limicie J1-q albo nowy wpis `KNOWN_TERRAIN`, DR4a-e); linie `w1window … as in the reference`. Skopiować `optimization.txt` i `optimization_terrain.txt.gz` do tego samego katalogu.
3. (opcjonalnie, szybki dowód samego okna, ok. 1/15 czasu) `-Pgametest=determinism -Pscales=w1 -PdeterminismReference=<handoff/P1/determinism_w1>/plain.txt`: wszystkie linie `w1 …` identyczne.

Ryzyka do obejrzenia w wyniku P1: udział różnic kolejności swobodnej w oknach W1 wobec limitu 0,5% bez paczki (wanilia ma drzewa na granicach chunków; w „Polska” obserwowano 0,001%); teren W1 z C2ME wobec 16 bloków. Przekroczenie to nie usterka DR4a, tylko liczba do decyzji INT (limit albo wpis znanego terenu).

## Testy (lekki reżim V1-3)

- `test_plan.py 3144ab4`: obszary `unit` i `gametest_code` → `compileGametestJava`, `W1WindowsTest`, `PerformanceThresholdsTest` (plus `DeterminismWindowsTest` jako sąsiad okien „Polska”); na koniec `fastTest -PtestForks=2` przez `run-tests` (slot heavy). Bez gametestów i bez pełnego `run-tests test` (V1-3 a); gametesty zamówione wyżej.
- Wpisy mapy testów: zob. „Do przeniesienia przez INT”.

## Do sprawdzenia w grze

Krok nie zmienia niczego widocznego (sam kod gametestu). Opcjonalnie sprawdzić, że okna leżą na właściwych biomach: nowy świat „Default + Polish Forests”, `/polishforests find biome oak_hornbeam_forest`, `/polishforests find biome plains`, `/polishforests find biome meadow`, `/polishforests find biome grove` (współrzędne zbliżone do narożników okien z logu `w1window`).

## Projekt DR4-lite (szkic do `docs/05`, INT przenosi)

**Cel:** w świecie W1 równiny i łąki mają drzewa planera (formy `SOLITARY` i kępy jak F7) zamiast drzew wanilii; `grove` według decyzji (domyślnie świerczyna); mocniejsze kryterium pni w `vanilla_forests` (DP-125); biom powierzchni na wysokich szczytach (DP-120); przebieg kontrolny 2 miejsc W1. Bez 10 brakujących lasów, bez podmiany biomów nieleśnych i bez zasięgu H (1.1).

**Etap 1 (dzień 2):**
1. **Filtr drzew wanilii** (nowy mixin `ChunkGeneratorVanillaTreesMixin` albo `@WrapOperation` w istniejącym `ChunkGeneratorVanillaForestsMixin`): w `applyBiomeDecoration` pominąć umieszczone cechy `minecraft:trees_plains` (`plains` i `sunflower_plains`) i `minecraft:trees_meadow` tylko przy źródle `VanillaForestsBiomeSource`. Ziarno cech wanilii to `setFeatureSeed(decorationSeed, index, step)`, więc pominięcie cechy nie przesuwa losowania pozostałych: reszta dekoracji wanilii i teren bez zmian (dowód: `determinism -Pscales=w1 -PdeterminismStepW1`). Nie przez `BiomeModifications` Fabrica (zmieniłoby też zwykły świat Default z modem).
2. **Drzewa planera na równinach i łąkach:** w `VanillaForestWorld` kolumny `plains`, `sunflower_plains`, `meadow` dostają kod siedliska łąki świeżej (`HAY_MEADOW`, reguły drzew F7 `SOLITARY` i kępy) zamiast kodu obcego, ale z maską „tylko drzewa” (runo, mchy, martwe drewno i fauna moda tam nie stają; trawy i kwiaty wanilii zostają). Do wyboru przy projekcie etapu: (i) nowy bit maski w `ChunkHabitats` (obok `blocked`) czytany przez cechy runa, (ii) osobny przebieg `TreeStandFeature` tylko dla drzew poza lasem w W1. Gęstość jak F7 na łąkach świeżych (drobny wybór, liczby z `vanilla_forests` P1). Wsie: drzewa nie stają w zasięgu elementów struktur (`pieceDistance`, jak dziś w lasach W1).
3. Liczby z `vanilla_forests` P1 (priorytet 1 po P1) jako baza gęstości.

**Etap 2 (dzień 3):**
4. **`grove`:** decyzja domyślna „zamienić na świerczynę”. Uwaga: zamiana w źródle biomów (z `KEPT` do `REPLACEMENTS` → `MONTANE_SPRUCE_FOREST`) zmienia biom widziany przez reguły powierzchni wanilii (`grove` ma własną pokrywę ze śniegu i śniegu sypkiego), więc teren okna `grove` się zmieni; kryterium DR4 dopuszcza to tylko jako „świadomie zastąpione”, opisane w raporcie, a `-PdeterminismStepW1` dziś wymaga terenu bez zmian. Wariant bezpieczniejszy dla terenu: biom zostaje, filtr pomija `minecraft:trees_grove`, a świerki planera stają jak w pkt 2 (kod świerczyny górskiej z maską „tylko drzewa”). Wybór przy projekcie etapu 2 (drobny wybór do CP-1.0-1).
5. **DP-125:** w `VanillaForestsClientGameTest.area` dolna granica pni na las, ≥ 30 na 1000 kolumn lasu (zmierzone 76,5 i 90,2), plus nowe: 0 kłód wanilii jako pni na równinach i łąkach poza strukturami.
6. **DP-120:** `VanillaForestWorld.surfaceBiome` próbkuje na wysokości z `getBaseHeight` (albo na maks. wysokości świata) zamiast stałego Y 256; koszt sondy w raporcie.
7. **`ForestPerformance`:** 2 miejsca W1 (raport, M3-19), przebieg kontrolny wobec Default bez moda.

**Pliki:** `worldgen/vanilla/VanillaForests`, `VanillaForestWorld`, mixin filtra, własny blok na końcu `ModVegetation` (jeśli reguły drzew W1 idą przez dane), `VanillaForestsClientGameTest`, `ForestPerformance`, `W1Windows`/`W1WindowsTest` przy zmianie stref; klucze językowe tylko w swoim bloku.

**Testy (lekki reżim; gametesty w kolejce INT, P3):** `VanillaForestsTest`, `W1WindowsTest`, nowe testy filtra i maski; gametesty: `vanilla_forests`, `determinism -Pscales=w1 -PdeterminismStepW1 -PdeterminismReference=<handoff/P1/determinism_w1>/plain.txt` (teren okien i strefy `.`/`F`/`B` bez różnic), pełny `determinism` „Polska” 0 różnic.

**Ukończony, gdy:** 0 kłód wanilii jako pni na równinach i łąkach poza strukturami (`vanilla_forests`); drzewa planera na równinach i łąkach w liczbie z drobnego wyboru; teren okien W1 bez różnic wobec referencji P1 (poza oknem `grove`, jeśli wybrano zamianę biomu, z opisem); „Polska” 0 różnic; DP-120 i DP-125 zamknięte.

**Do sprawdzenia w grze (DR4-lite):** nowy świat „Default + Polish Forests”: `/polishforests find biome plains` (samotne drzewa planera zamiast dębów wanilii), `/polishforests find biome meadow`, `/polishforests find biome oak_hornbeam_forest` (brzeg lasu bez wanilijnych dębów), `/polishforests find biome grove` (świerczyna), wieś na równinie bez drzew w środku zabudowy.

**Dni:** 1,5–2 (z 2,5–3 pełnego DR4). **Tier:** high (mixin dekoracji, brak złotego testu W1).

## Wyniki

- Slot light (`compileGametestJava`, `test --tests *W1WindowsTest* *DeterminismWindowsTest* *PerformanceThresholdsTest* -PtestForks=1`): kompilacja OK; `W1WindowsTest` 8/8, `DeterminismWindowsTest` 2 + 1 pominięty (tryb `find`).
- Slot heavy, `tools/dev/run-tests fastTest -PtestForks=2` (drzewo `879494a1dcf7`, 1946 s): 658 testów, 655 zielonych, 8 pominiętych, **3 czerwone tylko z powodu środowiska**: `PerformanceThresholdsTest` czyta `docs/wycinek/f7/ab_f7.md`, a worktree `pl-v1-w1` ma sparse checkout z wyłączonym `/docs/wycinek/` (`NoSuchFileException`). Z plikiem chwilowo przywróconym z `HEAD` (i usuniętym po teście) `PerformanceThresholdsTest` 4/4 + 3 pominięte, PASS. Krok nie dotyka ani tego testu, ani jego pliku. Propozycja dla INT: w worktree torów dopuścić `docs/wycinek/f7/` w sparse checkout albo pominąć ten test w lekkim reżimie torów.
- Czekanie: kod napisany 22:52–23:05 (dzień 0); Gradle w torach zakazany w nocy do paczki DR1, `sprawdz/DR1.md` pojawił się o 03:22 (ok. 4 h 15 min czekania). Potem `git merge origin/main` (DR1, `3144ab4`, konflikt w `DeterminismClientGameTest` z `STEP_STANDS` rozwiązany ponownym nałożeniem zmian DR4a na wersję z DR1). Gra użytkownika: strażnik przed każdym przebiegiem i co 45 s w trakcie `fastTest`, 0 min czekania.

## Otwarte sprawy

- Pierwszy przebieg P1 pokaże liczby kolumn W/F w oknach W1 (patrz drobne 3); decyzja INT o limicie lub wpisie `KNOWN_TERRAIN` po porównaniu z C2ME.
- Sparse checkout worktree torów bez `/docs/wycinek/` (opis w Wynikach).

## Problemy blokujące

[]

## Drobne do kroku porządkowego

1. `DeterminismClientGameTest` ok. linii 338: `exactFloor = !set.w1()` rozluźnia limit `FLOOR_FREE` (0) w całym oknie W1, także w strefie `F` (własny las moda), a DR4a-d mówi, że tam limit 0 zostaje. Poprawka: zostawić limit 0 dla kolumn `F` stref W1 (przekazać strefę do `compare`) albo poprawić brzmienie DR4a-d.
2. `DeterminismClientGameTest` ok. linii 1270: `TerrainBlocks.known` i `terrainLimit` dostają `AREA_NAMES` (nazwy „Polska”) dla każdego klucza, także W1; wpis W1 w `KNOWN_TERRAIN` (DR4a-e) nigdy by nie zadziałał, a „w1 default 0” rozwiązuje się do `AREA_NAMES[0]`. Poprawka: przy `W1Windows.isW1(areaKey)` przekazać `W1Windows.NAMES`, albo opisać, że wpis W1 wymaga tej zmiany.
3. `W1Windows` ok. linii 45: nic nie sprawdza, że znalezione okno naprawdę zawiera swój biom na powierzchni (`findClosestBiome3d` szuka na wszystkich Y od 64; gdy (0,0) leży w lesie, `forest_edge` może nie mieć brzegu). Strażnik DR4-lite mógłby przejść bez sprawdzenia. Poprawka: po `w1Zones` w świecie 1 zalogować liczbę kolumn W lub F w każdym oknie i ostrzec/porazić poniżej np. 5% okna.
