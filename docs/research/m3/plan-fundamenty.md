# M3 „fundamenty techniczne”: projekt planu (2026-11-30)

Perspektywa planu: **najpierw uogólnić kod, testy i pomiar, potem tanio dopisywać lasy i gatunki**. Kod drzew ma być sterowany danymi gatunku i lasu. Nowy las ma kosztować wiersz profilu, palety i normy, a nie zmiany w 12–15 miejscach. Testy mają same objąć każdy las, a budżet wydajności ma być znany, zanim zacznie rosnąć. Projekt jest jednym z trzech projektów planu M3 (`docs/00` G.81); plan wykonawczy powstanie w `docs/05-m3-drzewa.md`. Kod bez zmian.

Źródła: trzy raporty M3 (`docs/research/m3/research-ekologia.md` = **RE**, `research-technika.md` = **RT**, `research-wydajnosc-gra.md` = **RW**), `docs/BRIEF.md`, `docs/01` §8, `docs/04` §0–§3, §6–§7, „Stan po FA9” (akapit „Co uogólnić w M3”), `docs/00` G.78–G.81, `docs/mapa-testow.md`, `tools/dev/test_plan.py --list`. Oznaczenia: **[Ź]** liczba ze źródła z odsyłaczem, **[S]** szacunek tego planu, **CP-M3-x** punkt kontrolny użytkownika, **DR-x** krok, **KM3-x** kryterium wspólne kroków.

---

## 0. Teza

Wycinek zrobił mechanizmy dla dowolnego lasu: planer drzew, formy, mapę wydzieleń, terytoria koron, mieszanie par lasów, palety z datagenu, zestawy drewna. **Dane są jednak zakodowane pod wycinek**: listy gatunków i lasów leżą w ok. 20 plikach Javy, a kilka miejsc ma twarde limity [Ź RT §0]. Z tej perspektywy w M3 najważniejsze są cztery rzeczy, w tej kolejności:

1. **Format zapisu, zanim zabraknie bitów.** Kod siedliska kolumny ma zajęte wszystkie 32 bity: flagi gatunków 4 z 4, `LandCover` 4 z 4, `Association` 25 z 32 [Ź RT §1.13]. Pierwszy nowy zespół z flagą zasięgu (dąb bezszypułkowy, modrzew poza Tatrami, cis) wymaga nowego formatu z migracją proto-chunków. Lepiej zrobić to raz, na początku i bez zmiany świata, niż w połowie partii lasów.
2. **Jedno źródło danych gatunku i lasu oraz test kompletności.** Tabela cech gatunku (`SpeciesTraits`) zamiast ok. 15 gałęzi `species == X`, profil lasu (`ForestProfile`) zamiast `switch` w `StandProfile`, `Ecotone`, `TreeMoss` i normach. Do tego test, który przed grą wyłapie brakujący blok, krzywą, normę albo okno testu. Koszt gatunku spada z ok. 15–20 miejsc do 8–10, lasu z 12–15 do 6–8 [Ź RT §2.3, S].
3. **Testy, które skalują się na wszystkie lasy.** Karta norm trwa 22 min przy 85 powierzchniach i przy 2–3 × więcej lasów urosłaby do 45–70 min [Ź RT §4]. `determinism` nie widzi 8 lasów i świata W1 (DP-208). W M3 potrzebne są test izolacji lasu w JUnit (wzór `TatraIsolationTest`), karta dzielona według lasów i porównywana werdyktami oraz karta z symulacji dla lasów bez powierzchni.
4. **Budżet wydajności i pomiar na początku.** Norma lasu jest „na progu” (G.78). Trzy miejsca leżą stale pod 0,70 albo na granicy, a zapas wynosi 0–0,3 ms na chunk [Ź RW §0, §1.2]. Zasada: +1 ms w FEATURES albo LIGHT ≈ −0,03 normy [S RW §1.7]. Dlatego najpierw idą bramka kosztu (`StandCostTest` z zapisem bloków), nowe miejsca pomiaru i pierwszy pomiar dwiema sesjami (G.78). Dopiero potem kroki, które dokładają drzewa.

Lasy i gatunki dochodzą potem partiami po 2–4. Każda partia przechodzi te same bramki (KM3-1 … KM3-10). Cena tego planu: ok. 8–10 dni pracy agentów bez nowych drzew w grze (DR1–DR5). Łagodzi to tor równoległy z krzewami (DR6) i fakt, że część kroków przygotowania daje graczowi coś widocznego (karta BMśw i LMśw, cele `find`).

## 1. Zakres

### 1.1 Co wchodzi

| Warstwa | Zakres M3 | Źródło potrzeby |
|---|---|---|
| Kod i dane | `SpeciesTraits`, `ForestProfile`, test kompletności; kod siedliska v2 z migracją; `ForestBlend` bez limitu 31 lasów; jawne pułapy szans (luki, gniazda, `surelyTreeless`); wpis gatunku w `tools/art` | RT §2.3, §6.2 |
| Testy | test izolacji lasu (JUnit), okna `determinism` według grup lasów i świata W1, karta norm według lasów z porównaniem werdyktów, karta z symulacji, podział obszaru `norms` w `test_plan.py` | RT §4 |
| Pomiar | `StandCostTest` z zapisem bloków i wszystkimi lasami, `stages` w lasach F1–F6, 2 miejsca W1 (raport), 1 miejsce trybu D, A/B dwiema sesjami (G.78), OP3 warunkowo | RW §1.9, §1.10, §2 |
| Gatunki | dąb bezszypułkowy, osika, modrzew poza Tatrami (priorytet 1); grusza polna, czereśnia, topola biała, klon polny, brzoza omszona (priorytet 2); cis jako jedyny nowy archetyp (opcja) | RE §3.2 |
| Lasy i zespoły | karta BMśw i LMśw; warianty: kwaśne dąbrowy, lasy borealne NE (1–2 zespoły), grąd zboczowy (paleta `SLOPE`), brzeziny jako typ wydzielenia gospodarczego | RE §2.1–§2.6 |
| Las gospodarczy | klasa wieku I (uprawy, młodniki) i zręby z pniakami w lesie gospodarczym, gęstość dobierana bramką kosztu | RE §4 |
| Drzewa poza lasem | pola trybu D (drzewa samotne, kępy śródpolne bez krzewów), wierzby głowiaste (forma `POLLARD`), torfowisko niskie, okrajek torfowiska wysokiego | RE §2.8 |
| Krzewy z liśćmi wanilii | własne liście i kształty leszczyny, kruszyny, jałowca (ostatnie liście wanilii w paletach „Polski”) | RT §3 |
| Świat W1 | pozostałe lasy moda przez typ siedliskowy z map wanilii; drzewa planera w nieleśnych biomach wanilii (decyzja M3-8) | RT §1.12, RW §5.1 |

### 1.2 Co nie wchodzi (i dokąd idzie)

| Odłożone | Dokąd | Dlaczego |
|---|---|---|
| dynamika lasu (wzrost, sukcesja, wiatrołomy) | M8 | nowy koszt w czasie gry bez progu (RW §1.8 F) |
| gatunki obce (daglezja, dąb czerwony, robinia, wejmutka) | M8 | `docs/01` §8; palety przyjmą je jednym wpisem |
| pnie 2 × 2 i drzewa pomnikowe | po M3, jako opcja O-M3-1 | nowe modele pni i kolizje fauny, scenariusz D (RW §1.8) |
| `SpeciesShape` w JSON, palety pisane ręcznie | po M3 albo nigdy | mały zysk, ryzyko determinizmu (RT §2.3 D, E) |
| krzewy podszytu (głóg, tarnina, łoza, bez, dereń), bluszcz, owoce drzew (DP-147, DP-163) | M4 | piętra lasu |
| lasy regionalne gór i wapieni (Sudety, Bieszczady, Pieniny, Jura), torfowiska górskie | M5 | wymagają krajobrazów; M3 daje tylko gatunki i formy, gdy są tanie |
| aleje przy drogach, miedze, sady, zieleń wsi, płoty upraw | M5 / M8 | potrzebują dróg, działek i wsi |
| fauna nowych drzew poza spisem i MSPT | M6 | M3 tylko sprawdza, czy wiewiórka nie utyka na nowych pniach |

