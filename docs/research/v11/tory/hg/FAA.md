stan: etap 1 z 2 (kod i JUnit zrobione, commit WIP; gametest `fauna -Psites=aggression` zamówiony dla etapu 2)
commit: d536343 (kod, WIP)

# FAA — umiarkowana agresja dzików (tor HG, plan 1.1, `docs/07` §2.5 „FA-A”, `docs/00` I.22 — zmienia C6 z G.3)

Propozycja toru HG dla INT (pliki tylko INT: `docs/07`, `docs/00`, BRIEF, mapa testów, `src/test/resources/registry_snapshot.txt`, `src/main/generated/**`). Krok dwuetapowy, bez zmian generacji świata (teren i dekoracja bez zmian; złoty test terenu nietknięty).

Baza kroku: `39b2b11` (po `git merge origin/main`, bez zmian — gałąź była aktualna). Gałąź `v11/hg`.

## Co zrobiono (etap 1)

- **Zasady** (`entity/wildboar/BoarAggression`, czyste liczby pod JUnit): dzik neutralny. Uderzenie gracza (także strzałą — liczy się właściciel pocisku) prowokuje uderzonego dorosłego dzika i dorosłe lochy jego watahy, które są ≤ 20 bloków od gracza; najwyżej 3 naraz (uderzony, matka uderzonego warchlaka, potem najbliższe). Odyniec samotny broni tylko siebie; odyńce nie bronią watah; warchlaki nie atakują; inne zwierzęta nigdy nie są celem.
- **Atak** (`BoarAttack`, nowe `ExtendedBehaviour` SBL w zachowaniach zawsze aktywnych, przed `WarnCharge`): cel w pamięci mózgu `ATTACK_TARGET` (bez kodeka — nie zapisuje się), bieg do gracza (modyfikator 1,8 → 0,45 bloku/tick), uderzenie wanilii `Mob.doHurtTarget` w zasięgu walki wręcz, co 20 ticków; 1 albo 2 uderzenia (pół na pół), przerwanie przy ≤ 50 % zdrowia, gdy gracz > 20 bloków, po 200 tickach, po wyłączeniu reguły albo przejściu na Peaceful; potem `markFleeing(100)` — ucieczka z watahą jak w 1.0 (prychnięcie z alarmem, rząd za przewodniczką). Przez 600 ticków po ataku dzik tylko ucieka.
- **Locha z warchlakami**: ostrzeżenie (`WarnCharge`) bez zmian; gdy locha stanie przed graczem, zapamiętuje go i swoje miejsce. Jeśli w ciągu 85 ticków gracz podejdzie bliżej niż 2,5 bloku od niej i co najmniej 0,5 bloku bliżej miejsca, w którym stanęła — prawdziwa szarża: jedno uderzenie z odrzutem, potem ucieczka. Samo dobiegnięcie lochy (jej poślizg) szarży nie wywołuje.
- **Obrażenia**: atrybut `ATTACK_DAMAGE` 3 (wcześniej brak, C6) i `ATTACK_KNOCKBACK` 1,0 (jak hoglin); wanilia skaluje atak moba trudnością (Easy 2,5, Normal 3, Hard 4,5); na Peaceful dzik nie atakuje wcale. Zapis świata bez zmian (`SAVED_FIELDS` jak w 1.0; atrybuty z wartościami domyślnymi).
- **Reguła gry** `polishforests:boar_aggression` (boolean, domyślnie `true`, kategoria *mobs*, `FaunaRules`); wyłączona = zachowanie 1.0. Nazwy: „Wild boars of Polish Forests attack when provoked” / „Sprowokowane dziki Polish Forests atakują” (blok toru HG na końcu `generateTranslations`).
- **Dźwięk**: uderzenie — własne prychnięcie dzika (FA4) niżej i głośniej (wysokość 0,7–0,8, głośność 2,0); początek ataku — zwykłe prychnięcie.
- **Integracja**: `Panic`, `FollowHerd`, `FleeFromPlayers` (`fleesAlone`), `DailyRoutine` (przerwanie) i `WarnCharge` nie startują albo kończą się, gdy dzik atakuje; `PolishAnimal.stopFleeing()` (sprowokowany uciekający dzik zawraca).
- **Testy**: JUnit `BoarAggressionTest` (6: zasady startu, 1–2 uderzenia, przerwanie, szarża po ostrzeżeniu, atrybuty i pola zapisu, reguła domyślnie włączona); `RegistrySnapshotTest` zna nową regułę. Gametest: nowy tryb `-Pgametest=fauna -Psites=aggression` (`BoarTrials.aggression`, raport `build/fauna/aggression.txt`).

## Drobne wybory (domyślne, do CP-M3-1)

