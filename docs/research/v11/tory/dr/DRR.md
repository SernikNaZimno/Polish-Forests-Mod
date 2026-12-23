stan: zamknięty
commit: c2621f1e46e3cf2d5870fd524f0a7d10dd4a2a69

Zamknięty w torze; werdykt kosztu ≤ 0,90 daje bramka nocna u INT (w dzień tylko wskaźnik). Kod gry: `8969a367` (WIP `095ea840`, `325ba8dd`), poprawka gametestu `0a3fa12a`; gałąź `v11/dr`.

# Tor DR, krok DR-R (OP3): szybszy kształt drzewa bez zmiany świata

Propozycja toru DR dla INT (plan 1.1, `docs/05` §3 DR-R). Plików tylko INT tor nie zmieniał; poniżej wpisy do przeniesienia.

- **baza kroku:** `7da27825` (`main` po A/B nr 1); worktree bazy do ABBA: `pl-pre-drr` (odłączony, z zestawem miejsc `norm` w `StandCostHarness`)
- **gałąź:** `v11/dr`
- **świat:** bez zmian. Gęstości, kształty, sole i kolejność losowań nietknięte; hasze planów i złote pliki przechodzą z niezmienionymi wartościami.

## Wynik (wskaźnik dzienny, werdykt w nocy)

`costTest` ABBA wobec bazy, 2 rundy × 15 przebiegów, `-PtimingsReportOnly`, w dzień przy pracującym drugim torze. Hasze planów równe w każdej rundzie i każdym miejscu.

| miejsce (zestaw `gate`) | baza ms/chunk | krok | iloraz par rund |
|---|---|---|---|
| REAL lowland_beech_1 | 2,111 | 1,164 | 0,552 [0,548–0,556] |
| REAL oak_hornbeam_1 | 2,133 | 1,198 | 0,562 [0,556–0,567] |
| REAL alder_carr_1 | 1,561 | 0,946 | 0,606 [0,602–0,610] |
| REAL montane_spruce_1 | 1,956 | 1,192 | 0,609 [0,607–0,612] |
| GAMEPLAY lowland_beech_1 | 1,522 | 0,841 | 0,553 [0,544–0,562] |
| GAMEPLAY oak_hornbeam_1 | 2,120 | 1,291 | 0,609 [0,605–0,612] |
| GAMEPLAY alder_carr_1 | 1,423 | 0,871 | 0,612 [0,599–0,625] |
| GAMEPLAY montane_spruce_1 | 1,861 | 1,188 | 0,638 [0,632–0,644] |
| **wszystkie** | **1,881** | **1,082** | **0,576 [0,559–0,592]** |

Cel ≤ 0,90 osiągnięty z dużym zapasem według wskaźnika dziennego; ok. −0,8 ms na chunk w uprzęży. Zestaw `norm` (cztery miejsca reguły DR-R): 0,504 [0,419–0,589], ale rundy bazy różniły się między sobą o ok. 30% (3,84 i 2,92 ms), więc tej liczby nie używać. Zysk w grze **nie jest zmierzony**: uprząż nie ma `WorldGenRegion`, a przeliczenie na normę daje dopiero sesja `load`.

| część (średnia miejsc `gate`) | baza ms | krok ms |
|---|---|---|
| planer drzewa | 1,14 | 0,53 |
| terytoria koron | 0,31 | 0,25 |
| korzenie | 0,20 | 0,13 |
| zapis bloków (uprząż) | 0,08 | 0,08 |
| plan drzewostanu | 0,08 | 0,08 |

## Profil: co ile kosztuje (JFR, cztery miejsca `norm`)

Udział próbek w koszcie drzewostanu; przed: 1825 próbek przy medianie 1,718 ms na chunk, po: 1396 próbek przy 1,175 ms. Przebiegi z różnych godzin, więc ms (udział × mediana przebiegu) tylko orientacyjnie. Wiersze wcięte zawierają się w wyższych, a wywołania wspólne (`provableTrees`, `stand`) liczą się w kilku miejscach.

