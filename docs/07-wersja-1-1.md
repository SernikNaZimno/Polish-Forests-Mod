# Wersja 1.1.0. Plan wykonawczy

Data: 2026-12-09 (wersja 1, szkic do akceptacji). Status: **zaakceptowany 2026-12-09 (CP-1.1-0): V11-1 (a) pełny M3 do CP-M3-1, V11-2 (b) wszystkie biomy wanilii, reszta według rekomendacji; `docs/00` I.21; dopisane 2026-12-09: mięso, umiarkowana agresja dzików, opcja gleb w W1 — `docs/00` I.22, §2.5**. Prośba użytkownika: „zaplanuj wersję 1.1.0” (2026-12-09, w trakcie przepływu `Release` dla 1.0.0). Plan stoi na `docs/05` (kroki DR2, DR3, DR4, A/B nr 1, DR-R, CP-M3-1), `docs/06` §2.2 (zakres 1.1) i `docs/00` I.14 (CP1-b: „1.0 teraz, reszta w 1.1”, pełna podmiana drzew wanilii jako **pierwszy krok** 1.1). Silnik torów i reguły pracy jak w tygodniu 1.0 (`docs/06` §3, §5, §8), chyba że niżej napisano inaczej.

Skróty: **W1** = świat „Default + Polish Forests”; **DR4R** = reszta DR4 (krok tego planu); **Dbb** = dąb bezszypułkowy; **[S]** = szacunek; **[Ź]** = źródło.

## 0. Decyzje dla użytkownika

### 0.1 Decyzje do CP-1.1-0

| # | Sprawa | Warianty | Rekomendacja |
|---|---|---|---|
| **V11-1** | Zakres 1.1 | (a) **pełny M3 do CP-M3-1**: DR4R (drzewa moda we wszystkich biomach wanilii z drzewami + 10 brakujących lasów w W1), DR2 (osika, Dbb), DR3 (zręby, uprawy, młodniki), A/B nr 1, CP-M3-1, DR-R według reguły `docs/05` §5.3. Ok. 10–14 dni kalendarzowych [S]. (b) **szybkie 1.1**: tylko DR4R (+ poprawki 1.0.x), wydanie po ok. 4–6 dniach; DR2, DR3 i A/B nr 1 w 1.2 (dalsze numery przesuwają się o jeden). (c) pełny M3 do CP-M3-1 plus DR5 (grusza, czereśnia): ok. 13–18 dni | **(a)**. To zakres z `docs/06` §2.2; DR4R idzie pierwszy, więc to, o co prosiłeś (CP1-b), jest gotowe po ok. 2–3 dniach i trafia na pierwszą paczkę dev. Wariant (b) ma sens, jeśli chcesz szybko pokazać graczom poprawkę W1 |
| **V11-2** | Które biomy wanilii dostają drzewa moda (CP1-b) | (a) **wszystkie biomy klimatu umiarkowanego i chłodnego z drzewami wanilii**: poza dzisiejszymi lasami i otwartym terenem z DR4-lite także `snowy_plains`, `windswept_hills`, `windswept_gravelly_hills` i `wooded_badlands` (dęby na płaskowyżu) [S: lista do potwierdzenia spisem]; zostają wanilijne biomy tropikalne i „baśniowe”: dżungle, namorzyny, sawanny (akacje), gaj wiśniowy, blady ogród, `dappled_forest`. (b) **wszystko**: także dżungle, sawanny, gaj wiśniowy, blady ogród i `dappled_forest` dostają drzewa moda albo tracą drzewa (W1 bez żadnego drzewa wanilii). (c) jak (a), ale `dappled_forest` (jesienny las topolowy 26.3) też zamieniony na las moda | **(a)**. Drzewa moda to gatunki Polski; dżungla z sosnami i dębami albo sawanna z brzozami wyglądałaby gorzej niż oryginał. Lista „klimat umiarkowany” powstaje ze spisu cech drzew wanilii w kroku (etap 1 DR4R), więc ostateczne nazwy biomów wpiszemy do `docs/00` jako drobne wybory |
| **V11-3** | Gdzie w W1 pojawiają się brakujące lasy | (a) **typ siedliskowy z map wanilii** (`docs/05` DR4): wysokość, klimat kolumny, odległość od rzek wanilii; bory suche na piaszczystych wyżynach i przy plażach, bór bagienny i łęgi przy wodzie, jedlina i olszyna górska w górach, kosodrzewina nad granicą lasu. Wymaga zastąpienia części biomów nieleśnych wanilii (np. część `windswept_hills` → jedlina, `stony_peaks`/`snowy_slopes` przy granicy lasu → kosodrzewina). (b) bez zmiany biomów nieleśnych: brakujące lasy tylko jako odmiany istniejących zamienników (np. `old_growth_pine_taiga` raz bór świeży, raz suchy) — prościej, ale kosodrzewiny i łęgów nad rzekami nie będzie | **(a)**. Teren W1 zostaje bez zmian (zmienia się tylko biom i drzewa), co pilnuje okno W1 w `determinism` |
| **V11-4** | Wydanie pośrednie 1.0.1 | (a) **tylko na zgłoszenia**: jeśli gracze zgłoszą błąd w 1.0.0, robimy 1.0.1 z gałęzi `release/1.0.0` (bez zmian generacji); drobiazgi znane dziś (§2.3) idą do 1.1. (b) 1.0.1 od razu po ok. 1–2 dniach z drobiazgami z §2.3 (cienkie leżące pnie, nowsze Serene Seasons i Snow Under Trees 1.7.1). (c) bez 1.0.x do 1.1 | **(a)** |

### 0.2 Decyzje domyślne (do potwierdzenia przy CP-M3-1, chyba że napisano inaczej)

| # | Sprawa | Domyślnie |
|---|---|---|
| V11-d1 | Stare światy | Jak V1-d1: teren bez zmian, szew drzewostanu w nowych chunkach starych światów; w W1 dodatkowo szew zmienionych biomów (stare chunki zostają z drzewami wanilii). Zdanie w CHANGELOG |
| V11-d2 | Rejestr | Tylko dopisane identyfikatory (PW-11): osika i Dbb dostają nowe bloki na końcu `ModBlocks` (ok. +24 [Ź `docs/05` DR2]), nowe biomy siedlisk tylko jako dopisane; `RegistrySnapshotTest` z opisem różnic |
| V11-d3 | Sole i stałe | Nowe sole `feature.stand.aspen_clone`, `feature.stand.young`, `feature.stand.thicket` (z `docs/05`), dla DR4R nowe sole z przedrostkiem `vanilla_forests.`; żadna istniejąca sól ani kolejność stałych się nie zmienia |
| V11-d4 | Worktree | Istniejące `pl-v1-w1`, `pl-v1-hg`, `pl-v1-wy` używane dalej (nowe gałęzie `v11/*` od `main`), plus jedno nowe `pl-v11-dr` (ok. 0,5 GB). Usunięcie czegokolwiek tylko za osobną zgodą |
| V11-d5 | Reżim testów | Lekki reżim V1-3 (a) jak w tygodniu 1.0, ale z **pełnym spisem fauny raz** przed CP-M3-1 (nowe kształty drzew: wiewiórka na osice i młodnikach) |
| V11-d6 | Wieczór gry | Jeden wieczór (CP-M3-1) na paczce `1.1.0-rc.1`, lista ≤ 10 punktów; wcześniej paczki dev po DR4R i po DR2 bez obowiązku gry |
| V11-d7 | Port Rust | Port w sesji „port do Rust pod Horizon” trzyma się semantyki 1.0 (złote hasze z Javy 1.0). Po wydaniu 1.1 port dogania zmiany generacji osobno; 1.1 nie czeka na port i port nie blokuje 1.1. Testy Rust nie mogą biec w czasie pomiarów w ciszy (strażnik, §5.3) |

## 1. Cel i definicja „1.1 gotowe”

**Cel:** w świecie W1 gracz nie widzi drzew wanilii w biomach klimatu umiarkowanego i spotyka wszystkie 18 typów lasu moda; w świecie „Polska” las gospodarczy ma zręby, uprawy w rzędach i młodniki, a jesienią czerwone kępy osik; wydajność potwierdza A/B nr 1.

| # | Warunek | Dowód |
|---|---|---|
| G11-1 | DR4R, DR2, DR3 zamknięte (KD-1 … KD-8 z `docs/05`), każdy jako zamknięty krok, nie WIP | „Stan po …” w `docs/05` |
| G11-2 | W1: 0 bloków drewna wanilii jako pni drzew w biomach z listy V11-2 poza strukturami; każdy z 18 lasów osiągalny przez `find biome` w W1 dla ziarna testowego | `vanilla_forests`, spis otwartego terenu |
| G11-3 | Teren okna W1 bez różnic wobec referencji 1.0 (P6-f), poza świadomie zastąpionymi biomami (tylko biom i dekoracja); „Polska” zmienia się tylko w wydzieleniach gospodarczych (DR3) i domieszkach (DR2) | `determinism` z oknem W1 i trybem KF-3 |
| G11-4 | A/B nr 1 wykonane, werdykt według `docs/05` §5.3–5.4; DR-R wykonany, jeśli reguła go włącza | `docs/wycinek/…/ab_*.md`, `PerformanceThresholdsTest` |
| G11-5 | Pełny `run-tests test`, `checkDatagen`, `checkArt`, `checkSound` PASS na commicie RC; `RegistrySnapshotTest` tylko z dopisanymi wierszami | wyniki partii |
| G11-6 | Wieczór gry CP-M3-1 i decyzje z niego zapisane w `docs/00` | `docs/00` |
| G11-6b | Mięso: 6 nowych przedmiotów (surowe i pieczone) z łupu dorosłych zwierząt; dzik zadaje obrażenia tylko według §2.5 (0 na *Peaceful*, 0 bez prowokacji poza lochą przy młodych); W1 z opcją gleb: teren bez zmian, inne tylko bloki powierzchni i podglebia; z opcją wyłączoną świat W1 identyczny jak bez W1S | JUnit, gametest `fauna`, `determinism` z oknem W1 w obu ustawieniach opcji |
| G11-7 | Materiały: `CHANGELOG.md` `## [1.1.0]` (z „Changes since 1.0.0” i znanymi problemami), opis Modrinth z nowymi liczbami, `release.yml` bez zmian albo z opisanymi | `git diff` |
| G11-8 | Zgoda użytkownika na publikację (CP-1.1-1) w `docs/00`; `Release` uruchamia użytkownik z gałęzi `release/1.1.0` | `docs/00`, tag `v1.1.0` |

## 2. Zakres

### 2.1 Kroki 1.1

| Krok | Treść | Dni pracy [S] | Tier |
|---|---|---|---|
| **DR4R** (CP1-b) | Etap 1: spis cech drzew wanilii we wszystkich biomach W1 (V11-2 b: **żaden biom W1 nie sadzi drzew wanilii**, także dżungle, namorzyny, sawanny, gaj wiśniowy, blady ogród i `dappled_forest`; dla każdego biomu drobny wybór w `docs/00`: drzewa moda jakiego typu albo brak drzew), filtr drzew wanilii rozszerzony z `trees_plains`, `trees_meadow`, `trees_grove` na cechy biomów z listy; drzewa planera w tych biomach (samotne, kępy, gaje według typu biomu). Etap 2: 10 brakujących lasów W1 (bór suchy, wilgotny, bagienny, bażynowy, łęg wierzbowo-topolowy, łęg jesionowo-olszowy, łęg wiązowo-jesionowy, jedlina, olszyna górska, kosodrzewina) przez typ siedliskowy z map wanilii (V11-3); zasięgi Dbb i modrzewia w W1 zależne od wysokości H (M3-11); przebieg kontrolny W1 | 2,5–3,5 (V11-2 b: +0,5) | high (mixiny, zmiana biomów W1) |
| **DR2** | Osika (`ASPEN`) z pełnym zestawem bloków, grupy klonalne; dąb bezszypułkowy (`SESSILE_OAK`); `SpeciesTraits`; usunięcie martwego kodu zastępstw M2 (M3-26) — według `docs/05` DR2 | 2–2,5 | high (nowe bloki, datagen) |
| **DR3** | Zręby, uprawy w rzędach, młodniki (12% wydzieleń gospodarczych) — według `docs/05` DR3 | 2,5–3,5 | high (wszystkie lasy gospodarcze) |
| **A/B nr 1** | Dwie sesje w nocy: `load` 6 rund ABBA, jaskinie 4, `stages` 4; przed nim poprawki próbnika DP-211 i DP-212 | 2 noce (ok. 9–10 h maszyny) | — |
| **DR-R** (warunkowo) | Szybszy kształt drzewa bez zmiany świata, gdy reguła `docs/05` §5.3 go włączy („najpewniej się włączy”) | 2–3 (+4 h) | high |
| **FA-M** (§2.5) | Mięso dzika, sarny i wiewiórki (surowe i pieczone), łup zwierząt, receptury | 0,5–1 | medium (nowe przedmioty) |
| **FA-A** (§2.5) | Umiarkowana agresja dzików (zmiana C6) | 1–1,5 | high (zachowanie SBL, gametest fauny) |
| **W1S** (§2.5) | Opcja „gleby moda” w świecie W1 | 1,5–2 | high (powierzchnia W1, nowa opcja świata) |
| **CP-M3-1** | Wieczór gry na `1.1.0-rc.1` | 1 wieczór + 1–4 dni czekania | — |

### 2.2 Kolejność i zależności

- **FA-M, potem FA-A** w torze HG po drobiazgach (oba dotykają `entity/*` i datagen fauny); **W1S po DR4R** w torze W1 (te same pliki `worldgen/vanilla/*`).

- **DR4R pierwszy** (prośba użytkownika, I.14) i równolegle **DR2**. Oba dopisują własne bloki na końcu `ModVegetation` i kluczy językowych (wzór toru W1 z 1.0); DR4R dotyka `worldgen/vanilla/*` i mixinów, DR2 `worldgen/tree/*`, `block/*`, `tools/art`.
- **DR3 po DR2** w tym samym torze: oba zmieniają `plan/TreeStandPlan` i `DeadwoodPlan`.
- **A/B nr 1 po scaleniu DR3 i DR4R** (pomiar musi widzieć pełny kod 1.1).
- **DR-R** zaraz po A/B nr 1, jeśli reguła go włącza; potem rc.1 i CP-M3-1.

### 2.3 Drobiazgi 1.0.x (tor HG, tylko gdy nie zmieniają generacji)

- Cienkie leżące pnie rysowane na środku bloku (kilka pikseli przerwy pod kłodą, uwaga recenzenta F2): opuszczenie kształtu leżącego `TrunkBlock` do podłoża.
- Serene Seasons ≥ 26.1.2.0.11 i Snow Under Trees 1.7.1 w paczce (F3-a), gdy wyjdą wersje dla 26.3.
- R-13: automatyczne otwarcie starego świata w kliencie RC (P5b nr 12, EXIT 1 bez wejścia gracza) — naprawa skryptu `r13.sh`, żeby kontrola starych światów działała przy 1.1. **Zrobione w RC2 inaczej:** zamiast skryptu jest test gry `old_world` (`docs/mapa-testow.md` pkt 12h), który sam zakłada światy w 1.0.0, otwiera je w 1.1 i porównuje. Trzy światy przeszły bez strat: bez paczki, z pełnym zestawem modów i w gotowej paczce `1.1.0-rc.1` (`docs/00` I.49 RC2-m, RC2-s, RC2-t).
- Strażnik gry: wykluczenie procesów z `.claude\worktrees` (testy Rust, P6-c) we wszystkich kopiach `game.ps1` i w szablonie silnika.
- DP-225, DP-226 (stare zapisy W1 bez `open_trees`, Y 319), DP-223 … DP-227 z listy „Do kroku porządkowego”.
- Serwer dedykowany: jeden przebieg startu i wejścia (R-17 nie był wykonany w 1.0).

### 2.4 Nie wchodzi do 1.1

DR5–DR9, A/B nr 2, CP-M3-2, opcje DR-O1 … DR-O3, Iris i shadery, ekran „Dostosuj” w W1, render z listy porządkowej, zmiana zakresu M4–M9. Numery 1.2+ według `docs/06` §2.2 (przy V11-1 b przesuwają się o jeden).

### 2.5 Dopisane przez użytkownika 2026-12-09 (decyzje domyślne do potwierdzenia przy CP-M3-1)

**FA-M, mięso.** Dziś zwierzęta moda nie mają łupu. Nowe przedmioty (dopisane na końcu rejestru, własne tekstury z `tools/art`, wpis w zakładce „Polish Forests”, `en_us` i `pl_pl`):

| Przedmiot | Głód / nasycenie [S, wzór wanilii] | Źródło |
|---|---|---|
| surowa dziczyzna z dzika (`raw_boar_meat`) / pieczona (`cooked_boar_meat`) | 3 / 1,8 → 8 / 12,8 (jak wieprzowina) | dorosły dzik: 1–3 (+1 za każdy poziom *Grabieży*) |
| surowa sarnina (`raw_venison`) / pieczona (`cooked_venison`) | 3 / 1,8 → 6 / 9,6 (jak baranina, pieczona) | dorosła sarna: 1–2 (+*Grabież*), skóra 0–1 |
| surowe mięso wiewiórki (`raw_squirrel`) / pieczone (`cooked_squirrel`) | 2 / 1,2 → 4 / 4,8 (mniej niż królik) | wiewiórka: 0–1 |

