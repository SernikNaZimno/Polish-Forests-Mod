# Kamień M3 „Drzewa całej Polski”. Plan wykonawczy

Data: 2026-11-30. Status: **zaakceptowany 2026-11-30** (CP-M3-0: M3-1 … M3-8 (a); M3-9 … M3-27 domyślne, do potwierdzenia przy CP-M3-1 albo CP-M3-2; `docs/00` H.2). Decyzje z §0 są też w `docs/00-decyzje-do-podjecia.md`, sekcja H „Kamień M3 (drzewa)”. Stan kroków będzie na końcu dokumentu („Stan po DR0” i kolejne). Do CP-M3-0 kod, zasoby i testy się nie zmieniały (G.81).

**Podstawa.** Plan łączy trzy projekty M3 z `docs/research/m3/`: „najpierw gra” (`plan-gra-najpierw.md`), „wierność przyrodnicza” (`plan-wiernosc.md`) i „fundamenty techniczne” (`plan-fundamenty.md`), według ocen dwóch sędziów. Pierwszy sędzia („gracz”) oceniał wartość dla gracza i realizm, drugi („wykonalność”) wykonalność, ryzyko i wydajność. Wyniki: „najpierw gra” 7,5 i 7,5, „wierność” 7 i 6,5, „fundamenty” 5 i 5. Obaj sędziowie wybrali za bazę „najpierw gra”: kolejność kroków (las gospodarczy, kolory jesieni, W1, potem krajobraz trybu D i regiony), technika tylko tyle, ile trzeba (3 z 7 wolnych miejsc `Association`, bez nowego formatu kodu siedliska), drzewka upraw z planera zamiast bloków sadzonek, dwa pełne A/B w dwóch sesjach, trzy punkty kontrolne. Przeszczepione elementy:
- z „wierności”: klasa I i zręby przez wybór 12% istniejących wydzieleń gospodarczych nową solą (reszta wydzieleń identyczna co do bloku), udziały klas 3/4/5/17,6/51/19,4%; zasady karty norm (wiążą N1–N6 i N10, powierzchnie dla kolumn ≥ 1% lasu, w nowej kolumnie najwyżej 1 ✗); pakiet testów DR0 (karta werdyktami z przebiegiem według lasów, symulacja składu każdej kolumny, spis struktury mapy wydzieleń w JUnit); spis gatunków panujących wobec danych LP i GUS; kryterium „Dbb ≥ 1/3 dębów w zasięgu”; próba wykonalności zasięgów w DR0 z zapasem T1; kolumny BMśw i LMśw przed pierwszą zmianą tych lasów; budżet kosztu nowej klasy wieku i przebieg kontrolny `load` w DR3; osika w grupach klonalnych; brzoza omszona jako gatunek; wiąz z nabiegami deskowatymi; gęstości drzew pól jako [S] ze strojeniem po grze;
- z „fundamentów”: jawne pułapy szans (luki, gniazda, `surelyTreeless`) i `ForestIsolationTest`; okna `determinism` dla grup lasów bez okna; uprząż `StandCostTest` z zapisem bloków i miejscami wszystkich lasów (w DR0); tani planer drzewek upraw bez korzeni, martwego drewna i terytoriów koron; ilościowa reguła włączenia DR-R (OP3); tabela wspólnych kryteriów kroków (KD); wpis gatunku w `tools/art`; format kodu siedliska v2 tylko jako opisany plan awaryjny; poprawki próbnika DP-211 i DP-212 i warunek ciszy przed A/B nr 1;
- poprawki sędziów (wszystkie punkty „must_fix”, rozliczenie w §9.2): realny szacunek DR0 i kalendarz w jednej jednostce, DR5 projektu bazowego podzielony na dwa kroki, W1 z oknem `determinism` jako pierwszym podkrokiem i wyższym szacunkiem, zasięgi przez `SpeciesRamp`, kolejność działań przy porażce bramki, opis zapasu normy według G.78, bruzdy upraw bez zmiany terenu, poprawiony błąd „11 z 18 lasów” (w W1 jest 8 lasów moda, brakuje 10).

Źródła: raporty M3 (**R-eko** = `docs/research/m3/research-ekologia.md`, **R-tech** = `research-technika.md`, **R-wyd** = `research-wydajnosc-gra.md`), trzy projekty (wyżej), `docs/BRIEF.md`, `docs/01` §8, `docs/04` §0–§9, „Stan po FA9” (akapit „Co uogólnić w M3, M4 i M6”), „Stan po OP2”, „Stan po PD1”, `docs/00` G.36, G.37, G.78–G.81, `docs/mapa-testow.md`, kod (`VanillaForests`, `ForestBlend`, `ForestStandMap`, `SpeciesRanges`, `SpeciesRamp`, `Association`, `ForestNorms`). Oznaczenia: **[Ź]** liczba ze źródła z odsyłaczem, **[S]** szacunek planu, **CP-M3-x** punkt kontrolny użytkownika, **M3-x** decyzja, **DR-x** krok, **KD-x** kryterium wspólne kroków, **ZM-x** zasada M3.

---

## 0. Decyzje dla użytkownika

Decyzje „do CP-M3-0” (8) trzeba rozstrzygnąć przed startem. Pozostałe przechodzą domyślnie z rekomendacją i dopiskiem „domyślne, do potwierdzenia” przy podanym punkcie kontrolnym (zasada CP-A: drobne wybory domyślnie, pytania tylko o duże sprawy).

### 0.1 Decyzje do CP-M3-0

| # | Pytanie | Warianty (koszt) | Rekomendacja |
|---|---|---|---|
| **M3-1** (do CP-M3-0) | Zakres i czas | (a) **ten plan**: rdzeń DR0–DR9, 20–26 dni pracy agentów, kalendarzowo ok. 23–37 dni do CP-M3-2 bez rezerwy (z DR-R w górnej granicy), z rezerwą 30–50% ok. 30–55 dni (§7); opcje DR-O1 i DR-O2 po CP-M3-1; (b) wąski: DR0, DR1, DR3, DR4, DR6 (bez nowych gatunków, drzewa pól z istniejących) i DR9: 12–16 dni pracy; (c) szeroki: do tego opcje, pnie 2 × 2, nowy format kodu siedliska i lasy krajobrazów M5: 35–50 dni pracy [S R-wyd §4.3] | **(a)**. Pierwsze cztery kroki gry (DR1–DR4) zmieniają ok. 3/4 lądu domyślnego świata [Ź R-wyd §3.1] i cały W1. (b) zostawia bory i lasy mieszane bez dębu bezszypułkowego i osiki oraz bez puszcz NE |
| **M3-2** (do CP-M3-0) | Kolejność kroków | (a) **najpierw gra** (bez dodatkowych dni): las gospodarczy i kolory jesieni (DR1–DR3), W1 (DR4), A/B nr 1, CP-M3-1, potem gatunki trybu D i krajobraz rolniczy (DR5, DR6), regiony (DR7, DR8); (b) najpierw skład według powierzchni (Dbb, modrzew, osika, potem klasa I; W1 na końcu, plan „wierność”): pierwsza duża zmiana widoczna ok. 8.–14. dnia; (c) najpierw fundamenty (refaktor, nowy format zapisu, A/B na świecie bez zmian, plan „fundamenty”): ok. 8–10 dni bez nowych drzew | **(a)**. Duża zmiana widoczna już od DR1 (ok. 3.–5. dnia), W1 w rdzeniu (prośba użytkownika G.36 U-3); bramki i testy z (b) i (c) są w DR0 |
| **M3-3** (do CP-M3-0) | Wydajność przy normie „na progu” | Stan: w wolniejszej sesji OP2 6 z 16 miejsc miało 0,672–0,699 × M2 (mediana 0,713), w FA10 i OP1 3 z 16 [Ź G.78; R-wyd §1.2]; +1 ms na chunk ≈ −0,03 normy [S R-wyd §1.7]. (a) **bez OP3 na starcie**: bramka `StandCostTest` w każdym kroku drzewostanu (lasy pomiaru ≤ 1,02, DR3 ≤ 1,00), DR-R (OP3, 2–3 dni + ok. 4 h maszyny) włączany ilościową regułą po A/B nr 1 (§5.3); przy dzisiejszych liczbach reguła **najpewniej się włączy**, więc DR-R jest w górnej granicy kalendarza; (b) OP3 przed DR1: +2–3 dni na starcie, zysk +0,005–0,015 normy [Ź R-wyd §1.10], ale zysk OP2 zginął w rozrzucie sesji [Ź „Stan po OP2”]; (c) zgoda na niższą normę (odrzucona w G.74) | **(a)**. Użytkownik przyjął wynik „na progu” bez OP3 (G.78). DR-R po A/B nr 1 wie, ile zapasu trzeba, i mierzy już kod z klasą I |
| **M3-4** (do CP-M3-0) | Nowe gatunki i ich drewno | (a) **7 gatunków w rdzeniu i modrzew poza Tatrami**: osika `ASPEN`, dąb bezszypułkowy (stała `SESSILE_OAK` jest), grusza polna `WILD_PEAR`, czereśnia `WILD_CHERRY`, brzoza omszona `DOWNY_BIRCH`, topola biała `WHITE_POPLAR`, klon polny `FIELD_MAPLE`; drewno wanilii albo rodzaju (osika i topola biała → topola, Dbb → dąb, czereśnia → wiśnia, brzoza omszona → brzoza, klon polny → klon; zasada U-8), grusza z pełnym zestawem (`WoodSet` z FA7 i FA8, +0,5 dnia, ok. +860 stanów [Ź R-tech §2.1]); razem ok. +65 bloków i ok. +3400 stanów [S R-tech §2.1, §6.1]; (b) jak (a), grusza LITE; (c) tylko modrzew, osika i Dbb (−3–4 dni). Lista 15 pełnych drewien bez zmian (G.62-c). Cis, iwa, jabłoń, brekinia: opcja DR-O2 | **(a)**. Użytkownik wybrał bogate wyroby (P-2, G.79); każdy gatunek wchodzi w skład konkretnego lasu z karty |
| **M3-5** (do CP-M3-0) | Las gospodarczy: klasa I i zręby | (a) **w obu trybach według suwaka D9** (jak PW-2 a): nowa sól wybiera 12% istniejących wydzieleń gospodarczych na zręby (3%), uprawy (4%) i młodniki (5%), pozostałe wydzielenia identyczne co do bloku; drzewka z taniego planera, gęstość z bramki; 2,5–3,5 dnia; (b) tylko w trybie D (ok. 2,5–3 dni, tryb N bez obrazu lasu gospodarczego); (c) bez klasy I (M8; −2,5–3,5 dnia) | **(a)**. Uprawy w rzędach i zręby to najczęstszy obraz polskiego lasu gospodarczego [Ź R-eko §4.2], a ok. 85% wydzieleń jest gospodarczych [Ź R-eko §0 pkt 2] |
| **M3-6** (do CP-M3-0) | Świat W1 „Default + Polish Forests” | Dziś `REPLACEMENTS` daje 8 lasów moda, brakuje 10 z 18, kod siedliska jest kanoniczny (jeden typ, `TYPICAL`, O stałe 0,45) [Ź kod `VanillaForests`]. (a) **wszystkie lasy moda w W1 i drzewa planera zamiast drzew wanilii na równinach i łąkach** (mixin filtrujący drzewa wanilii w tych biomach, kosodrzewina i bory z klasyfikacji map wanilii; szersza zmiana W1-a), 2,5–3 dni; (b) tylko brakujące lasy, 1,5–2 dni; (c) bez zmian | **(a)**. Znika zgrzyt stylu na granicy lasów moda. Okno `determinism` W1 (DP-208) powstaje przed zmianą |
| **M3-7** (do CP-M3-0) | Drzewa trybu D poza lasem | (a) **w M3 (DR6, 2–2,5 dnia)**: samotne drzewa na polach (średnio jedno drzewo na 20–50 chunków pola [S]), kępy śródpolne (same drzewa), wierzby głowiaste (forma `POLLARD`) przy rowach, ciekach i w szpalerach, doprecyzowane drzewa torfowisk i wrzosowisk; gęstości bez źródła [S R-eko §6.5], strojone po grze przy CP-M3-2; aleje, sady i zieleń wsi w M5 / M8; (b) wszystko w M5 (w M3 −2–2,5 dnia, pola trybu D bez drzew do M5) | **(a)**. Pola to ok. 48% lądu trybu D, prawie bez drzew [Ź R-wyd §3.1]; koszt tylko na polach, poza miejscami normy |
| **M3-8** (do CP-M3-0) | Porządki: lista „Do kroku porządkowego” i worktree `pl-m2-baseline` | (a) **bez osobnego kroku porządkowego** (bez dodatkowych dni; wpisy mieszczą się w szacunkach kroków): do kroków wchodzą wpisy DP, które blokują krok albo leżą w plikach, których krok i tak dotyka (§1.4); worktree zostaje do CP-M3-2 (baza A/B, G.78), pytanie o usunięcie przy CP-M3-2, jeśli M4 nie ma mierzyć normy wobec M2; (b) osobny krok porządkowy DR-P po DR9 (+2–3 dni, ok. 60 wpisów kodu drzew [Ź R-tech §5]); (c) usunąć worktree teraz (niemożliwe przy pomiarze G.78) | **(a)** |

### 0.2 Decyzje domyślne (do potwierdzenia)

| # | Pytanie | Rekomendacja (domyślne, do potwierdzenia) | Punkt |
|---|---|---|---|
| M3-9 | Nowe chunki starych światów | Przyjąć szew drzewostanu między chunkami sprzed i po kroku (jak TT5-k), teren bez zmian, opis w listach „Do sprawdzenia”; bez ustawienia świata `forest_version` (+1–1,5 dnia [S]) | CP-M3-1 |
| M3-10 | Zespoły regionalne bez nowego formatu kodu siedliska | 3 nowe stałe na końcu `Association` (25 → 28 z 32) i typy składu wydzieleń w `ForestStandMap` (czysta funkcja ziarna, bez zapisu). Format v2 (`long`, fixture proto-chunka z buildu PD1, odczyt v1, test bijekcji) to opisany plan awaryjny na M4 / M5, nie krok M3 | CP-M3-1 |
| M3-11 | Zasięgi Dbb i modrzewia | Z pól O i P chunka (`ChunkHabitats`) przez `SpeciesRamp`: współczynnik na chunk z przesunięciem szumem, ta sama funkcja dla drzew sąsiednich chunków (jak dziś w `TreeStandFeature`), więc granica nie biegnie wzdłuż krawędzi chunków (Z10) i nie zależy od kolejności. W W1 O i P są stałe (O 0,45, P 0,65 [Ź kod `VanillaForests` l. 47, 53]), więc zasięgi z O i P są tam „wszystko albo nic”: o Dbb (H ≤ 600 m) i modrzewiu (P 0,50–0,80, H 250–650 m) decyduje tylko wysokość H, którą dla W1 trzeba przeliczyć z wysokości wanilii (drobny wybór DR4); próba wykonalności w DR0, zapas T1 (2–3 dni) przed DR1 | CP-M3-1 |
| M3-12 | Pinetyzacja, picetyzacja, przedplony | Tylko w trybie D; brzeziny jako typ składu w obu trybach | CP-M3-1 |
| M3-13 | Kształt upraw | Rzędy proste wewnątrz wydzielenia, kierunek z hasza wydzielenia, granice wydzieleń nieregularne (ZW-6, Z10); drzewka z planera, nigdy bloki sadzonek (ZM-7) | CP-M3-1 |
| M3-14 | Gęstość upraw i młodników | Start: uprawa 40–48 drzewek na chunk (rzędy co 3 bloki, w rzędzie co 2, więc rzędy czytelne), młodnik 40–64 drzew; podniesienie (uprawa do 64, rzędy co 2) tylko po bramce; R-eko §4.2 (uprawa 64–128, młodnik 40–80) to górna granica, nie norma wiążąca [S] | CP-M3-1 |
| M3-15 | Udziały klas wieku wydzieleń gospodarczych | Zrąb 3, uprawa 4, młodnik 5, drągowina 17,6, dojrzały 51, starodrzew 19,4% (dawne 20/58/22 × 0,88) [S z Ź R-eko §4.1] | CP-M3-1 |
| M3-16 | Brzoza omszona | Osobna stała `DOWNY_BIRCH` (kora matowa bez czarnych bruzd, gałązki niezwisające, drewno brzozy wanilii) w DR7; rośnie w Bb, BMb, Ol, Bw i na torfowiskach [Ź R-eko §6.8]; formę `MULTI_STEM` brzozy zastępuje tam, gdzie ona jest (dziś tylko brzezina bagienna BMb w borze bagiennym, `ModVegetation` l. 304–305 [Ź kod]), gdzie indziej zastępuje część zwykłej brzozy | CP-M3-2 |
| M3-17 | Zasady karty norm | §6.1: wiążą N1–N6 i N10, N7–N9 raport do M4; powierzchnie w grze dla kolumn ≥ 1% lasu świata, reszta jawnie „z symulacji”; w nowej kolumnie najwyżej 1 ✗ w N1–N4 i N10 (opisany); 0 nowych ✗ poza lasami kroku | CP-M3-1 |
| M3-18 | Lasy bez powierzchni karty (bór wilgotny, jaworzyna, olszyna, wikliny; DP-137, DP-152) | `-PfindSlicePlots` w DR0; gdzie powierzchni nie ma, karta z symulacji (`StandCensusSimulationTest`) | CP-M3-1 |
| M3-19 | Nowe miejsca pomiaru | Etapy w 6 miejscach F1–F6, 2 miejsca W1 (wobec świata Default z tą samą paczką bez moda), 1 miejsce trybu D, `load` dla BMśw i LMśw: w M3 tylko raport; 16 starych miejsc bez zmian [Ź R-wyd §1.9]; progi dla nowych miejsc przy CP-M3-2 | CP-M3-2 |
| M3-20 | Pułapy szans | Jawne `GAP_CHANCE_CEILING`, `NEST_CHANCE_CEILING` i pułap reguł `TreeStandPlan.surelyTreeless` równe dzisiejszym maksimom, pilnowane testem; tablice `gapChanceMax` i `nestChanceMax` (`ForestStandMap` l. 169–170, dziś `new double[3]`) o rozmiarze `AgeClass.values().length`; podniesienie pułapu tylko świadomie, z nową referencją `determinism` | CP-M3-1 |
| M3-21 | Bruzdy upraw | Jako ściółka, igliwie i runo nad glebą (bez podmiany wierzchu gleby w ficzerze); podmiana gleby tylko wtedy, gdy projekt DR3 pokaże, że złote pliki i teren `determinism` jej nie widzą | CP-M3-1 |
| M3-22 | Drzewa pomnikowe i pnie 2 × 2 | Opcja DR-O1 po CP-M3-1 | CP-M3-1 |
| M3-23 | Dynamika lasu, owoce drzew, gatunki obce | Poza M3 (M8, M4, M8); kwitnienie gruszy i czereśni w kliencie wchodzi (DR5) | CP-M3-2 |
| M3-24 | Własne liście i kształty krzewów (leszczyna, kruszyna, jałowiec) | M4 (podszyt, `docs/01` §8); w M3 tylko na osobne życzenie użytkownika jako opcja DR-O3 (1–1,5 dnia) | CP-M3-1 |
| M3-25 | Punkty kontrolne | Trzy: CP-M3-0 (plan), CP-M3-1 po DR4 i A/B nr 1, CP-M3-2 na końcu; pytania zebrane w jednym miejscu jak G.72 | CP-M3-0 |
| M3-26 | Martwy kod zastępstw M2 (`Species.substitutePath`, `TreeStandFeature.TWINS`, ficzery `ModTrees.M2_SHRUBS`) | `Species.substitutePath` i `TreeStandFeature.TWINS` usunąć przy okazji DR2 (świat bez zmian); lista `ModTrees.M2_SHRUBS` zostaje, bo z niej datagen pisze zachowane ficzery JSON krzewów M2 (do M9, stare datapacki) | CP-M3-1 |
| M3-27 | Pierwszy wybór typu składu i modrzewia w wydzieleniach | Typ składu z nowej soli `feature.stand.composition`, tylko w wydzieleniach gospodarczych (las naturalny bez zmian poza zasięgiem `SpeciesRanges.larch`); palety Tatr bez zmian | CP-M3-1 |

### 0.3 Stan wyjściowy (dane, na których stoi plan)

- Wszystkie 18 lasów `ForestBlend.FORESTS` ma drzewostan planera, w paletach nie ma zastępstw M2 (`PlannerPalettesTest`) [Ź `docs/04` „Stan po F7”].
- Kod siedliska ma zajęte 32 bity; `Association` ma 25 stałych na 5 bitach (maska 31), więc 7 wolnych miejsc [Ź R-tech §1.13; kod].
- `ForestNorms.Forest` ma 32 kolumny (31 kolumn 16 lasów, bo kosodrzewina ma tylko naturalną, i wiklina), bez BMśw i LMśw (`MIXED_*`), choć te lasy zajmują ok. 14% i 15% lądu trybu N [Ź kod; R-wyd §3.1].
- W1: 11 lasów wanilii → 8 lasów moda (grąd, las mieszany, buczyna niżowa, bór mieszany, bór świeży, świerczyna, buczyna karpacka, ols); brakuje 10 (bory suchy, wilgotny, bagienny, bażynowy, łęg jesionowo-olszowy, łęgi wiązowo-jesionowy i wierzbowo-topolowy, jedlina, olszyna górska, kosodrzewina) [Ź kod `VanillaForests` l. 62–72].
- Norma lasu bez jaskiń: przyjęta „na progu” (G.78); w M3 mierzona w dwóch sesjach; najsłabsze miejsca GAMEPLAY `oak_hornbeam_1` (0,672–0,719), REAL `lowland_beech_1` (0,681–0,720), GAMEPLAY `alder_carr_1` (0,696–0,729) [Ź R-wyd §1.2].
- Karta norm po PD1: 218 ✗, ok. 85 powierzchni, ok. 22 min, wartości niepowtarzalne między przebiegami (DP-207) [Ź BRIEF; R-tech §4].
- Pola trybu D: ok. 48% lądu D, bez reguły drzew (`arable_land`) [Ź R-wyd §3.1; R-eko §0 pkt 5]; wrzosowisko (0,5 drzewa na chunk) i torfowisko wysokie (0,3) mają reguły z F7 [Ź R-eko §1.2].

---

## 1. Cel i zakres

**Cel.** Gracz w każdym typie świata (Polska REAL i GAMEPLAY, tryby N i D, W1) widzi polski las w pełnym cyklu gospodarki (zręby, uprawy w rzędach, młodniki, brzeziny, drzewostany różnego składu), z kolorami pór roku najczęstszych domieszek (złoty modrzew, czerwona osika, kwitnąca grusza i czereśnia), z regionalnym charakterem (puszcze ze świerkiem na NE, kwaśne dąbrowy, łęgi z topolą białą) i z drzewami w krajobrazie rolniczym trybu D. Dowodem realizmu jest karta norm i spisy, a nie ocena zrzutów (G.36). Teren się nie zmienia.

### 1.1 Co wchodzi

| Warstwa | Zakres | Krok |
|---|---|---|
| Testy i bramki | karta werdyktami z przebiegiem według lasów, symulacja składu każdej kolumny, spis struktury mapy wydzieleń, test kompletności, `ForestIsolationTest`, jawne pułapy szans, uprząż `StandCostTest` z zapisem bloków, okna `determinism` dla grup lasów bez okna, kolumny karty BMśw i LMśw | DR0 |
| Mozaika lasu gospodarczego | typy składu wydzieleń: brzezina (oba tryby), w trybie D sośnina na siedlisku lasowym i świerczyna sadzona; modrzew poza Tatrami | DR1 |
| Nowe gatunki | osika (grupy klonalne), dąb bezszypułkowy | DR2 |
| Klasa wieku I | zręby z pniakami i biogrupami (gniazda w buczynach i jedlinach), uprawy w rzędach, młodniki | DR3 |
| W1 | wszystkie lasy moda, drzewa planera na równinach i łąkach wanilii, okno `determinism` W1 | DR4 |
| Gatunki krajobrazu | grusza polna (pełne drewno), czereśnia, kwitnienie w kliencie | DR5 |
| Drzewa poza lasem (tryb D) | pola, kępy śródpolne, wierzby głowiaste (`POLLARD`), torfowiska i wrzosowiska | DR6 |
| Zespoły regionalne | puszcze NE ze świerkiem (2 zespoły i typ składu), kwaśne dąbrowy, brzoza omszona | DR7 |
| Łęgi i grądy dokładniej | topola biała, klon polny, wiąz z nabiegami deskowatymi, grąd zboczowy | DR8 |
| Zamknięcie | przebieg zbiorczy, karta całości, spis gatunków panujących wobec LP i GUS, A/B nr 2, FPS, MSPT | DR9 |

### 1.2 Co nie wchodzi

