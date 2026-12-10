stan: zamknięty
commit: bb96200 (krok: etap 1 `1c93c67`, etap 2 `52d1e0e`, scalenie z `origin/main` `4956900`, runda przeglądu 1 `bb96200`; gałąź `v11/dr`)

# Tor DR, krok DR3: zręby, uprawy w rzędach, młodniki

Propozycja toru DR dla INT (plan 1.1, `docs/05` §3 DR3). Plików tylko INT tor nie zmieniał; poniżej wpisy do przeniesienia.

- **baza kroku:** `c58f0a3` (`origin/main` po partii Q2 etap 1: DR4R, DR2, H1, FAM, datagen i migawka INT)
- **gałąź:** `v11/dr`
- **etap 1:** cały krok w kodzie (mapa, zręby, uprawy, młodniki, cele `find`, kolumny karty, spis w grze); **etap 2:** przebiegi z `runs.md`, poprawki spisu w grze, strojenie szansy pniaków (sekcja „Etap 2” niżej).

## Projekt DR3 (etap 1)

**Mapa wydzieleń (`ForestStandMap`, `AgeClass`).** Nowe stałe na końcu `AgeClass`: `CLEARCUT`, `PLANTATION`, `THICKET` (`grown()`, `young()`, `isYoung()`, `id()`). Stadium młode to **osobna odpowiedź mapy** (`StandMap.youngStage`, `stage`), a `ageClass` zostaje klasą drzewostanu sprzed kroku (poprzedni drzewostan). Dzięki temu planer, terytoria koron, martwe drewno, pułapy szans i luki widzą tylko klasy dorosłe i nie zmieniają się nigdzie (tablice `gapChanceMax`/`nestChanceMax` czytane tylko klasami dorosłymi; pułapy M3-20 bez zmian, `ChanceCeilingTest` po klasach dorosłych). Nowe pole `feature.stand.young` (sól `ForestStandMap.YOUNG_SALT`, jeden hasz komórki wydzielenia): 3% / 4% / 5% wydzieleń gospodarczych to zrąb / uprawa / młodnik (`YOUNG_SHARES`), razem 12%; pozostałe 88% identyczne (klasa, naturalność, miejsce). Włącza je `withYoungStands(true)` tylko w świecie „Polska” (`PolandChunkGenerator.standMap`); W1, podglądy i testy dawnych kroków bez stadiów młodych. Ścieżka `standsVary` nie jest potrzebna (stadium nie zmienia profilu wydzielenia).

**Zasada izolacji.** `TreeStandPlan.of` bez zmian: plan, wolne miejsca i terytoria koron wszystkich drzew są jak przed krokiem. Stadium młode tylko **pomija przy zapisie** drzewa kolumn, które czyści (`YoungStandPlan.use`), i sadzi własne drzewka po pozostałych drzewach chunka. Drzewa zakorzenione poza wybranymi wydzieleniami są więc te same drzewo w drzewo, blok w blok (korony drzew na skraju zrębu zostają jak przy świeżej ścianie lasu).

**Użycia kolumny (`plan/YoungStandPlan`, czysta funkcja, ZW-1)** — tylko w lasach planera i poza strefami kodu siedliska (strefy nadwodne i źródliskowe zostają drzewostanem sprzed kroku):
- **zrąb** (`CLEAR`): pniaki ściętego okapu w rozstawie poprzedniego drzewostanu (szansa pniaka z klasy poprzedniego drzewostanu `STUMP_CHANCE` 0,62/0,8/0,95 po etapie 2 (w etapie 1 0,5/0,63/0,8); pniak z `DeadwoodPlan` rodzaju `STUMP`), stosy gałęzi z cienkich pni r 1–2 (krata 20 bloków, szansa 0,8, 3–5 × 1–2 bloki, drugi poziom w środku), 1–2 biogrupy starych drzew wokół miejsca wydzielenia (promień 9–15 bloków, druga z szansą 0,7 w odległości 20–45), **płaszcz** (`MANTLE`: drzewka odnowienia 2–4,5 bloku, szansa 0,35) do 3 bloków od kolumny innego stadium; w buczynach (niżowej i karpackiej) i jedlinie **gniazda** zamiast zrębu (`NEST`: krata 40 bloków, szansa 0,6, promień 8–13, drzewka z listy odnowienia luk 1,5–5 bloków; pułap gniazd mapy nietknięty);
- **uprawa** (`PLANTATION`): rzędy z czystego `tree/PlantationPlan` (pole `feature.plantation.rows`): kierunek z hasza wydzielenia (12 kierunków co 15°), rzędy co 3 bloki, w rzędzie co 2, przesunięcia z hasza, ubytki 2% → średnio 40,5 drzewka na chunk; granice uprawy to nieregularne granice wydzielenia (Z10), rzędy proste tylko wewnątrz; gatunek z okapu typu składu (DR1) albo okapu gospodarczego, losowany **na rząd** (rzędy jednogatunkowe); drzewko 1–3 bloki (20/50/30%): pień r 1 px, liście na szczycie i wokół (bez korzeni, martwego drewna, terytoriów), **nigdy bloki sadzonek** (ZM-7); **bruzdy** (M3-21): linia rzędu bez drzewka pokryta w 70% ściółką liściową albo igliwiem nad glebą (wierzch gleby bez zmian);
- **młodnik** (`THICKET`): drugi wzór kandydatów z polem `feature.stand.thicket` (komórka 2 × 2, jeden kandydat, szansa 52/64 → ok. 52 drzewa na chunk; wzór M2 bez zmian, ZW-2); drzewa 3–8 bloków (średnia wydzielenia z jego hasza ± 1,5); bez terytoriów i korzeni.

