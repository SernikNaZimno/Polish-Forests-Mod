stan: etap 1 z 2 (WIP)
commit: 972017d4a7e351169ab2b55071481cde2eaeb950

# Tor DR, krok DR2: osika i dąb bezszypułkowy — etap 1

Propozycja toru DR dla INT (plan 1.1, `docs/05` §3 DR2, „Etap 1”). Plików tylko INT tor nie zmieniał; poniżej wpisy do przeniesienia.

- **commit etapu 1:** `972017d` (kod, dane, grafika, testy JUnit, ta propozycja w kolejnym commicie)
- **baza kroku:** `d5861b8` (`main`, wydanie 1.0.0)
- **gałąź:** `v11/dr`

## Stan po etapie 1

Zrobione:

- **`SpeciesTraits` (DP-10, ZM-8).** Nowa klasa `worldgen/tree/SpeciesTraits`: jedna tabela cech gatunku (`EnumMap`, wpis dla każdej stałej `Species`, `complete()`): iglasty, zimozielony, marcescencja (szansa i udział drągowiny, szansa okapu), odrośla pniakowe, niskie rozwidlenie, podszyt, długa korona, owocowanie, odrośla korzeniowe (`suckers`, nowe, dla osiki), sposoby zamierania (4 udziały), zakres wysokości złomu, sucha wierzchołkowa korona. Czytają ją `TreeFoliage.conifer/evergreen/marcescent`, `SpeciesShape.stoolChance/lowFork/understory/longCrown`, `DeadwoodPlan` (iglaste, formy zamierania, złomy), `ProceduralTreeFeature.marcescentChance/Share`, `TreeFruit.fruiting`, `ForestCensus.CONIFERS`. **Świat bez zmian z konstrukcji:** wartości przepisane 1:1 z zastąpionych `switch` i literałów (pilnuje `SpeciesTraitsTest.traitsAreThoseOfTheCodeBeforeDr2`).
- **DP-10:** `CrownCover.pole` bierze progi gołego słupa ze stałych planera (`TreeShapePlan.SUPPRESSED_HEIGHT`, `SUPPRESSED_LEAVES`, obie 12 jak literały), `StandCrownCoverTest` rozpoznaje iglaste po archetypie planera (`SpeciesShape.of(s).archetype().conifer()`), nie po liście SCOTS_PINE/SPRUCE.
- **ZM-8, strażnik:** `SpeciesTraitsTest.noNewSpeciesChecksOutsideTheTable` liczy `== Species.X` / `!= Species.X` w `src/main/java` i `src/client/java` (poza `SpeciesTraits`) i pozwala tylko na stan po DR2: `ProceduralTreeFeature` 2 (bloki pnia sosny i kosodrzewiny), `DeadwoodFeature` 1 (brzoza), `LeafFall` 1 (sosna), `DeadwoodPlan` 1 (talerz świerka). Nowa cecha → tabela.
- **M3-26:** usunięte `Species.substitutePath` i bliźniaki zastępstw M2 w `TreeStandFeature` (pole, licznik `TWINS`, `twin()`, użycie w pętli sadzenia; od F7 żadna paleta nie ma `tree_substitute`, więc bliźniak był zawsze −1). `TWIN_SALT` zostaje jako „wycofana, nigdy nie używać ponownie”. Uprząż kosztu i statystyki `slice` bez bliźniaków. `ModTrees.M2_SHRUBS` zostaje.
- **Osika `ASPEN`** (ostatnia stała `Species`, `TreeTrunk`, `StrippedTrunk`, `RootFlare`, `TreeFoliage`; rejestr tylko dopisywany, 6 bloków: pień, okorowany pień, nabieg, liście, sadzonka, sadzonka w doniczce, i 5 przedmiotów):
  - kształt SLENDER (archetyp brzozy), wyższa i węższa od brzozy, pędy wznoszące (bez zwisających końców brzozy: w `TreeShapePlan.slender` zwisający koniec pędu tylko przy `bend < 0`, brzoza bez zmian); samotne dojrzałe drzewa okapu: wysokość śr. 23,9 (brzoza 21,0, dąb 27,3), szerokość korony 7,4 (brzoza 8,4, dąb 16,1), najniższy liść na 0,41 wysokości (brzoza 0,33);
  - kora zielonkawoszara z ciemną, spękaną podstawą (`aspen_base_bark` na pniu i nabiegu od promienia 4 w górę), czoła i okorowane czoło z topoli wanilii, własna tekstura okorowanego pnia;
  - krzywa liści: zielone lato (`0x5CB06C`, ΔE ≥ 6 od innych gatunków), jesień złocistożółta (krok 21,4) → pomarańczowa (22,3) → czerwonopomarańczowa (23,0), bezlistna zima z mgiełką gałązek;
  - drewno topoli wanilii (kłoda i okorowana kłoda), sadzonka S1 (trzy rozmiary jak inne gatunki), ścinka G1 (tablice gametestu `felling`), korzenie (`RootPlan`: płytki system, nabieg wąski), martwe drewno z przewagą złomów i drzew złamanych (formy 0,40/0,20/0,30/0,10, złom 0,3–0,7 wysokości);
  - nazwy en_us/pl_pl z datagenu (blok `SPECIES.put("aspen", …)` toru na końcu `ModLanguageProvider`: „Aspen …”, „… osiki”, „Osika”).
