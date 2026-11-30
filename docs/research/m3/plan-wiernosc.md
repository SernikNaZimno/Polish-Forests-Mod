# M3 „wierność przyrodnicza”: projekt planu (2026-11-30)

Perspektywa projektu: **każdy las w świecie ma skład, strukturę i klasy wieku zgodne z fitosocjologią i danymi leśnymi, a dowodem jest karta norm**. Gatunek albo las, który nie ma kolumny karty (albo jawnej karty z symulacji), nie jest skończony. Projekt jest jednym z trzech projektów M3 (`docs/00` G.81); plan wykonawczy powstanie jako `docs/05-m3-drzewa.md`. Kod bez zmian.

Źródła: `docs/research/m3/research-ekologia.md` (dalej **E**), `research-technika.md` (**T**), `research-wydajnosc-gra.md` (**W**); `docs/BRIEF.md`, `docs/01` §8, `docs/04` §0–§2, §6 i „Stan po FA9”, `docs/00` G.78–G.81, `docs/mapa-testow.md`. Oznaczenia: **[Ź]** liczba ze źródła z odsyłaczem, **[S]** szacunek tego projektu, **CP-M3-x** punkt kontrolny użytkownika, **DR-x** krok, **M3-x** decyzja.

---

## 0. Teza

Po wycinku wszystkie 18 biomów leśnych ma drzewa planera i nie ma zastępstw M2 [Ź E §0.1; T §3]. Świat **wygląda** jak polski las, ale w trzech miejscach **nie zgadza się z polskim lasem w liczbach**:

1. **Las gospodarczy bez klasy I.** Ok. 85% lasu świata to wydzielenia gospodarcze (suwak D9, PW-2), a nie ma w nich upraw, młodników ani zrębów [Ź E §0.2, §4.1]. W Polsce klasa I to ok. 8–9% lasów, a powierzchnia niezalesiona 2,6–4,7% [Ź E §4.1 z 06 §1.4, częściowo „dw”]. To największa luka struktury i widać ją w każdym lesie.
2. **Najczęstsze siedliska bez normy i bez pełnego składu.** Bór mieszany świeży (ok. 22% lasów Polski) i las mieszany świeży (ok. 15%) nie mają kolumn `ForestNorms` [Ź E §0.3, kod: 31 kolumn bez `MIXED_*`], a w świecie N zajmują 10,6% i 11,5% kolumn [Ź E §1.1]. W ich składach ZHL brakuje trzech gatunków: dębu bezszypułkowego, modrzewia (poza Tatrami) i osiki [Ź E §0.4, 06 §6.2].
3. **Brakujące zespoły i drzewostany wewnątrz biomów.** Brzoza panuje na 7,5% powierzchni lasów, tyle co dąb [Ź E §1.4, 06 §1.2], a w świecie jest tylko domieszką. Nie ma lasu, w którym na niżu panuje świerk (puszcze NE), nie ma kwaśnych i świetlistych dąbrów, grąd zboczowy nie ma palety [Ź E §2.2–2.6].

Kolejność wynika z powierzchni: najpierw to, co obejmuje największą część lasów Polski i świata (BMśw, LMśw, klasa I), potem zespoły regionalne, na końcu gatunki rzadkie i drzewa poza lasem. Nowe gatunki dodajemy tylko wtedy, gdy wchodzą w skład konkretnego zespołu lub drzewostanu z karty, a nie „dla kolekcji”.

Druga część tezy: **karta norm musi stać się tanim, stałym testem**, inaczej wierność kosztuje za dużo czasu. Dziś karta ma 85 powierzchni, trwa ok. 22 min i daje wartości niepowtarzalne co do liczby (DP-118, DP-207) [Ź T §0.6, §4]. Przy 2–3 razy większej liczbie lasów to 45–70 min [S T]. Dlatego pierwszy krok M3 przerabia kartę na werdykty, dzieli ją według lasów i dodaje sprawdzenie składu bez gry.

---

## 1. Zakres

### 1.1 Co wchodzi

| Warstwa | Zakres M3 (wierność) | Krok |
|---|---|---|
| Karta norm | werdykty zamiast wartości, przebieg według lasów, sprawdzenie składu palet bez gry (symulacja), kolumny dla każdego nowego lasu, wariantu i klasy wieku | DR0 i każdy krok |
| Gatunki (nowe stałe na końcu `Species`) | dąb bezszypułkowy (stała jest), osika, brzoza omszona, topola biała (`POPLAR` = czarna), czereśnia, klon polny, grusza polna, cis (stała jest), jabłoń dzika, wierzba iwa, brekinia | DR1–DR9 |
| Gatunki istniejące w nowych miejscach | modrzew poza Tatrami (zasięg wyżynny i domieszka gospodarcza), wiąz z nabiegami deskowatymi w łęgach (forma) | DR2, DR7 |
| Formy (`TreeForm`, wiersz na końcu) | `POLLARD` (wierzba głowiasta), wierzba krucha jako forma wierzby białej | DR8, DR9 |
| Las gospodarczy | klasa I (uprawy w rzędach, młodniki), zręby z pniakami i biogrupami, nowe udziały klas wieku, gniazda dębowe w BMśw i LMśw; w trybie D pinetyzacja, picetyzacja, przedplony | DR3, DR4 |
| Drzewostany | brzeziny i osiczyny jako typ wydzielenia gospodarczego, sukcesja brzozy i osiki na wrzosowiskach | DR4 |
| Zespoły (warianty w istniejących biomach) | kwaśne dąbrowy, świetlista dąbrowa, lasy borealne NE (Querco-, Vaccinio-, Sphagno-Piceetum), grąd zboczowy (zespół `SLOPE` już jest) | DR5–DR7 |
| Drzewa poza lasem | tryb D: samotne drzewa na polach, wierzby głowiaste przy rowach i na łąkach wilgotnych, kępy śródpolne (same drzewa); torfowisko niskie i obrzeża torfowiska wysokiego | DR8 |
| Świat „Default + Polish Forests” (W1) | pozostałe lasy moda tam, gdzie wanilia daje odpowiednie siedlisko; drzewa planera w nieleśnych biomach wanilii (decyzja M3-8) | DR10 |
| Testy wierności | spis klas wieku i typów drzewostanu z mapy wydzieleń (JUnit, bez gry), spis gatunków panujących świata wobec danych LP i GUS | DR0, DR11 |

### 1.2 Co nie wchodzi