Młode (warchlaki, koźlęta) nic nie dają; zwierzę zabite w ogniu daje mięso pieczone. Pieczenie w piecu, wędzarni i na ognisku; mięso w tagu `minecraft:meat` (karmienie wilków); bez łupu z sójki i żaby (żaba to wanilia).

**FA-A, umiarkowana agresja dzików** (zastępuje C6 „bez obrażeń”, G.3 / `docs/04` §FA3):
- dzik jest **neutralny**: atakuje gracza, który go uderzył albo uderzył zwierzę z jego watahy (do 20 bloków); po 1–2 trafieniach albo po utracie połowy zdrowia ucieka z watahą jak dziś (od 1.1.0, decyzja z 26.12 w `docs/00` I.52: w obronie warchlaka jedno trafienie na dzika);
- **locha z warchlakami** (III–VI) dalej najpierw ostrzega pozorowaną szarżą; jeśli gracz po ostrzeżeniu podejdzie bliżej niż 2,5 bloku, szarżuje naprawdę (jedno trafienie, potem ucieczka);
- obrażenia: 3 (1,5 serca) na *Normal*, ze skalą trudności wanilii, 0 na *Peaceful*; szarża z odrzutem; odyńce samotne atakują tylko sprowokowane; bez atakowania innych zwierząt;
- nowa reguła gry `polishforests:boar_aggression` (domyślnie włączona; wyłączona = zachowanie 1.0);
- gametest `fauna`: ostrzeżenie bez obrażeń, prowokacja z obrażeniami, *Peaceful* 0, reguła wyłączona 0.

**W1S, opcja gleb w świecie „Default + Polish Forests”.** Dziś W1 kładzie glebę moda tylko jako wierzchni blok suchych kolumn lasów moda (bielica w borach, ściółka buczyny, mursz w olsie; `VanillaForestWorld`). Opcja rozszerza to na **pełny profil gleby moda** (wierzch i podglebie jak w świecie „Polska”: piaski pod borami, gliny i gleby brunatne pod grądem i buczyną, torf i mursz w olsach i borach bagiennych, mady w łęgach) we wszystkich kolumnach W1, które mają kod siedliska (lasy moda, otwarty teren z DR4-lite i DR4R). Kształt terenu bez zmian (zmieniają się tylko bloki do głębokości profilu), struktury wanilii nietknięte, biomy pustynne, śnieżne, morskie i górskie skały bez zmian.
- **Gdzie się włącza:** przycisk „Dostosuj” przy typie świata „Default + Polish Forests” z jednym przełącznikiem „Gleby moda” (pierwsza opcja tego ekranu; reszta „Dostosuj w W1” nadal po 1.1); zapis w danych świata jak opcje świata „Polska”.
- **Domyślnie:** włączona w nowych światach; stare światy W1 bez zmian (opcja wyłączona, bez szwu gleb).
- **Testy:** `determinism` okna W1 w obu ustawieniach (teren 0 różnic; z opcją wyłączoną dekoracja 0 różnic wobec referencji po DR4R), spis powierzchni W1 (udział gleb moda w kolumnach z kodem siedliska), `vanilla_forests`, JUnit zapisu opcji.

## 3. Tory pracy

| Tor | Kroki | Katalog, gałąź | Agenci naraz |
|---|---|---|---|
| **W1** | DR4R | `pl-v1-w1`, `v11/w1` | 2–3: wykonawca (Opus, high), 2 recenzentów (Opus, high), poprawki (Sonnet) |
| **DR** | DR2, potem DR3 | `pl-v11-dr` (nowy), `v11/dr` | 2–3 jak wyżej |
| **HG** | drobiazgi §2.3, FA-M, FA-A, potem poprawki z CP-M3-1 | `pl-v1-hg`, `v11/hg` | 1–2 (Opus medium, recenzent) |
| **WY** | CHANGELOG `[1.1.0]`, opis Modrinth, README, lista galerii, teksty `find stand clearcut/plantation/thicket` | `pl-v1-wy`, `v11/wy` | 1 (Sonnet) |
| **INT** | partie, przebiegi, A/B nr 1, paczki, `release/1.1.0` | `main` | 1–2 |

Szczyt: 8 agentów (MAXAGENTS jak w 1.0), jeden klient gry naraz, pomiary tylko w ciszy.

## 4. Harmonogram (wariant V11-1 a)

Dzień 0 = dzień akceptacji CP-1.1-0.

| Dzień [S] | W1 | DR | HG / WY | INT / maszyna |
|---|---|---|---|---|
| 0 | start DR4R (spis cech wanilii) | start DR2 etap 1 | HG drobiazgi, WY szkic | INT-0: gałęzie `v11/*`, worktree `pl-v11-dr`, strażnik z wykluczeniem `.claude\worktrees` |
| 1–2 | DR4R etap 1 → 2 | DR2 etap 1 → 2 | HG | partia Q1 (HG), referencje `determinism` z P6-f |
| 2–3 | DR4R zamknięty | DR2 zamknięty | WY | partia Q2: DR4R + DR2, **paczka dev 1** (W1 bez drzew wanilii, osika, Dbb) |
| 3–6 | W1S (opcja gleb) | DR3 etap 1 → 2 | HG: FA-M, FA-A | gametesty DR3, partia Q2b: W1S + FA-M + FA-A, paczka dev 2 |
| 6–7 | | DR3 zamknięty | | partia Q3: DR3, pełny spis fauny (noc) |
| 7–9 | | | | DP-211/DP-212, **A/B nr 1 (2 noce)** |
| 9–11 | | DR-R (jeśli reguła) | | partia Q4, **rc.1** |
| 11–14 | | | HG poprawki z wieczoru | **CP-M3-1** (wieczór gry), rc.2, CP-1.1-1, `release/1.1.0` |

Wydanie ok. 11–14 dni od akceptacji (bez DR-R ok. 9–11). Przy akceptacji 2026-12-09/10 to ok. 21–24 grudnia; jeśli wieczór gry wypadnie w święta, wydanie przesuwa się na koniec grudnia (bez skracania testów).

**Stop-lista** (gdy krok przekracza górny szacunek o > 30%): (1) DR3 bez młodników (zostają zręby i uprawy; młodniki do 1.2); (2) DR4R bez kosodrzewiny i łęgów (wymagają zmiany biomów nieleśnych), zostaje podmiana drzew we wszystkich biomach i 6 lasów przez odmiany zamienników; (3) DR2 bez grup klonalnych (osika pojedynczo). Nie skracamy: podmiany drzew wanilii (CP1-b), okna W1 w `determinism`, A/B nr 1.

## 5. Testy i pomiar

- Lekki reżim jak w 1.0 (V1-3 a) z mapą testów `test_plan.py`; krok zmieniający generację wszystkich lasów (DR3) idzie w partii sam.
- `determinism` w trybie KF-3 wobec referencji 1.0 (P6-f); okno W1 przed DR4R liczone na `main` (referencja „przed zmianą”).
- Bramka kosztu ABBA w każdym kroku drzewostanu (≤ 1,02, w DR3 ≤ 1,00), budżety nowych miejsc `StandCostTest` (uprawa, młodnik, zrąb) według `docs/05` §5.3.
- A/B nr 1 i ewentualny DR-R według `docs/05` §5.3–5.4; warunek ciszy obejmuje testy portu Rust (V11-d7).
- Karta norm: liczba ✗ nie wyższa niż 245 (stan 1.0), nowe kolumny DR3 bez ✗ w N1, N2, N10.
- R-13 (stare światy 1.0 → 1.1) testem `old_world` (§2.3): przeszło bez paczki i w gotowej paczce `1.1.0-rc.1`, na końcowej paczce jeszcze raz; R-14 cała paczka; R-17 serwer dedykowany.

## 6. Wykonanie

Maker `make_v11.py` na wzór `make_v1.py` (silnik torów, `laneStep`, `batch`, bramki, strażnik), z krokami DR4R, DR2, DR3, HG1, WY1, partiami Q1–Q4 i nocnym sterownikiem A/B na wzór `make_v1night.py` (nohup, bo agenci nie czekają godzinami). Ponowne uruchomienia zawsze przez regenerację makera, bez `resumeFromRunId` między turami użytkownika. Po każdej partii paczka dev i krótka lista w `.dev-handoff/sprawdz/`.

## 7. Ryzyka

| Ryzyko | Skutek | Odpowiedź |
|---|---|---|
| Zmiana biomów nieleśnych W1 rusza teren albo struktury wanilii | szwy, wsie bez drzew w złym miejscu | biom zmienia się tylko po wyliczeniu terenu (jak dziś zamienniki lasów); okno W1 w `determinism` i `vanilla_forests` pilnują terenu i struktur |
| DR-R włącza się na pewno (zapas G.78) | +2–3 dni | już w górnej granicy kalendarza |
| A/B nr 1 zakłócone (gra użytkownika, testy Rust, emulator) | powtórka nocy | strażnik z wykluczeniami, sesje tylko w nocy, poprawka próbnika DP-211 przed A/B |
| Święta: brak wieczoru gry | wydanie przesunięte | paczki dev bez obowiązku gry; rc.1 czeka na wieczór, nic nie publikujemy bez CP-1.1-1 |
| Kolizje w `ModVegetation` i plikach językowych (W1 i DR naraz) | konflikty scalania | własne bloki na końcu plików dla każdego toru (wzór 1.0) |

## Stan po partii Q2 (etap 1: scalenie 2026-12-10; etap 2: przebiegi, runda poprawek i zamknięcie 2026-12-10)

Baza partii: `d5861b8` (`main`, wydanie 1.0.0). Scalone (`git merge --no-ff`, kolejność ze zlecenia; końce gałęzi z propozycjami, `docs/00` I.27 Q2-a):

| Tor | Krok | Commit kodu | Scalony koniec | Propozycja | Stan w dokumentach |
|---|---|---|---|---|---|
| W1 | DR4R (drzewa moda we wszystkich biomach W1, 10 brakujących lasów) | `f5d177d` | `2ef2f85` | `docs/research/v11/tory/w1/DR4R.md` | `docs/05` „Stan po DR4R”, `docs/00` I.23, DP-228 … DP-234 |
| DR | DR2 (osika, dąb bezszypułkowy, `SpeciesTraits`) | `5729e1d` | `8a9ffa6` | `docs/research/v11/tory/dr/DR2.md` | `docs/05` „Stan po DR2”, `docs/00` I.24, DP-235 … DP-240 |
| HG | H1 (cienkie leżące pnie, DP-223/224/227, wersje paczki) | `d667f38` | `9ac65ed` | `docs/research/v11/tory/hg/H1.md` | `docs/00` I.25, DP-241 … DP-243 |
| HG | FA-M (mięso dzika, sarny i wiewiórki) | `123cea6` | `39b2b11` | `docs/research/v11/tory/hg/FAM.md` | `docs/00` I.26 |

Nie scalone (następna partia): FA-A (`v11/hg`), W1S (`v11/w1`).

**Zrobione w etapie 1 (INT):**

- Konflikty: `TreeStandFeature` (warunek DR4R bez bliźniaków M2 usuniętych w DR2), `ModLanguageProvider` (blok DR4-lite przeniesiony przez H1, blok osiki zostaje — DP-244). Kompilacja wszystkich zestawów źródeł zielona.
- `runDatagen` z pamięcią podręczną i bez niej — wynik identyczny (4844 pliki; +206 plików: bloki i przedmioty osiki i Dbb, 6 przedmiotów mięsa, 9 receptur i 9 osiągnięć, 3 tabele łupu zwierząt, tagi `#minecraft:meat`, `#c:foods/*`; zmienione tagi drewna i liści, paleta `tree_stand` z grupami i podziałem, języki); `checkDatagen` zielony.
- Migawka rejestru (`-PwriteRegistrySnapshot`, PW-11): **+57 linii, 0 usuniętych** (12 bloków osiki i Dbb z właściwościami, 10 przedmiotów bloków, 6 przedmiotów mięsa; bez nowych biomów i encji).
- `gradle.properties` / `build.gradle` (H1): Serene Seasons 26.1.2.0.12 (`ebrw0hDS`), Snow Under Trees 1.7.1 (`6F6foJH9`) w `-PfullPack`.
- JUnit (light): `StandDr2Test`, `StandPlanHashTest`, `ForestIsolationTest`, `SpeciesCompletenessTest`, `TreeWoodTest`, `RegistrySnapshotTest`, `MeatTest`, `LanguageParityTest`, `ModCreativeTabTest`, `VanillaTreeFeaturesTest`, `VanillaSitesTest`, `VanillaFeatureOrderTest`, `VanillaForestsTest`, `W1OpenLandPaletteTest`, `W1WindowsTest`, `ChunkHabitatsTest`, `LyingTrunkShapeTest`, `TrunkOutlineTest`, `SquirrelTrunkClearanceTest`, `SpeciesTraitsTest`, `SessileOakStepDr2Test`, `AspenStepDr2Test`, `MixinTargetsTest`, `SnowUnderTreesCompatTest`, `FaunaProfileTest` — 0 porażek (oczekiwane porażki torów zniknęły po datagenie i migawce).
- Mapa testów (`docs/mapa-testow.md` pkt 12c, `tools/dev/test_plan.py`): nowe klasy w obszarach `vanilla_world`, `stand`, `blocks`, `fauna`; `determinism -Pscales=w1 -Poptimization` (DP-233).

**Przebiegi etapu 2** (polecenia: `handoff/v11/INT/Q2/runs.md`): pełny `run-tests test`; `determinism` bez paczki i z C2ME w trybie KF-3 wobec referencji 1.0 (P6-f): teren 0 różnic, „Polska” zmienia się tylko w lasach z grupami osiki i podziałem dębów (strefa `S`), okna W1 tylko biom i dekoracja; `vanilla_forests` (0 drewna wanilii w każdym biomie W1, 18 lasów `find biome`); karta norm `slice -Psites=none` (✗ ≤ 245, bez nowych ✗ wobec DR1); zamówione gametesty (`slice` `samples`, `saplings`, `felling`, `deadwood`, `snow_under_trees -PfullPack`; `fauna -PfaunaOnly=squirrel`, `fauna`, `ui`); `checkArt`; bramka kosztu ABBA DR2 (≤ 1,02, slot quiet, tylko w nocy 23–8, inaczej `quiet-pending.md`). Po PASS: paczka dev 1 (§4).

**„Gotowe” partii Q2:** DR4R i DR2 zamknięte według `docs/05` (KD, „Ukończony, gdy”) z odstępstwami DR4R-m, DR4R-o; H1 i FA-M bez zmian generacji świata (teren i rejestr tylko z dopisami).

### Etap 2 (INT, 2026-12-10 02:13–10:47; noc dnia 1 planu, potem rano dnia 1)

**Wynik:** wszystkie cztery kroki **wchodzą** (DR4R, DR2, H1, FA-M); żadne scalenie nie cofnięte. Jedna runda poprawek na `main` (2 poprawki kodu gry i 3 poprawki testów, niżej). Bramka kosztu ABBA DR2 **odłożona do nocy** (otwarta, wpis w `quiet-pending.md`). Czekanie na grę użytkownika: **0 min** (strażnik nie wykrył gry przed żadnym przebiegiem ani w trakcie). Przebiegi 1–13 uruchomił uruchamiacz (`handoff/v11/INT/Q2/exits.log`), powtórki rundy poprawek INT (`fix.log`).