Pozostałe losowania (pniaki, biogrupy, gniazda, stosy, wysokości, gatunki) z pola `feature.stand.young_draws`. Wszystkie gęstości [S] w jednym miejscu (`YoungStandPlan`, `PlantationPlan`; ZM-9).

**Drzewka młodnika, gniazd i płaszcza (`tree/YoungTreePlan`).** Odstępstwo od planu („`TreeShapePlan` w rozmiarze młodym”): planer zmniejszony poniżej drągowiny daje korony z kilku liści, więc drzewka mają własny prosty kształt: pień r 1 px (2 px od 5 bloków), korona gęsta wokół górnej części — wąski stożek u iglastych (`Archetype.conifer`), jajowata u liściastych, promień 0,2 h + 0,7 (1,2–2,4). Korona **przycięta do chunka pnia** (`YoungTreePlan.clip`; także stosy gałęzi), bo drzewka nie mają terytoriów: liście dwóch chunków nie zależą od kolejności dekoracji.

**Zapis (`TreeStandFeature`).** Kolumna wydzielenia młodego o użyciu innym niż `OLD`: drzewo planu pominięte (licznik `YOUNG_CLEARED`), pniak zapisany po pętli drzew (`YOUNG_STUMPS`); potem drzewka (`YOUNG_TREES`, obserwator `YOUNG_PLACEMENTS` dla spisu), bruzdy i stosy (`YOUNG_PILES`). Drzewka nie stają na wodzie, budowlach, elementach struktur.

**Cele `find` i `here`.** `/polishforests find stand clearcut|plantation|thicket` (`HabitatTargets.locate(world, seed, stands, stage, …)`: najbliższa kolumna stadium, w której ficzer je tworzy; zrąb poza gniazdami buczyn i jedlin i poza biogrupami); `here` pokazuje stadium zamiast klasy (klucze `polishforests.age.clearcut|plantation|thicket`, en_us/pl_pl w bloku toru na końcu `ModLanguageProvider`). Gametest `ui` sprawdza trzy nowe cele w obu trybach.

**Karta (`ForestNorms`, §6.2).** Nowe kolumny na końcu enumu `Forest`: `PLANTATION_MANAGED` (uprawa), `THICKET_MANAGED` (młodnik), `CLEARCUT_MANAGED` (zrąb), biom symulacji bór świeży; `Forest.of` ich nie zwraca, `Forest.ofYoung(stage)`. Normy: uprawa N1 40–48, a1 1–3 bl., N4 < 30%, pniaki 8–10 (szeroko); młodnik N1 40–64, a1 3–8 bl., N4 80–100%; zrąb N1 0–1 (biogrupy ≤ 5%), pniaki 8–10. Objętość 3,6 m³/ha bez normy (pniak z cienkich bloków nie ma objętości w spisie). `table.py`: etykiety kolumn jak typy składu. Powierzchnia karty w grze, której środek leży w wydzieleniu młodym (poza `OLD`), idzie do kolumny stadium (`SliceClientGameTest`). Kolumny stadiów „z symulacji” (`YoungStandPlanTest`, `ForestCompletenessTest`), jak typy składu DR1 (DR1-h): powierzchnie wybierane według stadium czekają na wyszukiwanie powierzchni według wydzielenia (CP-M3-1).