| Poza M3 | Dokąd | Powód |
|---|---|---|
| lasy gór i wapieni: buczyna storczykowa, jaworzyny, buczyna krzywulcowa, olszyna zielona, świerczyny i kosodrzewina Sudetów, laski Erico-Pinion, torfowiska z sosną drzewokosą | M5 | potrzebują krajobrazów, których świat nie ma [Ź E §2.7]; M3 nie zmienia terenu |
| lipa szerokolistna, jarząb szwedzki i mączny, brzoza karłowata, sosna drzewokosa | M5 | gatunki tych lasów [Ź E §3.2] |
| gatunki obce (daglezja, wejmutka, dąb czerwony, robinia, sosna czarna, topola kanadyjska) | M8 | `docs/01` §8 [Ź E §4.6] |
| aleje przydrożne, miedze jako linie, płoty upraw, linie oddziałowe, sady i zieleń wsi | M8, M5 | wymagają działek, dróg i wsi [Ź E §2.8; W §5.4 M3-P9] |
| podszyt i krzewy (głóg, tarnina, łoza, bez), runo zrębów i upraw, bluszcz | M4 | `docs/01` §8 [Ź E §3.3] |
| owoce drzew (jabłka, gruszki, osnówki cisa, szyszki limby DP-163, owoce jarzębu DP-147) | M4 (fenologia owoców) | decyzja M3-11 |
| dynamika lasu (wzrost, sukcesja w czasie gry, wiatrołomy) | M8 | nowy rodzaj kosztu bez progu [Ź W §1.8 F] |
| pnie 2 × 2 i drzewa pomnikowe | opcja po CP-M3-3 albo M9 | decyzja M3-12; drogie i rzadkie [Ź W §1.10 p. 5] |
| nowe biomy | nie w M3 | nowy biom zmienia klasyfikator i udziały M2 (F-d) [Ź E §2.2] |

---

## 2. Decyzje dla użytkownika

Decyzje „do CP-M3-0” (8) rozstrzyga użytkownik przed startem. Pozostałe przechodzą domyślnie z rekomendacją, „domyślne, do potwierdzenia” przy podanym punkcie kontrolnym.

| # | Pytanie | Warianty (koszt) | Rekomendacja |
|---|---|---|---|
| **M3-1** (do CP-M3-0) | Zakres i czas M3 | (a) **ten plan**: DR0–DR11, 20–28 dni pracy agentów, kalendarzowo 26–36 dni z punktami kontrolnymi; (b) rdzeń: DR0–DR3, DR5 albo DR6, DR11: 11–15 dni; (c) jak (a) plus pnie 2 × 2, drzewa pomnikowe i lasy M5: 40+ dni | **(a)**, z planem skrócenia (§7). (b) zostawia luki w składzie lasów, które zajmują ok. 1/3 świata N |
| **M3-2** (do CP-M3-0) | Karta norm jako kryterium nowego lasu | (a) **każdy nowy las, wariant i klasa wieku ma kolumnę `ForestNorms`; powierzchnie w grze dla tych, które zajmują ≥ 1% lasu świata, karta z symulacji dla rzadszych (jawnie w karcie); wiążą miary drzew N1–N6 i N10, a runo i mchy (N7–N9) to raport do M4**; (b) powierzchnie w grze dla wszystkiego: karta 45–70 min, +1 dzień na krok; (c) tylko symulacja: tanio, ale bez sprawdzenia w świecie | **(a)** |
| **M3-3** (do CP-M3-0) | Klasa I i zręby | (a) **w wydzieleniach gospodarczych obu trybów (spójnie z PW-2)**: ok. 12% wydzieleń gospodarczych staje się zrębem (3%), uprawą (4%) albo młodnikiem (5%); wybór z nowej soli spośród istniejących wydzieleń, reszta wydzieleń bez zmian; 3–4 dni; (b) tylko tryb D; (c) bez klasy I | **(a)**. Uprawy w rzędach i zręby to najczęstszy obraz polskiego lasu gospodarczego [Ź E §4.2]. (b) zostawia domyślny świat bez nich |
| **M3-4** (do CP-M3-0) | Gatunki M3 i ich drewno | (a) **11 gatunków z §1.1 i 2 formy; drewno według U-8 i rodzaju: dąb bezszypułkowy → dąb, osika i topola biała → topola, brzoza omszona → brzoza, czereśnia → wiśnia wanilii, klon polny → klon, iwa → wierzba, brekinia → jarząb; własne pełne zestawy tylko cis i grusza** (+2 drewna, ok. +1 dzień); (b) jak (a), ale cis i grusza LITE; (c) pełny zestaw dla każdego gatunku (+5–8 dni, ok. +860 stanów na gatunek [Ź T §2.1]) | **(a)**. Użytkownik wybrał bogate wyroby (P-2, G.79 [Ź W §3.2]); osobne drewno ma sens tylko tam, gdzie wanilia nie ma odpowiednika [Ź E §3.4] |
| **M3-5** (do CP-M3-0) | Jak wpiąć nowe zespoły | (a) **warianty w istniejących biomach: 3 nowe stałe `Association` (kwaśna dąbrowa, świetlista dąbrowa, świerczyna NE; zajętość 28 z 32), zasięgi Dbb, Md i cisa z pól chunka (O, P, wysokość), bez nowego formatu kodu siedliska**; (b) najpierw nowy format kodu siedliska z migracją (T1, 2–3 dni), potem warianty; (c) nowe biomy | **(a)**. Format kodu siedliska zmieni dopiero M4 albo M5, gdy zabraknie miejsc. Jeśli DR0 pokaże, że pól chunka nie da się użyć w paletach, wchodzi (b) |
| **M3-6** (do CP-M3-0) | Wydajność przy wierności | (a) **bramka `StandCostTest` w każdym kroku drzewostanu (lasy pomiaru ≤ +2%, nowy las ≤ najdroższego dziś), gęstość młodników dobrana bramką, OP3 jako krok rezerwowy, 2 pełne A/B po dwie sesje (G.78)**; (b) OP3 na starcie (2–3 dni + A/B ok. 4 h) [Ź W §1.10]; (c) bez bramki, tylko A/B | **(a)**. Użytkownik przyjął wynik „na progu” bez OP3 (G.78); młodniki są jedyną gęstszą warstwą tego planu |
| **M3-7** (do CP-M3-0) | Drzewa poza lasem w trybie D | (a) **w M3 (DR8): samotne drzewa na polach, wierzby głowiaste, kępy śródpolne, drzewa torfowisk; gęstości [S], bo dokumenty nie mają źródła (E §6.5), oceniane w grze**; (b) razem z alejami w M8 | **(a)**. 34–36% kolumn trybu D to pole bez drzewa [Ź E §0.5] |
| **M3-8** (do CP-M3-0) | W1: nieleśne biomy wanilii | (a) **drzewa planera (forma `SOLITARY`) zamiast wanilijnych dębów i brzóz na równinach, łąkach i wzgórzach; zmienia W1-a**; (b) biomy nieleśne zostają wanilijne (dziś) | **(a)**: obok lasów moda stoją dziś drzewa wanilii w innym stylu [Ź W §3.1]. Zmienia wcześniejszy wybór, dlatego pytanie |
| M3-9 (CP-M3-0, domyślne) | Zniekształcenia składu (pinetyzacja, picetyzacja, przedplony brzozy) | (a) **tylko tryb D**; (b) oba tryby; (c) brak | **(a)**. Tryb N to roślinność potencjalna z gospodarką prowadzoną według składu siedliska (ZHL), tryb D to stan dzisiejszy |
| M3-10 (CP-M3-1) | Brzoza omszona i topola biała jako osobne gatunki | (a) **osobne stałe z własną korą i liśćmi, drewno wanilii**; (b) zostaje stan F-b (forma brzozy, jedna topola) | **(a)**: panują w brzezinach bagiennych, olsach i Populetum albae [Ź E §6.8] |
| M3-11 (CP-M3-0) | Owoce drzew | (a) **M4** (fenologia owoców, DP-147, DP-163); (b) w krokach gatunków | **(a)** |
| M3-12 (CP-M3-3) | Pnie 2 × 2 i drzewa pomnikowe | (a) **opcja po CP-M3-3** (3–5 dni [S], test kosztu); (b) M9 | **(a)** |
| M3-13 (CP-M3-1) | Lasy bez powierzchni karty (bór wilgotny, jaworzyna, olszyna, wikliny; DP-137, DP-152) | (a) **`-PfindSlicePlots` w DR0; gdzie powierzchni nie ma, karta z symulacji**; (b) zostawić | **(a)** |
| M3-14 (CP-M3-1) | Nowe chunki starych światów | (a) **przyjąć szew drzewostanu (jak TT5-k), teren bez zmian** | **(a)** |
| M3-15 (CP-M3-2) | Udziały klas wieku gospodarczych | (a) **zrąb 3, uprawa 4, młodnik 5, drągowina 17,6, dojrzały 51, starodrzew 19,4%** (dawne 20/58/22 pomniejszone proporcjonalnie) [S z Ź E §4.1]; (b) dokładnie tabela E §4.1 (zmienia wszystkie wydzielenia) | **(a)**: blisko danych LP i nie przestawia istniejących wydzieleń |
| M3-16 (CP-M3-2) | Gęstość upraw i młodników | (a) **uprawa 64–96 drzewek na chunk, młodnik 40–64; liczba końcowa z bramki kosztu** [S]; (b) pełne 128 / 80 [S E §4.2] | **(a)** |
| M3-17 (CP-M3-3) | Sukcesja na wrzosowiskach | (a) **brzoza, osika, sosna płatami 1–2 na chunk w obu trybach** [S E §2.6]; (b) tylko D | **(a)** |