| Nr | Przebieg | Wynik | Liczby |
|---|---|---|---|
| 1 | `run-tests test` (kod `c58f0a3`) | FAIL → po poprawce PASS (nr 1b) | 877 testów, 6 pominiętych, 1 porażka: `SliceEqualityTest` — 3 reguły palety `tree_stand` (BMśw, LMśw, grąd) inne niż w pliku F1, wszystkie hasze chunków równe; 2361 s. `StandCensusVerdictTest`, `PerformanceThresholdsTest`, `GoldenTerrainTest`, `RegistrySnapshotTest` zielone |
| 1b | `run-tests test` (kod po rundzie poprawek) | **PASS** dwa razy | na `1985b7a` (drzewo `1a154f3826ec`): 877 testów, 6 pominiętych, 0 porażek, 2465 s; końcowy na `674655e` (drzewo `843f15e578a2`, potem tylko dokumenty): 877 / 6 / 0, 2483 s |
| 2 | `determinism` bez paczki, KF-3 + `-PdeterminismStepStands` wobec 1.0 (P6-f) | EXIT 1 (tylko reguła okien W1, poprawiona w teście) | teren **identyczny** we wszystkich 68 obszarach „Polski” i 4 dawnych oknach W1; dekoracja „Polski” różna **tylko w strefie `S`** (do 3044 z 16384 kolumn na obszar, poza `S` 0); okna W1: różnice tylko w strefach `F`/`W`/`f` (lasy moda 2 z 5, równiny/łąki/gaje 1541–5949, zasięg w lesie 270–3470), strefa `.` 0 — test liczył je regułą KD-3 (strefa `S`), której okna W1 nie mają; 5 nowych okien bez referencji (ostrzeżenie, DR4R-o). Stała kolejność 0 różnic, swobodna w J1-q. `plain.txt` = nowa referencja partii 1.1 (9 okien W1) |
| 3 | `determinism` z C2ME wobec 1.0 | EXIT 1 — **awaria startu** (blokująca, poprawiona) | `BiomeManagerMixin` nie nałożył się: C2ME `natives_math` robi `@Overwrite` na `BiomeManager.getBiome` z priorytetem 1100 (DP-233) → wyjątek przy wczytaniu świata z paczką optymalizacji |
| 3b | to samo po poprawce priorytetu | EXIT 1 — świat W1 z paczką: `MissingPaletteEntryException` w `VanillaForestWorld.writeSites` (blokujące, poprawione) | zFastNoise (paczka optymalizacji) wypełnia biomy sekcji w miejscu, a `writeSites` czytał biomy chunka w trakcie wypełniania |
| 3c | to samo po poprawce `writeSites` (wobec 1.0) | EXIT 1 tylko na porównaniu „okna nad gruntem” z referencją sprzed kroków | start i oba typy świata bez błędu; w tym samym zestawie modów stała kolejność 0 różnic (także 9 okien W1); porażki tylko „surface … columns differ (limit 32)” w obszarach strefy `S` i w oknach W1 — porównanie między zestawami modów nie zna stref kroku, więc z referencją sprzed DR2/DR4R zawsze padnie (błąd planu przebiegów, Q2-h). Offline wobec `plain.txt` z nr 2: okno nad gruntem najwyżej 10 kolumn (limit 32) |
| 3d | `determinism` z C2ME wobec `plain.txt` z nr 2 (ten sam kod) | EXIT 1 tylko na terenie nowego okna W1 `taiga` | okno nad gruntem wszędzie w limicie (bez porażek); teren 55 z 77 obszarów w tolerancji J1-q lub znanych obszarów (jak w 1.0), jedyna porażka: okno W1 `taiga` 2050 bloków w 443 kolumnach (inne jaskinie i warstwy wodonośne wanilii z C2ME, jak okno `plains` od P1; okno nowe w Q2, wcześniej bez referencji) → znany obszar `w1 taiga` (`674655e`, Q2-m) |
| 3e | to samo ze znanym obszarem `taiga` (kod `674655e`) | **PASS** (EXIT 0) | teren: 55 z 77 obszarów różni się, poza znanymi obszarami najwyżej 9 bloków (limit 16), znane: `lowland_beech` 3259, `montane_spruce` 23, `gray_alder` 16824, `w1 plains` 10883, `w1 taiga` 2050; okno nad gruntem najwyżej 10 kolumn na obszar (limit 32); stała kolejność 0 różnic w obu typach świata (9 okien W1) |
| 4 | `vanilla_forests` | **PASS** | `find biome` 18 z 18; 0 kłód wanilii jako pni we wszystkich 64 spisach (w tym otwarty teren: równina, łąka, gaj, sawanna, `snowy_plains`, `windswept_hills`, dżungla, gaj wiśniowy — 0 drewna wanilii; pnie planera w dżungli 13,4, w gaju wiśniowym 7,4 na chunk); DP-125 dla 8 lasów DR4a 30,0–64,2 (≥ 30); lasy siedliskowe 8,5 (kosodrzewina) – 51,5, jedlina 29,8 (raport, DR4R-m); raster odwrócony: teren 0, dekoracja 3,92% (≤ 5%); kontrola `farMod` po DP-223 bez porażki |
| 5 | karta norm `slice -Psites=none` | **PASS** | `table.py EXIT 0`: ✗ **245** (DR1 245), nowe ✗ **0**, znikłe 0, zmienione werdykty 7 z 11134; `N3.aspen` BMśw 0–4,79% ✓, LMśw 0–1,46% ✓; `X.sessile_oak_of_oaks` BMśw 60,6–89,8%, LMśw 18,9–72,2%, grąd 27–46% |
| 6 | `slice -Psites=samples` | **PASS** | EXIT 0; jedno ostrzeżenie „other light … sending again” (znane, światło tablicy po 1 ponowieniu) |
| 7 | `slice -Psites=saplings` | EXIT 1 (IO zapisu) → powtórka **PASS** | pierwsza: wszystkie ścinki zgodne, potem utknięcie zapisu świata przy zamykaniu (IO); powtórka z `-PgametestStall=120`: problemy 0; osika 6/13/5, Dbb 7/11/6 (mały/średni/duży z 24); kłody osika 1/6/17, Dbb 2/14/16 |
| 8 | `slice -Psites=felling -PtreeFelling=fallingtree` | EXIT 1 dwa razy (IO zapisu) — treść zgodna | obie próby: utknięcie IO (wątek `IO-Worker` w `pwrite` pliku regionu, dysk D: HDD); powtórka przeszła wszystkie 66 tablic, osika 2/18/25 i Dbb 1/24/56 kłód = oczekiwane, potem zawiesił się zapis świata przy zamykaniu (> 120 s). Ocena: treść PASS, porażka środowiska (DP-246) |
| 9 | `slice -Psites=deadwood` | **PASS** | `resting blocks in the world 10836 / 9831, unsupported 0`; leżące kłody 100% na gruncie |
| 10 | `ui` | **PASS** | zakładka 449 przedmiotów (P6: 433, +16); bez „Gave up” |
| 11 | `fauna` | TIMEOUT 80 min (kontrolny) | do przerwania: wszystkie próby żywe, utknięte 0; przebieg dłuższy o tablicę DR2 (DP-238, DP-245) |
| 12 | `fauna -PfaunaOnly=squirrel` | TIMEOUT 35 min (przewidziany, DP-238) — tablica PASS | tablica DR2: 12 wiewiórek żywych, utknięte 0, 198 próbek na pniach osiki |
| 13 | `slice -Psites=snow_under_trees` z całą paczką | **PASS** (już z poprawką priorytetu mixinu) | Serene Seasons 26.1.2.0.12, Snow Under Trees 1.7.1, C2ME 0.4.2-alpha.0.88; śnieg pod koronami 307, bloki moda zamienione w śnieg 0, hak odmówił 278223 razy; ostrzeżenia jak w P6 |
| 14 | `checkDatagen`, `checkArt` | nie powtarzane | runda poprawek nie zmienia datagenu ani `tools/art` |
| 15–16 | bramka kosztu ABBA DR2, przebieg W1 | **odłożone do nocy** | przebiegi `machine` trwały do rana; wpis „DR2 (partia Q2)” w `quiet-pending.md`. **Zamknięte (nr 15):** ABBA DR2 PASS w nocy N1 (zob. „Stan po nocy N1”); przebieg W1 (nr 16) nadal otwarty |

**Runda poprawek (commity na `main`):**

- `2cf6733` — `SliceEqualityTest` haszuje reguły palety bez `clones` i `split` (DR2), tak jak DR1 bez `compositions` i `admixture`; chunki planowane bez nich już od DR2 (`withoutDr1`).
- `a636803` — `BiomeManagerMixin` z priorytetem 1500 (Mixin wstrzykuje do metody scalonej przez inny mixin tylko z wyższym priorytetem; nadpisanie C2ME wciąż woła `BiomeResolver.getNoiseBiome`, więc owinięcie działa) — zamyka ryzyko DP-233; `DeterminismClientGameTest`: okna W1 przy fladze kroku oceniane regułą KF-3 (różnice tylko poza strefą `.`).
- `1985b7a` — `VanillaForestWorld.writeSites` czyta biomy źródła przed wypełnieniem (tablica 4 × 4 × wysokość w ćwiartkach); w wanilii wynik ten sam (sekcja podmieniana po wypełnieniu), z zFastNoise bez wyjątku palety.
- `674655e` — `TerrainBlocks.KNOWN_TERRAIN`: okno W1 `taiga` z C2ME (2050 bloków, Q2-m); `TerrainBlocksTest` sprawdza granicę.

**Ocena kroków:**

- **DR4R — zamknięty** (z odstępstwami DR4R-m, DR4R-o i Q2-h): `vanilla_forests` PASS (0 drewna wanilii, 18 lasów), `determinism` bez paczki — teren 0, okna W1 tylko `F`/`W`/`f`; z C2ME po poprawkach start bez błędu, kolejność stała 0 różnic, wobec przebiegu bez paczki tego samego kodu PASS (okno nad gruntem ≤ 10 kolumn, teren poza znanymi obszarami ≤ 9 bloków). Dwie usterki blokujące (start z C2ME, wyjątek palety z zFastNoise) poprawione w rundzie poprawek.
- **DR2 — zamknięty, bramka kosztu otwarta (noc):** teren 0, „Polska” zmienia się tylko w strefie `S`; karta ✗ 245, nowe 0; `saplings` (powtórka), `samples`, `felling` (treść), tablica wiewiórek PASS; ABBA ≤ 1,02 do zrobienia w nocy. **Zamknięte:** bramka PASS w nocy N1 (grąd 0,996, buczyna 1,048 z 1,02 w przedziale rund; „Stan po nocy N1”).
- **H1 — zamknięty:** `deadwood` unsupported 0, `snow_under_trees` z Serene Seasons .12 i Snow Under Trees 1.7.1 PASS, `vanilla_forests` z DP-223 PASS.
- **FA-M — zamknięty:** `ui` +16 przedmiotów (6 mięs), `MeatTest` w pełnym zestawie; zachowanie zwierząt bez zmian (próby `fauna` do limitu bez utkniętych).

**Odstępstwa:** przebieg z C2ME porównany ostatecznie z `plain.txt` tej samej partii, nie z referencją 1.0 (porównanie między zestawami modów nie zna stref kroku, Q2-h); `fauna` i `fauna -PfaunaOnly=squirrel` skończone limitem czasu (ocena z logu); `felling` bez czystego EXIT 0 (IO dysku, DP-246); powtórki `saplings` i `felling` z `-PgametestStall=120`. Kolejność przebiegów: część rundy poprawek (zmiana priorytetu mixinu i testu W1) weszła do drzewa w trakcie przebiegów 6–13 (bez wpływu na nie: priorytet działa tylko przy konflikcie z C2ME, test W1 tylko w `determinism`). INT przy starcie etapu 2 omyłkowo uruchomił drugą kopię przebiegu nr 2 (zatrzymana po 1 min; początek `q2_det_plain.log` i `q2_det_plain_latest.log` pochodzą z tej kopii, wynik i liczby z końca logu — z przebiegu uruchamiacza).

**Otwarte:** ~~bramka kosztu ABBA DR2 (noc, `quiet-pending.md`)~~ — zamknięta, PASS (noc N1, „Stan po nocy N1”); A/B W1 z lasami siedliskowymi (nr 1 1.1); DP-245, DP-246, DP-247 (`docs/04`); FA-A i W1S — następna partia.

## Stan po partii Q3 (2026-12-10: etap 1 scalenie, etap 2 ocena; W1S cofnięte)

Baza partii: `2475c13` (`main` po partii Q2). Scalone (`git merge --no-ff`, kolejność ze zlecenia; końce gałęzi z propozycjami, `docs/00` I.32 Q3-a):

| Tor | Krok | Commit kodu | Scalony koniec | Propozycja | Stan w dokumentach |
|---|---|---|---|---|---|
| W1 | W1S (opcja „Gleby moda” w świecie „Default + Polish Forests”) | `99ea056` | `e9de23b` | `docs/research/v11/tory/w1/W1S.md` | `docs/00` I.29, DP-248 … DP-254 |
| DR | DR3 (zręby, uprawy w rzędach, młodniki) | `bb96200` | `28883fd` | `docs/research/v11/tory/dr/DR3.md` | `docs/05` „Stan po DR3”, `docs/00` I.30, DP-255 … DP-262; DP-32 zamknięte |
| HG | FA-A (umiarkowana agresja dzików) | `8e91f36` | `2f87c32` | `docs/research/v11/tory/hg/FAA.md` | `docs/00` I.31, G.3 (C6) i `docs/04` §FA3 z adnotacją, DP-263 … DP-267 |

**W1S w skrócie:** opcja świata `W1Options` (pole `mod_soils` w kodeku źródła biomów, brak pola = wył., preset = wł.), ekran „Dostosuj” W1 z jednym przełącznikiem; przy opcji `VanillaForestWorld.soilProfiles` zastępuje do 8 bloków ciągłego luźnego gruntu wanilii od wierzchu profilem gleby moda (`W1Soils`: wierzch jak `soilTop`, pod nim osady podłoża — piasek, glina zwałowa, torf, mady, flisz) w kolumnach z kodem siedliska; teren, skały, jaskinie, budowle, pustynie, śnieg (także równiny śnieżne, runda 1) i plaże zostają wanilii; mieszanie gleb (Z10) obejmuje otwarty teren i drzewostany. Tor: `determinism -Pscales=w1 -Pmodes=w1_soils_off` wobec referencji DR4R 9/9 okien bez różnic; z opcją teren przed FEATURES 0 różnic w trzech kolejnościach; spis gleb `vanilla_forests -Psites=soils` PASS (udział gleb moda 84,0% z 29628 kolumn); `ui -Psites=w1` PASS.

**DR3 w skrócie:** 12% wydzieleń gospodarczych świata „Polska” w stadium młodym (3% zrąb, 4% uprawa, 5% młodnik; nowe stałe `AgeClass`, pola `feature.stand.young`, `feature.stand.thicket`, `feature.stand.young_draws`, `feature.plantation.rows`), reszta wydzieleń drzewo w drzewo bez zmian (izolacja przez pominięcie drzew planu przy zapisie); W1 bez stadiów. Szczegóły i liczby w `docs/05` „Stan po DR3”.

**FA-A w skrócie:** dzik neutralny; uderzenie gracza prowokuje uderzonego dorosłego dzika i do 3 obrońców watahy (≤ 20 bloków); 1–2 uderzenia po 3 obrażenia na *Normal* (skala trudności wanilii, 0 na *Peaceful*), odrzut 1,0, potem ucieczka z watahą; locha z warchlakami po ostrzeżeniu szarżuje naprawdę, gdy gracz podejdzie < 2,5 bloku; reguła `polishforests:boar_aggression` (domyślnie wł.; wył. = 1.0 poza hamowaniem lochy FAA-12); złość nie jest zapisywana. Tor: `fauna -Psites=aggression` PASS (przebieg 9 z 9), `BoarAggressionTest` 6/6.

**Zrobione w etapie 1 (INT):**

- Konflikt: `ModLanguageProvider` (blok `w1Options` W1S obok bloku osiki DR2; pusty komentarz DR4-lite usunięty, Q3-b). DR3 i FA-A bez konfliktów. Kompilacja wszystkich zestawów źródeł zielona.
- `build.gradle`: `-PdeterminismStepYoung` (strefa `Y` DR3, Q3-c).
- `runDatagen`: zmienione tylko `en_us.json` i `pl_pl.json` (+8 kluczy: `polishforests.w1_options.*` ×4, `polishforests.age.clearcut|plantation|thicket`, `gamerule.polishforests.boar_aggression`); `checkDatagen` zielony (4844 pliki).
- Migawka rejestru (`-PwriteRegistrySnapshot`, PW-11): **+1 linia, 0 usuniętych** (`gamerule polishforests:boar_aggression type=boolean default=true`); opcja gleb W1 to pole kodeka, DR3 nie dodaje bloków (Q3-d).
- JUnit (light, klasy z `test_plan.py 2475c13`): 48 klas, 270 testów, 0 porażek, 2 pominięte, 10 min 51 s — m.in. `RegistrySnapshotTest` (nowa migawka), `LanguageParityTest`, `ModCreativeTabTest`, `MeatTest`, `MixinTargetsTest`, `BoarAggressionTest`, `FaunaProfileTest`, `FaunaModelTest`, `FaunaBehaviourTest`, `W1SoilsTest`, `W1OptionsTest`, `DefaultPolishForestsPresetTest`, `VanillaForestsTest`, `VanillaSitesTest`, `VanillaFeatureOrderTest`, `VanillaTreeFeaturesTest`, `W1WindowsTest`, `W1OpenLandPaletteTest`, `SoilTest`, `YoungStandPlanTest`, `PlantationPlanTest`, `YoungStandTargetsTest`, `StandMapTest`, `StandStructureCensusTest`, `StandPlanHashTest`, `ChanceCeilingTest`, `ForestCompletenessTest`, `SpeciesCompletenessTest`, `StandDr2Test`, `SpeciesTraitsTest`, `ForestIsolationTest`, `StandCensusVerdictTest`, `StandCostTest`, `SliceEqualityTest`, `GoldenTerrainTest`, `GoldenTatraTest`, `TatraIsolationTest` (porażki torów z plików tylko INT — migawka, `src/main/generated` — zniknęły).
- Mapa testów (`docs/mapa-testow.md` pkt 12d, `tools/dev/test_plan.py`): nowe klasy w obszarach `vanilla_world` (`W1SoilsTest`, `W1OptionsTest`, `DefaultPolishForestsPresetTest`), `stand` (`YoungStandPlanTest`, `PlantationPlanTest`, `YoungStandTargetsTest`), `fauna` (`BoarAggressionTest`); gametesty `vanilla_forests -Psites=soils`, `ui -Psites=w1`, `slice -Psites=young`, `fauna -Psites=aggression`; `costTest -PstandCostSet=young`; ścieżki `client/screen/W1*`, `W1SoilCensus`, `YoungStandCensus`.
- Dokumenty: `docs/05` „Stan po DR3”, `docs/04` (DP-32 zamknięte, DP-16/31/131 z adnotacją, DP-248 … DP-267, adnotacja FA-A w §FA3), `docs/00` I.29 … I.32 i adnotacja C6 w G.3, BRIEF.