### 1.3 Zasady techniczne M3 (oprócz ZW-1 … ZW-11 i Z1–Z10)

| # | Zasada | Po co |
|---|---|---|
| ZM-1 | **Dane w jednym miejscu.** Cechy gatunku w `SpeciesTraits`, las w `ForestProfile`. Żadnego nowego `species == X` ani `switch` po biomie poza tymi tabelami (pilnuje test kompletności). Tabele są niezmiennymi stałymi Javy, bez leniwego wczytywania (C2ME, wątki) | koszt dopisania, bezpieczeństwo wątków (RT §6.1) |
| ZM-2 | **Kolejność bez zmian.** Nowe stałe enumów, lasy w `ForestBlend.FORESTS` i zespoły tylko na końcu; sole tylko nowe; `landscape/m1` zamrożone; PW-11 (migawka rejestru przegenerowana świadomie, z liczbą dopisanych linii) | zapisy i determinizm |
| ZM-3 | **Pułapy szans jawne.** Luki, gniazda i `surelyTreeless` liczą maksimum z jawnego pułapu, nie z listy profili. Profil powyżej pułapu nie przejdzie testu. Podniesienie pułapu to świadoma zmiana świata z nową referencją `determinism` | nowy las nie zmienia drzewostanu starych lasów (RT §1.3, §1.4) |
| ZM-4 | **Każdy nowy las i zespół z testem izolacji.** Poza lasem i pasem przejścia plan drzewostanu jest identyczny z wyłączonym i włączonym lasem | zastępuje kolejne okna w grze (RT §4) |
| ZM-5 | **Bramka kosztu w każdym kroku, który zmienia drzewostan** (§5.2) | brak zapasu normy (RW §1.10) |
| ZM-6 | **Teren bez zmian.** Złote pliki bit w bit przez całe M3 | M3 to drzewa, nie M5 |
| ZM-7 | **Bez recenzji wizualnej** (G.36). Dowody liczbowe, a na końcu kroku lista „Do sprawdzenia w grze” (3–6 punktów, miejsca przez `/polishforests find`) i paczka `.mrpack` | decyzja użytkownika |
| ZM-8 | **Mapa testów i strażnik gry** bez zmian: w trakcie kroku `test_plan.py <przed>`, na końcu jeden przebieg `--end`; przed każdym długim przebiegiem zapytanie o grę użytkownika, czekanie w raporcie | G.37, pamięć „tests-lag-user-game” |

## 2. Decyzje dla użytkownika

Najważniejsze oznaczone „do CP-M3-0” (8). Pozostałe przechodzą domyślnie z rekomendacją, „domyślne, do potwierdzenia” (zasada CP-A).

| # | Pytanie | Warianty i koszt [S] | Rekomendacja |
|---|---|---|---|
| **M3-1** (do CP-M3-0) | Zakres M3 | (a) wąski: fundamenty, 3 gatunki, karta BMśw i LMśw, pola trybu D; 9–10 kroków, 12–16 dni kalendarzowych; (b) **średni**: jak w §1.1 bez opcji; 14 kroków, 18–28 dni; (c) szeroki: (b), pnie 2 × 2, pomniki, cis i świetlista dąbrowa, lasy krajobrazów M5; 20+ kroków, 30–45 dni | **(b)**. Opcje O-M3-1 (pnie 2 × 2 i pomniki) i O-M3-2 (cis, świetlista dąbrowa z brekinią, wierzba iwa) dopiero po CP-M3-2, odcinane jako pierwsze |
| **M3-2** (do CP-M3-0) | Kolejność: fundamenty przed treścią | (a) **DR1–DR5 przed pierwszym nowym drzewem w grze**, krzewy (DR6) w torze równoległym; ok. 8–10 dni bez nowych drzew; (b) przeplatanie: partia gatunków po każdym kroku przygotowania; szybciej coś widać, ale każda partia płaci stary koszt (12–15 miejsc) i może trafić na pełny kod siedliska w połowie pracy | **(a)**. Zysk zwraca się od drugiej partii lasów; format zapisu i bramka kosztu muszą być przed pierwszą zmianą świata |
| **M3-3** (do CP-M3-0) | Kod siedliska po 32 bitach | (a) **`long` z wersją kodeka `ChunkHabitats` i odczytem v1**, pola z zapasem (zespół 7 b, flagi 12 b, pokrycie 3 b; razem ok. 47 z 64 b); 1,5–2 dni; (b) druga tablica `int` obok starej (bez migracji starej, za to dwa źródła prawdy); 1–1,5 dnia; (c) bez nowego formatu: zasięgi z O i P na chunk, zespoły tylko w 7 wolnych miejscach; 0 dni teraz, blokada przy 8. zespole | **(a)**. Jedna migracja na całe M3–M5. Stare światy wczytują się bez zmian (test proto-chunka zapisanego buildem PD1) |
| **M3-4** (do CP-M3-0) | Dług wydajności na starcie (3 miejsca na progu) | (a) **OP3 warunkowo**: po A/B nr 1 (DR5), jeśli mediana z dwóch sesji jest pod 0,70 w ≥ 1 miejscu albo zapas < 0,01 w ≥ 3 miejscach; optymalizacja kształtu drzewa bez zmiany świata, 1,5–2 dni i 4 h maszyny, szac. +0,005–0,015 normy [Ź RW §1.10]; (b) przyjąć „na progu” i pilnować tylko bramki „bez pogorszenia”; (c) optymalizacja zmieniająca świat (rzadsze runo) | **(a)**. Uprawy i młodniki (DR8) to scenariusz C (−0,005 … −0,02 normy [S RW §1.8]), więc bez zapasu nie przejdą bramki |
| **M3-5** (do CP-M3-0) | Budżet kosztu na krok | (a) **bramka `StandCostTest` przed/po w tej samej sesji (ABBA): lasy pomiaru ≤ +2%, nowy las ≤ najdroższego lasu dziś (REAL grąd 1,46 ms planu na chunk [Ź RW §1.10]), liście na chunk ≤ grąd**; ok. 0,5 h maszyny na krok; (b) tylko pełne A/B przy punktach kontrolnych; (c) budżet w ms na chunk ze `stages` (drożej, 1–2 h na krok) | **(a)**, z uprzężą poszerzoną o zapis bloków (DR4). Przekroczenie: optymalizacja w tym samym kroku albo mniejsza gęstość, nie odstępstwo |
| **M3-6** (do CP-M3-0) | Klasa wieku I i zręby | (a) **w M3, tylko las gospodarczy**: zręby 3%, uprawy 4%, młodniki 5% wydzieleń [Ź RE §4.1]; drzewka upraw jako tani obiekt (bez korzeni i martwego drewna, osobny mały planer), gęstość z bramki kosztu (start 32–48 na chunk zamiast 64–128); 2,5–3,5 dnia; (b) same zręby z pniakami, bez upraw; 1,5 dnia; (c) poza M3 (M8) | **(a)**. To ok. 85% lasu świata i najczęściej widziana luka [Ź RE §0.2]. Gęstość upraw ustala bramka, a nie norma z karty |
| **M3-7** (do CP-M3-0) | Pełny zestaw drewna nowych gatunków (rejestr) | (a) **według RE §3.4**: drewno wanilii, gdy ma odpowiednik (dąb bezszyp., brzoza omszona, topola biała, osika, czereśnia → wiśnia); drewno rodzaju dla klonu polnego (klon); LITE dla gruszy (i cisa, jeśli wejdzie); 15 pełnych drewien bez zmian (G.62-c); (b) każdy nowy gatunek z pełnym zestawem (ok. +860 stanów na gatunek [Ź RT §2.1]) | **(a)**. Rejestr rośnie o ok. 3 000 stanów zamiast ok. 6 000 [S]; FULL później jednym wierszem `WoodSet` |
| **M3-8** (do CP-M3-0) | Świat W1: drzewa planera w nieleśnych biomach wanilii (zmiana W1-a) | (a) **tak, na równinach, łąkach i wzgórzach** (wzór F7, forma `SOLITARY`, 0,1–0,5 drzewa na chunk) oraz pozostałe lasy moda przez typ siedliskowy; 1,5–2 dni; (b) tylko pozostałe lasy moda; (c) bez zmian w W1 | **(a)**. Usuwa zgrzyt stylu na granicy lasów moda [Ź RW §5.1]; koszt mały (scenariusz E) |
| M3-9 | Suwak D9 (85% lasu gospodarczego) w trybie N | (a) **bez zmian w M3**; (b) nowe światy N w 100% naturalne | **(a)**. Wszystkie miejsca normy są w trybie N, więc (b) zmieniłoby las i koszt we wszystkich 16 miejscach naraz. Wrócić do sprawy przy M8 |
| M3-10 | Baza pomiaru dla W1 i lasów bez odpowiednika w M2 | (a) **W1 wobec świata Default bez moda (ta sama paczka i ziarno), w M3 tylko raport z granicą ≥ 0,70 ×**; nowe lasy tylko w `StandCostTest`, `load` dla lasu > 1% lądu albo najdroższego w bramce; (b) progi od razu | **(a)** [Ź RW §1.9] |
| M3-11 | Pomiar dwiema sesjami (G.78) | (a) **werdykt z mediany ilorazów 12 par z obu sesji, trzecia sesja tylko dla miejsc 0,68–0,72, gdy mediany sesji różnią się o > 0,03**; bez powtórek „do skutku” | **(a)** [Ź RW §2.1] |
| M3-12 | Karta norm lasów bez powierzchni | (a) **karta z symulacji (`StandCensusSimulationTest`) z jawnym dopiskiem „z symulacji”**, powierzchnie w grze tylko dla lasów > 1% lądu; (b) powierzchnie dla każdego lasu | **(a)**; kryterium kroku zamiast odstępstwa (F3-s, F4-q, F5-q) |
| M3-13 | Brzoza omszona | (a) **osobna stała `DOWNY_BIRCH`** z korą i liśćmi, drewno brzozy wanilii; (b) forma brzozy jak dziś (F-b) | **(a)** [Ź RE §6.8] |
| M3-14 | Martwy kod zastępstw M2 (`Species.substitutePath`, `TreeStandFeature.TWINS`, ficzery `ModTrees.M2_SHRUBS`) | (a) **usunąć kod Javy, ficzery JSON zostawić do M9** (stare datapacki); (b) usunąć wszystko | **(a)** |
| M3-15 | Worktree `pl-m2-baseline` | zostaje do końca M3; pytanie o usunięcie po A/B nr 3, jeśli M4 nie ma mierzyć normy wobec M2 | zostaje [Ź G.78, RW §2.4] |

