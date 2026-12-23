# A/B nr 1 planu 1.1: tabele A/B (PW-10, G.34, CP-D.5, `docs/05` §5.2–5.4)

Pomiar kodu 1.1 po partii Q4 (`docs/07` §2.2, §5; `docs/05` §5.4 „A/B nr 1, po DR4”). Dwie sesje, sterownik `handoff/v11/INT/AB1/run_ab_v11.sh` (każde wywołanie Gradle przez `slot.sh run quiet`, `-PgametestStall=120`), ABBA (rundy nieparzyste M2 pierwszy), ta sama uprząż `ForestPerformance` i `PerformanceClientGameTest` w buildach 1.0 i 1.1 (`cmp`). Budowy: M2 = `pl-m2-baseline` przy `858965f` z łatką uprzęży FA10-f, 1.0 = `d5861b8` (1.0.0, worktree `pl-pre-v11`, tylko etapy), 1.1 = `44f7b09` (zamknięcie partii Q4, worktree `pl-ab1`). Rundy na sesję: `load` bez jaskiń 6, z jaskiniami 4, `stages` 4 (kolejność M2 → 1.0 → 1.1, potem odwrotnie), przebieg kontrolny W1 1.

Sesja 1: przebiegi 2026-12-21 23:01 … 2026-12-23 03:26 (ważne pary `load` r1 i r2 z nocy 22/23.12), czekanie 2301 s; sesja 2: 2026-12-23 03:28 … 07:07, czekanie 437 s. Noce 16/17 i 17/18.12 bez przebiegu (emulator Androida innej pracy wstrzymał próbnik ciszy do 8:00). Przebiegi zakłócone (w `ab_s1/disturbed/`, powtórzone, poza tabelami): `load_r1_head` z 21.12 (pierwsza próba `exit=1`, druga w czasie obcego buildu Gradle), `load_r1_base` z 21.12 (połowy pary z dwóch nocy, obcy generator map; `docs/00` I.40 AB1-c), `stages_r2_head` (próbnik przy starcie: `java.exe` dziecko demona Gradle 9.7.1, najpewniej własny klient testu — DP-211). Sesja 2 bez przebiegów zakłóconych. Warunek ciszy: brak gry użytkownika, obcej javy, zajętych procesów portu Rust, Unreala i emulatora Androida; CPU < 20 %, GPU ≤ 5 % (3 próbki przed przebiegiem, próbnik co 20 s w trakcie). Żaden przebieg nie używał `-PtimingsReportOnly`.

**Ten plik łączy obie sesje** (`tools/dev/ab_tables.py` na katalogu z logami obu sesji, rundy sesji 2 przenumerowane: `load` 7–12, jaskinie 5–8, `stages` 5–8; pary ABBA zostają w tej samej rundzie): mediany 12 rund M2 i 1.1 bez jaskiń, 8 rund z jaskiniami i 8 rund etapów. Werdykt normy jest z dwóch sesji (`docs/05` §5.2). Reguła DR-R (§5.3) liczy medianę ilorazów 12 par rund — tabela niżej, przed werdyktami; może się różnić od ilorazu median w pierwszej tabeli o ±0,01. Kolumna „OP2 (2026-11-27)” to wynik OP2 z jego sesji (`docs/wycinek/op2/ab_op2.md`). Etapy 1.1 wobec 1.0.0 z tych samych sesji: `stages_v11_vs_v10.md` obok. Przelotów FPS i MSPT fauny nie było (A/B nr 1 ich nie ma; są w A/B nr 2), więc wiersze FPS 0.


## Chunki na sekundę z C2ME bez jaskiń (`-Pcaves=off`, `-PloadOnly`); próg ≥ 0,7 × M2