**Przebiegi etapu 2** (polecenia: `handoff/v11/INT/Q3/runs.md`, nr 1–15 machine, 16 machine nocą, 17–19 quiet nocą): pełny `run-tests test`; `determinism` bez paczki z `-Pmodes=w1_soils_off -PdeterminismStepZones -PdeterminismStepYoung` wobec referencji Q2 (teren 0, „Polska” tylko strefa `Y`, okna W1 0 różnic), z C2ME wobec przebiegu bez paczki tego samego kodu (Q2-h); okna W1 z opcją gleb bez referencji (nowa referencja W1) i z C2ME wobec niej; `vanilla_forests` (świat z opcją) i `vanilla_forests -Psites=soils`; `ui`; `slice -Psites=young`; karta wszystkich lasów z nowymi kolumnami (wobec karty Q2: 0 nowych ✗ poza kolumnami stadiów, ✗ ≤ 245; N1 zrębu — DP-262); `habitats`, `ecotones`, `vegetation`, `present_day`; fauna (`-Psites=aggression`, spis kontrolny, `-PfaunaOnly=squirrel`) i pełny spis fauny `-Psites=census,all` (V11-d5, ok. 4,6 h, w nocy); `checkArt`, `checkSound`; bramka ABBA DR3 ≤ 1,00, miejsca `-PstandCostSet=young`, `load` 1 sesja 2 rundy — tylko w nocy 23–8 (wpis „DR3 (partia Q3)” w `quiet-pending.md`; w dzień ocena z adnotacją „bramka kosztu odłożona do nocy”). Po PASS: paczka dev 2 (§4).

**„Gotowe” partii Q3:** DR3 zamknięty według `docs/05` (KD, „Ukończony, gdy”); W1S według §2.5 (teren 0 różnic, z opcją wyłączoną W1 0 różnic wobec referencji po DR4R, spis gleb, JUnit zapisu opcji); FA-A według §2.5 (ostrzeżenie bez obrażeń, prowokacja z obrażeniami, *Peaceful* 0, reguła wyłączona 0); rejestr tylko z dopisami.

**Otwarte z etapu 1:** bramka kosztu ABBA DR2 z partii Q2 (noc, przed DR3); W1S-a (sawanna jako wrzosowisko z piaskiem, równiny śnieżne — CP-M3-1); DR3-l (krzewy zastępcze w stadiach młodych); FAA-1 … FAA-12 do potwierdzenia przy CP-M3-1 (zwłaszcza najgorszy przypadek obrony watahy — DP-264).

### Etap 2 (INT, 2026-12-10 12:20–20:51; dzień 1 planu, wieczór bez gry użytkownika)

**Wynik:** **DR3 i FA-A wchodzą**, **W1S cofnięte** (`298c23c` = `git revert -m 1 95102c9`, usterka blokująca determinizmu, `docs/00` I.33 Q3-g, DP-270). Jedna runda poprawek na `main` (tylko testy i datagen, bez zmiany generacji świata: `6909458`). Bramka kosztu ABBA DR3, miejsca `-PstandCostSet=young`, `load` i pełny spis fauny **odłożone do nocy** (otwarte, wpis „DR3 (partia Q3)” w `quiet-pending.md`, razem z zaległą bramką DR2 z partii Q2). Czekanie na grę użytkownika: **0 min** (strażnik nie wykrył gry przed żadnym przebiegiem ani w trakcie; `waits.log` bez wpisów „user plays”). Przebiegi 1–15 i 20 uruchomił uruchamiacz na `d7d3f83` (`handoff/v11/INT/Q3/results.md`, `exits.log`), powtórki rundy poprawek INT (`q3fix_*`).

| Nr | Przebieg | Wynik | Liczby |
|---|---|---|---|
| 1 | `run-tests test` (kod `d7d3f83`) | **PASS** | 912 testów, 6 pominiętych, 0 porażek, 2611 s |
| 1b | `run-tests test` (kod po cofnięciu W1S i rundzie poprawek, `6909458`) | **PASS** | drzewo `d17fffb31117`: 904 testy (−8 testów W1S), 6 pominiętych, 0 porażek, 2561 s; m.in. `BoarAggressionTest`, `RegistrySnapshotTest`, `LanguageParityTest` (po datagenie bez kluczy W1S) zielone; potem tylko dokumenty |
| 2 | `determinism` bez paczki, `-Pmodes=w1_soils_off -PdeterminismStepZones -PdeterminismStepYoung` wobec referencji Q2 | **PASS** (55 min) | teren 0 różnic w 77 obszarach („Polska” + 9 okien W1); dekoracja „Polski” różna **tylko w strefie `Y`** (np. `natural 0`: 7907 z 14667 kolumn strefy), strefa `.` 0; okna W1 bez gleb 0 różnic. `determinism/plain.txt` = nowa referencja partii 1.1 (Q3-m) |
| 3 | `determinism -Pscales=w1` z glebami moda (W1S) | **FAIL — blokujące, W1S cofnięte** | teren 0 wszędzie; okno `plains`, kolejność stała: świat 2 ≠ świat 1 w 44 z 16384 kolumn (327 bloków, 0,17%; korony jesionów i wiązów, 10 grup przy granicach chunków), limit 0; kolejność swobodna `plains` 55, `snowy_slopes` 103, `taiga` 49, `jungle` 26, `river` 17, `meadow` 5 kolumn. Powtórka INT `q3fix_det_w1soils` (18:45): **ten sam wynik bit w bit** (44 kolumny, 327 bloków, rozkład grup „10 9 10 12 3 0 0 0”); pozostałe okna w kolejności stałej 0 |
| 4 | `determinism` z C2ME wobec nr 2 (Q2-h) | **PASS** (30 min) | teren w znanych obszarach `w1 plains` 10883 (granica 13059), `w1 taiga` 2050 (2460), poza nimi ≤ 4 bloki; okno nad gruntem ≤ 10 kolumn; bez błędów mixinu i palety |
| 5 | okna W1 z glebami z C2ME | PASS (bez znaczenia po cofnięciu W1S) | jak nr 4 |
| 6 | `vanilla_forests` | **PASS** | 0 kłód wanilii; DP-125 29,8–48,0; raster odwrócony: teren 0, dekoracja 3,92% (≤ 5%) |
| 7 | `vanilla_forests -Psites=soils` (W1S) | PASS w 3. próbie (bez znaczenia po cofnięciu) | dwie pierwsze: utknięcie zapisu świata > 120 s (IO, DP-246); 3. z `-PgametestStall=400`: 29628 kolumn, 84,0% z profilem moda |
| 8 | `ui` | **PASS** | cele stadiów: zrąb 198 m, uprawa 199 m, młodnik 313 m; zakładka 449 przedmiotów |
| 9 | `slice -Psites=young` | **PASS** | 0 problemów; bloki sadzonek 0 we wszystkich światach (ZM-7); uprawa 34,7–40,2 drzewka na chunk (zwarcie 9,8–20,3%), młodnik 47,8–51,0 (3–9 bloków, zwarcie 86,5–89,2%), zrąb 7,8–9,8 pniaka na chunk |
| 10 | karta norm `slice -Psites=none` | FAIL (test, poprawiony) | wobec karty Q2: ✗ 264 (Q2 245), nowe 33, znikłe 14; przyczyna: 6 powierzchni ze środkiem w stadium młodym (REAL `ash_alder_managed_2` młodnik; `montane_beech_managed_1/2`, `coastal_pine_managed_1` uprawa; GAME `oak_hornbeam_2`, `montane_beech_managed_1` uprawa) i dorosłe powierzchnie zachodzące na sąsiednie stadia (np. grąd m2 N1 5,86–6,84, buczyna karpacka uprawa N1 3,33) |
| 10b | karta po poprawce (`q3fix_card`, 31 min) | **EXIT 0; `table.py` EXIT 1 — 9 nowych ✗, ocena: drobne** (Q3-j) | ✗ **238** (Q2 245), znikłe 16, zmienione werdykty 135 z 11562; nowe ✗ w kolumnach stadiów 3: uprawa nadmorskiego boru REAL N i D `N1` 31,03 (40–48, DR3-l, DP-260), uprawa buczyny karpackiej GAME D `N1` 31,92; poza kolumnami stadiów 6 komórek na brzegu tolerancji (z ≈ lub ✓): grąd REAL D m2 (gosp) `N10.volume` 19,07 → 20,93, bór suchy REAL N gosp1 `N7.understory` 4,78 → 6,42, nadmorski bór REAL N i D nat1 `N1` 6,45 → 6,3, świerczyna górska GAME N i D gosp2 `N10.pieces` 0,61 → 0,7 (DP-271). Kolumny stadiów z symulacji: młodnik `N1` 51,26 i `N2.a1_height` 6,5 w normie (w 1. przebiegu 11,45 — powierzchnia zachodziła na drzewostan dorosły), uprawy `N1` 31,0–33,3 (tolerancja albo ✗), `N2.a1_height` 3,04–3,25 (tolerancja), zręby `N10.stumps` 8,05–10,09; 18 powierzchni z kolumnami innej klasy wieku w kwadracie |
| 11 | `habitats` | FAIL (test, poprawiony) | „Tree census off the palette > 20%”: buczyna karpacka 5,9 i nadmorski bór 3,8 pnia na chunk (obwiednia N1 6,4–19,2; KF-1 5,8 i 4,1) — miejsca spisu leżą w uprawach |
| 11b | `habitats` po poprawce (`q3fix_habitats`, 24 min) | **PASS** | buczyna karpacka 11,0 / 11,1 pnia na chunk (6039 / 4245 kolumn stadiów pominiętych), nadmorski bór 7,5 (6558), jedlina 13,0–13,2, bór suchy 7,1, łęg wiązowo-jesionowy 8,6; KF-1 buczyna 10,0, nadmorski 7,5; BIOMES 0,248–0,275 ms na chunk (limit 0,2 tylko raport, jak w Q2) |
| 12–14 | `ecotones`, `vegetation`, `present_day` | **PASS** | 27 ujęć, 0 „not found” (ujęć nie oceniano, G.36); `HABITAT_MISS` 0 z 7623; `present_day` EXIT 0 |
| 15a | `fauna -Psites=aggression` | FAIL (próby niestabilne, DP-268) | r1 uruchamiacza: „young of a sounder” ataki 2, uderzenia 0; r2: także „real charge” — locha nie stanęła |
| 15a′ | trzy powtórki INT z poprawkami ustawienia próby | EXIT 1 w każdej; **każda z 6 prób przeszła co najmniej raz** | `q3fix_aggression`: obrona watahy uderzenia 4 (20 → 8), prawdziwa szarża 1 uderzenie i ucieczka, odyniec, *Peaceful*, reguła wył. — PASS; ostrzeżenie 0 (gracz zatrzymany 10,6 bloku od lochy). r2 i r3: ostrzeżenie PASS (2,6 bloku, 0 obrażeń), odyniec PASS (r3: 2 uderzenia, 20 → 14), *Peaceful* i reguła wył. 0 ataków; „young of a sounder” — gracz 3–4 bloki nad obrońcami, uderzenia 0; „real charge” — gracz po podejściu 1 blok wyżej, szarża bez uderzenia (DP-269) |
| 15b | spis kontrolny `fauna` | TIMEOUT 100 min, ocena z logu | 0 `FAIL`, utknięte 0, REAL N i D skończone |
| 15c | `fauna -PfaunaOnly=squirrel` | TIMEOUT 35 min (przewidziany) — PASS z logu | 12 z 12 wiewiórek żywych, utknięte 0, 223 próbki na pniach osiki, 94,1% w drzewach |
| 16 | pełny spis fauny `-Psites=census,all` | **odłożony do nocy** | `quiet-pending.md`; w nocy N1 zabrakło czasu — **przeniesiony do partii Q4** („Stan po nocy N1”) |
| 17–19 | ABBA DR3, `-PstandCostSet=young`, `load` | **odłożone do nocy** (23–8) | „bramka kosztu odłożona do nocy”; wpis „DR3 (partia Q3)”. **Zamknięte w nocy N1:** ABBA PASS (słaby dowód w grądzie), `young` PASS, `load` 2 rundy (raport) — „Stan po nocy N1” |
| 20 | `checkArt`, `checkSound` | **PASS** | 254 tekstury |
| 21 | `runDatagen` po cofnięciu W1S (heavy) | **PASS** | zmienione tylko `en_us.json` / `pl_pl.json`: −4 klucze `polishforests.w1_options.*` (W1S nie dodawał linii rejestru, migawka bez zmian) |

**Cofnięcie W1S (`298c23c`):** okna W1 z glebami moda nie są powtarzalne w kolejności stałej (dwa takie same światy w jednym kliencie dają inne korony drzew w oknie `plains`), co łamie determinizm (próg blokujący). Tor przeszedł `determinism -Pscales=w1` na swojej bazie `2ef2f85` (bez DR2, H1, FA-M, poprawek Q2 i DR3), więc usterka wynika ze współdziałania z kodem po Q2; bez gleb (`w1_soils_off`) i w „Polsce” 0 różnic. Jedna runda poprawek nie wystarczyła na znalezienie przyczyny (podejrzane: `VanillaForestWorld.blendSoil` przy glebach zawsze idzie ścieżką `ChunkEcotones`, stan statyczny i wątkowy między światami — `ChunkEcotones.LAST`, `TreeStandFeature.noises`), więc zgodnie ze zleceniem cofnięte scalenie kroku. Cofnięte: `W1Options`, `W1Soils`, ekran „Dostosuj” W1, pole `mod_soils` kodeka i presetu, `SoilBlocks.at`, `SurfaceBuilder.soilProfile`, testy `W1SoilsTest`, `W1OptionsTest`, `W1SoilCensus` i zmiany W1S w gametestach; propozycja toru `docs/research/v11/tory/w1/W1S.md` przywrócona do historii (`6909458`), DP-248 … DP-254 z adnotacją. Tor W1 przed ponownym scaleniem: na gałęzi po scaleniu `main` cofnąć cofnięcie (`git revert 298c23c`), znaleźć przyczynę, potem INT: `determinism -Pscales=w1` (też z C2ME), `vanilla_forests -Psites=soils`, `ui -Psites=w1` (DP-270).

**Runda poprawek (`6909458`, tylko testy i datagen):**

- `NormsCensus.plot` — powierzchnia karty to kolumny jej klasy wieku: kolumny stadium młodego (inne stadium albo stara kępa) wychodzą z powierzchni dorosłej, a kolumny poza stadium z powierzchni stadium, i liczą się jak brzegi luki (jak kolumny nieleśne); w logu „N columns of the square in another age class (DR3)” (Q3-h).
- `HabitatsClientGameTest` — kolumny stadiów młodych (`YoungStandPlan.use ≠ OLD`) poza spisem pni lasów wycinka i KF-1, w raporcie ich liczba (Q3-i).
- `BoarTrials` — gracz i dziki prób na gruncie, do którego dzik dojdzie: `onGround` (stały blok pod stopami, nie pień, nie liście), `groundY` w krokach ostrzeżenia i podejścia, `walkableFrom` (prosta linia gruntu bez stopni > 1 blok, bez wody, 16 kierunków od otwartej strony) dla odyńca, watahy i lochy (Q3-l). Odyniec i ostrzeżenie stabilne, dwie próby dalej niestabilne (DP-268).
- Datagen bez kluczy W1S; `tools/dev/test_plan.py` i `docs/mapa-testow.md` pkt 12d bez klas, ścieżek i gametestów W1S.

**Ocena kroków:**

- **DR3 — zamknięty, bramka kosztu otwarta (noc):** teren 0, „Polska” zmienia się tylko w strefie `Y`, okna W1 0 różnic; z C2ME PASS; `slice -Psites=young` 0 problemów, bloki sadzonek 0; karta ✗ 238 (≤ 245), kolumny stadiów bez ✗ w N2 i N10, `N1` upraw poniżej 40 (DR3-l, DP-260 — odstępstwo do CP-M3-1); `habitats` po poprawce testu PASS; `ui`, `present_day`, `ecotones`, `vegetation`, `vanilla_forests` (W1 bez stadiów) PASS; wiewiórka bez utknięć. Odstępstwo: 6 nowych ✗ poza kolumnami stadiów na brzegu tolerancji (Q3-j, DP-271). **Bramka zamknięta:** ABBA DR3 PASS według reguły przedziału (§5.3), plan stadiów młodych 0,15–0,35 ms na chunk (≤ 1,46), `load` raport — „Stan po nocy N1”.
- **FA-A — wchodzi z otwartą próbą:** `BoarAggressionTest` zielony w pełnym zestawie (nr 1b); ostrzeżenie bez obrażeń, prowokacja z obrażeniami, obrona watahy, prawdziwa szarża, *Peaceful* 0, reguła wyłączona 0 — każde zachowanie potwierdzone co najmniej raz w powtórkach; porażki dotyczą ustawienia gracza na nierównym gruncie miejsca próby (DP-268) i ciosu przy graczu 1 blok wyżej (DP-269, mniej agresji, nie więcej) — oba drobne według progu przeglądu.
- **W1S — cofnięty** (wyżej).