## 3. Kroki

**Tempo.** Wycinek: 61 kroków w 46 dni kalendarzowych, ok. 56 rund poprawek [Ź RW §4.1]. Po G.36 (bez recenzji wizualnych) seria 7–8 kroków zajmowała 4–5 dni kalendarzowych bez przerw [Ź RW §4.2]. Szacunki niżej to **dni pracy agentów z recenzjami**, jak w `docs/04` §3. Kalendarz wydłużają pomiary nocne, czekanie na grę użytkownika (0–1,5 h na sesję) i na decyzje (1–4 dni na punkt kontrolny).

| Id | Krok | Zmienia świat | Dni [S] | Ryzyko (B1) |
|---|---|---|---|---|
| DR1 | `SpeciesTraits`, `ForestProfile`, test kompletności | nie | 2–3 | **wysokie** (generator, refaktor) |
| DR2 | kod siedliska v2 z migracją | nie | 1,5–2 | **wysokie** (zapis) |
| DR3 | `ForestBlend` bez limitu, pułapy szans, test izolacji, okno W1 | nie | 1,5–2 | **wysokie** (generator, determinizm) |
| DR4 | testy skalowalne: karta według lasów, werdykty, symulacja, karta BMśw i LMśw; uprząż kosztu z zapisem bloków | nie | 1,5–2 | średnie |
| DR5 | miejsca pomiaru, próbnik, **A/B nr 1** (dwie sesje) | nie | 1 + 2 sesje | **wysokie** (budżety) |
| DR6 | tor B: wpis gatunku w `tools/art`, własne liście i kształty trzech krzewów | tak (krzewy) | 1–1,5 | **wysokie** (rejestr, klient) |
| DR6a | OP3, tylko gdy M3-4 (a) się włączy | nie | 1,5–2 + 4 h | **wysokie** |
| **CP-M3-1** | fundamenty, budżet, krzewy | | | |
| DR7 | partia gatunków 1: dąb bezszypułkowy, osika, modrzew poza Tatrami; palety BMśw i LMśw według ZHL | tak | 2–2,5 | **wysokie** |
| DR8 | las gospodarczy: klasa wieku I i zręby; **A/B nr 2** warunkowo | tak (wszystkie lasy) | 2,5–3,5 | **wysokie** |
| DR9 | partia zespołów: kwaśne dąbrowy, borealne NE, grąd zboczowy, brzeziny | tak | 1,5–2 | **wysokie** (klasyfikator) |
| DR10 | drzewa poza lasem: pola trybu D, wierzby głowiaste, torfowiska; grusza i czereśnia | tak | 1,5–2 | **wysokie** (nowe gatunki) |
| **CP-M3-2** | nowe lasy, las gospodarczy, krajobraz D | | | |
| DR11 | W1: pozostałe lasy moda, drzewa w nieleśnych biomach wanilii | tak (W1) | 1,5–2 | **wysokie** (mixiny, W1) |
| DR12 | partia gatunków 2: topola biała, klon polny, brzoza omszona; łęgi i grądy dokładniejsze | tak | 1,5–2 | **wysokie** |
| DR13 | zamknięcie: przebieg `--end`, karta całości, **A/B nr 3** (dwie sesje, FPS, MSPT), lista zbiorcza | nie | 1 + 2 sesje | średnie |
| **CP-M3-3** | zamknięcie M3 | | | |
| **Razem** | | | **19,5–26,5** (+ DR6a 1,5–2) | |
| O-M3-1 (opcja) | pnie 2 × 2 i drzewa pomnikowe (rzadkie, cel `find`) | tak | 3–4 | **wysokie** |
| O-M3-2 (opcja) | cis (nowy archetyp), świetlista dąbrowa z brekinią, wierzba iwa | tak | 2–2,5 | **wysokie** |

### DR1. Tabele cech gatunku i profilu lasu, test kompletności (2–3 dni)

