# M3: wydajność, gra i zakres (raport)

Stan: 2026-11-30, po PD1 (`docs/00` G.81: planowanie M3). Raport jest jednym z trzech raportów planu M3 (`docs/research/m3/`). Nie zmienia kodu i nie uruchamia przebiegów.

Oznaczenia: **[Ź]** liczba ze źródła (odsyłacz w nawiasie), **[S]** szacunek tego raportu. „Norma” to norma lasu PW-10: chunki na sekundę z C2ME w świecie bez jaskiń wobec bazy M2, próg ≥ 0,70 ×, cel 0,75 × (`docs/00` G.34, G.74, G.78). Miejsca pomiaru: `oak_hornbeam_1` (grąd), `fresh_pine_1` (bór świeży), `lowland_beech_1` (buczyna niżowa), `alder_carr_1` (ols), `upland_fir_1` (jedlina), `bog_woodland_1` (bór bagienny), `floodplain_1` (łęg wierzbowo-topolowy), `montane_spruce_1` (świerczyna), każde w REAL i GAMEPLAY, tryb N (`src/gametest/.../ForestPerformance.java`).

## 0. Wnioski w skrócie

1. **M3 zaczyna bez zapasu wydajności.** W czterech pomiarach (F7, FA10, OP1, OP2) trzy miejsca leżą stale na progu albo pod nim: GAMEPLAY `oak_hornbeam_1` (średnio ok. 0,69), REAL `lowland_beech_1` (ok. 0,70) i GAMEPLAY `alder_carr_1` (ok. 0,70–0,71) [S ze źródeł niżej]. Pomiar dwiema sesjami (G.78) zmniejszy rozrzut, ale tego niedoboru nie usunie. Plan M3 musi od razu rozstrzygnąć, co z tymi miejscami: krok optymalizacji na początku M3 albo jawne przyjęcie.
2. **Zastępstw M2 już nie ma.** Od F7 żaden biom moda nie ma drzew zastępczych M2 [Ź `docs/04` „Stan po F7”, `PlannerPalettesTest`]. Planer obejmuje wszystkie 18 typów lasu i drzewa poza lasem w obu typach świata. Norma już więc liczy planer we wszystkich lasach. W M3 koszt może wzrosnąć z trzech źródeł: nowych gatunków i podtypów w paletach lasów, które mierzymy; gęstszych drzewostanów (drugi wzór kandydatów, oddziały, uprawy w rzędach); drzew tam, gdzie dziś ich nie ma (pola trybu D, nieleśne biomy wanilii w W1).
3. **Prosta reguła:** każdy dodatkowy 1 ms na chunk w FEATURES albo LIGHT obniża normę o ok. 0,03 [S]. Zapas do progu w najsłabszych miejscach wynosi 0–0,3 ms, więc kroki M3 nie mogą podnosić kosztu w lasach, które mierzymy, bez optymalizacji, która ten koszt zrównoważy.
4. **Każdy krok potrzebuje bramki kosztu, bo pełnych pomiarów A/B ma być mało.** Taką bramką jest `StandCostTest` (`costTest`, bez okna gry, ok. 20 min [Ź OP2: 2026-11-27 12:36–12:55]). Proponuję budżet na las: koszt planera na chunk nowego lasu nie większy niż w najdroższym lesie dziś, a w lasach pomiaru co najwyżej +2% [S]. Pełny A/B dwa razy w M3, każdy w dwóch sesjach.
5. **Miejsc pomiaru F7 nie wystarczy dla M3.** Brakuje etapów (`stages`) w lasach F1–F6, jakiegokolwiek pomiaru świata „Default + Polish Forests”, miejsca w trybie D i miejsc dla nowych lasów M3. Propozycje w §1.9.
6. **Gracz:** domyślny świat (tryb N) to w ok. 99% lądu las, a cztery lasy wycinka (grąd, bór świeży, bór mieszany, las mieszany) zajmują ok. 3/4 lądu [Ź `docs/m2/m2_biome_shares.csv`, liczone na lądzie]. Najczęściej widziane miejsca są więc tymi samymi, w których mierzymy normę. W trybie D pola zajmują ok. 48% lądu i stoją na nich prawie bez drzew; to najtańsza i bardzo widoczna luka.
7. **Tempo:** plan wycinka zakładał 18 kroków w 22–28 dni kalendarzowych [Ź `docs/00` G.1 PW-1]. Zrobiono 61 kroków w 46 dni (V0 2026-10-15 … PD1 2026-11-30) i ok. 56 rund poprawek [Ź `docs/04`]. Zakres urósł ok. 3,4 raza, głównie z próśb użytkownika po punktach kontrolnych. Realistycznie M3 zajmie 7–12, 14–24 albo 28–45 dni kalendarzowych, zależnie od zakresu (§4.3).
8. **Największe ryzyka zakresu:** dynamika lasu, pnie 2 × 2 i drzewa pomnikowe, pełne zestawy drewna każdego nowego gatunku, wejście w krajobrazy M5 (wsie, pola, Sudety) oraz kroki dodawane po każdym punkcie kontrolnym (§5.3).

---

## 1. Stan wydajności

### 1.1 Progi, które obowiązują

| Miara | Próg | Gdzie mierzona | Źródło |
|---|---|---|---|
| norma lasu: chunki na sekundę z C2ME, świat bez jaskiń | ≥ 0,70 × M2 (cel 0,75) | 16 miejsc, `-Pcaves=off -PloadOnly` | [Ź `docs/00` G.34, G.74, G.78] |
| strażnik z jaskiniami | REAL ≥ 0,40 ×, GAMEPLAY ≥ 0,55 ×; lasy górskie (`upland_fir`, `montane_spruce`) REAL ≥ 0,35 ×, GAMEPLAY ≥ 0,45 × | te same 16 miejsc z jaskiniami | [Ź G.34, CP-D.5 G.57] |
| FEATURES | ≤ 2,0 × M2 i ≤ 10 ms | 20 obszarów miejsc wycinka (`stages`) | [Ź G.34] |
| LIGHT | ≤ 1,75 × M2 i ≤ 12 ms | jak wyżej | [Ź G.34] |
| cały chunk | ≤ 48 ms | jak wyżej | [Ź PW-10, `docs/04` §0] |
| FPS z paczką | ≥ 0,8 × M2; przeloty nad okapem lasów F1–F6 tylko w raporcie | 32 przeloty, świat z jaskiniami | [Ź CP-D.5] |
| MSPT fauny | ≤ 0,05 ms na zwierzę i tick | sceny po 40 zwierząt | [Ź KFA-6, `docs/04` „Stan po FA10”] |
| FPS bez paczki | bez progu (0,30–0,39 × M2 przyjęte) | — | [Ź CP-B.3 G.16] |
| Tatry (KT-6) | tylko opis, M2 nie ma Tatr | 3 miejsca | [Ź CP-D.5] |

Progi liczy kod (`src/gametest/.../PerformanceThresholds.java`, test `PerformanceThresholdsTest`) [Ź „Projekt C2”].

### 1.2 Norma lasu bez jaskiń: cztery pomiary