| Poza M3 | Dokąd | Powód |
|---|---|---|
| podszyt i krzewy (w tym własne liście leszczyny, kruszyny, jałowca), runo zrębów (trzcinnik, malina, wierzbówka), krzewy kęp śródpolnych, bluszcz | M4 | piętra lasu (`docs/01` §8); krzewy tylko jako opcja DR-O3 na życzenie (M3-24) |
| owoce drzew (szyszki limby DP-163, jarząb DP-147, jabłka, gruszki) | M4 | fenologia owoców (M3-23) |
| lasy gór i wapieni (Sudety, Bieszczady, Pieniny, Jura), torfowiska górskie, gatunki tych lasów | M5 | wymagają krajobrazów; M3 nie zmienia terenu [Ź R-eko §2.7] |
| aleje przydrożne, sady, zieleń wsi, płoty upraw, linie oddziałowe | M5 / M8 | wymagają dróg, działek i wsi |
| gatunki obce (daglezja, dąb czerwony, robinia, wejmutka, sosna czarna) | M8 | `docs/01` §8 |
| dynamika lasu (wzrost upraw w czasie, sukcesja, wiatrołomy) | M8 | nowy koszt bez progu [Ź R-wyd §1.8 F] |
| nowy format kodu siedliska (T1), `ForestBlend` ponad 31 lasów (T2), tabele w JSON | gdy zabraknie miejsc (M4 / M5) | M3 nie dopisuje lasu do `ForestBlend.FORESTS` i potrzebuje 3 z 7 miejsc `Association` |
| nowe biomy | nie w M3 | nowy biom zmienia klasyfikator i udziały M2 [Ź R-eko §2.2] |
| fauna nowych drzew poza spisem wiewiórki i sójki | M6 / M7 | |

### 1.3 Opcje (każda osobno, po CP-M3-1, odcinane jako pierwsze)

| Id | Opcja | Dni [S] | Ryzyko |
|---|---|---|---|
| DR-O1 | drzewa pomnikowe z pniem 2 × 2 (dęby, lipy, buki, jodły; ≤ 1 na 20–50 chunków lasu naturalnego i skrajów [S]), cel `find monument_tree`; średni koszt prawie zerowy [Ź R-wyd §1.8 D] | 2–3 | high (planer, kolizje, ścinka, wspinaczka wiewiórki) |
| DR-O2 | gatunki rzadkie: cis (nowy archetyp, LITE drewno), wierzba iwa (bazie jako faza klienta), jabłoń dzika, świetlista dąbrowa z brekinią (czwarte miejsce `Association`, 29 z 32) [Ź R-eko §2.3, §3.2]; najwyżej jeden nowy archetyp | 2,5–3,5 | high |
| DR-O3 | własne liście i kształty leszczyny, kruszyny i jałowca (tylko na życzenie, M3-24) | 1–1,5 | high (rejestr, klient) |

### 1.4 Lista „Do kroku porządkowego” w M3

Stan: ok. 187 otwartych wpisów, ok. 60 dotyczy kodu drzew [Ź R-tech §5]. Wchodzą tylko wpisy, które blokują krok albo jego testy, oraz tanie wpisy w plikach, których krok i tak dotyka (M3-8 a).

| Krok | Wpisy | Powód |
|---|---|---|
| DR0 | DP-11, DP-118, DP-207, DP-137, DP-152, DP-199; sprawdzenie DP-160 | liczniki, karta jako stały test, lasy bez powierzchni |
| DR1 | DP-15, DP-17, DP-19 (jeśli w tych samych plikach) | `ForestStandMap`, `StandProfile` |
| DR2 | DP-10 (`SpeciesTraits`), DP-74, DP-75, DP-135 (ścinka), przy okazji DP-40, DP-41, DP-44, DP-188 (nabiegi), DP-57, DP-60, DP-61, DP-86, DP-159 (liście, sadzonki) | pierwszy nowy gatunek |
| DR3 | DP-31, DP-131 (martwe drewno w lesie gospodarczym), DP-16, DP-32 (pamięć planera), przy okazji DP-26, DP-30, DP-33, DP-35, DP-36, DP-45 | pniaki zrębów, koszt klasy I |
| przed A/B nr 1 | DP-211, DP-212 (próbnik) | fałszywe alarmy próbnika |
| DR4 | DP-208, DP-125, DP-120 | W1 z oknem `determinism` i mocniejszym spisem |
| DR5 | DP-2, DP-138 (planer, gdy grusza dostanie archetyp) | nowy kształt |
| DR8 | przy okazji DP-40, DP-41, DP-44 (nabiegi deskowate) | `RootPlan` |
| poza M3 | DP-147, DP-163 (owoce, M4), DP-52 (mech na kłodach, M4), DP-146, DP-149 (kosodrzewina), render (DP-1, 3, 4, 28, 37, 38, 42, 88, 89, 119, M9), kalendarz (DP-20, 56, 58), karta wycinka (DP-9, 12, 148, 153) | nie blokują kroków |

DP-39, DP-134, DP-145 i DP-209 (pomiary) obejmie A/B w dwóch sesjach bez osobnej pracy [Ź R-tech §5].

---

## 2. Zasady

Obowiązują Z1–Z10 (`docs/03` §1), ZW-1 … ZW-11 (`docs/04` §2), zasady pracy A1–A5, B1–B3, P4, P5, decyzje G.36 (bez recenzji wizualnych agentów, lista „Do sprawdzenia w grze” i paczka `.mrpack` po każdym kroku) i G.37 (mapa testów, `find` zamiast współrzędnych) oraz poniższe.

| # | Zasada | Po co |
|---|---|---|
| ZM-1 | **Teren bez zmian.** Złote pliki terenu i Tatr bit w bit przez całe M3. W1 nie ma złotego testu: zastępuje go teren okna `determinism` W1 (od DR4) | M3 to drzewa, nie M5 |
| ZM-2 | **Kolejność i sole bez zmian.** Nowe stałe `Species`, `AgeClass`, `TreeForm.Kind`, `Association` tylko na końcu; literały `derive("…")` zostają; nowe pola z nowymi solami (robocze: `feature.stand.composition`, `feature.stand.aspen_clone`, `feature.stand.young`, `feature.stand.thicket`, `feature.plantation.rows`, `feature.offfield.trees`, `feature.association.boreal`); `landscape/m1` nietknięte; migawka rejestru tylko z dopisanymi liniami (PW-11) | zapisy i determinizm |
| ZM-3 | **Pułapy szans jawne** (M3-20). Profil powyżej pułapu nie przejdzie testu | nowy las lub klasa nie zmienia drzewostanu starych lasów przez maksima globalne [Ź R-tech §1.3–1.4] |
| ZM-4 | **Test izolacji** (`ForestIsolationTest`, wzór `TatraIsolationTest`): dla każdego lasu, zespołu i typu składu plan drzewostanu poza nim i poza pasem przejścia jest identyczny z wyłączonym i włączonym wariantem; szerokość pasa z `ForestBlend` (45–50 m·k), nie dobierana pod wynik | zastępuje kolejne okna w grze |
| ZM-5 | **Bramka kosztu w każdym kroku drzewostanu** (§5.3) | brak zapasu normy |
| ZM-6 | **Zasięgi z rampy** (M3-11): współczynnik zasięgu na chunk z `SpeciesRamp`, nigdy bit w kodzie siedliska ani próg na krawędzi chunka | Z10, niezależność od kolejności chunków |
| ZM-7 | **Generacja nie stawia bloków sadzonek moda** w uprawach i młodnikach: `SpeciesSaplingBlock` rośnie losowym tickiem w drzewo 12–17 bloków (CP-B), więc uprawa zarosłaby lasem i dołożyła koszt ticków | brak dynamiki lasu (M8) i lagu |
| ZM-8 | **Dane gatunku w jednym miejscu.** Od DR2 nowa cecha gatunku idzie do `SpeciesTraits`, bez nowych `species == X` poza tabelą (pilnuje test kompletności) | koszt dopisania gatunku [Ź R-tech §2.3] |
| ZM-9 | **Gęstości bez źródła [S] w jednym miejscu palety** (drzewa pól, kęp, torfowisk, upraw), łatwe do przestrojenia po grze | brak fałszywej precyzji [Ź R-eko §6.5] |
| ZM-10 | **Mapa testów i strażnik gry** bez zmian: w trakcie kroku `test_plan.py <commit przed krokiem>`, na końcu jeden przebieg `--end`; przed każdym długim przebiegiem sprawdzenie gry użytkownika, czekanie zapisane w raporcie; recenzenci nie uruchamiają gier | G.37, pamięć „tests-lag-user-game” |

---

## 3. Kroki

**Tempo.** Wycinek: 61 kroków w 46 dni kalendarzowych; seria 7–8 kroków F lub FA to 4–5 dni bez przerw, krok F z 1–3 lasami ok. 0,5 dnia kalendarzowego na etap [Ź R-wyd §4.1–4.2]. Szacunki niżej to **dni pracy agentów** z etapem 2 i jedną rundą przeglądu, jak w `docs/04` §3. Gametesty i pomiary idą kolejno na jednej maszynie (ZW-11), więc kalendarz nie jest krótszy niż suma dni pracy (§7). Każdy krok to jedna praca agenta w dwóch etapach; **każdy etap kończy paczka dev `.mrpack` i lista „Do sprawdzenia w grze”** (3–6 punktów, miejsca przez `/polishforests find …`, `here`, `list`). Tier ryzyka według B1: **high** = 2 recenzentów, do 2 rund (generator, klasyfikator, mixiny, rejestr, datagen); low = 1 recenzent, 1 runda.

| Id | Krok | Dni [S] | Tier | Pomiar | Punkt |
|---|---|---|---|---|---|
| — | CP-M3-0: akceptacja planu | — | — | — | **CP-M3-0** |
| DR0 | testy i bramki: karta werdyktami, izolacja, pułapy, uprząż kosztu, kolumny BMśw i LMśw | 2–3 | **high** (generator bez zmiany świata) | baza `StandCostTest` | |
| DR1 | mozaika lasu gospodarczego: brzeziny, modrzew, sośniny i świerczyny sadzone (D) | 1,5–2 | **high** | bramka ≤ 1,02 | |
| DR2 | osika (grupy klonalne) i dąb bezszypułkowy | 2–2,5 | **high** | bramka ≤ 1,02 | |
| DR3 | zręby, uprawy w rzędach, młodniki | 2,5–3,5 | **high** | bramka ≤ 1,00 + przebieg kontrolny `load` | |
| DR4 | W1: wszystkie lasy moda, drzewa planera na równinach i łąkach | 2,5–3 | **high** | przebieg kontrolny W1 (raport) | |
| P1 | **A/B nr 1**, dwie sesje (§5.4) | 1–2 noce | — | pełny | |
| — | CP-M3-1: wieczór gry | 1–4 dni czekania | — | — | **CP-M3-1** |
| DR-R | (gdy reguła §5.3) OP3: szybszy kształt drzewa bez zmiany świata | 2–3 + ok. 4 h | **high** | bramka + jedna sesja `load` | |
| DR5 | grusza polna, czereśnia, kwitnienie w kliencie | 2–2,5 | **high** | bramka ≤ 1,02 | |
| DR6 | drzewa krajobrazu trybu D: pola, kępy, wierzby głowiaste, torfowiska | 2–2,5 | **high** | przebieg kontrolny trybu D (raport) | |
| DR7 | puszcze NE ze świerkiem, kwaśne dąbrowy, brzoza omszona | 2,5–3 | **high** | bramka ≤ 1,02 | |
| DR8 | łęgi i grądy: topola biała, klon polny, wiąz z nabiegami deskowatymi, grąd zboczowy | 1,5–2 | **high** | bramka ≤ 1,02 | |
| DR9 | zamknięcie: przebieg zbiorczy, karta całości, spisy, **A/B nr 2**, FPS, MSPT | 1,5–2 + 1–2 noce | low | pełny | **CP-M3-2** |
| **Razem rdzeń** | DR0–DR9 | **20–26** (+ DR-R 2–3) | | | |
| DR-O1 … DR-O3 | opcje (§1.3) | 5,5–8 | high | bramka | po CP-M3-1 |

### Kryteria wspólne kroków (KD)

Każdy krok zmieniający świat spełnia KD-1 … KD-8 (wzór KF-1 … KF-7 z kroków F i tabeli KM3 planu „fundamenty”). Krok wymienia tylko kryteria dodatkowe.

| # | Kryterium | Dowód |
|---|---|---|
| KD-1 | **Drzewostan:** pnie planera według N1 dla klasy wieku i typu składu; 0 kłód i liści wanilii jako pni w głębi lasów moda, oba typy świata | spis `habitats`, `vanilla_forests` |
| KD-2 | **Karta:** według §6.1; werdykty porównane z kartą przed krokiem (`table.py --compare`), przebieg dzielony według lasów kroku; lasy bez powierzchni jawnie „z symulacji” | `slice -PnormsForests=…`, `StandCensusSimulationTest` |
| KD-3 | **Zgodność:** złote pliki bit w bit; `determinism` bez paczki i z C2ME: teren identyczny, dekoracja różni się tylko w zakresie kroku (tryb krokowy jak `-PdeterminismStepUnderWood`), nowa referencja z opisem; w DR3 poza wybranymi 12% wydzieleń 0 różnic; `ForestIsolationTest` zielony dla lasów, zespołów i typów składu kroku; pułapy szans (ZM-3) bez zmian albo podniesione świadomie; stałe enumów na końcu, nowe sole | JUnit, gametest `determinism` |
| KD-4 | **Z10:** granice typów składu, klas wieku i zespołów nieregularne; rzędy upraw proste tylko wewnątrz wydzielenia | `ForestBlendTest`, `EcotoneTest`, `ecotones`, `vegetation` |
| KD-5 | **Bloki:** `checkDatagen`, `checkArt`, lint, `RegistrySnapshotTest` (liczba dopisanych linii w raporcie, 0 zmian istniejących), `WoodSetTest`, test kompletności; nowe gatunki z sadzonką S1 i ścinką G1 (ręcznie, FallingTree, Tree Harvester); zrzuty tylko tablic nowych gatunków (`slice -Psites=samples,leaves,saplings,axe,planks`), bez oceny wyglądu | JUnit, gametest `slice` |
| KD-6 | **Koszt:** bramka z §5.3 albo przebieg kontrolny (raport); przy porażce kolejność z §5.3 | `StandCostTest` |
| KD-7 | **Dokumentacja:** „Projekt DR<n>” i „Stan po DR<n>” w tym pliku, `runs.md` według `test_plan.py`, drobne wybory w `docs/00` H (z terminem punktu kontrolnego), 1–2 linie w BRIEF, lista „Do sprawdzenia w grze” 3–6 punktów z `find` (cele `find stand …`, `find association …`, `find solitary_tree` to nowy kod: dziś `find` ma tylko cel, `biome` i `zone` w `PolishForestsCommands`; krok dopisuje swoje podpolecenie), paczka `.mrpack`, czas czekania na grę użytkownika; jeden pełny `run-tests test` na koniec | raport kroku |
| KD-8 | **Obie skale, oba tryby** (i oba typy świata, gdy krok dotyczy W1 albo lasów obecnych w W1) | gametesty kroku |

### DR0. Testy i bramki (A, 2–3 dni)

- **Cel:** tanie i stałe sprawdzanie wierności, izolacji i kosztu, zanim pierwszy krok zmieni las; świat identyczny co do bloku. W grze nic nowego (jak V0).
- **Etap 1 (karta i spisy):** (1) karta porównywana werdyktami ✓/✗ (DP-118, DP-207), przebieg dzielony `-PnormsForests=<lasy>` (dziś nie istnieje ani w `build.gradle`, ani w `test_plan.py`), `table.py --compare` liczy nowe i znikłe ✗ według lasu, poprawka komentarza czasu karty w `test_plan.py` (ok. 22 min); (2) `StandCensusSimulationTest` dla każdej kolumny karty porównuje N1–N3 z normą (JUnit); (3) **kolumny `ForestNorms` BMśw i LMśw** (`MIXED_PINE_NATURAL/MANAGED`, `MIXED_FOREST_NATURAL/MANAGED`, liczby R-eko §2.1, tabela §6.2) i powierzchnie `-PfindSlicePlots` w obu skalach, także dla lasów bez powierzchni (M3-18); (4) spis struktury z mapy wydzieleń (JUnit, obszar ok. 50 × 50 km w obu skalach, bez gry): udziały gospodarczy/naturalny, klas wieku i (od DR1) typów składu według trybu; (5) test kompletności gatunku i lasu (każdy gatunek z `SpeciesShape` ma pień, okorowany, nabieg, liście, krzywą, sadzonkę, ficzer, przepis tekstur, tłumaczenia, łup, tagi; każdy las ma profil, normy albo wpis „z symulacji” z powodem, okno `determinism` albo powód) [Ź R-tech §2.3 C]; DP-199, DP-11.
- **Etap 2 (izolacja, pułapy, koszt):** (6) jawne pułapy szans i rozmiar tablic `gapChanceMax`, `nestChanceMax` z `AgeClass.values().length` (M3-20); (7) `ForestIsolationTest` dla 18 lasów i limbowej świerczyny; (8) okna `determinism` dla grup lasów bez okna: bory F4, jedlina z buczyną karpacką, olszyna z łęgami (jedno okno na grupę, referencja PD1 dla starych okien bez zmian); (9) uprząż `StandCostTest` z zapisem bloków do bufora w pamięci, miejscami wszystkich 18 lasów i miejscem na nowe klasy wieku i zespoły; wynik bazowy na kodzie PD1; (10) próba wykonalności zasięgów Dbb i modrzewia przez `SpeciesRamp` z pól O, P i wysokości chunka (M3-11); jeśli się nie da, zapis i T1 przed DR1; (11) sprawdzenie DP-160 po C1.
- **Przeniesione do kroków, które ich używają** (żeby DR0 zmieścił się w 2–3 dniach; R-tech §6.2 szacuje pełne T0 na 4–6 dni): `SpeciesTraits` i DP-10 do DR2, DP-16 i DP-32 do DR3, DP-211 i DP-212 przed A/B nr 1.
- **Pliki:** `worldgen/norms/*`, `tools/norms/table.py`, `tools/dev/test_plan.py`, `build.gradle` (`-PnormsForests`), `worldgen/tree/ForestStandMap`, `feature/plan/TreeStandPlan`, `src/test/.../StandCensusSimulationTest`, `StandCostTest` z `StandCostHarness` (dziś 8 miejsc), nowe `ForestIsolationTest`, `StandStructureCensusTest`, `CompletenessTest` (nazwy robocze), `src/test/resources/slice_plots.txt`, `src/gametest/.../DeterminismClientGameTest`.
- **Testy:** według `test_plan.py <commit przed DR0>` (obszary `unit`, `generation`, `norms`); karta `slice -Psites=none` raz w całości; `determinism` (stare okna 0 różnic, nowe okna z referencją).
- **Pomiar:** baza `StandCostTest` (ok. 0,5 h, spokojna maszyna).
- **Ukończony, gdy:** hasz planów (OP2) identyczny, stare okna `determinism` 0 różnic wobec referencji PD1, złote pliki bit w bit; karta daje te same werdykty dwa razy z rzędu (218 ✗ jak po PD1 plus wynik kolumn BMśw i LMśw); przebieg karty jednego lasu ≤ 5 min [S]; spis struktury podaje udziały D9 85/15 i klas wieku według profili (`StandProfile.DEFAULT` 20/58/22, V9-b) ±2 p.p.; test kompletności i `ForestIsolationTest` zielone; wiadomo, czy M3-11 jest wykonalne.
- **Do sprawdzenia w grze:** stary świat z paczki PD1 wczytuje się bez zmian; nowe chunki obok starych bez szwu (`find biome oak_hornbeam_forest`); w raporcie kroku karta BMśw i LMśw (gdzie odbiega od normy).
- **Dni:** 2–3. **Tier:** high (zmiana `ForestStandMap` i `TreeStandPlan` przy identycznym świecie, chroniona haszem planów i `determinism`).

### DR1. Mozaika lasu gospodarczego (A, 1,5–2 dni)

- **Cel:** idąc przez cztery najczęstsze lasy, gracz mija wydzielenia różnego składu: jasne brzeziny, złote jesienią modrzewie, a w trybie D sośniny na żyznych siedliskach i rzędy sadzonych świerków.
- **Etap 1:** pole **typu składu wydzielenia gospodarczego** w `ForestStandMap` (nowa sól `feature.stand.composition`, granice jak wydzielenia, ZW-6): podstawowy (ZHL jak dziś), brzezina (Brz 50–80, So 10–30, Św 0–30 NE; 8–10% wydzieleń gospodarczych Bśw, BMśw, LMśw, Bw, BMw [S R-eko §2.6]), w trybie D sośnina na siedlisku lasowym (20–30% gospodarczych LMśw i grądu) i świerczyna sadzona poza flagą świerka (5–10% BMśw i LMśw) [S R-eko §4.4] (M3-12); nowe podpolecenie `find stand birch|pine_planted|spruce_planted` (dziś go nie ma).
- **Etap 2:** **modrzew poza Tatrami** bez nowych bloków: domieszka Md 0–20% okapu gospodarczego BMśw, LMśw, grądu, jedliny i buczyn [Ź R-eko §2.1, §3.2]; w lesie naturalnym tylko w zasięgu `SpeciesRanges.larch` przez `SpeciesRamp` (ZM-6); palety Tatr bez zmian; martwe drewno brzozy (złomy, posusz).
- **Pliki:** `worldgen/tree/ForestStandMap`, `StandProfile`, `StandMap`, `feature/TreeStandFeature`, `plan/TreeStandPlan`, `plan/SpeciesRamp`, `habitat/SpeciesRanges`, datagen `ModVegetation`, `command/HabitatTargets`, `PolishForestsCommands`.
- **Testy:** `test_plan.py` (obszary `generation`, `norms`); `StandMapTest` z udziałami typów; spis struktury (typy składu według trybu); karta czterech lasów wycinka i BMśw, LMśw (kolumny z DR0); `habitats`, `ecotones`, `determinism` z nową referencją (zmiana tylko w wydzieleniach gospodarczych z typem innym niż podstawowy i w modrzewiach).
- **Pomiar:** bramka `StandCostTest` ABBA, lasy pomiaru ≤ 1,02.
- **Ukończony, gdy:** KD-1 … KD-8; udziały typów w spisie struktury ±2 p.p. od celu; w trybie N 0 sośnin i świerczyn sadzonych; 0 modrzewi w lesie naturalnym poza zasięgiem, granica zasięgu nie biegnie wzdłuż krawędzi chunka (test rampy na kracie); w Tatrach 0 różnic bloków; `ForestIsolationTest` dla każdego typu składu.
- **Do sprawdzenia w grze:** `find stand birch` w obu skalach; jesienią (X) złote modrzewie w `find biome mixed_pine_forest`, zimą nagie; w trybie D `find stand spruce_planted` i `find stand pine_planted` (`here` pokazuje siedlisko lasowe pod sosnami); szew przy starych chunkach (M3-9).
- **Dni:** 1,5–2. **Tier:** high (zmienia nowe chunki czterech najczęstszych lasów).

### DR2. Osika i dąb bezszypułkowy (A, 2–2,5 dnia)

- **Cel:** czerwone jesienią grupy osik na skrajach i w lukach, dąb bezszypułkowy w borach mieszanych i lasach mieszanych; pełny skład ZHL najczęstszych siedlisk.
- **Etap 1:** `SpeciesTraits` w zakresie potrzebnym nowym gatunkom (iglasty, zimozielony, odrośla, marcescencja, złomy) z DP-10 (ZM-8); wpis gatunku w `tools/art` (jeden słownik na gatunek: kora, czoła, okorowany, sadzonka, gałązki; wynik bit w bit) [Ź R-tech §2.3 F]; usunięcie martwego kodu zastępstw M2 (M3-26); **osika** `ASPEN` (stała na końcu `Species`): archetyp SLENDER, wąska wysoka korona, kora zielonkawoszara z ciemną podstawą, jesień żółta do czerwonopomarańczowej, drewno topoli wanilii, sadzonki S1, ścinka G1, martwe drewno (złomy).
- **Etap 2:** grupy klonalne osiki z odrośli korzeniowych: osobne pnie w promieniu kilku–kilkunastu bloków od drzewa matecznego, wybierane w planie drzewostanu (`TreeStandPlan`, nowa sól `feature.stand.aspen_clone`); odrośla pniakowe olszy z F2 (`SpeciesShape.stoolChance`, `TreeShapePlan`) dają kilka pni jednego drzewa, więc tu się nie nadają, domieszka 1–5% w BMśw, LMśw, LMw, Lśw, pionier skrajów i luk [S R-eko §3.2]; **dąb bezszypułkowy** dla stałej `SESSILE_OAK`: archetyp BROAD (węższa, regularniejsza korona), własna kora i liście z marcescencją jak dąb, drewno dębu wanilii; zasięg `SpeciesRanges.sessileOak` przez `SpeciesRamp`; palety BMśw (So 70 / Dbb 20), LMśw, grądu Galio-C. i buczyny (domieszka) według ZHL [Ź R-eko §2.1, §2.5].
- **Pliki:** nowy `worldgen/tree/SpeciesTraits`, `habitat/Species`, `SpeciesRanges`, `tree/SpeciesShape`, `block/TreeTrunk`, `StrippedTrunk`, `RootFlare`, `TreeFoliage`, `ModBlocks` (stałe na końcu), `season/FoliageCurve`, `DeadwoodPlan`, `plan/TreeStandPlan` (grupy klonalne), datagen (`ModTrees`, `ModVegetation`, modele, łup, tagi, lang), `tools/art`.
- **Testy:** KD-5 (`RegistrySnapshotTest` z opisem: ok. +24 bloki [S R-tech §2.1]), karta BMśw, LMśw, grądu, buczyny, `determinism`, `fauna -PfaunaOnly=squirrel` tylko na tablicy prób (wiewiórka na pniach osiki).
- **Pomiar:** bramka ≤ 1,02 (grąd i buczyna to lasy pomiaru).
- **Ukończony, gdy:** KD-1 … KD-8; w powierzchniach BMśw w zasięgu Dbb dąb bezszypułkowy to ≥ 1/3 dębów [Ź R-eko §2.1 N3]; grupy osiki ≥ 3 pnie w ≥ 50% wystąpień [S]; karta BMśw i LMśw: Md i Os w N3 w zakresie normy, liczba ✗ nie wyższa niż po DR1; nowe gatunki ścinane w całości.
- **Do sprawdzenia w grze:** jesienią czerwone kępy osik w `find biome mixed_forest`; dęby o węższej koronie w `find biome mixed_pine_forest` w zachodniej części świata; ścięta osika daje kłody topoli, dąb bezszypułkowy kłody dębu; sadzonki obu w trzech rozmiarach; wiewiórka na osice nie utyka.
- **Dni:** 2–2,5. **Tier:** high (nowe bloki, rejestr tylko dopisywany, datagen).