| miejsce | M2 | 1.1 | iloraz | ilorazy rund (min–max) | OP2 (2026-11-27) |
|---|---|---|---|---|---|
| REAL oak_hornbeam_1 | 138,50 | 101,55 | 0,733 | 0,676–0,798 | 0,698 |
| REAL fresh_pine_1 | 189,55 | 134,80 | 0,711 | 0,683–0,850 | 0,752 |
| REAL lowland_beech_1 | 186,55 | 128,85 | 0,691 | 0,662–0,775 | 0,720 |
| REAL alder_carr_1 | 176,55 | 137,65 | 0,780 | 0,741–0,842 | 0,717 |
| REAL upland_fir_1 | 166,20 | 123,60 | 0,744 | 0,720–0,810 | 0,714 |
| REAL bog_woodland_1 | 181,10 | 138,35 | 0,764 | 0,693–0,797 | 0,724 |
| REAL floodplain_1 | 177,85 | 131,20 | 0,738 | 0,718–0,782 | 0,730 |
| REAL montane_spruce_1 | 160,90 | 121,90 | 0,758 | 0,715–0,802 | 0,740 |
| GAMEPLAY oak_hornbeam_1 | 214,45 | 147,70 | 0,689 | 0,623–0,802 | 0,672 |
| GAMEPLAY fresh_pine_1 | 210,80 | 148,05 | 0,702 | 0,679–0,749 | 0,683 |
| GAMEPLAY lowland_beech_1 | 208,75 | 153,35 | 0,735 | 0,703–0,771 | 0,686 |
| GAMEPLAY alder_carr_1 | 235,90 | 167,50 | 0,710 | 0,650–0,734 | 0,696 |
| GAMEPLAY upland_fir_1 | 187,00 | 143,30 | 0,766 | 0,730–0,789 | 0,713 |
| GAMEPLAY bog_woodland_1 | 306,40 | 224,55 | 0,733 | 0,635–0,829 | 0,748 |
| GAMEPLAY floodplain_1 | 204,60 | 154,95 | 0,757 | 0,713–0,848 | 0,711 |
| GAMEPLAY montane_spruce_1 | 175,15 | 128,95 | 0,736 | 0,697–0,780 | 0,699 |
| **min / mediana / max** | | | 0,689 / 0,735 / 0,780 | | |

## Strażnik z jaskiniami: chunki na sekundę z C2ME (świat z jaskiniami wobec M2 bez jaskiń); próg REAL ≥ 0,4 ×, GAMEPLAY ≥ 0,55 ×, lasy górskie REAL ≥ 0,35 ×, GAMEPLAY ≥ 0,45 ×

| miejsce | M2 | 1.1 | iloraz | 1.1 bez jaskiń | koszt jaskiń 1.1, ms na chunk | iloraz wobec M2 ze wszystkich przebiegów | OP2 |
|---|---|---|---|---|---|---|---|
| REAL oak_hornbeam_1 | 140,20 | 72,40 | 0,516 | 101,55 | 3,96 | 0,517 | 0,525 |
| REAL fresh_pine_1 | 190,15 | 79,05 | 0,416 | 134,80 | 5,23 | 0,416 | 0,416 |
| REAL lowland_beech_1 | 186,70 | 99,40 | 0,532 | 128,85 | 2,30 | 0,533 | 0,516 |
| REAL alder_carr_1 | 178,05 | 111,60 | 0,627 | 137,65 | 1,70 | 0,631 | 0,581 |
| REAL upland_fir_1 | 168,95 | 65,00 | 0,385 | 123,60 | 7,29 | 0,389 | 0,391 |
| REAL bog_woodland_1 | 178,05 | 86,85 | 0,488 | 138,35 | 4,29 | 0,481 | 0,474 |
| REAL floodplain_1 | 183,85 | 108,65 | 0,591 | 131,20 | 1,58 | 0,606 | 0,622 |
| REAL montane_spruce_1 | 161,50 | 67,25 | 0,416 | 121,90 | 6,67 | 0,418 | 0,402 |
| GAMEPLAY oak_hornbeam_1 | 214,85 | 121,90 | 0,567 | 147,70 | 1,43 | 0,568 | 0,574 |
| GAMEPLAY fresh_pine_1 | 210,70 | 126,00 | 0,598 | 148,05 | 1,18 | 0,598 | 0,575 |
| GAMEPLAY lowland_beech_1 | 211,45 | 119,30 | 0,564 | 153,35 | 1,86 | 0,570 | 0,568 |
| GAMEPLAY alder_carr_1 | 234,95 | 143,90 | 0,612 | 167,50 | 0,98 | 0,611 | 0,578 |
| GAMEPLAY upland_fir_1 | 187,05 | 111,95 | 0,599 | 143,30 | 1,95 | 0,599 | 0,585 |
| GAMEPLAY bog_woodland_1 | 312,20 | 186,10 | 0,596 | 224,55 | 0,92 | 0,602 | 0,625 |
| GAMEPLAY floodplain_1 | 202,45 | 122,55 | 0,605 | 154,95 | 1,71 | 0,602 | 0,571 |
| GAMEPLAY montane_spruce_1 | 178,55 | 81,15 | 0,454 | 128,95 | 4,57 | 0,458 | 0,468 |

## FEATURES, ms na chunk (`stages -Psites=slice -Pcaves=off`, 20 obszarów miejsc wycinka); próg ≤ 2,0 × M2 i ≤ 10 ms