Ilorazy median rund (REAL / GAMEPLAY). Pogrubione: pod 0,70.

| miejsce | F7 (2026-11-11) | FA10 (11-26) | OP1 (11-27) | OP2 (11-27, wolniejsza sesja) | najmniej z 4 [S] |
|---|---|---|---|---|---|
| `oak_hornbeam_1` | 0,714 / 0,719 | 0,756 / **0,692** | 0,715 / **0,677** | **0,698** / **0,672** | 0,698 / **0,672** |
| `fresh_pine_1` | 0,735 / 0,736 | 0,736 / 0,702 | 0,714 / 0,717 | 0,752 / **0,683** | 0,714 / **0,683** |
| `lowland_beech_1` | **0,698** / 0,712 | **0,691** / 0,754 | **0,681** / 0,722 | 0,720 / **0,686** | **0,681** / **0,686** |
| `alder_carr_1` | 0,755 / 0,729 | 0,790 / **0,697** | 0,741 / **0,698** | 0,717 / **0,696** | 0,717 / **0,696** |
| `upland_fir_1` | 0,743 / 0,744 | 0,741 / 0,754 | 0,719 / 0,749 | 0,714 / 0,713 | 0,714 / 0,713 |
| `bog_woodland_1` | 0,782 / 0,749 | 0,759 / 0,750 | 0,763 / 0,725 | 0,724 / 0,748 | 0,724 / 0,725 |
| `floodplain_1` | 0,747 / 0,724 | 0,715 / 0,705 | 0,714 / 0,719 | 0,730 / 0,711 | 0,714 / 0,705 |
| `montane_spruce_1` | 0,757 / 0,719 | 0,797 / 0,729 | 0,735 / 0,702 | 0,740 / **0,699** | 0,735 / **0,699** |
| min / mediana | 0,698 / 0,735 | 0,691 / 0,739 | 0,677 / 0,718 | 0,672 / 0,713 | |

Źródła: [Ź `docs/wycinek/f7/ab_f7.md` (powtórka z rundy 1 przeglądu), `docs/wycinek/v17/ab_v17.md`, `docs/wycinek/op1/ab_op1.md`, `docs/wycinek/op2/ab_op2.md`; `docs/04` „Stan po F7”, „Stan po FA10”, „Stan po OP1”, „Stan po OP2”].

Co z tego wynika:
- **Miejsca stale na progu albo pod nim** (pod 0,70 w co najmniej trzech z czterech pomiarów albo średnio ok. 0,70): GAMEPLAY `oak_hornbeam_1` (średnia z czterech ok. 0,690 [S]), REAL `lowland_beech_1` (ok. 0,698 [S]; w OP1 wszystkie 6 par rund 0,659–0,689 [Ź]), GAMEPLAY `alder_carr_1` (ok. 0,705 [S]). Średnie liczą różne buildy (F7 był o ok. 3% tańszy niż FA10 [Ź „Stan po FA10”]), więc to przybliżenie.
- **Pod progiem tylko w wolnej sesji OP2:** GAMEPLAY `fresh_pine_1`, `lowland_beech_1`, `montane_spruce_1`, REAL `oak_hornbeam_1`.
- **Zawsze ≥ 0,70:** REAL `fresh_pine_1`, `alder_carr_1`, `upland_fir_1`, `bog_woodland_1`, `floodplain_1`, `montane_spruce_1`, GAMEPLAY `upland_fir_1`, `bog_woodland_1`, `floodplain_1`.
- **Rozrzut sesji to ok. ±0,03 na miejsce** [Ź „Stan po OP2”, wariant (c)], a ilorazy pojedynczych par rund rozchodzą się jeszcze bardziej (GAMEPLAY `oak_hornbeam_1` w FA10: 0,568–0,733 [Ź `ab_v17.md`]). Zysk OP2 (ok. 3% FEATURES) zginął w rozrzucie sesji [Ź „Stan po OP2”].
- **Dryf kosztu:** od F7 do FA10 generacja zdrożała o ok. 3% (TT1–TT7, C1–C3, mrowiska), co obniżyło normę w miejscach GAMEPLAY o 0,02–0,03 [Ź „Stan po FA10”].

### 1.3 Strażnik z jaskiniami

| pomiar | REAL (min, miejsce) | GAMEPLAY (min, miejsce) | najbliżej progu |
|---|---|---|---|
| FA10 | 0,385 `upland_fir_1` (próg górski 0,35) | 0,461 `montane_spruce_1` (0,45); `floodplain_1` **0,543** (0,55) | `floodplain_1` FAIL |
| OP1 | 0,390 `upland_fir_1` | 0,451 `montane_spruce_1` (ze wszystkich przebiegów 0,447) | GAMEPLAY `montane_spruce_1`, DP-209 |
| OP2 | 0,391 `upland_fir_1`; REAL `fresh_pine_1` 0,416 (0,40) | 0,468 `montane_spruce_1` (0,461); `floodplain_1` 0,571 | 16 / 16 PASS |

[Ź `docs/04` „Stan po FA10”, „Stan po OP1”, „Stan po OP2”; `docs/00` G.72 B3-8.] Najwięcej kosztują tu jaskinie i biomy jaskiniowe wanilii: REAL 1,4–7,5 ms na chunk, GAMEPLAY 0,5–4,8 ms [Ź tamże]. W profilu F7 łaty sculku zajmowały 20,5% próbek, a cały drzewostan planera 6,8% [Ź „Stan po F7”]. Strażnik słabiej reaguje na zmiany drzew niż norma, ale trzy miejsca nie mają zapasu: GAMEPLAY `montane_spruce_1` (0,45), GAMEPLAY `floodplain_1` (0,55) i REAL `fresh_pine_1` (0,40).

### 1.4 Etapy (`stages`, 20 obszarów wycinka, bez jaskiń)

| etap | M2 | FA10 | OP2 | zapas do progu bezwzględnego |
|---|---|---|---|---|
| FEATURES | 4,34–5,74 ms | 6,42–8,62 ms (1,40–1,71 ×) | 6,56–8,70 ms (1,31–1,69 ×) | ok. 1,3 ms do 10 ms (GAMEPLAY D `oak_hornbeam_2`) |
| LIGHT | 6,34–7,48 ms | 8,51–10,02 ms (1,20–1,47 ×) | 8,49–10,01 ms | ok. 2 ms do 12 ms |
| cały chunk | 15,9–20,5 ms | 19,8–26,2 ms | 20,2–26,6 ms | ok. 21 ms do 48 ms |

[Ź `docs/wycinek/v17/ab_v17.md`, `docs/wycinek/op2/ab_op2.md`.] Progi etapów nie ograniczają M3. Ogranicza norma, a po niej próg FEATURES 10 ms. **Etapy mierzy się tylko w czterech lasach wycinka.** W lasach F1–F6 nikt ich nie mierzył (odstępstwo F7: „etapy tylko w miejscach wycinka” [Ź „Stan po F7”]). Czy buczyna, jedlina albo świerczyna mieszczą się w 10 ms FEATURES, nie wiadomo.

