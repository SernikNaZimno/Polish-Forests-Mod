stan: zamknięty
commit: 8e91f36

# FAA — umiarkowana agresja dzików (tor HG, plan 1.1, `docs/07` §2.5 „FA-A”, `docs/00` I.22 — zmienia C6 z G.3)

Propozycja toru HG dla INT (pliki tylko INT: `docs/07`, `docs/00`, BRIEF, mapa testów, `src/test/resources/registry_snapshot.txt`, `src/main/generated/**`). Krok dwuetapowy, bez zmian generacji świata (teren i dekoracja bez zmian; złoty test terenu nietknięty).

Baza kroku: `39b2b11` (po `git merge origin/main`, bez zmian — gałąź była aktualna). Gałąź `v11/hg`.

## Co zrobiono (etap 1)

- **Zasady** (`entity/wildboar/BoarAggression`, czyste liczby pod JUnit): dzik neutralny. Uderzenie gracza (także strzałą — liczy się właściciel pocisku) prowokuje uderzonego dorosłego dzika i dorosłe lochy jego watahy, które są ≤ 20 bloków od gracza; najwyżej 3 naraz (uderzony, matka uderzonego warchlaka, potem najbliższe). Odyniec samotny broni tylko siebie; odyńce nie bronią watah; warchlaki nie atakują; inne zwierzęta nigdy nie są celem.
- **Atak** (`BoarAttack`, nowe `ExtendedBehaviour` SBL w zachowaniach zawsze aktywnych, przed `WarnCharge`): cel w pamięci mózgu `ATTACK_TARGET` (bez kodeka — nie zapisuje się), bieg do gracza (modyfikator 1,8 → 0,45 bloku/tick; ostatnie ≤ 4 bloki prosto na gracza bez ścieżki, gdy nic nie stoi na drodze — etap 2), uderzenie wanilii `Mob.doHurtTarget` w zasięgu walki wręcz, co 20 ticków; 1 albo 2 uderzenia (pół na pół; liczą się uderzenia, które trafiły albo zatrzymała tarcza — etap 2), przerwanie przy ≤ 50 % zdrowia, gdy gracz > 24 bloki (etap 2; prowokacja do 20), po 200 tickach, po wyłączeniu reguły albo przejściu na Peaceful; potem `markFleeing(100)` — ucieczka z watahą jak w 1.0 (prychnięcie z alarmem, rząd za przewodniczką). Przez 600 ticków po ataku dzik tylko ucieka.
- **Locha z warchlakami**: ostrzeżenie (`WarnCharge`) bez zmian w zasadach (etap 2: locha hamuje, gdy staje — FAA-11); gdy locha stanie przed graczem, zapamiętuje go i swoje miejsce. Jeśli w ciągu 85 ticków gracz podejdzie bliżej niż 2,5 bloku od niej i co najmniej 0,5 bloku bliżej miejsca, w którym stanęła — prawdziwa szarża: jedno uderzenie z odrzutem, potem ucieczka. Samo dobiegnięcie lochy (jej poślizg) szarży nie wywołuje.
- **Obrażenia**: atrybut `ATTACK_DAMAGE` 3 (wcześniej brak, C6) i `ATTACK_KNOCKBACK` 1,0 (jak hoglin); wanilia skaluje atak moba trudnością (Easy 2,5, Normal 3, Hard 4,5); na Peaceful dzik nie atakuje wcale. Zapis świata bez zmian (`SAVED_FIELDS` jak w 1.0; atrybuty z wartościami domyślnymi).
- **Reguła gry** `polishforests:boar_aggression` (boolean, domyślnie `true`, kategoria *mobs*, `FaunaRules`); wyłączona = zachowanie 1.0. Nazwy: „Wild boars of Polish Forests attack when provoked” / „Sprowokowane dziki Polish Forests atakują” (blok toru HG na końcu `generateTranslations`).
- **Dźwięk**: uderzenie — własne prychnięcie dzika (FA4) niżej i głośniej (wysokość 0,7–0,8, głośność 2,0); początek ataku — zwykłe prychnięcie.
- **Integracja**: `Panic`, `FollowHerd`, `FleeFromPlayers` (`fleesAlone`), `DailyRoutine` (przerwanie) i `WarnCharge` nie startują albo kończą się, gdy dzik atakuje; `PolishAnimal.stopFleeing()` (sprowokowany uciekający dzik zawraca).
- **Testy**: JUnit `BoarAggressionTest` (6: zasady startu, 1–2 uderzenia, przerwanie, szarża po ostrzeżeniu, atrybuty i pola zapisu, reguła domyślnie włączona); `RegistrySnapshotTest` zna nową regułę. Gametest: nowy tryb `-Pgametest=fauna -Psites=aggression` (`BoarTrials.aggression`, raport `build/fauna/aggression.txt`).