- **`tools/art`:** słownik gatunku `SPECIES_ART` i funkcja `species_textures` (kora, kora podstawy, liście, okorowany, sadzonka, gałązki); osika jako pierwszy wpis. `checkArt`: 251 tekstur zgodnych, lint przechodzi, `CREDITS.md` aktualny; **żaden istniejący PNG nie zmienił się** (wynik bit w bit).
- **Gametesty:** osika na listach tablic `deadwood`, `felling`, `roots`, `samples` (upuszczone przedmioty); `leaves`, `saplings`, `trees` iterują enumy.
- **Osiki nie ma jeszcze w żadnej palecie** (grupy klonalne i domieszka to etap 2), więc świat „Polska” i W1 bez zmian poza nowymi blokami.

Odstępstwa: migawka rejestru i `src/main/generated` dla INT (niżej); `SpeciesCompletenessTest`, `RegistrySnapshotTest` i `TreeWoodTest.logDropsFollowTheLootTables` w torze nie przechodzą do datagenu INT (czytają `src/main/generated`). Dąb bezszypułkowy to etap 2. Pomiarów brak (lekki reżim V1-3; świat bez zmian, więc bramka kosztu ma sens dopiero po etapie 2).

## Drobne wybory (do `docs/00` I)

| Id | Wybór | Uzasadnienie |
|---|---|---|
| DR2-a | Cechy gatunku jako `final class` z `EnumMap` i budowniczym, nie pola enumu `Species` | `Species` jest w pakiecie siedlisk i nie zależy od drzew; tabela w `worldgen/tree` obok planera; test kompletności jak dla `SpeciesShape` |
| DR2-b | Strażnik ZM-8 jako liczba porównań `Species.X` na plik (dozwolona lista w teście) | prosty, odporny na formatowanie; dopisanie gatunku nie wymaga zmian strażnika, nowa cecha poza tabelą go łamie |
| DR2-c | `TWIN_SALT` zostaje w kodzie (javadoc: wycofana) | sól raz użyta nie może wrócić z innym znaczeniem (zasada nowych soli) |
| DR2-d | Ciemna podstawa osiki przez korę „grubą” od promienia 4 (`THICK_FROM = 4`) na pniu i nabiegu | u osiki ciemna, spękana kora tylko u nasady starych pni; promień ≥ 4 to dolna część pnia drzew dojrzałych i nabiegi; inne gatunki bez zmian (`thickBarks` = `null`) |
| DR2-e | Czoła pnia i okorowanego pnia z topoli wanilii, okorowany pień z własną teksturą | drewno topoli wanilii (U-8), jak topola F5; własny okorowany, bo kolor drewna osiki jaśniejszy niż kora |
| DR2-f | Zwisające końce pędów SLENDER tylko przy `bend < 0` | osika ma pędy wznoszące; brzoza (`bend < 0`) blok w blok bez zmian |
| DR2-g | Lato osiki `0x5CB06C` zamiast zieleni bliskiej wiązu | `FoliageCurveTest.summerColorsOfTheSpeciesAreDistinct` (ΔE ≥ 6); osika ma chłodniejszą, jaśniejszą zieleń niż wiąz |
| DR2-h | Brak odrośli pniakowych osiki (`stoolChance` 0), nowa cecha `suckers` | `docs/05` DR2: klony to osobne pnie z planu drzewostanu (etap 2), nie pnie jednego drzewa |