### DR3. Zręby, uprawy w rzędach i młodniki (A, 2,5–3,5 dnia)

- **Cel:** najbardziej „polski” widok lasu gospodarczego: zrąb z pniakami i kępą starych drzew, obok uprawa sosny w rzędach, dalej ciemny gęsty młodnik.
- **Etap 1 (mapa i zręby):** nowe stałe na końcu `AgeClass` (`CLEARCUT`, `PLANTATION`, `THICKET`; robocze); nowa sól `feature.stand.young` wybiera **12% istniejących wydzieleń gospodarczych**, pozostałe wydzielenia identyczne co do bloku (M3-15: 3/4/5/17,6/51/19,4%); świadome włączenie ścieżki `standsVary` tylko dla wybranych wydzieleń [Ź R-tech §1.3]; las naturalny bez zmian; **zrąb**: pniaki w rozstawie poprzedniego drzewostanu (8–10 na chunk [Ź R-eko §4.3]), stosy gałęzi z cienkich pni r 1–2, 1–2 biogrupy starodrzewu (do 5% zrębu), szerokość ≥ 15 bloków, skraj z płaszczem jak skraj lasu (F7); kolumny stref nadwodnych i źródlisk w wybranym wydzieleniu zostają drzewostanem sprzed kroku; w buczynach i jedlinach gniazda zamiast zrębów (bez podnoszenia pułapu gniazd); martwe drewno klasy I (3,6 m³/ha, w 60% pniaki [Ź R-eko §4.3]) z DP-31 i DP-131; cel `find stand clearcut`.
- **Etap 2 (uprawy i młodniki):** **uprawa** z nowego czystego `tree/PlantationPlan` (ZW-1): drzewka 1–3 bloki z planera (pień r1 i liście), bez korzeni, martwego drewna i terytoriów koron, nigdy bloki sadzonek (ZM-7); rzędy według M3-13, gęstość startowa M3-14 (40–48 na chunk); bruzdy według M3-21; gatunki według typu składu (DR1) i odnowień ZHL; **młodnik**: drzewa 3–8 bloków z `TreeShapePlan` w rozmiarze młodym, zwarcie 80–100%, drugi wzór kandydatów z nową solą `feature.stand.thicket` (wzór M2 bez zmian, ZW-2), bez terytoriów koron i korzeni, gęstość startowa 40–64; DP-16, DP-32; cele `find stand plantation|thicket`.
- **Pliki:** `tree/AgeClass`, `StandProfile`, `ForestStandMap`, nowy `tree/PlantationPlan`, `TreeShapePlan` (rozmiar młody), `CrownTerritories`, `feature/TreeStandFeature`, `plan/TreeStandPlan`, `DeadwoodPlan`, `DeadwoodFeature`, `ModVegetation`, `ForestNorms` (nowe kolumny §6.2), `HabitatTargets`.
- **Testy:** `test_plan.py` (`generation`, `norms`); nowe JUnit `PlantationPlanTest` (rozstaw rzędów, brak podstaw na wodzie, niezależność od kolejności chunków), `StandMapTest` i spis struktury (udziały klas ±1 p.p. od M3-15); **test izolacji na mapie**: wydzielenia spoza wybranych 12% identyczne; `determinism` (nowa referencja, zmiany tylko w wybranych wydzieleniach gospodarczych); karta wszystkich lasów z nowymi kolumnami uprawy, młodnika i zrębu (symulacja i gra); `habitats` (N1 według klas), `ecotones`, `vegetation`, `present_day`, `vanilla_forests`.
- **Pomiar:** bramka ≤ 1,00 w lasach pomiaru (ABBA); **miejsca `StandCostTest` dla uprawy, młodnika i zrębu** z budżetem: plan ≤ 1,46 ms na chunk (REAL grąd po OP2 [Ź R-wyd §1.10]), liście na chunk ≤ grąd (1000–1500 [Ź `docs/04` §8 R1]); przebieg kontrolny `load` (1 sesja, 2 rundy, raport): czy któreś z 16 miejsc pomiaru trafiło na klasę I (zapis, miejsca zostają). Przy porażce kolejność z §5.3.
- **Ukończony, gdy:** KD-1 … KD-8; wydzielenia spoza 12% bez różnic (test izolacji na mapie); w lasach naturalnych 0 zrębów i upraw; 0 zrębów w strefach nadwodnych; **0 bloków sadzonek w uprawach i młodnikach** (spis); uprawa w zakresie M3-14, młodnik ze zwarciem ≥ 80%, zrąb 8–10 pniaków na chunk (±20%); nowe kolumny bez ✗ w N1, N2, N10; złote pliki bit w bit (bruzdy).
- **Do sprawdzenia w grze:** `find stand clearcut` (pniaki w regularnym rozstawie, kępa starych drzew), `find stand plantation` (rzędy czytelne z 8–32 bloków), `find stand thicket` (od środka ciemno i gęsto) w obu trybach i skalach; drzewko uprawy ścięte ręką i FallingTree; po kilku dniach gry uprawa nie rośnie (brak sadzonek); wiewiórka na młodniku nie utyka.
- **Dni:** 2,5–3,5. **Tier:** high (LIGHT młodników, zmiana wydzieleń wszystkich lasów, fauna na nowych kształtach).

### DR4. W1: wszystkie lasy moda i drzewa planera na równinach i łąkach (A, 2,5–3 dni)

- **Cel:** w świecie wanilii z polskimi lasami gracz spotyka wszystkie typy lasu moda i nie widzi już wanilijnych dębów i brzóz obok nich.
- **Etap 1 (najpierw zabezpieczenie):** **okno W1 w `determinism` (DP-208) jako pierwszy podkrok, z referencją na kodzie przed zmianą** (teren okna zastępuje brakujący złoty test W1, ZM-1); potem brakujące 10 lasów przez typ siedliskowy z map wanilii (wysokość, klimat kolumny C2, odległość od rzek wanilii) zamiast kodu kanonicznego: bory suchy, wilgotny, bagienny i bażynowy, łęgi przy rzekach wanilii, łęg jesionowo-olszowy, jedlina i olszyna górska w górach, kosodrzewina nad granicą lasu; kosodrzewina i część borów wymagają zastąpienia biomów nieleśnych wanilii (szersza zmiana W1-a, lista reguł jako drobne wybory w `docs/00` H); zasięgi Dbb i modrzewia w W1 przy stałych O = 0,45 i P = 0,65 zależą tylko od wysokości H (M3-11; reguła przeliczenia H jako drobny wybór).
- **Etap 2:** drzewa planera w `plains`, `sunflower_plains`, `meadow`: drzewa `SOLITARY` i kępy (wzór F7) zamiast drzew wanilii, przez mixin filtrujący dekorację drzew wanilii w tych biomach; `grove` jest dziś w `KEPT` (decyzja W1-a: bez polskiego odpowiednika), więc zamiana na świerczynę to drobny wybór do CP-M3-1 (domyślnie: zamienić); dżungle, namorzyny, blady ogród, gaj wiśniowy, `dappled_forest` i sawanny zostają wanilijne; wsie bez zmian; mocniejsze kryterium pni w `vanilla_forests` (DP-125), biom powierzchni na wysokich szczytach (DP-120); 2 miejsca pomiaru W1 (raport, M3-19).
- **Pliki:** `worldgen/vanilla/VanillaForests`, `VanillaForestWorld`, `mixin/ChunkGeneratorVanillaForestsMixin` i nowy mixin dekoracji, `ModVegetation`, gametesty `DeterminismClientGameTest`, `vanilla_forests`, `ForestPerformance`.
- **Testy:** `test_plan.py` (`mixins`, `generation`): `vanilla_forests`, `determinism` z oknem W1; `caves` i `cave_biomes` w W1 tylko, gdy mapa je wypisze; „Polska” 0 różnic.
- **Pomiar:** przebieg kontrolny 2 miejsc W1 wobec świata Default bez moda (raport, bez progu).
- **Ukończony, gdy:** KD-1 w W1 dla każdego obecnego lasu; każdy z 18 lasów osiągalny przez `find biome` w W1 dla ziarna testowego; teren okna W1 bez różnic wobec referencji sprzed zmiany (poza świadomie zastąpionymi biomami nieleśnymi, opisanymi w raporcie); 0 kłód wanilii jako pni na równinach i łąkach poza strukturami; „Polska” bez zmian.
- **Do sprawdzenia w grze:** nowy świat W1: `find biome dry_pine_forest`, `find biome elm_ash_forest`, `find biome dwarf_pine_scrub`; równina wanilii z samotnymi drzewami planera; wsie bez drzew w środku zabudowy; brzeg lasu moda bez wanilijnych dębów.
- **Dni:** 2,5–3. **Tier:** high (mixiny, struktury, brak złotego testu W1, zmiana W1-a).

### DR5. Grusza polna, czereśnia i kwitnienie (A, 2–2,5 dnia)

- **Cel:** dwa gatunki krajobrazu rolniczego i skrajów; wiosną białe kwitnienie przed liśćmi.
- **Etap 1:** **grusza polna** `WILD_PEAR`: korona kulista, krzywa; grusza leży poza 7 archetypami [Ź R-tech §1.1], więc albo nowy archetyp (najwyżej jeden w kroku, hasz planów starych archetypów bez zmian), albo BROAD z parametrami, jeśli spis kształtu wystarczy; pełny zestaw drewna (M3-4, `WoodSet`); DP-2, DP-138 przy okazji.
- **Etap 2:** **czereśnia** `WILD_CHERRY` (SLENDER z okółkami, kora czerwonobrązowa w poziome pasy, drewno wiśni wanilii); kwitnienie jako faza modelu klienta (`SeasonalModel`, kafel kwiatów z `tools/art`, bez stanu bloku, ZW-5); miejsca: łąki świeże (reguły `SOLITARY` z F7), skraje lasów, czereśnia 1–3% w grądzie; pola dopiero w DR6.
- **Pliki:** jak DR2, do tego `tree/SpeciesShape` (enum archetypów, nowa stała na końcu) i `tree/TreeShapePlan` (archetyp, jeśli potrzebny), klient `SeasonalModel`, `ClientSeasonModels`, `season/FoliageCurve`.
- **Testy:** KD-5; testy `*season*` (faza kwitnienia); `determinism`, karta grądu.
- **Pomiar:** bramka ≤ 1,02 (grąd to las pomiaru).
- **Ukończony, gdy:** KD-1 … KD-8; kwitnienie widoczne w liczbach stanów modeli klienta (IV–V), bez nowego stanu bloku; czereśnia w N3 grądu ≤ 5% [S].
- **Do sprawdzenia w grze:** w IV–V kwitnące grusze i czereśnie (`find biome hay_meadow`, skraj `find biome oak_hornbeam_forest`); ścięta grusza daje własne kłody i deski; sadzonki w trzech rozmiarach.
- **Dni:** 2–2,5. **Tier:** high (pełny zestaw drewna, kształt spoza archetypów, faza klienta).

### DR6. Drzewa krajobrazu trybu D i torfowisk (A, 2–2,5 dnia)

- **Cel:** pojedyncze drzewa i kępy na polach trybu D, wierzby głowiaste przy rowach; uczciwie: na polu średnio jedno drzewo na 20–50 chunków [S], więc pola nadal są otwarte, ale przestają być „wyczyszczone”.
- **Etap 1:** forma `POLLARD` na końcu `TreeForm.Kind`: wierzba biała ogłowiona na 2–3 bloki z głową prostych pędów; `TreeForm` to dziś same mnożniki, więc głowa wymaga nowego kodu w `TreeShapePlan` (hasz planów innych form bez zmian); rzędy co 5–8 bloków przy rowach i ciekach klasy C, na łąkach wilgotnych i w szpalerach `tree_row`.
- **Etap 2:** pole `arable_land`: samotne drzewa (grusza, dąb, lipa, czereśnia `SOLITARY`) 0,02–0,05 na chunk na płaskim (nachylenie < 5°), kępy śródpolne 10–30 m co 50–100 chunków na wypukłościach i przy oczkach [S R-eko §2.8] (ZM-9); torfowiska i wrzosowiska: wrzosowisko (0,5) i torfowisko wysokie (0,3) mają reguły z F7 [Ź R-eko §1.2], więc tylko doprecyzowanie (rampa gęstości torfowiska wysokiego od kopuły do okrajka, sukcesja brzozy, osiki i sosny płatami na wrzosowisku); torfowisko niskie (`fen`, dziś bez reguły drzew) 0,15–0,3 drzewa na chunk [S].
- **Pliki:** `tree/TreeForm`, `TreeShapePlan`, datagen `ModTrees.FORMS`, reguły pól w `ModVegetation`, `HabitatTargets` i `PolishForestsCommands` (nowy cel `find solitary_tree`).
- **Testy:** `present_day`, `vegetation`, `habitats` (nowy spis drzew poza lasem: drzewa na chunk pola, łąki, torfowiska), `determinism` (okna trybu D); lasy w trybie N 0 różnic.
- **Pomiar:** przebieg kontrolny miejsca trybu D (raport wobec A/B nr 1); koszt na chunk pola ≤ 0,8 ms [Ź R-wyd §1.8 E]; miejsca normy (tryb N) bez zmian palet lasu.
- **Ukończony, gdy:** KD-1, KD-3 … KD-8; pole 0,02–0,05 drzewa na chunk (±30%), 0 drzew na wodzie, na nachyleniu ≥ 5° i w strukturach; wierzby głowiaste tylko przy wodzie i w szpalerach.
- **Do sprawdzenia w grze:** tryb D: `find solitary_tree` i `find biome arable_land` (czy gęstość drzew na polach wygląda dobrze: za mało, dobrze, za dużo; strojenie przy CP-M3-2), `find zone tree_row` (wierzby głowiaste), `find biome raised_bog` (rampa od kopuły), kępa śródpolna.
- **Dni:** 2–2,5. **Tier:** high (nowy kod formy w planerze, gęstości bez źródła).

### DR7. Puszcze NE ze świerkiem, kwaśne dąbrowy i brzoza omszona (A, 2,5–3 dni)

- **Cel:** inny charakter regionów: na północnym wschodzie ciemne lasy ze świerkiem i brzozą omszoną, na zachodzie i południu jasne dąbrowy.
- **Etap 1:** trzy nowe wpisy na końcu `Association` (25 → 28 z 32, M3-10): `SPRUCE_OAK` (Querco-Piceetum w LMw, Św 40–70, w zasięgu świerka O < 0,3), `SPRUCE_BOG` (Sphagno-Piceetum na LMb i w borze bagiennym NE, Św 60–90, Brz 10–30), `ACIDOPHILOUS_OAK` (kwaśne dąbrowy w LMśw i LMw na stokach S i wypukłościach w zasięgu Dbb, Dbb 60–90, z Bk przy fladze buka) [Ź R-eko §2.2, §2.4]; Vaccinio-Piceetum jako typ składu BMśw przy fladze świerka (mechanizm DR1); mozaika zespołów z nową solą i pasem przejścia jak zespoły Tatr (TT3).
- **Etap 2:** **brzoza omszona** `DOWNY_BIRCH` (M3-16) w Bb, BMb, Ol, Bw, zespole `SPRUCE_BOG` i na torfowiskach (forma `MULTI_STEM` brzozy dziś tylko w BMb, M3-16); martwe drewno świerka (wykroty, posusz) i dębu (posusz, złomy konarów); kolumny karty trzech zespołów (symulacja i powierzchnie, gdzie trafiają); nowe podpolecenie `find association spruce_oak|spruce_bog|acidophilous_oak` (dziś go nie ma; w DR8 dochodzi `slope`).
- **Pliki:** `habitat/Association`, `HabitatClassifier`, `Calibration`, `StandProfile`, `ModVegetation`, `ForestNorms` (zespoły jako `Site`), `HabitatTargets`, `PolishForestsCommands`, pliki gatunku jak DR2.
- **Testy:** `test_plan.py` (klasyfikator wybierze też złoty test; teren bit w bit), `ForestIsolationTest` (las mieszany i bory poza zespołami bez zmian), `habitats`, `determinism`, karta, KD-5.
- **Pomiar:** bramka ≤ 1,02 (ols i bór bagienny to lasy pomiaru); koszt planera nowych zespołów ≤ 1,46 ms na chunk.
- **Ukończony, gdy:** KD-1 … KD-8; udziały zespołów w zasięgu ±5 p.p. od celu (30–50% LMw, ok. 20% LMb, 15–25% LMśw w zasięgu Dbb [S R-eko §2.2, §2.4]); świerczyny NE tylko przy O < 0,3; biomy kolumn i udziały biomów bez zmian (nowy zespół zmienia tylko pole kodu siedliska); zajętość `Association` 28 z 32.
- **Do sprawdzenia w grze:** `find association spruce_oak` (ciemna świerczyna z wykrotami), `find association acidophilous_oak` w obu skalach; przejście dąbrowy w las mieszany bez prostej linii; brzoza omszona w `find biome alder_carr`.
- **Dni:** 2,5–3. **Tier:** high (klasyfikator, nowe chunki starych światów, nowy gatunek).

### DR8. Łęgi i grądy dokładniej (A, 1,5–2 dni)

- **Cel:** srebrne topole białe w łęgach, złote jesienią klony polne, lipy na stromych zboczach dolin, wiązy z nabiegami deskowatymi.
- **Etap 1:** **topola biała** `WHITE_POPLAR` (szeroka nieregularna korona, biało-szara kora, jasny spód liści w teksturze, drewno topoli wanilii, kępy z odrośli jak osika; Populetum albae 30–70%); istniejąca `POPLAR` zostaje topolą czarną (bez zmiany id); **klon polny** `FIELD_MAPLE` (a2 łęgu wiązowo-jesionowego i grądów S i W, często wielopniowy, drewno klonu).
- **Etap 2:** paleta zespołu `SLOPE` (grąd zboczowy: Lp 40–70, Kl, Db, Wz, Gb) [Ź R-eko §2.5], kolumna karty `Site.SLOPE`; wiąz z nabiegami deskowatymi w łęgu wiązowo-jesionowym (forma w `RootPlan`, przy okazji DP-40, DP-41, DP-44).
- **Pliki:** jak DR2, do tego `RootPlan`, `ForestNorms`.
- **Testy:** KD-5, `determinism`, karta grądu i łęgów, `ForestIsolationTest` dla `SLOPE`.
- **Pomiar:** bramka ≤ 1,02 (grąd i `floodplain_1` to miejsca pomiaru).
- **Ukończony, gdy:** KD-1 … KD-8; topola biała panuje w ≥ 30% pni Populetum albae [Ź R-eko §1.1]; klon polny w N3 grądów ≤ 5% [S]; 0 nowych ✗ w grądzie i łęgach.
- **Do sprawdzenia w grze:** `find biome willow_poplar_forest` (topole białe), `find biome elm_ash_forest` jesienią i nabiegi wiązów, `find association slope` (lipy na zboczu doliny).
- **Dni:** 1,5–2. **Tier:** high (nowe bloki, datagen).

### DR9. Zamknięcie M3 (A, 1,5–2 dni i A/B nr 2)

- **Zakres:** przebieg zbiorczy (`test_plan.py <commit przed DR0> --end`, jeden pełny `run-tests test`, `determinism` bez paczki i z C2ME); karta norm całości `docs/m3/karta-norm-m3.md` (wszystkie lasy, obie skale, tryby N i D); spis struktury i **spis gatunków panujących** w trybie D wobec danych LP i GUS (brzoza 5–10% wydzieleń gospodarczych [Ź R-eko §1.4: 7,5%], sosna w udziale borów ±5 p.p.; tam, gdzie dane „dw”, tylko raport) i w trybie N wobec roślinności potencjalnej; **A/B nr 2** w dwóch sesjach z przelotami FPS nad okapem nowych drzewostanów (raport, ≤ +0,5 ms czasu klatki) i MSPT fauny na spokojnej maszynie; spis `fauna -Psites=habitats` dla wiewiórki i sójki na nowych pniach; zbiorcza lista „Do sprawdzenia w grze” na jeden wieczór; stan w tym pliku, BRIEF, `docs/01` §8.
- **Testy:** `test_plan.py <commit przed DR0> --end` (jeden pełny `run-tests test`), `determinism` bez paczki i z C2ME, karta całości `slice -Psites=none`, `habitats` (spis gatunków panujących), `fauna -Psites=habitats`, `performance` (A/B nr 2, FPS, MSPT); strażnik gry przed każdym przebiegiem.
- **Ukończony, gdy:** testy PASS poza znanymi i opisanymi odstępstwami; werdykty A/B według §5; karta bez nowych ✗ wobec stanu po DR8 poza opisanymi; lista odstępstw z wariantami (B3) i pytania zebrane w jednym miejscu (jak G.72) do CP-M3-2.
- **Do sprawdzenia w grze:** zbiorcza lista na jeden wieczór (≤ 10 punktów, z `find`): las gospodarczy N i D, W1, pola trybu D, puszcze NE i dąbrowy, łęgi, kwitnienie w IV–V i kolory w X; nowy świat i stary świat z paczki PD1.
- **Dni:** 1,5–2 (+1–2 noce). **Tier:** low.

### DR-R. OP3: szybszy kształt drzewa bez zmiany świata (warunkowo, 2–3 dni + ok. 4 h)

- **Kiedy:** według reguły §5.3 (po A/B nr 1) albo wcześniej, gdy bramka DR3 nie przejdzie po zmniejszeniu gęstości.
- **Zakres:** `TreeShapePlan.columns`, `countLeaves`, `distances`, `hollowAt` (ok. 73% kosztu planera w teście kosztu) [Ź R-wyd §1.10], bez zmiany świata.
- **Testy:** według `test_plan.py <commit przed DR-R>` (`unit`, `generation`): `TreeShapePlanTest` (hasz planów), `determinism` 0 różnic, `costTest`, bramka `StandCostTest`, jedna sesja `load`; strażnik gry.
- **Ukończony, gdy:** hasz planów, `determinism` 0 różnic, złote pliki bit w bit; `costTest` ≤ 0,90 × bazy i zysk FEATURES w tej samej sesji ≥ 3%; jedna sesja `load` (norma i tak w dwóch sesjach w DR9).
- **Do sprawdzenia w grze:** nic nowego (płynność generacji przy locie).
- **Dni:** 2–3 (+ ok. 4 h maszyny). **Tier:** high.

---

## 4. Punkty kontrolne

| Punkt | Kiedy [S] | Co użytkownik ogląda | Co rozstrzyga |
|---|---|---|---|
| **CP-M3-0** | przed DR0 | ten plan (bez gry) | M3-1 … M3-8; reszta domyślnie |
| **CP-M3-1** | po DR4 i A/B nr 1, ok. 12.–20. dnia (DR-R po nim do ok. 23. dnia) | jeden wieczór gry z paczki dev: „Polska” N i D (brzeziny, modrzewie i osiki jesienią, dąb bezszypułkowy, zręby, uprawy, młodniki, sośniny D), W1 (wszystkie lasy, równiny bez drzew wanilii); zbiorcza lista ≤ 10 punktów; raport A/B nr 1 i karta BMśw i LMśw | gęstość upraw i młodników, częstość zrębów; DR-R według reguły (wynik, nie wybór); opcje DR-O1 … DR-O3; drobne wybory DR0–DR4 (M3-9 … M3-22, M3-24, M3-26, M3-27) |
| **CP-M3-2** | po DR9, ok. 23.–37. dnia | wieczór gry: tryb D (pola, wierzby głowiaste, kwitnienie), puszcze NE i dąbrowy, łęgi; karta całości, spis gatunków panujących, A/B nr 2 | przyjęcie M3, odstępstwa (B3), gęstości drzew pól (strojenie), progi nowych miejsc pomiaru (M3-19), usunięcie `pl-m2-baseline` (M3-8), następny kamień (M4) |

Kalendarz zależy od gry użytkownika i czekania na decyzje (1–4 dni na punkt) [Ź R-wyd §4.2–4.3]. Między punktami użytkownik dostaje po każdym etapie paczkę dev i krótką listę; nie musi grać po każdym etapie.

---

## 5. Testy i pomiar

### 5.1 Testy