| obszar | M2 | OP2 (2026-11-27) | 1.1 | 1.1 / M2 | 1.1 / OP2 |
|---|---|---|---|---|---|
| REAL oak_hornbeam_1 | 4,79 | 8,24 | 7,85 | 1,639 | 0,953 |
| REAL oak_hornbeam_2 | 4,70 | 7,06 | 6,88 | 1,463 | 0,975 |
| REAL fresh_pine_1 | 5,23 | 7,64 | 7,41 | 1,419 | 0,970 |
| REAL fresh_pine_2 | 4,40 | 6,56 | 6,32 | 1,437 | 0,963 |
| REAL transect | 4,59 | 6,71 | 6,62 | 1,442 | 0,987 |
| GAMEPLAY oak_hornbeam_1 | 4,69 | 8,11 | 7,86 | 1,677 | 0,969 |
| GAMEPLAY oak_hornbeam_2 | 5,60 | 8,63 | 7,80 | 1,392 | 0,903 |
| GAMEPLAY fresh_pine_1 | 4,95 | 7,45 | 7,30 | 1,473 | 0,979 |
| GAMEPLAY fresh_pine_2 | 4,67 | 7,49 | 7,31 | 1,565 | 0,976 |
| GAMEPLAY transect | 4,71 | 7,20 | 6,97 | 1,479 | 0,968 |
| REAL D oak_hornbeam_1 | 4,79 | 7,98 | 7,72 | 1,612 | 0,967 |
| REAL D oak_hornbeam_2 | 4,70 | 7,01 | 6,48 | 1,379 | 0,924 |
| REAL D fresh_pine_1 | 5,06 | 7,48 | 7,16 | 1,414 | 0,957 |
| REAL D fresh_pine_2 | 4,26 | 6,60 | 6,35 | 1,492 | 0,962 |
| REAL D transect | 4,55 | 6,81 | 7,08 | 1,557 | 1,039 |
| GAMEPLAY D oak_hornbeam_1 | 4,37 | 7,93 | 7,45 | 1,707 | 0,940 |
| GAMEPLAY D oak_hornbeam_2 | 5,55 | 8,70 | 7,92 | 1,428 | 0,911 |
| GAMEPLAY D fresh_pine_1 | 4,89 | 7,32 | 7,12 | 1,455 | 0,972 |
| GAMEPLAY D fresh_pine_2 | 4,70 | 7,45 | 7,20 | 1,530 | 0,966 |
| GAMEPLAY D transect | 4,58 | 6,84 | 6,79 | 1,483 | 0,993 |

## LIGHT, ms na chunk (`stages -Psites=slice -Pcaves=off`, 20 obszarów miejsc wycinka); próg ≤ 1,75 × M2 i ≤ 12 ms

| obszar | M2 | OP2 (2026-11-27) | 1.1 | 1.1 / M2 | 1.1 / OP2 |
|---|---|---|---|---|---|
| REAL oak_hornbeam_1 | 6,69 | 9,78 | 9,73 | 1,454 | 0,995 |
| REAL oak_hornbeam_2 | 6,94 | 9,18 | 8,97 | 1,293 | 0,977 |
| REAL fresh_pine_1 | 6,78 | 9,10 | 8,77 | 1,293 | 0,963 |
| REAL fresh_pine_2 | 6,45 | 9,03 | 9,11 | 1,413 | 1,009 |
| REAL transect | 6,59 | 8,81 | 8,94 | 1,355 | 1,014 |
| GAMEPLAY oak_hornbeam_1 | 6,34 | 9,48 | 9,16 | 1,445 | 0,966 |
| GAMEPLAY oak_hornbeam_2 | 7,42 | 9,97 | 9,05 | 1,219 | 0,907 |
| GAMEPLAY fresh_pine_1 | 6,58 | 9,02 | 9,16 | 1,393 | 1,016 |
| GAMEPLAY fresh_pine_2 | 6,77 | 9,12 | 9,18 | 1,357 | 1,007 |
| GAMEPLAY transect | 6,77 | 8,98 | 8,70 | 1,286 | 0,969 |
| REAL D oak_hornbeam_1 | 6,72 | 9,54 | 9,39 | 1,398 | 0,984 |
| REAL D oak_hornbeam_2 | 6,88 | 9,63 | 8,66 | 1,259 | 0,899 |
| REAL D fresh_pine_1 | 6,47 | 8,49 | 8,44 | 1,304 | 0,994 |
| REAL D fresh_pine_2 | 6,44 | 8,66 | 8,55 | 1,329 | 0,988 |
| REAL D transect | 6,55 | 9,22 | 8,91 | 1,362 | 0,967 |
| GAMEPLAY D oak_hornbeam_1 | 6,20 | 9,63 | 8,88 | 1,434 | 0,922 |
| GAMEPLAY D oak_hornbeam_2 | 7,44 | 10,01 | 9,01 | 1,211 | 0,900 |
| GAMEPLAY D fresh_pine_1 | 6,42 | 9,00 | 8,69 | 1,353 | 0,965 |
| GAMEPLAY D fresh_pine_2 | 6,66 | 9,08 | 8,94 | 1,343 | 0,984 |
| GAMEPLAY D transect | 6,68 | 8,56 | 8,34 | 1,249 | 0,975 |