**Spis w grze (nowe):** `slice -Psites=young` (`YoungStandCensus`): w każdym świecie wydzielenie każdego stadium najbliższe początku (jak `find stand`), w promieniu 10 chunków od znalezionej kolumny najbliższe 8 chunków w ≥ 90% w użyciu stadium (dowolne wydzielenie stadium; co najmniej 3), każdy generowany z 8 sąsiadami (etap 2; w etapie 1 5 × 5 wokół miejsca wydzielenia, co dawało 0–2 chunki): bloki sadzonek (0, ZM-7), drzewka na chunk (uprawa 40–48, młodnik 40–64, ± 20%), wysokości, zwarcie (liść ≥ 3 bl. nad gruntem: młodnik ≥ 80%, uprawa < 30%), pniaki zrębu na chunk (8–10 ± 20%, z pniakami palety martwego drewna).

**Uprząż kosztu.** `StandCostTest` planuje **każdy zestaw ze stadiami młodymi** (jak świat „Polska”; zestaw `<zestaw>-noyoung` bez nich), więc bramka ABBA mierzy koszt sprawdzania stadium każdej kolumny i stadia trafionych miejsc; nowy zestaw `-PstandCostSet=young` (po jednym miejscu zrębu, uprawy, młodnika na skalę, `StandCostHarness.YOUNG_SITES`) i część czasu „young stages”. Hasze planów (`StandPlanHashTest`) liczone bez stadiów, więc bez zmian.

## Liczby z JUnit (etap 1)

| miara | wynik | norma |
|---|---|---|
| udziały stadiów wydzieleń gospodarczych (REAL / GAME) | zrąb 3,0 / 3,1, uprawa 3,8 / 4,0, młodnik 4,8 / 5,0; drąg. 17,1 / 17,5, dojrz. 52,0 / 51,2, stary 19,3 / 19,3% | 3/4/5/17,6/51/19,4 ± 1 p.p. (M3-15) |
| wydzielenia ze zmienioną klasą, naturalnością lub miejscem | 0 | 0 |
| uprawa: drzewka na chunk, bruzdy | 41,9; 12,5% kolumn | 40–48 (M3-14) |
| młodnik: drzewa na chunk, zwarcie | 51,8; 94,1% (korony przycięte do chunka pnia, jak w grze) | 40–64; 80–100% |
| zrąb: pniaki ściętego okapu na chunk, stosy | 7,4 (etap 1), **9,3** po strojeniu etapu 2; 0,52 stosu na chunk | 8–10 razem w grze |
| biogrupy | 0,87% kolumn zrębów | ≤ 5% |
| gniazda buczyny | 12,3% wydzielenia | — [S] |
| izolacja na mapie (bór świeży, wokół wydzielenia każdego stadium) | 630 drzew poza stadiami identycznych voxel w voxel, plany chunków równe, 305 drzew w stadiach | 0 różnic |
| `find stand` od (0, 0), REAL | zrąb 198 m, uprawa 199 m, młodnik 313 m | — |
| miejsca kosztu `young` | uprawa 42,2 / 42,4, młodnik 53,8 / 53,2 drzewka na chunk; 1 i 4 wątki równe | — |

Testy JUnit kroku: nowe `PlantationPlanTest` (rozstaw rzędów 3/2, gęstość, niezależność od kolejności chunków, kierunki wydzieleń, bruzdy, małe cienkie drzewka), `YoungStandPlanTest` (uprawa, młodnik, zrąb, biogrupy, płaszcz, gniazda, woda i strefy, kolejność chunków, świat bez stadiów, **izolacja na mapie**, miejsca kosztu, cele komend), `YoungStandTargetsTest` (każde stadium znalezione od początku), `StandMapTest.youngStagesAreAttributesOfManagedStands`, `StandStructureCensusTest.youngStagesHoldTheirShares`; poprawione (`AgeClass.values()` → `grown()`): `ChanceCeilingTest`, `TreeShapePlanTest`, `TreeWoodTest`, `SlicePlotsTest`, `CrownTerritoryTest`, `RootPlanTest`, `StandCensusSimulationTest` (stadia poza symulacją planera), `ForestCompletenessTest` (kolumny stadiów), `StandCostTest`/`StandCostHarness`.