| miejsce w kodzie | przed % | ok. ms | po % | ok. ms |
|---|---|---|---|---|
| `TreeShapePlan.plan` | 59,5 | 1,02 | 42,8 | 0,50 |
| – `columns` | 22,5 | 0,39 | 12,4 | 0,15 |
| – – powierzchnie podziału (`floorCap`) | 11,2 | 0,19 | 7,1 | 0,08 |
| – – otwarty teren (`openLand`) | 4,5 | 0,08 | 3,5 | 0,04 |
| – liście (`foliage`; `cluster` z `hollowAt`) | 12,1 | 0,21 | 10,5 | 0,12 |
| – `distances` | 6,7 | 0,12 | 1,7 | 0,02 |
| – szkielet | 6,0 | 0,10 | 5,9 | 0,07 |
| – `dropBareBranches` (`countLeaves`) | 4,0 | 0,07 | 2,7 | 0,03 |
| – `voxelize` | 2,2 | 0,04 | 2,2 | 0,03 |
| `CrownTerritories.territory` | 17,6 | 0,30 | 24,9 | 0,29 |
| – wolne miejsca (`StandVacancies`) | 11,8 | 0,20 | 15,1 | 0,18 |
| `Ecotone.provableTrees` (wszystkie wywołania) | 11,8 | 0,20 | 11,2 | 0,13 |
| `ForestStandMap.stand` (wszystkie wywołania) | 9,2 | 0,16 | 5,9 | 0,07 |
| `RootPlan.plan` | 8,9 | 0,15 | 10,7 | 0,13 |
| zapis bloków uprzęży | 4,3 | 0,07 | 6,8 | 0,08 |

## Co zmienione

**Planer (`TreeShapePlan`).**
- Siatka drzewa to wiersze bitów wzdłuż z (jeden `long` na wiersz, margines wokół pudełka) zamiast czterech tablic po 52 tys. komórek. Sąsiedzi, wolne komórki, liście wokół drewna i dozwolone kolumny to operacje na całych wierszach.
- `columns` odwiedza tylko kolumny terytorium; zasięg korony według azymutu liczony tylko dla drzew skraju (nikt inny go nie czyta).
- `cluster` bierze wolne komórki z masek, części równania elipsoidy wspólne dla wiersza liczy raz, a hasz komórki losuje tylko tam, gdzie może rozstrzygnąć.
- `countLeaves` i `distances` na bitach; `distances` kończy, gdy wszystkie liście mają odległość.
- Powierzchnie podziału prosto ze wspólnej pamięci `SplitMemo` (pamięć wątku z O1 usunięta), sinusy pnia i gałęzi oraz potęga modelu rur raz.

**Ta sama ścieżka drzewa (te same zasady).**
- `ForestStandMap`: kafel 4 × 4 kolumn dostatecznie daleko od granicy ma jedno wydzielenie (oszacowanie Lipschitza meandra w Javadoc, `POINT_SLOPE` 3,6); w całości rozstrzygnięte 73% kafli w REAL i 63% w GAMEPLAY.
- `CrownTerritories`: tylko chunki i kandydaci w odległości, w której para może mieć znaczenie; miejsce kandydata szukane połowieniem.
- `Ecotone.provableTrees`: bez przeszukiwania, gdy wszystkie czytane komórki mają jeden kod; fakty par z pamięci regionu; pas mieszania pominięty, gdy żaden inny las nie ma tam udziału.
- `RootPlan`: kandydaci sortowani jako liczby, rodzaj kandydata pytany tylko, gdy rozstrzyga.
- `ProceduralTreeFeature.writeCounted`: stany liści raz na odległość (tylko w grze, uprząż tego nie mierzy).

Wielowątkowość: bufory robocze są na wątek i czyszczone na początku każdego planu; nowa pamięć wspólna (kafle wydzieleń) należy do mapy jednego świata i trzyma niezmienne wpisy czystej funkcji.

## Dowód tożsamości

Stary kod zostaje w `src/test` jako wyrocznia; nowy porównany z nim na losowych wejściach.