---

## 3. Kroki

**Tempo.** Wycinek zrobił 61 kroków w 46 dni z ok. 56 rundami poprawek; seria 7–8 kroków F lub FA zajmowała 4–5 dni bez przerw; krok F z 1–3 lasami trwał 1 dzień kalendarzowy [Ź W §4.1–4.2; T §2.2]. Szacunki niżej to dni pracy agentów z jedną rundą poprawek. Każdy krok kończy paczka dev `.mrpack` i lista „Do sprawdzenia w grze” (3–6 punktów, miejsca przez `/polishforests find`). Testy według `test_plan.py <commit przed krokiem>`, na koniec jeden przebieg `--end`. Cele `find stand …`, `find association …` i `find species …` w listach to nowe cele `HabitatTargets` (nazwy robocze), dodawane w kroku, który tworzy obiekt. Strażnik gry użytkownika przed każdym gametestem i długim przebiegiem. Bez recenzji wizualnej. Każdy krok dopisuje „Stan po DR-x” w planie M3 i decyzje domyślne w `docs/00`.

| Id | Krok | Dni [S] | Pomiar | Punkt |
|---|---|---|---|---|
| DR0 | Karta jako test, tabele cech, spis struktury | 2–3 | `costTest` baza | |
| DR1 | Dąb bezszypułkowy, karta BMśw i LMśw | 1,5–2 | bramka | |
| DR2 | Modrzew na niżu i osika | 1,5–2 | bramka | CP-M3-1 |
| DR3 | Klasa I i zręby | 2,5–3,5 | bramka + przebieg kontrolny | |
| DR4 | Brzeziny, osiczyny, zniekształcenia trybu D | 1–1,5 | bramka, **A/B nr 1** | CP-M3-2 |
| DR5 | Lasy borealne NE, brzoza omszona | 1,5–2 | bramka | |
| DR6 | Kwaśne i świetliste dąbrowy | 1,5–2 | bramka | |
| DR7 | Grądy regionalne, grąd zboczowy, łęgi: czereśnia, klon polny, topole | 1,5–2 | bramka | |
| DR8 | Drzewa poza lasem (tryb D, torfowiska), grusza, wierzba głowiasta | 2–2,5 | bramka, raport D | |
| DR9 | Cis i gatunki rzadkie | 2–3 | bramka | |
| DR10 | W1: pozostałe lasy i biomy nieleśne | 1,5–2 | raport W1 | |
| DR11 | Zamknięcie M3: karta całości, spisy, A/B nr 2 | 1,5–2 (+2 noce maszyny) | **A/B nr 2** | CP-M3-3 |
| **Razem** | | **20–28** | | |

### DR0. Karta jako test, tabele cech, spis struktury (bez zmiany świata)

- **Cel:** tanie i powtarzalne sprawdzanie wierności przed dodaniem pierwszego lasu.
- **Zakres:** (1) karta porównywana werdyktami ✓/✗, nie wartościami (DP-118, DP-207); przebieg dzielony według lasów (`-PnormsForests=`); `table.py --compare` liczy nowe i znikłe ✗ według lasu; (2) sprawdzenie składu palet bez gry: `StandCensusSimulationTest` dla każdej kolumny karty porównuje N1–N3 z normą (JUnit); (3) tabela cech gatunku `SpeciesTraits` i profil lasu `ForestProfile` (T §2.3 A, B), test kompletności gatunku i lasu (każdy las ma kolumnę karty albo wpis „karta z symulacji” z powodem) (T §2.3 C); DP-10, DP-11, DP-16, DP-32, DP-199; (4) spis struktury z mapy wydzieleń (czysta funkcja, JUnit na obszarze ok. 50 × 50 km w obu skalach): udziały gospodarczy/naturalny, klas wieku i typów drzewostanu według trybu; (5) test izolacji wariantu lasu (wzór `TatraIsolationTest`: zmiana palety lasu A nie zmienia bloków lasu B poza pasem przejścia); (6) próba: czy palety mogą brać zasięg Dbb, Md, cisa z pól O, P i wysokości chunka (M3-5); (7) `-PfindSlicePlots` dla lasów bez powierzchni (M3-13), sprawdzenie DP-160.
- **Pliki:** `worldgen/norms/*`, `tools/norms/table.py`, `worldgen/tree/SpeciesShape`, `StandProfile`, `feature/ProceduralTreeFeature`, `DeadwoodPlan`, `TreeStandFeature`, `block/WoodSet`, `src/test/.../StandCensusSimulationTest`, nowe testy, `src/test/resources/slice_plots.txt`.
- **Testy:** obszary `unit`, `generation`, `norms`, `blocks`; `determinism` 0 różnic wobec referencji PD1, hasz planów OP2 bez zmian, złote pliki bit w bit; karta `slice -Psites=none` raz, ten sam werdykt co po PD1 (218 ✗ [Ź T §4]).
- **Pomiar:** `StandCostTest` na kodzie PD1 i po kroku (baza M3, uprząż poszerzona o zapis bloków i miejsca BMśw, LMśw) [Ź W §1.10 p. 2].
- **Ukończony, gdy:** świat identyczny co do bloku; karta daje te same werdykty dwa razy z rzędu; spis struktury podaje udziały D9 85/15 i klas wieku 20/58/22 (V9-b) w granicach ±2 pkt; test kompletności przechodzi dla 18 lasów i 21 gatunków; wiadomo, czy M3-5 (a) jest wykonalne.
- **Do sprawdzenia w grze:** stary świat z 0.3.0 wczytuje się bez zmian.
- **Ryzyko:** średnie (refaktor wielu plików), chronione haszem planów i `determinism`.