### 1.5 FPS z paczką

FA10: 20 z 20 przelotów z progiem w normie (najmniej 0,814 × nad okapem grądu GAMEPLAY, 0,815 × nad borem świeżym REAL); nad okapem lasów F1–F6 0,720–0,922 × (tylko raport); FPS bezwzględnie 1163–1562 [Ź „Stan po FA10”]. Spadek nad okapem bierze się z liści drzew planera: czas klatki rośnie o najwyżej 0,25 ms [Ź „Stan po F7”]. Z fauną FPS wynosi 0,917–0,997 × FPS bez fauny [Ź „Stan po FA10”]. Od FA10 kod renderu się nie zmienił (OP1, OP2, PD1 bez przelotów) [Ź „Stan po OP1”, „Stan po OP2”].

### 1.6 MSPT fauny

| pomiar | sarna | dzik | wiewiórka | sójka | żaba trawna | scena mieszana | warunki |
|---|---|---|---|---|---|---|---|
| FA10 (2 przebiegi) | 0,0145 | 0,0164 | 0,0080 | 0,0126 | 0,0432 | 0,0185 | spokojna maszyna |
| PD1 (1 przebieg kontrolny) | 0,0178 | 0,0202 | 0,0078 | 0,0152 | **0,0495** | 0,0215 | **działała druga praca** |

ms na zwierzę i tick, budżet 0,05 [Ź „Stan po FA10”, „Stan po PD1” przebieg 10]. Żaba jest najbliżej budżetu (99% w PD1). To tick żaby wanilii (mózg, ścieżki); mod dodaje tylko wariant [Ź „Stan po FA10”]. Pomiar PD1 szedł przy drugiej pracy, więc nie jest miarodajny. M3 nie zmienia fauny, ale nowe kształty pni i koron zmieniają ruch wiewiórki (wspinaczka po pniach, skoki) i grzędy sójki [Ź „Stan po FA5”, „Stan po FA6”], więc po krokach, które dodają gatunki, warto raz zmierzyć MSPT na spokojnej maszynie (§2.2).

### 1.7 Koszt drzewostanu planera wobec zastępstw M2

Baza M2 to świat z drzewami zastępczymi wanilii. Różnica FA10 − M2 w tych samych obszarach to więc koszt lasu moda (planer, liście gatunków, runo, martwe drewno, korzenie) [Ź `ab_v17.md`, obliczenie z tabel]:

| etap | FA10 − M2 na chunk (20 obszarów) |
|---|---|
| FEATURES | +1,95 … +3,30 ms (najwięcej grąd GAMEPLAY i REAL D) |
| LIGHT | +1,46 … +3,15 ms |
| cały chunk | +3,5 … +6,5 ms (1,20–1,39 ×) |

Udział samego planera:
- Profil OP1: `TreeShapePlan.plan` 21,9% FEATURES, terytoria 13,0%, wolne miejsca 8,7%, `Ecotone.provableTrees` 6,8%, razem ok. 50% FEATURES [Ź `docs/00` G.76]. Zapis bloków to ok. 12% drzewostanu (profil przed O1) [Ź G.17 O1-a].
- `StandCostTest` po OP2: plan drzewostanu 0,93–1,46 ms na chunk w ośmiu miejscach (przed OP2 1,09–1,66), z tego kształt drzewa ok. 73% [Ź „Projekt OP2”, tabela bramki]. Uprząż nie mierzy zapisu bloków ani sprawdzania podstaw pni.
- Szacunek: planer z zapisem kosztuje 1,6–4 ms na chunk w lasach wycinka, czyli ok. 7–18% całego chunka [S]. Do tego dochodzi część LIGHT, którą powodują bloki liści.

Wrażliwość normy:
- W miejscach pomiaru norma to w przybliżeniu odwrotność ilorazu czasu całego chunka (np. grąd REAL: chunk 1,386 × M2, norma 0,756; GAMEPLAY: 1,384 ×, norma 0,692 [Ź `ab_v17.md`]), z błędem ok. ±0,04 [S].
- Stąd: **+1 ms na chunk (FEATURES albo LIGHT) ≈ −0,03 normy** przy chunku ok. 22 ms [S]. Dryf +3% z FA10 dał −0,02 … −0,03 [Ź], co zgadza się z tą regułą.
- **+10% kosztu planera ≈ +0,2–0,4 ms ≈ −0,005 … −0,012 normy** [S]. Doświadczenie z OP2 mówi to samo w drugą stronę: −13% planera w teście kosztu dało ok. −3% FEATURES i ok. −1% całego chunka, czyli w rozrzucie sesji [Ź „Stan po OP2”].

### 1.8 Co się stanie z normą, gdy M3 rozszerzy drzewa

Poprawka do założenia zadania: planer nie zastępuje już zastępstw (wszystkie zniknęły w F7). Normę zmienią tylko zmiany w paletach i drzewostanach lasów pomiaru albo nowe miejsca pomiaru. Scenariusze [S]:

| scenariusz M3 | koszt w miejscach pomiaru | norma (miejsca stale na progu) | uwagi |
|---|---|---|---|
| A. nowe lasy i podtypy tylko poza 16 miejscami, koszt planera na las jak dziś | bez zmian | bez zmian: ok. 0,69–0,71 | nowe lasy nie są mierzone, dopóki nie dodamy miejsc (§1.9) |
| B. nowe gatunki w paletach grądu, borów i buczyny (10–20% drzew, kształty jak istniejące archetypy) | ±1% planera | ±0,005 | koszt zależy od archetypu, nie od gatunku |
| C. gęstsze drągowiny i młodniki (drugi wzór kandydatów, `docs/04` §1.2, R27), +20–30% drzew na ok. 15–25% powierzchni | +3–8% planera | −0,005 … −0,02 | więcej liści, więc rośnie też LIGHT |
| D. nowy drogi archetyp w częstym lesie (pnie 2 × 2, stare dęby i lipy o wielkich koronach, gęste wierzby głowiaste) | +10–25% planera tam, gdzie występuje | −0,01 … −0,03 | w 6–10 z 16 miejsc pod progiem; rzadkie drzewa pomnikowe (< 1 na kilka chunków) prawie nic nie kosztują średnio |
| E. drzewa na polach trybu D i w nieleśnych biomach W1 (0,1–2 drzewa na chunk) | w miejscach N bez zmian; na polach +0,05–0,8 ms na chunk | bez zmian (miejsca w trybie N) | drzewo dojrzałe kosztuje ok. 0,15–0,3 ms FEATURES (2–3,3 ms na 10–18 pni na chunk [Ź `ab_v17.md`, KF-1 „Stan po F7”]) |
| F. dynamika lasu (wzrost, sukcesja, wiatrołomy) | generacja bez zmian, za to koszt w czasie gry (tick serwera, aktualizacje bloków, przebudowa siatek) | nie dotyczy normy | nowy rodzaj kosztu bez progu; poza zakresem wycinka (M8 [Ź `docs/04` §1.2]) |