**Odstępstwa:** W1S cofnięte (opcja gleb W1 nie wchodzi w Q3); karta z 6 nowymi ✗ poza kolumnami stadiów (kryterium etapu 1 „nowe ✗ poza kolumnami stadiów blokują DR3” złagodzone do progu przeglądu: wartości przy brzegu tolerancji, bez widocznej usterki — Q3-j); `fauna -Psites=aggression` bez EXIT 0 (ocena z treści trzech powtórek); spisy `fauna` i `-PfaunaOnly=squirrel` skończone limitem czasu (ocena z logu, jak w Q2); karta i `habitats` po poprawce testów powtórzone z `-PgametestStall=180`; paczka dev 2 nie zbudowana (W1S cofnięte, bramka kosztu DR3 otwarta).

**Otwarte:** ~~bramki kosztu ABBA DR2 (Q2) i DR3, miejsca `-PstandCostSet=young`, `load`~~ — zamknięte w nocy N1 (PASS, „Stan po nocy N1”); pełny spis fauny przeniesiony do partii Q4; W1S do ponownego scalenia po poprawce toru W1 (DP-270); DP-268, DP-269 (FA-A), DP-271 (karta), DP-260 (gęstość upraw) do CP-M3-1; paczka dev 2.

## Stan po nocy N1 (pomiary quiet; noc 1: 2026-12-10 23:00 – 12-11 08:00, noc 2: 12-11 23:00 – 12-12 03:33)

**Zakres:** zaległe pomiary z `quiet-pending.md` — (a) bramka ABBA DR2 z partii Q2 (`Q2/runs.md` nr 15), (b) partia Q3 nr 17–19 (ABBA DR3, `-PstandCostSet=young`, `load`), (c) pełny spis fauny Q3 nr 16. Uruchamiacz w worktree `D:/MyProjects/Polish Forests/pl-n1` (head `93ec180`), bazy `pl-pre-q2` (`d5861b8`) i `pl-pre-q3` (`2475c13`); slot quiet, strażnik gry przed każdym przebiegiem. Wyniki: `handoff/v11/INT/N1/results.md`, `exits.log`, `Q2/cost_q2.md`, `Q3/cost_q3_gate.md`, `Q3/cost_young_head.txt`, `N1/n1_load_r1.log`, `n1_load_r2.log`. Kod moda bez zmian, w nocy nic nie commitowano. Dysk: projekt na D: (HDD ST4000DM004); pre i head każdej bramki mierzone tej samej nocy (ABBA), więc porównanie ważne.

**Noc 1:** tylko rundy 1–3 bramki DR2 (runda 4 czekała na ciszę od 04:49 do końca nocy: obce obciążenie CPU 40–85%, GPU 6–87%, bez gry); wynik tymczasowy, Q3 nieruszone. **Noc 2:** bramka DR2 dokończona (4 rundy, `q2_cost` EXIT 0 23:00), potem nr 17–19; uruchamiacz skończył o 03:32:49.

| Przebieg | Wynik | Liczby |
|---|---|---|
| (a) ABBA DR2, `-PstandCostSet=all`, 4 × 15, `d5861b8` → `93ec180` | **PASS** | grąd (`oak_hornbeam`) REAL 0,996 [0,943–1,080], GAME 0,993 [0,946–1,104]; buczyna (`lowland_beech`) REAL **1,048** [0,970–1,092], GAME 1,014 [0,969–1,150] — mediana REAL ponad 1,02, ale 1,02 leży w przedziale rund, więc według §5.3 docs/05 nie porażka; wszystkie miejsca 0,963 [0,911–1,030] (zysk 3,7%); części: plan drzewostanu 1,066, terytoria 0,910, luki 0,953, planer drzew 0,937, otwarty teren 0,984, korzenie 0,937. Do obserwacji (nie las pomiaru): łęg wiązowo-jesionowy REAL 1,053 [1,036–1,105] — cały przedział ponad 1,02 (DP-274); kosodrzewina GAME 1,091 [1,025–1,119] przy 0,07–0,08 ms na chunk (pomijalne). Spadki ze zmiany palet: świerczyna górska REAL 0,184, łęg jesionowo-olszowy GAME 0,493, olsza szara 0,648 / 0,765 |
| (b17) ABBA DR3, `-PstandCostSet=gate`, 4 × 15, `2475c13` → `93ec180` | **PASS (reguła przedziału), dowód słaby** | buczyna REAL 0,991 [0,755–1,023], GAME 0,978 [0,744–1,041]; grąd REAL **1,006** [0,763–1,033], GAME 0,998 [0,749–1,038] — 1,00 w przedziale rund; wszystkie miejsca 0,983 [0,756–1,028] (zysk 1,7%); części: plan drzewostanu 0,885, terytoria 0,937, luki 0,946, planer drzew 0,946, otwarty teren 0,933, korzenie 0,918. Grąd według rund (REAL/GAME): r1 0,981/0,966, r2 1,030/1,030, r3 0,763/0,749, r4 1,033/1,038 — w parach poprawnie sąsiednich (r2, r4) grąd ok. **1,03**, czyli ok. 3% ponad progiem; r1 rozbita incydentem uruchamiacza (pre 23:03, head 02:37), r3 odstająca (head czekał 1842 s na ciszę) |
| (b18) `costTest -PstandCostSet=young` (head) | **PASS** | plan drzewostanu, mediana ms na chunk: REAL zrąb 0,180, uprawa 0,164, młodnik 0,237; GAME zrąb 0,147, uprawa 0,191, młodnik 0,351 (≤ 1,46); sam plan wydzieleń 0,049–0,067; liście na chunk: młodnik 531 / 595, uprawa 160 / 151, zrąb 0 wobec grądu dorosłego ok. 1700 i buczyny 2161 (≤ grąd) |
| (b19) `load` z C2ME, 2 rundy (`performance -Psites=slice -PloadOnly -Pcaves=off -Poptimization`) | **raport** (bez progu w kroku) | r1 EXIT 1: 11 miejsc REAL zmierzonych, potem STALL strażnika przy zapisie świata na HDD przy wyjściu (3969 chunków do rozładowania, „no tick for 22 s”) — nie błąd generowania, połowa GAME nie poszła (DP-272); r2 EXIT 0, pełna. Chunki na sekundę REAL r1 / r2: 92–146 (średnio 125,6 / 127,4; najwolniej grąd 92,0 / 102,3); GAME r2 128–227 (średnio 164,5). Sterta po GC 663–712 MB. Które miejsca leżą w stadium młodym — **nieustalone** (log `load` nie niesie klasy wieku; DP-273). Próg CP-B ≥ 0,7 × M2 sprawdza A/B nr 1 |
| (c) pełny spis fauny Q3 nr 16 | **przeniesiony do partii Q4** | o 03:32 zostało 268 min, spis potrzebuje ok. 345 min |

**Werdykty bramek (docs/05 §5.3, porażka dopiero poza przedziałem par rund):** DR2 ≤ 1,02 — **PASS**; DR3 ≤ 1,00 — **PASS**, ale dowód dla grądu słaby (pary sąsiednie ok. 1,03). Wycofanie do `THICKET_KEEP` 40/64 tylko przy wyraźnej porażce — nie teraz; czysta powtórka 2 rund ABBA DR3 zalecana przy najbliższej wolnej nocy albo razem z A/B nr 1 (wpis w `quiet-pending.md`). DR-R nadal według reguły po A/B nr 1.

**Incydent uruchamiacza:** `games.ps1` nie wykluczał worktree `pl-n1`, więc próbnik uznał JVM przebiegu head za „drugą pracę” i powtarzał „r1 head” ok. 55 razy (23:06–02:34, ok. 3,5 h straty). Poprawione w `game.ps1` i `games.ps1` pod `INT/N1`, `INT/Q2`, `INT/Q3` (uruchamiacz przejął poprawkę bez restartu). Poza repozytorium; wniosek dla następnych nocy: każdy nowy worktree pomiaru dopisywać do wykluczeń przed startem.

**Czekanie na grę użytkownika: 0 min** (strażnik nie wykrył gry w żadnej nocy). Czekanie na ciszę z powodu obcego obciążenia CPU/GPU: noc 1 ok. 190 min (runda 4 DR2 nie doczekała), noc 2 do ok. 31 min (r3 head DR3).

**Otwarte:** pełny spis fauny (partia Q4); przebieg kontrolny W1 / koszt DR4R (`Q2/runs.md` nr 16, w N1 nieuruchomiony — A/B nr 1 albo następna noc); czysta powtórka 2 rund ABBA DR3 (zalecana, nie blokuje); miejsca `load` w stadiach młodych (DP-273); DP-272, DP-274; paczka dev 2 (bramka DR3 zamknięta, czeka na INT).

## Stan po partii Q4 (etap 1: scalenie i przygotowanie przebiegów 2026-12-12; etap 2: przebiegi, ocena i zamknięcie 2026-12-16)

Baza partii: `494f88b` (`main` po nocy N1). Scalone (`git merge --no-ff`, kolejność ze zlecenia; końce gałęzi z propozycjami „stan: zamknięty”, `docs/00` I.38 Q4-a):

| Tor | Krok | Commit kodu | Scalony koniec | Propozycja | Stan w dokumentach |
|---|---|---|---|---|---|
| W1 | W1S2 (opcja „Gleby moda” po naprawie; wraca W1S cofnięte w Q3) | `c881ea4` (kod `d735650`, `1ea93bf`; etap 1 `996dcc0`, `bacc3f5`) | `f06f258` | `docs/research/v11/tory/w1/W1S2.md` | `docs/00` I.35 (I.29 znów obowiązuje), DP-270 zamknięte z adnotacją, DP-248 … DP-254 znów otwarte, nowe DP-275 … DP-278 |
| HG | H2 (próby agresji, zasięg ciosu, strażnik przy zamykaniu, spis fauny w częściach) | `3440646` (kod `d748c5a`) | `2a575c4` | `docs/research/v11/tory/hg/H2.md` | `docs/00` I.36, DP-212, DP-245, DP-268, DP-269 zamknięte z adnotacją, DP-238 częściowo, DP-279 |
| WY | WY1 (teksty wydania: CHANGELOG, README, opis Modrinth) | `86dc1c0` | `cb9ef8a` | `docs/research/v11/tory/WY/WY1.md` | `docs/00` I.37 |

DRG nie powstał (bramka DR3 PASS w nocy N1, I.34 N1-b) — bez karty `slice` i bez bramki ABBA DRG w tej partii.

**W1S2 w skrócie:** opcja „Gleby moda” świata „Default + Polish Forests” wraca (W1S z I.29: profil gleby moda do 8 bloków luźnego gruntu wanilii, ekran „Dostosuj” W1, pole `mod_soils` kodeka, preset = wł.). Naprawa niepowtarzalności z Q3 (DP-270) u źródła: przy opcji mieszanie gleb (Z10) liczone na końcu TERRAIN razem z profilem, z kodów liczonych z zoomu biomów na Y 319 (`blendCodes`), bez czytania sąsiednich chunków ani bufora `ChunkEcotones`; własne odczyty biomów lasów (siatka `ForestBlend`, kody, siedliska sąsiadów, lasy stanowisk) rozstrzygają remisy klimatu bez podpowiedzi wątku drzewa R wanilii (`StableClimateTies`, tylko przy opcji wł.); biomy chunków i żłobienie zostają wanilii. Świat bez opcji jak 1.0. Tor: `determinism -Pscales=w1` z opcją 3 przebiegi, kolejność stała 0/16384 w 9 oknach, teren 0; z opcją wył. wobec referencji Q3 0 różnic; `vanilla_forests -Psites=soils` PASS (84,0% profili, bez zawieszenia zapisu); JUnit `W1SoilBlendTest`, `StableClimateTiesTest`.

**H2 w skrócie:** próby agresji dzików na płaskiej działce 45 × 45 kolumn budowanej przez test (DP-268); zasięg ciosu dzika — wanilia na boki + 0,55 bloku w górę, z linią wzroku (gracz na stopniu 1 bloku osiągalny, wyżej nie; DP-269); strażnik client gametestów czeka 120 s, gdy wątek jest w `halt` serwera albo `disconnect*` klienta (DP-212); pełny spis fauny w pięciu częściach `-Psites=census,part1` … `part5` po jednym świecie, przebieg kontrolny `census,part3` (DP-245); tablica DR2 wiewiórki raz na ziarno świata. Tor: `fauna -Psites=aggression` dwa razy z rzędu EXIT 0 (6 z 6 prób), `BoarAggressionTest` 7/7. Generacja, bloki, rejestr i dane bez zmian.

**WY1 w skrócie:** `CHANGELOG.md` sekcja [1.1.0] (DR4R, DR2, DR3, FA-M, FA-A, H1; punkt W1S pod komentarzem HTML — odsłonić po PASS W1S2, I.37 WY1-a) i „Known issues”; README (gracz, reguły gry, zależności, stan po polsku); opis Modrinth (W1 bez drzew wanilii, 21 gatunków, młode stadia, mięso, agresja dzików, wersje Serene Seasons / Snow Under Trees). Fakty sprawdzone z tabelami łupów, `BoarAggression`, nazwami `en_us`, `Species`, `gradle.properties` i `docs/07`.

**Zrobione w etapie 1 (INT):**

- Scalenia bez konfliktów; kompilacja wszystkich zestawów źródeł (w tym `compileGametestJava`) zielona.
- `runDatagen`: zmienione tylko `en_us.json` i `pl_pl.json` (+4 klucze `polishforests.w1_options.*` w każdym — powrót W1S); `checkDatagen` zielony (4844 pliki bez zmian).
- Migawka rejestru: **bez zmian** (`RegistrySnapshotTest` zielony bez `-PwriteRegistrySnapshot`; opcja gleb to pole kodeka, H2 i WY1 nie dodają wpisów).
- JUnit (light, klasy z `test_plan.py 494f88b`): 32 klasy, 181 testów, 0 porażek, 6 min 42 s — m.in. `GoldenTerrainTest`, `GoldenTatraTest`, `TatraIsolationTest`, `W1SoilsTest`, `W1OptionsTest`, `W1SoilBlendTest`, `StableClimateTiesTest`, `DefaultPolishForestsPresetTest`, `VanillaForestsTest`, `VanillaSitesTest`, `W1WindowsTest`, `SoilTest`, `RegistrySnapshotTest`, `ModCreativeTabTest`, `MeatTest`, `LanguageParityTest`, `BoarAggressionTest`, `FaunaModelTest`, `FaunaProfileTest`, `MixinTargetsTest`, `PerformanceThresholdsTest`, `SliceEqualityTest`, `StandPlanHashTest`.
- Mapa testów (`docs/mapa-testow.md` pkt 12e, `tools/dev/test_plan.py`): wpisy W1S wracają (`W1SoilsTest`, `W1OptionsTest`, ścieżki `client/screen/W1*`, `W1SoilCensus`, `vanilla_forests -Psites=soils`, `ui -Psites=w1`), nowe `W1SoilBlendTest`, `StableClimateTiesTest`; okna W1 w `determinism` domyślnie z glebami; `fauna`: `census,part3` (kontrolny, limit 80 min) i `census,part<1-5>` zamiast pełnego `fauna`, nowy opis `aggression` i `squirrel`; `vanilla_forests` bez obowiązkowego `-PgametestStall=120`.
- Dokumenty: `docs/00` I.35 … I.38, `docs/04` (DP jak w tabeli, adnotacja DP-272), BRIEF. `docs/05` bez zmian (Q4 nie ma kroku DR).
- **A/B nr 1 przygotowane** (`handoff/v11/INT/AB1/`, I.38 Q4-e): `runs.md`; sterownik jednej sesji `run_ab_v11.sh` (`load` 6 rund ABBA M2/1.1, jaskinie 4, `stages` 4 M2 → 1.0 → 1.1 i odwrotnie, przebieg kontrolny W1; buildy `pl-m2-baseline`, `pl-pre-v11` na `d5861b8` i `pl-ab1` na kodzie 1.1 po Q4, oba tworzone `--detach` przez sterownik; pliki uprzęży 1.0 ↔ 1.1 sprawdzane `cmp` — dziś identyczne; slot quiet; tylko 23–8, restartowalny; `-PgametestStall=120` przez DP-272); próbnik `games.ps1` z **poprawką DP-211** (własne są też procesy potomne demona Gradle tych folderów — demon rozpoznany po połączeniu TCP wrappera albo po dziecku z folderem — i procesy java tych folderów; pełny wiersz poleceń i rodzic każdego alarmującego procesu w `sampler.log`), z testami portu Rust liczonymi tylko wtedy, gdy pracują (> 0,1 s CPU w 2 s; V11-d7), i z emulatorem Androida; `compare_ab.py` (mediana 12 par rund obu sesji na miejsce i reguła DR-R §5.3, etapy 1.1 / 1.0 i 1.1 / M2, linie W1); `run_cost_dr3r.sh` — czysta powtórka 2 rund ABBA bramki DR3 (I.34 N1-b). Oryginalne sterowniki OP1/OP2 (`handoff/OP2`) nie zachowały się — odtworzone z opisu w `docs/04` i sterowników N1/Q3. **Stan A/B:** przygotowane, nie uruchomione; dwie noce po etapie 2 partii (wpis w `quiet-pending.md`).