- **FAA-1** — najwyżej 3 obrońców jednej watahy na jedno uderzenie (uderzony, matka warchlaka, najbliższe lochy) — „umiarkowanie” przy watahach do 8.
- **FAA-2** — „1–2 trafienia” liczone jako uderzenia dzika (także zablokowane tarczą), losowo pół na pół; po ataku 600 ticków samej ucieczki.
- **FAA-3** — „do 20 bloków” mierzone od broniącego dzika do gracza; ta sama odległość przerywa atak; atak najdłużej 200 ticków.
- **FAA-4** — gracz w trybie kreatywnym albo obserwatora nie prowokuje (jak moby wrogie wanilii); pocisk gracza prowokuje jak cios.
- **FAA-5** — szarża po ostrzeżeniu tylko na ostrzeżonego gracza, w ciągu 85 ticków od stanięcia lochy, przy zbliżeniu ≥ 0,5 bloku do jej miejsca.
- **FAA-6** — odrzut (`ATTACK_KNOCKBACK` 1,0) przy każdym uderzeniu dzika, nie tylko przy szarży lochy.
- **FAA-7** — złość dzika nie jest zapisywana: po wczytaniu świata dzik jest spokojny.
- **FAA-8** — dźwięk uderzenia: prychnięcie dzika obniżone; bez nowej animacji (bieg i postawa czujna z FA3).

## Dla INT (pliki tylko INT)

1. `./gradlew runDatagen` (slot heavy) i commit `src/main/generated` — jedyna zmiana: klucz `gamerule.polishforests.boar_aggression` w `en_us.json`/`pl_pl.json`. Potem `checkDatagen`.
2. Migawka rejestru (R-12, świadomie, tylko dopisane): `-PwriteRegistrySnapshot` — z tego kroku dokładnie 1 linia `gamerule polishforests:boar_aggression type=boolean default=true` (obok 6 linii przedmiotów FAM).
3. W torze `RegistrySnapshotTest.registryMatchesSnapshot` pada (brak tych linii w migawce) — znany skutek pliku tylko INT.
4. `docs/00` G.3 / C6 i `docs/04` §FA3: odnotować zmianę (I.22) — dzik może zadawać obrażenia, reguła przywraca 1.0.

## Testy w torze (etap 1)

- Kompilacja (light): `compileJava compileClientJava compileGametestJava compileTestJava` — OK.
- JUnit (light, `-PtestForks=1`): `BoarAggressionTest` 6/6, `FaunaBehaviourTest`, `FaunaProfileTest`, `FaunaModelTest`, `LanguageParityTest`, `ModCreativeTabTest` — PASS; `RegistrySnapshotTest` — 1 FAIL oczekiwany (pkt 3: +6 przedmiotów FAM, +1 reguła).
- Strażnik gry: bez gry użytkownika (0 min czekania); na liście był klient gametestu toru DR (`pl-v11-dr`), nie gra.
- Etap 2: gametest `fauna -Psites=aggression`, zamykający `tools/dev/run-tests fastTest -PtestForks=2` (heavy).

## Wpisy mapy testów (propozycja do `docs/mapa-testow.md`)

- Obszar `fauna`: `entity/wildboar/BoarAggression`, `BoarAttack`, agresja w `WildBoar`/`WarnCharge` — JUnit `BoarAggressionTest`, gametest `runClientGameTest -Pgametest=fauna -Psites=aggression` (≈ 6 min; `build/fauna/aggression.txt`).

## Zamówione gametesty

- Etap 2 toru: `runClientGameTest -Pgametest=fauna -Psites=aggression` (krótki).
- INT, partia Q2b: `runClientGameTest -Pgametest=fauna` (spis i zachowanie, w tym ostrzeżenie FA3 — kontrolnie, zmieniło się zachowanie dzika).

## Linia BRIEF

- Tor HG: FAA (umiarkowana agresja dzików: neutralny dzik, 1–2 uderzenia po prowokacji, prawdziwa szarża lochy po ostrzeżeniu, 3 obrażeń na Normal, reguła `polishforests:boar_aggression`) w `v11/hg`; czeka na datagen i migawkę rejestru w INT.

## Do sprawdzenia w grze

1. `/polishforests find biome oak_hornbeam_forest`, nocą `/polishforests fauna` (dziki w promieniu); tryb przetrwania, Normal: uderz dorosłego dzika — zawraca, uderza raz albo dwa razy (1,5 serca, odrzut, niskie prychnięcie), potem ucieka z watahą; przy połowie zdrowia już tylko ucieka.
2. Uderz warchlaka watahy: na gracza ruszają lochy (najwyżej trzy), nie odyniec samotny obok; odyniec samotny atakuje tylko, gdy sam dostanie.
3. Wiosną (`/polishforests find biome oak_hornbeam_forest`, marzec–czerwiec) podejdź do lochy z warchlakami: najpierw pozorowana szarża bez obrażeń; stój — nic się nie dzieje; podejdź jeszcze bliżej (< 2,5 bloku) — prawdziwa szarża z jednym uderzeniem i ucieczka.
4. `/difficulty peaceful` albo `/gamerule polishforests:boar_aggression false`: dzik po uderzeniu tylko ucieka (jak w 1.0); w trybie kreatywnym też tylko ucieka.