Wniosek: przy obecnym zapasie (0–0,01 w trzech miejscach) każdy z wariantów C i D łamie normę, jeśli nie towarzyszy mu optymalizacja. Wariant A łamie ją tylko przez nierozwiązany niedobór, który już jest.

### 1.9 Czy miejsca pomiaru F7 wystarczą

Dziś mamy 16 miejsc `load` i strażnika (8 lasów × 2 skale, tryb N), 20 obszarów `stages` (cztery lasy wycinka i transekt, oba tryby), 32 przeloty i 3 miejsca Tatr bez progu [Ź `ab_v17.md`, `ForestPerformance.java`]. Dla M3 to za mało:

| luka | dlaczego ważne | propozycja | koszt maszyny [S] |
|---|---|---|---|
| etapy tylko w lasach wycinka | FEATURES ≤ 10 ms w buczynie, jedlinie i świerczynie niesprawdzone | `stages` także w 6 miejscach `load` lasów F1–F6 (te same chunki co `load`) | +ok. 30% czasu `stages` w sesji |
| brak pomiaru świata „Default + Polish Forests” (W1) | baza M2 nie ma W1, więc dziś nie obowiązuje tam żaden próg | 2 miejsca W1 (`forest` → grąd, `old_growth_spruce_taiga` → świerczyna albo `dark_forest` → buczyna): `load` i `stages` wobec świata Default bez moda (ta sama paczka, to samo ziarno); na początek tylko raport, próg do decyzji | +ok. 30–40 min na sesję |
| brak miejsca w trybie D | M3 może dodać drzewa na polach i przy wsiach; M2 ma tryb D, więc można porównać | 1 miejsce `load` w mozaice pól i lasu w trybie D (najlepiej z nowymi zadrzewieniami) | +ok. 15–20 min |
| nowe lasy M3 | bez miejsca drogi las przejdzie niezauważony | każdy nowy las (podtyp, zespół): miejsce w `StandCostTest` (bez okna gry); las nowy, który zajmuje ponad ok. 1% lądu, albo najdroższy w teście kosztu: także `load` | test kosztu ok. 2 min na miejsce; `load` ok. 15 min na miejsce i sesję |
| lasy bez żadnego miejsca (bór suchy, wilgotny, bażynowy, mieszany, las mieszany, łęgi olszowe i wiązowe, buczyna karpacka, olszyna górska, kosodrzewina) | mało widoczne albo podobne do mierzonych | tylko `StandCostTest`, bez A/B | jak wyżej |
| FPS nowych lasów | liście nowych gatunków zmieniają render | przeloty nad okapem nowych lasów tylko w raporcie, z granicą czasu klatki (np. ≤ +0,5 ms wobec M2 w tej samej scenie, wariant z F7 [Ź „Stan po F7”]) | w ramach przelotów |

Starych 16 miejsc nie należy zmieniać: niosą historię F7 → OP2 i porównanie z M2.

### 1.10 Co musi być w planie, żeby M3 nie złamało progów

1. **Decyzja o długu na starcie** (do §0 planu M3). Trzy miejsca leżą stale na progu. Warianty:
   - (a) **OP3 na początku M3**, przed krokami, które dodają koszt: optymalizacja kształtu drzewa bez zmiany świata (`TreeShapePlan.columns`, `countLeaves`, `distances`, `hollowAt`; ok. 73% kosztu planera w teście), szac. +0,005–0,015 normy, 2–3 dni i A/B ok. 4 h [Ź G.72 B3-7 (b)]. Daje mały zapas na resztę M3.
   - (b) Przyjąć te trzy miejsca „na progu” z góry (jak G.78) i pilnować tylko, żeby M3 ich nie pogorszyło (bramka niżej).
   - (c) Optymalizacja, która zmienia świat, np. rzadsze próbkowanie runa (12,8% FEATURES) [Ź „Stan po OP1” B3-7 (c)]: wbrew zasadzie „świat bez zmian”, niezalecane.
   
   Niższej normy użytkownik nie chce (G.74), więc samo (b) niczego nie rozwiązuje, jeśli M3 doda koszt. Rekomendacja [S]: **(a), jeśli M3 obejmie scenariusz C albo D; w przeciwnym razie (b)**.
2. **Budżet na las i bramka kosztu w każdym kroku, który zmienia drzewostan:**
   - `StandCostTest` przed krokiem i po nim w tej samej sesji (wzór bramki OP2: ABBA, mediana ilorazów par rund) [Ź „Projekt OP2”];
   - w lasach pomiaru iloraz po / przed ≤ 1,02 albo optymalizacja w tym samym kroku [S];
   - nowy las: koszt planera na chunk ≤ najdroższego lasu dziś (REAL grąd 1,46 ms po OP2 [Ź]), a liście na chunk ≤ grąd (1000–1500 [Ź `docs/04` §8 R1]);
   - uprząż testu kosztu trzeba poszerzyć o nowe lasy i o zapis bloków (dziś go pomija, dlatego 13% w teście dało w grze tylko ok. 3% FEATURES [Ź „Stan po OP2”]).
3. **Pomiar wcześniej niż na końcu.** Pierwszy pełny A/B po pierwszym kroku, który zmienia lasy pomiaru albo dodaje nowe miejsca (§2.2), żeby dryf nie wyszedł dopiero przy punkcie kontrolnym, jak +3% od F7 do FA10.
4. **Gotowe warianty na porażkę.** OP3 (jeśli nie wszedł na start) i optymalizacja rysowania okapu dla FPS (ukrywanie wewnętrznych ścian liści, mniej czworokątów gałązek w oddali, +5–15% niepewne [Ź „Stan po F7”, FPS (b)]) jako kroki rezerwowe w harmonogramie, z dniami w planie skrócenia.
5. **Drogie rzeczy rzadko.** Pnie 2 × 2 i drzewa pomnikowe tylko jako rzadkie obiekty (średni koszt mały). Gęstsze drągowiny najpierw w teście kosztu, potem decyzja o gęstości.
6. **Dynamika lasu poza M3** albo tylko z osobnym progiem MSPT i przebudowy siatek. Dziś żadnego takiego progu nie ma (§5.3).

---

## 2. Plan pomiaru w M3

### 2.1 Metoda dwóch sesji (G.78)

Użytkownik zdecydował: w M3 normę mierzymy rundami z dwóch osobnych sesji, przy zamkniętych programach użytkownika, z tymi samymi progami [Ź `docs/00` G.78; wariant (c) z G.72 B3-7]. Do ustalenia w planie [S]:
- **Sesja:** 6 rund ABBA `load` (jak FA10, OP1, OP2), 4 rundy z jaskiniami, 4 rundy `stages`. To ok. 3,5–4 h maszyny [Ź OP1 32 przebiegi 23:38–03:07; OP2 12:56–17:00]; z nowymi miejscami z §1.9 ok. 4,5–5 h [S].
- **Dwie sesje w różnych porach** (np. noc i dzień następnego dnia) albo w dwóch nocach. Werdykt to mediana ilorazów wszystkich 12 par rund z obu sesji. Tabela podaje też mediany każdej sesji osobno [S].
- **Reguła rozbieżności** [S]: jeśli mediany sesji dla jakiegoś miejsca różnią się o więcej niż 0,03 (rozrzut sesji z OP2), robimy trzecią sesję tylko dla miejsc w pobliżu progu (0,68–0,72), bez powtórek „do skutku” (zasada FA10-h [Ź G.73]).
- **Progi bez zmian**, łącznie z CP-D.5. Narzędzia jak dotąd: `tools/dev/ab_tables.py` (rozszerzone o dwie sesje), `PerformanceThresholds`, test werdyktów kroku [Ź G.75 OP1-g, OP1-h].