- **Cel:** jedno źródło danych gatunku i lasu, bez zmiany świata.
- **Zakres:** `SpeciesTraits` (iglasty, zimozielony, archetyp, odrośla, niskie widlenie, podokap, marcescencja, złomy, talerz wykrotu, przejście kory, owoce, rodzaj drewna, nazwy en i pl) zamiast `species == X` w `SpeciesShape`, `ProceduralTreeFeature`, `DeadwoodPlan`, `TreeStandFeature`, `StandCrownCoverTest` (DP-10). `ForestProfile` na `HabitatBiome`: `StandProfile`, indeks w `ForestBlend`, rodzaj przejścia (`Ecotone.DENSE`), mchy przy pniach (`TreeMoss`), klucz norm, martwe drewno na chunk, wagi fauny przeniesione bez zmiany wartości, okno `determinism` albo powód jego braku. `CompletenessTest`: każdy gatunek z kształtem ma pień, okorowany, nabieg, liście, krzywą, sadzonkę, ficzer, przepis tekstur, tłumaczenia, łup i tagi; każdy las ma profil, normy (albo „z symulacji”) i okno albo powód. Poprawka DP-199. Usunięcie martwego kodu zastępstw (M3-14).
- **Pliki:** `worldgen/tree/` (`SpeciesShape`, `StandProfile`, `DeadwoodPlan`), `worldgen/feature/` (`ProceduralTreeFeature`, `TreeStandFeature`, `TreeMoss`, `plan/Ecotone`), `worldgen/habitat/Species`, `block/WoodSet`, encje fauny (tylko odczyt wag), nowe `worldgen/tree/SpeciesTraits`, `worldgen/feature/ForestProfile`.
- **Testy:** `test_plan.py <przed>`: obszary `unit`, `generation`, `norms`, `fauna` → `fastTest` (`--reuse`), `TreeShapePlanTest` (hasz planów OP2), `StandCensusSimulationTest`, `CompletenessTest`; gametest `determinism` (bez paczki) raz po refaktorze; na końcu `--end`.
- **Pomiar:** nie.
- **Ukończony, gdy:** hasz planów identyczny, `determinism` 0 różnic wobec referencji PD1, złote pliki bit w bit, spis `fauna` niepotrzebny (wagi porównane testem równości tabel); w kodzie 0 `species ==` poza `SpeciesTraits` (grep w teście); `CompletenessTest` zielony.
- **Do sprawdzenia w grze:** stary świat z paczki PD1 wczytuje się, nowe chunki obok starych bez szwu drzewostanu (`find biome oak_hornbeam_forest`); ścinka FallingTree działa jak dotąd.
- **Ryzyko:** cicha zmiana świata przy przenoszeniu cech. Chronią przed nią hasz planów i `determinism`.

### DR2. Kod siedliska v2 z migracją (1,5–2 dni)

- **Cel:** miejsce na zespoły i flagi zasięgów na całe M3–M5 (M3-3).
- **Zakres:** `Habitat` jako `long` (biom 7 b, strefa 6, typ siedliskowy 6, zespół 7, pokrycie 3, flagi gatunków 12, gleba 6); wersja kodeka `ChunkHabitats` z odczytem v1; flagi zasięgu dębu bezszypułkowego, modrzewia wyżynnego, cisa i osiki z `SpeciesRanges` (jeszcze nieużywane w paletach). Fixture proto-chunka zapisanego między TERRAIN a FEATURES buildem PD1, wygenerowany na początku kroku, przed zmianą.
- **Pliki:** `worldgen/habitat/` (`Habitat`, `HabitatClassifier`, `SpeciesRanges`), `worldgen/chunk/ChunkHabitats`, czytelnicy kodu (palety, `here`, F3, W1 `VanillaForests`).
- **Testy:** `fastTest`, `GoldenTerrainTest`, `GoldenTatraTest`, nowy `HabitatCodecTest` (v1 → v2 bijekcja na kracie obu skal i Tatr; proto-chunk v1 dokończony nowym buildem daje te same bloki), gametesty `determinism`, `tatra` (obszar `terrain`/`tatra` z mapy), `vanilla_forests`.
- **Pomiar:** nie (pamięć kodu ×2 na kolumnę: 256 × 8 B na chunk, pomijalne [S]).
- **Ukończony, gdy:** zdekodowane pola identyczne na całej kracie, `determinism` 0 różnic, złote pliki bit w bit, fixture v1 przechodzi.
- **Do sprawdzenia w grze:** świat z 0.3.0-dev zapisany w połowie generacji (wyjście z gry w trakcie lotu) wczytuje się; `/polishforests here` pokazuje te same siedlisko, zespół i glebę co przed krokiem.
- **Ryzyko:** proto-chunki w stanie pośrednim w starych zapisach. Ogranicza je fixture i odczyt v1 bez terminu wygaśnięcia.

### DR3. `ForestBlend` bez limitu, pułapy szans, test izolacji, okno W1 (1,5–2 dni)

- **Cel:** dopisanie lasu nie zmienia innych lasów, a każdy las ma test.
- **Zakres:** maska par jako `long` (64 lasy) z testem kosztu węzłów pola (`float[SHARES]` na węzeł rośnie liniowo, więc pamięć węzłów mierzona w teście); jawne pułapy `GAP_CHANCE_CEILING`, `NEST_CHANCE_CEILING`, pułap reguł w `TreeStandPlan.surelyTreeless` równe dzisiejszym maksimom (ZM-3); pierwszy profil z innymi klasami wieku (`standsVary`) zablokowany testem do DR8. `ForestIsolationTest` (JUnit): dla każdego lasu z `ForestProfile` plan drzewostanu na kracie z lasem wyłączonym i włączonym jest identyczny poza lasem i pasem przejścia. Okno świata W1 w `determinism` (DP-208) i okna dla grup lasów bez okna (bory F4, jedlina z buczyną karpacką, olszyna z łęgami) — jedno okno na grupę. Sprawdzenie DP-160.
- **Pliki:** `worldgen/feature/plan/` (`ForestBlend`, `TreeStandPlan`, `Ecotone`), `worldgen/tree/ForestStandMap`, `src/gametest/.../DeterminismClientGameTest`, `TerrainBlocks.AREA_NAMES`.
- **Testy:** `fastTest`, `ForestIsolationTest`, `SplitMemoTest`, `CrownTerritoryCostTest`, gametest `determinism` bez paczki i z C2ME (nowa referencja tylko dla nowych okien), `vanilla_forests`.
- **Pomiar:** jeden szybki przebieg `costTest` (zmiana maski może zmienić koszt pola).
- **Ukończony, gdy:** hasz planów identyczny, stare okna `determinism` 0 różnic, nowe okna z referencją, `ForestIsolationTest` zielony dla 18 lasów i limbowej, `costTest` ≤ 1,01 × przed krokiem.
- **Do sprawdzenia w grze:** las mieszany na styku z borem i grądem jak przed krokiem (`find biome mixed_forest`); świat „Default + Polish Forests” bez zmian.
- **Ryzyko:** test izolacji za słaby przy pasie przejścia. Szerokość pasa bierzemy z `ForestBlend` (45–50 m·k [Ź BRIEF Z1]), a nie dobieramy pod wynik.

### DR4. Testy, które skalują się na wszystkie lasy (1,5–2 dni)

- **Cel:** karta norm i bramka kosztu jako stały test każdego lasu, bez rosnącego czasu.
- **Zakres:** `slice -PnormsForests=<lasy>` i podpowiedź `test_plan.py --forest`; `table.py --compare` na werdyktach (DP-118, DP-207), lista lasów z `ForestProfile` zamiast `FORESTS` w Pythonie; karta z symulacji dla lasów bez powierzchni (M3-12; DP-137, DP-152); **kolumny `ForestNorms` BMśw i LMśw** (naturalny i gospodarczy, liczby z RE §2.1) i powierzchnie `-PfindSlicePlots`; `StandCostTest` z zapisem bloków do bufora w pamięci, wszystkimi lasami i miejscem na nowe; liczniki pustych planów (DP-11); poprawka komentarza „about 2 min” przy karcie.
- **Pliki:** `worldgen/norms/`, `tools/norms/table.py`, `tools/dev/test_plan.py`, `src/test/.../plan/StandCostTest`, `StandCensusSimulationTest`, `src/test/resources/slice_plots.txt`, gametest `slice`.
- **Testy:** `fastTest`, `ForestNormsTest`, `SlicePlotsTest`, `StandCostTest` (bazowy przebieg na kodzie PD1 = baza bramek M3), karta `slice -Psites=none` raz w całości.
- **Pomiar:** `costTest` jako baza (0,5 h), bez A/B.
- **Ukończony, gdy:** karta całości daje te same werdykty co karta PD1 (218 ✗ [Ź BRIEF PD1]) plus kolumny BMśw i LMśw z wynikiem; przebieg dla jednego lasu ≤ 5 min [S]; lasy bez powierzchni mają kartę z symulacji; `costTest` raportuje zapis bloków osobno.
- **Do sprawdzenia w grze:** nic nowego w świecie; w raporcie kroku karta BMśw i LMśw (gdzie las odbiega od normy).
- **Ryzyko:** karta BMśw i LMśw ujawni wiele ✗. Odpowiedź to partia DR7 (palety według ZHL), nie zmiana normy.

### DR5. Miejsca pomiaru i A/B nr 1 (1 dzień + 2 sesje)

