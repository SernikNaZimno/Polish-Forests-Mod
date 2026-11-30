# Technika M3: co uogólnić w kodzie drzew

Raport do planowania M3 (decyzja użytkownika G.81, 2026-11-30). Stan kodu: `main` po PD1 (`9a51fbe`). Tylko odczyt kodu, dokumentów i danych z datagenu; bez przebiegów. Oznaczenia: [Ź] liczba ze źródła (plik kodu, `docs/04`, `docs/wycinek/`, `docs/research/wycinek/`), [S] szacunek autora. Ścieżki kodu względem `src/main/java/pl/polishforests/`, chyba że podano inaczej.

## 0. Streszczenie

1. **Mechanizmy są już ogólne, dane są zakodowane pod wycinek.** Planer drzew (`TreeShapePlan`), formy (`TreeForm`), mapa wydzieleń (`ForestStandMap` + `StandProfile`), terytoria koron, luki, mieszanie par lasów (`ForestBlend`), palety pięter (JSON z datagenu) i zestawy drewna (`WoodSet` z częściami FA7 i łodziami FA8) działają dla dowolnego gatunku i lasu. Natomiast listy gatunków i lasów są rozsiane po ok. 20 plikach Javy (enumy bloków, `switch` po biomie, `species == X`), a kilka miejsc ma twarde limity bitów (sekcja 1.13).
2. **Najpilniejsze ograniczenie techniczne to kod siedliska kolumny.** `worldgen/habitat/Habitat.java` pakuje siedlisko w jeden `int` i wszystkie 32 bity są zajęte [Ź]: `LandCover` 4 z 4 wartości, flagi gatunków 4 z 4, `Association` 25 z 32, `ForestSiteType` 27 z 32, `Zone` 26 z 32, `Soil` 29 z 32, `HabitatBiome` 38 z 64. Kod jest w trwałym załączniku proto-chunka (`ChunkHabitats.CODEC`). Kilka nowych zespołów albo jedna nowa flaga zasięgu (np. dąb bezszypułkowy, cis, modrzew poza Tatrami) wymaga nowego formatu z migracją. To powinien być pierwszy krok techniczny M3.
3. **Drugie ograniczenie to „maksima globalne”.** Mapa wydzieleń losuje luki i gniazda wobec najwyższej szansy wszystkich profili (`ForestStandMap`, l. 143–148), a `TreeStandPlan.surelyTreeless` wobec najwyższej szansy wszystkich reguł palet (l. 196–260). Nowy las z szansą powyżej obecnego maksimum zmienia drzewostan w nowych chunkach wszystkich lasów. Kroki F1–F7 i TT4 trzymały się pod maksimum [Ź „Projekt F1”, `StandProfile` Javadoc]; M3 musi to robić świadomie i mieć test izolacji nowego lasu.
4. **Koszt jednego gatunku z pełnym drewnem** to dziś ok. 15–20 miejsc w kodzie i danych, 9–10 tekstur z `tools/art`, ok. 230 plików datagenu, +24 bloki, +23 przedmioty i ok. 860 stanów w migawce rejestru [Ź, przykład wiązu]. **Koszt jednego lasu** to ok. 12–15 miejsc: palety w `ModVegetation`, `StandProfile`, `ForestBlend.FORESTS`, `Ecotone`, normy w Javie i w `tools/norms/table.py`, powierzchnie karty, obszar `determinism`, wagi siedlisk fauny. Rekomendacja: **jedna tabela cech gatunku i jedna tabela profilu lasu w Javie oraz test kompletności**, a nie JSON (sekcja 2.3). JSON ma sens tylko dla parametrów kształtu (`SpeciesShape`) i to dopiero, gdy wartości się ustalą.
5. **Zastępstw M2 w paletach drzew już nie ma** (F7, pilnuje tego `PlannerPalettesTest`). Zostały: trzy krzewy na liściach wanilii (leszczyna, kruszyna, jałowiec), kształty krzewów z wanilijnych rozmieszczaczy liści, 10 z 18 lasów nieobecnych w świecie „Default + Polish Forests” (poprawka po ocenie sędziów, 2026-11-30: `REPLACEMENTS` ma 8 różnych lasów moda) oraz brak dębu bezszypułkowego i cisa, choć są w enumie `Species` (sekcja 3).
6. **Testy skalują się liniowo z liczbą lasów i źle z obecną mapą testów.** Karta norm ma 85 powierzchni i trwa ok. 22 min [Ź FA9, PD1]. Przy 2–3 × więcej lasów to ok. 45–70 min [S]. `determinism` ma 48 okien i trwa ok. 21–22 min [Ź], ale wiele lasów nie ma okna, a świat W1 nie ma żadnego (DP-208). Pełny zestaw JUnit trwa 39–44 min, `fastTest` 21–22 min [Ź] (sekcja 4).
7. **Lista „Do kroku porządkowego”:** ok. 187 otwartych wpisów (DP-1 … DP-212). Z nich ok. 60 dotyczy kodu drzew. Do M3 powinno wejść 17 wpisów, które blokują uogólnienie albo jego testy; ok. 26 warto poprawić przy okazji kroków, które i tak dotykają tych plików; resztę można odłożyć (sekcja 5).
8. **Proponowana kolejność techniczna** (sekcja 6.2): T0 tabele cech i test kompletności (bez zmiany świata), T1 nowy format kodu siedliska, T2 `ForestBlend` bez limitu 31 lasów i test izolacji lasu, T3 własne liście krzewów, potem partie gatunków i lasów, rozszerzenie W1 i pomiar normy lasu w dwóch sesjach.

## 1. Inwentarz po wycinku

Dla każdego elementu: co jest ogólne, co jest zakodowane pod wycinek (listy, warunki po biomie, stałe).

### 1.1 Planer drzew: `worldgen/tree/TreeShapePlan` (2675 l.), `SpeciesShape`, `TreeRequest`, `TreeVoxels`