### DR1. Dąb bezszypułkowy, karta BMśw i LMśw

- **Cel:** pełny skład ZHL najczęstszych siedlisk i ich norma.
- **Zakres:** kształt `SESSILE_OAK` w archetypie BROAD (15/26/30 bl., 13/40/70 cm, korona węższa i regularniejsza niż u dębu szypułkowego) [S E §3.2], marcescencja jak dąb, kora własna (płytsze bruzdy), drewno dębu wanilii; zasięg `SpeciesRanges.sessileOak` (O ≥ 0,35 lub P ≥ 0,4, H ≤ 600 [Ź E §2.2]); palety BMśw (So 70, Dbb 20 w gospodarczym), LMśw, grąd Galio-C. (Db szyp. i bezszyp. 30–60) i buczyna (domieszka) [Ź E §2.1, §2.5]; kolumny karty `MIXED_PINE_NATURAL/MANAGED`, `MIXED_FOREST_NATURAL/MANAGED` z liczbami E §2.1 (tabela N1–N10) i powierzchnie (po 2 na kolumnę i skalę).
- **Pliki:** `Species`, `SpeciesShape`, `SpeciesRanges`, `TreeTrunk`, `StrippedTrunk`, `RootFlare`, `TreeFoliage`, `FoliageCurve`, datagen `ModTrees`, `ModVegetation`, `tools/art`, `ForestNorms`, `table.py`, `slice_plots.txt`, migawka rejestru (świadomie, z opisem).
- **Testy:** `unit`, `blocks`, `datagen`, `art`, `generation`, `norms`; `slice -Psites=planks,leaves,saplings` tylko tablice nowego gatunku (zrzuty bez oceny); karta lasów BMśw, LMśw, grąd, buczyna.
- **Pomiar:** bramka `StandCostTest` (grąd i buczyna to lasy pomiaru: ≤ +2%).
- **Ukończony, gdy:** w nowych kolumnach co najwyżej 1 ✗ na kolumnę w N1–N4 i N10, każdy opisany; 0 nowych ✗ poza tymi czterema lasami; w powierzchniach BMśw w zasięgu Dbb dąb bezszypułkowy to ≥ 1/3 dębów [Ź E §2.1 N3]; test kompletności przechodzi.
- **Do sprawdzenia w grze:** `find biome mixed_pine_forest` w zachodniej części świata (dęby o węższej koronie), sadzonka w trzech rozmiarach, ścinka modami.
- **Ryzyko:** niskie (archetyp istnieje).

### DR2. Modrzew na niżu i osika

- **Cel:** domieszki Md i Os ze składów ZHL; dwa najbardziej widoczne kolory jesieni (złoty modrzew, czerwona osika).
- **Zakres:** modrzew poza `TATRA_ONLY`: naturalnie w zasięgu wyżynnym (`SpeciesRanges.larch`: 250–650 m), w wydzieleniach gospodarczych domieszka Md 0–20% w BMśw, LMśw, Lśw, jedlinie [Ź E §0.4, §3.2]; osika `ASPEN` (stała na końcu, archetyp SLENDER, 15/24/28 bl.), grupy klonalne z odrośli korzeniowych (mechanizm odrośli olszy F2 rozszerzony na korzenie), domieszka 1–5% w BMśw, LMśw, LMw, Lśw, pionier skrajów i luk; drewno topoli wanilii; krzywe liści z terminami fenologii (modrzew X–XI, osika X) [Ź E §3.2].
- **Pliki:** jak DR1 oraz `TreeStandFeature` (odrośla), `SpeciesTraits`.
- **Testy:** jak DR1; `fauna` spis tylko, jeśli osika zmienia pnie, po których chodzi wiewiórka (nie zmienia: ten sam blok pnia).
- **Pomiar:** bramka.
- **Ukończony, gdy:** karta BMśw i LMśw: Md i Os w N3 w zakresie normy, bez nowych ✗; spis gatunków świata (DR0) ma modrzew poza Tatrami tylko w zasięgu albo w gospodarczych; grupy osiki ≥ 3 pnie w ≥ 50% wystąpień [S].
- **Do sprawdzenia w grze:** jesienią (`/time`, faza X) złote modrzewie w borze mieszanym, czerwone kępy osik na skraju lasu.
- **Ryzyko:** niskie.

### DR3. Klasa I i zręby

- **Cel:** las gospodarczy w pełnym cyklu: zrąb → uprawa → młodnik → drągowina → dojrzały → starodrzew.
- **Zakres:** nowe stałe `AgeClass` na końcu (zrąb, uprawa, młodnik); nowa sól `feature.stand.young` wybiera 12% wydzieleń gospodarczych (M3-15), inne wydzielenia bez zmian; **uprawa:** rzędy co 2 bloki, drzewka 1–3 bl. (sadzonki S1 i najmniejsze formy planera), gatunki według odnowień ZHL dla typu siedliska [Ź E §4.2]; **młodnik:** zwarte korony 3–8 bl., rzędy jeszcze widoczne, gęstość według M3-16; **zrąb:** pniaki w rozstawie poprzedniego drzewostanu (8–10 na chunk [Ź E §4.3]), biogrupy starodrzewu ≤ 5% powierzchni (1–2 kępy po ok. 25 m), szerokość według rębni (Ia 61–80 m w borach, Ib, Ic 15–30 m w świerczynach [Ź E §4.3]) w m·k, minimum 15 bloków; nie przy źródliskach, rzekach i jeziorach (strefy nadwodne); głównie bory i olsy; gniazda dębowe 0,1–0,5 ha w dojrzałych BMśw i LMśw; martwe drewno klasy I 3,6 m³/ha, w 60% pniaki [Ź E §4.3]. Lasy naturalne bez zmian.
- **Pliki:** `worldgen/tree/AgeClass`, `StandProfile`, `ForestStandMap`, `TreeStandPlan`, `CrownTerritories` (młode drzewa bez terytoriów koron), `DeadwoodPlan`, datagen palet odnowień, `command/HabitatTargets` (`find stand clearcut|plantation|thicket`).
- **Testy:** `unit`, `generation`, `norms`; spis struktury DR0 (udziały ±1 pkt od M3-15); `determinism` (nowa referencja, zmiana świadoma); karta wszystkich lasów (zmiana dotyczy każdego lasu gospodarczego); nowe kolumny `PLANTATION`, `THICKET`, `CLEARCUT` (§6).
- **Pomiar:** bramka; przebieg kontrolny `load` (1 sesja, 2 rundy, raport): czy któreś z 16 miejsc pomiaru wpadło w nowe wydzielenie klasy I (zapisać, miejsca zostają).
- **Ukończony, gdy:** nowe kolumny bez ✗ w N1, N2, N10; wydzielenia spoza 12% identyczne co do bloku z referencją przed krokiem (test izolacji na mapie); w lasach naturalnych 0 zrębów i upraw; zręby 0 w strefach nadwodnych; DP-31 i DP-131 rozwiązane.
- **Do sprawdzenia w grze:** `find stand plantation` (rzędy sosenek), `find stand clearcut` (pniaki w regularnym rozstawie, kępa starych sosen), młodnik od środka (ciemno, gęsto).
- **Ryzyko:** wysokie: pierwszy profil z innymi klasami wieku włącza ścieżkę `standsVary` i maksima globalne luk [Ź T §1.3]; koszt młodników (bramka, M3-16).