## cały chunk, ms na chunk (`stages -Psites=slice -Pcaves=off`, 20 obszarów miejsc wycinka); próg ≤ 48 ms

| obszar | M2 | OP2 (2026-11-27) | 1.1 | 1.1 / M2 | 1.1 / OP2 |
|---|---|---|---|---|---|
| REAL oak_hornbeam_1 | 16,81 | 23,40 | 23,13 | 1,376 | 0,988 |
| REAL oak_hornbeam_2 | 17,30 | 22,65 | 21,80 | 1,261 | 0,963 |
| REAL fresh_pine_1 | 17,45 | 21,90 | 21,56 | 1,236 | 0,985 |
| REAL fresh_pine_2 | 15,96 | 20,82 | 20,47 | 1,283 | 0,983 |
| REAL transect | 16,38 | 20,77 | 21,24 | 1,297 | 1,023 |
| GAMEPLAY oak_hornbeam_1 | 15,96 | 22,49 | 21,89 | 1,371 | 0,974 |
| GAMEPLAY oak_hornbeam_2 | 20,24 | 26,16 | 24,01 | 1,186 | 0,918 |
| GAMEPLAY fresh_pine_1 | 17,45 | 22,46 | 22,33 | 1,279 | 0,994 |
| GAMEPLAY fresh_pine_2 | 17,73 | 23,09 | 23,61 | 1,332 | 1,023 |
| GAMEPLAY transect | 16,91 | 22,59 | 21,14 | 1,250 | 0,936 |
| REAL D oak_hornbeam_1 | 16,84 | 23,05 | 22,25 | 1,321 | 0,965 |
| REAL D oak_hornbeam_2 | 17,22 | 22,44 | 20,92 | 1,215 | 0,932 |
| REAL D fresh_pine_1 | 16,84 | 21,48 | 20,87 | 1,239 | 0,972 |
| REAL D fresh_pine_2 | 15,87 | 20,20 | 20,39 | 1,285 | 1,009 |
| REAL D transect | 16,50 | 21,62 | 21,50 | 1,303 | 0,994 |
| GAMEPLAY D oak_hornbeam_1 | 15,50 | 22,55 | 21,24 | 1,371 | 0,942 |
| GAMEPLAY D oak_hornbeam_2 | 20,27 | 26,55 | 24,35 | 1,201 | 0,917 |
| GAMEPLAY D fresh_pine_1 | 17,05 | 22,20 | 21,56 | 1,265 | 0,971 |
| GAMEPLAY D fresh_pine_2 | 17,76 | 22,91 | 22,46 | 1,265 | 0,981 |
| GAMEPLAY D transect | 17,13 | 21,27 | 20,91 | 1,221 | 0,983 |

## Miejsca Tatr (KT-6, opis bez progu; M2 nie ma Tatr)

| miejsce | chunki/s bez jaskiń | chunki/s z jaskiniami | koszt jaskiń, ms na chunk |
|---|---|---|---|
| GAMEPLAY tatra_high_1 | 189,80 | 81,30 | 7,03 |
| GAMEPLAY tatra_regle_1 | 168,70 | 77,05 | 7,05 |
| GAMEPLAY tatra_stone_pine_1 | 172,65 | 77,85 | 7,05 |
| REAL tatra_high_1 | 152,25 | 84,50 | 5,27 |
| REAL tatra_regle_1 | 118,15 | 64,20 | 7,11 |
| REAL tatra_stone_pine_1 | 125,25 | 57,20 | 9,50 |

## Reguła DR-R (`docs/05` §5.3): mediana ilorazów 1.1 / M2 z 12 par rund obu sesji, norma lasu bez jaskiń (raport do decyzji, bez progu w kodzie)

Pary ABBA tej samej rundy (6 na sesję); kolumna „uwaga”: mediana < 0,70, zapas < 0,01 (< 0,71) i warunek trzeciej sesji z §5.4 (0,68–0,72 i mediany sesji różne o > 0,03).