- **Cel:** znany budżet M3 przed pierwszą zmianą lasów (G.78).
- **Zakres:** `stages` w 6 miejscach `load` lasów F1–F6; 2 miejsca W1 (`forest` → grąd, `dark_forest` → buczyna) wobec świata Default bez moda (M3-10, raport); 1 miejsce `load` w mozaice pól i lasu trybu D; `ab_tables.py` dla dwóch sesji (M3-11); próbnik bez fałszywych alarmów na własnym kliencie (DP-211) i bez `STALL` przy rozłączeniu (DP-212); warunek ciszy z emulatorem Androida i obciążeniem GPU [Ź RW §2.3]; rozliczenie DP-39, DP-134, DP-145, DP-209.
- **Pliki:** `src/gametest/.../ForestPerformance`, `PerformanceClientGameTest`, `PerformanceThresholds` (progi bez zmian), `tools/dev/ab_tables.py`, sterownik sesji.
- **Testy:** `PerformanceThresholdsTest`, `fastTest`.
- **Pomiar:** **A/B nr 1**: dwie sesje (`load` 6 rund ABBA, jaskinie 4, `stages` 4; ok. 4,5–5 h na sesję [Ź RW §2.1]), kod PD1 + DR1–DR4 (świat bez zmian).
- **Ukończony, gdy:** tabela z werdyktem z 12 par, medianami sesji, etapami lasów F1–F6 i raportem W1 oraz trybu D; decyzja M3-4 (a) rozstrzygnięta regułą (OP3 tak/nie).
- **Do sprawdzenia w grze:** nic nowego; użytkownik dostaje prośbę o zamknięcie programów na dwie noce.
- **Ryzyko:** gra użytkownika i druga praca. Sesje idą tylko na spokojnej maszynie, a czekanie zapisujemy w raporcie.

### DR6. Wpis gatunku w `tools/art` i własne liście krzewów (tor B, 1–1,5 dnia; równolegle z DR2–DR4)

- **Cel:** ostatnie liście wanilii w paletach „Polski” zastąpione; tańsze tekstury następnych gatunków.
- **Zakres:** słownik gatunku w `tools/art` (kora, czoła, okorowany, sadzonka, kafel gałązek z jednego wpisu; wynik bit w bit); `TreeFoliage` dla leszczyny, kruszyny, jałowca (na końcu enumu), własne kształty krzewów zamiast wanilijnych rozmieszczaczy liści, zima przez model gałązek zamiast `VANILLA_TWIGS` w świecie „Polska”.
- **Pliki:** `tools/art/`, `block/TreeFoliage`, `ModBlocks`, `client/.../ClientSeasonModels`, datagen `ModTrees`, `feature/shrub/*`.
- **Testy:** `checkArt`, `checkDatagen`, `RegistrySnapshotTest` (świadomie, ok. +345 stanów [S RT §6.1]), `CompletenessTest`, gametest `slice` (tylko tablica krzewów), `determinism` z krokiem: zmiana tylko w kolumnach krzewów.
- **Pomiar:** `costTest` (bramka M3-5).
- **Ukończony, gdy:** `PlannerPalettesTest` rozszerzony: 0 liści wanilii w paletach „Polski”; `determinism` poza kolumnami krzewów 0 różnic; bramka ≤ +2%.
- **Do sprawdzenia w grze:** leszczyna w grądzie latem i zimą (`find biome oak_hornbeam_forest`), jałowiec w borze świeżym, kruszyna w olsie.
- **Ryzyko:** kształt krzewu bez wanilijnego rozmieszczacza wymaga małego planera. Wzór to kosodrzewina i jarząb podszytu.

### DR6a. OP3: optymalizacja kształtu drzewa bez zmiany świata (warunkowo, 1,5–2 dni + 4 h)

- **Cel i zakres:** `TreeShapePlan.columns`, `countLeaves`, `distances`, `hollowAt` (ok. 73% kosztu planu [Ź RW §1.7]); DP-16 (`float[]` w `twin`), DP-32 (druga `ForestStandMap`, 3 MB). Bez zmiany świata.
- **Testy, pomiar:** hasz planów, `determinism`, złote pliki; bramka `costTest`, potem jedna sesja `load` (norma i tak w dwóch sesjach w DR13).
- **Ukończony, gdy:** `costTest` ≤ 0,90 × bazy DR4 i zysk FEATURES w tej samej sesji ≥ 3%.
- **Do sprawdzenia w grze:** nic nowego (płynność generacji przy locie).

### DR7. Partia gatunków 1 i bory mieszane według ZHL (2–2,5 dnia)

- **Cel:** gatunki, bez których składy najczęstszych siedlisk są niepełne: BMśw i LMśw to ok. 37% lasów Polski i ok. 22% kolumn świata N [Ź RE §5].
- **Zakres:** kształt dla `SESSILE_OAK` (archetyp BROAD, bez nowego kodu planera), nowa stała `ASPEN` (odrośla korzeniowe jako cecha `SpeciesTraits`, rozszerzenie odrośli olszy z F2), modrzew poza Tatrami (zasięg wyżynny i domieszka nasadzeń w trybie D; flaga z DR2); palety BMśw, LMśw i grądu Galio-C. według ZHL [Ź RE §2.1, §2.5]; drewno według M3-7; sadzonki S1, ścinka G1, krzywe jesieni (osika czerwonopomarańczowa, modrzew złoty).
- **Pliki:** wiersze w `Species`, `SpeciesTraits`, `SpeciesShape`, enumach bloków, `FoliageCurve`, wpisy `tools/art`, palety `ModVegetation`.
- **Testy:** `CompletenessTest`, `RegistrySnapshotTest`, `checkArt`, `checkDatagen`, `ForestIsolationTest`, `TreeShapePlanTest`, `PlanksTextureTest`, karta `-PnormsForests` BMśw, LMśw, grąd; gametesty `slice -Psites=planks`, `determinism` z krokiem.
- **Pomiar:** bramka `costTest` (grąd jest miejscem pomiaru: ≤ +2%).
- **Ukończony, gdy:** karta BMśw i LMśw: liczba ✗ niższa niż w DR4, N3 w normie albo tolerancji; 0 kłód wanilii; poza BMśw, LMśw i grądem 0 różnic bloków; nowe gatunki ścinane w całości (FallingTree, Tree Harvester).
- **Do sprawdzenia w grze:** dąb bezszypułkowy obok szypułkowego w borze mieszanym (`find biome mixed_pine_forest`); osika jesienią; modrzew w lesie mieszanym trybu D; sadzonki trzech gatunków.
- **Ryzyko:** wiewiórka na pniach osiki. Spis `fauna -PfaunaOnly=squirrel` tylko na tablicy prób.

### DR8. Las gospodarczy: klasa wieku I i zręby (2,5–3,5 dnia)

- **Cel:** uprawy, młodniki i zręby w lesie gospodarczym wszystkich lasów (M3-6).
- **Zakres:** nowe stałe `AgeClass` na końcu (uprawa, młodnik, zrąb), udziały klas według RE §4.1 przez `ForestProfile`; ścieżka `standsVary` włączona świadomie (nowa referencja `determinism`, pułap z DR3 podniesiony jawnie); drzewka upraw z małego planera (rzędy co 2 bloki, 1–3 bloki wysokości, bez korzeni i martwego drewna); młodniki 3–8 bloków; zręby z pniakami w rozstawie poprzedniego drzewostanu i biogrupami starodrzewu, nie przy wodzie; DP-31 (martwe drewno w kolumnach sąsiadów), DP-131 (N10 buczyny gospodarczej) przy okazji pniaków.
- **Pliki:** `worldgen/tree/` (`AgeClass`, `ForestStandMap`, nowy `PlantationPlan`), `TreeStandFeature`, `DeadwoodPlan`, `ForestProfile`, karta (nowe wiersze N1 dla klasy I).
- **Testy:** `StandMapTest`, `ForestIsolationTest` (tym razem jako dowód, że zmiana obejmuje tylko wydzielenia gospodarcze), `StandCensusSimulationTest`, karta całości (zmienia wszystkie lasy), `determinism` z nową referencją, `present_day`, `vanilla_forests`.
- **Pomiar:** bramka `costTest`; **A/B nr 2**, gdy bramka w lasach pomiaru > +2% (pełne, dwie sesje), inaczej jedna sesja kontrolna `load` (2 rundy, raport).
- **Ukończony, gdy:** udziały klas w spisie wydzieleń ±20% od RE §4.1; uprawy widoczne w obu skalach (zrąb ≥ 15 bloków szerokości w GAMEPLAY [Ź RE §4.3]); bramka spełniona albo gęstość upraw obniżona do budżetu; lasy naturalne bez klas I i zrębów (0 w spisie).
- **Do sprawdzenia w grze:** uprawa sosny w rzędach i zrąb z pniakami (`find` dla nowych celów `plantation`, `clearcut`); młodnik buka pod osłoną; przejście uprawa → drągowina bez prostej linii (Z10).
- **Ryzyko:** największe w M3 dla normy (scenariusz C). Zabezpieczenia: OP3 (DR6a), tani planer drzewek i gęstość dobierana bramką.