**Przebiegi etapu 2** (polecenia: `handoff/v11/INT/Q4/runs.md`, nr 1–12 machine, nr 13 light, nr 14 = A/B nr 1 quiet nocą): pełny `run-tests test`; `determinism` bez paczki i z C2ME z `-Pmodes=w1_soils_off` wobec referencji Q3 (0 różnic, KF-3; C2ME w limitach J1-q); okna W1 z opcją wł. (świat 1 = świat 2, teren 0; nowa referencja W1 z glebami), z C2ME wobec niej; `vanilla_forests` (bez `-PgametestStall`, sprawdza H2-c / DP-212) i `vanilla_forests -Psites=soils`; `ui` (z ekranem W1); `fauna -Psites=aggression` dwa razy; kontrolny `fauna -Psites=census,part3` (≤ 80 min); `-PfaunaOnly=squirrel` (czas, DP-238); pełny spis fauny (V11-d5, Q3 nr 16 z N1) w pięciu częściach, także w dzień; `checkArt`, `checkSound`. Pomiarów poza A/B nr 1 brak (bramka kosztu W1S2 nie dotyczy „Polski”; koszt opcji W1 — DP-276, raport W1 w A/B).

**„Gotowe” partii Q4:** W1S2 według §2.5 i DP-270 (z opcją wył. 0 różnic wobec referencji Q3, z opcją wł. powtarzalny świat w kolejności stałej i teren 0, spis gleb, JUnit zapisu opcji, `ui`); H2 (próby agresji dwa razy EXIT 0, spis kontrolny w limicie, `vanilla_forests` bez `STALL` przy rozłączeniu); WY1 (teksty zgodne z kodem po Q4, punkt W1S odsłonięty albo usunięty); pełny spis fauny bez utkniętych; rejestr bez zmian.

**Otwarte z etapu 1:** DP-275 … DP-278 (W1S2: remisy w wypełnieniu chunka, koszt opcji, komunikat `StableClimateTies.hint`, testy okablowania) i DP-279 do kroku porządkowego; czasy części `fauna` (H2-d) i `-PfaunaOnly=squirrel`; H2-a … H2-d, W1S2-a … W1S2-e, WY1-a/b do CP-M3-1; A/B nr 1 (dwie noce) i decyzja DR-R; paczka dev 2 (od Q3) i rc.1 po A/B.

### Etap 2 (INT; przebiegi 2026-12-16 08:22–19:00, ocena i zamknięcie 2026-12-16 wieczorem)

**Przerwa 12–16.12:** sesja INT urwała się po etapie 1 (12.12 ok. 04:40); przebiegi etapu 2 ruszyły dopiero 16.12 rano (dni 4–6 planu bez pracy INT; harmonogram §4 przesuwa się o ok. 4 dni). Pełny `run-tests test` z nr 1 wystartował jeszcze 12.12 o 03:50 na drzewie etapu 1 (`936fbb95cccf` = drzewo `ba9fa07`). Kod wszystkich przebiegów: `ba9fa07` (czyste drzewo). Wyniki: `handoff/v11/INT/Q4/results.md`, logi `<nazwa>.log`, `exits.log`, `waits.log`.

| Nr | Przebieg | Wynik | Liczby |
|---|---|---|---|
| 1 | `run-tests test` | **PASS** | 921 testów (177 klas), 6 pominiętych, 0 porażek, 2279 s; m.in. `GoldenTerrainTest`, `GoldenTatraTest`, `RegistrySnapshotTest` (migawka bez zmian), `LanguageParityTest`, `W1SoilBlendTest`, `StableClimateTiesTest`, `BoarAggressionTest` |
| 2 | `determinism` bez paczki, `-Pmodes=w1_soils_off`, wobec referencji Q3 (KF-3) | **PASS** | EXIT 0; 240 porównań z referencją: teren identyczny (77 linii), dekoracja 0 kolumn różnic we wszystkich obszarach „Polski” (2 skale, N i D) i 9 oknach W1; kolejność stała 0. Trzy starty przerwane przez grę użytkownika (08:23, 09:58, 11:07), czwarty 18:09–19:00. Nowa referencja bez gleb: `handoff/v11/INT/Q4/determinism/plain.txt` |
| 3 | `determinism -Pscales=w1` z opcją gleb wł. | **PASS** | EXIT 0 (6 min); kolejność stała: świat 2 = świat 1, **0/16384 kolumn w 9 oknach** (DP-270: dawniej `plains` 44), teren 0; liczniki `W1S2 counters` równe; kolejność swobodna 0–123 kolumn (0–0,75%), odwrócona tylko raport. Nowa referencja W1 z glebami: `handoff/v11/INT/Q4/determinism_w1soils/plain.txt` |
| 4 | `determinism` z C2ME, `-Pmodes=w1_soils_off`, wobec referencji Q3 | **PASS** | EXIT 0 (27 min); teren w limitach J1-q (`w1 plains` 10883 ≤ 13059, `w1 taiga` 2050 ≤ 2460, reszta ≤ 4 bloki), okno nad gruntem ≤ 10 kolumn (limit 32); start z C2ME bez błędu mixinu |
| 5 | `determinism -Pscales=w1` z opcją wł. i C2ME wobec nr 3 | **PASS** | EXIT 0 (4 min), w limitach, bez błędu `StableClimateTies` (DP-277 nie wystąpiło) |
| 6 | `vanilla_forests` bez `-PgametestStall` | **PASS** | EXIT 0 (7 min); 0 kłód wanilii; raster odwrócony teren 0 / dekoracja 3,92%; rozłączenie bez `STALL` — **DP-212 potwierdzone** |
| 7 | `vanilla_forests -Psites=soils` | **PASS** | kształt 0 kolumn, obce zmiany 0, profil dokładny; profile gleb moda w 84,0% suchych kolumn (24884 z 29628); bez zawieszenia zapisu |
| 8 | `ui` (z ekranem „Dostosuj” W1) | **PASS** | EXIT 0 (3 min); ekran opcji W1: preset startuje z glebami wł., przełącznik wyłącza; zakładka 449 przedmiotów; `find stand thicket` 313 m, `pine_planted` 295, `spruce_planted` 413; bez „Gave up” |
| 9 | `fauna -Psites=aggression` × 2 | **PASS** | oba EXIT 0, 0 × FAIL, 6 z 6 prób na płaskiej działce: ostrzeżenie (najbliżej 2,43, bez ataku), odyniec HP 20 → 17, obrona watahy 20 → 11, prawdziwa szarża 20 → 17, Peaceful i reguła wył. 0 ataków — **DP-268, DP-269 potwierdzone** |
| 10 | `fauna -Psites=census,part3` (kontrolny) | **FAIL (próby, nie czas)** | EXIT 1 po 62 min (limit 80 — czas DP-245 spełniony); FAIL `gameplay/natural wild boar warning` (gracz teleportowany na wierzch pnia Y 170–174 nad gruntem 142, najbliżej 10,59, ostrzeżeń 0 — DP-280) i `gameplay/natural squirrel flight` (brak pnia ≥ 6 bloków z miejscem obok w promieniu 16 od -1845 1010 — DP-281); „crash” klienta to tylko zgłoszenie porażki spisu (`AssertionError: Fauna census failed`); utknięte 0 |
| 11 | `fauna -PfaunaOnly=squirrel` | **TIMEOUT** | po 35 min; tablica DR2: 12/12 żywych, utknięte 0, 234 próbki na pniach osiki — **DP-238 nadal otwarte** |
| 12 | pełny spis fauny w częściach | 3 × PASS, 1 × FAIL (+ nr 10) | `part1` (REAL N) EXIT 0, 45 min; `part2` (REAL D) EXIT 1, 45 min — FAIL `realistic/present_day: 1 falls of red squirrels with damage` (na 2178 wspinaczek, DP-282); `part4` (GAMEPLAY D) EXIT 0, 46 min; `part5` („Default + Polish Forests”, KFA-4) EXIT 0, 67 min (zwierzęta wanilii z fauną i bez: 17 / 17). We wszystkich częściach utknięte 0, gęstości w normach KFA (brak FAIL norm). Pełny spis Q3 nr 16 (przeniesiony z N1) zrobiony |
| 13 | `checkArt`, `checkSound` | **PASS** | zielone, 254 tekstury |

`release_check`: przebiegi z C2ME 105 (nr 4) i 37 (nr 5) nieoczekiwanych WARN/ERROR — mody paczki (ModernFix, asyncparticles, `IntegratedWatchdog` przy generowaniu na HDD), jak w Q3 (111 / 41); **0 ERROR polishforests** w każdym przebiegu.

**Ocena (bez oceny wyglądu, G.36):**

- **W1S2 wchodzi.** Wszystkie kryteria „gotowe” partii spełnione: z opcją wył. 0 różnic wobec referencji Q3 (bez paczki i z C2ME), z opcją wł. świat 1 = świat 2 w kolejności stałej (0/16384 w 9 oknach) i teren 0, spis gleb PASS, ekran W1 w `ui`, JUnit zapisu opcji w pełnym zestawie. **DP-270 zamknięte** (potwierdzone). Punkt W1S w `CHANGELOG.md` odsłonięty (I.37 WY1-a).
- **H2 wchodzi.** Próby agresji 2 × EXIT 0, `vanilla_forests` bez `STALL` (DP-212), części spisu 45–67 min, każda ≤ 80 (DP-245). Porażki części 2 i 3 dotyczą prób, których H2 nie zmienił (ostrzeżenie lochy w naturalnym miejscu, ucieczka wiewiórki, ruch wiewiórki) — to pierwszy pełny spis od DR2/DR3, które zmieniły lasy miejsc prób; zapisane jako DP-280 … DP-282 dla toru HG (próg przeglądu: drobne — dwie to tylko test, jedna to rzadki upadek wiewiórki). DP-238 nadal otwarte (filtr `squirrel` > 35 min).
- **WY1 wchodzi** (teksty; punkt W1S odsłonięty).
- **Bez cofnięć i bez rundy poprawek na `main`:** poprawka prób fauny wymaga ponownego spisu `census,part3` (62 min, `machine`) wieczorem, gdy użytkownik zwykle gra, a noc ma zająć A/B nr 1 — poprawki idą do toru HG (I.39 Q4-g).

**A/B nr 1 — gotowe do startu tej nocy:** sterownik `handoff/v11/INT/AB1/run_ab_v11.sh` dostał tryb suchy `DRYRUN=1` (bez worktree, bez Gradle, bez czekania); suchy bieg 2026-12-16 ok. 19:20 (sesja 1): łatka uprzęży M2 w `pl-m2-baseline` (`858965f`) na miejscu, `pl-pre-v11` (`d5861b8`) i `pl-ab1` (kod po Q4) zostaną utworzone `--detach`, pliki uprzęży `ForestPerformance` i `PerformanceClientGameTest` 1.0 = 1.1 (`git show`), slot wolny, 33 przebiegi sesji w porządku ABBA (`load` 12, jaskinie 8, `stages` 12 z 1.0, W1 1), sterownik czeka do 23:00. **Uwaga:** w chwili suchego biegu próbnik liczył emulator Androida (`emulator.exe`, `qemu-system-x86_64.exe`) — jeśli zostanie włączony na noc, sterownik czeka na ciszę (zapis w `wait.txt`). CODE = commit zamykający Q4 (kod jak `ba9fa07`; zamknięcie zmienia tylko dokumenty, `CHANGELOG.md` i komentarze `test_plan.py`).

**Czekanie na grę użytkownika:** ok. 213 min (90 + 65 + 58; Modrinth App z grą) i trzy przerwane starty nr 2 (po 1–2 min); reszta bez przerw. Wszystkie przebiegi 08:00–19:00, bez pomiarów czasu.

**Zmiany w zamknięciu:** `CHANGELOG.md` (punkt W1S bez komentarza), `docs/04` (DP-212, DP-238, DP-245, DP-270 z adnotacją etapu 2; nowe DP-280 … DP-282), `docs/00` I.39, `docs/mapa-testow.md` pkt 12e i `tools/dev/test_plan.py` (czasy części `fauna`, filtr `squirrel`), BRIEF. Kod bez zmian od `ba9fa07` (pełny `run-tests test` PASS na tym kodzie; potem tylko dokumenty i komentarze).

**Otwarte po Q4:** A/B nr 1 (dwie noce, od 16/17.12) i decyzja DR-R; DP-238, DP-280 … DP-282 (tor HG); DP-275 … DP-279 (W1S2, H2) do kroku porządkowego; koszt opcji gleb W1 (DP-276, przebieg kontrolny W1 w A/B tylko z opcją wł.); paczka dev 3 (W1 z glebami, agresja po H2) — lista `.dev-handoff/sprawdz/Q4.md` gotowa, paczka do zbudowania przy następnej partii INT; H2-a … H2-d, W1S2-a … W1S2-e, WY1-a/b, Q4-a … Q4-l do CP-M3-1; rc.1 po A/B.

## Stan po A/B nr 1 (przebiegi: noce 21/22 i 22/23.12; ocena INT 2026-12-23 rano, dzień 14 planu)

Pomiar według `docs/05` §5.2–5.4 i §5 tego planu. Kod 1.1 = `44f7b09` (zamknięcie partii Q4, worktree `pl-ab1`), baza M2 = `pl-m2-baseline` przy `858965f` z łatką uprzęży FA10-f, 1.0.0 = `d5861b8` (worktree `pl-pre-v11`, tylko etapy); pliki uprzęży 1.0 = 1.1 (`cmp`). Sterownik `handoff/v11/INT/AB1/run_ab_v11.sh` (każde wywołanie Gradle przez `slot.sh run quiet`), na sesję: `load` bez jaskiń 6 rund ABBA, z jaskiniami 4, `stages` 4 (M2 → 1.0 → 1.1, potem odwrotnie), przebieg kontrolny W1 1. Wyniki: `handoff/v11/INT/AB1/results.md`, logi `ab_s1/`, `ab_s2/`, porównanie obu sesji `ab1_compare.md`. Tabele: **`docs/wycinek/v11/ab_v11.md`** (obie sesje razem, z sekcją reguły DR-R i werdyktami) i `docs/wycinek/v11/stages_v11_vs_v10.md` (etapy 1.1 wobec 1.0.0). Test `PerformanceThresholdsTest.theRunOfAbNr1IsJudged` pilnuje kompletności tabel (16 + 16 wierszy, 0 FPS, 3 × 20 etapów), sekcji werdyktów równej progom i `FAIL` każdego miejsca pod 0,70 (PASS, slot `light`).

**Sesje i czekanie:**

| | Sesja 1 | Sesja 2 |
|---|---|---|
| przebiegi z wynikiem | 33 / 33 (`ALL DONE` 2026-12-23 03:26:26) | 33 / 33 (`ALL DONE` 07:07:22) |
| czas przebiegów | 2026-12-21 23:01 … 12-23 03:26 (ważne pary `load` z nocy 22/23.12) | 2026-12-23 03:28 … 07:07 |
| czekanie na ciszę i grę (`runs.txt`) | 2301 s | 437 s |
| przebiegi zakłócone (powtórzone, poza tabelami) | 3 | 0 |

- **Noce bez pomiaru:** 16/17 i 17/18.12 — emulator Androida innej pracy blokował próbnik ciszy od 23:00 do 8:00 (`DEADLINE` przed pierwszym przebiegiem); noce 18/19 … 20/21.12 bez sterownika (wystartował ponownie po restarcie komputera 21.12 ok. 22:30); 21/22.12 — `load_r1_base` ważny, potem `load_r1_head` `exit=1` (11 z 16 linii, `STALL` 120 s przy tworzeniu drugiego świata w czasie wczytywania modelu Ollamy; od 23:28 próbnik liczy wczytany `llama-server` jako brak ciszy), powtórka w czasie obcego buildu Gradle (ok. 8,5 rdzenia) przeniesiona do `disturbed/`, o 8:00 `DEADLINE`. Noc 22/23.12 należała do pomiaru (`docs/00` I.40 AB1-a) i wystarczyła na resztę sesji 1 i całą sesję 2.
- **Przebiegi zakłócone** (`ab_s1/disturbed/`, `ab_s1/failed/`): `load_r1_head` z 21.12 (obcy Gradle), `load_r1_base` z 21.12 (połowy pary z dwóch nocy, obcy generator map; I.40 AB1-c), `stages_r2_head` 02:33 (próbnik przy starcie: `java.exe` bez wiersza poleceń, dziecko demona Gradle 9.7.1 — najpewniej własny klient testu, DP-211). Wszystkie powtórzone w tej samej nocy, sesja 2 bez alarmu.

**Werdykty progów (`PerformanceThresholds`, progi bez zmian, mediany obu sesji):**

| Miara | PASS | FAIL | Liczby |
|---|---|---|---|
| norma lasu bez jaskiń (≥ 0,70 × M2) | 14 | **2** | min / mediana / max 0,689 / 0,735 / 0,780 (OP2 w jednej wolniejszej sesji: 0,672 / 0,713 / 0,752); **FAIL: REAL `lowland_beech_1` 0,691** (przyjęte w G.57 0,698 nie obejmuje niższej wartości) i **GAMEPLAY `oak_hornbeam_1` 0,689**; cel 0,75 w 5 z 16 miejsc |
| strażnik z jaskiniami | 16 | 0 | najbliżej progu GAMEPLAY `montane_spruce_1` 0,454 (próg górski 0,45), REAL `upland_fir_1` 0,385 (0,35), REAL `fresh_pine_1` 0,416 (0,40) |
| FEATURES (≤ 2,0 × i ≤ 10 ms) | 20 | 0 | najwyżej 7,92 ms (GAMEPLAY D `oak_hornbeam_2`), iloraz najwyżej 1,707 |
| LIGHT (≤ 1,75 × i ≤ 12 ms) | 20 | 0 | najwyżej 9,73 ms i 1,454 × (REAL `oak_hornbeam_1`) |
| cały chunk (≤ 48 ms) | 20 | 0 | najwyżej 24,35 ms (GAMEPLAY D `oak_hornbeam_2`) |
| FPS, MSPT fauny | — | — | nie w A/B nr 1 (są w A/B nr 2) |