### 2.2 Ile pełnych A/B (zasada z 2026-10-27: rzadko)

Pełne A/B robimy tylko w krokach, które wyraźnie zmieniają koszt, i raz zbiorczo przed punktem kontrolnym [Ź zasady pracy z 2026-10-27]. Propozycja dla M3 [S]:

| kiedy | co | maszyna |
|---|---|---|
| start M3 | tylko `StandCostTest` na kodzie PD1 (nowe miejsca uprzęży jako baza), bez A/B | ok. 0,5 h |
| każdy krok zmieniający drzewostan | bramka `StandCostTest` przed / po (ABBA) | ok. 0,5 h |
| OP3, jeśli wejdzie (§1.10) | bramka, potem A/B jak OP2 (jedna sesja wystarczy jako wynik kroku, norma i tak w dwóch sesjach niżej) | ok. 4 h |
| **A/B nr 1, w połowie M3** (po pierwszym kroku, który zmienia lasy pomiaru albo dodaje nowe miejsca) | dwie sesje: `load`, jaskinie, `stages` | ok. 8–10 h (dwie noce) |
| **A/B nr 2, zbiorczy przed końcowym punktem kontrolnym M3** | dwie sesje jak wyżej, do tego przeloty FPS (render zmienią liście nowych gatunków), MSPT fauny na spokojnej maszynie | ok. 10–12 h |
| pozostałe kroki | bez pomiarów czasu; najwyżej jeden szybki przebieg kontrolny `load` (1 sesja, 2 rundy, tylko raport), gdy krok może zmienić koszt | ok. 1 h |

Razem dwa pełne A/B, czyli cztery sesje (ok. 18–22 h maszyny), i kilka bramek. Dla porównania: w wycinku pełne A/B były w V10, O1, Z1, I1, O2, F7, FA10, OP1 i OP2 [Ź BRIEF].

### 2.3 Spokojna maszyna i gra użytkownika

- **Gra użytkownika ma pierwszeństwo.** Testy lagują mu grę (prośba o przerwę z 2026-11-14 [Ź HANDOFF, pamięć „tests-lag-user-game”]). Przed każdym przebiegiem idzie zapytanie strażnika gry. Jeśli gra działa, czekamy; jeśli wystartuje w trakcie, przebieg przerywamy (tylko procesy tego repozytorium) i powtarzamy. Sam launcher Epic albo Modrinth App nie blokuje [Ź zasady GRA UŻYTKOWNIKA, P-6 G.72].
- **Ile czekaliśmy:** FA10 417 s (na grę 0 s), OP1 918 s (0 s), OP2 2582 s (w tym ok. 2160 s Euro Truck Simulator 2), PD1 79 min (launcher WarThunder) [Ź „Stan po FA10”, „Stan po OP1”, „Stan po OP2”, „Stan po PD1”]. Na grę trzeba więc liczyć **0–1,5 h na sesję** [S].
- **Warunek ciszy** (sterownik z FA10): brak gry, brak obcej javy (druga praca, drugi klient), CPU < 20%, GPU ≤ 5% karty, 3 próbki co 20 s; próbnik w trakcie; przebiegi zakłócone idą do `disturbed/` i są powtarzane [Ź „Stan po FA10”]. **Do dopisania** [S]: emulator Androida i obciążające programy użytkownika (w OP2 emulator działał całą sesję i pochłaniał 0,2–0,3 rdzenia; `python -m mapgen` zajmował GPU w ok. 90%) [Ź „Stan po OP2”, G.77 OP2-j]. G.78 wymaga zamkniętych programów użytkownika, więc przed sesją warto go o to poprosić albo sprawdzić listę procesów.
- **Druga praca w innym katalogu:** dopóki trwa, nie mierzymy czasu, a testy idą z `-PtimingsReportOnly` [Ź zasady wycinka]. Pomiar MSPT w PD1 szedł przy drugiej pracy, więc trzeba go powtórzyć [Ź „Stan po PD1”].
- **Pora:** sesje A/B szły głównie nocą (FA10 23:06–08:34, OP1 23:38–03:07) [Ź]. Dwie sesje to dwie noce albo noc i dzień bez gry użytkownika.
- **Fałszywe alarmy próbnika** na własnym kliencie (DP-211) i `STALL` przy rozłączeniu (DP-212) kosztują powtórki [Ź G.77 OP2-m]. Warto je naprawić przed pierwszym A/B M3.

### 2.4 Worktree `pl-m2-baseline`

- **Rola:** jedyna baza A/B normy i strażnika: build M2 przy `858965f` z łatką uprzęży `migawki/m2-baseline-r1-harness.patch` [Ź G.73 FA10-f].
- **Zostaje przez całe M3** (G.78, G.81) [Ź]. Usunąć go wolno tylko za zgodą użytkownika (uwaga z 2026-11-24, ma pierwszeństwo przed CP-D.12 i G.62-i [Ź G.73 FA10-j]).
- **Kiedy pytać:** najwcześniej po A/B nr 2 i decyzjach końcowego punktu kontrolnego M3, i tylko jeśli żaden następny kamień (M4 doda runo, piętra i grzyby, czyli koszt w FEATURES) nie ma mierzyć normy wobec M2 [S]. Jeśli norma ma obowiązywać w M4, worktree powinien zostać.
- **Odbudowa po usunięciu:** z tagu `m2-baseline-r1` przez `git archive` i łatkę uprzęży (sprawdzona w FA10) [Ź]. Odbudowaną bazę trzeba porównać jedną sesją z liczbami M2 z ostatniego A/B, bo inny JDK albo inna paczka mogą przesunąć wynik bazy [S].
- **Baza M2 nie ma W1 ani Tatr.** Dla nich potrzebna osobna baza (świat Default bez moda) albo tylko opis (jak KT-6).

---

## 3. Gra

### 3.1 Co gracz widzi dziś

**Świat „Polska”, tryb N (domyślny, `agriculture: false` w obu presetach [Ź `world_preset/poland*.json`]).** Las zajmuje ok. 99% lądu (REAL 99,2%, GAMEPLAY 97,4%) [Ź `docs/m2/m2_biome_shares.csv`]. Udział lasów w lądzie (bez morza, zalewu, rzek i jezior, ok. 25% próbek), REAL / GAMEPLAY [S z tego CSV]:

| las | udział w lądzie | uwagi |
|---|---|---|
| grąd | ok. 31% / 30% | las wycinka, miejsce pomiaru |
| las mieszany | ok. 15% / 15% | las wycinka |
| bór świeży | ok. 15% / 13% | las wycinka, miejsce pomiaru |
| bór mieszany | ok. 14% / 13% | las wycinka |
| buczyna niżowa | ok. 5,6% / 5,2% | F1, miejsce pomiaru |
| łęgi (trzy typy) | ok. 6,0% / 8,3% | F2, F5 |
| jedlina wyżynna | ok. 3,5% / 2,0% | F3 |
| ols | ok. 3,2% / 2,6% | F2 |
| bór wilgotny, suchy, bażynowy, bagienny | ok. 3,3% / 6,3% | F4 |
| pozostałe (buczyna karpacka, olszyna górska, świerczyna, kosodrzewina) | ok. 1,5% / 1,2% | F3, F6 (w REAL rzadkie) |

CSV pochodzi z M2 (sprzed Tatr i TT7), więc liczby są przybliżone. Wszystkie te lasy mają od F1–F7 drzewa planera, skraje i mieszanie par; drzew wanilii w głębi jest 0 [Ź „Stan po F7”, KF-1]. **Cztery lasy wycinka to ok. 3/4 lądu, a wszystkie 18 lasów razem ok. 99%.**

**Tryb D (dzisiejsza Polska).** Las ok. 33% lądu (bory 54–57% lasu), pola ok. 48% lądu, łąki ok. 15% [Ź `m2_biome_shares_present_day.csv`, przeliczone na ląd]. Drzewa poza lasem z planera to łąki (0,1 drzewa na chunk), szpalery olszy i wierzby przy wodzie, olsze przy jeziorach i sosny wydmy szarej [Ź „Projekt F7”]. **Na polach drzew prawie nie ma**: nie ma zadrzewień śródpolnych, alei, wierzb przy rowach ani sadów przy wsiach (reguł takich drzew brak w paletach pól, [Ź „Projekt F7”]).

**Świat „Default + Polish Forests” (W1).** 11 lasów wanilii zastępuje dziś 8 lasów moda (grąd, las mieszany, buczyna niżowa, bór mieszany, bór świeży, świerczyna, buczyna karpacka, od F2 także ols) [Ź `VanillaForests.REPLACEMENTS`]. Wanilijne zostają dżungle, namorzyny, blady ogród, gaj wiśniowy, gaj i las „dappled” [Ź `VanillaForests.KEPT`]. Wanilijne drzewa zostają też we wszystkich biomach nieleśnych (równiny, łąki, sawanny, wzgórza), czyli tuż obok lasów moda stoją dęby i brzozy wanilii o innym stylu. Jaki to procent świata, nikt nie mierzył; do zmierzenia spisem `vanilla_forests` [S].

**Zastępstw M2 nie ma nigdzie** [Ź „Stan po F7”]. Jedyne bloki wanilii w drzewach moda to pełne kłody najgrubszych pni (`TreeTrunk.fullLog`, P2-c) [Ź tamże].

### 3.2 Czego użytkownik oczekuje

- **Nowa struktura lasu we wszystkich typach lasu** (G.36 U-4) [Ź]: zrobione w F1–F7. M3 to poszerzanie, nie zaczynanie od zera.
- **Bogata zawartość:** przy CP-D wybrał wszystkie cztery opcje (wiewiórka, sójka, pełne zestawy drewna, mrowiska) i zostawił wyroby dla 15 gatunków, a nie 6 (P-2) [Ź G.57 CP-D.2, G.79]. Można się więc spodziewać, że **każdy nowy gatunek ma mieć pełny zestaw drewna** (P2, FA7, FA8), sadzonki w trzech rozmiarach (S1) i zgodność z modami do ścinania (G1).
- **Zgodność z wanilią tam, gdzie to gra:** jaskinie i biomy jaskiniowe jak w wanilii, bez upraszczania kosztem świata (CP-C.4, G.34 (a′)); zwierzęta wanilii zostają (CP-D.3) [Ź].
- **Świat wanilii z polskimi lasami** (U-3) [Ź G.36]: W1 jest dla niego ważny, a dziś nie ma tam żadnego progu wydajności.
- **Wydajność bez obniżania normy:** odrzucił niższą normę (G.74), wybrał dwie optymalizacje bez zmiany świata (OP1, OP2), a na koniec przyjął wynik „na progu” z pomiarem dwiema sesjami w M3 (G.78) [Ź].

### 3.3 Co chwalił i co krytykował

| punkt | przyjęte albo chwalone | krytyka i prośby |
|---|---|---|
| CP-A (2026-10-16) | styl tekstur, cienki pień [Ź G.9] | tekstury za ostre → V1b, gładsze |
| CP-B (2026-10-25) | **wygląd lasu przyjęty** [Ź G.16] | ostra granica bór świeży → bór mieszany; jaskrawozielony pas drzew zastępczych M2 przy grądzie (→ Z1); po grze w 0.2.0-alpha.1: korzenie (I1), mody do ścinania (G1), cieńsza pokrywa nad skałą (K1) [Ź G.18]; opadające liście tylko jesienią [Ź G.23 wstęp]; FPS bez paczki przyjęty bez zmian (CP-B.3) |
| CP-C (2026-10-28) | — | drzewo z sadzonki daje 0 kłód → S1; zima za ciemna i zamknięta → Z2; brak jaskiń → J1, J2; wydajność na krawędzi → O2 [Ź G.26] |
| po 0.3.0-dev.1 (2026-11-02) | — | recenzje wizualne agentów nieskuteczne (przeoczały to, co zobaczył w grze) → bez recenzji wizualnych; pnie za grube → siekiera zwęża; świat wanilii; wszystkie typy lasu; Tatry [Ź G.36, pamięć „no-visual-reviews”] |
| CP-D (2026-11-15) | wszystkie drobne wybory G.27–G.56 [Ź G.57] | więcej luk w borze limbowym, rumosz turni, dwublokowe byliny, śnieg w W1 → C1–C3 |
| po wycinku (11-26 … 11-30) | wszystkie rekomendacje G.72 (G.79), PD1-m i PD1-n bez sprzeciwu (G.81) | niespełniona norma → OP1, OP2 |

Po 2026-11-02 w dokumentach nie ma nowych uwag z gry (CP-D.4: „uwagi z gry użytkownik zgłasza osobno” [Ź G.57]). Nie wiadomo, ile z 63 punktów zbiorczej listy [Ź `docs/wycinek/v17/do-sprawdzenia-w-grze.md`] i 34 list kroków [Ź `.dev-handoff/sprawdz/`, 1133 linie] faktycznie sprawdził.

### 3.4 Jak pracuje

- Gra w paczki deweloperskie `.mrpack` (dev.2 … dev.36 w 26 dni, ok. 1,3 paczki dziennie [Ź `.dev-handoff/sprawdz/INDEX.md`]) przez Modrinth App z zalecaną paczką optymalizacji [Ź `docs/02-wydajnosc.md`].
- Po każdym kroku dostaje listę „Do sprawdzenia w grze” z miejscami przez `/polishforests find …` (U-9) [Ź G.37].
- Chce decyzji tylko w dużych sprawach; drobne wybory przyjmujemy domyślnie i zbieramy w `docs/00` G (CP-A, BRIEF) [Ź G.9]. Prawie zawsze przyjmował rekomendację pierwszą (G.57, G.78, G.79) [Ź].
- Na tej samej maszynie gra w inne gry (Euro Truck Simulator 2, War Thunder) i prosi o przerwy („koniec pracy na dziś”, wznowienie „w niedzielę w nocy”) [Ź HANDOFF].
- Po każdym punkcie kontrolnym dodaje własne kroki (§4.2).