| Rodzaj | Testy |
|---|---|
| JUnit (czysta Java) | `StandCensusSimulationTest` dla każdej kolumny; spis struktury mapy wydzieleń (udziały D9, klas wieku, typów składu według trybu); test kompletności; `ForestIsolationTest` (lasy, zespoły, typy składu; w DR3 test izolacji na mapie); test pułapów szans; `PlantationPlanTest`; test rampy zasięgu (granica nie po krawędzi chunka); `TreeShapePlanTest` (hasz planów starych archetypów i form); `RegistrySnapshotTest`, `WoodSetTest`, `ForestNormsTest`, `StandMapTest`, `PlannerPalettesTest` |
| W grze | `slice -PnormsForests=…` (karta według lasów kroku), tablice nowych gatunków; `determinism` (stare okna, okna grup lasów z DR0, okno W1 z DR4; bloki, nigdy zrzuty); `habitats` (KD-1, spis drzew poza lasem, w DR9 spis gatunków panujących); `vanilla_forests`; `present_day`, `vegetation`, `ecotones`; `fauna` tylko prób wiewiórki na nowych kształtach i raz pełny spis w DR9; `performance` (bramki, A/B) |
| Zasoby i dane | `checkDatagen`, `checkArt` (piksele RGBA i mcmeta), lint, wpis gatunku w `tools/art` |
| Bez zmian | złote pliki terenu i Tatr (M3 nie zmienia terenu ani `ColumnSample`), klasyfikator terenu, kopia M1 |

Mapa testów (`docs/mapa-testow.md`): w trakcie kroku tylko to, co wypisze `test_plan.py <commit przed krokiem>`; zmiany w `worldgen/tree/` i `feature/` wybierają `determinism` i kartę (razem ok. 45 min) [Ź R-tech §4]; pełny zestaw 39–44 min, `fastTest` 21–22 min [Ź R-tech §0 pkt 6]; gametest powtarzamy tylko po zmianie kodu jego obszaru. Recenzenci i kontrola biorą wyniki z `handoff/<krok>/results.md`, logów i `run-tests --reuse`.

### 5.2 Progi (bez zmian: CP-D.5, G.78, `PerformanceThresholds`) [Ź R-wyd §1.1]

| Miara | Próg | Gdzie |
|---|---|---|
| norma lasu, chunki/s z C2ME bez jaskiń | ≥ 0,70 × M2 (cel 0,75), werdykt z dwóch sesji | 16 miejsc (8 lasów × 2 skale, tryb N) |
| strażnik z jaskiniami | REAL ≥ 0,40 ×, GAMEPLAY ≥ 0,55 ×; lasy górskie 0,35 / 0,45 | te same 16 miejsc |
| FEATURES / LIGHT / cały chunk | ≤ 2,0 × i ≤ 10 ms / ≤ 1,75 × i ≤ 12 ms / ≤ 48 ms | 20 obszarów `stages` (+ 6 miejsc F1–F6 jako raport) |
| FPS z paczką | ≥ 0,8 × M2; nad okapem lasów F1–F6 i nowych drzewostanów raport | przeloty |
| MSPT fauny | ≤ 0,05 ms na zwierzę i tick | sceny po 40 zwierząt |
| W1, tryb D, BMśw i LMśw (M3-19) | raport | 2 + 1 + 2 nowe miejsca |

### 5.3 Bramka kosztu, kolejność przy porażce i reguła DR-R

- **Bramka:** `StandCostTest` ABBA przed i po kroku w tej samej sesji, mediana ilorazów par rund (ok. 0,5 h) [Ź R-wyd §2.2]; od DR0 z zapisem bloków (dziś 13% w teście dało w grze ok. 3% FEATURES [Ź „Stan po OP2”]). Lasy pomiaru ≤ 1,02, w DR3 ≤ 1,00; nowy las, zespół albo klasa wieku: plan ≤ 1,46 ms na chunk i liście ≤ grąd (1000–1500). Reguła orientacyjna: +1 ms FEATURES albo LIGHT ≈ −0,03 normy, +10% planera ≈ −0,005 … −0,012 [S R-wyd §1.7].
- **Kolejność, gdy bramka nie przejdzie poza rozrzutem ABBA** (przedział ilorazów par rund): (1) gęstość młodnika do dolnej granicy M3-14, potem gęstość uprawy; (2) DR-R według warunku ilościowego: gdy po (1) iloraz bramki w którymkolwiek lesie pomiaru nadal przekracza próg (1,00 w DR3, 1,02 w innych krokach) poza przedziałem par rund ABBA, DR-R wchodzi od razu, przed następnym krokiem, potem bramka jeszcze raz; (3) odstępstwo z wariantami (B3) dopiero po 2 rundach. Tak przy CP-M3-1 nie zostaje niedookreślona decyzja.
- **Reguła DR-R po A/B nr 1** (ilościowa, z planu „fundamenty”): DR-R wchodzi, gdy mediana z 12 par rund obu sesji jest < 0,70 w ≥ 1 miejscu albo zapas < 0,01 (iloraz < 0,71) w ≥ 3 miejscach. Opis zapasu według G.78: w wolniejszej sesji OP2 sześć z 16 miejsc miało 0,672–0,699 (mediana wszystkich 0,713), w FA10 i OP1 trzy z 16; rozrzut sesji ok. ±0,03 na miejsce [Ź G.78; R-wyd §1.2]. Przy takich liczbach reguła **najpewniej włączy DR-R już na kodzie bez zmian kosztu**, dlatego DR-R jest w górnej granicy kalendarza (§7), a nie tylko w rezerwie. Wynik DR-R wraca do normy dopiero w A/B nr 2 (dwie sesje).

### 5.4 Kiedy pełne A/B (zasada z 2026-10-27: rzadko)

| Kiedy | Co | Maszyna [S] |
|---|---|---|
| DR0 | `StandCostTest` na kodzie PD1 (baza bramek M3) | 0,5 h |
| każdy krok drzewostanu | bramka ABBA | 0,5 h |
| DR3 | przebieg kontrolny `load` (1 sesja, 2 rundy, raport) | 1 h |
| DR4, DR6 | przebieg kontrolny W1, trybu D (raport) | 1 h każdy |
| **A/B nr 1, po DR4** | dwie sesje: `load` 6 rund ABBA, jaskinie 4, `stages` 4, z nowymi miejscami (raport) | ok. 9–10 h (1–2 noce) |
| DR-R (gdy reguła) | bramka + jedna sesja `load` | ok. 4 h |
| **A/B nr 2, w DR9** | dwie sesje jak nr 1 + przeloty FPS + MSPT fauny | ok. 10–12 h (1–2 noce) |

Werdykt z mediany 12 par rund obu sesji; trzecia sesja tylko dla miejsc 0,68–0,72, gdy mediany sesji różnią się o > 0,03, bez powtórek „do skutku” [S R-wyd §2.1]. Przed A/B nr 1: poprawki próbnika DP-211 i DP-212 oraz warunek ciszy (emulator Androida, obciążenie GPU) [Ź R-wyd §2.3].

### 5.5 Spokojna maszyna i baza

Strażnik gry użytkownika przed każdym przebiegiem i co 60 s w trakcie; przerwanie tylko procesów tego repo; druga praca w innym katalogu = brak pomiarów czasu, testy z `-PtimingsReportOnly`; czekanie w raporcie (doliczać 0–1,5 h na sesję [S R-wyd §2.3]). Worktree `pl-m2-baseline` jest bazą A/B do CP-M3-2 (G.78, M3-8); baza M2 nie ma W1 ani Tatr, więc W1 porównujemy ze światem Default z tą samą paczką bez moda, a Tatry tylko opisujemy (KT-6).

---

## 6. Karta norm (miara realizmu)

### 6.1 Zasady karty w M3

1. Każdy nowy las, zespół (`Site`), typ składu i klasa wieku ma kolumnę w `ForestNorms` i wiersz w `table.py` (test kompletności DR0).
2. Wiążą miary drzew: N1 pnie, N2 piętra, N3 skład, N4 zwarcie, N5 luki, N6 odnowienie, N10 martwe drewno. N7–N9 (podszyt, runo, mchy) to raport do M4.
3. Werdykt kroku: 0 nowych ✗ w lasach poza zakresem kroku (porównanie werdyktów, nie wartości: DP-118, DP-207); w nowej kolumnie najwyżej 1 ✗ w N1–N4 i N10, każdy z przyczyną i wariantem w raporcie.
4. Powierzchnie w grze (2 na kolumnę i skalę) dla kolumn ≥ 1% lasu świata; reszta z symulacji, jawnie „sym” w karcie.
5. Liczby kolumn z R-eko z oznaczeniem [Ź]/[S] w źródle kolumny; tolerancja ±20%, martwe drewno i luki ±30% (jak `docs/04` §6).

### 6.2 Nowe kolumny (wybór liczb)

| Kolumna | N1 pnie na chunk | N2 / N4 | N3 skład a1 | N10 | Krok | Źródło |
|---|---|---|---|---|---|---|
| BMśw naturalny / gospodarczy | 9–14 / drągowina 14–16, dojrzały 10–12, starodrzew 8–10 | a1 22–30 bl.; zwarcie 60–80% | So 50–80, Db 10–30 (Dbb ≥ 1/3 w W i S) / So 60–70, Dbb 20, Md 0–10 | ok. 1 obiekt / 0,1–0,25 + 1–2 pniaki | DR0 | [Ź/S R-eko §2.1] |
| LMśw naturalny / gospodarczy | 10–15 / 13–16, 9–12, 7–10 | a1 25–32 bl.; 70–90% [S] | Db 40–50, So 30–40 / So 40–50, Db 30–40, Md 10–20 | ok. 1,5 / 0,25 + 1–2 pniaki | DR0 | [Ź/S R-eko §2.1] |
| brzezina gospodarcza | drągowina 15–20, dojrzała 10–14 | 12–17 / 18–25 bl.; 60–80% | Brz 50–80, So 10–30, Św 0–30 NE | 0,25 + 1–2 pniaki | DR1 | [S R-eko §2.6] |
| uprawa | 40–48 drzewek na start, górna granica 128 (M3-14) | 1–3 bl., zwarcie < 30% [S] | odnowienia ZHL typu siedliska | pniaki poprzedniego drzewostanu | DR3 | [S R-eko §4.2] |
| młodnik | 40–64, górna granica 80 | 3–8 bl., zwarcie 80–100% | jw. | ~0 | DR3 | [S R-eko §4.2] |
| zrąb | 0 żywych poza biogrupami (≤ 5% pow.) | — | — | 8–10 pniaków, 3,6 m³/ha (60% pniaki) | DR3 | [Ź R-eko §4.3] |
| świerczyna NE (Querco-P., Sphagno-P.) | 10–15 [S] | 25–32 bl. / 15–25 bl., 50–70% | Św 40–70 / 60–90 | wykroty i posusz świerka ok. 1,5 obiektu [S] | DR7 | [Ź R-eko §2.4] |
| kwaśna dąbrowa | 8–13 [S] | 18–28 bl.; 60–80% | Dbb 60–90 (Fago-Q. + Bk 10–30) | posusz, złomy | DR7 | [Ź R-eko §2.2] |
| grąd zboczowy (`Site.SLOPE`) | jak grąd | jak grąd | Lp 40–70, Kl, Db, Wz, Gb | jak grąd | DR8 | [Ź R-eko §2.5] |

### 6.3 Testy wierności świata

| Test | Co sprawdza | Gdzie | Krok |
|---|---|---|---|
| spis struktury (JUnit) | udziały gospodarczy/naturalny, klas wieku (M3-15), typów składu według trybu, z mapy wydzieleń bez gry | `unit` | DR0, DR1, DR3 |
| skład palet (JUnit, symulacja) | N1–N3 każdej kolumny bez gry | `norms` | DR0 i dalej |
| izolacja (JUnit) | wariant lasu A nie zmienia bloków lasu B poza pasem przejścia | `unit`, `generation` | DR0 i każdy wariant |
| spis gatunków panujących | tryb D: udział wydzieleń z panującą sosną, dębem, brzozą, świerkiem, bukiem, olszą wobec danych LP i GUS; tryb N: zgodność z roślinnością potencjalną | `habitats` (rozszerzony) | DR9 (z mapy w JUnit już od DR1) |
| spis drzew poza lasem | drzewa na chunk według siedliska nieleśnego | `habitats` | DR6 |

---

## 7. Harmonogram, równoległość i plan skrócenia

Jednostka: **dni pracy agentów** (kolumna 3) i **dzień kalendarzowy od CP-M3-0** (kolumna 4). Gametesty i pomiary idą kolejno na jednej maszynie (ZW-11), więc kalendarz = suma dni pracy + czekanie na punkt kontrolny + noce A/B, które nie pokrywają się z czekaniem. Dolna granica bez DR-R, górna z DR-R (reguła §5.3 najpewniej się włączy).

| Odcinek | Kroki | Dni pracy [S] | Dzień kalendarzowy [S] |
|---|---|---|---|
| start | CP-M3-0, DR0 | 2–3 | 1–3 |
| las gospodarczy i kolory | DR1, DR2, DR3 | 6–8 | 3–11 |
| W1 i pomiar | DR4, A/B nr 1 (2 noce) | 2,5–3 (+1–2) | 9–16 |
| punkt kontrolny | CP-M3-1 (+ DR-R) | 1–4 czekania (+2–3) | 12–23 |
| krajobraz D, regiony, łęgi | DR5, DR6, DR7, DR8 | 8–10 | 14–33 |
| zamknięcie | DR9, A/B nr 2 (1–2 noce), CP-M3-2 | 1,5–2 (+1–2) | 21–37 |
| **rdzeń razem** | DR0–DR9 | **20–26** (+ DR-R 2–3) | **23–37 bez rezerwy** |
| opcje (jeśli wybrane) | DR-O1 … DR-O3 | 5,5–8 | +6–8 |

Porównanie z R-wyd §4.3: zakres średni to 14–24 dni kalendarzowe plus 1–4 dni na punkt kontrolny; ten plan jest na górnej granicy średniego zakresu, bo ma 7 nowych gatunków, W1 i realne szacunki DR0, DR3, DR4. Tempo kroków F (ok. 1 dzień kalendarzowy na krok [Ź R-wyd §4.1]) daje szansę na dolną granicę. **Rezerwa:** +30–50% na kroki dodane po punktach kontrolnych (w wycinku zakres urósł ok. 3,4 raza [Ź R-wyd §4.2]); realny kalendarz z rezerwą ok. 30–55 dni.

**Równoległość.** Jeden tor świata (gametesty, pomiary). Bez gry i bez Gradle w tle wolno równolegle w osobnym worktree przygotować przepisy `tools/art` następnego gatunku (wynik `generate.py` sprawdzany dopiero w kroku gatunku) i dokumentację; scalanie według ZW-11. Sesje A/B tylko w nocy albo bez gry użytkownika; w czasie sesji żadnych gametestów.

**Plan skrócenia** (gdy kroki przekraczają górne szacunki o ponad 30% albo blokada przetrwa 2 rundy), w tej kolejności:
1. opcje DR-O1 … DR-O3 nie wchodzą;
2. DR8 tylko paleta `SLOPE` i klon polny (topola biała i wiąz z nabiegami odpadają; −0,5–1 dnia);
3. DR7 bez kwaśnych dąbrów (−0,5 dnia);
4. DR6 bez kęp śródpolnych i doprecyzowania torfowisk (zostają samotne drzewa i wierzby głowiaste; −0,5–1 dnia);
5. DR5: grusza LITE zamiast pełnego zestawu (−0,5 dnia), czereśnia bez kwitnienia (−0,5 dnia);
6. DR4 tylko okno W1 i drzewa na równinach i łąkach, brakujące lasy W1 do M5 (−1 dzień).

Nie skracamy DR0, DR1, DR2, DR3 i DR9 (bramki, pomiar, największa zmiana widoczna) ani okna `determinism` W1.

---

## 8. Ryzyka

| # | Ryzyko | Skutek | Zabezpieczenie | Krok |
|---|---|---|---|---|
| R-M3-1 | Norma spada pod 0,70 w lasach pomiaru; zapas według G.78: w wolniejszej sesji OP2 6 z 16 miejsc 0,672–0,699 | progi PW-10 niespełnione | kroki kosztowo obojętne, bramka w każdym kroku drzewostanu, A/B nr 1 po DR4, reguła DR-R (§5.3, najpewniej się włączy), DR-R w kalendarzu | DR1–DR8 |
| R-M3-2 | Młodniki podnoszą LIGHT (gęste małe korony); 8 starych miejsc kosztu może nie trafić w klasę I | ukryty koszt | miejsca `StandCostTest` dla uprawy, młodnika i zrębu z budżetem, niskie gęstości startowe (M3-14), młode drzewa bez terytoriów koron i korzeni, przebieg kontrolny `load` w DR3 | DR3 |
| R-M3-3 | `standsVary` i maksima globalne (`gapChanceMax`, `nestChanceMax`, `surelyTreeless`) zmieniają las poza zakresem kroku [Ź R-tech §1.3–1.4] | zmiana drzewostanu wszystkich lasów | jawne pułapy (ZM-3), tablice o rozmiarze `AgeClass`, `ForestIsolationTest` (KD-3), wybór 12% nową solą i test izolacji na mapie | DR0, DR1, DR3, DR7, DR8 |
| R-M3-4 | Szwy drzewostanu w starych światach | widoczna granica chunków sprzed kroku | M3-9 (a), opis w listach; teren bez zmian | wszystkie |
| R-M3-5 | Bloki sadzonek w uprawach rosłyby losowym tickiem w las 12–17 bloków | uprawa zarasta, lag, dynamika lasu | ZM-7, drzewka z planera, kryterium „0 sadzonek w uprawach” | DR3 |
| R-M3-6 | W1: mixiny, struktury, wsie, carvery, brak złotego testu, kod kanoniczny | zmiana powierzchni W1 bez dowodu | okno `determinism` W1 jako pierwszy podkrok DR4, teren okna jako zastępczy złoty test, struktury wyłączone ze spisu | DR4 |
| R-M3-7 | Pełny kod siedliska (32 bity) | brak miejsc na zespoły | 3 z 7 wolnych miejsc `Association`, zasięgi przez `SpeciesRamp`; format v2 jako opisany plan awaryjny (M3-10) | DR7 |
| R-M3-8 | Zasięg z pól chunka niewykonalny albo z granicą po krawędzi chunka | Z10, zależność od kolejności | próba w DR0, rampa jak `TreeStandFeature`, test rampy; zapas T1 (2–3 dni) | DR0, DR1, DR2 |
| R-M3-9 | Forma `POLLARD` i grusza wymagają nowego kodu planera | dłuższy krok, zmiana starych kształtów | tier high, osobne kroki DR5 i DR6, hasz planów starych archetypów i form | DR5, DR6 |
| R-M3-10 | Czas testów rośnie z kartą (85 powierzchni, 22 min) [Ź R-tech §4] | dłuższe kroki | przebieg karty według lasów kroku, symulacja dla lasów < 1% | DR0 i dalej |
| R-M3-11 | Gra użytkownika przerywa przebiegi i A/B (FA9: 256 min czekania [Ź R-tech §6.1]) | kalendarz dłuższy | strażnik, A/B nocą, rezerwa w kalendarzu | wszystkie |
| R-M3-12 | Rozrost zakresu po punktach kontrolnych | kalendarz ×2 | 2 punkty z grą, opcje odcinane jako pierwsze, plan skrócenia od startu, prośby po CP jako nowe kroki z dniami | wszystkie |
| R-M3-13 | Fauna na nowych kształtach (wiewiórka na osikach, drzewkach, nabiegach deskowatych) | utykanie | próby wspinaczki w DR2, DR3, DR8, pełny spis `fauna` w DR9 | DR2, DR3, DR8, DR9 |
| R-M3-14 | Rejestr: ok. +65 bloków i ok. +3400 stanów [S R-tech §2.1, §6.1] | pamięć, zapisy | mieści się (FerriteCore); migawka z liczbą dopisanych linii w każdym kroku | DR2, DR5, DR7, DR8 |
| R-M3-15 | Gęstości bez źródła (drzewa pól, kępy, torfowiska, uprawy) [Ź R-eko §6.5] | fałszywa precyzja | oznaczenie [S], jedno miejsce palety (ZM-9), punkt listy „Do sprawdzenia” i strojenie przy CP-M3-2 | DR3, DR6 |
| R-M3-16 | Bruzdy upraw zmieniają wierzch gleby | złamanie zasady „teren bez zmian” | M3-21: bruzdy ze ściółki i runa nad glebą | DR3 |

---

## 9. Pochodzenie elementów planu

### 9.1 Skąd elementy

| Element | Skąd |
|---|---|
| kolejność kroków (las gospodarczy, kolory, W1, A/B nr 1, CP-M3-1, krajobraz D, regiony), trzy punkty kontrolne, typy składu wydzieleń, modrzew bez nowych bloków, zręby z gniazdami w buczynach i jedlinach i bez zrębów nad wodą, uprawy w rzędach z planera, test „0 sadzonek w uprawach”, W1 w rdzeniu, kwitnienie w kliencie, pinetyzacja tylko w D, plan skrócenia z rdzeniem nietykalnym, granice z M4, M5 i M8 | „najpierw gra” (baza) |
| 12% wydzieleń nową solą i udziały 17,6/51/19,4, zasady karty §6.1, pakiet testów DR0 (werdykty, `-PnormsForests`, symulacja kolumn, spis struktury), spis gatunków panujących, „Dbb ≥ 1/3 dębów”, próba zasięgów z zapasem T1, kolumny BMśw i LMśw w DR0, budżet nowej klasy wieku i przebieg kontrolny `load` w DR3, osika w grupach klonalnych, brzoza omszona jako gatunek, wiąz z nabiegami deskowatymi, gęstości [S] ze strojeniem | „wierność przyrodnicza” |
| jawne pułapy szans, `ForestIsolationTest`, okna `determinism` dla grup lasów, uprząż `StandCostTest` z zapisem bloków w DR0, tani planer upraw bez korzeni, martwego drewna i terytoriów, reguła DR-R, tabela KD, wpis gatunku w `tools/art`, format v2 jako plan awaryjny, próbnik DP-211 i DP-212, martwy kod zastępstw M2 | „fundamenty techniczne” |
| realne szacunki DR0, DR3, DR4, kalendarz w jednej jednostce, podział DR5, okno W1 przed zmianą, zasięgi przez `SpeciesRamp`, kolejność przy porażce bramki, gęstości startowe upraw z czytelnymi rzędami (kompromis 40–48), opis zapasu według G.78, bruzdy bez zmiany gleby, poprawka „10 z 18 lasów” | oceny sędziów |
| odrzucone: nowy format kodu siedliska w M3 (niepotrzebny: 3 z 7 miejsc `Association`, zasięgi z O i P), `ForestBlend` bez limitu 31 (żaden krok nie dopisuje lasu), A/B na świecie bez zmian (powtarza bazę G.78), 8–10 dni bez nowych drzew, własne liście krzewów w rdzeniu (M4), sadzonki S1 w uprawach, przestawienie udziałów 16/52/20 we wszystkich profilach, tolerancja udziałów klas ±20%, W1 na końcu i jako pierwsze cięcie, 11 gatunków w rdzeniu (cis, iwa, jabłoń, brekinia do opcji DR-O2), cztery punkty kontrolne, tor równoległy z gametestami na jednej maszynie | oceny sędziów |

### 9.2 Rozliczenie uwag „must_fix” sędziów

| Uwaga | Sędzia | Gdzie w planie |
|---|---|---|
| „11 z 18 lasów moda nie występuje w W1” to błąd (jest 8 lasów moda, brakuje 10) | gracz | §0.3, M3-6, DR4; poprawione też w R-tech §0 pkt 5 i §1.12 (l. 11, 101–102, 196). Projekty `plan-gra-najpierw.md` i `plan-fundamenty.md` zostają bez zmian jako zapis wejścia sędziów |
| DR0 0,5–1 dnia nierealne | gracz, wykonalność | DR0 2–3 dni; `SpeciesTraits`, DP-10, DP-16, DP-32, DP-211, DP-212 przeniesione do kroków, które ich używają; suma rdzenia i kalendarz przeliczone |
| kolumny BMśw i LMśw przed DR1 | gracz, wykonalność | DR0 etap 1 |
| DR3: przestawienie 16/52/20 zamiast wyboru 12% | gracz, wykonalność | DR3 etap 1, M3-15, test izolacji na mapie w kryterium; tablice `gapChanceMax` i `nestChanceMax` o rozmiarze 3 zapisane (M3-20, DR0 etap 2) |
| drzewka upraw nie mogą być blokami sadzonek | gracz | ZM-7, DR3 etap 2, kryterium „0 bloków sadzonek” |
| bez migracji kodu siedliska w M3 | gracz | M3-10, §1.2; format v2 jako plan awaryjny |
| krzewy (DR6 „fundamentów”) to M4 | gracz | M3-24, §1.2; tylko opcja DR-O3 na osobne życzenie |
| kalendarz krótszy niż dni pracy; DR5 niedoszacowany | gracz, wykonalność | §7 (jedna jednostka, 23–37 dni bez rezerwy, 30–55 z rezerwą); DR5 projektu bazowego podzielony na DR5 (gatunki i kwitnienie) i DR6 (pola, `POLLARD`, torfowiska), oba tier high |
| zapas normy według G.78 i reguła DR-R | gracz, wykonalność | M3-3, §5.3 (reguła ilościowa i ocena, że najpewniej się włączy), R-M3-1, DR-R w górnej granicy kalendarza |
| gęstości pól [S], punkt listy, strojenie przy CP-M3-2, łagodniejsza obietnica | gracz | M3-7, DR6 (cel i lista), ZM-9, CP-M3-2 |
| bruzdy a złote pliki | gracz | M3-21, DR3 kryterium, R-M3-16 |
| pułapy szans i test izolacji jako kryterium DR1, DR3, DR6, DR7 (projektu bazowego) | wykonalność | ZM-3, ZM-4, KD-3 (każdy krok); w numeracji tego planu DR1, DR3, DR7, DR8 |
| bramka nowych klas: miejsca kosztu, budżet, niższe gęstości | wykonalność | DR3 pomiar, M3-14, §5.3, §6.2 |
| `POLLARD` i grusza wymagają kodu planera; torfowiska i wrzosowiska mają reguły z F7 | wykonalność | DR5 etap 1, DR6 etap 1 i 2, R-M3-9 |
| W1: szacunek, okno przed zmianą, mixin dekoracji, klasyfikacja, brak złotego testu | wykonalność | DR4 (2,5–3 dni, etap 1 zaczyna oknem), ZM-1, R-M3-6 |
| zasięgi przez `SpeciesRamp`, O stałe w W1 | wykonalność | M3-11, ZM-6, DR1, DR2, DR4 |
| co robić, gdy bramka DR3 nie przejdzie | wykonalność | §5.3 (kolejność: gęstość, DR-R, B3 po 2 rundach), KD-6 |