- **Ogólne.** Czysty planer w Javie: szkielet, model rury, liście w skupieniach, warstwy koron, terytoria, przycinanie, rękaw strzały, hasz planów (OP2). Wejście to `TreeRequest(species, layer, age, seed, x, y, z, …)`. Parametry gatunku są w tabeli `SpeciesShape.SHAPES` (EnumMap, l. 110–215): wiek, wysokość, pierśnica, korona, kąty, okółki, skupienia, model rury. Javadoc (l. 10–11) zapowiada przeniesienie do JSON z kodekiem „w M3, gdy wartości się ustalą” [Ź].
- **Zakodowane.**
  - Siedem archetypów (`SpeciesShape.Archetype`: PINE, SPRUCE, SLENDER, BROAD, FIR, STONE_PINE, LARCH) jest kodem w planerze. Gałęzie po archetypie są w `TreeShapePlan` w l. 514, 524, 540, 1132–1133, 1239, 1258, 1279–1282, 1629, 1884, 1947, 1980 [Ź]. Nowy gatunek o pokroju spoza tych siedmiu (np. cis, wierzba krzewiasta, grusza) wymaga nowej gałęzi kodu.
  - Cechy pojedynczych gatunków zapisano jako `species == X`. W `SpeciesShape` (l. 218–258) to `stoolChance` (olsza czarna 0,3, wierzba 0,25, olsza szara), `lowFork` (wierzba), `understory` (jarząb) i `longCrown` (limba). W `ProceduralTreeFeature` (l. 236–258, 356–364) to marcescencja dębu i buka oraz przejście kory sosny i kosodrzewiny. W `DeadwoodPlan` (l. 84–85) jest lista iglastych, w l. 361 złomy dębu i jesionu, w l. 459 talerz świerka. W `TreeStandFeature` (l. 496–498) są odrośla olszy w olsie naturalnym.
  - Iglaste są rozpoznawane raz po gatunku, a raz po archetypie (DP-10: `StandCrownCoverTest` po SCOTS_PINE/SPRUCE, planer po PINE/SPRUCE). Nowy gatunek iglasty rozjedzie test z planerem.
- **Brakuje** względem `docs/01` §5.2: pnia 2 × 2 dla olbrzymów (dziś najgrubszy cienki pień ma 7 px, potem pełna kłoda 1 m, `TreeVoxels.FULL`, l. 32) i szablonów drzew pomnikowych.

### 1.2 Formy: `worldgen/tree/TreeForm`

- **Ogólne.** Enum `Kind` z mnożnikami (wysokość, pierśnica, promień korony, korona, podział pięter, pochylenie, chybotanie, wiele pni, sztandar). Formy to NORMAL, STUNTED, SLENDER, WINDSWEPT, MULTI_STEM, MONTANE, DWARF i SOLITARY (l. 41–135). Nie są zapisywane w chunkach, tylko po nazwie w ficzerach. Nowa forma to jeden wiersz na końcu.
- **Zakodowane.** Pary gatunek–forma są w datagenie (`client/.../datagen/ModTrees.FORMS`, l. 68): sosna 3 formy, brzoza 3, świerk 2, dąb, lipa, wierzba i jarząb po 1. Każda para daje osobny ficzer `tree/<gatunek>/<forma>` (20 plików w `feature/tree/`).

### 1.3 Profil wydzieleń: `worldgen/tree/StandProfile`, `ForestStandMap` (590 l.), `StandMap`

- **Ogólne.** Mapa wydzieleń nie zależy od siedliska (ZW-2). Profil lasu (udział lasu naturalnego, klasy wieku, łączenie komórek, luki, skupiska, gniazda, luki rozsiane C1) bierze się z czystej funkcji świata `StandProfile.Field`.
- **Zakodowane.**
  - Dziewięć stałych (`DEFAULT`, `BEECH`, `ALDER_CARR`, `ASH_ALDER`, `FIR`, `MONTANE_BEECH`, `FLOODPLAIN`, `MONTANE_SPRUCE`, `STONE_PINE`) jest w tablicy `ALL` (l. 121). `StandProfile.of(HabitatBiome)` to `switch` po biomie (l. 145–158), a wariant zespołu limby to osobny `if` (l. 166–171).
  - **Maksimum globalne:** `ForestStandMap` liczy `gapChanceMax` i `nestChanceMax` po wszystkich profilach z `ALL` (l. 143–148). Profil z wyższą szansą luki zmienia losowanie luk wszystkich lasów. Javadoc `STONE_PINE` mówi to wprost [Ź].
  - Wszystkie profile mają dziś klasy wieku i łączenie komórek z `DEFAULT` (`standsDiffer` = fałsz). Pierwszy profil z innymi klasami wieku włączy ścieżkę `standsVary` i zmieni wydzielenia także poza nowym lasem: wydzielenie sięga daleko poza punkt siatki (wybór F2-e) [Ź].
  - Drugi egzemplarz mapy (ok. 3 MB) tworzy `PolandChunkGenerator.standMap` (DP-32).

### 1.4 Terytoria koron i wolne miejsca: `worldgen/tree/CrownTerritories` (491 l.), `CrownTerritory`, `Vacancies`, `feature/plan/StandVacancies`, `TreeStandPlan` (1002 l.)

- **Ogólne.** Komórki Woronoja kandydatów, wynik niezależny od kolejności chunków, wspólne pamięci wątków (O1, OP1, OP2). Nie znają gatunku ani lasu.
- **Zakodowane.** `TreeStandPlan.surelyTreeless` i `highest` (l. 182–260) biorą najwyższą szansę wszystkich reguł palet, bo kolumna w pasie przejścia może dostać regułę sąsiada. Szanse nowego lasu powyżej maksimum przestawią znaczniki koron w lasach wycinka. F1 wpisał to jako „ograniczenie szans” [Ź „Projekt F1”].

### 1.5 Przejścia: `feature/plan/Ecotone` (1336 l.), `ForestBlend` (598 l.), `ChunkEcotones`, `TransectPalettes`

- **Ogólne.** Od F7 każda para lasów miesza się w pasie ok. 45–50 m·k (`BLENDS = allPairs()`, l. 92, 111–118). Węzły pola mają pamięć, a `Ecotone` daje rampy Z10 między biomami.
- **Zakodowane.**
  - Lista `ForestBlend.FORESTS` z 18 lasami ma indeksy w stałych (`BEECH = 4` … `DWARF_PINE = 17`, l. 55–83). Każdy krok F dopisywał lasy na końcu.
  - **Twardy limit:** maska par to `int` (`(1 << FORESTS.length) - 1`, l. 115), więc lasów może być najwyżej 31. Węzły pola trzymają `float[SHARES]` na węzeł (l. 309, 460, 484), więc pamięć i czas rosną liniowo z liczbą lasów.
  - `TRANSECT` to pierwsze 4 lasy (norma N15).
  - Maski w `Ecotone` są po biomie: `DENSE` (łęgi, ols, olszyna, wikliny, szuwar, l. 170–172) i wydmy (l. 276–277). Kolejność sumy udziałów (`pickTotal`) idzie po indeksach, więc nowy las tylko na końcu.

### 1.6 Drzewa poza lasem (F7)

- **Ogólne.** Reguły palety bez piętra (`trees_per_chunk`) z drzewami planera i formą `SOLITARY` mają strefy `riverside_willows`, `shore_alders`, `tree_row` i `timberline`, a biomy `raised_bog` (0,3), `heath` (0,5), `wet_meadow` (0,1), `hay_meadow` (0,1) i `gray_dune` (0,125) [Ź `src/main/generated/.../feature/tree_stand.json`]. Skraje lasów działają także w W1 (`farMod` 0).
- **Zakodowane.** Gatunki i gęstości są w `ModVegetation` (datagen). Pola uprawne i krajobrazy M5 (aleje przy drogach, zadrzewienia śródpolne, sady, wsie) nie mają reguł.