## Drobne wybory (domyślne, do CP-M3-1)

- **FAA-1** — najwyżej 3 obrońców jednej watahy na jedno uderzenie (uderzony, matka warchlaka, najbliższe lochy) — „umiarkowanie” przy watahach do 8.
- **FAA-2** — „1–2 trafienia” liczone jako uderzenia dzika (także zablokowane tarczą), losowo pół na pół; po ataku 600 ticków samej ucieczki.
- **FAA-3** — „do 20 bloków” mierzone od broniącego dzika do gracza; atak przerywa się dopiero przy 24 blokach (etap 2: dzik sprowokowany na skraju i odrzucony ciosem nie rezygnował od razu); atak najdłużej 200 ticków.
- **FAA-4** — gracz w trybie kreatywnym albo obserwatora nie prowokuje (jak moby wrogie wanilii); pocisk gracza prowokuje jak cios.
- **FAA-5** — szarża po ostrzeżeniu tylko na ostrzeżonego gracza, w ciągu 85 ticków od stanięcia lochy, przy zbliżeniu ≥ 0,5 bloku do jej miejsca.
- **FAA-6** — odrzut (`ATTACK_KNOCKBACK` 1,0) przy każdym uderzeniu dzika, nie tylko przy szarży lochy.
- **FAA-7** — złość dzika nie jest zapisywana: po wczytaniu świata dzik jest spokojny.
- **FAA-8** — dźwięk uderzenia: prychnięcie dzika obniżone; bez nowej animacji (bieg i postawa czujna z FA3).
- **FAA-9** (etap 2) — „1–2 trafienia” liczą tylko uderzenia, które zadały obrażenia albo trafiły w tarczę (`player.isBlocking()`); uderzenie, które nie weszło (np. ticki nietykalności gracza), dzik powtarza po 20 tickach (zmienia FAA-2).
- **FAA-10** (etap 2) — ostatnie ≤ 4 bloki dzik biegnie prosto na gracza (`MoveControl`, bez ścieżki), gdy gracz jest najwyżej 1 blok wyżej/niżej i pudło dzika przesunięte do gracza (podniesione o krok) nie zahacza o bloki; inaczej dalej po ścieżce. Gracz na skale, pniu albo skarpie wyżej niż 1 blok jest nieosiągalny — dzik rezygnuje po 200 tickach i ucieka.
- **FAA-11** (etap 2) — locha w ostrzeżeniu hamuje, gdy staje (prędkość pozioma × 0,2 na tick postoju), żeby rozpęd szarży (1–2 bloki) nie wnosił jej w gracza; to poprawka znanej niestabilności próby FA3 („najbliżej 0,65 bloku”, „Stan po FA5”), zasady ostrzeżenia bez zmian. Po zmianie najbliższe podejście w ostrzeżeniu 2,0–2,9 bloku (przebiegi 2–8), raz 6,3 (szarża zatrzymana czasem).

## Dla INT (pliki tylko INT)

1. `./gradlew runDatagen` (slot heavy) i commit `src/main/generated` — jedyna zmiana: klucz `gamerule.polishforests.boar_aggression` w `en_us.json`/`pl_pl.json`. Potem `checkDatagen`.
2. Migawka rejestru (R-12, świadomie, tylko dopisane): `-PwriteRegistrySnapshot` — z tego kroku dokładnie 1 linia `gamerule polishforests:boar_aggression type=boolean default=true` (obok 6 linii przedmiotów FAM).
3. W torze `RegistrySnapshotTest.registryMatchesSnapshot` pada (brak tych linii w migawce) — znany skutek pliku tylko INT.
4. `docs/00` G.3 / C6 i `docs/04` §FA3: odnotować zmianę (I.22) — dzik może zadawać obrażenia, reguła przywraca 1.0.

## Testy w torze (etap 2)

Strażnik gry przed każdym przebiegiem machine/heavy: gra użytkownika nie działała (0 min czekania na grę); slot machine czekał na gametesty torów DR i W1 łącznie ok. 92 min (200–2940 s na przebieg).

Gametest `runClientGameTest -Pgametest=fauna -Psites=aggression` (slot machine), 9 przebiegów; ostatni (drzewo = commit kroku bez zmian kodu) **EXIT 0, 0 × FAIL** (`build/fauna/aggression.txt`):
- ostrzeżenie (Normal): warnings 1, najbliżej 6,30 (w ostrzeżeniu 6,30), zdrowie 20,0 → 20,0, ataki dzików 0;
- odyniec sprowokowany (Normal): ataki 1, uderzenia 2 (zamachy 2), najbliżej 0,03, ucieczka po ataku tak, zdrowie 20,0 → 14,0 (2 × 3);
- uderzony warchlak watahy (Normal): ataki 2 (dwie lochy), uderzenia 3 (zamachy 4), ucieczka tak, zdrowie 20,0 → 11,0;
- odyniec, Peaceful: ataki 0, uderzenia 0, zdrowie bez zmian; odyniec, reguła wyłączona: ataki 0, uderzenia 0, zdrowie bez zmian;
- prawdziwa szarża: warnings 1, stanęła 2,97 bloku od gracza, zdrowie w ostrzeżeniu 20,0 → 20,0; po podejściu na 1,5: szarże 1, jej uderzenia 1, ucieczka tak, zdrowie 20,0 → 17,0.