### 9.3 Kontrola planu (2026-11-30, świeże oko)

Sprawdzone w kodzie (wyrywkowo): `VanillaForests.REPLACEMENTS` (11 biomów wanilii → 8 lasów moda, l. 62–72; O 0,45 i P 0,65 stałe, l. 47, 53; `grove` i `dappled_forest` w `KEPT`), `Association` (25 stałych, maska 31), `AgeClass` (3 stałe), `TreeForm.Kind` (8 form, mnożniki), archetypy w `SpeciesShape` (7), `ForestStandMap` l. 169–170 (`new double[3]`), `TreeStandPlan.surelyTreeless`, `SpeciesRanges.sessileOak/larch` (O, P, H), `SpeciesRamp` w `TreeStandFeature` (też dla sąsiednich chunków), `ForestBlend.FORESTS` (18 lasów), `ForestNorms.Forest` (32 kolumny bez `MIXED_*`), `StandCostHarness` (8 miejsc), reguły drzew `heath` 0,5 i `raised_bog` 0,3 (`fen` bez reguły), `StandProfile.DEFAULT` 20/58/22, brak `-PnormsForests`. Poprawki: liczba kolumn `ForestNorms` (32, nie 31), P stałe w W1 i warunek H zasięgów, forma `MULTI_STEM` brzozy tylko w BMb (M3-16, DR7), `ModTrees.M2_SHRUBS` zostaje (M3-26), grupy klonalne osiki w planie drzewostanu zamiast odrośli olszy (DR2), `grove` jako drobny wybór wobec W1-a (DR4), nowe podpolecenia `find stand`, `find association`, `find solitary_tree` jako kod kroków (KD-7), `TreeForm.Kind` i `SpeciesShape` w zasadach i plikach, warunek ilościowy DR-R przy porażce bramki (§5.3), w KD-3 „poza wybranymi 12% 0 różnic”, brakujące wiersze „Testy”, „Do sprawdzenia w grze” i „Dni” w DR9 i DR-R, koszty wariantów w M3-2, M3-5, M3-7, M3-8, kalendarz 23–37 dni bez rezerwy i 30–55 z rezerwą (noce A/B nr 2 jak nr 1: 1–2).

---

## Projekt DR0 (2026-11-30, etap 1)

Krok DR0 „Testy i bramki” (§3) według KD-1 … KD-8. Świat ma pozostać identyczny co do bloku: zmiany w `TreeStandPlan`, `ForestStandMap`, `TreeShapePlan` i `TreeStandFeature` dotyczą tylko stałych, liczników i znaczników; dowodem są hasz planów (`StandPlanHashTest`, hasze z `bf71f3c`) i `determinism` wobec referencji PD1 (etap 2). Drobne wybory: `docs/00` H.3 (DR0-a … DR0-k, termin CP-M3-1).

**Etap 1: karta i spisy**

1. **Karta werdyktami (DP-118, DP-207).** `tools/norms/table.py --compare` porównuje werdykty, nie wartości. Liczy nowe i znikłe ✗ według lasu oraz komórki, których werdykt zmienił się w ogóle. Znikłe ✗ liczy tylko na powierzchniach nowszej karty, więc kartę kilku lasów da się porównać z pełną starszą kartą. `--fail-on-new` kończy się kodem 1 przy nowym ✗, a `--allow-forests` zwalnia z tego lasy kroku. Na początku karty jest plik, data, build i lista lasów „tylko z symulacji” (DP-152). Sprawdzenie: karta PD1 wobec samej siebie daje 0 nowych, 0 znikłych i 0 zmian z 9706 komórek; v17 wobec bazy OP2 daje 0 / 0 / 2. Przebieg dzielony: `-PnormsForests=<id biomu>[,…][,transect]` (`build.gradle` → `polishforests.norms.forests`; `SliceClientGameTest.normsForest` filtruje miejsca i powierzchnie, a token `transect` wybiera transekty). Czas karty jednego lasu (cel ≤ 5 min) mierzy etap 2. Komentarz czasu karty w `test_plan.py` poprawiony na ok. 22 min.
2. **Symulacja kolumn werdyktami.** `StandCensusVerdictTest` (`@Tag("slow")`, ok. 4 min) porównuje werdykty N1–N3 każdej kolumny i wariantu karty z `src/test/resources/stand_census_verdicts.txt`: 501 wierszy, 13 poza tolerancją. Każda zmiana werdyktu, nowy i zniknięty wiersz to porażka. Plik zapisuje `-PwriteStandCensus`. `StandCensusSimulationTest` dostał rekord `Variant` i metody wspólne z testem werdyktów.
3. **Kolumny BMśw i LMśw** (`ForestNorms.Forest.MIXED_PINE_NATURAL/MANAGED`, `MIXED_FOREST_NATURAL/MANAGED`, dopisane na końcu enumu; liczby z §6.2). Do DR2 dąb bezszypułkowy (Dbb) liczy się jako dąb (DR0-b). Powierzchnie `mixed_pine_*` i `mixed_forest_*` wyszukane w obu skalach (`SlicePlotsTest.M3_FORESTS`, szukane po lasach kroków F, `-PfindSlicePlots -PfindSlicePlotsKeep`; stare wiersze `slice_plots.txt` bez zmian, dopisane 14). W GAMEPLAY brak naturalnej powierzchni LMśw (mozaika z BMśw i grądem), więc ta kolumna idzie tylko z symulacji (`F_MISSING`). Wynik symulacji BMśw/LMśw: 4 komórki ✗. Wysokość a1 drągowiny naturalnej wynosi 15,3 i 15,6 bl. wobec 22–30 i 25–32, bo norma opisuje drzewostan dojrzały. N3 modrzewia LMśw gospodarczego wynosi 0, bo modrzewia poza Tatrami jeszcze nie ma (DR1, M3-4). Kartę z gry da etap 2.
4. **Spis struktury** (`StandStructureCensusTest`, JUnit). Obszar 50 × 50 km, krok 50 bl., udział gospodarczy 85%. REAL: naturalne 14,8%, wiek gospodarczych 19,4/58,8/21,7%, naturalnych 9,7/35,1/55,2%. GAMEPLAY: 15,1%, 19,9/58,2/21,9%, 9,7/35,3/54,9%. Wszystko w ±2 p.p. od D9 i `StandProfile.DEFAULT`. Drugi test raportuje drzewostany kolumn leśnych według lasu, bez asercji.
5. **Kompletność.** `SpeciesCompletenessTest` sprawdza 19 gatunków planera. Każdy ma pień, okorowany pień, nabieg, liście, sadzonkę i krzywą `FoliageCurve`. Każdy jego blok ma stan bloku, którego modele wskazują istniejące tekstury (czyli przepis `tools/art` zadziałał), do tego nazwy en_us i pl_pl, łup i tag bloku. Lista wyjątków `WITHOUT` jest pusta (DR0-k). `ForestCompletenessTest` sprawdza 18 lasów. Każdy ma profil, kolumny (bez gospodarczej tylko kosodrzewina, z powodem), kolumny w symulacji, a w każdej skali i rodzaju drzewostanu powierzchnie albo „simulation only” z powodem. Każdy ma też obszar `determinism` swojej grupy albo powód (BMśw i LMśw do DR2/DR3), a każdy wariant siedliska karty jest w symulacji (DP-137). DP-11: jawny znacznik `TreeVoxels.suppressed()`, licznik `SKIPPED_EMPTY` dla innych pustych planów. DP-199: ostrzeżenie `[wood]` poza testami jednostkowymi (`polishforests.unitTests`).

**Etap 2: izolacja, pułapy, koszt**

6. **Jawne pułapy szans (M3-20).** `TreeStandPlan` ma `M2_CHANCE_CEILING`, `M2_GAPS_CHANCE_CEILING`, `LAYERED_GAP_CHANCE_CEILING` oraz `MANAGED_CHANCE_CEILING` i `NATURAL_CHANCE_CEILING` według klasy wieku. `ForestStandMap` ma `GAP_CHANCE_CEILING` {0,12; 0,42; 0,5} i `NEST_CHANCE_CEILING` {0; 0,16; 0,3}, a tablice `gapChanceMax` i `nestChanceMax` mają rozmiar `AgeClass.values().length`. Maksimum liczone jest jako max(pułap, profile i reguły), więc świat jest bez zmian. `ChanceCeilingTest` pilnuje, że pułapy równają się dzisiejszym maksimom i że paleta bez lasu zostawia pułapy (warunek izolacji). Podniesienie pułapu jest świadomą zmianą świata (KD-3).
7. **Izolacja lasów** (`ForestIsolationTest`, `@Tag("slow")`, ok. 40 s). Dla 18 lasów `ForestBlend.FORESTS` i limbowej świerczyny (zespół) w obu skalach test planuje drzewostan gry (`StandCostHarness`) na kwadracie 21 × 21 chunków na skraju lasu. Plan idzie dwa razy: z paletą wygenerowaną i z paletą bez lasu. Każde drzewo dalej niż margines od kolumn lasu musi być tym samym drzewem: kolumna, terytorium, woksele i korzenie. Margines nie zależy od wyniku: max(`RADIUS`·k + `WARP`, `REACH`) + `CrownTerritories.MAX_REACH` + krok kraty, czyli 72 bl. REAL i 48 bl. GAMEPLAY. Wynik: 38 przypadków, 0 różnic. Porównanych drzew jest od 49 (buczyna karpacka REAL) do 4025; w pasie zmieniło się od 16 do 2470 drzew.
8. **Okna `determinism`** dla grup bez okna: bór suchy, bór wilgotny, bór nadmorski, buczyna karpacka (z jodłą) i olszyna górska. Pięć obszarów na skalę dopisano na końcu `TerrainBlocks.AREAS_*` i `AREA_NAMES`; narożniki przeniesiono z `DeterminismClientGameTest`, wartości są bez zmian. `DeterminismWindowsTest` pilnuje, że las zajmuje ≥ 15% obszaru w trybie N, że obszary dzieli ≥ 5 chunków i że nowe obszary REAL leżą ≤ 300 km od początku. `-PfindDeterminismWindows` szuka obszarów od nowa. Bór wilgotny zajmuje 19% (REAL) i 61% (GAMEPLAY) w trybie N, a 0% w trybie D, gdzie wilgotne obniżenia są łąką albo polem (DR0-f). Referencja PD1 nie ma wpisów dla nowych obszarów, więc stare okna porównuje się jak dotąd.
9. **Uprząż bramki kosztu.** `StandCostHarness.BlockBuffer` zapisuje drzewa jak `ProceduralTreeFeature.writeCounted`: drewno na powietrze albo liście, liście na powietrze, odległości liści. Zapis idzie do okna 112 bl. od 16 bl. pod najniższym wierzchem chunka i jest mierzony w sumie jako „block write”. `-PstandCostSet=all` daje miejsca wszystkich 18 lasów w każdej skali (`ALL_SITES` z `ForestAnchors`; nowe typy dopisują swoje miejsca). Próba dymna (3 rundy, 3 × 3 chunki) przeszła; zapis bloków to 3–4% czasu drzewostanu. Bazę mierzy etap 2 na spokojnej maszynie.
10. **M3-11: wykonalne.** `SpeciesRangeRampFeasibilityTest` liczy próbne czynniki zasięgów. Dbb: O ≥ 0,35 albo P ≥ 0,40 i H ≤ 600 m. Modrzew: P 0,50–0,80 i H 250–650 m. Część O/P liczy się raz na chunk (rampa `SpeciesRamp`, szum jak u buka), część H na kolumnę (rampa 100 m). Na 3 × 96 × 96 chunkach wokół początku, jedliny i buczyny karpackiej obu skal 0% par sąsiednich chunków ma skok > 0,5 (Dbb 35 375 i 16 348 par na rampie, modrzew 18 083 i 5390). H liczone na chunk dałoby 0,03% skoków w GAMEPLAY, więc H idzie na kolumnę (DR0-g). Zasięgi Dbb i modrzewia mogą więc wejść w DR1/DR2 przez `SpeciesRamp` bez bitu kodu siedliska; T1 nie jest potrzebne.
11. **DP-160** sprawdzone: od C1 profil limbowej świerczyny ma szanse luk świerczyny, czyli propozycję wpisu. Wpis zamknięty.

**Pliki:** `ForestNorms`, `TreeStandPlan`, `ForestStandMap`, `StandProfile` (`all()`), `TreeVoxels`, `TreeShapePlan`, `TreeStandFeature`, `WoodSet`, `build.gradle`, `tools/norms/table.py`, `tools/dev/test_plan.py`, `SliceClientGameTest`, `DeterminismClientGameTest`, `TerrainBlocks`, `StandCostHarness`, `StandCostTest`, `StandCensusSimulationTest`, `SlicePlotsTest`, `slice_plots.txt`, `stand_census_verdicts.txt`. Nowe testy: `ForestAnchors(Test)`, `ChanceCeilingTest`, `StandCensusVerdictTest`, `StandStructureCensusTest`, `ForestIsolationTest`, `SpeciesRangeRampFeasibilityTest`, `DeterminismWindowsTest`, `SpeciesCompletenessTest`, `ForestCompletenessTest`. Mapa testów: obszary `stand` i `norms_tools` w `test_plan.py`, punkt 12 w `docs/mapa-testow.md`.

**Do etapu 2:**
- karta `slice -Psites=none` dwa razy: werdykty jak po PD1 (218 ✗ na starych powierzchniach) i komórki BMśw/LMśw;
- karta jednego lasu z pomiarem czasu;
- `determinism` bez paczki i z C2ME wobec referencji PD1 (stare okna 0 różnic, nowe okna nowa referencja);
- baza `StandCostTest -PstandCostSet=all`;
- pełny `run-tests test`;
- „Stan po DR0”.

## Stan po DR0 (2026-12-02, etap 2: przebiegi w grze, karta, baza kosztu, bez recenzji wizualnej)

Przebiegi według `python tools/dev/test_plan.py a25e8ba --end` (obszary unit, generation, norms, stand, norms_tools, vanilla_world, blocks, mixins, gametest_code) na kodzie etapu 1 (`e65cf2e`). Jedyna zmiana kodu w etapie 2 to wpis DR0-l w `TerrainBlocks.KNOWN_TERRAIN` (gametest i jego test jednostkowy; świat bez zmian). Strażnik gry użytkownika działał przed każdym przebiegiem i co 60 s w trakcie (`build/fa9_waits.log`): pierwsza powtórka `determinism` z C2ME po DR0-l została przerwana po 5 min, bo użytkownik uruchomił grę (War Thunder, 2026-12-01 18:19), i powtórzona po **62 min czekania**; pozostałe przebiegi 0 min, razem **62 min czekania** i jeden przebieg przerwany. Przerwany agent etapu 2 (koniec sesji) zostawił zmiany niezatwierdzone; wznowienie 2026-12-02 nie zastało wiszących procesów gry ani Gradle. Pliki: `docs/wycinek/dr0/` (karta, baza kosztu); referencja `determinism` bez paczki z 17 obszarami: `handoff/DR0/determinism_plain/plain.txt`.

**Wyniki przebiegów**

| # | Przebieg | Wynik |
|---|---|---|
| 1 | JUnit etapu 1 | `fastTest` PASS (645 testów, 0 błędów), `ForestIsolationTest` (38 przypadków, 0 różnic), `StandCensusVerdictTest` (501 wierszy, 13 poza tolerancją, 0 zmian), `SlicePlotsTest`; po DR0-l `TerrainBlocksTest` i `DeterminismWindowsTest` PASS |
| 2 | `determinism` bez paczki wobec referencji PD1 | EXIT 0: 48 porównań starych obszarów (12 obszarów × 2 skale × 2 tryby) „identical” w terenie i dekoracji, 0 DIFFERENT. Nowe obszary 12–16 nie mają wpisu w referencji PD1 i przeszły sprawdzenia kolejności w przebiegu (stała kolejność: 0 różnic). Nowa referencja: 17 obszarów, 272 linie |
| 3 | `determinism` z C2ME wobec referencji DR0 | Pierwszy przebieg: EXIT 1 (32 min 35 s). Wszystkie obszary mieściły się w limitach poza nowym `gray_alder` GAMEPLAY: 16 824 bloki w 2752 kolumnach, Y −14 … 54, w obu trybach; w oknie nad gruntem 0 kolumn. Stąd DR0-l (B3, `docs/00` H.3). Powtórka po DR0-l (`build/fa9_dr0_det_c2me3.out`): **EXIT 0** (19 min). Teren różni się w 48 z 68 obszarów, poza znanymi obszarami najwyżej 9 bloków na obszar (limit 16); znane obszary: buczyna GAMEPLAY 3259 (limit 3910), świerczyna REAL 23 (limit 39), olszyna GAMEPLAY 16 824 (limit 20 188), czyli dokładnie ta sama liczba co w pierwszym przebiegu (różnica jaskini jest powtarzalna, nie losowa). Dekoracja w oknie nad gruntem najwyżej 1 kolumna na obszar (limit 32) |
| 4 | karta `slice -Psites=none` dwa razy | EXIT 0 i EXIT 0 (11 134 komórki). Karta 1 wobec PD1: 254 ✗, w tym 36 nowych, wszystkie na nowych powierzchniach BMśw (24) i LMśw (12). Na starych powierzchniach 218 ✗ jak po PD1, 0 nowych, 0 znikłych. Zmieniony werdykt: 1 z 9706 wspólnych komórek (niżej). Karta 2 wobec karty 1: 0 nowych, 0 znikłych, 0 zmienionych werdyktów z 11 134; różni się 101 wartości (DP-207) |
| 5 | karta jednego lasu (`-PnormsForests=mixed_pine_forest`) | EXIT 0 w **210 s** (cel ≤ 300 s, ze startem Gradle i czterema światami). 816 komórek; wobec karty 1: 0 nowych, 0 znikłych, 0 zmian. Pierwsza próba skończyła się awarią klienta po 1 min 35 s w Serene Seasons przy zamykaniu świata (DP-213), a nie wynikiem karty |
| 6 | `vanilla_forests` | EXIT 0 |
| 7 | baza `StandCostTest` (spokojna maszyna: bez gry, CPU 6%, GPU 2%) | zestaw `all` (36 miejsc) i zestaw bramki (8 miejsc): EXIT 0, tabela niżej |
| 8 | pełny `tools/dev/run-tests test` | PASS w 2316 s (791 testów w 153 klasach, 6 pominiętych, 0 błędów; drzewo `31106efdf4d9` z DR0-l, przebieg 2026-12-02; wcześniejszy PASS na `e65cf2e` w 3033 s) |
| 9 | `checkDatagen` | EXIT 0: `runDatagen` zostawił wszystkie 4638 plików `src/main/generated` bez zmian |

**Zmieniony werdykt na starej powierzchni** (przebieg 4). Chodzi o `N10.volume` boru nadmorskiego gospodarczego GAMEPLAY N, powierzchnia 2: w PD1 2,92 (≈), w DR0 4,10 (✓). To ta sama para liczb co w „Stan po OP2” (DP-207). W PD1 tryb N miał 2,92, a tryb D 4,10; w obu kartach DR0 oba tryby mają 4,10. To rozrzut przypisania powierzchni przy spisie, nie zmiana świata: stare obszary `determinism` są identyczne, a hasz planów bez zmian. Żaden ✗ nie powstał ani nie zniknął.

**Karta BMśw i LMśw** (karta 1, obie skale i oba tryby; normy §6.2, tolerancja ±20%, martwe drewno ±30%). Szczegóły i warianty: DR0-m.

| Kolumna | Powierzchnie | ✗ | Miary poza tolerancją |
|---|---|---|---|
| BMśw naturalny | 2 × 2 skale × 2 tryby | 14 | `N2.a1_height` REAL 15,3 / 15,9 bl. (norma 22–30; powierzchnie leżą w drągowinie, jak przewidziała symulacja); `N10.objects_per_chunk` 1,41–1,56 (norma 1); `N10.volume` REAL nat2 105,9 (norma 30–80, tolerancja do 104) |
| BMśw gospodarczy | 2 × 2 × 2 | 10 | `N3.oak` GAMEPLAY 16,0 / 29,9 / 30,0 (norma 20; Dbb liczony jako dąb, DR0-b); `N10.volume` 9,4–11,2 (norma 3–7); `N10.pieces_per_chunk` REAL D 0,33 (norma 0,1–0,25) |
| LMśw naturalny | REAL 2 × 2 tryby; GAMEPLAY tylko symulacja | 0 | — |
| LMśw gospodarczy | 2 × 2 × 2 | 12 | `N3.larch` 0 we wszystkich 8 komórkach (norma 10–20; modrzew poza Tatrami dopiero w DR1); `N10.volume` GAMEPLAY 17,1 / 18,2 i REAL 5,4 / 4,9 (norma 8–12) |

Symulacja z etapu 1 przewidziała `N2.a1_height` drągowiny naturalnej i `N3.larch`. Karta z gry dokłada martwe drewno (N10) i udział dębu na powierzchniach GAMEPLAY. Zgodnie z planem DR0 tylko raportuje, bo świat ma zostać bez zmian. §6.1 pkt 3 („najwyżej 1 ✗ w nowej kolumnie”) wymaga więc pracy kroków DR1–DR3 (DR0-m).

**Baza kosztu drzewostanu** (`StandCostTest` z uprzężą DR0 i zapisem bloków; 7 rund po 2 rozgrzewkowych, 9 × 9 chunków na miejsce, 1 wątek). W tabeli: mediana ms na chunk oraz drzewa planera, bloki drewna i bloki liści na chunk. Pliki: `docs/wycinek/dr0/koszt-bazowy-all.txt` i `koszt-bazowy-gate.txt`. Mediana wszystkich 36 miejsc zestawu `all` to **1,107 ms** [1,085–1,188], zestawu bramki (8 miejsc OP2) **1,251 ms** [1,218–1,284]. Zapis bloków zajmuje 1–5% czasu drzewostanu. Baza mierzona na kodzie etapu 1 (`e65cf2e`): plan §3 mówi o „kodzie PD1”, ale uprząż z zapisem bloków i miejscami 18 lasów powstała dopiero w DR0, a planer i świat są te same co w PD1 (hasz planów bez zmian), więc to ta sama baza.

| Las | REAL ms | REAL drzewa / drewno / liście | GAME ms | GAME drzewa / drewno / liście |
|---|---|---|---|---|
| bór świeży | 1,115 | 12,95 / 397 / 755 | 0,924 | 13,06 / 331 / 437 |
| bór mieszany (BMśw) | 0,987 | 14,68 / 336 / 530 | 0,922 | 12,68 / 296 / 541 |
| las mieszany (LMśw) | 1,341 | 11,90 / 509 / 1057 | 1,269 | 10,69 / 438 / 981 |
| grąd | 1,480 | 16,43 / 501 / 1693 | 1,463 | 15,19 / 485 / 1606 |
| buczyna niżowa | 1,448 | 10,06 / 490 / 2158 | 1,034 | 13,62 / 311 / 980 |
| ols | 1,095 | 9,53 / 377 / 1055 | 0,985 | 8,05 / 378 / 874 |
| łęg jesionowo-olszowy | 1,195 | 12,23 / 402 / 1207 | 1,336 | 11,65 / 466 / 1345 |
| jedlina | 1,524 | 12,44 / 758 / 1439 | 1,336 | 13,00 / 632 / 1181 |
| buczyna karpacka | 1,368 | 11,41 / 506 / 1674 | 1,472 | 10,83 / 527 / 1944 |
| bór suchy | 0,750 | 7,91 / 218 / 306 | 0,987 | 8,80 / 333 / 522 |
| bór wilgotny | 1,115 | 10,33 / 462 / 976 | 1,180 | 12,73 / 422 / 800 |
| bór bagienny | 0,749 | 9,85 / 210 / 337 | 0,922 | 7,84 / 272 / 712 |
| bór nadmorski | 0,877 | 8,65 / 331 / 571 | 0,927 | 8,46 / 354 / 590 |
| łęg wiązowo-jesionowy | 1,145 | 10,42 / 353 / 1192 | 1,089 | 8,63 / 369 / 890 |
| łęg wierzbowo-topolowy | 0,993 | 10,05 / 317 / 915 | 0,968 | 8,60 / 352 / 591 |
| świerczyna górska | 1,562 | 11,53 / 656 / 1521 | 1,421 | 11,30 / 647 / 1033 |
| olszyna górska | 0,841 | 8,49 / 305 / 598 | 1,306 | 10,84 / 455 / 1184 |
| kosodrzewina | 0,130 | 0,32 / 7 / 12 | 0,062 | 0,10 / 2 / 3 |