**Etapy 1.1 wobec 1.0.0** (te same sesje, 8 rund, `stages_v11_vs_v10.md`): FEATURES 0,925–1,044 (mediana 1,001), LIGHT 0,924–1,056 (1,003), cały chunk 0,946–1,046 (1,001; Δ −1,37 … +0,89 ms na chunk). Kroki DR2, DR3, DR4R, W1S2 nie zmieniły kosztu etapów w 20 obszarach wycinka w granicach rozrzutu (łęg DR2 jest poza zestawem obszarów, uprawy i młodniki DR3 to 12% wydzieleń gospodarczych).

**Reguła DR-R (`docs/05` §5.3) — WCHODZI.** Mediana ilorazów 1.1 / M2 z 12 par rund obu sesji (tabela w `ab_v11.md`): < 0,70 w 2 miejscach (REAL `lowland_beech_1` 0,693, GAMEPLAY `oak_hornbeam_1` 0,685), < 0,71 w 4 miejscach (do tego GAMEPLAY `fresh_pine_1` 0,700 i `alder_carr_1` 0,705) — spełnione oba warunki reguły (≥ 1 miejsce < 0,70; ≥ 3 miejsca < 0,71). Mediana wszystkich miejsc 0,739. Oba miejsca pod 0,70 spełniają też warunek trzeciej sesji z §5.4 (0,68–0,72, mediany sesji 0,710 / 0,671 i 0,676 / 0,715), ale trzeciej sesji nie zlecono (`docs/00` I.41 AB1-g): reguła DR-R liczy 12 par z dwóch sesji, a normę po DR-R ocenia jego sesja `load` i A/B nr 2.

**W1** (raport bez progu, M3-19; opcja gleb W1 wł., „Default + Polish Forests” wobec Default z tą samą paczką): sesja 1 `w1_plains` 1,020, `w1_oak_hornbeam` 1,103; sesja 2 0,898 i 0,966 (36,5 / 40,7 i 37,5 / 38,8 chunku/s). Po jednym przebiegu na sesję, rozrzut ok. ±0,1 — bez wniosku o koszcie; DP-276 (porównanie opcji wł./wył.) zostaje otwarte.

**Tatry** (KT-6, opis): bez jaskiń 118–190 chunków/s, z jaskiniami 57–85; koszt jaskiń 5,3–9,5 ms na chunk.

**Co dalej:** DR-R (OP3: szybszy kształt drzewa bez zmiany świata, `docs/05` „DR-R”, 2–3 dni pracy + bramka ABBA i jedna sesja `load`, ok. 4 h nocą) w torze DR **przed rc.1**; potem rc.1 i CP-M3-1 (harmonogram §4 przesuwa się o ok. 4–5 dni: przerwa 12–16.12 i trzy noce bez pomiaru). Norma wraca do oceny dopiero w A/B nr 2 (dwie sesje). W tym kroku kod gry bez zmian (nowy test JUnit i dokumenty).

## Stan po partii RC1 (etap 1: scalenie i przygotowanie przebiegów 2026-12-23; etap 2: przebiegi 23–24.12, ocena i zamknięcie 2026-12-24)

Baza partii: `c3a56a37` (`main` po A/B nr 1 i decyzjach I.42, I.43). Ostatnia partia przed paczką `1.1.0-rc.1`: dwa kroki i przegląd przed wydaniem. Scalone (`git merge --no-ff`, bez konfliktów; `docs/00` I.46 RC1-f):

| Tor | Krok | Commit | Scalenie | Propozycja | Stan w dokumentach |
|---|---|---|---|---|---|
| DR | DRR (DR-R: szybszy kształt drzewa bez zmiany świata) | `c2621f1e` (kod gry `8969a367`), koniec gałęzi `f47fcba7` | `7214009d`, `ea263051` | `docs/research/v11/tory/dr/DRR.md` | `docs/05` „Stan po DR-R”, `docs/00` I.44, nowe DP-283 … DP-285 |
| HG | H3 (zejścia wiewiórki nad przepaścią, próby fauny, porządki) | `2487bb62` (kod `8dbaf74f`) | `0719250a` | `docs/research/v11/tory/hg/H3.md` | `docs/00` I.45; DP-238, DP-275, DP-277 … DP-279 zamknięte; DP-280 … DP-282 poprawione, czekają na spis |

**DR-R w skrócie:** planer drzewa liczy na wierszach bitów, a terytoria koron, korzenie, kody drzew i mapa wydzieleń szukają krócej. Tożsamość świata: stary kod jako wyrocznia w testach (30 001 drzew, 6 033 terytoria, 6 032 systemy korzeni, ok. 2,9 mln kolumn) i zawężony `determinism` z 0 różnic. Koszt tylko jako wskaźnik dzienny: `costTest` 0,576 [0,559–0,592] × bazy. **Werdykt kosztu DR-R: otwarty do nocy** (próg ≤ 0,90 i zysk FEATURES ≥ 3%; zamknięty 2026-12-26, „Stan po nocy DR-R” niżej). W nocy 23/24.12 pomiaru nie ma (decyzja użytkownika, `docs/00` I.43); pomiar zostaje warunkiem przed wydaniem 1.1.0, nie przed rc.1.

**H3 w skrócie:** wiewiórka nie schodzi z pnia ani nie puszcza się nad przepaścią głębszą niż 10 bloków; spis opisuje każdy upadek z obrażeniami; próby dzika i wiewiórki liczą grunt pod pniami; nowy filtr `-PfaunaOnly=squirrel_board` (246 s). Generacja, rejestr i dane bez zmian.

**Zrobione w etapie 1 (INT):**

- `runDatagen`: 0 zmienionych plików; `checkDatagen` zielony (4844 pliki); migawka rejestru bez zmian.
- Kompilacja wszystkich zestawów źródeł i JUnit (light, 47 klas z `test_plan.py c3a56a37` i klas pamięci, map i planera): 239 testów, 0 porażek, 0 pominiętych, 6 min 57 s — m.in. `TreeShapePlanDrrTest` w pełnym zakresie (30 001 drzew równych), `CrownTerritoriesDrrTest`, `RootPlanDrrTest`, `EcotoneProvableDrrTest`, `StandPlanHashTest`, `GoldenTerrainTest`, `RegistrySnapshotTest`, `PerformanceThresholdsTest` (w głównym repo zielony). `fastTest` osobno nie uruchomiony: pełny zestaw to nr 1.
- Teksty (G11-7): `CHANGELOG.md` [1.1.0] z punktami H3 i DR-R (bez obietnicy szybkości) i z „Known issues” z A/B nr 1 oraz DP-242, DP-250, DP-259, DP-267; README i opis Modrinth z opcją „Gleby moda”; wolniejsze chunki opisane wobec 0.2.0 alpha, „jak w 1.0.0” (`docs/00` I.46 RC1-h). `gradle.properties` bez zmian (wersję daje `-Pmod_version`).
- Mapa testów pkt 12f i `tools/dev/test_plan.py`: wyrocznie DR-R w obszarze `stand`, zawężony `determinism`, `costTest -PstandCostSet=norm`, `squirrel_board`, `SquirrelGeometryTest`.

**Przebiegi etapu 2** (`handoff/v11/INT/RC1/runs.md`; nr 1–4 rozstrzygają o DR-R): 1 pełny `run-tests test`; 2 `determinism` bez paczki i 3 z C2ME wobec referencji Q4 (0 różnic; C2ME w limitach J1-q); 4 okna W1 z glebami bez paczki i z C2ME; 5 `vanilla_forests` i `-Psites=soils`; 6 `ui`; 7 `snow_under_trees` z pełną paczką; 8 `squirrel_board` i `aggression`; 9 karta norm (✗ ≤ 238 z Q3); 10 `census,part3` i `census,part2`; 11 `tatra`, `seasons`, `determinism` ze spawnem i spis fauny według siedlisk (nie było ich w Q2–Q4); 12 `checkDatagen`, `checkArt`, `checkSound`; 13 R-13. Różnica świata w nr 2–4 blokuje DR-R (poprawka albo cofnięcie scalenia, I.42 RC1-c). Serwera dedykowanego nie uruchamiamy (EULA) — punkt opcjonalny dla użytkownika.

**R-13:** `r13.sh` nie został naprawiony w H1, więc świat z 1.0.0 otwiera w rc.1 użytkownik podczas wieczoru gry (`docs/00` I.46 RC1-i). Od RC2 robi to też test `old_world`, bez gracza (nr 13 w tabeli niżej).

### Etap 2 (INT; przebiegi 2026-12-23 10:45 – 12-24 10:41, ocena i zamknięcie 2026-12-24)

Kod: `daee3c3b` (nr 1–10, pierwsze przejście) i `17ed9ecb` (powtórki nr 2, 3, `census,part2`, `det_mobs`, część nr 11 i nr 12). Między nimi na `main` weszły tylko testy, `build.gradle` i dokumenty (`docs/00` I.47); `src/main` i `src/client` są takie same. Wyniki: `handoff/v11/INT/RC1/results.md`. **Usterek blokujących nie ma: bez rundy poprawek i bez cofnięć.**

| Nr | Przebieg | Wynik |
|---|---|---|
| 1 | pełny `run-tests test` (43 min 57 s) | PASS: 932 testy, 6 pominiętych, 0 porażek (Q4: 921) |
| 2 | `determinism` bez paczki wobec Q4 | teren 77 z 77 porównań identyczny, 0 różnych kolumn dekoracji („Polska” w 2 skalach, N i D, i 9 okien W1) |
| 3 | to samo z C2ME | w limitach J1-q, liczby identyczne z Q4 (154 wiersze bez różnic): `w1 plains` 10 883 ≤ 13 059, `w1 taiga` 2 050 ≤ 2 460; bez błędów mixinów i palety |
| 4 | okna W1 z glebami | bez paczki teren 9 z 9 i 0 różnych kolumn; z C2ME w limitach |
| 5 | `vanilla_forests`, `-Psites=soils` | 18 z 18 lasów, 0 kłód wanilii jako pni, kolejność odwrócona: teren 0, dekoracja 3,92% (limit 5%); gleby: kształt 0, obce zmiany 0, profil moda 84,0% |
| 6 | `ui` | zakładka 449 przedmiotów, cele `find stand` jak w Q4 |
| 7 | `snow_under_trees` z pełną paczką | śnieg pod koronami 305, bloki moda zamienione w śnieg 0 |
| 8 | `squirrel_board`, `aggression` | wiewiórki 12 z 12 żywe, utknięte 0, upadki z obrażeniami 0, nad krawędzią 0 z 6 zeszło; agresja 6 z 6 prób, *Peaceful* i reguła wył. 0 ataków |
| 9 | karta norm | ✗ 238 (Q3: 238), nowe 0 |
| 10 | `census,part3`, `census,part2` | obie EXIT 0; próby „wild boar warning” i „squirrel flight” przeszły (DP-280, DP-281 zamknięte); upadki z obrażeniami 0 (DP-282 zostaje pod obserwacją) |
| 11 | `tatra`, `seasons`, `determinism` ze spawnem, `fauna habitats` | wszystkie EXIT 0; Tatry bez wycieków i braków bloków; zwierzęta świata 1 = świata 2 w 77 z 77; `habitats`: 11 z 12 gęstości w paśmie ×20–50, dzik w presecie W1 ×52,9 (niżej) |
| 12 | `checkDatagen`, `checkArt`, `checkSound` | zielone (4844 pliki, 254 tekstury) |
| 13 | R-13 | w RC1 bez przebiegu, punkt wieczoru gry (`docs/00` I.46 RC1-i). Dodane w RC2 (2026-12-24), test `old_world` bez paczki: trzy światy z 1.0.0 otwarte po dwa razy kodem 1.1, 0 strat (`docs/00` I.49 RC2-m). Z pełnym zestawem modów i w gotowej paczce `1.1.0-rc.1` (2026-12-25) też 0 strat (RC2-s, RC2-t) |

**Werdykty kroków:**

- **DR-R: zostaje.** Świat jest ten sam co w Q4 bez paczki, z C2ME i w W1 z glebami, więc warunek blokujący (I.42 RC1-c) jest spełniony. **Werdykt kosztu: otwarty do nocy** (zamknięty 2026-12-26, „Stan po nocy DR-R” niżej)**.** Pomiaru w nocy 23/24.12 nie było z decyzji użytkownika (I.43). Jest tylko wskaźnik dzienny z toru, 0,576 [0,559–0,592] × bazy w `costTest`: to wskaźnik, nie dowód, a zysk w grze jest niezmierzony. Pomiar jest warunkiem przed wydaniem 1.1.0, nie przed rc.1.
- **H3: zamknięty.** DP-280 i DP-281 potwierdzone w spisie. DP-282 bez zamknięcia: 0 upadków w `part2` i `part3` oraz na sztucznej krawędzi, ale upadku z Q4 nie odtworzono, a jeden przebieg bez niego to słaby dowód.

**Ocena uwag z przebiegów (`docs/00` I.48):**

- **Dzik ×52,9 w presecie `default_polish_forests`** (pasmo ×20–50): 9 zwierząt na 9,5 ha, czyli kilka watah; jedna mniej zmienia wynik o kilkanaście jednostek. Wcześniej ×35,8 i ×43,0 przy 5–6 zwierzętach na 6,5 ha i innym zestawie miejsc. Krok RC1 nie zmienia spawnu, a „Polska” jest w paśmie (×33,7 i ×49,3). Drobne: bez zmiany gęstości, DP-287.
- **`StackOverflowError` przy zamykaniu pierwszego świata w nr 2** (jeden raz, test przeszedł, porównania zgodne): w stosie tylko klasy wanilii. Kod gry 26.3 ustawia `stopped` przed `stopServer()`, a od tej chwili zadania wątku serwera wykonują się od razu zamiast trafiać do kolejki, więc długa kolejka zadań chunków schodzi rekurencyjnie. Kolejka urosła najpewniej dlatego, że test trzymał serwer 125 s bez ticku; w zwykłej grze takiej przerwy nie widzieliśmy. Błąd urywa zapis przy zamykaniu, więc zostaje pod obserwacją: DP-286. (Od RC2 testy gry opróżniają kolejkę przed zamknięciem świata, DP-286 zamknięte.)

**Nieudane starty (środowisko, wszystkie powtórzone):** zakleszczenie biblioteki testowej przy zamykaniu świata 3 razy (DP-212, naprawione w `090a4cb7`), `STALL` na zapisie świata 2 razy (DP-246), brak pamięci w `det_mobs` 2 razy (przeszedł za trzecim), fałszywy alarm straży 1 raz. Żaden nie dał różnicy świata ani porażki asercji.

**Czekanie:** na grę użytkownika i jego prośbę o przerwę ok. 7 h (23.12 17:09 – 24.12 00:31); na sloty innych prac dodatkowo ponad 4 h.

**Odstępstwa:** nr 2 i 3 mają wynik dopiero z powtórek po liście, na `17ed9ecb`; `det_mobs` miał jedną powtórkę więcej niż planowane „raz”; lista CP-M3-1 ma 25 punktów, z czego 10 najważniejszych osobno (V11-d6 mówi o ≤ 10). Pełny `run-tests test` powtórzony na drzewie zamykającym partię, bo po nr 1 zmieniły się `build.gradle` i `src/gametest` (I.48 RC1-r).

**Definicja „1.1 gotowe” (§1) — stan po partii RC1:**

| # | Stan | Dowód albo co brakuje |
|---|---|---|
| G11-1 | spełnione | `docs/05` „Stan po DR4R”, „Stan po DR2”, „Stan po DR3”; bramki kosztu DR2 i DR3 PASS w nocy N1 (dla grądu w DR3 dowód słaby) |
| G11-2 | spełnione | RC1 nr 5: `find biome` 18 z 18, 0 kłód wanilii jako pni |
| G11-3 | spełnione, z luką DP-229 | RC1 nr 2–4: 0 różnic wobec Q4; w Q2–Q4 teren 0 różnic, dekoracja „Polski” tylko w strefach DR2 i DR3; 5 z 9 okien W1 nie ma referencji z 1.0 |
| G11-4 | spełnione (2026-12-26) | A/B nr 1 wykonane (`docs/wycinek/v11/ab_v11.md`, norma 14 z 16), DR-R wykonany; noc 25/26.12: `costTest` 0,604 (próg ≤ 0,90), FEATURES −8,3% (próg ≥ 3%), `load` w jednej sesji 16 z 16 miejsc ≥ 0,70 (`docs/wycinek/v11/drr_noc.md`); normę po DR-R oceni A/B nr 2 |
| G11-5 | spełnione | RC1 nr 1 i 12, pełny `test` powtórzony na drzewie zamykającym; `RegistrySnapshotTest` zielony, rejestr tylko z dopisami |
| G11-6 | otwarte | wieczór gry CP-M3-1 na rc.1; lista `.dev-handoff/sprawdz/CP-M3-1.md` |
| G11-6b | spełnione | `MeatTest` (nr 1), `fauna -Psites=aggression` 6 z 6, W1 z opcją gleb i bez 0 różnic, spis gleb 84,0% |
| G11-7 | spełnione | `CHANGELOG.md`, `README.md`, `docs/modrinth/description.md`; zdanie, że po DR-R światy są takie same, potwierdzają nr 2–4 |
| G11-8 | otwarte | zgoda CP-1.1-1 |