### DR4. Brzeziny, osiczyny, zniekształcenia trybu D

- **Cel:** drzewostany z panującą brzozą (7,5% lasów Polski) i stan dzisiejszy składu w trybie D.
- **Zakres:** typ wydzielenia gospodarczego „brzezina” (8–10% wydzieleń Bśw, BMśw, LMśw, Bw, BMw [S E §2.6]: Brz 50–80, So 10–30, Św 0–30 NE, Os 0–10), osiczyny jako grupy na skrajach i zrębach; tryb D (M3-9): pinetyzacja 20–30% wydzieleń gospodarczych LMśw i Lśw z okapem sosnowym, picetyzacja 5–10% BMśw i LMśw poza flagą świerka (w rzędach), przedplony brzozy, modrzewia i olszy na części upraw [S E §4.4]; sukcesja na wrzosowiskach (M3-17).
- **Pliki:** `StandProfile`, `ForestProfile`, datagen palet, `ForestNorms`.
- **Testy:** `unit`, `generation`, `norms`, `present_day`; spis struktury (udziały typów drzewostanu według trybu); kolumna `BIRCH_STAND`.
- **Pomiar:** bramka; potem **A/B nr 1** (dwie sesje, §5), bo DR1–DR4 zmieniają grąd, bory i buczynę.
- **Ukończony, gdy:** spis gatunków panujących w trybie D (wydzielenia gospodarcze): brzoza 5–10% [Ź 06 §1.2: 7,5%], sosna w granicach udziału borów ±5 pkt; w trybie N brak pinetyzacji i picetyzacji (spis); karta brzeziny bez ✗ w N1–N3.
- **Do sprawdzenia w grze:** w trybie D `find stand birch` (biała brzezina), sośnina na żyznym siedlisku (`here` pokazuje typ siedliska Lśw pod sosnami).
- **Ryzyko:** niskie.

**CP-M3-2** po DR4 (§4).

### DR5. Lasy borealne NE, brzoza omszona

- **Cel:** las, w którym na niżu panuje świerk (puszcze NE).
- **Zakres:** stała `Association` „świerczyna NE” w zasięgu świerka (O < 0,3) [Ź E §2.4]: Querco-Piceetum w wilgotnej części `mixed_forest` (Św 40–70, So, Db, Brz omszona; 30–50% LMw w zasięgu), Vaccinio-Piceetum w `mixed_pine_forest` (Św 80–100; 10–20% BMśw), Sphagno-Piceetum na torfie w `bog_woodland` i `alder_carr` (Św 60–90, 15–25 m, zwarcie 50–70%; ok. 20% LMb) [Ź/S E §2.4]; martwe drewno: wykroty i posusz świerka (talerz 10–40 cm), odnowienie na kłodach [Ź E §2.4]; brzoza omszona `DOWNY_BIRCH` (M3-10): kora matowa bez czarnych bruzd, gałązki nie zwisają, drewno brzozy; zastępuje formę `MULTI_STEM` brzozy w Bb, BMb, Ol, Bw.
- **Pliki:** `Association` (stała na końcu), `HabitatClassifier`, palety, `Species` i bloki, `ForestNorms` (warianty `Site` jak limbowa świerczyna), `HabitatTargets`.
- **Testy:** `unit`, `blocks`, `datagen`, `art`, `generation`, `norms`; test izolacji (las mieszany poza NE bez zmian); złote pliki (klasyfikator nie zmienia terenu).
- **Pomiar:** bramka (ols i bór bagienny to lasy pomiaru).
- **Ukończony, gdy:** warianty karty bez ✗ w N1–N4; spis siedlisk: świerczyna NE tylko przy O < 0,3; zajętość `Association` 26 z 32.
- **Do sprawdzenia w grze:** `find association boreal_spruce` (ciemna świerczyna z wykrotami), brzoza omszona w olsie.
- **Ryzyko:** średnie (klasyfikator, nowe chunki starych światów).

### DR6. Kwaśne i świetliste dąbrowy

- **Cel:** dąbrowy Polski W i S oraz świetlista dąbrowa Polski E.
- **Zakres:** stała „kwaśna dąbrowa” w `mixed_forest` (Calamagrostio- i Fago-Quercetum: Dbb 60–90, Bk 10–30 w Fago-Q.; Betulo-Q. przy wysokim O: Db 40–70, Brz 20–40; Molinio-Q. na wilgotnej części; Luzulo-Q. na pogórzach); warunek: zasięg Dbb, wypukłość albo stok S; udział 15–25% lasu mieszanego w zasięgu Dbb [S E §2.2]; martwe drewno: posusz, złomy konarów, rzadko wykroty; stała „świetlista dąbrowa” w `oak_hornbeam_forest` i `mixed_forest` na stokach S przy O < 0,4 (1–3% tych biomów, zwarcie 50–70%, Db 60–90, So 10–30) [Ź/S E §2.3]; brekinia jako domieszka świetlistej dąbrowy (drewno jarzębu).
- **Pliki:** jak DR5.
- **Testy:** jak DR5; karta z symulacji dla świetlistej dąbrowy, jeśli zajmie < 1% lasu (M3-2).
- **Pomiar:** bramka (grąd).
- **Ukończony, gdy:** kolumny bez ✗ w N1–N4; świetlista dąbrowa ma N4 50–70% (wyraźnie jaśniejsza niż grąd 80–95%); zajętość `Association` 28 z 32.
- **Do sprawdzenia w grze:** `find association acidophilous_oak`, `find association thermophilous_oak` (jasny las wielkich dębów).
- **Ryzyko:** średnie.

### DR7. Grądy regionalne, grąd zboczowy, łęgi

- **Cel:** dokładniejszy skład grądów i łęgów.
- **Zakres:** paleta zespołu `SLOPE` (grąd zboczowy: Lp 40–70, Kl, Db, Wz, Gb) [Ź E §2.5]; czereśnia `WILD_CHERRY` (okółkowe piętra gałęzi z archetypu jodły, kora czerwonobrązowa w poziome pasy, drewno wiśni wanilii) i klon polny `FIELD_MAPLE` (a2 łęgu wiązowo-jesionowego i grądów S i W, drewno klonu) [Ź E §3.2]; topola biała `WHITE_POPLAR` osobno od czarnej (Populetum albae 30–70%), wierzba krucha jako forma wierzby białej w Salicetum albae; wiąz z nabiegami deskowatymi w łęgu wiązowo-jesionowym (forma).
- **Pliki:** `Species`, bloki, palety grądu i łęgów, `TreeForm`, `RootPlan` (nabiegi), `ForestNorms` (wariant `Site.SLOPE`).
- **Testy:** `unit`, `blocks`, `datagen`, `art`, `generation`, `norms`.
- **Pomiar:** bramka (grąd, łęg wierzbowo-topolowy to lasy pomiaru).
- **Ukończony, gdy:** 0 nowych ✗ w grądzie i łęgach; czereśnia i klon polny w N3 grądów jako domieszka ≤ 5% [S]; topola biała panuje w ≥ 30% pni Populetum albae [Ź E §1.1].
- **Do sprawdzenia w grze:** `find association slope` (lipy na stromym zboczu doliny), wiosną kwitnąca czereśnia na skraju grądu, srebrne topole w łęgu.
- **Ryzyko:** niskie.