Zestaw bramki (te same miejsca co OP2), REAL / GAME: buczyna niżowa 1,399 / 0,982 ms, grąd 1,463 / 1,412, ols 1,039 / 0,914, świerczyna górska 1,285 / 1,312; zapis bloków 0,034–0,072 ms (3,3–5,1%). Kosodrzewina ma 0,32 / 0,10 drzewa planera na chunk, więc jej miejsce mierzy praktycznie sam plan drzewostanu (raport, nie bramka). Próg §5.3 dla nowego lasu, zespołu albo klasy wieku („plan ≤ 1,46 ms na chunk”) leży między grądem REAL (1,480) a buczyną niżową REAL (1,448). DR0 nie ma bramki ABBA, bo to pomiar bazy, więc nie ma też reguły DR-R.

**„Ukończony, gdy” (§3 DR0)**

| Warunek | Stan |
|---|---|
| hasz planów (OP2) identyczny | tak (`StandPlanHashTest`, hasze z `bf71f3c`) |
| stare okna `determinism` 0 różnic wobec PD1 | tak (48 × „identical”) |
| złote pliki bit w bit | tak (`GoldenTerrainTest` w pełnym zestawie, przebieg 8) |
| karta: te same werdykty dwa razy, 218 ✗ jak po PD1 plus BMśw/LMśw | tak (0 zmian werdyktu między kartami; 218 ✗ na starych powierzchniach; 36 ✗ BMśw/LMśw, DR0-m) |
| karta jednego lasu ≤ 5 min | tak (210 s) |
| spis struktury D9 85/15 i klasy wieku ±2 p.p. | tak (REAL 14,8% naturalnych, 19,4/58,8/21,7%; GAMEPLAY 15,1%, 19,9/58,2/21,9%) |
| test kompletności i `ForestIsolationTest` zielone | tak |
| wiadomo, czy M3-11 jest wykonalne | tak, wykonalne przez `SpeciesRamp` (DR0-g) |

**KD-1 … KD-8**
- KD-1: świat bez zmian, `vanilla_forests` EXIT 0. `habitats` niepotrzebny, bo `test_plan.py` go nie wypisał.
- KD-2: karta porównywana werdyktami, przebieg dzielony działa (210 s), lasy bez powierzchni jawnie „z symulacji” (LMśw naturalny GAMEPLAY).
- KD-3: złote pliki, hasz planów i stare okna bez paczki identyczne; z C2ME EXIT 0 (stare okna w limitach PD1, nowe okna poza olszyną GAMEPLAY najwyżej 9 bloków terenu, olszyna GAMEPLAY jako znany obszar DR0-l); `ForestIsolationTest` zielony; pułapy szans jawne (`ChanceCeilingTest`). Nowe stałe tylko na końcu `ForestNorms.Forest`, bez nowych soli; migawka rejestru bez zmian (0 dopisanych linii).
- KD-4: granice bez zmian, bo świat jest identyczny.
- KD-5: bez nowych bloków i gatunków, więc bez tablic zrzutów; `checkDatagen`, `RegistrySnapshotTest`, `WoodSetTest` i testy kompletności w przebiegach 8 i 9.
- KD-6: baza zmierzona (wyżej).
- KD-7: ten opis, `docs/00` H.3 (DR0-a … DR0-m), BRIEF, DP-213 w `docs/04`, czekanie na grę użytkownika 62 min (jeden przebieg przerwany i powtórzony), paczka `Polish-Forests-0.3.0-dev.37.mrpack` (niżej; dopisana w rundzie poprawek 1).
- KD-8: karta, `determinism`, izolacja i spis struktury w obu skalach i obu trybach.

**Zgodność starych światów (M3-9).** DR0 nie zmienia żadnego bloku (dowody: hasz planów, `determinism`), więc nowe chunki starego świata z paczki PD1 nie mają szwu drzewostanu. Worktree `pl-m2-baseline` zostaje (M3-8). `landscape/m1`, sole i kolejność enumów są nietknięte.

**Odstępstwa i sprawy do CP-M3-1:**
- DR0-l: nowe okno olszyny górskiej GAMEPLAY jako znany obszar terenu z C2ME.
- DR0-m: nowe kolumny BMśw i LMśw nie spełniają §6.1 pkt 3, dopóki nie przejdą DR1–DR3.
- DP-213: awaria Serene Seasons przy szybkim zamykaniu świata w karcie dzielonej.

Słabe miejsca testów z etapu 1 zostają opisane: izolacja łęgu wierzbowo-topolowego GAMEPLAY (16 drzew w pasie) i miejsce kosztu kosodrzewiny (prawie bez drzew).

**Paczka** (runda poprawek 1, 2026-12-02): `build/distributions/Polish-Forests-0.3.0-dev.37.mrpack` (3087 KB, sha1 `a8d88ecdfb348983a689b98491af5cc00aecfa7c`; `./gradlew assemble -Pmod_version=0.3.0-dev.37`, `python tools/build_mrpack.py`), zbudowana na końcowym kodzie DR0 (drzewo kodu bez zmian od `2959e9e`) i skopiowana do `.dev-handoff/play/`. Jar różni się od dev.36 z PD1 tylko kodem bez wpływu na świat (ostrzeżenie `[wood]` w `WoodSet`, licznik `SKIPPED_EMPTY` w `TreeStandFeature`). Etap 2 nie zbudował paczki (uwaga recenzji, runda 1).

**Do sprawdzenia w grze** (paczka dev.37):
- Stary świat z paczki PD1 (dev.36) wczytany w paczce dev.37: oddal się ponad 300 bloków, żeby powstały nowe chunki; na granicy starych i nowych chunków bez szwu i urwanych drzew: `/polishforests find biome oak_hornbeam_forest`.
- Bór mieszany świeży, oba typy świata („Polska” i „Default + Polish Forests”): wygląd jak przed DR0 (tylko kolumny norm); dębu bezszypułkowego jeszcze nie ma: `/polishforests find biome mixed_pine_forest`.
- Las mieszany świeży: brak modrzewia poza Tatrami to stan oczekiwany do DR1: `/polishforests find biome mixed_forest`.
- Olszyna górska GAMEPLAY z paczką z C2ME: las nad potokiem bez dziur i pływających bloków; różnica jaskini z C2ME (DR0-l) leży tylko pod ziemią: `/polishforests find biome gray_alder_forest`.
- Bór wilgotny i buczyna karpacka (nowe okna `determinism`): tylko miejsca odniesienia, wygląd jak w PD1: `/polishforests find biome moist_pine_forest`, `/polishforests find biome montane_beech_forest`.

**Runda poprawek 1 przeglądu DR0.** Poważna uwaga: brak paczki dev (KD-7, G.36), naprawiona wyżej. Drobne uwagi (bez poprawek, łagodniejszy próg z 2026-10-21) w liście „Do kroku porządkowego” `docs/04`: DP-214 (opis KD-8: izolacja tylko w trybie N), DP-215 (reszta DP-207: werdykt boru nadmorskiego GAMEPLAY 2 dalej się przełącza), DP-216 (mapa testów: baza porównania karty to jeszcze PD1, nie DR0), DP-217 (publiczne tablice pułapów szans). Uwaga do KD-8 wyżej: `ForestIsolationTest` sprawdza obie skale, ale tylko tryb N (DP-214). Runda zmienia tylko dokumentację: `test_plan.py 2959e9e --end` „no tests needed”; pełny `tools/dev/run-tests test` PASS (drzewo `61ae7fc5b494`, zadania Gradle aktualne, bo kod bez zmian od przebiegu 8); czekanie na grę 0 min.

## Projekt DR1 (2026-12-02, etap 1)

Krok DR1 „Mozaika lasu gospodarczego” (§3) według KD-1 … KD-8. Świat zmienia się celowo, ale tylko w wydzieleniach gospodarczych z typem składu innym niż podstawowy, w modrzewiach domieszki i w martwym drewnie brzezin. Typ składu i domieszka zmieniają wyłącznie gatunek drzewa, nigdy to, czy drzewo rośnie. Dlatego wakaty, terytoria koron i decyzje sąsiadów są takie jak przed krokiem. Dowód: paleta bez typów i domieszki planuje dokładnie jak baza OP2 (`StandPlanHashTest`, `GenerationMemoTest`). Drobne wybory: `docs/00` H.4 (DR1-a … DR1-m, termin CP-M3-1). Etap 1 objął kod, dane, testy jednostkowe i `fastTest`. Przebiegi w grze i bramka kosztu należą do etapu 2.

**Kod i dane**

1. **Typ składu wydzielenia (M3-12).** Nowy enum `tree/StandComposition`: `BASIC`, `BIRCH`, `PINE_PLANTED` (tylko tryb D), `SPRUCE_PLANTED` (tylko tryb D i tylko poza flagą świerka). Udziały w wydzieleniach gospodarczych (ZM-9, w jednym miejscu, `share`):
   - brzezina 9% w Bśw, BMśw, LMśw i Bw;
   - sośnina 25% w LMśw i grądzie;
   - świerczyna sadzona 8% w BMśw i LMśw.

   `ForestStandMap` losuje jedną liczbę na wydzielenie (nowa sól `feature.stand.composition`, indeks 1; `compositionDraw`). Każdy typ zajmuje swoje pasmo losu w kolejności stałych. Pasma typu, który w danej kolumnie nie rośnie (tryb N, zasięg świerka), nie przechodzą na inny typ: wydzielenie zostaje podstawowe. Udział brzeziny jest więc ten sam w obu trybach, a wydzielenie podstawowe tam, gdzie nie wypadł żaden typ, jest takie jak przed DR1. Naturalne wydzielenia są zawsze podstawowe. Tryb D ustawia `PolandChunkGenerator.standMap` (`withPresentDay(settings.agriculture())`). Granice typów są granicami wydzieleń, z rampą kolumna po kolumnie (ZW-6).
2. **Paleta.** `TreePalette.Stand` ma dwa nowe pola, oba opcjonalne w JSON. Stare palety czytają się bez zmian.
   - `compositions`: lista kanop typów; typ `basic` jest odrzucany.
   - `admixture`: `trees`, `managed_share`, `natural_share`, `range` `none|larch`.

   `TreeStandPlan.Layers` dostał tablicę reguł typów (`composition(type)`) i `Admixture`. W warstwie okapu wydzielenia gospodarczego z typem kanopa typu zastępuje listę gatunków okapu. Podszyt, odnowienie i szanse zostają lasu. Datagen `ModVegetation` dopisuje:
   - Bśw i Bw: brzezina (Brz 650, So 250, Św/Brz 100);
   - BMśw: brzezina (Brz 620, So 230, Św/Brz 100, Db 50), świerczyna sadzona (Św 850, So 100, Brz 50) i domieszka modrzewia 0,10/0,10;
   - LMśw: brzezina, sośnina (So 880, Db 60, Brz 60), świerczyna sadzona i modrzew 0,20/0,15;
   - grąd: sośnina (So 850, Db 100, Brz 50) i modrzew 0,08/0,06;
   - buczyna niżowa 0,05/0,04, jedlina 0,10/0,12, buczyna karpacka kwaśna i żyzna 0,06/0,06 (bez jaworzyny).

   Plik `tree_stand.json` ma 311 linii więcej. Palety Tatr są bez zmian.
3. **Modrzew poza Tatrami (M3-4, M3-11, ZM-6).** Domieszka podmienia gatunek drzewa okapu podstawowego. Udział: `share·(1+d)/2`, gdzie d to los domieszki wydzielenia (`admixtureDraw`, indeks 2 tej samej soli), więc udział w wydzieleniu wynosi od 0 do `share`. Nowe sole `ADMIXTURE_SALT` i `ADMIXTURE_PICK_SALT`.
   - Wydzielenia gospodarcze: wszędzie.
   - Wydzielenia naturalne: tylko w zasięgu `SpeciesRanges.larch`, przez `TreeStandPlan.Stand#larchRange`. Część O/P idzie raz na chunk (`SpeciesRamp.larch`, P 0,50–0,80, rampa i szum jak flagi gatunków). Część H idzie na kolumnę (`SpeciesRamp.larchHeight`, rampa 100 m wokół 250 i 650 m, z wierzchu gruntu przez `VerticalScale.metersAboveSea`; `SpeciesRamp.larchField`).
   - Wydzielenia z typem składu nie mają domieszki.
   - W świecie W1 nie ma naturalnego modrzewia (`ForestWorld.vertical()` zwraca null), aż do DR4 (DR1-c).

   `SpeciesRanges.TATRA_ONLY` zawiera teraz tylko limbę. Modrzew poza zespołami Tatr rośnie jedynie jako domieszka (`TatraStonePineStepTT4Test`).
4. **Martwe drewno brzezin.** `DeadwoodFeature`: w wydzieleniu brzeziny 65% złomów, posuszu i pniaków to brzozy (`DeadwoodPlan.BIRCH_STAND_SHARE`, `birchDraw`, nowa sól). Typ wydzielenia liczy się z kodu siedliska chunka dekorowanego.
5. **Komendy.** `/polishforests find stand birch|pine_planted|spruce_planted` szuka na szerokiej kracie najbliższej kolumny wydzielenia danego typu (`HabitatTargets.locate`).
   - W trybie N typy trybu D dają komunikat `not_in_mode`.
   - W świecie W1 komenda jest niedostępna: `vanilla_no_stands` (DR1-d).

   `here` pokazuje w lesie wiersz „Drzewostan: gospodarczy/naturalny, klasa wieku, skład”. Nowe klucze en_us i pl_pl: 12.
6. **Karta norm.** Trzy kolumny dopisane na końcu `ForestNorms.Forest`: `BIRCH_MANAGED` (BMśw), `PINE_PLANTED_MANAGED` i `SPRUCE_PLANTED_MANAGED` (LMśw). Normy z §6.2 (`compositionCard`). `Forest.of(biome, natural)` nigdy ich nie zwraca: powierzchnia wydzieleń podstawowych zostaje w kolumnie swojego lasu (DR1-g).

**Testy (etap 1)**

- `StandCompositionDr1Test` (nowy):
  - pasma typów i ich udziały na równym losie;
  - wydzielenia na obszarze 40 × 40 km: jeden typ na wydzielenie, udziały ±2 p.p., w trybie N 0 sośnin i świerczyn, w zasięgu świerka 0 świerczyn sadzonych, naturalne zawsze podstawowe;
  - w planie LMśw (`TreeStandPlan.of`): modrzew okapu gospodarczego 14,1% (cel 0,20 · 0,75 przy d = 0,5), las naturalny poza zasięgiem 0%, bez pola zasięgu (W1) 0%, w zasięgu 11,1%; brzezina ma 69,9% brzozy w okapie i 0% modrzewia.
- `StandStructureCensusTest`: nowy test typów składu według trybu i skali (powierzchnia wydzieleń gospodarczych, ±2 p.p., wszystkie zielone: brzezina 9,0%, sośnina 24,5%, świerczyna 7,8–8,2%; w trybie N i w zasięgu świerka 0). Raport kolumn leśnych świata w obu trybach, na przykład REAL D: LMśw brzezina 8,5%, sośnina 26,2%, świerczyna 8,3%; grąd sośnina 23,2%.
- `SpeciesRangeRampFeasibilityTest` liczy na funkcjach produkcyjnych. Dochodzi krata kolumn wokół jedliny i buczyny karpackiej (12 × 12 chunków): 0% skoków > 0,5. Największy skok na krawędzi chunka to 0,000 w REAL i 0,068 w GAMEPLAY (próg 0,10). Kontur części O/P leży na krawędziach chunków, ale skokami niewidocznymi (DR1-e).
- `ForestIsolationTest`: trzy nowe przypadki na skalę, po jednym na typ składu (paleta bez kanopy typu; kolumny według mapy wydzieleń; sośnina i świerczyna w świecie trybu D). Wszystkie 44 przypadki mają 0 różnic poza pasem. W typach składu porównanych drzew jest od 109 (świerczyna GAMEPLAY) do 2865, a w pasie zmieniło się od 377 do 527 drzew.
- `ForestCompletenessTest`: każdy typ ma kolumnę karty i jest w symulacji. Powierzchnie z gry ma tylko „z symulacji” (`COMPOSITION_SIMULATION_ONLY`, DR1-h).
- `StandPlanHashTest`: paleta bez typów i domieszki (`withoutDr1`) daje hasze bazy OP2. Pełna paleta ma hasze DR1. Miejsca ziarna „Polska” nie losują ani typu, ani modrzewia, więc ich hasz się nie zmienia; ziarno wydzieleń W1 zmienia hasz.
- `GenerationMemoTest` porównuje z bazą OP1 na palecie bez DR1.
- `StandCensusVerdictTest`: plik werdyktów zapisany świadomie (`-PwriteStandCensus`). Przybyło 30 wierszy kolumn typów: 27 „in” i 3 „tolerance” (N1 drągowiny brzeziny 14,9 wobec 15–20, a1 starodrzewu brzeziny 26,0 wobec 18–25 i świerczyny 31,4 wobec 22–30). Zmieniło się 12 werdyktów:
  - `N3.larch` LMśw gospodarczego „out → in” we wszystkich trzech klasach wieku (14,5–15,0% wobec 10–20; DR0-m);
  - sosna BMśw gospodarczego dwa razy „tolerance → in”;
  - dąb LMśw dwa razy „tolerance → in”, a1 LMśw raz „tolerance → in”;
  - sosna LMśw trzy razy „in → tolerance” (38,4–39,6 wobec 40–50, bo modrzew bierze część okapu);
  - jodła jedliny z BMG gospodarczej w drągowinie „in → tolerance” (49,6 wobec 50–90).

  Nowe „tolerance” przyjęte bez strojenia (DR1-m).

  Wartości innych 56 wierszy zmieniły się przy tych samych werdyktach, tylko w kolumnach gospodarczych lasów z domieszką lub typami. Wierszy „out” jest teraz 10 zamiast 13.
- Pełny `fastTest`: wynik w raporcie etapu.

**Pliki:**
- kod: `StandComposition` (nowy), `ForestStandMap`, `StandMap`, `TreeStandPlan`, `SpeciesRamp`, `SpeciesRanges`, `TreePalette`, `TreeStandFeature`, `DeadwoodFeature`, `DeadwoodPlan`, `ForestWorld`, `PolandChunkGenerator`, `ForestNorms`, `HabitatTargets`, `PolishForestsCommands`;
- datagen: `ModVegetation`, `ModLanguageProvider`;
- testy i dane testów: `SimulatedStands`, `StandCensusSimulationTest`, `GeneratedTreePalette`, `StandCostHarness`, `stand_census_verdicts.txt`, `tools/dev/test_plan.py`, `docs/mapa-testow.md`.

Nie ma nowych bloków, więc migawka rejestru jest bez zmian (0 dopisanych linii) i nie ma tablic zrzutów (KD-5).

**DP-15, DP-17, DP-19** (przypisane DR1 „jeśli w tych samych plikach”) nie zostały wzięte. Leżą w `ForestBlend.takeover`, `TransectPalettes` i `NormsCensus`, których DR1 nie zmienia. Adnotacja jest w `docs/04`.

**Do etapu 2** (komendy w `handoff/DR1/runs.md`):
- `determinism` z nową referencją: zmiany tylko w wydzieleniach z typem i w modrzewiach, okna Tatr 0 różnic;
- karta pełna i karta lasów kroku, porównane werdyktami z kartą DR0;
- `habitats`, `ecotones`, `vegetation`, `present_day`, `vanilla_forests`, `ui`;
- bramka `StandCostTest` ABBA ≤ 1,02 na spokojnej maszynie;
- `checkDatagen` i pełny `run-tests test`;
- „Stan po DR1”, BRIEF, `docs/00` H.4.

## Stan po DR1 (2026-12-03, etap 2: przebiegi w grze, karta, bramka kosztu, bez recenzji wizualnej)

Przebiegi według `python tools/dev/test_plan.py d9bb7c2 --end` (obszary unit, terrain, tatra, generation, norms, stand, norms_tools, vanilla_world, blocks, datagen, ui, mixins, render, gametest_code) oraz `habitats`, `ecotones` i `present_day` z planu kroku. Pierwsza seria (uruchamiacz, 2026-12-02/03) szła na kodzie etapu 1 (`fe88fd8`; `542777a` dodaje tylko dokumenty). Dała trzy porażki: `determinism` wobec referencji DR0 (świat zmieniony celowo, bez trybu krokowego), `ui` (nowy wiersz `here`) i `SliceEqualityTest` (pełny `run-tests test`: 796 testów, 1 błąd). Etap 2 nie zmienia świata, tylko testy i narzędzia:
- tryb krokowy `determinism -PdeterminismStepStands` (strefa `S`, DR1-n);
- `SliceEqualityTest` na palecie bez DR1 (DR1-o);
- `ui` z wierszem drzewostanu w `here` i z `find stand` w obu trybach;
- kolumna karty według typu składu w środku powierzchni (DR1-p) i `table.py` (etykieta typu, `--allow-forests …,transect`, DR1-q);
- `test_plan.py` i `docs/mapa-testow.md` (baza karty DR1, DP-216).

Strażnik gry użytkownika działał przed każdym przebiegiem i co 60 s w trakcie (`build/fa9_waits.log`): **0 min czekania**, żaden przebieg nie został przerwany. Bramka kosztu czekała dodatkowo 403 s na spokojną maszynę (CPU, GPU). Pliki: karta `docs/wycinek/dr1/karta-norm-dr1.csv` i `.md`, bramka `docs/wycinek/dr1/koszt-bramka-dr1.md`, referencja `determinism` bez paczki (wzór dla DR2): `handoff/DR1/determinism_plain/plain.txt` (ten sam świat co `handoff/DR1/determinism_step/plain.txt`; kod generacji między przebiegami bez zmian).

**Wyniki przebiegów**

| # | Przebieg | Wynik |
|---|---|---|
| 1 | JUnit obszarów (`checkDatagen`, migawka rejestru, złote pliki terenu i Tatr, izolacja Tatr, W1; obszar `stand`) | BUILD SUCCESSFUL. `RegistrySnapshotTest` bez zmian (0 dopisanych linii, brak nowych bloków), złote pliki bit w bit, `checkDatagen` bez różnic. Hasze planów: pełna paleta POLAND REAL 5221152611034046203, GAMEPLAY 2150568708604832314, W1 8886657493479839224; paleta bez DR1 równa OP2. `ForestIsolationTest` 44 przypadki, 0 różnic; `StandCensusVerdictTest` 531 wierszy, 10 „out”, 0 zmian; `ChanceCeilingTest` zielony (pułapy bez zmian) |
| 2 | `determinism` bez paczki wobec referencji DR0 (bez trybu krokowego) | EXIT 1, zgodnie z oczekiwaniem: teren 68 z 68 obszarów identyczny, okna Tatr (obszar 11) 0 różnic we wszystkich czterech światach, dekoracja różni się w 29 z 68 obszarów (12 788 kolumn z 1 114 112). Nowa referencja zapisana |
| 3 | `determinism` z trybem krokowym (`-PdeterminismStepZones -PdeterminismStepStands`) wobec referencji DR0 | **EXIT 0**: wszystkie 12 788 różnych kolumn leżą w strefie `S` (lasy z typami składu albo modrzewiem, ich pas i zasięg koron: 702 360 kolumn, 63% okien); poza strefą 0 z 411 752 kolumn. Teren 68 z 68 identyczny. Największe różnice: beskidy REAL N 1909, jedlina GAME D 1726, bór suchy GAME D 1707 (okno sąsiaduje z borem świeżym: 15 650 z 16 384 kolumn w strefie `S`) |
| 4 | `determinism` z C2ME wobec nowej referencji | EXIT 0: teren różni się w 48 z 68 obszarów, poza znanymi obszarami najwyżej 9 bloków na obszar (limit 16), znane obszary jak w DR0 (buczyna GAMEPLAY 3259 / limit 3910, świerczyna REAL 23 / 39); w oknie nad gruntem 0 kolumn |
| 5 | karta `slice -Psites=none` (z kolumną według typu, DR1-p) wobec karty DR0 | EXIT 0, `table.py --fail-on-new --allow-forests fresh_pine,mixed_pine,mixed_forest,oak_hornbeam,upland_fir,lowland_beech,montane_beech,transect`: exit 0. 11 134 komórki, ✗ 245 (DR0 254), 11 nowych (wszystkie w lasach kroku i na transekcie), 20 znikłych, 75 zmienionych werdyktów. Karta pierwszej serii (bez DR1-p) dała 261 ✗ (21 nowych, w tym 1 na transekcie, który nie był na liście lasów kroku) |
| 6 | karta ośmiu lasów kroku (`-PnormsForests=…`, pierwsza seria) | EXIT 0 w 971 s (ok. 2 min na las), wobec karty pełnej tej serii 0 zmienionych werdyktów (KD-2) |
| 7 | `habitats`, `ecotones`, `present_day`, `vanilla_forests`, `tatra` (pierwsza seria) | EXIT 0 każdy (`tatra` 43 min); kod generacji w etapie 2 bez zmian, więc bez powtórki |
| 8 | `ui` | Pierwsza seria EXIT 1 (`here` ma 3 wiersze, test czekał 2). Po poprawce testu EXIT 0: `here` w lesie GAMEPLAY N pokazuje „Stand: managed, mature, composition: of the site”; `find stand birch` 371 m, w trybie N `pine_planted` i `spruce_planted` „not present in this mode”, w trybie D sośnina 295 m i świerczyna sadzona 413 m |
| 9 | bramka `StandCostTest` ABBA (4 rundy × 15 przebiegów, 8 miejsc OP2, worktree `pl-pre-dr1` na `d9bb7c2`, potem usunięty) | wszystkie miejsca 1,018 [0,858–1,095]; tabela niżej (DR1-t) |
| 10 | pełny `tools/dev/run-tests test` | Pierwsza seria: 796 testów, 1 błąd (`SliceEqualityTest`, DR1-o). Po poprawkach etapu 2: **PASS w 2082 s** (796 testów w 154 klasach, 6 pominiętych, 0 błędów; drzewo `4b71ea5ef0f4`, 2026-12-03; po nim zmieniały się już tylko dokumenty) |