**Otwarte po partii:** paczka `1.1.0-rc.1` (następny krok); cicha noc na DR-R i DP-276 (ok. 4 h, termin ustala użytkownik) — warunek przed wydaniem 1.1.0, zrobiona 25/26.12 (niżej); wieczór gry CP-M3-1 z R-13 i decyzjami; DP-282, DP-286, DP-287, DP-288 na liście porządkowej (DP-286, DP-288 i R-13 zamknięte w RC2, `docs/00` I.49). Serwer dedykowany (R-17) nieuruchomiony, bo wymaga EULA — punkt opcjonalny dla użytkownika.

## Stan po nocy DR-R (pomiar quiet, 2026-12-25 23:06 – 2026-12-26 05:16)

**Zakres:** pomiar, na który czekało wydanie 1.1.0 (`docs/00` I.42 RC1-b, I.43, zgoda na tę noc I.50): bramka `costTest` przed i po DR-R, `stages` przed i po, jedna sesja `load` wobec M2, na końcu DP-276 (gleby moda w świecie „Domyślny + polskie lasy” włączone i wyłączone). Kod przed: `44f7b09c` (zamknięcie Q4), po: `4a53e725` (paczka rc.1). Zmiana pni z rc.2 (I.50) w pomiarze nie bierze udziału. Tabele: `docs/wycinek/v11/drr_noc.md`, sterownik `handoff/v11/INT/DRRQ/`.

| Przebieg | Wynik | Liczby |
|---|---|---|
| `costTest -PstandCostSet=gate`, 4 rundy ABBA × 15, przed i po | **PASS** (próg ≤ 0,90) | wszystkie miejsca 0,604 [0,581–0,618], 1,206 → 0,727 ms na chunk; 8 miejsc 0,56–0,65; hasze planów równe |
| `stages -Psites=slice -Pcaves=off`, 4 rundy ABBA, przed i po | **PASS** (próg: zysk FEATURES ≥ 3%) | FEATURES −8,3% (mediana 20 obszarów), suma obszarów 0,904 [0,860–0,968]; LIGHT 0,967 ×, cały chunk 0,959 × |
| `load` z C2ME, bez jaskiń, 6 rund ABBA, M2 i po | raport | mediana miejsc 0,775 × M2 (przed DR-R w A/B nr 1: 0,739, inne noce), poniżej 0,70 0 z 16, najniżej GAMEPLAY `fresh_pine_1` 0,720 |
| `performance -Psites=w1`, gleby wł. i wył., 2 rundy ABBA (DP-276) | raport bez progu | wł. / wył. 1,008–1,085 w czterech parach (mediana 1,019), a sam świat wanilii w tych samych przebiegach daje 1,019–1,070: kosztu gleb nie widać ponad rozrzut. Przy okazji pierwszy raz z C2ME „Domyślny + polskie lasy” wobec zwykłego świata: `w1_plains` 0,75–0,78, `w1_oak_hornbeam` 0,92–0,95 (A/B nr 1 szedł bez C2ME: 0,90–1,10) |

**Werdykt:** DR-R przechodzi oba progi, więc pomiar nie wstrzymuje już wydania 1.1.0 i G11-4 jest spełnione. W tej sesji wszystkie 16 miejsc ma co najmniej 0,70 × M2, także trzy najsłabsze z A/B nr 1: REAL `lowland_beech_1` 0,693 → 0,798, GAMEPLAY `oak_hornbeam_1` 0,685 → 0,746, GAMEPLAY `fresh_pine_1` 0,700 → 0,720. To jedna sesja, a norma wymaga dwóch, dlatego oficjalnie zostaje „14 z 16” do A/B nr 2. DP-276 zamknięte: gleby moda nie spowalniają generowania.

**Przebieg nocy:** start o 23:06, gdy skończyła się obca kompilacja. Do 01:17 poszły `costTest`, `load` i dwie rundy `stages`. O 01:21 i 01:30 próbnik zatrzymał przebieg, bo użytkownik pracował przy komputerze; oba odrzucone i powtórzone, a od 01:33 sterownik ruszał dopiero po 10 minutach bez myszy i klawiatury. Od 02:01 do 04:24 czekał na inną pracę na maszynie, żaden przebieg wtedy nie trwał. Od 04:25 reszta poszła bez zakłóceń, z powtórzoną parą `load` do 05:16.

**Pierwsza para `load` powtórzona** na końcu tej samej nocy (`docs/00` I.51 DRN-a): przy pierwszym podejściu dysk D: był zajęty w 98–99% przez coś spoza pomiaru, a kontrola ciszy nie patrzy na dyski (nowe DP-289). Z zakłóconą parą mediana miejsc wynosi 0,792, najniżej 0,729 i też żadne miejsce nie spada poniżej 0,70, więc wniosek jest ten sam.

## Zakres 1.1.0-rc.2 (paczka gotowa 2026-12-26)

| Zmiana | Stan |
|---|---|
| Test starych światów (R-13) i test gotowej paczki, także ze światami z gotowej paczki 1.0.0 | w `main`; 0 strat (`docs/00` I.49) |
| Opis typu świata „Domyślny + polskie lasy” (DP-288) | w `main` |
| Cienkie pnie, korzenie i nabiegi łączone jak płotki, hitbox równy rysunkowi (prośba użytkownika, `docs/00` I.50) | w `main`; dwa niezależne przeglądy kodu, tablica próbek w grze (bez paczki i w paczce z Sodium), wiewiórki i pełny `fastTest` zielone |
| Pomiar DR-R i DP-276 w cichą noc (warunek przed wydaniem, `docs/00` I.43) | zrobiony 25/26.12, oba progi spełnione („Stan po nocy DR-R” wyżej) |
| Kontrolny spis zwierząt po zmianie pni (`fauna -Psites=census,part3`, 26.12, 62 min) | EXIT 0: 2976 wspinaczek i 4539 skoków wiewiórek, 0 upadków z obrażeniami, 0 utkniętych; próby „wild boar warning” i „squirrel flight” przeszły. Z ziemi na pień wiewiórka wchodzi tak samo często jak przed zmianą (niżej) |
| Poprawki po wieczorze gry CP-M3-1 i decyzje użytkownika | czekają na wieczór |

Paczka `1.1.0-rc.2` z kodu `833f2781` zastępuje rc.1. Przed nią `runDatagen` bez różnic i pełny `fastTest` (827 testów, 0 porażek). W gotowej paczce przeszły `ui`, `old_world` (trzy światy z 1.0.0, 72 porównania, 0 strat) i tablica próbek pni (433 pnie narysowane dokładnie jak ich hitboxy, rejestr równy migawce). Ostatnia paczka 1.1.0 powtarza `ui` i `old_world` (`docs/mapa-testow.md` 12i). Pnie nie zmieniają stanów bloków, więc świat założony w rc.1 i w 1.0.0 otwiera się bez zmian w zapisie.

**Wiewiórka na nowych pniach.** W spisie licznik nieudanych wejść na pień wzrósł (198 wobec 98 w partii RC1), z tego 93 w jednej dwuminutowej próbie na tablicy. Dlatego oba kształty pni porównano na zapisanym świecie tego spisu: dla każdego miejsca na ziemi i każdego pnia w zasięgu ten sam kod wiewiórki (`TreeMotion.attach`) odpowiada, czy da się wejść. Las wokół tablicy (320 × 330 kolumn, środek i cztery rogi każdej kratki) i bór świeży (300 × 300):

| | stare pnie | nowe pnie |
|---|---|---|
| pary „miejsce i pień w zasięgu” | 401 063 | 401 065 |
| z tego pień do wzięcia | 98,38% | 98,32% |
| pnie nie do wzięcia z żadnego miejsca (z ok. 10 300, środki kratek) | 14 | 14 |
| miejsca, z których odmawia każdy pień do wyboru (środki kratek) | 34 | 35 |

Różnica 0,06 punktu procentowego nie tłumaczy podwojenia licznika. Tłumaczy je DP-290: wiewiórka pod progiem ziemi próbuje na przemian dwóch pni stojących 2 bloki wyżej. To zachowanie sprzed zmiany pni.

## Od rc.2 do 1.1.0 (stan 2026-12-27)

| Zmiana | Stan |
|---|---|
| Dzik broniący warchlaka uderza raz, nie 1–2 razy (decyzja użytkownika, `docs/00` I.52, DP-264) | zrobione, próby w grze przeszły (27.12) |
| Wiewiórka pod progiem ziemi nie próbuje w kółko tych samych pni (DP-290) | zrobione, próby w grze przeszły (27.12) |
| Wiewiórka po wczytaniu świata nie zostaje w powietrzu obok pnia (DP-291, błąd obecny od 1.0.0) | zrobione, próby w grze przeszły (27.12) |
| Wiewiórka na stoku i na pniaku trafia do cienkiego drzewa (DP-292, błąd obecny od 1.0.0) | zrobione, próby w grze przeszły (27.12) |
| Wiewiórka nie staje pod progiem ziemi z dywanikiem mchu (DP-293, błąd obecny od 1.0.0) | zrobione, próby w grze przeszły (27.12) |
| Dzik nie biegnie prosto przez rów, wodę ani ogień, a kolce na zbroi gracza nie ściągają kolejnych loch (DP-265 … DP-267, `docs/00` I.54) | zrobione, próby w grze przeszły (27.12) |
| Dorosły dzik przechodzi pod niskimi liśćmi po omszonej ziemi (DP-294, błąd obecny od 1.0.0) | zrobione, próby w grze przeszły (27.12) |
| `/polishforests here` podaje młode stadium tylko tam, gdzie nie ma już starych drzew (DP-259) | zrobione, test jednostkowy i gametest `ui` przeszły (27.12) |
| `/polishforests find biome willow_scrub` w skali rozgrywki odpowiada od razu i się nie poddaje (DP-218, `docs/00` I.56) | zrobione, testy jednostkowe i gametest `ui` przeszły (27.12) |
| W świecie „Domyślny + polskie lasy” z 1.0.0 brzeg zwiedzonego obszaru nie zostaje bez drzew (DP-225, `docs/00` I.55) | zrobione, próby w grze przeszły (27.12) |
| Paczka `1.1.0-rc.3` z tymi poprawkami, na wieczór gry (`docs/00` I.57) | gotowa 27.12 (niżej) |
| Wieczór gry CP-M3-1 na rc.3 i pozostałe decyzje użytkownika (z dziewięciu rozstrzygnięta obrona watahy, część decyzji 3) | czeka |
| Ostatnia paczka 1.1.0: `ui` i `old_world` w gotowej paczce (`docs/mapa-testow.md` 12i) | po decyzjach |
| Zgoda na wydanie (CP-1.1-1) | czeka |

Paczka `1.1.0-rc.3` z kodu `d7820fe1` zastępuje rc.2. Przed nią `runDatagen` bez różnic i pełny `fastTest` (846 testów, 0 porażek). W gotowej paczce przeszły `ui`, `old_world` (trzy światy z 1.0.0, 72 porównania, 0 strat) i tablica próbek pni. Jeśli wieczór gry nie przyniesie zmian w kodzie, ostatnia paczka różni się tylko numerem wersji.

**Jak wyszedł DP-291.** Bloki i zwierzęta zapisanego świata spisu odczytano bez uruchamiania gry, a o każdą wiewiórkę zapytano ten sam kod, którego używa gra. Z 926 wiewiórek, które już chodziły, 19 stało 15–30 bloków nad ziemią na progu pnia, na gałęzi albo na brzegu liści. Dla 663 wiewiórek trzymających się pni policzono, co się stanie po następnym wczytaniu: 364 chwytają pień w locie, 154 wychodzą z liści, 45 spada na ziemię, 6 wraca na pień z wierzchu korony, a 94 (co siódma) staje w powietrzu na dobre. Z poprawką na pień wraca wszystkie 19 i wszystkie 94, a wiewiórki na kłodach i pniakach zostają, gdzie były.

**Jak wyszedł DP-292.** Powtórka spisu dostała w dzienniku wiersz o każdym biegu, który nie skończył się na pniu. Przerwała ją po 55 minutach gra użytkownika, ale 179 wierszy wystarczyło: połowa tych wiewiórek nie ruszyła się z miejsca, prawie zawsze z niskiego pniaka. Drogę policzył bez gry jej własny kod, na blokach zapisanego świata. Z pniaka da się zejść, tylko cel leżał na czubku drzewa. Ten sam rachunek dla losowych miejsc i pni daje skalę błędu: na starym kodzie zawodził prawie co trzeci bieg do cienkiego pnia. Zgadza się to z pełnym spisem na starym kodzie, w którym na 2976 wspinaczek przypadło 889 biegów zakończonych po 12 sekundach bez pnia. Bieg liczy się jako udany tak jak w grze: wiewiórka jest po drodze najwyżej 2 bloki od kory albo zatrzymuje się najwyżej 2,6 bloku od osi pnia.

| Biegi z losowego miejsca do losowego pnia w zasięgu | biegów | stary cel: może chwycić pień | nowy cel | szukanie drogi: przedtem → teraz |
|---|---|---|---|---|
| las wokół tablicy prób, cienkie pnie (do 8 px) | 2688 | 67,5% | 96,7% | 0,50 → 0,12 ms (wszystkie pnie) |
| drugi las, cienkie pnie | 2953 | 69,6% | 98,6% | 0,71 → 0,11 ms (wszystkie pnie) |
| oba lasy, grube pnie | 359 | 95,5% | 95,8% | — |

**Jak wyszedł DP-293.** Pełny spis po tych poprawkach dał 45 biegów zakończonych bez pnia zamiast 889. Osiemnaście z nich to jedna wiewiórka, która ponad siedem minut stała w tym samym miejscu na zwykłej ziemi i miała gotową drogę. Ten sam krok policzony na zapisanym świecie funkcją kolizji z gry dał ruch 0: na progu przed nią leżał dywanik mchu.

**Próby w grze** (`fauna -PfaunaOnly=squirrel_board` i `-Psites=aggression`), najpierw na starym zachowaniu, potem na poprawionym:

| próba | przedtem | po poprawce |
|---|---|---|
| `step`: próby na próżno pod progiem, 6 wiewiórek, 800 ticków | 381 | 20 |
| `loaded`: cztery wiewiórki tuż nad progiem pnia i nad brzegiem liści, zostaje w powietrzu | 4 z 4 | 0 z 4 |
| `reopened`: wiewiórki na pniach lasu, świat zapisany i otwarty, po minucie dalej w powietrzu | 37 z 40 | 0 z 40 |
| `stumps`: cztery wiewiórki na pniakach, 3 bloki od cienkiego pnia, wchodzi na pień w 20 sekund | 0 z 4 | 4 z 4 |
| `hollow`: cztery wiewiórki w zagłębieniu z omszonym brzegiem, wychodzi w 20 sekund | 0 z 4 | 4 z 4 (po 7–19 tickach) |
| `plans`: uderzenia planowane przez 16 dzików w obronie warchlaka | po 1–2 | po 1 |
| `plans`: 8 watah po 2 lochy, jedna zraniona kolcami zbroi gracza, atakuje loch | 16 z 16 | 0 z 16 |
| `dropped`: prowokacja przerwana regułą gry, co zostaje | zostają 3 zaplanowane uderzenia, a drugi cios zaraz potem znów prowokuje obie lochy | nie zostaje nic, a drugi cios nie prowokuje żadnej |
| `strip`: rów i pas magmy między dzikiem a graczem | wpada do rowu i stoi w nim 193 ticki, przez magmę biegnie na wprost (5 ticków nad nią) | omija oba i uderza raz (atak trwa 28 i 36 ticków) |
| `lowLeaves`: ściana liści blok nad omszoną ziemią między dzikiem a graczem | stoi przed liśćmi przez cały atak (200 ticków), 0 uderzeń | przechodzi pod nimi i uderza raz (atak trwa 25 ticków) |

**Jak wyszedł DP-294.** Po DP-293 policzono tą samą metodą losowe spacery wszystkich zwierząt lądowych, po 2000 w dwóch lasach. Sarny, warchlaki i wiewiórki dochodziły do celu w co najmniej 99,6% spacerów, dorosłe dziki w 95,5% w lesie dębowo-grabowym i w 99,0% w borze. Po zmianie wysokości wychodzi 99,4% i 99,5%. Zostaje rzadki przypadek, którego nie poprawiamy: do 0,4% spacerów kończy się przy leżącej gałązce albo korzeniu grubości 2 px. Gra planuje tam drogę po wierzchu, a zwierzę przechodzi przez środek, więc staje i po chwili wybiera inny cel.

**Pełny spis po poprawkach** (`census,part3`, 27.12, 62 minuty, jeszcze bez poprawek DP-293 i DP-294): bez błędów, żadnego upadku z obrażeniami, żadnej wiewiórki w blokach ani w powietrzu obok pnia. Na 3383 wspinaczki przypadło 45 biegów zakończonych po 12 sekundach bez pnia; na starym kodzie 889 na 2976. Z tych 45 biegów 18 to wiewiórka pod progiem z mchem (DP-293), a 10 to dwie wiewiórki zamknięte w gęstym krzewie. Biegów pod pień, na który nie dało się wejść z żadnej strony, było 111, przedtem 198.