| miejsce | pary | mediana par | min–max par | mediana sesji 1 | mediana sesji 2 | uwaga |
|---|---|---|---|---|---|---|
| REAL oak_hornbeam_1 | 12 | 0,741 | 0,676–0,798 | 0,726 | 0,742 |  |
| REAL fresh_pine_1 | 12 | 0,713 | 0,683–0,850 | 0,721 | 0,713 |  |
| REAL lowland_beech_1 | 12 | 0,693 | 0,662–0,775 | 0,710 | 0,671 | < 0,70, trzecia sesja (§5.4) |
| REAL alder_carr_1 | 12 | 0,790 | 0,741–0,842 | 0,774 | 0,800 |  |
| REAL upland_fir_1 | 12 | 0,733 | 0,720–0,810 | 0,726 | 0,745 |  |
| REAL bog_woodland_1 | 12 | 0,771 | 0,693–0,797 | 0,775 | 0,756 |  |
| REAL floodplain_1 | 12 | 0,742 | 0,718–0,782 | 0,749 | 0,734 |  |
| REAL montane_spruce_1 | 12 | 0,764 | 0,715–0,802 | 0,764 | 0,769 |  |
| GAME oak_hornbeam_1 | 12 | 0,685 | 0,623–0,802 | 0,676 | 0,715 | < 0,70, trzecia sesja (§5.4) |
| GAME fresh_pine_1 | 12 | 0,700 | 0,679–0,749 | 0,723 | 0,696 | < 0,71 |
| GAME lowland_beech_1 | 12 | 0,736 | 0,703–0,771 | 0,727 | 0,742 |  |
| GAME alder_carr_1 | 12 | 0,705 | 0,650–0,734 | 0,704 | 0,708 | < 0,71 |
| GAME upland_fir_1 | 12 | 0,778 | 0,730–0,789 | 0,778 | 0,773 |  |
| GAME bog_woodland_1 | 12 | 0,742 | 0,635–0,829 | 0,742 | 0,732 |  |
| GAME floodplain_1 | 12 | 0,754 | 0,713–0,848 | 0,743 | 0,761 |  |
| GAME montane_spruce_1 | 12 | 0,736 | 0,697–0,780 | 0,769 | 0,730 |  |

Miejsc < 0,70: 2 (REAL lowland_beech_1, GAMEPLAY oak_hornbeam_1); < 0,71: 4 (REAL lowland_beech_1, GAMEPLAY oak_hornbeam_1, GAMEPLAY fresh_pine_1, GAMEPLAY alder_carr_1). **DR-R wchodzi** (oba warunki reguły spełnione: ≥ 1 miejsce < 0,70 i ≥ 3 miejsca < 0,71).

## Werdykty progów (PerformanceThresholds, CP-D.5)

| metryka | PASS | FAIL | ACCEPTED | REPORT | DESCRIBE |
|---|---|---|---|---|---|
| CHUNKS_NO_CAVES | 14 | 2 | 0 | 0 | 0 |
| CHUNKS_WITH_CAVES | 16 | 0 | 0 | 0 | 0 |
| FEATURES | 20 | 0 | 0 | 0 | 0 |
| LIGHT | 20 | 0 | 0 | 0 | 0 |
| WHOLE_CHUNK | 20 | 0 | 0 | 0 | 0 |