## Wpisy do `docs/mapa-testow.md` i `tools/dev/test_plan.py`

- Obszar `stand` (i `unit`): `SpeciesTraitsTest` — dla `worldgen/tree/SpeciesTraits.java` i każdej zmiany w `src/main/java/pl/polishforests/worldgen/` oraz `season/` (strażnik ZM-8, ok. 1 s).
- Obszar `blocks`: `AspenStepDr2Test` (stałe osiki na końcach enumów, drewno topoli, kształt, krzywa) obok `ModCreativeTabTest`.
- Obszar `art`: `species_textures` w `tools/art/recipes.py` (nowe gatunki dopisują słownik w `SPECIES_ART`).
- `TatraStonePineStepTT4Test.blocksOfTheNewSpecies` sprawdza teraz stałą liczbę porządkową STONE_PINE (27) i osikę za nią.

## Gametesty etapu 1 (zlecone w `runs.md`, każdy ≤ 10 min, slot machine, po datagenie lokalnym)

1. `slice -Psites=samples` (ok. 3,5 min): bloki osiki na tablicy, upuszczona kłoda topoli.
2. `slice -Psites=leaves` (ok. 6,5 min): fazy liści osiki, bezlistna zima, 0 `[leaves] FAIL`.
3. `slice -Psites=saplings` (ok. 2,5 min) i z `-PtreeFelling=fallingtree`: sadzonka osiki rośnie w trzech rozmiarach.
4. `slice -Psites=felling -PtreeFelling=fallingtree` (ok. 5–8 min): osika ścinana w całości.
5. `slice -Psites=deadwood` (ok. 6–10 min): `unsupported 0`, plany martwej osiki zapisane.

## Bramka kosztu (INT, slot quiet, noc)

`./gradlew costTest -PstandCostSet=all` ABBA wobec bazy `d5861b8`, ≤ 1,02 w grądzie i buczynie — zlecona w `quiet-pending.md` INT; po etapie 2 (palety z osiką i Dbb), bo etap 1 nie zmienia drzewostanu.

## Linia do `docs/BRIEF.md`

DR2 etap 1 (`v11/dr`, `972017d`): `SpeciesTraits` (DP-10, ZM-8, strażnik `species == X`), bloki osiki (topola wanilii, jesień żółta → czerwonopomarańczowa), słownik gatunku w `tools/art`, usunięte bliźniaki M2 (M3-26); świat bez zmian, etap 2: klony osiki i dąb bezszypułkowy.

## Do sprawdzenia w grze (etap 1)

1. Zakładka moda w trybie kreatywnym: pień, okorowany pień, nabieg, liście i sadzonka osiki mają tekstury (bez fioletowo-czarnej szachownicy), nazwy „Aspen …” / „… osiki”.
2. Posadzona sadzonka osiki z mączką kostną rośnie w trzech rozmiarach (jak inne gatunki); wysokie drzewo ma wąską koronę wysoko na pniu, a gruby pień ciemną podstawę.
3. Ścięta osika (siekierą, także z FallingTree) daje kłody topoli wanilii; okorowanie siekierą daje okorowany pień osiki.
4. `/season set mid_autumn` przy posadzonej osice: liście żółte, pod koniec jesieni czerwonopomarańczowe; `/season set mid_winter`: gołe gałązki.
5. Świat bez zmian: `/polishforests find biome mixed_forest` i `/polishforests find biome oak_hornbeam_forest` wyglądają jak w 1.0 (osika pojawi się w lesie dopiero po etapie 2).