### DR8. Drzewa poza lasem, grusza, wierzba głowiasta

- **Cel:** krajobraz rolniczy trybu D i torfowiska z drzewami tam, gdzie rosną w naturze.
- **Zakres:** grusza polna `WILD_PEAR` (pokrój kulisty, krzywy, własne drewno FULL według M3-4); reguły palety bez piętra: pole `arable_land` 0,02–0,05 drzewa na chunk (grusza, dąb, lipa, czereśnia; nachylenie < 5°), kępy śródpolne 1 na 50–100 chunków (10–30 m: dąb, grusza, brzoza, osika, sosna) [S E §2.8]; forma `POLLARD` (pień 2–3 bl., głowa prostych pędów) w szpalerze `tree_row`, przy rowach i ciekach klasy C, na łąkach wilgotnych (rzędy co 5–8 m); torfowisko niskie 0,15–0,3 drzewa na chunk (brzoza omszona 600, olsza 250, sosna 150, forma niska); torfowisko wysokie: brzoza omszona 20–30% i rampa gęstości od kopuły (0) do okrajka (1–2 na chunk) [S E §2.8].
- **Pliki:** `ModVegetation` (reguły bez `stand`), `TreeForm`, bloki gruszy, `HabitatTargets`.
- **Testy:** `unit`, `blocks`, `datagen`, `art`, `generation`, `present_day`, `habitats` (spis drzew na chunk według siedliska); `norms` tylko lasy styku.
- **Pomiar:** bramka dla reguł poza lasem (koszt na chunk pola ≤ 0,8 ms [Ź W §1.8 E]); miejsce `load` trybu D (raport).
- **Ukończony, gdy:** spis `habitats`: drzewa na chunk pola i torfowisk w zakresach [S]; 0 drzew na polach przy nachyleniu ≥ 5° i w wodzie; wierzby głowiaste tylko przy wodzie i w szpalerach.
- **Do sprawdzenia w grze:** tryb D, `find biome arable_land` (samotna grusza), `find zone tree_row` (wierzby głowiaste), `find biome fen`.
- **Ryzyko:** średnie (nowa forma, gęstości bez źródła).

### DR9. Cis i gatunki rzadkie

- **Cel:** gatunki rzadkie, ale rozpoznawalne, w swoich zespołach.
- **Zakres:** cis `YEW` (nowy archetyp: korona od ziemi, wiele pni, zimozielony, najbardziej cienioznośny; 4/8/12 bl.; własne drewno FULL) w podszycie i a2 buczyn pomorskich, jedlin i w rzadkich kępach rezerwatowych (`SpeciesRanges.yew`, udział ≤ 0,1%) [Ź E §3.2]; jabłoń dzika (bez własnego drewna, łup patyki; M3-4), wierzba iwa (pionier zrębów i skrajów, bazie III–IV, drewno wierzby) [Ź E §3.2]; cel `find species yew`.
- **Pliki:** `TreeShapePlan` (archetyp), `SpeciesShape`, bloki, palety, DP-2, DP-138.
- **Testy:** `unit` (hasz planów: stare archetypy bez zmian), `blocks`, `datagen`, `art`, `generation`, `norms`.
- **Pomiar:** bramka (buczyna to las pomiaru).
- **Ukończony, gdy:** cis tylko w zasięgu i w zespołach z listy; udział cisa w N3 buczyny ≤ 1% [S]; iwa na zrębach i skrajach.
- **Do sprawdzenia w grze:** `find species yew` w buczynie, zimą ciemnozielony cis w bezlistnym lesie, wiosną bazie iwy na zrębie.
- **Ryzyko:** średnie (nowy archetyp w planerze).

### DR10. W1: pozostałe lasy i biomy nieleśne

- **Cel:** w świecie „Default + Polish Forests” lasy moda tam, gdzie wanilia daje odpowiednie siedlisko.
- **Zakres:** pozostałe lasy moda przez typ siedliskowy kolumny (wilgotność i podłoże z wanilii), np. bór wilgotny i bagienny, łęgi przy rzekach, jedlina; drzewa planera w nieleśnych biomach (M3-8); okno `determinism` dla W1 (DP-208), DP-120, DP-125.
- **Pliki:** `worldgen/vanilla/VanillaForests`, mixiny W1, `HabitatTargets`.
- **Testy:** `vanilla_world`, `generation`, `vanilla_forests` (spis lasów i pni).
- **Pomiar:** 2 miejsca W1 wobec świata Default bez moda (tylko raport) [Ź W §1.9].
- **Ukończony, gdy:** spis `vanilla_forests` pokazuje lasy moda z karty w kolumnach W1; 0 drzew wanilii w głębi lasów moda; drzewa nieleśnych biomów tylko w formie `SOLITARY`.
- **Do sprawdzenia w grze:** nowy świat W1, `find biome alder_carr`, równina przy lesie.
- **Ryzyko:** średnie (mixiny, brak bazy M2).

### DR11. Zamknięcie M3

- **Zakres:** jeden przebieg `test_plan.py <commit przed DR0> --end`; karta norm całości (wszystkie lasy, obie skale, tryby N i D); spis struktury i spis gatunków panujących świata wobec danych (§6.3); **A/B nr 2** (dwie sesje), przeloty FPS nad okapem nowych lasów (raport, ≤ +0,5 ms czasu klatki [Ź W §1.9]), MSPT fauny na spokojnej maszynie; dokumentacja (plan M3, BRIEF, `docs/01` §8, README, `CREDITS.md`), zbiorcza lista „Do sprawdzenia w grze”.
- **Ukończony, gdy:** werdykty karty bez nowych ✗ wobec stanu po DR10; norma według G.78; lista odstępstw z wariantami dla CP-M3-3.

---

## 4. Punkty kontrolne

| Punkt | Kiedy [S] | Co użytkownik ogląda w grze i rozstrzyga |
|---|---|---|
| **CP-M3-0** | przed startem | plan; decyzje M3-1 … M3-8 (oraz domyślne z §2) |
| **CP-M3-1** | po DR2 (ok. 6.–8. dzień) | BMśw i LMśw z dębem bezszypułkowym, modrzewiem i osiką, jesień; karta BMśw i LMśw; M3-10, M3-13, M3-14 |
| **CP-M3-2** | po DR4 (ok. 11.–15. dzień) | las gospodarczy w pełnym cyklu (zręby, uprawy, młodniki), brzeziny, sośniny trybu D; wynik A/B nr 1; M3-15, M3-16 |
| **CP-M3-3** | po DR11 (ok. 26.–36. dzień) | puszcze NE, dąbrowy, grądy, łęgi, drzewa pól i torfowisk, cis, W1; karta całości, A/B nr 2; opcja M3-12; M3-17 |