| metryka | skala | miejsce | wartość | próg | werdykt | reguła |
|---|---|---|---|---|---|---|
| CHUNKS_NO_CAVES | REALISTIC | lowland_beech_1 | 0,691 × | 0,700 | **FAIL** | forest norm >= 0.70 |
| CHUNKS_NO_CAVES | GAMEPLAY | oak_hornbeam_1 | 0,689 × | 0,700 | **FAIL** | forest norm >= 0.70 |
| CHUNKS_NO_CAVES | REALISTIC | oak_hornbeam_1 | 0,733 × | 0,700 | PASS | forest norm >= 0.70 (target 0.75 not met) |
| CHUNKS_NO_CAVES | REALISTIC | fresh_pine_1 | 0,711 × | 0,700 | PASS | forest norm >= 0.70 (target 0.75 not met) |
| CHUNKS_NO_CAVES | REALISTIC | alder_carr_1 | 0,780 × | 0,700 | PASS | forest norm >= 0.70, target 0.75 met |
| CHUNKS_NO_CAVES | REALISTIC | upland_fir_1 | 0,744 × | 0,700 | PASS | forest norm >= 0.70 (target 0.75 not met) |
| CHUNKS_NO_CAVES | REALISTIC | bog_woodland_1 | 0,764 × | 0,700 | PASS | forest norm >= 0.70, target 0.75 met |
| CHUNKS_NO_CAVES | REALISTIC | floodplain_1 | 0,738 × | 0,700 | PASS | forest norm >= 0.70 (target 0.75 not met) |
| CHUNKS_NO_CAVES | REALISTIC | montane_spruce_1 | 0,758 × | 0,700 | PASS | forest norm >= 0.70, target 0.75 met |
| CHUNKS_NO_CAVES | GAMEPLAY | fresh_pine_1 | 0,702 × | 0,700 | PASS | forest norm >= 0.70 (target 0.75 not met) |
| CHUNKS_NO_CAVES | GAMEPLAY | lowland_beech_1 | 0,735 × | 0,700 | PASS | forest norm >= 0.70 (target 0.75 not met) |
| CHUNKS_NO_CAVES | GAMEPLAY | alder_carr_1 | 0,710 × | 0,700 | PASS | forest norm >= 0.70 (target 0.75 not met) |
| CHUNKS_NO_CAVES | GAMEPLAY | upland_fir_1 | 0,766 × | 0,700 | PASS | forest norm >= 0.70, target 0.75 met |
| CHUNKS_NO_CAVES | GAMEPLAY | bog_woodland_1 | 0,733 × | 0,700 | PASS | forest norm >= 0.70 (target 0.75 not met) |
| CHUNKS_NO_CAVES | GAMEPLAY | floodplain_1 | 0,757 × | 0,700 | PASS | forest norm >= 0.70, target 0.75 met |
| CHUNKS_NO_CAVES | GAMEPLAY | montane_spruce_1 | 0,736 × | 0,700 | PASS | forest norm >= 0.70 (target 0.75 not met) |
| CHUNKS_WITH_CAVES | REALISTIC | oak_hornbeam_1 | 0,516 × | 0,400 | PASS | regression guard with caves >= 0.40 |
| CHUNKS_WITH_CAVES | REALISTIC | fresh_pine_1 | 0,416 × | 0,400 | PASS | regression guard with caves >= 0.40 |
| CHUNKS_WITH_CAVES | REALISTIC | lowland_beech_1 | 0,532 × | 0,400 | PASS | regression guard with caves >= 0.40 |
| CHUNKS_WITH_CAVES | REALISTIC | alder_carr_1 | 0,627 × | 0,400 | PASS | regression guard with caves >= 0.40 |
| CHUNKS_WITH_CAVES | REALISTIC | upland_fir_1 | 0,385 × | 0,350 | PASS | mountain guard with caves >= 0.35 |
| CHUNKS_WITH_CAVES | REALISTIC | bog_woodland_1 | 0,488 × | 0,400 | PASS | regression guard with caves >= 0.40 |
| CHUNKS_WITH_CAVES | REALISTIC | floodplain_1 | 0,591 × | 0,400 | PASS | regression guard with caves >= 0.40 |
| CHUNKS_WITH_CAVES | REALISTIC | montane_spruce_1 | 0,416 × | 0,350 | PASS | mountain guard with caves >= 0.35 |
| CHUNKS_WITH_CAVES | GAMEPLAY | oak_hornbeam_1 | 0,567 × | 0,550 | PASS | regression guard with caves >= 0.55 |
| CHUNKS_WITH_CAVES | GAMEPLAY | fresh_pine_1 | 0,598 × | 0,550 | PASS | regression guard with caves >= 0.55 |
| CHUNKS_WITH_CAVES | GAMEPLAY | lowland_beech_1 | 0,564 × | 0,550 | PASS | regression guard with caves >= 0.55 |
| CHUNKS_WITH_CAVES | GAMEPLAY | alder_carr_1 | 0,612 × | 0,550 | PASS | regression guard with caves >= 0.55 |
| CHUNKS_WITH_CAVES | GAMEPLAY | upland_fir_1 | 0,599 × | 0,450 | PASS | mountain guard with caves >= 0.45 |
| CHUNKS_WITH_CAVES | GAMEPLAY | bog_woodland_1 | 0,596 × | 0,550 | PASS | regression guard with caves >= 0.55 |
| CHUNKS_WITH_CAVES | GAMEPLAY | floodplain_1 | 0,605 × | 0,550 | PASS | regression guard with caves >= 0.55 |
| CHUNKS_WITH_CAVES | GAMEPLAY | montane_spruce_1 | 0,454 × | 0,450 | PASS | mountain guard with caves >= 0.45 |
| FEATURES | REALISTIC | oak_hornbeam_1 | 7,85 ms (1,639 ×) | 2,000 | PASS | FEATURES <= 2.0 x and <= 10 ms |
| FEATURES | REALISTIC | oak_hornbeam_2 | 6,88 ms (1,463 ×) | 2,000 | PASS | FEATURES <= 2.0 x and <= 10 ms |
| FEATURES | REALISTIC | fresh_pine_1 | 7,41 ms (1,419 ×) | 2,000 | PASS | FEATURES <= 2.0 x and <= 10 ms |
| FEATURES | REALISTIC | fresh_pine_2 | 6,32 ms (1,437 ×) | 2,000 | PASS | FEATURES <= 2.0 x and <= 10 ms |
| FEATURES | REALISTIC | transect | 6,62 ms (1,442 ×) | 2,000 | PASS | FEATURES <= 2.0 x and <= 10 ms |
| FEATURES | GAMEPLAY | oak_hornbeam_1 | 7,86 ms (1,677 ×) | 2,000 | PASS | FEATURES <= 2.0 x and <= 10 ms |
| FEATURES | GAMEPLAY | oak_hornbeam_2 | 7,80 ms (1,392 ×) | 2,000 | PASS | FEATURES <= 2.0 x and <= 10 ms |
| FEATURES | GAMEPLAY | fresh_pine_1 | 7,30 ms (1,473 ×) | 2,000 | PASS | FEATURES <= 2.0 x and <= 10 ms |
| FEATURES | GAMEPLAY | fresh_pine_2 | 7,31 ms (1,565 ×) | 2,000 | PASS | FEATURES <= 2.0 x and <= 10 ms |
| FEATURES | GAMEPLAY | transect | 6,97 ms (1,479 ×) | 2,000 | PASS | FEATURES <= 2.0 x and <= 10 ms |
| FEATURES | REALISTIC | oak_hornbeam_1_d | 7,72 ms (1,612 ×) | 2,000 | PASS | FEATURES <= 2.0 x and <= 10 ms |
| FEATURES | REALISTIC | oak_hornbeam_2_d | 6,48 ms (1,379 ×) | 2,000 | PASS | FEATURES <= 2.0 x and <= 10 ms |
| FEATURES | REALISTIC | fresh_pine_1_d | 7,16 ms (1,414 ×) | 2,000 | PASS | FEATURES <= 2.0 x and <= 10 ms |
| FEATURES | REALISTIC | fresh_pine_2_d | 6,35 ms (1,492 ×) | 2,000 | PASS | FEATURES <= 2.0 x and <= 10 ms |
| FEATURES | REALISTIC | transect_d | 7,08 ms (1,557 ×) | 2,000 | PASS | FEATURES <= 2.0 x and <= 10 ms |
| FEATURES | GAMEPLAY | oak_hornbeam_1_d | 7,45 ms (1,707 ×) | 2,000 | PASS | FEATURES <= 2.0 x and <= 10 ms |
| FEATURES | GAMEPLAY | oak_hornbeam_2_d | 7,92 ms (1,428 ×) | 2,000 | PASS | FEATURES <= 2.0 x and <= 10 ms |
| FEATURES | GAMEPLAY | fresh_pine_1_d | 7,12 ms (1,455 ×) | 2,000 | PASS | FEATURES <= 2.0 x and <= 10 ms |
| FEATURES | GAMEPLAY | fresh_pine_2_d | 7,20 ms (1,530 ×) | 2,000 | PASS | FEATURES <= 2.0 x and <= 10 ms |
| FEATURES | GAMEPLAY | transect_d | 6,79 ms (1,483 ×) | 2,000 | PASS | FEATURES <= 2.0 x and <= 10 ms |
| LIGHT | REALISTIC | oak_hornbeam_1 | 9,73 ms (1,454 ×) | 1,750 | PASS | LIGHT <= 1.75 x and <= 12 ms |
| LIGHT | REALISTIC | oak_hornbeam_2 | 8,97 ms (1,293 ×) | 1,750 | PASS | LIGHT <= 1.75 x and <= 12 ms |
| LIGHT | REALISTIC | fresh_pine_1 | 8,77 ms (1,293 ×) | 1,750 | PASS | LIGHT <= 1.75 x and <= 12 ms |
| LIGHT | REALISTIC | fresh_pine_2 | 9,11 ms (1,413 ×) | 1,750 | PASS | LIGHT <= 1.75 x and <= 12 ms |
| LIGHT | REALISTIC | transect | 8,94 ms (1,355 ×) | 1,750 | PASS | LIGHT <= 1.75 x and <= 12 ms |
| LIGHT | GAMEPLAY | oak_hornbeam_1 | 9,16 ms (1,445 ×) | 1,750 | PASS | LIGHT <= 1.75 x and <= 12 ms |
| LIGHT | GAMEPLAY | oak_hornbeam_2 | 9,05 ms (1,219 ×) | 1,750 | PASS | LIGHT <= 1.75 x and <= 12 ms |
| LIGHT | GAMEPLAY | fresh_pine_1 | 9,16 ms (1,393 ×) | 1,750 | PASS | LIGHT <= 1.75 x and <= 12 ms |
| LIGHT | GAMEPLAY | fresh_pine_2 | 9,18 ms (1,357 ×) | 1,750 | PASS | LIGHT <= 1.75 x and <= 12 ms |
| LIGHT | GAMEPLAY | transect | 8,70 ms (1,286 ×) | 1,750 | PASS | LIGHT <= 1.75 x and <= 12 ms |
| LIGHT | REALISTIC | oak_hornbeam_1_d | 9,39 ms (1,398 ×) | 1,750 | PASS | LIGHT <= 1.75 x and <= 12 ms |
| LIGHT | REALISTIC | oak_hornbeam_2_d | 8,66 ms (1,259 ×) | 1,750 | PASS | LIGHT <= 1.75 x and <= 12 ms |
| LIGHT | REALISTIC | fresh_pine_1_d | 8,44 ms (1,304 ×) | 1,750 | PASS | LIGHT <= 1.75 x and <= 12 ms |
| LIGHT | REALISTIC | fresh_pine_2_d | 8,55 ms (1,329 ×) | 1,750 | PASS | LIGHT <= 1.75 x and <= 12 ms |
| LIGHT | REALISTIC | transect_d | 8,91 ms (1,362 ×) | 1,750 | PASS | LIGHT <= 1.75 x and <= 12 ms |
| LIGHT | GAMEPLAY | oak_hornbeam_1_d | 8,88 ms (1,434 ×) | 1,750 | PASS | LIGHT <= 1.75 x and <= 12 ms |
| LIGHT | GAMEPLAY | oak_hornbeam_2_d | 9,01 ms (1,211 ×) | 1,750 | PASS | LIGHT <= 1.75 x and <= 12 ms |
| LIGHT | GAMEPLAY | fresh_pine_1_d | 8,69 ms (1,353 ×) | 1,750 | PASS | LIGHT <= 1.75 x and <= 12 ms |
| LIGHT | GAMEPLAY | fresh_pine_2_d | 8,94 ms (1,343 ×) | 1,750 | PASS | LIGHT <= 1.75 x and <= 12 ms |
| LIGHT | GAMEPLAY | transect_d | 8,34 ms (1,249 ×) | 1,750 | PASS | LIGHT <= 1.75 x and <= 12 ms |
| WHOLE_CHUNK | REALISTIC | oak_hornbeam_1 | 23,13 ms (1,376 ×) | 48,000 | PASS | whole chunk <= 48 ms |
| WHOLE_CHUNK | REALISTIC | oak_hornbeam_2 | 21,80 ms (1,261 ×) | 48,000 | PASS | whole chunk <= 48 ms |
| WHOLE_CHUNK | REALISTIC | fresh_pine_1 | 21,56 ms (1,236 ×) | 48,000 | PASS | whole chunk <= 48 ms |
| WHOLE_CHUNK | REALISTIC | fresh_pine_2 | 20,47 ms (1,283 ×) | 48,000 | PASS | whole chunk <= 48 ms |
| WHOLE_CHUNK | REALISTIC | transect | 21,24 ms (1,297 ×) | 48,000 | PASS | whole chunk <= 48 ms |
| WHOLE_CHUNK | GAMEPLAY | oak_hornbeam_1 | 21,89 ms (1,371 ×) | 48,000 | PASS | whole chunk <= 48 ms |
| WHOLE_CHUNK | GAMEPLAY | oak_hornbeam_2 | 24,01 ms (1,186 ×) | 48,000 | PASS | whole chunk <= 48 ms |
| WHOLE_CHUNK | GAMEPLAY | fresh_pine_1 | 22,33 ms (1,279 ×) | 48,000 | PASS | whole chunk <= 48 ms |
| WHOLE_CHUNK | GAMEPLAY | fresh_pine_2 | 23,61 ms (1,332 ×) | 48,000 | PASS | whole chunk <= 48 ms |
| WHOLE_CHUNK | GAMEPLAY | transect | 21,14 ms (1,250 ×) | 48,000 | PASS | whole chunk <= 48 ms |
| WHOLE_CHUNK | REALISTIC | oak_hornbeam_1_d | 22,25 ms (1,321 ×) | 48,000 | PASS | whole chunk <= 48 ms |
| WHOLE_CHUNK | REALISTIC | oak_hornbeam_2_d | 20,92 ms (1,215 ×) | 48,000 | PASS | whole chunk <= 48 ms |
| WHOLE_CHUNK | REALISTIC | fresh_pine_1_d | 20,87 ms (1,239 ×) | 48,000 | PASS | whole chunk <= 48 ms |
| WHOLE_CHUNK | REALISTIC | fresh_pine_2_d | 20,39 ms (1,285 ×) | 48,000 | PASS | whole chunk <= 48 ms |
| WHOLE_CHUNK | REALISTIC | transect_d | 21,50 ms (1,303 ×) | 48,000 | PASS | whole chunk <= 48 ms |
| WHOLE_CHUNK | GAMEPLAY | oak_hornbeam_1_d | 21,24 ms (1,371 ×) | 48,000 | PASS | whole chunk <= 48 ms |
| WHOLE_CHUNK | GAMEPLAY | oak_hornbeam_2_d | 24,35 ms (1,201 ×) | 48,000 | PASS | whole chunk <= 48 ms |
| WHOLE_CHUNK | GAMEPLAY | fresh_pine_1_d | 21,56 ms (1,265 ×) | 48,000 | PASS | whole chunk <= 48 ms |
| WHOLE_CHUNK | GAMEPLAY | fresh_pine_2_d | 22,46 ms (1,265 ×) | 48,000 | PASS | whole chunk <= 48 ms |
| WHOLE_CHUNK | GAMEPLAY | transect_d | 20,91 ms (1,221 ×) | 48,000 | PASS | whole chunk <= 48 ms |