**Determinism: obszary z różnicami** (kolumny z 16 384; wszystkie w strefie `S`). REAL N: beskidy 1909, buczyna niżowa 90, ols 26, świerczyna górska 112, bór wilgotny 182, olsza szara 112. REAL D: buczyna 90, ols 198, bór bagienny 11. GAME N: beskidy 481, grąd 198, buczyna 217, jedlina 1529, bór bagienny 48, łęg 9, świerczyna 60, bór suchy 1202, buczyna karpacka 53, olsza szara 427. GAME D: 471, 157, 217, 1726, 811, 9, 60, 1707, 53, 623 (te same obszary). Okna olsu, świerczyny, olszy szarej, boru suchego, boru bagiennego i łęgu nie są „czyste”: leżą w 31–100% w strefie `S`, bo sąsiadują z lasami kroku. Plan etapu 1 zakładał, że zostaną identyczne; tryb krokowy pokazuje, że różnice są tylko przy lasach kroku (DR1-n).

**Karta: lasy kroku i kolumny typów** (pełna karta etapu 2; normy §6.2, tolerancja ±20%).

| Las / kolumna | Nowe ✗ | Znikłe ✗ | Uwagi |
|---|---|---|---|
| LMśw gospodarczy | 4 | 10 | `N3.larch` 11,2–18,8% w komórkach REAL i GAME N gosp2 (norma 10–20), ✗ z DR0-m zniknęły; sosna REAL 26,7–31,5% (✗, DR1-r) |
| BMśw gospodarczy | 3 | 5 | GAME N gosp2 drągowina: `N3.larch` 12,9 i `N2.a1_height` 21,9 (DR1-s); GAME N gosp1 `N3.oak` 14,9 (16,8 ≈ w DR0; powierzchnia podstawowa, modrzew 9,7% bierze część okapu, sosna 70,4 → 63,4) |
| grąd | 1 | 5 | ✗ to miejsce m2 GAME D w kolumnie sośniny (DR1-p); znikłe: `N3.maple_ash` naturalnego GAME (18,0 → 17,4 ≈) i komórki m2 w nowej kolumnie |
| buczyna niżowa | 2 | 0 | `N10.volume` gospodarczy REAL gosp2 6,75 wobec 7,3 ≈ w DR0 (oba tryby; modrzew 0,05 w okapie) |
| transekt | 1 | 0 | `N15.order` REAL D (DR1-q) |
| brzezina (z gry) | — | — | BMśw gosp2 REAL N/D i LMśw gosp1 GAME N/D: Brz 68,7–71,3% ✓ (50–80), So 17,3–22,4%, 0 ✗ |
| sośnina (z gry) | — | — | LMśw gosp2 GAME D So 88,9% ✓; grąd m2 GAME D So 40,4% ✗ (kwadrat częściowo poza sośniną): 1 ✗, granica §6.1 pkt 3 |
| świerczyna sadzona (z gry) | — | — | BMśw gosp2 GAME D Św 65,5% ≈, 0 ✗ |

Lasy poza zakresem kroku: 0 nowych ✗ (§6.1 pkt 3). Karta drugiej serii wobec pierwszej: 1 nowy ✗ (komórka grądu m2 w kolumnie sośniny), 17 znikłych (komórki przeniesione do kolumn typów), bez innych zmian werdyktów poza tymi przeniesieniami.

**Bramka kosztu** (`docs/wycinek/dr1/koszt-bramka-dr1.md`; mediana z rund, iloraz par rund head/pre: mediana [min–max]).

| Miejsce | pre ms/chunk | head ms/chunk | head/pre |
|---|---|---|---|
| REAL buczyna niżowa | 1,454 | 1,432 | 0,972 [0,877–1,054] |
| REAL grąd | 1,503 | 1,525 | 1,014 [0,857–1,068] |
| REAL ols | 1,077 | 1,056 | 0,998 [0,789–1,086] |
| REAL świerczyna | 1,319 | 1,329 | 1,010 [0,780–1,063] |
| GAME buczyna niżowa | 1,049 | 1,002 | 0,954 [0,823–1,042] |
| GAME grąd | 1,476 | 1,507 | 1,033 [0,881–1,065] |
| GAME ols | 1,009 | 0,960 | 0,950 [0,824–1,029] |
| GAME świerczyna | 1,413 | 1,375 | 0,962 [0,880–1,028] |
| wszystkie miejsca | 1,329 | 1,352 | 1,018 [0,858–1,095] |

Żaden iloraz nie przekracza 1,02 poza przedziałem par rund, więc według §5.3 bramka przechodzi i DR-R nie wchodzi. Jedno miejsce (grąd GAMEPLAY 1,033) ma medianę ponad progiem; rozrzut jest szeroki (inny proces brał chwilami 20–45% CPU). Skrypt porównania pierwszej serii nie czytał wierszy miejsc uprzęży z zapisem bloków i podał tylko „wszystkie miejsca” oraz fałszywe „hasze równe”. Po poprawce wyrażenia: hasze pre i head różnią się w 6 z 8 miejsc (9 × 9 chunków sięga lasów kroku), w obrębie buildu są równe w każdej rundzie. Uprząż nie ma miejsc typów składu (trybu D), więc bramka nie mierzy wydzieleń z typem.

**Kryteria „Ukończony, gdy” i KD**

| Kryterium | Stan |
|---|---|
| udziały typów w spisie struktury ±2 p.p. | spełnione (etap 1: brzezina 9,0%, sośnina 24,5%, świerczyna 7,8–8,2%) |
| w trybie N 0 sośnin i świerczyn sadzonych | spełnione (spis struktury; `find stand` w trybie N: „not present”) |
| 0 modrzewi w lesie naturalnym poza zasięgiem; granica nie wzdłuż krawędzi chunka | spełnione z odstępstwem DR1-e (największy skok na krawędzi chunka 0,068 ≤ 0,10, 0% skoków > 0,5) |
| w Tatrach 0 różnic bloków | spełnione (obszar 11, cztery światy, 0 kolumn) |
| `ForestIsolationTest` dla każdego typu składu | spełnione (3 typy × 2 skale, 0 różnic) |
| KD-1 drzewostan | `habitats`, `vanilla_forests` EXIT 0 |
| KD-2 karta | spełnione: werdykty wobec DR0, karta lasów kroku 971 s, typy z gry częściowo (DR1-p), reszta z symulacji |
| KD-3 zgodność | złote pliki bit w bit, `determinism` krokowy EXIT 0 (DR1-n), C2ME EXIT 0, izolacja zielona, pułapy bez zmian, nowe stałe enumów na końcu (`StandComposition` nowy, w `ForestNorms.Forest` trzy dopisane na końcu), nowe sole (`feature.stand.composition`, sole domieszki i martwego drewna brzezin), `landscape/m1` nietknięte |
| KD-4 Z10 | granice typów to granice wydzieleń z rampą kolumna po kolumnie (ZW-6), zasięg modrzewia z rampy; `ecotones` EXIT 0 |
| KD-5 bloki | brak nowych bloków: migawka bez zmian, `checkDatagen` zielony, bez tablic zrzutów |
| KD-6 koszt | bramka przechodzi w rozrzucie ABBA (DR1-t) |
| KD-7 dokumentacja | „Projekt DR1”, ten rozdział, `docs/00` H.4 (DR1-a … DR1-t), BRIEF, mapa testów; czekanie 0 min; paczkę `.mrpack` robi workflow |
| KD-8 obie skale, oba tryby | `determinism` i karta w obu skalach i obu trybach, `ui` w trybach N i D (GAMEPLAY), `vanilla_forests` dla W1 |

**Odstępstwa (B3, warianty w `docs/00` H.4):** DR1-e (kryterium krawędzi chunka), DR1-n (strefa krokowa szersza niż same wydzielenia z typem), DR1-p (kolumna według typu zamiast powierzchni według typu), DR1-q (transekt trybu D), DR1-r (sosna LMśw REAL poza tolerancją), DR1-s (modrzew BMśw drągowiny), DR1-t (jedno miejsce bramki ponad 1,02 w rozrzucie). DP-15, DP-17 i DP-19 nie wzięte (inne pliki), DP-216 zrobione, DP-214 częściowo (`docs/04`).

**Do sprawdzenia w grze:** lista w raporcie kroku (pole checklist), miejsca przez `/polishforests find stand …`, `find biome …` i `here`.

Po DR1 łańcuch M3 się zatrzymuje (plan 1.0, `docs/00` I.2, V1-6); DR2 i dalej przechodzą do wersji 1.1.


## Stan po DR4a (plan 1.0, tor W1, scalone w partii P1 2026-12-03)

Pierwszy podkrok DR4 („Etap 1 (najpierw zabezpieczenie)”), wykonany w planie 1.0 (`docs/06` §2.1, §3) jako DR4a; propozycja toru `docs/research/v1/tory/w1/DR4a.md`, commit `4cc7355`, drobne wybory `docs/00` I.4 (DR4a-a … DR4a-f).

- `DeterminismClientGameTest`: po światach „Polska” zestaw pięciu światów „Default + Polish Forests” z 4 oknami 8 × 8 chunków (`w1 default <i>`: `forest_edge`, `plains`, `meadow`, `grove`), porównania jak w obszarach „Polska” (teren dokładnie, dekoracja stałej kolejności dokładnie, swobodna i odwrócona z limitami udziału, referencja: ten sam zestaw modów dokładnie, drugi raport J1-q). Obszary „Polska” liczone i zapisywane jak przedtem.
- `gametest/W1Windows` (czysta Java): tabela okien, wyszukiwanie biomu wanilii w owiniętym źródle, odstęp i ponowienia, klucze; narożniki w liniach `w1window`. JUnit `W1WindowsTest` (8 testów).
- Strefy okien W1 (`F`, `W`, `f`, `E`, `B`, `.`) i flaga `-PdeterminismStepW1` dla DR4-lite (dekoracja może się różnić tylko w `W`, `E`, `f`); `-Pscales=w1` uruchamia same okna W1.
- Świat i drzewa bez zmian. Referencję okna W1 liczy INT w P1 na `main` z DR1 (`docs/06` „Stan po partii P1”). DP-208 zamknięty.
- **Po przebiegach P1 (INT, runda poprawek, `docs/00` I.5 P1-a … P1-e):** okna trzymają ≥ 32 chunki od punktu odrodzenia (`forest_edge` w (960, −64) zamiast (−64, −64), gdzie chunki były udekorowane przy wczytaniu świata); odwrócona kolejność w oknach W1 tylko raport (wanilia zależy od kolejności: `plains` 5,6%, `grove` 4,6%); wpis znanego terenu `w1 plains` z C2ME (10 883 bloków). Referencja okna W1: `handoff/v1/INT/P1/determinism_w1/plain.txt` z przebiegu `-Pscales=w1` (bez paczki EXIT 0, z C2ME EXIT 0). `W1WindowsTest` 10 testów.

## Projekt DR4-lite (szkic z propozycji DR4a, plan 1.0; wersja lite DR4 według `docs/06` V1-1 b)

**Cel:** w świecie W1 równiny i łąki mają drzewa planera (formy `SOLITARY` i kępy jak F7) zamiast drzew wanilii; `grove` według decyzji (domyślnie świerczyna); mocniejsze kryterium pni w `vanilla_forests` (DP-125); biom powierzchni na wysokich szczytach (DP-120); przebieg kontrolny 2 miejsc W1. Bez 10 brakujących lasów, bez podmiany biomów nieleśnych i bez zasięgu H (1.1).

**Etap 1 (dzień 2):**
1. **Filtr drzew wanilii** (nowy mixin `ChunkGeneratorVanillaTreesMixin` albo `@WrapOperation` w istniejącym `ChunkGeneratorVanillaForestsMixin`): w `applyBiomeDecoration` pominąć umieszczone cechy `minecraft:trees_plains` (`plains` i `sunflower_plains`) i `minecraft:trees_meadow` tylko przy źródle `VanillaForestsBiomeSource`. Ziarno cech wanilii to `setFeatureSeed(decorationSeed, index, step)`, więc pominięcie cechy nie przesuwa losowania pozostałych: reszta dekoracji wanilii i teren bez zmian (dowód: `determinism -Pscales=w1 -PdeterminismStepW1`). Nie przez `BiomeModifications` Fabrica (zmieniłoby też zwykły świat Default z modem).
2. **Drzewa planera na równinach i łąkach:** w `VanillaForestWorld` kolumny `plains`, `sunflower_plains`, `meadow` dostają kod siedliska łąki świeżej (`HAY_MEADOW`, reguły drzew F7 `SOLITARY` i kępy) zamiast kodu obcego, ale z maską „tylko drzewa” (runo, mchy, martwe drewno i fauna moda tam nie stają; trawy i kwiaty wanilii zostają). Do wyboru przy projekcie etapu: (i) nowy bit maski w `ChunkHabitats` (obok `blocked`) czytany przez cechy runa, (ii) osobny przebieg `TreeStandFeature` tylko dla drzew poza lasem w W1. Gęstość jak F7 na łąkach świeżych (drobny wybór, liczby z `vanilla_forests` P1). Wsie: drzewa nie stają w zasięgu elementów struktur (`pieceDistance`, jak dziś w lasach W1).
3. Liczby z `vanilla_forests` P1 (priorytet 1 po P1) jako baza gęstości.

**Etap 2 (dzień 3):**
4. **`grove`:** decyzja domyślna „zamienić na świerczynę”. Uwaga: zamiana w źródle biomów (z `KEPT` do `REPLACEMENTS` → `MONTANE_SPRUCE_FOREST`) zmienia biom widziany przez reguły powierzchni wanilii (`grove` ma własną pokrywę ze śniegu i śniegu sypkiego), więc teren okna `grove` się zmieni; kryterium DR4 dopuszcza to tylko jako „świadomie zastąpione”, opisane w raporcie, a `-PdeterminismStepW1` dziś wymaga terenu bez zmian. Wariant bezpieczniejszy dla terenu: biom zostaje, filtr pomija `minecraft:trees_grove`, a świerki planera stają jak w pkt 2 (kod świerczyny górskiej z maską „tylko drzewa”). Wybór przy projekcie etapu 2 (drobny wybór do CP-1.0-1).
5. **DP-125:** w `VanillaForestsClientGameTest.area` dolna granica pni na las, ≥ 30 na 1000 kolumn lasu (zmierzone 76,5 i 90,2; w P1 grąd 30,1 i buczyna niżowa 22,6 z kolumnami pod wodą, więc granicę liczyć na suchych kolumnach, `docs/06` „Stan po partii P1”), plus nowe: 0 kłód wanilii jako pni na równinach i łąkach poza strukturami.
6. **DP-120:** `VanillaForestWorld.surfaceBiome` próbkuje na wysokości z `getBaseHeight` (albo na maks. wysokości świata) zamiast stałego Y 256; koszt sondy w raporcie.
7. **`ForestPerformance`:** 2 miejsca W1 (raport, M3-19), przebieg kontrolny wobec Default bez moda.

**Pliki:** `worldgen/vanilla/VanillaForests`, `VanillaForestWorld`, mixin filtra, własny blok na końcu `ModVegetation` (jeśli reguły drzew W1 idą przez dane), `VanillaForestsClientGameTest`, `ForestPerformance`, `W1Windows`/`W1WindowsTest` przy zmianie stref; klucze językowe tylko w swoim bloku.

**Testy (lekki reżim; gametesty w kolejce INT, P3):** `VanillaForestsTest`, `W1WindowsTest`, nowe testy filtra i maski; gametesty: `vanilla_forests`, `determinism -Pscales=w1 -PdeterminismStepW1 -PdeterminismReference=<handoff/P1/determinism_w1>/plain.txt` (teren okien i strefy `.`/`F`/`B` bez różnic), pełny `determinism` „Polska” 0 różnic.

**Ukończony, gdy:** 0 kłód wanilii jako pni na równinach i łąkach poza strukturami (`vanilla_forests`); drzewa planera na równinach i łąkach w liczbie z drobnego wyboru; teren okien W1 bez różnic wobec referencji P1 (poza oknem `grove`, jeśli wybrano zamianę biomu, z opisem); „Polska” 0 różnic; DP-120 i DP-125 zamknięte.

**Do sprawdzenia w grze (DR4-lite):** nowy świat „Default + Polish Forests”: `/polishforests find biome plains` (samotne drzewa planera zamiast dębów wanilii), `/polishforests find biome meadow`, `/polishforests find biome oak_hornbeam_forest` (brzeg lasu bez wanilijnych dębów), `/polishforests find biome grove` (świerczyna), wieś na równinie bez drzew w środku zabudowy.

**Dni:** 1,5–2 (z 2,5–3 pełnego DR4). **Tier:** high (mixin dekoracji, brak złotego testu W1).

## Stan po DR4-lite (plan 1.0, tor W1, krok DR4L, scalone w partii P3 2026-12-04; bramka DR4 zielona, wyniki przebiegów P3 w `docs/06` „Stan po partii P3”)

Propozycja toru `docs/research/v1/tory/w1/DR4L.md`, commit `3d12179` (etap 1 `6fb1010`, etap 2 `bea1b41`, runda 1 `3d12179`), drobne wybory `docs/00` I.10 (DR4L-a … DR4L-o). Świat „Polska” bez zmian z konstrukcji: nowe kody, maska i filtr działają tylko przy źródle `VanillaForestsBiomeSource`.

- **Filtr drzew wanilii:** nowy `ChunkGeneratorVanillaTreesMixin` (`@WrapOperation` na `FeaturePlacer.placeWithBiomeCheck` w `applyBiomeDecoration`) pomija `minecraft:trees_plains`, `trees_meadow`, `trees_grove` (`VanillaForests.REPLACED_TREE_FEATURES`, `worldgen/vanilla/VanillaTrees`); reszta dekoracji wanilii i teren bez zmian (ziarno na cechę). `trees_meadow` odpala się po drzewach planera (duże dęby z ulami łąk jak w wanilii, DR4L-n).
- **Drzewa planera na otwartym terenie** (`VanillaForests.OpenLand`: `MEADOW` = `plains`, `sunflower_plains`, `meadow`; `GROVE` = `grove`): biom zostaje wanilijny; maska `open_trees` w `ChunkHabitats` (kolumny, na których sadzi tylko drzewostan moda); samotne drzewa na kodzie łąki świeżej (F7, `SOLITARY`, 0,1 na chunk), kępy w płatach szumu (nowa sól `vanilla_forests.copses`, ok. 3% terenu, `COPSE_CODE` z `Association.FIELD_COPSE`), gaj z `GROVE_CODE` (`Association.GROVE_SPRUCES`, świerk `MONTANE` 85%, nizinny 15%). Dwie nowe reguły drzew samotnych w palecie `tree_stand` (blok `w1OpenLandTrees` na końcu `ModVegetation`): datagen `tree_stand.json` +62, `en_us.json` i `pl_pl.json` po +2 linie (scalenie P3). Migawka rejestru bez zmian.
- **Gdzie biegnie drzewostan:** w chunku z lasem moda z dyspozytora biomu siedliska (sadzi też na `open_trees`), w chunku bez lasu moda ficzer `polishforests:tree_stand` raz na chunk w miejscu pierwszej pominiętej cechy wanilii; rozstrzyga własny `ChunkHabitats` chunku.
- **DP-120** zamknięte (sonda Y 319), **DP-125** zamknięte (≥ 30 pni planera na 1000 suchych kolumn lasu, spis otwartego terenu `openLandArea`: 0 drewna wanilii na równinie i w gaju, ≥ 1 pień planera na ≥ 8000 kolumnach).
- **Przebieg kontrolny W1:** `-Pgametest=performance -Psites=w1` (`ForestPerformance.w1`, równina i grąd wobec Default z tym samym ziarnem; raport bez progu, M3-19).
- **Przebiegi toru (kod `bea1b41`, przed rundą 1):** `vanilla_forests` PASS (równina 8 pni planera, 0,47 na chunk otwartego terenu; łąka 4 pnie; gaj 51 pni, 5,56 na chunk; drewno wanilii 0 wszędzie; DP-125: 42,3–63,9 pni na 1000 suchych kolumn; liczniki 128 drzew zaplanowanych, 793 pominięte cechy, 106 chunków bez kolumny lasu); `determinism -Pscales=w1 -PdeterminismStepW1` wobec P1 PASS (teren 0 różnic, zasięg lasu i reszta 0 we wszystkich oknach, swobodna kolejność ≤ 0,36%); to samo z C2ME PASS.
- **Odstępstwa:** pomiar W1 jako osobny tryb `-Psites=w1` (4 linie w `PerformanceClientGameTest`, plik spoza listy toru); `find biome plains` nie istnieje (`find biome` zna w W1 tylko biomy siedlisk), więc lista „Do sprawdzenia w grze” używa `/locate biome` dla biomów wanilii; pliki spoza listy toru (DR4L-o); `grove` w wariancie „biom zostaje” (DR4L-b) zamiast domyślnej świerczyny z projektu.
- **Znane skutki:** stare zapisy W1 — chunki zapisane przed dekoracją bez pola `open_trees` zostają bez drzew wanilii i planera (DP-225, obok szwu V1-d1); DP-120 może dać szew mieszania drzewostanu w nowych chunkach pod szczytami; Y 319 nie śledzi wysokości świata z paczki danych (DP-226). Drobiazgi DP-223 … DP-227 na liście „Do kroku porządkowego” w `docs/04`.
- **„Ukończony, gdy” (stan po etapie 1 P3):** 0 kłód wanilii na równinach i w gaju, drzewa planera w liczbie z DR4L-d, teren okien W1 bez różnic i DP-120/DP-125 — spełnione w przebiegach toru; do potwierdzenia w P3 na kodzie `3d12179` (runda 1): `vanilla_forests`, `determinism` bez paczki z `-PdeterminismStepW1` („Polska” 0 różnic wobec DR1) i z C2ME.
- **„Ukończony, gdy” (etap 2 P3, kod `69ee271` z rundą 1): spełnione, bramka DR4 zielona (DR4-lite w 1.0).** `vanilla_forests` PASS: drewno wanilii 0 na równinie, łące i w gaju; pnie planera równina 8 (0,47 na chunk), łąka 4 (0,12), gaj 51 (5,56); DP-125 42,3–63,9 pni na 1000 suchych kolumn (≥ 30); liczniki 121 / 787 / 105. `determinism` bez paczki: „Polska” 72/72 porównań bez różnic wobec DR1, okna W1 teren 0 różnic, dekoracja tylko na otwartym terenie (6/2833, 882/4175, 334/5230, 5201/5833), swobodna ≤ 0,20%; z C2ME `w1 plains` 10 883 bloków (limit 13 059), okno powierzchni ≤ 19 kolumn (limit 32). Pełny `test` PASS (823 testy). Dąb z ulem łąki (DR4L-n) nie trafił się w próbce spisu (ok. 34 chunki, oczekiwane ok. 0,3) — tylko punkt „Do sprawdzenia w grze”. Przebieg kontrolny W1 `-Psites=w1` odłożony do przeglądu cz. 2.

**Do sprawdzenia w grze (DR4-lite, nowy świat „Default + Polish Forests”):** `/locate biome minecraft:plains` (samotne drzewa planera i rzadkie kępy zamiast dębów i brzóz wanilii, bez runa moda na trawie); `/locate biome minecraft:grove` (smukłe świerki planera na śniegu gaju); `/locate structure minecraft:village_plains` (wieś bez drzew w zabudowie); `/polishforests find biome oak_hornbeam_forest` (brzeg grądu przy równinie z płaszczem krzewów); `/locate biome minecraft:meadow` (rzadkie drzewa planera, czasem duży dąb wanilii z ulem; `/polishforests here` na kępie: „kępa drzew na otwartym terenie”).

## Stan po DR4R (plan 1.1, tor W1, scalone w partii Q2 2026-12-10; zamknięty w etapie 2 partii Q2)

Propozycja toru `docs/research/v11/tory/w1/DR4R.md` (spis 27 cech drzew wanilii 26.3 z decyzją dla każdego biomu, reguły lasów siedliskowych), commity etap 1 i 2 do `c17f39a`, runda 1 `f5d177d`, propozycja `2ef2f85`; drobne wybory `docs/00` I.23 (DR4R-a … DR4R-o). Teren W1 i świat „Polska” bez zmian z konstrukcji (zmiany działają przy źródle `VanillaForestsBiomeSource` i masce `open_trees`).