### DR9. Partia zespołów: dąbrowy, lasy borealne NE, grąd zboczowy, brzeziny (1,5–2 dnia)

- **Cel:** różnorodność wewnątrz biomów bez nowych biomów (nowy biom zmienia klasyfikator i udziały M2, F-d).
- **Zakres:** `Association` na końcu: `ACIDOPHILOUS_OAK` (kwaśne dąbrowy w `mixed_forest` w zasięgu Dbb), `QUERCO_PICEETUM` i `SPHAGNO_PICEETUM` (NE, flaga świerka, O < 0,3), Vaccinio-Piceetum jako wariant palety BMśw; paleta `SLOPE` grądu (Lp, Kl, Db, Wz); brzeziny jako typ wydzielenia gospodarczego (8–10% wydzieleń Bśw, BMśw, LMśw, Bw, BMw [Ź RE §2.6]); cele `find` dla zespołów.
- **Pliki:** `worldgen/habitat/` (`Association`, `HabitatClassifier`), `ForestProfile`, `ModVegetation`, `ForestNorms` (zespoły jako `Site`), `command/HabitatTargets`.
- **Testy:** `CompletenessTest`, `ForestIsolationTest`, karta z symulacji dla nowych zespołów (powierzchnie tylko dla dąbrów, jeśli > 1% lądu), `determinism` z krokiem, `habitats` (KF-1 dla zespołów).
- **Pomiar:** bramka `costTest` (zespoły w grądzie i borze mieszanym).
- **Ukończony, gdy:** każdy zespół ma profil, normy (z symulacji albo z powierzchni) i cel `find`; poza zespołami kroku 0 różnic bloków; udziały zespołów w spisie w paśmie RE (15–25% lasu mieszanego w zasięgu Dbb itd.).
- **Do sprawdzenia w grze:** nowe cele `find acidophilous_oak`, `querco_piceetum`, `ravine_slope`; brzezina gospodarcza w borze wilgotnym.
- **Ryzyko:** kod siedliska (rozwiązany w DR2); udziały zespołów zmieniają nowe chunki starych światów (zasada TT5-k: przyjąć i opisać).

### DR10. Drzewa poza lasem: krajobraz rolniczy trybu D i torfowiska (1,5–2 dnia)

- **Cel:** 34–36% kolumn trybu D (pola) bez drzewa [Ź RE §0.5].
- **Zakres:** reguły `trees_per_chunk` dla `arable_land` (0,02–0,05 drzewa samotnego na chunk), kępy śródpolne (1 na 50–100 chunków, same drzewa), forma `POLLARD` wierzby białej przy rowach i na łąkach wilgotnych, torfowisko niskie (0,15–0,3 drzewa, forma niska), brzoza omszona na okrajku torfowiska wysokiego (rampa od kopuły); nowe stałe `WILD_PEAR` (LITE) i `WILD_CHERRY` (drewno wiśni wanilii) [Ź RE §2.8, §3.2]. Bez alei i sadów (M5/M8).
- **Pliki:** `ModVegetation`, `TreeForm`, `SpeciesTraits`, enumy bloków, `tools/art`.
- **Testy:** `CompletenessTest`, `RegistrySnapshotTest`, `checkArt`, `ForestIsolationTest` (lasy bez zmian), `present_day` (tryb D), `determinism` (tryb D, z krokiem).
- **Pomiar:** bramka `costTest` i raport miejsca trybu D z DR5 (jedna sesja kontrolna, 1 h).
- **Ukończony, gdy:** spis pól: drzewa w paśmie [S]; lasy w trybie N 0 różnic; grusza i czereśnia z sadzonkami i ścinką.
- **Do sprawdzenia w grze:** w świecie D grusza na polu (nowy cel `find solitary_tree`), wierzby głowiaste przy rowie, kępa śródpolna.
- **Ryzyko:** liczby gęstości zadrzewień są szacunkiem [S RE §6.5]. Dlatego są w jednym miejscu palety i łatwo je przestroić po CP-M3-2.

### DR11. Świat W1: pozostałe lasy moda i drzewa poza lasem (1,5–2 dni)

- **Cel:** 11 z 18 lasów moda nieobecnych w W1 [Ź RT §1.12]; drzewa planera w nieleśnych biomach wanilii (M3-8).
- **Zakres:** typ siedliskowy i zespół z map wysokości i wilgotności wanilii zamiast kodu kanonicznego (bory F4 na suchych i bagiennych kolumnach, łęgi przy rzekach, jedlina i olszyna w górach); `grove` → świerczyna (decyzja przy kroku); reguły F7 w równinach, łąkach i wzgórzach wanilii; DP-120 (biom powierzchni próbkowany na Y 256), DP-125 (kryterium pni w `vanilla_forests`).
- **Pliki:** `worldgen/vanilla/VanillaForests`, `mixin/ChunkGeneratorVanillaForestsMixin`, `ModVegetation`.
- **Testy:** `fastTest`, `vanilla_forests` (KF-1 dla nowych lasów W1), `determinism` z oknem W1 (DR3), „Polska” 0 różnic.
- **Pomiar:** raport 2 miejsc W1 (jedna sesja kontrolna).
- **Ukończony, gdy:** każdy las moda występuje w W1 (spis), 0 kłód wanilii w lasach moda, drzewa wanilii tylko w biomach `KEPT`; „Polska” bez zmian.
- **Do sprawdzenia w grze:** w „Default + Polish Forests” bór suchy i łęg (`find biome …`), samotne drzewa planera na równinach obok lasu moda.

### DR12. Partia gatunków 2: topola biała, klon polny, brzoza omszona (1,5–2 dnia)

- **Zakres:** `WHITE_POPLAR` (kępy klonalne z odrośli DR7), `POPLAR` jako topola czarna bez zmiany id, `FIELD_MAPLE` (a2 łęgu wiązowo-jesionowego i grądów S i W), `DOWNY_BIRCH` (M3-13) w borze bagiennym, olsie i brzezinach; palety łęgów i grądów [Ź RE §3.2]. Archetypy istniejące.
- **Testy, pomiar, ukończony, gdy:** jak DR7 (bramka w łęgu `floodplain_1` i olsie `alder_carr_1` ≤ +2%; karta łęgów i olsu bez nowych ✗).
- **Do sprawdzenia w grze:** srebrne liście topoli białej w łęgu (`find biome willow_poplar_forest`), klon polny jesienią, brzoza omszona w olsie.

### DR13. Zamknięcie M3 (1 dzień + 2 sesje)