Przebiegi JUnit etapu 1 (slot light, `-PtestForks=1`, czekanie na grę użytkownika 0 s, noc): z `test_plan.py c58f0a3` obszary `stand`, `vanilla_world`, `terrain`, `tatra`, `blocks`, `lang` — `PlantationPlanTest`, `YoungStandPlanTest`, `YoungStandTargetsTest`, `StandMapTest`, `StandStructureCensusTest`, `StandPlanHashTest` (hasze bez zmian), `ChanceCeilingTest`, `ForestCompletenessTest`, `SpeciesCompletenessTest`, `StandCompositionDr1Test`, `SpeciesRangeRampFeasibilityTest`, `SlicePlotsTest`, `TreeShapePlanTest`, `CrownTerritoryTest`, `RootPlanTest`, `TreeWoodTest`, `AspenStepDr2Test`, `SessileOakStepDr2Test`, `StandDr2Test`, `StonePineGapsC1Test`, `StandCrownCoverTest`, `LanguageParityTest`, `GoldenTerrainTest` (8 min 24 s) oraz `ForestIsolationTest`, `StandCensusVerdictTest`, `VanillaForestsTest`, `VanillaClimateTest`, `BorderFreezeTest`, `W1WindowsTest`, `W1OpenLandPaletteTest`, `ChunkHabitatsTest`, `ColumnClimateSyncTest`, `GoldenTatraTest`, `TatraIsolationTest`, `RegistrySnapshotTest` (rejestr bez zmian: krok nie dodaje bloków), `ModCreativeTabTest` (8 min 39 s): **BUILD SUCCESSFUL**. Złote pliki terenu i Tatr bit w bit.

## Etap 2: przebiegi w grze i poprawki

Przebiegi uruchamiacza na `5e47d97` (czekanie na grę użytkownika 0 min): `young` N — EXIT 0, ale **pusty** (gradle przekazuje puste `-Dpolishforests.modes=`, a spis domyślnie szukał słowa `natural`, więc nic nie policzył); `young` D — EXIT 1: wysokości 0–0 i zwarcie 0% we wszystkich stadiach, 0 chunków spisu w dwóch miejscach, pniaki zrębu 4,4 na 1 chunku; `ui` — EXIT 0, trzy cele znalezione w obu trybach (198/199/313 m w N); karta boru świeżego — EXIT 0, `table.py --compare` z kartą DR1: **0 nowych ✗, 0 zmienionych werdyktów** z 1428 wspólnych komórek (47 ✗ jak w DR1), brak powierzchni ze środkiem w stadium młodym.

Poprawki (spis w grze, nie generowanie):
- puste `-Pmodes` = tryb naturalny;
- grunt kolumny ze skanu w dół od `WORLD_SURFACE` do pierwszego bloku stałego, który nie jest liściem ani drewnem (`OCEAN_FLOOR_WG` pełnego chunka liczy się z bloków i zatrzymywał się na liściach drzewek: stąd wysokość 0 i zwarcie 0);
- wysokość drzewka od jego bloku podstawy z obserwatora; drzewko uprawy = pień i jeden liść na szczycie (liście wyżej to korony sąsiedniego drzewostanu nad skrajem uprawy, które dawały 4–6 bloków);
- wybór chunków spisu: najbliższe 8 chunków stadium w promieniu 10 chunków (co najmniej 3), zamiast 3 × 3 wokół miejsca wydzielenia.

Strojenie [S]: pniaki zrębu w grze 6,6–8,4 na chunk (średnio 7,1; część ściętych drzew nie ma miejsca na pniak, paleta martwego drewna dokłada mało w kolumnach czyszczonych) → `YoungStandPlan.STUMP_CHANCE` 0,5/0,63/0,8 → **0,62/0,8/0,95**; JUnit 9,3 pniaka ściętego okapu na chunk (próg testu 8,0–10,5).

Spis `slice -Psites=young -Pmodes=natural,present_day` po poprawkach (machine, 2 min, EXIT 0, `0 problems`; 8 chunków spisu w każdym miejscu, ok. 2000 kolumn):