Co poprawiły przebiegi 1–8 (liczby w `results.md` przekazania):
1. Przebieg 1: odyniec uciekł od stojącego gracza (jak w 1.0) na 19,5 bloku, zanim dostał cios; po ciosie i odrzucie > 20 bloków atak kończył się od razu → próba ustawia dziki z powrotem na miejscu przed ciosem, a atak przerywa się przy 24 blokach (FAA-3). Ostrzeżenie: locha dobiegła na 0,83 bloku (znana niestabilność FA3) → hamowanie (FAA-11).
2. Przebiegi 3–6: gracz stał 4 bloki nad dzikiem (skała/skarpa w kolumnie miejsca) albo za przeszkodą → próba stawia gracza na końcu prostej, przechodniej linii gruntu od dzika (różnica wysokości ≤ 1 na blok, bez wody); bieg prosto na gracza tylko przy wolnej drodze (FAA-10).
3. Komenda próby `gamerule natural_regeneration` nie istnieje w 26.3 (`natural_health_regeneration`) — regeneracja była włączona i maskowała obrażenia (np. „uderzenia 1, zdrowie 20 → 20”); poprawione, a uderzenie liczy się tylko, gdy weszło (FAA-9).
4. Szarża: locha raz odeszła na 27 bloków przed ostrzeżeniem → gracz staje 7 bloków od niej i przechodzi w tryb przetrwania w jednym ticku, do 3 prób ustawienia; „standing” liczy się dopiero, gdy locha naprawdę stanęła (`standsWarning`), nie przy postawie czujnej sprzed szarży (przebieg 1: „6,86 bloku”).
5. Ostrzeżenie bez regeneracji: raz 20,0 → 19,0 bez żadnego zamachu dzika (krzew/jeżyna w miejscu kroku gracza) → próba ocenia obrażenia od dzika (zamachy, źródło obrażeń, ataki = 0), zdrowie zostaje w raporcie.

JUnit (light, `-PtestForks=1`, klasy z `test_plan.py 39b2b11`): `BoarAggressionTest` 6/6, `FaunaBehaviourTest` 12, `FaunaProfileTest` 14, `FaunaModelTest` 16, `LanguageParityTest` 3, `ModCreativeTabTest` 4 — PASS; `RegistrySnapshotTest` 6/7 — 1 FAIL oczekiwany (`registryMatchesSnapshot`, migawka INT: +6 przedmiotów FAM, +1 reguła).

Zamykający `tools/dev/run-tests fastTest -PtestForks=2` (heavy, bez lokalnego `runDatagen`; drzewo `cbaffd805b9c`, 43 min): 706 testów, 9 FAIL, 8 pominiętych — **wszystkie FAIL to znane skutki plików tylko INT / sparse checkout**: `RegistrySnapshotTest.registryMatchesSnapshot` (migawka), `PerformanceThresholdsTest` ×3 (brak `docs/wycinek/`), `MeatTest` ×5 (czyta `src/main/generated`, którego datagen FAM robi INT; w FAM przeszedł 7/7 z lokalnym datagenem). Klasy kroku i fauny — PASS.

## Testy w torze (etap 1)

- Kompilacja (light): `compileJava compileClientJava compileGametestJava compileTestJava` — OK.
- JUnit (light, `-PtestForks=1`): `BoarAggressionTest` 6/6, `FaunaBehaviourTest`, `FaunaProfileTest`, `FaunaModelTest`, `LanguageParityTest`, `ModCreativeTabTest` — PASS; `RegistrySnapshotTest` — 1 FAIL oczekiwany (pkt 3: +6 przedmiotów FAM, +1 reguła).
- Strażnik gry: bez gry użytkownika (0 min czekania); na liście był klient gametestu toru DR (`pl-v11-dr`), nie gra.
- Etap 2: gametest `fauna -Psites=aggression`, zamykający `tools/dev/run-tests fastTest -PtestForks=2` (heavy).

## Wpisy mapy testów (propozycja do `docs/mapa-testow.md`)

- Obszar `fauna`: `entity/wildboar/BoarAggression`, `BoarAttack`, agresja w `WildBoar`/`WarnCharge` — JUnit `BoarAggressionTest`, gametest `runClientGameTest -Pgametest=fauna -Psites=aggression` (≈ 3 min gry; `build/fauna/aggression.txt`).