- **Zakres:** jeden przebieg `test_plan.py <przed M3> --end` (pełny `run-tests test`, `determinism` bez paczki i z C2ME, karta całości, `habitats`, `vanilla_forests`, `present_day`, `fauna -Psites=habitats` tylko dla wiewiórki i sójki na nowych pniach); **A/B nr 3**: dwie sesje, przeloty FPS (nowe liście), MSPT fauny na spokojnej maszynie; lista zbiorcza „Do sprawdzenia w grze” (jeden wieczór gry); `docs/04`-styl „Stan po M3”, BRIEF, `docs/00`.
- **Ukończony, gdy:** werdykty A/B w progach CP-D.5 albo warianty B3; karta bez nowych ✗ wobec DR4 poza opisanymi; KM3-1 … KM3-10 dla każdego kroku w raporcie.

## 4. Punkty kontrolne

| Punkt | Kiedy | Co użytkownik ogląda w grze | Pytania |
|---|---|---|---|
| **CP-M3-0** | przed DR1 | — (sam plan) | M3-1 … M3-8 |
| **CP-M3-1** | po DR5, DR6 (i DR6a) | stary świat wczytany po zmianie formatu, nowe chunki bez szwu; krzewy z własnymi liśćmi latem i zimą; raport A/B nr 1 i karta BMśw i LMśw | wynik OP3 (jeśli był); gęstość upraw na start DR8 |
| **CP-M3-2** | po DR10 | nowe gatunki partii 1, uprawy w rzędach i zręby, dąbrowy i świerczyny NE, grusze i wierzby głowiaste w trybie D (lista zbiorcza ok. 12 punktów z `find`) | zakres DR11–DR12 i opcji O-M3-1, O-M3-2; gęstości drzew pól |
| **CP-M3-3** | po DR13 | W1 z wszystkimi lasami, partia gatunków 2, lista zbiorcza M3 | wyniki A/B nr 3, drobne wybory M3, `pl-m2-baseline`, kierunek M4 |

Drobne wybory kroków zbieramy w `docs/00` (nowa sekcja H „M3”) z terminem najbliższego punktu kontrolnego.

## 5. Wydajność i pomiar

### 5.1 Budżety (progi bez zmian, CP-D.5 i G.78)

| Miara | Próg | Gdzie | W M3 |
|---|---|---|---|
| norma lasu bez jaskiń | ≥ 0,70 × M2 (cel 0,75), werdykt z dwóch sesji | 16 starych miejsc (bez zmian, niosą historię F7 → OP2) | A/B nr 1, (2), 3 |
| strażnik z jaskiniami | REAL ≥ 0,40, GAMEPLAY ≥ 0,55, górskie 0,35 / 0,45 | te same 16 | jak wyżej |
| FEATURES / LIGHT / cały chunk | ≤ 2,0 × i ≤ 10 ms / ≤ 1,75 × i ≤ 12 ms / ≤ 48 ms | 20 obszarów wycinka + 6 nowych F1–F6 (DR5) | A/B |
| bramka kosztu kroku (M3-5) | lasy pomiaru ≤ +2%; nowy las ≤ 1,46 ms planu na chunk i ≤ liście grądu | `StandCostTest` z zapisem bloków | każdy krok zmieniający drzewostan |
| W1, tryb D | raport z granicą ≥ 0,70 × wobec Default bez moda / wobec M2 D | 2 + 1 nowe miejsca | raport |
| FPS z paczką | ≥ 0,8 × M2; nad okapem nowych lasów raport z granicą czasu klatki ≤ +0,5 ms | przeloty | A/B nr 3 |
| MSPT fauny | ≤ 0,05 ms na zwierzę | sceny po 40 zwierząt | A/B nr 3 (spokojna maszyna; pomiar PD1 szedł przy drugiej pracy [Ź RW §1.6]) |

### 5.2 Bramka kosztu i reguła wrażliwości

- `StandCostTest` przed i po kroku w tej samej sesji (ABBA, mediana ilorazów par), ok. 0,5 h maszyny [Ź RW §2.2]. Uprząż z DR4 mierzy też zapis bloków, którego dziś nie widzi (dlatego 13% w teście dało w OP2 ok. 3% FEATURES [Ź RW §1.10]).
- Reguła do planowania: +1 ms na chunk ≈ −0,03 normy; +10% planu ≈ −0,005 … −0,012 [S RW §1.7]. Drzewo dojrzałe kosztuje ok. 0,15–0,3 ms FEATURES [S RW §1.8 E].
- Przekroczenie bramki: optymalizacja w tym samym kroku albo mniejsza gęstość. Nie robimy odstępstwa „do decyzji”, chyba że po 2 rundach (B3).

### 5.3 Kiedy pełne A/B

| Kiedy | Co | Maszyna [S] |
|---|---|---|
| DR4 | `costTest` na kodzie PD1 (baza bramek) | 0,5 h |
| **DR5 — A/B nr 1** | dwie sesje: `load`, jaskinie, `stages` (z F1–F6), W1, tryb D | 9–10 h (dwie noce) |
| DR6a (warunkowo) | bramka + jedna sesja `load` | 4 h |
| DR8 — A/B nr 2 (warunkowo) | dwie sesje, gdy bramka > +2% w lasach pomiaru; inaczej sesja kontrolna 1 h | 1–10 h |
| DR10, DR11 | sesja kontrolna miejsc trybu D i W1 (raport) | 1 h każda |
| **DR13 — A/B nr 3** | dwie sesje + przeloty FPS + MSPT | 10–12 h |

Razem 2–3 pełne A/B, każde w dwóch sesjach (G.78), plus bramki. Na grę użytkownika trzeba liczyć 0–1,5 h na sesję [Ź RW §2.3]. Druga praca w innym katalogu: bez pomiarów czasu, testy z `-PtimingsReportOnly`.

### 5.4 Worktree `pl-m2-baseline`

Zostaje przez całe M3 jako jedyna baza A/B (G.78). Baza M2 nie ma W1 ani Tatr, więc W1 mierzymy wobec świata Default bez moda (M3-10), a Tatry tylko opisujemy (KT-6).

## 6. Karta norm i testy

### 6.1 Kryteria wspólne każdego kroku zmieniającego świat (KM3)

| # | Kryterium | Dowód |
|---|---|---|
| KM3-1 | `CompletenessTest` zielony | JUnit |
| KM3-2 | test izolacji: poza lasami kroku i pasem przejścia plan identyczny | `ForestIsolationTest` |
| KM3-3 | `determinism` bez paczki i z C2ME: poza strefą kroku 0 różnic (tryb z krokiem jak `-PdeterminismStepUnderWood`), nowa referencja z opisem | gametest |
| KM3-4 | złote pliki terenu i Tatr bit w bit | `GoldenTerrainTest`, `GoldenTatraTest` |
| KM3-5 | migawka rejestru przegenerowana świadomie, liczba dopisanych linii w raporcie, 0 zmian istniejących linii | `RegistrySnapshotTest` |
| KM3-6 | bramka kosztu spełniona | `StandCostTest` |
| KM3-7 | karta lasów kroku: werdykty wobec poprzedniej karty, nowe ✗ opisane; lasy bez powierzchni z symulacji | `slice -PnormsForests`, `table.py --compare` |
| KM3-8 | 0 kłód i liści wanilii w lasach moda (KF-1), oba typy świata | `habitats`, `vanilla_forests` |
| KM3-9 | obie skale, oba tryby; nowe gatunki z sadzonką S1 i ścinką G1 | gametesty kroku, `slice -Psites=planks` |
| KM3-10 | lista „Do sprawdzenia w grze” 3–6 punktów z `find`, paczka `.mrpack` | raport |

### 6.2 Testy według mapy testów

- **W trakcie kroku** tylko to, co wypisze `test_plan.py <przed>`. Po DR4 obszar `norms` dzieli się na lasy (`--forest`), więc zmiana palety jednego lasu uruchamia jego kartę (ok. 5 min), a nie całą (22 min) [Ź RT §4].
- **Na końcu kroku** jeden przebieg `--end` z jednym pełnym `run-tests test`. Recenzenci biorą wyniki z `results.md`, logów i `--reuse`.
- **Nowe testy M3:** `CompletenessTest`, `HabitatCodecTest`, `ForestIsolationTest`, karta z symulacji dla każdego lasu, okna `determinism` według grup i W1. Test izolacji w JUnit zastępuje dokładanie okien w grze (każde okno to +1,5–2 min `determinism` [S RT §4]).
- **Nie robimy:** zrzutów do oceny wyglądu ani porównań pikseli (G.36, mapa testów pkt 4). Zrzuty tylko przy zmianie renderu i tylko tablicy zmiany (DR6, DR7, DR10, DR12).