| świat | zrąb: pniaki/chunk, zwarcie | uprawa: drzewka/chunk, wys., zwarcie, pniaki | młodnik: drzewa/chunk, wys. (śr.), zwarcie | bloki sadzonek |
|---|---|---|---|---|
| REAL N | 9,8; 6,3% | 34,7; 1–3; 9,8%; 7,5 | 51,0; 3–9 (4,5); 87,6% | 0 |
| REAL D | 7,9; 9,6% | 39,1; 1–3; 20,3%; 9,2 | 51,0; 3–9 (4,5); 87,6% | 0 |
| GAME N | 8,1; 3,9% | 40,2; 1–3; 14,0%; 7,5 | 47,8; 3–7 (4,6); 86,5% | 0 |
| GAME D | 7,8; 6,3% | 39,4; 1–3; 11,5%; 8,5 | 50,1; 3–7 (4,6); 89,2% | 0 |
| norma | 8–10 ± 20% | 40–48 ± 20%; 1–3; < 30% | 40–64 ± 20%; 3–8; ≥ 80% | 0 (ZM-7) |

Miejsca (do `find`): zrąb REAL N −304 272, REAL D −1264 848, GAME N −140 140, GAME D −596 396; uprawa 176 −336, 80 −592, 100 −172, 132 −260; młodnik −272 −560 (REAL), −148 −276 i −156 −276 (GAME). Uwagi drobne (do listy „Do kroku porządkowego”, `minor`): uprawa REAL N 34,7 drzewka/chunk (w tolerancji, poniżej 40: część podstaw zajęta przez runo, pniaki albo kłody palety); najwyższe drzewo młodnika REAL 9 bloków (średnia wydzielenia do 8 ± 1,5 na drzewo); średnia wysokość młodników 4,5–4,6 (dolna połowa 3–8).

Testy etapu 2 (czekanie na grę użytkownika 0 min): `YoungStandPlanTest`, `PlantationPlanTest`, `StandMapTest`, `ForestIsolationTest` (light, BUILD SUCCESSFUL; izolacja: 630 drzew poza stadiami identycznych); obszar `stand` z `test_plan.py` (`StandPlanHashTest`, `ChanceCeilingTest`, `StandStructureCensusTest`, `ForestCompletenessTest`, `SpeciesCompletenessTest`, `StandCompositionDr1Test`, `SpeciesRangeRampFeasibilityTest`, `StandDr2Test`, `SpeciesTraitsTest`, `ForestIsolationTest`, `StandCensusVerdictTest`, `YoungStandTargetsTest`, `StandCostTest`): 25 z 26 zielone; `SpeciesTraitsTest.traitsAreThoseOfTheCodeBeforeDr2` pada w tym zestawie klas na `Not bootstrapped` (`ProceduralTreeFeature` → `Feature.<clinit>` bez `Bootstrap`, zależne od kolejności klas w JVM; kod DR2, nie DR3), w `fastTest` zielony (4/4). `fastTest -PtestForks=2` przez `run-tests` (heavy, 30 min): 752 testy, 3 porażki — tylko `PerformanceThresholdsTest` (`docs/wycinek/f7/ab_f7.md` brak w sparse checkout; znany skutek, INT w głównym repo).

## Drobne wybory (do `docs/00` H, nowa podsekcja DR3, termin CP-M3-1)

- DR3-a: stadium młode jako osobna odpowiedź mapy (`youngStage`), klasa drzewostanu sprzed kroku zostaje (izolacja przez pominięcie drzew przy zapisie, bez `standsVary`).
- DR3-b: stadia tylko w świecie „Polska”; W1 bez zrębów, upraw i młodników (G11-3: „Polska” zmienia się w wydzieleniach gospodarczych).
- DR3-c: drzewka młodnika, gniazd i płaszcza z własnego `YoungTreePlan` zamiast `TreeShapePlan` w rozmiarze młodym; korony przycięte do chunka pnia.
- DR3-d: gatunek uprawy losowany na rząd (rzędy jednogatunkowe), z okapu typu składu albo okapu gospodarczego.
- DR3-e: w buczynach (niżowej, karpackiej) i jedlinie gniazda na kracie 40 bloków (60%, promień 8–13) zamiast zrębu.
- DR3-f: płaszcz zrębu 3 bloki od innego stadium, drzewka odnowienia (35%, 2–4,5 bl.).
- DR3-g: objętość martwego drewna klasy I (3,6 m³/ha) bez normy w karcie; liczy się liczba pniaków.
- DR3-h: kolumny stadiów w karcie z symulacji; powierzchnie w grze według stadium czekają na wyszukiwanie powierzchni według wydzielenia (jak DR1-h); zamiast nich spis `slice -Psites=young`.
- DR3-i: `StandCostTest` planuje wszystkie zestawy ze stadiami (zestaw `-noyoung` do diagnozy).
- DR3-j (etap 2): szansa pniaka ściętego drzewa 0,62/0,8/0,95 (drąg., dojrz., stary) zamiast 0,5/0,63/0,8, z liczb spisu w grze.
- DR3-l (nowe, do potwierdzenia): krzewy zastępcze palety (`polishforests:tree`: leszczyna, czeremcha, szakłak, jałowiec, wierzba) nie są pomijane w stadiach młodych (brak drzewa proceduralnego), zostają po wycince i zajmują punkty kraty uprawy; stąd REAL N ok. 34,7 zamiast ok. 40 drzew na chunk.
- DR3-k (etap 2): spis w grze liczy najbliższe 8 chunków stadium (dowolne wydzielenie) w promieniu 10 chunków, nie jedno wydzielenie; wysokość drzewka uprawy = pień + liść szczytowy.