| test | porównane | tryb |
|---|---|---|
| `TreeShapePlanDrrTest` | 30 001 drzew blok w blok (w tym 12 272 ze skrajem i 800 stłumionych; 21 gatunków, 8 form, 3 klasy wieku, obie skale, stoki, woda, wycięte terytoria), co trzecie jeszcze raz z wielu wątków | `slow`; 3 752 drzewa w `fastTest` |
| `CrownTerritoriesDrrTest` | 6 033 terytoria (2 463 ze skrajem) | `fastTest` |
| `RootPlanDrrTest` | 6 032 systemy korzeni | `fastTest` |
| `EcotoneProvableDrrTest` | 1 492 992 kolumny, także nieudowodnione | `fastTest` |
| `StandMapCacheTest.tilesAsTheirColumns` | 1 382 400 kolumn, 3 ziarna, k 1, 0,5 i 0,25 | `fastTest` |

Martwe drewno nie ma osobnej wyroczni: `DeadwoodPlan` jest bez zmian, a żądania, które wysyła do planera (jednolita mapa, bez terytorium), są wśród drzew `TreeShapePlanDrrTest`. `writeCounted` nie ma wyroczni w JUnit; sprawdza go `determinism`.

## Testy

- klasy z `test_plan.py 7da27825` (obszary `stand` i `vanilla_world`) i klasy pamięci, map i planera (light): 43 klasy, 188 testów, 0 porażek, 1 pominięty (narzędzie `findWindows`); w tym `StandPlanHashTest`, `TreeShapePlanTest`, `GoldenTerrainTest`, `TerritoryRowsOp2Test`, `StandMemoOp2Test`, `ForestIsolationTest` z niezmienionymi wartościami; `compileGametestJava` przechodzi;
- `StandCensusVerdictTest` (light, osobno): 1 test, zielony;
- `fastTest -PtestForks=2` przez `run-tests` (heavy, 37 min, na `8969a367`): 781 testów, 9 pominiętych, 3 porażki, wszystkie w `PerformanceThresholdsTest` (`docs/wycinek/f7/ab_f7.md` brak w sparse checkout; znany skutek, INT sprawdza w głównym repo);
- gametesty: etap 2, niżej; `fastTest` powtórzony na `0a3fa12a` (heavy, 35 min): 781 testów, 9 pominiętych, te same 3 porażki `PerformanceThresholdsTest`.

## Etap 2: `determinism` w grze

Referencja: pełny przebieg Q4 (`INT/Q4/determinism/plain.txt`), bez paczki. `terrain` identyczny i świat 1 = świat 2 we wszystkich oknach każdego przebiegu.

| przebieg | okna × tryby | czas Gradle | `decorated` wobec referencji |
|---|---|---|---|
| REAL: lowland_beech, oak_hornbeam, fresh_pine, alder_carr | 4 × N, D | 11 min 37 s | 0 różnic |
| GAMEPLAY: te same | 4 × N, D | 9 min 26 s | 0 różnic |
| GAMEPLAY: montane_spruce, upland_fir, floodplain, bog_woodland | 4 × N | 6 min 02 s | 0 w trzech oknach; `bog_woodland`: 3 z 16384 kolumn |
| GAMEPLAY: bog_woodland po poprawce zawężania (z oak_hornbeam) | 2 × N | 5 min 06 s | **0 różnic** |

Różnica w `bog_woodland` była skutkiem zawężenia przebiegu, nie kodu kroku. Okno `oak_hornbeam` GAMEPLAY leży 3 chunki na zachód od `bog_woodland` i w pełnym przebiegu powstaje przed nim, a chunki dekorowane wokół niego sięgają brzegu boru. Bez niego stała kolejność na tym brzegu jest inna; trzy różne kolumny leżały właśnie na zachodnim brzegu okna (x −1680 i −1679, z 839–840), pod oknem powierzchniowym. Ten sam kod gry z oknem `oak_hornbeam` daje 0 różnic. Poprawka w gameteście: `-Psites` dobiera wcześniejsze okno leżące bliżej niż 6 chunków od wybranego (dziś tylko ta jedna para) i pisze o tym w logu.