### 6.3 Karta norm M3

Nowe kolumny `ForestNorms`: BMśw i LMśw (DR4, liczby RE §2.1), brzezina gospodarcza (RE §2.6), kwaśna dąbrowa i świerczyny NE jako `Site` (DR9), klasa I w N1 (DR8). Tolerancje jak w wycinku (±20%, martwe drewno i luki ±30%). Odstępstwa celowe z wycinka zostają (fauna ×20–50, mrowiska ×5).

## 7. Harmonogram i plan skrócenia

| Dzień kalendarzowy [S] | Tor A (świat, testy, pomiar) | Tor B (grafika, klient) | Punkt |
|---|---|---|---|
| 0 | — | — | **CP-M3-0** |
| 1–3 | DR1 | wpis `tools/art` (DR6, część 1) | |
| 3–5 | DR2, DR3 | krzewy (DR6, część 2) | |
| 5–7 | DR4, DR5 (dwie noce A/B nr 1) | | |
| 7–9 | DR6a (jeśli trzeba) | | **CP-M3-1** (+1–4 dni czekania) |
| 9–15 | DR7, DR8 (A/B nr 2 warunkowo), DR9, DR10 | tekstury partii 1 i 2 z wyprzedzeniem | **CP-M3-2** (+1–4 dni) |
| 15–20 | DR11, DR12, DR13 (dwie noce A/B nr 3) | | **CP-M3-3** |

Razem 19,5–26,5 dni pracy agentów (+1,5–2 z DR6a), kalendarzowo **ok. 18–28 dni** z czekaniem na punkty kontrolne i noce pomiarów [S]. Gametesty i pomiary idą po kolei (jedna maszyna z oknem gry, ZW-11). Rezerwa na kroki dodane po punktach kontrolnych: +30–50% (wycinek urósł ok. 3,4 raza [Ź RW §4.1]).

**Plan skrócenia** (gdy kroki przekraczają górne szacunki o > 30% albo blokada przetrwa 2 rundy), w tej kolejności:
1. opcje O-M3-1 i O-M3-2 nie wchodzą;
2. DR12 (partia gatunków 2) przechodzi do M4 lub M5;
3. DR11: tylko drzewa planera w nieleśnych biomach W1, pozostałe lasy W1 później;
4. DR8: same zręby z pniakami, bez upraw i młodników (M3-6 (b));
5. DR9: tylko kwaśne dąbrowy i grąd zboczowy, lasy borealne NE do M5;
6. karta z powierzchni tylko dla BMśw i LMśw, reszta z symulacji.

Nie skracamy DR1–DR5. Bez nich każdy następny krok płaci stary koszt i nie ma bramki wydajności.

## 8. Ryzyka

| Ryzyko | Skutek | Ograniczenie |
|---|---|---|
| refaktor DR1 zmienia świat po cichu | rozjazd z referencją, szwy w starych światach | hasz planów (OP2), `determinism` 0 różnic, złote pliki; refaktor w osobnym kroku bez treści |
| migracja kodu siedliska (DR2) | proto-chunk ze starego zapisu dokończony źle | fixture z buildu PD1 przed zmianą, odczyt v1 na stałe, test bijekcji |
| pułapy szans i `standsVary` | nowy las zmienia drzewostan wszystkich lasów | jawne pułapy (ZM-3), `ForestIsolationTest`; `standsVary` tylko w DR8 z nową referencją |
| norma pod progiem w DR7–DR12 | FAIL przy CP-M3-3 | A/B nr 1 na starcie, OP3 warunkowo, bramka w każdym kroku, tani planer upraw |
| uprawy (64–128 drzewek na chunk) drogie w FEATURES i LIGHT | scenariusz C, −0,005 … −0,02 normy [S RW §1.8] | start 32–48 na chunk, gęstość z bramki, drzewka bez korzeni i martwego drewna |
| karta norm rośnie z lasami | dłuższe kroki, więcej czekania na grę | karta według lasów, werdykty, symulacja (DR4) |
| C2ME i wątki | rozjazd `determinism` z C2ME | tabele jako niezmienne stałe, bez leniwego wczytywania (ZM-1); limity PD1 bez zmian |
| rejestr rośnie | czas ładowania, pamięć | M3-7 (wanilia i drewno rodzaju), ok. +3 000 stanów (razem ok. 19 000 wobec 35 723 wanilii [Ź RT §6.1]) |
| fauna na nowych pniach | utknięcia wiewiórki, grzędy sójki | próby wiewiórki na tablicy w krokach z nowymi pniami (DR7, DR12), spis w DR13 |
| gra użytkownika i druga praca | przerwane przebiegi i sesje A/B | strażnik gry, sesje nocne, czekanie w raporcie; warunek ciszy z emulatorem |
| kroki dodawane po punktach kontrolnych | kalendarz ×2–3 | rezerwa 30–50%, plan skrócenia, pytania zebrane w jednej tabeli na punkt |
| wejście w M5 (pola, wsie, Sudety) | M3 zmienia teren | ZM-6: teren bez zmian, aleje i sady poza M3 |

## 9. Lista „Do kroku porządkowego” w M3

Otwartych ok. 187 wpisów (DP-1 … DP-212), z tego ok. 60 dotyczy kodu drzew [Ź RT §5]. W M3 wchodzą te, które blokują uogólnienie albo jego testy, oraz tanie wpisy w plikach, których krok i tak dotyka.

| Krok | Wpisy | Dlaczego tu |
|---|---|---|
| DR1 | DP-10 (iglaste po gatunku i archetypie), DP-199 (`WoodSet.Types` w testach) | tabela cech i test kompletności |
| DR3 | DP-208 (W1 bez `determinism`), DP-160 (sprawdzenie po C1) | okna i izolacja |
| DR4 | DP-11 (licznik pustych planów), DP-118, DP-207 (karta niepowtarzalna co do wartości), DP-137, DP-152 (lasy bez powierzchni) | testy skalowalne |
| DR5 | DP-211, DP-212 (próbnik), DP-39, DP-134, DP-145, DP-209 (pomiary normy) | pomiar dwiema sesjami |
| DR6a / DR1 | DP-16 (`float[]` w `twin`), DP-32 (druga `ForestStandMap`) | koszt i pamięć; bez OP3 w DR1 |
| DR8 | DP-31 (martwe drewno w kolumnach sąsiadów), DP-131 (N10 buczyny gospodarczej) | zręby i pniaki |
| DR11 | DP-120 (biom powierzchni W1 na Y 256), DP-125 (kryterium pni w `vanilla_forests`) | lasy W1 |

**Przy okazji** (26 wpisów z RT §5; każdy krok wymienia w raporcie, które zrobił): drzewostan DP-15, 17, 19 → DR3 i DR8; martwe drewno DP-26, 30, 33, 35, 36, 45, 52 → DR8; korzenie DP-40, 41, 44, 188 → DR7; liście i sadzonki DP-57, 60, 61, 86, 159 → DR6 i DR7; ścinka i drewno DP-74, 75, 135 → DR7; planer DP-2, 138 → DR1 albo DR6a; kosodrzewina DP-146, 149 → tylko jeśli DR11 dotknie gór W1.

**Poza M3:** owoce drzew DP-147, DP-163 (M4); render i drobne piksele DP-1, 3, 4, 28, 37, 38, 42, 88, 89, 119 (M9); dokumentacja kalendarza DP-20, 56, 58; karta wycinka już opisana DP-9, 12, 148, 153; grupy runa (M4), terenu, jaskiń i Tatr (M5), fauny (M6) oraz narzędzi testów poza wyżej wymienionymi. Zasada: nie dopisujemy wpisów „przy okazji” spoza tej listy bez wpisu w raporcie kroku.