## Mapa testów (wpisy do `docs/mapa-testow.md` i `test_plan.py`)

- obszar `stand`: dopisać `--tests '*YoungStandPlanTest*' --tests '*PlantationPlanTest*' --tests '*YoungStandTargetsTest*'` (wzorce `worldgen/tree/PlantationPlan`, `YoungTreePlan`, `plan/YoungStandPlan`);
- obszar `norms`/`stand` (gametest): `./gradlew runClientGameTest -Pgametest=slice -Psites=young [-Pmodes=natural,present_day]` — spis stadiów młodych, ok. 2 min dla obu trybów i obu skal (linia `[young] census of the young stages: 0 problems`);
- `StandCostTest`: `-PstandCostSet=young` (miejsca stadiów), `-PstandCostSet=gate-noyoung` (bez stadiów).

## Zamówione dla INT

- `determinism` z referencją sprzed kroku i trybem krokowym `-PdeterminismStepZones -PdeterminismStepYoung` (strefa Y w `DeterminismClientGameTest`: kolumny z `youngStage != null` i zasięg koron `STEP_REACH`; strefa S z DR1 nie pasuje, bo stadia młode rosną w każdym lesie gospodarczym z regułami warstwowymi). INT dopisuje w build.gradle (obok `determinismStepStands`): `if (project.hasProperty('determinismStepYoung')) { jvmArgs '-Dpolishforests.determinism.stepYoung=true' }`. Teren identyczny, dekoracja różni się tylko w strefie Y (wybrane 12% wydzieleń) (obie skale, bez paczki i z C2ME); nowa referencja z opisem;
- karta wszystkich lasów (`slice -Psites=none`) i `table.py --compare` z kartą przed krokiem: 0 nowych ✗ poza kolumnami stadiów (powierzchnie przeniesione do kolumn stadiów wypisują linię `center in a managed stand of the young stage …`);
- `habitats`, `ecotones`, `vegetation`, `present_day`, `vanilla_forests` (W1 bez zmian: brak stadiów);
- bramka ABBA ≤ 1,00 (`StandCostTest` przed/po w tej samej sesji, zestaw `gate`, ze stadiami) i miejsca `-PstandCostSet=young` (plan ≤ 1,46 ms na chunk, liście na chunk ≤ grąd), przebieg kontrolny `load` (1 sesja, 2 rundy; czy któreś z 16 miejsc trafiło na klasę I) — slot quiet, noc; przy porażce kolejność `docs/05` §5.3 (gęstość młodnika `THICKET_KEEP` do 40/64, potem uprawy);
- `fauna -PfaunaOnly=squirrel` (R-M3-13, wiewiórka na młodniku; ponad 20 min) — w partii.

## Linia BRIEF

DR3 (tor DR): zręby (pniaki, stosy gałęzi, biogrupy, płaszcz; gniazda w buczynach i jedlinie), uprawy w rzędach i młodniki w 12% wydzieleń gospodarczych świata „Polska” (nowe stałe `AgeClass`, pola `feature.stand.young`, `feature.stand.thicket`, `feature.plantation.rows`), `find stand clearcut|plantation|thicket`, kolumny karty §6.2, spis `slice -Psites=young`.

## Do sprawdzenia w grze