### 1.7 Palety `tree/*` i dawne `tree_substitute/*`

- **Ogólne.** Palety są danymi: `feature/tree_stand.json` (42 reguły, ok. 100 KB), `deadwood.json`, `understory.json` (33 reguły) i `ground_layer.json` [Ź]. Reguła łączy biom, typ siedliskowy, zespół albo strefę z piętrami okapu, okapu gospodarczego, podokapu i odnowienia, szansami według stanu i polem `subcanopy_chance`. `TreePalette` to kodek; gatunek jest zapisany po nazwie, nie po numerze.
- **Zakodowane.** JSON powstaje z Javy: `client/.../datagen/ModVegetation.java` ma 1709 linii i 402 odwołania do gatunków albo ficzerów [Ź]. Zmiana palety to zmiana Javy i `checkDatagen`.
  - `tree_substitute/` i `deadwood_substitute/` usunięto w F7 (78 plików). `PlannerPalettesTest` pilnuje, żeby nie wróciły. `Species.substitutePath()` (l. 64–67) i obsługa w `TreeStandFeature` (l. 123, 269) zostały jako martwy kod.

### 1.8 Drewno: `block/WoodSet`, `WoodBlocks`, `WoodParts`, `PlanksTexture`, `WoodPartTexture`, łodzie (P2, FA7, FA8)

- **Ogólne.** Jeden wiersz enumu (`WoodSet`, l. 33–90) daje kłodę, drewno, okorowane, deski, schody, płytę, płot, furtkę, płytę naciskową i przycisk (P2), a do tego drzwi, klapę, półkę i dwie tabliczki z `BlockSetType` i `WoodType` (FA7) oraz łódź i łódź ze skrzynią (FA8).
  - Tekstury desek i części są liczone w kliencie z tekstur wanilii po id (`DerivedPlanksSource`, `DerivedWoodSource`). Gatunek podaje paletę 5 barw, kontrast i sęki. Receptury, łup i tagi robi datagen.
  - Ścinka całych drzew (`compat/TreeWood`) idzie po grafie rodziców i nie zna gatunku.
- **Zakodowane.**
  - Sam wiersz enumu: nazwy angielska i polska (rdzeń przymiotnika, np. „jesionow”), baza wanilii (`oak_planks` albo `spruce_planks`) i paleta.
  - Dąb, brzoza, świerk i topola mają drewno wanilii (D2; `TreeTrunk.fullLog()`). Zakres 15 gatunków czeka na potwierdzenie (G.62-c).
  - DP-199: `WoodSet.Types` łapie `IllegalAccessError` w ścieżce testów.

### 1.9 Bloki drzewa: `block/TreeTrunk`, `StrippedTrunk`, `RootFlare`, `TreeFoliage`, `SpeciesLeavesBlock`, `SpeciesSaplingBlock`, `SaplingSize`, `ModBlocks` (733 l.)

- **Ogólne.** `TrunkBlock` ma `radius` 1–7, `parent` i `waterlogged` (84 stany). Modele powstają z 7 szablonów (`TrunkTemplates`). Liście mają fazę drzewa (112 stanów, buk, grab i dąb z marcescencją 224). Sadzonki rosną w trzech rozmiarach w drzewo planera (S1).
- **Zakodowane.** Cztery osobne enumy powtarzają listę gatunków: `TreeTrunk` (l. 21–97, 22 stałe, w tym 4 bloki strefy przejścia kory sosny), `StrippedTrunk` (l. 22–50), `RootFlare` (l. 13–41) i `TreeFoliage` (l. 17–57; ma też czeremchę, wiklinę i kosodrzewinę). Nazwy dla gracza (en i pl) są zapisane w enumach. Kolejność stałych jest zamrożona, bo id idą do zapisu (PW-11).

### 1.10 Liście i krzywe kolorów: `season/FoliageCurve` (367 l.), `SeasonPhase`, `LeafFall`, `TreeFruit`, klient `SeasonalModel`, `ClientSeasonModels`, `ClientSeasonPhase`

- **Ogólne.** Krzywa liściasta albo iglasta i okno bezlistne gatunku. Klient przebudowuje siatki przy zmianie fazy. Modele gałązek powstają w pętli po `TreeFoliage.values()` (`ClientSeasonModels`, l. 105), więc nowy gatunek nie wymaga kodu klienta.
- **Zakodowane.**
  - Krzywe to wywołania w Javie: `CONIFERS.put(...)` i `broadleaf(Species.X, …)` (`FoliageCurve`, l. 73–155), jeden wiersz na gatunek. Terminy listnienia pochodzą z fenologii 1991–2020 [Ź „Stan po V13”].
  - Liście wanilii krzewów mają mapę `VANILLA_TWIGS` (dąb → OAK, dżungla → HORNBEAM, brzoza → BIRCH; `ClientSeasonModels`, l. 100–102) i fazę z szumu (`VanillaLeafPhase`).

### 1.11 Zima koron, sadzonki, martwe drewno, korzenie

- **Zima koron (V13, Z2).** Bezlistna korona to model gałązek klienta (FRAPI), bez stanu bloku. Ogólna. Kafel gałązek gatunku powstaje w `tools/art` (`recipes.py`, l. ok. 1393).
- **Sadzonki (S1).** `SaplingSize` (25/55/20%) i `SpeciesSaplingBlock` są ogólne. Ficzery `sapling/<gatunek>/…` (22 katalogi) robi datagen. Kosodrzewina ma własne rozmiary (`ModTrees.DWARF_PINE_SAPLING`).
- **Martwe drewno.** `tree/DeadwoodPlan` (1056 l.) i `DeadwoodFeature` mają kłody, posusz, złomy, wykroty i pniaki. Planer jest ogólny. Zakodowane są cechy gatunków (l. 84–85, 361, 459) oraz liczby martwych drzew i pniaków na chunk według lasu w regułach `deadwood.json` i `stump/*`. DP-131: N10 buczyny gospodarczej jest poniżej normy.
- **Korzenie.** `tree/RootPlan` (960 l.) i `RootVoxels` (I1) są ogólne. Biorą `SpeciesShape.supported` i promień korony. Płytkie korzenie zależą od podłoża (torf), nie od listy gatunków.

### 1.12 Świat „Default + Polish Forests” (W1): `worldgen/vanilla/*`, `mixin/NoiseBasedChunkGeneratorMixin`, `ChunkGeneratorVanillaForestsMixin`