Wniosek dla planu [S]: listy „Do sprawdzenia w grze” powinny być krótkie (3–6 punktów na krok, najważniejsze na górze), a co kilka kroków przyda się zbiorcza lista na jeden wieczór gry. Pytania do punktów kontrolnych M3 najlepiej zebrać w jednym miejscu z rekomendacją, jak G.72.

---

## 4. Tempo

### 4.1 Plan i rzeczywistość wycinka

| | plan | rzeczywistość |
|---|---|---|
| kroki | V0–V17 (18) + CP-A … CP-D [Ź `docs/04` §3, §7] | 61 kroków z wpisem „Stan po” (V0–V13, V8, kroki C, F, TT, FA, OP, PD i dodane) [Ź `docs/04`] |
| czas | 31–42 dni pracy agentów, kalendarzowo 22–28 dni [Ź G.1 PW-1] | V0 2026-10-15 → CP-D 2026-11-15 (31 dni), FA10 2026-11-26 (42 dni), PD1 2026-11-30 (46 dni) |
| CP-B | 13.–17. dzień [Ź PW-1] | 2026-10-25, 11. dzień |
| CP-C | ok. 21. dzień | 2026-10-28, 14. dzień |
| CP-D | 22.–28. dzień | 2026-11-15, 31. dzień (do tego czasu 47 kroków zamiast 18) |
| rundy poprawek | — | 54 wpisy rund (w dwóch wpisach po dwie rundy), ok. 56 rund na 61 kroków; dwie rundy miało ok. 14 kroków (V2, V5, V6, V7, V9, V12, T7, J1, F1, F2, F7, FA8, FA9, OP1) [Ź nagłówki w `docs/04`] |
| dni bez commitów | — | ok. 17 z 46 (czekanie na decyzje, przerwy użytkownika, długie przebiegi) [Ź `git log`] |

### 4.2 Skąd się wziął rozrost

Kroki dodawane po punktach kontrolnych i rozmowach z użytkownikiem [Ź `docs/00` G.16, G.18, G.26, G.36, G.57, G.74–G.79]:
- po CP-B: O1, Z1, I1, G1, K1 (+5);
- po CP-C: S1, Z2, J1, J2, O2, T7, T8 (+7);
- po 0.3.0-dev.1 (G.36): L1, P1, P2, W1, F1–F7, TT1–TT7 (+18);
- po CP-D: C1–C3 i opcje O1–O4 (FA5–FA8) (+7);
- po FA10: OP1, OP2, PD1 (+3).

Tempo kroku wzrosło po rezygnacji z recenzji wizualnych (G.36): F1–F3 jednego dnia (2026-11-05), F4–F6 następnego, TT1–TT3 jednego dnia (2026-11-11), FA1–FA8 w 4 dni (11-16 … 11-19) [Ź daty „Stan po”]. Seria 7–8 kroków zajmuje 4–5 dni kalendarzowych, jeśli nie ma przerw. Kalendarz wydłużają: długie przebiegi (pełny `run-tests` 37–44 min, `slice` pełny ok. 67 min, spis `fauna` ok. 4,6 h, A/B 4–10 h [Ź BRIEF, „Stan po FA10”, „Stan po PD1”]), czekanie na decyzje (1–4 dni na punkt kontrolny) i przerwy użytkownika.

### 4.3 Szacunek czasu M3 [S]

| zakres | przykładowa treść | kroki | dni kalendarzowe |
|---|---|---|---|
| **wąski** | 3–6 brakujących gatunków w istniejących lasach (np. cis, dąb bezszypułkowy jako osobny gatunek, klon polny, osika), podtypy 3–4 najczęstszych lasów, zadrzewienia śródpolne i aleje w trybie D, drzewa nieleśnych biomów W1, nowe miejsca pomiaru, A/B ×2 | 8–12 | 7–12 |
| **średni** | jak wąski plus 10–15 nowych zespołów lub podtypów z kartą norm, 6–10 gatunków z pełnym zestawem drewna, sadzonkami i ścinką, pełna mapa drzewostanów (oddziały, zręby, uprawy w rzędach, gęstsze drągowiny), OP3 | 15–25 | 14–24 |
| **szeroki** | jak średni plus pnie 2 × 2 i drzewa pomnikowe, gatunki obce w trybie D, dynamika lasu albo lasy krajobrazów M5 (Sudety, wyżyny, wsie) | 30–40 | 28–45 i więcej |

Do każdego zakresu trzeba doliczyć rezerwę +30–50% na kroki dodane po punktach kontrolnych (w wycinku zakres urósł ok. 3,4 raza) oraz 1–4 dni czekania na każdy punkt kontrolny [S]. Plan skrócenia (wzór `docs/04` §7) powinien od początku wskazywać, co odpada pierwsze.

---

## 5. Kolejność z perspektywy gracza i ryzyka zakresu

### 5.1 Co gracz widzi najczęściej

1. **Grąd, bory i lasy mieszane w trybie N** (ok. 3/4 lądu). To tu poprawa jest najbardziej widoczna: większa różnorodność wewnątrz lasu (podtypy, domieszki gatunków, stare drzewa, struktura wieku). **To jednak te same lasy, w których mierzymy normę bez zapasu**, więc każda zmiana musi przejść bramkę kosztu (§1.10). Te dwa wymagania zderzają się najmocniej właśnie tutaj.
2. **Pola i łąki trybu D** (ok. 63% lądu w tym trybie). Zadrzewienia śródpolne, aleje przydrożne (lipa, klon, jesion), wierzby przy rowach, kępy na miedzach. Rzadkie drzewa (0,1–2 na chunk) są tanie (scenariusz E) i nie dotykają miejsc normy. Granica z M5 (wsie, sady, drogi) wymaga jasnego cięcia w planie.
3. **Nieleśne biomy W1** (równiny, łąki, wzgórza obok lasów moda). Wymiana wanilijnych dębów i brzóz na drzewa planera usuwa zgrzyt stylu na granicy, ale zmienia decyzję W1-a („biomy nieleśne zostają wanilijne”). Do decyzji przy CP-M3-0.
4. **Łęgi, olsy, buczyna, jedlina** (ok. 15–20% lądu). Mają już planer z F1–F6; M3 może pogłębić skład.

### 5.2 Wizytówki