Zmianę stanów liści w `writeCounted`, bez wyroczni w JUnit, sprawdzają właśnie te przebiegi. Niesprawdzone w etapie 2: tryb D czterech dodatkowych lasów, pozostałe okna, świat W1 i C2ME (partia INT).

Czekanie na grę użytkownika: 0 min.

## Drobne wybory

- **DRR-a:** pamięć powierzchni podziału na wątek (O1) usunięta zamiast przyspieszana: przy wspólnej `SplitMemo` była dodatkowym haszem, a dla map tworzonych na żądanie czyszczono ją przy każdym drzewie.
- **DRR-b:** zakres szerszy niż cztery metody z planu (terytoria, korzenie, kody drzew, mapa wydzieleń), bo profil pokazał tam ok. 40% kosztu.
- **DRR-c:** kopie starego kodu (`*BeforeDrr`) zostają w testach na stałe jako wyrocznie; świadoma zmiana kształtu drzew w późniejszym kroku ma je usunąć razem z testami `*DrrTest`.
- **DRR-d:** `determinism` przyjmuje `-Psites=<okna>` i `-Pmodes=natural|present_day`; bez nich działa jak dotąd, pusty wybór to porażka. Okno sąsiednie, które w pełnym przebiegu powstaje wcześniej, jest dobierane samo.

## Mapa testów (wpisy do `docs/mapa-testow.md` i `test_plan.py`)

- obszar `stand` (JUnit): dopisać `TreeShapePlanDrrTest`, `CrownTerritoriesDrrTest`, `RootPlanDrrTest`, `EcotoneProvableDrrTest`, `StandMapCacheTest`;
- `generation`: przebieg zawężony `-Pgametest=determinism -Pscales=<skala> -Psites=<okna> [-Pmodes=natural|present_day] -PdeterminismReference=<pełny plain.txt>`;
- `costTest`: zestaw `-PstandCostSet=norm` (cztery miejsca reguły DR-R z A/B nr 1); dopisać go też w komentarzu `build.gradle` przy `standCostSet`.

## Zamówione przebiegi

- **INT, partia:** pełny `determinism` bez paczki i z C2ME wobec referencji Q4: 0 różnic; pełny `test`.
- **INT, noc** (`INT/quiet-pending.md`, polecenia gotowe): ABBA 4 × 15 zestawów `gate` i `norm`, próg ≤ 0,90; jedna sesja `load` baza/krok, zysk FEATURES ≥ 3%. Baza `7da27825` (`pl-pre-drr`), krok: głowica `v11/dr` (kod gry `8969a367`).

Gotowe polecenia (z worktree INT po scaleniu `v11/dr`, przez `slot.sh`; jak w partii Q4, z referencją `INT/Q4`):

```bash
SLOT="D:/MyProjects/Polish Forests/Przyrodniczo zgodne lasy minecraft/.dev-handoff/slice2/v1/slot.sh"
Q4="C:/Users/henke/AppData/Local/Temp/claude/C--Users-henke-Desktop-code-Mic-player/052c6b59-08b4-43b2-86f5-121bc5298c92/scratchpad/handoff/v11/INT/Q4"
bash "$SLOT" run machine -- ./gradlew runClientGameTest -Pgametest=determinism -Pmodes=w1_soils_off -PgametestStall=120 "-PdeterminismReference=$Q4/determinism/plain.txt" --console=plain
bash "$SLOT" run machine -- ./gradlew runClientGameTest -Pgametest=determinism -Poptimization -Pmodes=w1_soils_off -PgametestStall=120 "-PdeterminismReference=$Q4/determinism/plain.txt" --console=plain
bash "$SLOT" run heavy -- ./gradlew test --console=plain
```

## Linia BRIEF

DR-R (tor DR, OP3): planer kształtu drzewa na wierszach bitów, kafle wydzieleń, krótsze szukanie w terytoriach, kodach drzew i korzeniach; świat bez zmian (wyrocznie `*BeforeDrr`, testy `*DrrTest`), `costTest` ok. 0,58 × bazy we wskaźniku dziennym; `determinism -Psites/-Pmodes`, `costTest -PstandCostSet=norm`.