- **V11-2 (b), żaden biom W1 nie sadzi drzew wanilii:** filtr `VanillaForests.REPLACED_TREE_FEATURES` = spis wszystkich 27 cech drzew (JUnit `VanillaTreeFeaturesTest` liczy spis z jara gry); dąb z ulem łąki wycofany. Biomy bez drzew wanilii dostają drzewa planera według `VanillaForests.OpenLand` (nowe stałe na końcu: `HEATH` — sawanny, `snowy_plains`; `STAND` — dżungle, namorzyn, gaj wiśniowy, blady ogród, `dappled_forest`, `wooded_badlands` z drzewostanem lasu moda, kod `standCode` z pokryciem `OPEN`); `MEADOW` rozszerzone o `sparse_jungle` i `windswept_*`; bez drzew: `ice_spikes`, rzeki, oceany, biomy jaskiń.
- **V11-3 (a), 10 brakujących lasów** z typu siedliskowego map wanilii (`VanillaSites`, dwa nowe szumy `vanilla_forests.site_bands`, `site_patches`): bór suchy, wilgotny, bagienny, nadmorski, łęgi wierzbowo-topolowy, jesionowo-olszowy, wiązowo-jesionowy, jedlina wyżynna, olszyna górska, kosodrzewina. Biom lasu siedliskowego trafia do sekcji chunka dopiero w jego dekoracji (`VanillaForestWorld.writeSites`; `BiomeManagerMixin` w `WorldGenRegion` daje wynik niezależny od kolejności), więc teren i reguły powierzchni się nie zmieniają; uchwyty lasów siedliskowych na końcu `possibleBiomes` z listami cech siedlisk (kolejność cech bez zmian, `VanillaFeatureOrderTest`). Klimat kolumny z biomu wanilii ćwierćbloku; skala pionowa W1 10 m na blok nad Y 63 (modrzew i Dbb od H). `/polishforests find biome` zna 18 lasów (`/locate biome` lasów siedliskowych nie znajduje).
- **Runda 1:** gleba lasów siedliskowych i ekotonów z kodu gospodarza świata 1.0 (`hostCodes`; wierzch gleby jak w 1.0 także w borach i buczynach), kosodrzewina tylko na płatach stoków śnieżnych (część stoków zachowuje kozice i rudy), okna `determinism` W1 `taiga` i `windswept_forest` (razem 9 okien).
- **Przebiegi toru (etap 2, przed rundą 1):** `vanilla_forests` PASS — `find biome` 18 z 18, 0 kłód wanilii we wszystkich spisach, teren odwróconej kolejności 0, dekoracja 3,92% (limit 5%), pnie planera na 1000 suchych własnych kolumn 29,8–51,5 (kosodrzewina 6,9), 8 lasów DR4a 42,4–63,9; `determinism -Pscales=w1 -PdeterminismStepZones` wobec P6-f PASS po poprawce klucza pamięci lasów siedliskowych (teren 0 w 4 dawnych oknach, stała kolejność 0 we wszystkich 7, dekoracja wobec 1.0 tylko w strefach `W` i `f`).
- **Odstępstwa:** KD-1 lasów siedliskowych tylko raportowane (DR4R-m, DP-228); 5 okien W1 bez referencji 1.0 (DR4R-o, DP-229); podmiana biomów nieleśnych zabiera ich stworzenia i rudy (DR4R-l).
- **Do kroku porządkowego:** DP-228 … DP-234 (`docs/04`). **Pomiar:** koszt W1 z lasami siedliskowymi w A/B nr 1 (`quiet-pending.md`).
- **„Ukończony, gdy”:** do potwierdzenia w partii Q2 na kodzie scalonym (z rundą 1): `vanilla_forests` (0 drewna wanilii w każdym biomie W1, 18 lasów `find biome`), `determinism` bez paczki i z C2ME (teren 0 różnic, okna W1 tylko biom i dekoracja), DP-223 (H1) w tym samym przebiegu `vanilla_forests`.
- **Partia Q2, etap 2 (INT, 2026-12-10, `docs/07` „Stan po partii Q2”):** `vanilla_forests` PASS (`find biome` 18 z 18, 0 kłód wanilii w 64 spisach, DP-125 8 lasów DR4a 30,0–64,2, raster odwrócony teren 0 / dekoracja 3,92%, DP-223 bez porażki); `determinism` bez paczki wobec 1.0: teren identyczny w 68 obszarach „Polski” i 4 dawnych oknach W1, dekoracja okien tylko w strefach `F`/`W`/`f` (strefa `.` 0). Z C2ME dwie usterki blokujące poprawione w rundzie INT: `BiomeManagerMixin` nie nakładał się na nadpisanie C2ME (priorytet 1500, DP-233 zamknięte) i `writeSites` czytał biomy chunka w trakcie wypełniania przez zFastNoise (`MissingPaletteEntryException`; teraz najpierw kopia biomów źródła). Po poprawkach start i oba typy świata z paczką bez błędu, kolejność stała 0 różnic; `determinism -Poptimization` wobec przebiegu bez paczki tego samego kodu PASS (okno nad gruntem ≤ 10 kolumn, teren poza znanymi obszarami ≤ 9 bloków; okno W1 `taiga` dopisane do znanych obszarów terenu, 2050 bloków jaskiń wanilii pod C2ME). **Ukończony** z odstępstwami DR4R-m, DR4R-o, Q2-h.

**Do sprawdzenia w grze (DR4R, nowy świat „Default + Polish Forests”):** `/locate biome minecraft:savanna` i `minecraft:snowy_plains` (samotne sosny i brzozy zamiast akacji i świerków); `/locate biome minecraft:jungle`, potem `/polishforests here` (łęg wiązowo-jesionowy planera nad trawą dżungli, druga linia: siedlisko łęgu); `/locate biome minecraft:cherry_grove`, `minecraft:pale_garden`, `minecraft:dappled_forest`, `minecraft:mangrove_swamp` (grąd, buczyna, topole i wierzby, olsze — bez drzew wanilii); `/polishforests find biome willow_poplar_forest`, `elm_ash_forest`, `ash_alder_forest` (łęgi na brzegach rzek wanilii), `coastal_pine_forest`, `bog_woodland`, `dry_pine_forest`, `moist_pine_forest`, `upland_fir_forest`, `gray_alder_forest`, `dwarf_pine_scrub` (płaty kosodrzewiny na stokach śnieżnych).

## Stan po DR2 (plan 1.1, tor DR, scalone w partii Q2 2026-12-10; zamknięty w etapie 2 partii Q2, bramka kosztu w nocy)

Propozycja toru `docs/research/v11/tory/dr/DR2.md`, commity etap 1 `972017d`, `20654c0`, etap 2 `d40f6cd`, `447f5d5`, `2cb0c3e`, poprawka `5729e1d`, propozycja `8a9ffa6`; drobne wybory `docs/00` I.24 (DR2-a … DR2-r).

- **`SpeciesTraits` (DP-10, ZM-8):** jedna tabela cech gatunku (iglasty, zimozielony, marcescencja, odrośla, rozwidlenie, formy zamierania, złom, sucha korona, `suckers`), wartości 1:1 z dawnych `switch` (`SpeciesTraitsTest`), strażnik ZM-8. M3-26: bliźniaki M2 usunięte z `TreeStandFeature` (`TWIN_SALT` wycofana).
- **Osika `ASPEN`** (stałe na końcach enumów, 6 bloków, drewno topoli wanilii, kształt SLENDER wyższy i węższy od brzozy, jesień złocista → czerwonopomarańczowa) w **grupach klonalnych** (`TreeStandPlan.Clones`, pole `feature.stand.aspen_clone`, sól `CLONE_SALT`; dyski 4–8 bloków na kracie 32): BMśw i LMśw 1,2% / 2% (gospodarczy / naturalny), grąd 0,6% / 1,5%, buczyna bez osiki.
- **Dąb bezszypułkowy `SESSILE_OAK`** (6 bloków, drewno dębu wanilii, korona węższa z przewodnikiem do szczytu, lato `0x485830`) przez **podział dębów** (`TreeStandPlan.Split`, sól `SPLIT_SALT`) z polem zasięgu `SpeciesRamp.sessileOak` (O ≥ 0,35 lub P ≥ 0,40, H ≤ 600 m; w W1 pełny zasięg): BMśw 0,8, LMśw 0,55, grąd 0,4, buczyna 0,5.
- **Karta norm:** klucz `aspen` (N3 0–5% w bn, bm, ln, lm), kontrola `X.sessile_oak_of_oaks`.
- **Liczby JUnit (plany palety, 32 × 32 chunki):** osika w a1 0,8–2,1%, grupy ≥ 3 pnie w 58–87% wystąpień; Dbb wśród dębów BMśw 80–81%, LMśw 55%, grąd 38–40%; poza zasięgiem 0.
- **Przebiegi toru:** `slice -Psites=saplings` 0 problemów (osika 1/6/17 kłód, Dbb 2/11/16); karta `mixed_pine_forest,mixed_forest` wobec DR1: nowe ✗ 0, znikłe ✗ 0; `fauna -PfaunaOnly=squirrel`: tablica DR2 12 wiewiórek, utknięte 0, 221 próbek na pniach osiki (przebieg przerwany po 22 min — DP-238). INT po datagenie: `StandDr2Test`, `StandPlanHashTest` (trójka haszy DR2), `ForestIsolationTest`, `SpeciesCompletenessTest`, `TreeWoodTest`, `RegistrySnapshotTest` (z nową migawką) zielone.
- **Odstępstwa:** rejestr +12 bloków (nie ok. +24: drewno wanilii, U-8); LMw bez osobnej palety; świat zmienia się celowo w BMśw, LMśw, grądzie i buczynie w obu typach świata.
- **Do kroku porządkowego:** DP-235 … DP-240, DP-244 (`docs/04`).
- **„Ukończony, gdy”:** do potwierdzenia w partii Q2: `determinism` w trybie KF-3 (teren 0, „Polska” zmienia się tylko w lasach z grupami i podziałem — strefa `S`), pełna karta (✗ ≤ 245, bez nowych ✗ wobec DR1), `slice` `samples`, `saplings`, `felling`, bramka kosztu ABBA ≤ 1,02 (slot quiet, tylko w nocy; inaczej `quiet-pending.md`).
- **Partia Q2, etap 2 (INT, 2026-12-10):** `determinism` KF-3 + `-PdeterminismStepStands` wobec 1.0: teren 0, dekoracja „Polski” tylko w strefie `S` (do 3044 z 16384 kolumn, poza `S` 0); karta: ✗ 245 (DR1 245), nowe ✗ 0, `N3.aspen` BMśw 0–4,79%, LMśw 0–1,46%, `X.sessile_oak_of_oaks` BMśw 60,6–89,8%; `samples` PASS, `saplings` PASS w powtórce (osika 6/13/5, Dbb 7/11/6 z 24; problemy 0), `felling` treść zgodna (osika 2/18/25, Dbb 1/24/56 kłód), zapis świata przy zamykaniu utknął na IO (DP-246); tablica wiewiórek: 12 żywych, utknięte 0, 198 próbek na osikach; `SliceEqualityTest` poprawiony (reguły bez `clones`/`split`). **Ukończony; bramka kosztu ABBA odłożona do nocy (otwarta).**

**Do sprawdzenia w grze (DR2):** `/polishforests find biome mixed_forest`, potem `/season set mid_autumn` (kępy żółtych do czerwonopomarańczowych osik, młode osiki w lukach); `/polishforests find biome mixed_pine_forest` na zachodzie świata (część dębów z węższą koroną i ciemniejszymi liśćmi, F3: `polishforests:sessile_oak_trunk`); `/polishforests find biome oak_hornbeam_forest` i `lowland_beech_forest` (oba dęby, w buczynie bez osik); ścięty Dbb daje kłody dębu, osika kłody topoli; sadzonka Dbb w trzech rozmiarach, zimą młode Dbb z suchymi liśćmi; wiewiórka na osikach nie utyka; zakładka kreatywna z blokami osiki i Dbb (nazwy en_us i pl_pl).

## Stan po DR3 (plan 1.1, tor DR, scalone w partii Q3 2026-12-10; ocena w etapie 2 partii Q3)

Propozycja toru `docs/research/v11/tory/dr/DR3.md`, commity etap 1 `1c93c67`, etap 2 `52d1e0e`, scalenie z `origin/main` `4956900`, runda przeglądu 1 `bb96200`, propozycja `28883fd`; drobne wybory `docs/00` I.30 (DR3-a … DR3-l).

- **Mapa wydzieleń:** nowe stałe na końcu `AgeClass` (`CLEARCUT`, `PLANTATION`, `THICKET`); stadium młode to osobna odpowiedź mapy (`StandMap.youngStage`), klasa drzewostanu sprzed kroku zostaje (planer, terytoria koron, martwe drewno, pułapy szans i luki widzą tylko klasy dorosłe). Nowe pole `feature.stand.young` (sól `YOUNG_SALT`): 3 / 4 / 5% wydzieleń gospodarczych to zrąb / uprawa / młodnik (razem 12%), pozostałe 88% identyczne. Tylko świat „Polska” (`withYoungStands(true)`); W1, podglądy i testy dawnych kroków bez stadiów.
- **Izolacja:** `TreeStandPlan.of` bez zmian; stadium tylko pomija przy zapisie drzewa czyszczonych kolumn (`YoungStandPlan.use`) i sadzi własne drzewka po pozostałych drzewach chunka; JUnit: 630 drzew poza stadiami identycznych voxel w voxel.
- **Zrąb:** pniaki ściętego okapu w rozstawie poprzedniego drzewostanu (szansa 0,62 / 0,8 / 0,95 po etapie 2), stosy gałęzi, 1–2 biogrupy, płaszcz (3 bloki od innego stadium); w buczynach i jedlinie gniazda zamiast zrębu. **Uprawa:** `tree/PlantationPlan` (pole `feature.plantation.rows`), rzędy co 3 bloki, w rzędzie co 2, 12 kierunków, gatunek na rząd, drzewka 1–3 bloki bez bloków sadzonek (ZM-7), bruzdy ze ściółki lub igliwia (M3-21, wierzch gleby bez zmian). **Młodnik:** drugi wzór kandydatów (`feature.stand.thicket`), ok. 52 drzewa na chunk, 3–8 bloków, własny `tree/YoungTreePlan` (DR3-c, odstępstwo od „`TreeShapePlan` w rozmiarze młodym”).
- **Komendy i karta:** `/polishforests find stand clearcut|plantation|thicket`, `here` pokazuje stadium (klucze `polishforests.age.*`); kolumny karty `PLANTATION_MANAGED`, `THICKET_MANAGED`, `CLEARCUT_MANAGED` (na końcu enumu `Forest`, z symulacji — DR3-h); spis w grze `slice -Psites=young`; `StandCostTest` ze stadiami w każdym zestawie i zestaw `young`.
- **Liczby JUnit:** udziały stadiów REAL / GAME 3,0 / 3,1, 3,8 / 4,0, 4,8 / 5,0% (norma ±1 p.p.); wydzielenia ze zmienioną klasą 0; uprawa 41,9 drzewka na chunk, młodnik 51,8 i zwarcie 94,1%, zrąb 9,3 pniaka na chunk, biogrupy 0,87% kolumn zrębów.
- **Przebiegi toru (etap 2):** `slice -Psites=young -Pmodes=natural,present_day` 0 problemów, bloki sadzonek 0 we wszystkich światach; uprawa 34,7–40,2 drzewka na chunk (REAL N 34,7 — DR3-l, DP-260), młodnik 47,8–51,0 i zwarcie 86,5–89,2%, zrąb 7,8–9,8 pniaka na chunk; `ui` trzy cele w obu trybach; karta boru świeżego wobec DR1: 0 nowych ✗, 0 zmienionych werdyktów. `fastTest -PtestForks=2`: tylko znane porażki sparse checkout (`PerformanceThresholdsTest`).
- **INT, partia Q3, etap 1:** `-PdeterminismStepYoung` w `build.gradle` (strefa `Y`); klucze `polishforests.age.*` w `src/main/generated`; DP-32 zamknięte, DP-31 / DP-131 z adnotacją DR3-g, DP-16 zostaje; nowe DP-255 … DP-262 (`docs/04`).
- **„Ukończony, gdy”:** do potwierdzenia w etapie 2 partii Q3 (`handoff/v11/INT/Q3/runs.md`): `determinism` bez paczki i z C2ME w trybie KF-3 + `-PdeterminismStepYoung` wobec referencji Q2 (teren 0, dekoracja „Polski” tylko w strefie `Y`, okna W1 z `w1_soils_off` 0 różnic); karta wszystkich lasów z nowymi kolumnami (✗ ≤ 245 poza kolumnami stadiów, nowe kolumny bez ✗ w N1, N2, N10 — N1 zrębu do oceny, DP-262); `habitats`, `ecotones`, `vegetation`, `present_day`, `vanilla_forests` (W1 bez stadiów); `slice -Psites=young`; `fauna -PfaunaOnly=squirrel` (wiewiórka na młodniku); bramka ABBA ≤ 1,00, miejsca `-PstandCostSet=young` (plan ≤ 1,46 ms na chunk, liście na chunk ≤ grąd) i `load` 1 sesja 2 rundy — slot quiet, tylko w nocy (inaczej `quiet-pending.md`, „bramka kosztu odłożona do nocy”).
- **INT, partia Q3, etap 2 (2026-12-10) — DR3 zamknięty, bramka kosztu otwarta (noc):** `determinism` bez paczki wobec referencji Q2: teren 0 w 77 obszarach, dekoracja „Polski” tylko w strefie `Y`, okna W1 0 różnic; z C2ME PASS; `slice -Psites=young` 0 problemów (uprawa 34,7–40,2, młodnik 47,8–51,0 i zwarcie 86,5–89,2%, zrąb 7,8–9,8 pniaka na chunk, sadzonki 0); karta po poprawce testu (powierzchnie tylko w swojej klasie wieku, `docs/00` I.33 Q3-h): ✗ 238 (≤ 245), młodnik `N1` 51,26 i `N2.a1_height` 6,5 w normie, uprawy `N1` 31,0–33,3 (nadmorski REAL 31,03 i buczyna karpacka GAME D 31,92 poza tolerancją — DR3-l, DP-260), zręby `N10.stumps` 8,05–10,09; 6 nowych ✗ poza kolumnami stadiów przy brzegu tolerancji (Q3-j, DP-271); `habitats` po poprawce testu (bez kolumn stadiów, Q3-i) PASS; `ui`, `ecotones`, `vegetation`, `present_day`, `vanilla_forests` PASS; wiewiórki 12/12, utknięte 0. Otwarte do nocy: ABBA ≤ 1,00, `-PstandCostSet=young`, `load` (`quiet-pending.md`).

**Do sprawdzenia w grze (DR3, świat „Polska”):** `/polishforests find stand clearcut` (pniaki w regularnym rozstawie, stosy gałęzi, kępa starych drzew, płaszcz młodych drzew na skraju; w buczynie lub jedlinie — `/polishforests find biome lowland_beech_forest`, potem `here` — gniazda z młodymi bukami i jodłami); `/polishforests find stand plantation` (rzędy drzewek 1–3 bloki czytelne z 8–32 bloków, ściółka lub igliwie w bruzdach; po kilku dniach gry uprawa nie rośnie; drzewko ścięte ręką i FallingTree); `/polishforests find stand thicket` (od środka ciemno i gęsto, drzewa 3–8 bloków; wiewiórka nie utyka); `/polishforests here` w każdym miejscu pokazuje stadium; w lasach naturalnych i w świecie W1 nie ma zrębów ani upraw.

## Stan po A/B nr 1 (plan 1.1, INT, przebiegi 2026-12-21 … 12-23, ocena 2026-12-23)

Dwie sesje według §5.4 na kodzie 1.1 po partii Q4 (`44f7b09`: DR2, DR3, DR4R, W1S2, H2), obie z kompletem 33 przebiegów; szczegóły, czekanie i przebiegi zakłócone w `docs/07` „Stan po A/B nr 1”, tabele `docs/wycinek/v11/ab_v11.md` (obie sesje razem) i `stages_v11_vs_v10.md`, drobne wybory `docs/00` I.41.

- **Werdykty (§5.2, progi bez zmian):** norma lasu 14 / 16 — **FAIL** REAL `lowland_beech_1` 0,691 i GAMEPLAY `oak_hornbeam_1` 0,689 (mediana wszystkich 0,735, max 0,780); strażnik z jaskiniami 16 / 16; FEATURES, LIGHT, cały chunk 20 / 20 każdy (najwyżej 7,92 / 9,73 / 24,35 ms). FPS i MSPT nie w A/B nr 1.
- **Etapy 1.1 / 1.0.0** w tych samych sesjach: mediany ilorazów 1,001 / 1,003 / 1,001 (zakres 0,92–1,06) — kroki DR2–DR4 kosztowo obojętne w 20 obszarach wycinka, jak zakładały bramki ABBA.
- **Reguła DR-R (§5.3): wchodzi** — mediana 12 par rund < 0,70 w 2 miejscach (0,693, 0,685) i < 0,71 w 4 (do tego GAMEPLAY `fresh_pine_1` 0,700, `alder_carr_1` 0,705). Trzecia sesja z §5.4 (oba miejsca pod 0,70 ją kwalifikują) nie zlecona (I.41 AB1-g). **DR-R teraz, przed rc.1**: bramka + jedna sesja `load`; norma wraca do werdyktu w A/B nr 2.
- **W1** (raport): 1,020 / 1,103 w sesji 1, 0,898 / 0,966 w sesji 2 (`w1_plains`, `w1_oak_hornbeam`), rozrzut ±0,1 bez wniosku.

## Stan po DR-R (plan 1.1, tor DR, krok DRR, scalone w partii RC1 2026-12-23; świat potwierdzony 2026-12-24, koszt zmierzony w nocy 25/26.12)

Propozycja toru `docs/research/v11/tory/dr/DRR.md` (profil, wyrocznie, przebiegi); kod gry `8969a367`, poprawka gametestu `0a3fa12a`, koniec gałęzi `f47fcba7`; drobne wybory `docs/00` I.44, zasady partii I.42 i I.43.

- **Zakres:** szerszy niż cztery metody z planu, bo profil pokazał ok. 40% kosztu poza nimi. Planer drzewa (`TreeShapePlan`) liczy na wierszach bitów zamiast tablic komórek; krótsze szukanie w `CrownTerritories`, `RootPlan`, `Ecotone.provableTrees`; kafle 4 × 4 kolumn w `ForestStandMap`; stany liści raz na odległość w `ProceduralTreeFeature.writeCounted`.
- **Świat bez zmian — dowód w torze:** stary kod zostaje w `src/test` jako wyrocznia (`*BeforeDrr`): 30 001 drzew blok w blok, 6 033 terytoria, 6 032 systemy korzeni, 1 492 992 kolumny kodów drzew, 1 382 400 kolumn mapy wydzieleń. Hasze planów i złote pliki z niezmienionymi wartościami. Zawężony `determinism` wobec referencji Q4: 0 różnic w 4 oknach REAL i 4 GAMEPLAY (N i D) oraz w 4 dalszych lasach GAMEPLAY (N); trzy kolumny `bog_woodland` w pierwszym przebiegu były skutkiem zawężenia (brak wcześniejszego okna obok), nie kodu.
- **Koszt (noc 25/26.12, cicha maszyna):** `costTest` ABBA, 4 rundy × 15 przebiegów: **0,604 [0,581–0,618] × bazy** (1,206 → 0,727 ms na chunk), każde z 8 miejsc 0,56–0,65, hasze planów równe. W grze FEATURES krótsze o **8,3%** (mediana 20 obszarów, 4 rundy ABBA; suma obszarów 0,904 [0,860–0,968]), LIGHT 0,967 ×, cały chunk 0,959 × czasu sprzed kroku. `load` z C2ME, jedna sesja (raport): mediana 16 miejsc **0,775 × M2** wobec 0,739 przed DR-R (A/B nr 1, mediany par rund, inne noce), poniżej 0,70 0 z 16 miejsc, najniżej GAMEPLAY `fresh_pine_1` 0,720. Tabele: `docs/wycinek/v11/drr_noc.md`. Wcześniejszy wskaźnik dzienny `costTest` (2 rundy przy drugiej pracy na maszynie) wynosił 0,576.

| „Ukończony, gdy” | Stan |
|---|---|
| hasz planów i złote pliki bit w bit | **spełnione**: w torze i w pełnym `test` (RC1 nr 1, 932 testy, 0 porażek) |
| `determinism` 0 różnic | **spełnione** (RC1 nr 2–4): bez paczki teren 77 z 77 i 0 różnych kolumn dekoracji, W1 z glebami 9 z 9 i 0; z C2ME w limitach J1-q, liczby identyczne z Q4 |
| `costTest` ≤ 0,90 × bazy | **spełnione**: 0,604, 4 rundy, hasze równe (noc 25/26.12) |
| zysk FEATURES ≥ 3%, jedna sesja `load` | **spełnione**: FEATURES −8,3%, 4 rundy ABBA; `load` 0,775 × M2, 16 z 16 miejsc ≥ 0,70 (raport z jednej sesji, normę ocenia A/B nr 2) |

**Werdykt partii RC1 (2026-12-24):** krok zostaje, bo świat jest ten sam. Kosztu nie oceniono: pomiaru w nocy 23/24.12 nie było (`docs/00` I.43), a wskaźnik dzienny 0,576 to nie dowód. Zysk mniejszy od progu nie cofa kroku (I.42 RC1-c). Wydanie 1.1.0 czeka na pomiar, rc.1 nie. **Po nocy 25/26.12:** oba progi spełnione, krok zamknięty. Wydanie 1.1.0 nie czeka już na pomiar.

Nowe wpisy porządkowe: DP-283, DP-284 (zawężony `determinism`), DP-285 (Javadoc) w `docs/04`.

**Do sprawdzenia w grze (DR-R):** drzewa wyglądają dokładnie jak przedtem. `/polishforests find biome lowland_beech_forest`, potem lot w trybie widza przez nowe chunki — doczytywanie nie wolniejsze niż w poprzedniej paczce, bez przycięć; to samo w `/polishforests find biome oak_hornbeam_forest` w świecie „Polska” w skali gry; korony na granicach chunków całe, bez uciętych ścian liści.