- **Ogólne.** Biomy wanilii są podmieniane na biomy moda, siedliska powstają z map wysokości wanilii, a dekoracja moda biegnie tym samym kodem co w „Polsce”. Klimat kolumn idzie z wanilii (C2).
- **Zakodowane.**
  - `VanillaForests.REPLACEMENTS` (l. 62–72): 11 lasów wanilii → 8 lasów moda (grąd, las mieszany, buczyna niżowa, bór mieszany, bór świeży, świerczyna, buczyna karpacka, ols; poprawka 2026-11-30). `KEPT`: dżungle, namorzyny, blady ogród, wiśniowy gaj, `grove`, `dappled_forest`. Kod siedliska jest kanoniczny (jeden typ siedliskowy, zespół `TYPICAL`, flagi według lasu, l. 100–135), a oceaniczność stała (0,45).
  - 10 z 18 lasów moda (bory suchy, wilgotny, bagienny i bażynowy, łęg jesionowo-olszowy, łęgi wiązowo-jesionowy i wierzbowo-topolowy, jedlina, olszyna górska, kosodrzewina) nie występuje w W1 (poprawka 2026-11-30; wcześniej błędnie 11).
  - DP-208: tożsamości świata W1 co do bloków nie sprawdza żaden gametest.

### 1.13 Tatry (TT1–TT7, C1) i kod siedliska

- **Ogólne.** `BeltProfile` (piętra jako profil: `BESKIDS`, `TATRA`), zespoły według skały, limba i modrzew z pełnym zestawem bloków. Wzór „nowy obszar = nowe sole i osobny złoty plik” (`golden_terrain_tatra.txt`, `TatraIsolationTest`) nadaje się do Sudetów w M5.
- **Zakodowane.**
  - `SpeciesRanges.TATRA_ONLY`: limba i modrzew tylko w paletach `TATRA_ASSOCIATIONS`. Modrzew poza Tatrami (Sudety, Świętokrzyskie, nasadzenia) odłożono [Ź „Projekt TT4”].
  - Zespoły Tatr zajęły pozycje 24–25 z 32 w `Association`.
- **Kod siedliska** (`worldgen/habitat/Habitat.java`, l. 4–26): biom 6 b, strefa 5 b, typ siedliskowy 5 b, zespół 5 b, pokrycie 2 b, flagi gatunków 4 b, gleba 5 b = 32 b, a `check()` przy starcie pilnuje limitów [Ź]. Zajętość podaje tabela.

| Pole | Bity | Wartości dziś | Limit |
|---|---|---|---|
| `HabitatBiome` | 6 | 38 | 64 |
| `Zone` | 5 | 26 | 32 |
| `ForestSiteType` | 5 | 27 | 32 |
| `Association` | 5 | 25 | 32 |
| `LandCover` | 2 | 4 | **4** |
| flagi gatunków (buk, jodła, świerk, grab) | 4 | 4 | **4** |
| `Soil` | 5 | 29 | 32 |

`ChunkHabitats` jest trwałym załącznikiem proto-chunka (Javadoc l. 13, kodek l. 50), więc zmiana układu bitów wymaga wersji kodeka i odczytu starego formatu dla proto-chunków zapisanych między TERRAIN a FEATURES.

### 1.14 Normy i spisy: `worldgen/norms/ForestNorms`, `ForestCensus`, `NormsCensus`, `CensusTestPlot`, `tools/norms/table.py`

- **Ogólne.** Spis z gry mierzy klucze `METRICS`, a `verdict` porównuje je z normą z tolerancją ±20% albo ±30%. `table.py --compare` pokazuje nowe i znikłe ✗.
- **Zakodowane.**
  - Normy każdego lasu są w Javie (`ForestNorms`, 36 odwołań do biomów leśnych [Ź]).
  - Lista lasów w karcie jest w Pythonie (`tools/norms/table.py`, `FORESTS`, l. ok. 22).
  - Powierzchnie próbne to `src/test/resources/slice_plots.txt` (85 powierzchni: 51 REAL, 34 GAMEPLAY [Ź]) ze stałymi współrzędnymi dla ziarna 20260927.
  - Lasy bez powierzchni: jaworzyna, bór wilgotny, świerczyna naturalna, olszyna, kosodrzewina, wikliny (DP-137, DP-152, F4-q).

## 2. Koszt dodania jednego gatunku i jednego lasu

### 2.1 Jeden gatunek drzewa z pełnym drewnem (wzór: limba i modrzew w TT4, wiąz w F2)

| Warstwa | Miejsca (dziś) |
|---|---|
| Gatunek i zasięg | `worldgen/habitat/Species` (stała na końcu), `SpeciesRanges` (zasięg; flaga w kodzie siedliska niemożliwa, 4 z 4) |
| Pokrój | `worldgen/tree/SpeciesShape.SHAPES` (wiersz) i ewentualnie predykaty `stoolChance`, `lowFork`, `understory`, `longCrown`; nowy archetyp = kod w `TreeShapePlan` |
| Bloki | `block/TreeTrunk`, `StrippedTrunk`, `RootFlare`, `TreeFoliage`, `WoodSet` (po wierszu na końcu), sadzonka i doniczka w `ModBlocks` |
| Liście | `season/FoliageCurve` (krzywa), opcjonalnie `TreeFruit`, `LeafFall` |
| Martwe drewno i zapis | `DeadwoodPlan` (iglaste, złomy, talerz), `ProceduralTreeFeature.TRUNKS` i marcescencja |
| Datagen | `ModTrees` (ficzer `tree/<id>`, formy, sadzonki), `ModVegetation` (palety, `deadwood/<id>`, `stump/<id>`), `ModBlockModels`, `ModBlockLoot`, `ModBlockTagProvider`, `ModRecipeProvider`, `ModWoodFamilies`, `ModLanguageProvider` |
| Tekstury (`tools/art/recipes.py`, `palettes.json`, `wood.py`) | kora i wariant `_2`, czoło kłody, czoło okorowanej, okorowany pień, deski awaryjne, sadzonka, kafel gałązek z `.mcmeta`, ewentualnie igły (liściaste biorą wspólne `broadleaf_leaves`); u wiązu 9 plików PNG [Ź] |
| Migawka rejestru | `-PwriteRegistrySnapshot`: +24 bloki, +23 przedmioty, ok. 860 stanów (u gatunku bez drewna, np. świerka: 6 bloków, ok. 370 stanów) [Ź `src/test/resources/registry_snapshot.txt`] |
| Pliki datagenu | ok. 230 na gatunek (231 plików z „elm” w `src/main/generated`) [Ź]; razem dziś 4650 |
| Testy | `RegistrySnapshotTest`, `PlanksTextureTest` (sęki, TT4-g), `PlannerPalettesTest`, `SliceEqualityTest`, `StandCrownCoverTest` (DP-10 przy iglastych), `checkArt`, `checkDatagen`, gametest `slice -Psites=planks` |