## Do sprawdzenia w grze

Drzewa mają wyglądać dokładnie jak przedtem; zmienia się tylko czas generowania.
- `/polishforests find biome lowland_beech_forest`, potem lot w trybie widza przed siebie przez nowe chunki: doczytywanie nie wolniejsze niż w poprzedniej paczce, bez przycięć;
- to samo w `/polishforests find biome oak_hornbeam_forest` w świecie „Polska” w skali gry;
- przy okazji: korony na granicach chunków całe, bez uciętych ścian liści.

## Co zostaje w koszcie (gdyby trzeba było więcej)

1. Zapis w grze (`WorldGenRegion.setBlock`; w profilu OP1 `writeCounted` 8,3% FEATURES): nietknięty poza stanami liści, bo wymagałby pominięcia ścieżki wanilii (mapy wysokości, znaczniki światła).
2. Wolne miejsca terytoriów (15% kosztu uprzęży): `provableTrees` i `decide` dla kandydatów sąsiednich chunków.
3. Powierzchnie podziału w `columns` (7%): pierwsze obliczenie kolumny.
4. Klastry liści (8%) i szkielet (6%).

## Otwarte sprawy

- Werdykt kosztu (ABBA `gate` i `norm`, próg ≤ 0,90) i sesja `load` (zysk FEATURES ≥ 3%): noc, INT (`INT/quiet-pending.md`).
- Pełny `determinism` (bez paczki i z C2ME) i pełny `test`: partia INT; nie sprawdzone w torze: tryb D czterech dodatkowych lasów, pozostałe okna, świat W1, C2ME.
- Zysk w grze niezmierzony (uprząż nie ma `WorldGenRegion`).

## Problemy

Problemy blokujące: []

Drobne do kroku porządkowego:

```json
[
 {
  "severity": "minor",
  "file": "src/gametest/java/pl/polishforests/gametest/DeterminismClientGameTest.java",
  "line": 187,
  "description": "A narrow run silently skips an unknown window name in -Psites. The run fails only when no window at all matches (line 316), so a typo in one of several names gives '0 differences' for fewer windows than ordered. The DRR runs are not affected: I compared their hash files with the Q4 reference myself (32, 32, 16 and 8 entries; the only difference is the explained 'decorated gameplay natural 7' of run 3, and it is gone in run 4).",
  "fix_hint": "For the list 'Do kroku porządkowego': fail when a name from -Psites is neither in AREA_NAMES nor in W1Windows.NAMES, and log the list of windows taken."
 },
 {
  "severity": "minor",
  "file": "src/gametest/java/pl/polishforests/gametest/DeterminismClientGameTest.java",
  "line": 380,
  "description": "For the W1 windows leftOut(names, set.areas()) gets no corners (they are only found in world 1), so an earlier neighboring window is not taken along. A narrowed W1 run could then show the same false difference as bog_woodland did. The Javadoc says W1 is chosen by name only, but the narrow-run entry proposed for the test map in DRR.md does not mention it.",
  "fix_hint": "Add to the test map entry that narrowed W1 runs do not take neighbors along and that a difference at a window border needs a full run; or compute the selection again once the corners are known."
 },
 {
  "severity": "minor",
  "file": "src/main/java/pl/polishforests/worldgen/tree/ForestStandMap.java",
  "line": 345,
  "description": "The Javadoc of POINT_SLOPE misstates one step of the bound: 2.7 along an axis (3.8 in all) is already the product of the fade slope 1.875 and the corner difference (about 1.41), not the corner difference itself. Read literally, the formula would give more than 6.8. The constant itself is right: I derived √2 · (1 + 3.8) ≈ 6.8 and 1 + 2.58 < 3.6 independently, and tilesAsTheirColumns agrees on 1.38 million columns.",
  "fix_hint": "Reword to: 'the slope of the fade times the difference of the corner values (the product at most 2.7 along an axis, 3.8 in all)'."
 }
]
```