- `/polishforests find stand clearcut`: pniaki w regularnym rozstawie, stosy gałęzi, kępa starych drzew, płaszcz młodych drzew na skraju; w buczynie lub jedlinie zamiast zrębu gniazda z młodymi bukami i jodłami.
- `/polishforests find stand plantation`: rzędy drzewek 1–3 bloki czytelne z 8–32 bloków, ściółka lub igliwie w bruzdach; po kilku dniach gry uprawa nie rośnie (brak sadzonek); drzewko ścięte ręką i FallingTree.
- `/polishforests find stand thicket`: od środka ciemno i gęsto, drzewa 3–8 bloków; wiewiórka na młodniku nie utyka.
- `/polishforests here` w każdym z trzech miejsc pokazuje stadium (zrąb, uprawa, młodnik); w lasach naturalnych i w świecie W1 nie ma zrębów ani upraw.

## Pozycje DP z docs/05 §3 (do oznaczenia w docs/04)

- DP-32: już rozwiązane (`TreeStandFeature` bierze `world.standMap(seed)` od F1); INT oznacza jako zamknięte.
- DP-16 (alokacja `float[5]` w `twin`/`blendTotal`): nietknięte, do kroku porządkowego.
- DP-31 i DP-131 (martwe drewno klasy I, 3,6 m³/ha z 60% pniaków): przeniesione decyzją DR3-g (bez normy objętości, liczą się pniaki); `DeadwoodPlan`, `DeadwoodFeature`, `ForestBlend`, `StandProfile`, `TreeShapePlan`, `CrownTerritories`, `ModVegetation` bez zmian.

## Otwarte sprawy

- Gametest determinism w trybie krokowym ze strefą Y nie był uruchomiony w torze (tylko kompilacja); robi to INT.
- Wiersz N1 zrębu (`CLEARCUT_MANAGED`, 0–1 drzew na chunk): płaszcz i biogrupy dają ok. 2–3 drzew na chunk, możliwe ✗ w karcie; INT ocenia (wyłączyć płaszcz i biogrupy z N1 albo poszerzyć normę jako drobny wybór).
- Gęstość uprawy REAL N 34,7 na chunk wobec M3-14 40–48 (przechodzi tylko dzięki tolerancji ±20%).
- Kolejność dekoracji: patrz pozycja 1 listy porządkowej; INT obserwuje warianty kolejności w `determinism`.
- Gniazda buczyn i jedlin nie mają celu `find` (sprawdzać przez `find biome lowland_beech_forest` i `here`).

## Problemy blokujące

[]

## Do kroku porządkowego

- (minor) `TreeStandFeature.java:576`: możliwa zależność od kolejności chunków na skraju drzewostanu: młode drzewa przycięte tylko do własnego chunka, liście na powietrzu; korona starego drzewa z sąsiedniego chunka może nachodzić na koronę młodego. Jeśli `determinism` (wolna i odwrócona kolejność) pokaże różnice przy młodnikach, pominąć liście młodych w kolumnach przypisanych sąsiedniemu drzewu.
- (minor) `YoungStandCensus.java:303`: spis nie sprawdza wysokości młodnika 3–8, a mierzona wysokość liczy liście sąsiednich koron (stąd 9); liczyć do pierwszego nie-liścia nad pniem i dodać test 3–8.
- (minor) `YoungStandPlanTest`: brak testu szerokości zrębu ≥ 15 bloków (wąskie pasy przy narożach po płaszczu i biogrupach) i gęstości pniaków dla drągowiny i starego drzewostanu.
- (minor) `StandCostHarness.java:403`: Javadoc `Fields.young` nieaktualny wobec DR3-i; poprawić.
- (minor) `PolishForestsCommands.java:400`: `here` pokazuje `stand.stage()`, także tam, gdzie rośnie stary drzewostan (buczyna i jedlina poza gniazdami, biogrupy, strefy nadwodne); pokazywać stadium tylko gdy `YoungStandPlan.use != OLD`.
- (minor) `TreeStandFeature.java:407`: patrz DR3-l (krzewy zastępcze); wyczyścić albo zatwierdzić jako wybór.
- (minor) `YoungTreePlan.java:105`: korony młodych drzew przycięte do chunka pnia, rzadkie drzewka gniazd i płaszcza przy granicy chunka mają płaską stronę (kosmetyka).
- (minor) `ForestNorms`: N1 zrębu, patrz otwarte sprawy.
- (minor) `YoungStandPlan`: szerokość zrębu ≥ 15 nie jest gwarantowana (cienkie pasy przy nieregularnej krawędzi wydzielenia); test udziału albo traktować wąskie pasy jako MANTLE/OLD.