Czas: TT4 dodał dwa gatunki z pełnym zestawem (jeszcze bez części FA7, które dziś dochodzą automatycznie) w jednym kroku, w etapie 1 i etapie 2 [Ź „Projekt TT4”]. Raport techniki wycinka szacował zestaw drewna na ok. 0,5 dnia plus tekstury na każdy następny gatunek [Ź `research-technika-drzew.md` §6.2]. Dziś realnie to ok. 1–2 dni na gatunek w tym samym archetypie, a 3–5 dni z nowym archetypem [S].

### 2.2 Jeden las (wzór: buczyna niżowa w F1, olszyna i kosodrzewina w F6)

| Warstwa | Miejsca (dziś) |
|---|---|
| Biom albo wariant | `HabitatBiome` na końcu (38 z 64) albo `Association` / `ForestSiteType` (25 i 27 z 32), reguły `HabitatClassifier`, `Calibration`, `ForestSiteType`, `Soil`, `ForestCover`, biom JSON i tagi (`ModWorldgen`, `ModBiomeTagProvider`, tagi SS) |
| Palety | `ModVegetation`: `tree_stand` (piętra), `deadwood`, `stump`, `understory`, `ground_layer`, strefy nadwodne |
| Drzewostan | `StandProfile` (stała, `ALL`, `switch` w `of`), `ForestBlend.FORESTS` (indeks na końcu, ≤ 31), `Ecotone` (maski `DENSE`, rodzaj przejścia), `TreeMoss.chances` (l. 78) |
| Normy | `ForestNorms` (Java), `tools/norms/table.py` (`FORESTS`), powierzchnie w `slice_plots.txt` (`-PfindSlicePlots`), `SlicePlotsTest`, spis KF-1 w `habitats` i `vanilla_forests` |
| Świat W1 | `VanillaForests.REPLACEMENTS`, `flags`, `siteType` (jeśli las ma zastąpić las wanilii) |
| Komendy | `command/HabitatTargets` (2 odwołania), cele `find` |
| Fauna (M6, ale nowy las musi mieć wagi) | `RoeDeer`, `WildBoar`, `RedSquirrel`, `EurasianJay`, `BoarRooting`, `JayMind`, `AnthillPlan`, `sound/AmbienceRules`, `FrogSpawner` (razem ok. 100 odwołań do biomów leśnych [Ź grep]) |
| Testy w grze | nowe okno `determinism` (współrzędne w obu skalach, `DeterminismClientGameTest`, l. 154–161, i nazwa w `TerrainBlocks.AREA_NAMES`), miejsca `PerformanceClientGameTest` (KF-6) |
| Tłumaczenia | nazwa biomu w `HabitatBiome` (pl, en) i lang z datagenu |

Czas: krok F z 1–3 lasami trwał 1 dzień kalendarzowy w etapie 1 i 2, z poprawkami przeglądu [Ź BRIEF F1–F6]. Ok. 30–40% pracy szło w testy w grze i powierzchnie karty [S].

### 2.3 Jak obniżyć koszt (ocena kosztu i zysku)

Ograniczenia wiążące: PW-11 (nowe bloki wolno, id i właściwości istniejących nie), stałe enumów tylko na końcu, sole tylko nowe, `landscape/m1` zamrożone. Bloków nie da się rejestrować z datapacka: rejestr zamyka się przed wczytaniem danych.

| Wariant | Koszt [S] | Zysk | Ryzyko | Ocena |
|---|---|---|---|---|
| **A. Tabela cech gatunku w Javie** (`SpeciesTraits`: iglasty / zimozielony, archetyp, odrośla, widlenie, marcescencja, złomy, talerz, przejście kory, owoce) zamiast rozsianych `species == X`; enumy bloków dalej osobne, ale z jednym źródłem nazw | 2–3 dni | znika ok. 15 gałęzi `species == X` w 6 plikach, DP-10 rozwiązane, nowy gatunek ma 1 miejsce cech zamiast 6 | małe: refaktor bez zmiany świata; sprawdza to hasz planów (OP2), `determinism` i złote pliki | **warto** |
| **B. Profil lasu w Javie** (`ForestProfile` na `HabitatBiome`: `StandProfile`, indeks blendu, rodzaj przejścia, mchy przy pniach, martwe drewno na chunk, klucz norm, domyślne wagi fauny) | 2–4 dni | nowy las to 1 wiersz i palety zamiast 8–10 plików; `switch` w `StandProfile.of`, `Ecotone`, `TreeMoss` znikają | małe, jeśli kolejność `ForestBlend.FORESTS` zostaje; wagi fauny przenieść bez zmiany wartości (spis `fauna`) | **warto** |
| **C. Test kompletności** (każdy gatunek z `SpeciesShape` ma pień, okorowany, nabieg, liście, krzywą, sadzonkę, ficzer, przepis tekstur, tłumaczenia, łup i tagi; każdy las z `ForestBlend.FORESTS` ma profil, normy albo wpis „bez karty”, okno `determinism` albo powód) | 1 dzień | wyłapuje pominięcia przed przebiegiem w grze (dziś łapią je recenzje i gametesty po 20–40 min) | brak | **warto, najtańszy** |
| **D. `SpeciesShape` w JSON z kodekiem** (zapowiedź V6) | 3–5 dni (kodek, walidacja, wczytanie w testach JUnit bez gry, synchronizacja z klientem dla sadzonek) | zmiana kształtu bez kompilacji; agent i tak kompiluje, więc zysk mały | datapack gracza zmienia świat (determinizm, porównania z bazą), testy planera muszą czytać plik | **odłożyć**; ewentualnie po M3, gdy wartości się ustalą |
| **E. Palety jako ręczny JSON zamiast datagenu** | 3–5 dni | brak: `ModVegetation` już daje JSON i ma pomocniki pięter | utrata wspólnych pomocników, rozjazd z `checkDatagen` | **nie** |
| **F. Tekstury gatunku jednym wpisem w `tools/art`** (słownik gatunku, z którego `recipes.py` robi korę, czoła, sadzonkę i gałązki) | 1–2 dni | 1 wpis zamiast 5–8 rozsianych; łatwiejsza kontrola `checkArt` | małe (wynik bit w bit, `checkArt`) | **warto przy pierwszej partii gatunków** |

Rekomendacja: A + B + C jako krok T0 (sekcja 6.2) i F przy pierwszej partii gatunków. JSON (D, E) odrzucić w M3. Zysk w liczbach [S]: gatunek z ok. 15–20 miejsc do ok. 8–10 (enumy bloków, `SpeciesShape`, krzywa, tekstury, datagen bez zmian), las z ok. 12–15 do ok. 6–8 (profil, palety, normy, powierzchnie, okno testu).