Rzadkie i zapamiętywane, przy tym tanie, jeśli zostaną rzadkie [S]:
- **drzewa pomnikowe** (stare dęby i lipy o wielkich koronach, pnie 2 × 2; przeniesione do M3 w `docs/04` §1.2 [Ź]): 1 na wiele chunków, cel `find`;
- **las naturalny jak w Białowieży** (wydzielenia naturalne D9 już są [Ź G.1 PW-2]): stare drzewa, dużo martwego drewna, luki;
- **aleje przydrożne i wierzby głowiaste** w trybie D;
- **Tatry** są gotowe (TT1–TT7); w M3 najwyżej uzupełnienie gatunków.

### 5.3 Ryzyka zakresu

| ryzyko | jak się rozrasta | skutek | zabezpieczenie [S] |
|---|---|---|---|
| dynamika lasu (wzrost, sukcesja, wiatrołomy) | `docs/01` wymienia ją przy M3/M4, plan wycinka przy M8 [Ź `docs/01` „Stan po pionowym wycinku”, `docs/04` §1.2] | nowy koszt w czasie gry (tick, aktualizacje bloków, siatki), zapis, determinizm; brak progu | poza M3; jeśli wejdzie, to z progiem MSPT i przebudowy siatek |
| pełny zestaw dla każdego gatunku | P-2: 15 gatunków z wyrobami [Ź G.79]; FA7 dodał 105 bloków i 75 przedmiotów dla 15 drewien [Ź „Stan po FA7”] | rejestr rośnie (zamrożenie PW-11 pozwala dodawać), `checkArt`, łodzie, ścinka, sadzonki S1 | jeden wpis `WoodSet` na gatunek [Ź „Co uogólnić w M3”], zakres gatunków ustalony z góry w §0 |
| pnie 2 × 2 i drzewa pomnikowe | `docs/04` §1.2 → M3 [Ź] | koszt LIGHT i FEATURES, nowe modele pni, kolizje fauny | tylko rzadkie; najpierw test kosztu |
| pełna mapa drzewostanów (oddziały, zręby, uprawy w rzędach, gęstsze drągowiny) | `docs/04` §1.2 → M3, M8 [Ź] | scenariusz C: −0,005 … −0,02 normy | gęstość dobierana testem kosztu |
| krajobrazy M5 (wsie, pola, Sudety, wyżyny) | drzewa „wszędzie” wciągają teren i struktury | M3 staje się M5; złoty test terenu | M3 bez zmian terenu (jak wycinek); Sudety i wyżyny dopiero z M5 |
| gatunki obce i plantacje w trybie D | `alienSpecies` jest w ustawieniach świata [Ź `PolandSettings`]; plan wycinka: M8 | więcej gatunków, więcej kart | osobna decyzja w §0 |
| karta norm dla każdego nowego lasu | w krokach F wiele lasów zostało bez powierzchni karty (F3-s, F4-q, F5-q, F6) [Ź BRIEF] | odstępstwa i dodatkowe rundy | powierzchnie karty w kryterium kroku albo jawnie „z symulacji” |
| fauna na nowych drzewach | wiewiórka wspina się po pniach moda, sójka siada na koronach [Ź „Stan po FA5”, „Stan po FA6”] | utknięcia, MSPT | spis `fauna` tylko w krokach z nowymi kształtami pni; MSPT raz na spokojnej maszynie |
| lista „Do kroku porządkowego” | 185 otwartych wpisów po FA9, potem DP-203 … DP-212 [Ź „Stan po FA9”, „Stan po OP2”] | pokusa „przy okazji” | osobny krok porządkowy poza M3 albo wybrane wpisy jawnie w krokach M3 |
| kroki dodawane po punktach kontrolnych | +5, +7, +18, +7, +3 kroków w wycinku (§4.2) | kalendarz ×2–3 | rezerwa w harmonogramie, plan skrócenia od początku, mniej punktów kontrolnych z większą paczką pytań |
| czas testów | pełny zestaw urósł z 545 testów (F7) do 771 (OP2) [Ź „Stan po F7”, „Stan po OP2”]; każdy las dokłada spisy | dłuższe kroki, więcej czekania na grę użytkownika | mapa testów (`test_plan.py`), gametesty tylko obszarów zmiany |
| W1 bez progu | nowe drzewa w W1 bez porównania | regresja niezauważona | miejsca W1 z bazą Default (§1.9) |

### 5.4 Propozycje do §0 planu M3 (wydajność, gra, zakres)

| # | Sprawa | Rekomendacja [S] |
|---|---|---|
| M3-P1 | Trzy miejsca stale na progu (GAMEPLAY `oak_hornbeam_1`, REAL `lowland_beech_1`, GAMEPLAY `alder_carr_1`) | OP3 na początku M3, jeśli M3 obejmie gęstsze drzewostany albo drogie archetypy; inaczej przyjąć „na progu” z bramką „bez pogorszenia” |
| M3-P2 | Budżet na las i bramka `StandCostTest` w każdym kroku drzewostanu | tak: lasy pomiaru ≤ +2%, nowy las ≤ najdroższego dziś |
| M3-P3 | Nowe miejsca pomiaru (etapy F1–F6, W1 z bazą Default, tryb D, nowe lasy) | tak; W1 i tryb D na początek tylko raport |
| M3-P4 | Pełne A/B | dwa (w połowie i zbiorczo), każde w dwóch sesjach; werdykt z 12 par, trzecia sesja tylko przy rozbieżności > 0,03 |
| M3-P5 | FPS nad okapem nowych lasów | raport z granicą czasu klatki ≤ +0,5 ms wobec M2 w tej samej scenie |
| M3-P6 | Dynamika lasu | poza M3 |
| M3-P7 | `pl-m2-baseline` | zostaje do końca M3; o usunięcie zapytać po A/B nr 2, o ile M4 nie ma mierzyć normy wobec M2 |
| M3-P8 | Drzewa nieleśnych biomów W1 (zmiana W1-a) | do decyzji użytkownika (widoczne, ale zmienia wcześniejszy wybór) |
| M3-P9 | Granica z M5 w trybie D (pola, aleje, wsie) | drzewa pól i alei w M3, sady i zieleń wsi w M5 |

## Źródła

`docs/BRIEF.md`; `docs/02-wydajnosc.md`; `docs/00-decyzje-do-podjecia.md` G.1, G.9, G.16–G.18, G.26, G.34, G.36, G.37, G.57, G.72–G.81; `docs/04-pionowy-wycinek.md` §1.2, §7, §8, „Stan po F7”, „Stan po FA9” (akapit „Co uogólnić w M3, M4 i M6”), „Stan po FA10”, „Stan po OP1”, „Projekt OP2”, „Stan po OP2”, „Stan po PD1”, daty wpisów „Stan po”; `docs/wycinek/v17/ab_v17.md`; `docs/wycinek/op2/ab_op2.md`; `docs/wycinek/v17/do-sprawdzenia-w-grze.md`; `.dev-handoff/sprawdz/` (`INDEX.md` i listy kroków); `.dev-handoff/HANDOFF.md`; `docs/m2/m2_biome_shares.csv`, `m2_biome_shares_present_day.csv`; `docs/01-architektura.md` §8; kod: `ForestPerformance.java`, `PerformanceThresholds.java`, `VanillaForests.java`, `HabitatBiome.java`, `world_preset/poland*.json`; `git log`.