## Zamówione gametesty

- Etap 2 toru: `runClientGameTest -Pgametest=fauna -Psites=aggression` (krótki).
- INT, partia Q2b: `runClientGameTest -Pgametest=fauna` (spis i zachowanie, w tym ostrzeżenie FA3 — kontrolnie, zmieniło się zachowanie dzika).

## Linia BRIEF

- Tor HG: FAA (umiarkowana agresja dzików: neutralny dzik, 1–2 uderzenia po prowokacji, prawdziwa szarża lochy po ostrzeżeniu, 3 obrażeń na Normal, reguła `polishforests:boar_aggression`) w `v11/hg`; czeka na datagen i migawkę rejestru w INT.

## Do sprawdzenia w grze

1. `/polishforests find biome oak_hornbeam_forest`, nocą `/polishforests fauna` (dziki w promieniu); tryb przetrwania, Normal: uderz dorosłego dzika — zawraca, uderza raz albo dwa razy (1,5 serca, odrzut, niskie prychnięcie), potem ucieka z watahą; przy połowie zdrowia już tylko ucieka.
2. Uderz warchlaka watahy: na gracza ruszają lochy (najwyżej trzy), nie odyniec samotny obok; odyniec samotny atakuje tylko, gdy sam dostanie.
3. Wiosną (`/polishforests find biome oak_hornbeam_forest`, marzec–czerwiec) podejdź do lochy z warchlakami: najpierw pozorowana szarża bez obrażeń, locha staje ok. 2,5–3 bloków przed tobą (nie wpada na gracza); stój — nic się nie dzieje; podejdź jeszcze bliżej (< 2,5 bloku) — prawdziwa szarża z jednym uderzeniem i ucieczka.
5. Wejdź na głaz albo pień wyżej niż 1 blok i uderz dzika z góry (np. strzałą): dzik podbiega pod spód, po ok. 10 s rezygnuje i ucieka; na równym gruncie ostatnie metry biegnie prosto na gracza, także między krzewami.
4. `/difficulty peaceful` albo `/gamerule polishforests:boar_aggression false`: dzik po uderzeniu tylko ucieka (jak w 1.0); w trybie kreatywnym też tylko ucieka.

## Otwarte sprawy

- CP-M3-1: potwierdzić FAA-1…FAA-11 (zwłaszcza limit uderzeń obrony watahy i hamowanie lochy przy wyłączonej regule).
- Mapa testów: `test_plan.py` bez zmian w torze (wpis w `docs/mapa-testow.md` — wyżej).

## Problemy blokujące

[]

## Drobne do kroku porządkowego

- `WarnCharge.java:360` — hamowanie FAA-11 działa także przy wyłączonej regule / Peaceful, więc wybieg ostrzeżenia nie jest dokładnie 1.0. INT: odnotować w `docs/00` H jako zamierzony wyjątek (albo `brake()` tylko gdy `FaunaRules.aggression(level)`).
- `BoarAggression.java:109` — najgorszy przypadek obrony watahy: 3 lochy × 2 uderzenia = 6 uderzeń (18 HP Normal, 27 Hard); uderzenie bez trafienia jest powtarzane do 200 ticków. Na CP-M3-1 potwierdzić albo obniżyć (1 uderzenie na lochę lub limit na watahę); dodać do listy w grze „uderz warchlaka na Hard”.
- `BoarAttack.java:283` — bieg prosto (`rushes()`) nie sprawdza dziur, spadków ani bloków niebezpiecznych (ogień, magma, kaktus, jagody, śnieg sypki, woda, lawa); ryzyko rzadkie (≤ 4 bloki). Opcjonalnie próbkować grunt pod linią.
- `BoarAttack.java:225` — `checkExtraStartConditions` czyści `ATTACK_TARGET` bez `endAttack()` (brak cooldownu, `plannedStrikes` zostaje); narożny przypadek, tylko diagnostyka.
- `WildBoar.java:576` — `hurtServer` prowokuje także od obrażeń Thorns odbitych przy uderzeniu lochy; do 2 kolejnych loch atakuje bez winy gracza. Opcjonalnie ignorować `DamageTypes.THORNS`.

## Commity

- `d536343` FAA (WIP): moderate aggression of the wild boar (etap 1: kod, JUnit, gametest)
- `0372f46` docs: FAA lane proposal, stage 1
- `c7105ed` FAA (WIP): fixes after the first aggression game test (etap 2)
- `8e91f36` FAA: moderate boar aggression, stage 2 (game test fixes) — ostatni commit kodu; gametest przebieg 9 i fastTest na tym kodzie
- `8d3a653` docs: FAA proposal names its commits