## 3. Mapa zastępstw

| Gdzie | Co nadal zastępcze | Plik i miejsce | Uwagi |
|---|---|---|---|
| „Polska”, palety drzew wszystkich 18 lasów | **nic** | `feature/tree_stand.json`; `PlannerPalettesTest` | od F7 [Ź] |
| „Polska”, krzewy w paletach (`tree_stand`, `understory`) | **leszczyna** (`shrub/hazel_thin`, `hazel_mantle_thin`): liście `minecraft:oak_leaves` na pniu graba; **kruszyna** (`alder_buckthorn_thin`): `minecraft:jungle_leaves` na pniu lipy; **jałowiec** (`juniper_thin`): `minecraft:spruce_leaves` na pniu świerka | `feature/shrub/*.json`, `ModTrees.SLICE` (l. 90–92); 28 + 5, 14 i 13 odwołań w paletach [Ź] | gatunki `HAZEL`, `JUNIPER`, `ALDER_BUCKTHORN` nie mają `TreeFoliage`; zimą idą przez `VANILLA_TWIGS` i szum fazy (`ClientSeasonModels`, l. 100–102) |
| Kształt krzewów | wszystkie krzewy poza kosodrzewiną i jarzębem podszytu to `polishforests:tree` z wanilijnymi rozmieszczaczami liści (`bush`, `fancy`, `spruce_foliage_placer`) | `feature/shrub/*.json` | czeremcha i wiklina mają już własne liście, ale kształt z wanilii |
| Martwe ficzery M2 | `shrub/osier`, `hazel`, `juniper`, `alder_buckthorn`, `bird_cherry` (kłody i liście wanilii) zarejestrowane, w żadnej palecie | `ModTrees.M2_SHRUBS` (l. 113) | do usunięcia albo zostawienia dla starych datapacków; `Species.substitutePath` martwy |
| Pełna kłoda dębu, brzozy, świerka, topoli | kłoda wanilii | `TreeTrunk.fullLog()` | decyzja D2, nie zastępstwo |
| Martwe drewno | mech na kłodach to `minecraft:moss_carpet` | `DeadwoodPlan.COVER_MOSS` (DP-52) | M4 |
| Gatunki w enumie bez drzewa | **dąb bezszypułkowy** (`SESSILE_OAK`, „used from M3”), **cis** (`YEW`), bluszcz (`IVY`) | `Species.java`, l. 28–36 | dąbrowy idą dziś na dębie szypułkowym |
| Biomy nieleśne „Polski” | drzewa planera na torfowisku wysokim, wrzosowisku, łąkach, wydmie szarej i w strefach nadwodnych; 0 drzew na polach, w szuwarach, na torfowisku niskim, plaży i w piętrze alpejskim | `tree_stand.json` (reguły bez `stand`) | zadrzewienia śródpolne, aleje i sady to M3/M5 |
| „Default + Polish Forests” | 8 z 18 lasów moda zastępuje 11 lasów wanilii; **10 lasów moda nie występuje** (poprawka 2026-11-30); kod siedliska kanoniczny (jeden typ, `TYPICAL`) | `VanillaForests` (l. 62–72, 100–135) | drzewa planera wszędzie tam, gdzie las moda [Ź „Stan po F7”] |
| W1, biomy wanilii zostawione | dżungle, namorzyny, blady ogród, wiśniowy gaj, `grove`, `dappled_forest` (`KEPT`) oraz wszystkie biomy nieleśne wanilii (równiny, łąka, sawanna, wzgórza, śnieżne równiny) z drzewami wanilii | `VanillaForests.KEPT` | M3 może dać drzewa planera na równinach i łąkach (wzór F7) i świerczynę na `grove`; decyzja, nie wymóg |
| Tryb D | brak nasadzeń gatunków obcych (dąb czerwony, robinia, daglezja), brak modrzewia w nasadzeniach poza Tatrami | `SpeciesRanges.TATRA_ONLY` | gatunki obce to M8 według `docs/01` §8 |

## 4. Testy i narzędzia przy 2–3 × więcej lasów

Czasy [Ź „Stan po FA9”, „Stan po PD1”, `docs/04` l. 5494, 7322, 7363–7866]: karta norm `slice -Psites=none` 21 min 36 s – 22 min 49 s; `determinism` 20 min 39 s – 22 min 34 s; `tatra` (obie skale) 41 min 56 s; `habitats` 20 min 31 s; `fauna` spis 4 h 36 min; `fastTest` 1251–1344 s; pełny `run-tests test` 2347–2617 s.

| Narzędzie | Jak działa dziś | Skalowanie | Co dodać w M3 |
|---|---|---|---|
| Karta norm (`slice -Psites=none`, `ForestNorms`, `table.py --compare`) | 85 powierzchni, 18 lasów i limba, latem; 218 ✗ po PD1 [Ź] | liniowo z liczbą powierzchni: ok. 7–8 s na powierzchnię i tryb [S]; przy 2–3 × lasów ok. 45–70 min [S] | przebieg dzielony według lasów (`-PnormsForests=`), automatyczny wybór powierzchni przy `-PfindSlicePlots`, karta z symulacji (`StandCensusSimulationTest`) dla lasów bez powierzchni; porównanie werdyktów, nie wartości (DP-118, DP-207) |
| `determinism` (bez paczki i z C2ME) | 12 obszarów × 2 skale × 2 tryby = 48 okien; z C2ME limity okna nad gruntem i znane obszary terenu (PD1) | +4 okna na obszar, ok. +1,5–2 min [S]; lasy bez okna (bory suchy, wilgotny, bagienny, bażynowy, jedlina, buczyna karpacka, olszyna, łęgi poza `floodplain`) nie są sprawdzane | okna dla nowych grup lasów (najlepiej jedno okno na grupę), świat W1 w teście (DP-208), test JUnit „las nie zmienia świata poza sobą” (jak `TatraIsolationTest`) zamiast kolejnych okien |
| Złote pliki (`GoldenTerrainTest`, `GoldenTatraTest`) | teren bit w bit | M3 nie zmienia terenu, więc bez zmian | nic; w Sudetach (M5) osobny złoty plik |
| `RegistrySnapshotTest` | 1956 linii, 450 bloków, 15 805 stanów, 433 przedmioty [Ź] | ok. +110 linii na gatunek z drewnem [S, TT4: +140 na dwa gatunki przed FA7] | nic; w opisie kroku liczba dopisanych linii |
| `checkArt`, `checkDatagen` | 243 tekstury zgodne z generatorem; 3552 pliki datagenu (FA5) [Ź] | liniowo, 1–2 min | wpis gatunku w `tools/art` (2.3 F) |
| `find` | `find biome <id>` ogólne; cele w `HabitatTargets` | bez zmian | cele dla nowych zespołów, gdy nie są biomami |
| Spisy (`habitats` KF-1, `vanilla_forests`, `fauna -Psites=habitats`) | spis według biomu siedliska | liniowo z liczbą biomów | nowe biomy w spisie KF-1; wagi fauny nowych lasów |
| `test_plan.py` | ścieżka → obszar; każda zmiana w `worldgen/tree/` albo `feature/` wybiera `generation` i `norms`, czyli `determinism` + karta (ok. 45 min) | coraz drożej, bo karta rośnie | podział obszaru `norms` według lasu (podpowiedź `--forest`); poprawić komentarz „about 2 min” przy karcie (w rzeczywistości ok. 22 min) |
| Pomiar A/B (`PerformanceClientGameTest`, `pl-m2-baseline`) | 16 miejsc, norma lasu ≥ 0,70 × M2 (G.78: „na progu”, w M3 dwie sesje) | nowe biomy nie istnieją w M2, więc nie mają bazy | zasada dla lasów bez odpowiednika w M2 (np. baza = las M2 tego samego miejsca) do decyzji przy CP-M3-0 |