Między punktami użytkownik dostaje po każdym kroku paczkę dev i krótką listę. Zbiorcza lista na jeden wieczór gry przed każdym punktem [Ź W §3.4].

---

## 5. Wydajność i pomiar

- **Stan:** trzy miejsca stale na progu normy (GAMEPLAY `oak_hornbeam_1` ok. 0,69, REAL `lowland_beech_1` ok. 0,70, GAMEPLAY `alder_carr_1` ok. 0,70) [Ź W §0.1, §1.2]; +1 ms na chunk ≈ −0,03 normy [S W §1.7]. Kroki wierności zmieniają głównie skład (koszt zależy od archetypu, nie od gatunku: ±1% planera [S W §1.8 B]); droższe są tylko młodniki (DR3) i nowy archetyp cisa (DR9).
- **Budżety na krok** (M3-6): lasy pomiaru: iloraz kosztu planera po/przed ≤ 1,02 w `StandCostTest` (ABBA, mediana par rund) [S W §1.10]; nowy las albo klasa wieku: koszt planera na chunk ≤ REAL grąd 1,46 ms [Ź W §1.10], liście na chunk ≤ grąd (1000–1500 [Ź W §1.10]); drzewa poza lasem ≤ 0,8 ms na chunk pola. Przekroczenie: optymalizacja w tym samym kroku albo krok rezerwowy OP3 (2–3 dni [Ź W §1.10]).
- **Miejsca:** 16 starych miejsc bez zmian (historia F7 → OP2). Nowe, tylko raport w M3: `load` dla `mixed_pine_1` i `mixed_forest_1` (razem ok. 28% lądu N [Ź W §3.1], dziś bez miejsca), `stages` w 6 miejscach F1–F6, 1 miejsce trybu D (pola z drzewami po DR8), 2 miejsca W1 wobec świata Default; w `StandCostTest` każdy nowy wariant i klasa wieku. Progi dla nowych miejsc: decyzja przy CP-M3-3.
- **A/B:** nr 1 po DR4 (dwie sesje: `load`, jaskinie, `stages`; ok. 8–10 h maszyny), nr 2 w DR11 (jak nr 1 plus FPS i MSPT; ok. 10–12 h) [Ź W §2.2]. Werdykt z 12 par rund obu sesji; trzecia sesja tylko dla miejsc 0,68–0,72, gdy mediany sesji różnią się o > 0,03 [S W §2.1]. Progi PW-10 i CP-D.5 bez zmian (G.78). Baza: worktree `pl-m2-baseline` do końca M3.
- **Pozostałe kroki** bez pomiarów czasu; jeden przebieg kontrolny `load` tylko w DR3. Gra użytkownika: liczyć 0–1,5 h czekania na sesję [Ź W §2.3]; przy drugiej pracy `-PtimingsReportOnly`.

---

## 6. Karta norm i testy

### 6.1 Zasady karty w M3

1. Każdy nowy las, wariant (`Site`) i klasa wieku ma kolumnę w `ForestNorms` i wiersz w `table.py` (test kompletności DR0).
2. Wiążą miary drzew: N1 pnie, N2 piętra, N3 skład, N4 zwarcie, N5 luki, N6 odnowienie, N10 martwe drewno. N7–N9 (podszyt, runo, mchy) to raport do M4.
3. Werdykt kroku: 0 nowych ✗ w lasach poza zakresem kroku (porównanie werdyktów); w nowych kolumnach najwyżej 1 ✗ na kolumnę w N1–N4 i N10, każdy z przyczyną i wariantem w raporcie.
4. Powierzchnie w grze (2 na kolumnę i skalę) dla kolumn ≥ 1% lasu świata; reszta z symulacji (jawnie „sym” w karcie).
5. Liczby kolumn z raportu ekologii, z oznaczeniem [Ź]/[S] w źródle kolumny; tolerancja ±20%, martwe drewno i luki ±30% (jak `docs/04` §6).

### 6.2 Nowe kolumny (wybór liczb)

| Kolumna | N1 pnie na chunk | N2 / N4 | N3 skład a1 | N10 | Źródło |
|---|---|---|---|---|---|
| BMśw naturalny / gospodarczy | 9–14 / drągowina 14–16, dojrzały 10–12, starodrzew 8–10 | a1 22–30 bl.; zwarcie 60–80% | So 50–80, Db 10–30 (Dbb ≥ 1/3 w W i S) / So 60–70, Dbb 20, Md 0–10 | ok. 1 obiekt / 0,1–0,25 + 1–2 pniaki | [Ź/S E §2.1] |
| LMśw naturalny / gospodarczy | 10–15 / 13–16, 9–12, 7–10 | a1 25–32 bl.; 70–90% [S] | Db 40–50, So 30–40 / So 40–50, Db 30–40, Md 10–20 | ok. 1,5 / 0,25 + 1–2 pniaki | [Ź/S E §2.1] |
| uprawa (`PLANTATION`) | 64–96 drzewek, 1–3 bl., rzędy co 2 bl. | zwarcie < 30% [S] | odnowienia ZHL typu siedliska | pniaki poprzedniego drzewostanu | [S E §4.2; M3-16] |
| młodnik (`THICKET`) | 40–64, 3–8 bl. | zwarcie 80–100% | jw. | ~0 | [S E §4.2] |
| zrąb (`CLEARCUT`) | 0 poza biogrupami (≤ 5% pow.) | — | — | 8–10 pniaków, 3,6 m³/ha (60% pniaki) | [Ź E §4.3] |
| brzezina gospodarcza | drągowina 15–20, dojrzała 10–14 | 12–17 / 18–25 bl.; 60–80% | Brz 50–80, So 10–30, Św 0–30 NE | 0,25 + 1–2 pniaki | [S E §2.6] |
| świerczyna NE (warianty) | 10–15 [S] | Querco-P. 25–32 bl.; Sphagno-P. 15–25 bl., 50–70% | Św 40–70 / 80–100 / 60–90 | wykroty i posusz świerka ok. 1,5 obiektu [S] | [Ź E §2.4] |
| kwaśna dąbrowa | 8–13 [S] | 18–28 bl.; 60–80% | Dbb 60–90 (Fago-Q. + Bk 10–30) | posusz, złomy | [Ź E §2.2] |
| świetlista dąbrowa | 5–9 [S] | 18–25 bl.; **50–70%** | Db 60–90, So 10–30 | posusz | [Ź E §2.3] |
| grąd zboczowy (`Site.SLOPE`) | jak grąd | jak grąd | Lp 40–70, Kl, Db, Wz, Gb | jak grąd | [Ź E §2.5] |

### 6.3 Testy wierności świata (nowe)