## 5. Lista „Do kroku porządkowego”

Stan: wpisy DP-1 … DP-212 w tabeli `docs/04` od l. 5940. Po FA9 było 185 otwartych [Ź „Stan po FA9”]. Doszły DP-203 … DP-212 (10). Zamknięte po FA9: DP-126, 128, 139, 144, 151 i 154 (PD1, B3-1 i B3-2: teraz tylko w raporcie), DP-210 (OP2) i DP-178 (flaga `-PdeterminismSpawnMobs`). Do sprawdzenia, czy C1 zamknął DP-160. **Otwartych jest ok. 187.**

| Grupa | Wpisy | Liczba |
|---|---|---|
| Drzewa: pnie, planer, korony | DP-1, 2, 3, 4, 10, 11, 16, 138, 163 | 9 |
| Drzewostan, wydzielenia, przejścia | DP-15, 17, 19, 32, 153, 160 | 6 |
| Martwe drewno | DP-26, 28, 30, 31, 33, 35, 36, 45, 52, 131 | 10 |
| Korzenie i nabiegi | DP-37, 38, 40, 41, 42, 44, 188 | 7 |
| Liście, pory roku koron, sadzonki | DP-20, 56, 57, 58, 60, 61, 86, 88, 89, 147, 159 | 11 |
| Ścinka i drewno | DP-74, 75, 119, 135, 199 | 5 |
| Kosodrzewina | DP-146, 149 | 2 |
| W1: drzewa | DP-120, 125, 208 | 3 |
| Karta norm lasu | DP-9, 12, 118, 137, 148, 152, 207 | 7 |
| **Razem kod drzew** | | **60** |
| Runo, mchy, ściółka, gleby (M4) | DP-47, 48, 49, 50, 51, 53, 55, 63, 80, 85, 116, 132, 142, 143, 150 | 15 |
| Teren, pokrywa, jaskinie, Tatry, struktury, W1 poza drzewami (M5) | DP-21–25, 91–94, 96–99, 101, 102, 122, 123, 155–158, 161, 164–172, 174 | 32 |
| Wydajność i pomiary | DP-6, 8, 13, 39, 108–114, 134, 145, 209, 211 | 15 |
| Gametesty, kamery, kadry, narzędzia testów | DP-18, 27, 43, 46, 59, 62, 64, 65, 67, 70, 71, 73, 76–79, 81–84, 87, 90, 95, 100, 104–106, 117, 140, 162, 192, 205, 212 | 33 |
| Fauna i mrowiska (M6) | DP-175–177, 179–187, 189–191, 193–198, 200–204, 206 | 27 |
| Dokumentacja, komendy, historia | DP-121, 124, 133, 141 | 4 |

(Suma 186; jeden wpis różnicy wynika z tego, jak liczyć DP-97 i DP-204, które są tylko częściowo domknięte.)

**Do M3 (blokują uogólnienie albo jego testy), 17 wpisów:**
- DP-10: iglaste po gatunku i po archetypie; rozjedzie się przy pierwszym nowym gatunku iglastym. Rozwiązuje to tabela cech (2.3 A).
- DP-11 i DP-16: licznik pustych planów i przydział `float[]` na drzewo w `twin`. Liczniki są potrzebne do pomiarów nowych lasów.
- DP-31: martwe drewno zajmuje kolumny sąsiednich chunków. To ryzyko determinizmu w lasach o dużej ilości drewna.
- DP-32: druga `ForestStandMap` (3 MB).
- DP-199: `WoodSet.Types` w testach.
- DP-208: W1 bez `determinism`.
- DP-118 i DP-207: karta niepowtarzalna co do wartości, a ma być stałym testem każdego lasu.
- DP-137 i DP-152: lasy bez powierzchni karty.
- DP-131: N10 buczyny gospodarczej. Ta sama mechanika martwego drewna obejmie nowe lasy gospodarcze.
- DP-125: kryterium pni w `vanilla_forests` za słabe przy nowych lasach W1.
- DP-120: biom powierzchni W1 próbkowany na Y 256.
- DP-160: sprawdzić stan po C1.
- DP-163 i DP-147: szyszki limby i owoce jarzębu. To zakres do decyzji, czy M3 robi owoce drzew.

**Przy okazji (te same pliki, tani koszt), 26 wpisów:** DP-2, 15, 17, 19, 26, 30, 33, 35, 36, 40, 41, 44, 45, 52, 57, 60, 61, 74, 75, 86, 135, 138, 146, 149, 159, 188.

**Odłożyć:**
- render i drobne piksele do M9: DP-1, 3, 4, 28, 37, 38, 42, 88, 89, 119;
- dokumentacja kalendarza: DP-20, 56, 58;
- karta wycinka, już opisane: DP-9, 12, 148, 153;
- wszystkie grupy M4, M5, M6, testów i pomiarów poza wyżej wymienionymi. Pomiar normy lasu dwiema sesjami (G.78) i tak obejmie DP-39, 134, 145 i 209.

## 6. Ryzyka techniczne i kolejność prac

### 6.1 Ryzyka

| Ryzyko | Opis | Ograniczenie |
|---|---|---|
| **Zapis światów: kod siedliska** | 32 bity pełne (1.13); nowe zespoły i flagi nie zmieszczą się; trwały załącznik proto-chunka | krok T1: nowy układ (`long` albo druga tablica `int`) z wersją kodeka i odczytem starego formatu; test: proto-chunk zapisany starym buildem dokończony nowym daje te same bloki |
| **Zapis światów: rejestr** | PW-11: id i właściwości istniejących bloków zamrożone; enumy tylko na końcu; `Species` w paletach po nazwie | test kompletności (2.3 C) i migawka z opisem w każdym kroku |
| **Nowe chunki starych światów** | każda zmiana palet albo maksimów globalnych zmienia las w nowych chunkach obok starych (bez uskoku terenu, ze szwem drzewostanu) | zasada jak TT5-k: przyjąć i opisać; teren bez zmian (złote pliki) |
| **Determinizm: maksima globalne** | `gapChanceMax`, `nestChanceMax`, `surelyTreeless`, pierwszy profil z innymi klasami wieku (`standsVary`) | szanse nowych lasów pod maksimum albo jedna świadoma zmiana z nową referencją; test izolacji lasu (las B nie zmienia bloków lasu A poza pasem przejścia) |
| **Determinizm: kolejność** | `ForestBlend.FORESTS` i suma `pickTotal` po indeksach; sole | nowe lasy tylko na końcu; nowe pola szumu z nowymi solami |
| **C2ME i wątki** | pamięci wątków (`worldgen/memo`, OP1; DP-210 naprawione w OP2), pamięci mapy wydzieleń; z C2ME `determinism` przechodzi w limitach (PD1) | tabele cech i profile jako niezmienne stałe; żadnych tabel wczytywanych leniwie bez bezpiecznej publikacji; JSON (2.3 D) tylko z niezmienną kopią |
| **Limit 31 lasów w `ForestBlend`** | maska par `int`; `float[SHARES]` na węzeł | T2: `long` albo `BitSet`, test kosztu (`costTest`) przed i po |
| **Rozmiar rejestru i stanów** | dziś 15 805 stanów moda (wanilia 35 723 [Ź research-technika-drzew §4.1]); gatunek z drewnem ok. +860, bez drewna ok. +370, krzew z liśćmi ok. +115 [S]; np. 6 gatunków z drewnem, 4 bez i 3 krzewy to ok. +7 000 (razem ok. 23 000) [S] | mieści się (FerriteCore w paczce); pilnować palet sekcji w lasach mieszanych (8 bitów) |
| **Czas budowy i testów** | `fastTest` 21–22 min, pełny 39–44 min, karta 22 min, `determinism` 21–22 min [Ź]; gra użytkownika przerywa przebiegi (FA9: 256 min czekania) | podział karty według lasów, testy JUnit izolacji zamiast okien w grze, partie lasów w jednym kroku |
| **Wydajność** | norma lasu 0,691–0,797 × M2, na progu (G.78); cięższe korony (stare dęby i lipy dąbrów, olbrzymy 2 × 2) mogą zejść poniżej | test kosztu (`costTest`) na każdej partii lasów; pełny A/B dwiema sesjami tylko w kroku zamykającym M3 |

### 6.2 Proponowana kolejność prac technicznych

1. **T0 – tabele i test kompletności (bez zmiany świata).** `SpeciesTraits`, `ForestProfile`, test kompletności, poprawki DP-10, 11, 16, 32 i 199, komentarz `test_plan.py` przy karcie, porównanie karty według werdyktów (DP-118, DP-207). Dowód: hasz planów (OP2), `determinism` 0 różnic, złote pliki bit w bit. Ok. 4–6 dni [S].
2. **T1 – nowy format kodu siedliska** z migracją proto-chunków. Świat bez zmian. Ok. 2–3 dni [S].
3. **T2 – `ForestBlend` bez limitu 31 i test izolacji lasu** (JUnit, wzór `TatraIsolationTest`) oraz okno `determinism` dla W1 (DP-208). Ok. 2–3 dni [S].
4. **T3 – własne liście i kształty krzewów** (leszczyna, kruszyna, jałowiec). Usuwa ostatnie liście wanilii z palet „Polski”. Zmienia świat tylko w kolumnach krzewów.
5. **Partie gatunków** (najpierw dąb bezszypułkowy w archetypie BROAD, bez nowego kodu planera; potem gatunki z raportu ekologii, w grupach według archetypu). Nowy archetyp najwyżej jeden w kroku.
6. **Partie lasów i zespołów** z raportu ekologii, po 2–3 w kroku, każdy z profilem, paletami, normami, powierzchniami albo kartą z symulacji i testem izolacji.
7. **Rozszerzenie W1** (pozostałe lasy moda przez typ siedliskowy, drzewa planera na równinach i łąkach wanilii) i nasadzenia trybu D, jeśli użytkownik je wybierze.
8. **Krok zamykający:** pełny przebieg `test_plan.py --end`, karta norm całości, A/B normy lasu dwiema sesjami (G.78), lista „Do sprawdzenia w grze”.

Kroki T0–T2 nie zmieniają świata, więc mogą iść przed CP-M3-1 bez akceptacji wyglądu. T3 i dalej zmieniają nowe chunki.

## 7. Źródła

- Kod: `worldgen/tree/*` (`TreeShapePlan`, `SpeciesShape`, `TreeForm`, `StandProfile`, `ForestStandMap`, `CrownTerritories`, `DeadwoodPlan`, `RootPlan`, `TreeVoxels`), `worldgen/feature/*` (`ProceduralTreeFeature`, `TreeStandFeature`, `TreeMoss`, `plan/ForestBlend`, `plan/Ecotone`, `plan/TreeStandPlan`, `config/TreePalette`), `worldgen/habitat/*` (`Habitat`, `Species`, `Association`, `SpeciesRanges`), `worldgen/vanilla/VanillaForests`, `block/*` (`TreeTrunk`, `StrippedTrunk`, `RootFlare`, `TreeFoliage`, `WoodSet`, `ModBlocks`), `season/FoliageCurve`, `worldgen/norms/ForestNorms`, `src/client/.../ClientSeasonModels`, `src/client/.../datagen/*` (`ModTrees`, `ModVegetation`), `src/gametest/.../DeterminismClientGameTest`.
- Dane: `src/main/generated/data/polishforests/worldgen/feature/` (`tree_stand.json`, `understory.json`, `shrub/*`, `tree/*`), `src/test/resources/registry_snapshot.txt`, `src/test/resources/slice_plots.txt`, `src/main/resources/assets/polishforests/textures/block/`.
- Narzędzia: `tools/art/recipes.py`, `tools/norms/table.py`, `tools/dev/test_plan.py` (`--list`).
- Dokumenty: `docs/BRIEF.md`; `docs/01-architektura.md` §5, §8, §9; `docs/04-pionowy-wycinek.md` („Projekt F1”, „Projekt TT4”, „Stan po FA9” z akapitem „Co uogólnić w M3, M4 i M6”, „Stan po PD1”, „Do kroku porządkowego”); `docs/00` G.78, G.81; `docs/mapa-testow.md`; `docs/research/wycinek/research-technika-drzew.md` §0, §4, §6.