| Test | Co sprawdza | Gdzie | Krok |
|---|---|---|---|
| spis struktury (JUnit) | udziały gospodarczy/naturalny, klas wieku (M3-15), typów drzewostanu według trybu, z mapy wydzieleń bez gry | `unit` | DR0, DR3, DR4 |
| skład palet (JUnit, symulacja) | N1–N3 każdej kolumny bez gry | `norms` w trakcie kroku | DR0 i dalej |
| izolacja wariantu (JUnit) | wariant lasu A nie zmienia bloków lasu B poza pasem przejścia | `unit`, `generation` | DR0 i każdy wariant |
| spis gatunków panujących świata | w trybie D: udział wydzieleń z panującą sosną, dębem, brzozą, świerkiem, bukiem, olszą wobec danych LP/GUS (06 §1.2; tam, gdzie „dw”, tylko raport); w trybie N: zgodność z roślinnością potencjalną (06 §3.5) | `habitats` (rozszerzony) | DR4, DR11 |
| spis drzew poza lasem | drzewa na chunk według siedliska nieleśnego | `habitats` | DR8 |

Pozostałe testy jak w wycinku według `test_plan.py`: `determinism` (bloki, nie zrzuty), złote pliki terenu (M3 nie zmienia terenu), `RegistrySnapshotTest` (regeneracja świadoma, z liczbą linii w opisie), `checkArt`, `checkDatagen`, zrzuty tylko tablic nowych tekstur.

---

## 7. Harmonogram i plan skrócenia

| Dzień [S] | Krok | Punkt |
|---|---|---|
| 1–3 | DR0 | |
| 3–7 | DR1, DR2 | CP-M3-1 (1–3 dni czekania) |
| 8–14 | DR3, DR4, A/B nr 1 (2 noce) | CP-M3-2 (1–3 dni) |
| 15–23 | DR5, DR6, DR7, DR8 | |
| 23–30 | DR9, DR10, DR11, A/B nr 2 (2 noce) | CP-M3-3 |

Razem 20–28 dni pracy agentów, kalendarzowo ok. 26–36 dni z czekaniem na decyzje i nocami A/B [S]. Rezerwa na kroki dodane po punktach kontrolnych: +30–50% (w wycinku zakres urósł ok. 3,4 raza [Ź W §0.7]).

**Plan skrócenia** (co odpada pierwsze):
1. DR10 (W1) → do M5 razem z krajobrazami (−1,5–2 dni).
2. DR9: cis i grusza jako LITE, jabłoń i iwa odpadają (−1 dzień); cały DR9 do M4 (−2–3).
3. DR8: kępy śródpolne odpadają, zostają samotne drzewa i wierzby głowiaste (−0,5–1).
4. DR7: topola biała i wierzba krucha zostają na stanie F-b (−0,5–1).
5. Świetlista dąbrowa z DR6 (−0,5).
6. A/B nr 1 przesunięte do DR11 (−2 noce maszyny; ryzyko późnego wykrycia dryfu).

Rdzeń, którego nie skracamy: DR0, DR1, DR2, DR3, DR11 i jeden z DR5 lub DR6 (11–15 dni).

---

## 8. Ryzyka

| Ryzyko | Skutek | Ograniczenie |
|---|---|---|
| Klasa I włącza `standsVary` i maksima globalne luk | zmiana wydzieleń w całym świecie, nie tylko 12% | wybór z nowej soli spośród istniejących wydzieleń; szanse luk nowych profili ≤ obecnego maksimum; test izolacji na mapie (DR3) |
| Koszt młodników | norma pod progiem w trzech miejscach | bramka, gęstość z M3-16, młode drzewa bez terytoriów koron, korzeni i martwego drewna; OP3 rezerwowy |
| Liczby bez źródła ([S]: zadrzewienia śródpolne, części udziałów „dw”) | fałszywa precyzja karty | kolumny i spisy z oznaczeniem; tam, gdzie „dw”, tylko raport; ocena gracza w grze |
| Karta rośnie liniowo | dłuższe kroki, więcej czekania na grę użytkownika | przebieg według lasów, symulacja dla rzadkich, werdykty zamiast wartości (DR0) |
| `Association` 28 z 32 | brak miejsc dla M4/M5 | warianty przez typ drzewostanu i flagi; nowy format kodu siedliska w M4 lub M5 |
| Pola chunka (O, P) niewystarczające dla zasięgów w paletach | M3-5 (a) niewykonalne | próba w DR0; zapas: T1 (2–3 dni) przed DR1 |
| Nowe chunki starych światów | szew drzewostanu przy granicy | M3-14; teren bez zmian (złote pliki) |
| Nowy archetyp cisa | zmiana planera dla innych gatunków | hasz planów OP2 dla starych archetypów bez zmian |
| Zakres rośnie po punktach kontrolnych | kalendarz ×2 | rezerwa i plan skrócenia; prośby po CP jako nowe kroki z dniami |
| Gra użytkownika i druga praca | przerwane przebiegi, A/B przesunięte | strażnik gry, sesje nocne, `-PtimingsReportOnly` |

---

## 9. Lista „Do kroku porządkowego” w M3

Stan: ok. 187 otwartych wpisów (DP-1 … DP-212), z nich ok. 60 dotyczy kodu drzew [Ź T §5].

| Wpisy | Krok | Dlaczego |
|---|---|---|
| DP-10, DP-11, DP-16, DP-32, DP-199 | DR0 | blokują tabele cech, liczniki kosztu i testy |
| DP-118, DP-207 | DR0 | karta jako stały test (werdykty) |
| DP-137, DP-152, DP-160 | DR0 | lasy bez powierzchni karty; sprawdzenie stanu po C1 |
| DP-31, DP-131 | DR3 | martwe drewno w sąsiednich chunkach i N10 buczyny gospodarczej: ta sama mechanika obejmie zręby |
| DP-15, DP-17, DP-19 (drzewostan), DP-26, DP-30, DP-33, DP-35, DP-36, DP-45, DP-52 (martwe drewno) | DR3, przy okazji | te same pliki |
| DP-40, DP-41, DP-44, DP-188 (korzenie i nabiegi) | DR7 (nabiegi deskowate), przy okazji | te same pliki |
| DP-57, DP-60, DP-61, DP-86, DP-159 (liście, sadzonki) | DR2, przy okazji | krzywe liści nowych gatunków |
| DP-74, DP-75, DP-135 (ścinka, drewno) | DR1, przy okazji | pierwszy nowy gatunek z blokami |
| DP-2, DP-138 (planer) | DR9 | nowy archetyp |
| DP-120, DP-125, DP-208 (W1) | DR10 | spis i `determinism` W1 |
| DP-147, DP-163 (owoce) | M4 | M3-11 |
| DP-146, DP-149 (kosodrzewina) | poza M3 | żaden krok tego planu nie dotyka kosodrzewiny |
| render i piksele (DP-1, 3, 4, 28, 37, 38, 42, 88, 89, 119), kalendarz (DP-20, 56, 58), karta wycinka (DP-9, 12, 148, 153), grupy M4, M5, M6, gametestów i pomiarów | odłożone | poza drzewami albo już opisane; pomiar dwiema sesjami (A/B nr 1 i 2) obejmie DP-39, 134, 145, 209 [Ź T §5]; DP-211 i DP-212 (fałszywe alarmy próbnika) przed A/B nr 1 |

Razem w M3: 17 wpisów blokujących i 26 „przy okazji” [Ź T §5], rozłożonych na kroki, bez osobnego kroku porządkowego.
