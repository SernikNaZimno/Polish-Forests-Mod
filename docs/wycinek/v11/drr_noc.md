# DR-R i gleby W1 (DP-276): pomiar w nocy 25/26.12.2026

Warunek przed wydaniem 1.1.0 (`docs/00` I.42 RC1-b, I.43, I.50). Ocena: `docs/07` „Stan po nocy DR-R”.

- **Buildy:** M2 `858965f1` z łatką uprzęży FA10-f (`pl-m2-baseline`); przed DR-R `44f7b09c` (`pl-ab1`, zamknięcie partii Q4); po DR-R `4a53e725` (`pl-ab2`, commit paczki 1.1.0-rc.1).
- **Przebiegi:** 2026-12-25 23:06 – 2026-12-26 05:16, slot quiet, kolejność ABBA. Tabele robi `compare_drrq.py` z dzienników `handoff/v11/INT/DRRQ/runs/full/`.
- **Pierwsza para `load` jest powtórzona**, bo przy pierwszym podejściu dysk D: był zajęty przez coś spoza pomiaru (DP-289, `docs/00` I.51 DRN-a). Obie wersje są w punkcie 5.

## 1. `costTest` (zestaw `gate`): po / przed DR-R; próg ≤ 0,90

| miejsce | przed ms/chunk | po ms/chunk | po / przed, mediana par [min–max] |
|---|---|---|---|
| realistic lowland_beech_1 | 1,373 | 0,786 | 0,573 [0,551–0,589] |
| realistic oak_hornbeam_1 | 1,414 | 0,806 | 0,570 [0,545–0,585] |
| realistic alder_carr_1 | 1,024 | 0,626 | 0,611 [0,599–0,632] |
| realistic montane_spruce_1 | 1,276 | 0,790 | 0,620 [0,596–0,639] |
| gameplay lowland_beech_1 | 0,964 | 0,541 | 0,562 [0,536–0,584] |
| gameplay oak_hornbeam_1 | 1,397 | 0,859 | 0,616 [0,592–0,627] |
| gameplay alder_carr_1 | 0,916 | 0,572 | 0,622 [0,609–0,640] |
| gameplay montane_spruce_1 | 1,233 | 0,794 | 0,645 [0,608–0,657] |
| all sites | 1,206 | 0,727 | 0,604 [0,581–0,618] |

**costTest: PASS, 0,604 × bazy (próg ≤ 0,90), rund 4 z 4, hasze równe**

## 2. `load` (C2ME, bez jaskiń): 1.1.0-rc.1 / M2; raport, norma 0,70 tylko z dwóch sesji

| miejsce | pary | po DR-R / M2, mediana [min–max] | A/B nr 1 (przed DR-R, 12 par) | uwaga |
|---|---|---|---|---|
| poland / alder_carr_1 | 6 | 0,773 [0,744–0,907] | 0,790 |  |
| poland / bog_woodland_1 | 6 | 0,807 [0,748–0,828] | 0,771 |  |
| poland / floodplain_1 | 6 | 0,785 [0,737–0,811] | 0,742 |  |
| poland / fresh_pine_1 | 6 | 0,743 [0,715–0,896] | 0,713 |  |
| poland / lowland_beech_1 | 6 | 0,798 [0,744–0,846] | 0,693 |  |
| poland / montane_spruce_1 | 6 | 0,775 [0,723–0,831] | 0,764 |  |
| poland / oak_hornbeam_1 | 6 | 0,776 [0,733–0,837] | 0,741 |  |
| poland / upland_fir_1 | 6 | 0,795 [0,774–0,833] | 0,733 |  |
| poland_gameplay / alder_carr_1 | 6 | 0,766 [0,712–0,791] | 0,705 |  |
| poland_gameplay / bog_woodland_1 | 6 | 0,741 [0,694–0,788] | 0,742 |  |
| poland_gameplay / floodplain_1 | 6 | 0,771 [0,723–1,172] | 0,754 |  |
| poland_gameplay / fresh_pine_1 | 6 | 0,720 [0,692–0,805] | 0,700 |  |
| poland_gameplay / lowland_beech_1 | 6 | 0,807 [0,684–0,881] | 0,736 |  |
| poland_gameplay / montane_spruce_1 | 6 | 0,794 [0,770–0,859] | 0,736 |  |
| poland_gameplay / oak_hornbeam_1 | 6 | 0,746 [0,613–0,886] | 0,685 |  |
| poland_gameplay / upland_fir_1 | 6 | 0,789 [0,738–0,876] | 0,778 |  |

**load: raport, mediana miejsc 0,775 × M2, miejsc < 0,70: 0 z 16, rund 6 z 6**

## 3. `stages`: po / przed DR-R; próg: zysk FEATURES ≥ 3%

| obszar | przed, ms/chunk | po, ms/chunk | po / przed |
|---|---|---|---|
| poland / slice fresh_pine_1 | 7,44 | 6,67 | 0,897 |
| poland / slice fresh_pine_2 | 6,61 | 5,78 | 0,875 |
| poland / slice oak_hornbeam_1 | 7,97 | 6,80 | 0,853 |
| poland / slice oak_hornbeam_2 | 6,92 | 6,41 | 0,927 |
| poland / slice transect | 6,53 | 6,15 | 0,941 |
| poland_gameplay / slice fresh_pine_1 | 7,07 | 6,53 | 0,924 |
| poland_gameplay / slice fresh_pine_2 | 7,14 | 6,61 | 0,926 |
| poland_gameplay / slice oak_hornbeam_1 | 7,82 | 6,89 | 0,881 |
| poland_gameplay / slice oak_hornbeam_2 | 7,63 | 7,30 | 0,957 |
| poland_gameplay / slice transect | 6,76 | 6,40 | 0,947 |
| poland_gameplay_present_day / slice fresh_pine_1 | 7,05 | 6,57 | 0,931 |
| poland_gameplay_present_day / slice fresh_pine_2 | 7,26 | 6,48 | 0,892 |
| poland_gameplay_present_day / slice oak_hornbeam_1 | 8,06 | 6,62 | 0,821 |
| poland_gameplay_present_day / slice oak_hornbeam_2 | 7,70 | 7,23 | 0,940 |
| poland_gameplay_present_day / slice transect | 6,50 | 6,22 | 0,957 |
| poland_present_day / slice fresh_pine_1 | 7,62 | 6,59 | 0,865 |
| poland_present_day / slice fresh_pine_2 | 6,30 | 5,60 | 0,888 |
| poland_present_day / slice oak_hornbeam_1 | 7,85 | 6,73 | 0,858 |
| poland_present_day / slice oak_hornbeam_2 | 6,26 | 5,99 | 0,958 |
| poland_present_day / slice transect | 6,69 | 6,09 | 0,910 |

**stages FEATURES: PASS, zysk 8,3% (mediana 20 obszarów, próg ≥ 3%), suma obszarów po / przed 0,904 [0,860–0,968], rund 4 z 4**

- LIGHT: mediana obszarów po / przed 0,967 (raport)
- cały chunk: mediana obszarów po / przed 0,959 (raport)

## 4. DP-276: gleby moda w świecie W1 wł. / wył. (C2ME); raport bez progu

| świat / miejsce | wł., chunki/s | wył., chunki/s | wł. / wył. par rund |
|---|---|---|---|
| default / w1_oak_hornbeam | 130,5 130,8 | 127,6 127,4 | 1,023 1,027 |
| default / w1_plains | 130,1 121,7 | 121,6 119,4 | 1,070 1,019 |
| default_polish_forests / w1_oak_hornbeam | 120,3 122,2 | 118,3 121,2 | 1,017 1,008 |
| default_polish_forests / w1_plains | 99,2 94,8 | 91,4 92,9 | 1,085 1,020 |

Wiersze `default` to świat wanilii w tych samych przebiegach: ich iloraz pokazuje sam rozrzut pomiaru.

**DP-276: raport, wł. / wył. 1,019 [1,008–1,085], rozrzut świata wanilii do ±0,070, rund 2 z 2**

## Podsumowanie

- costTest: PASS, 0,604 × bazy (próg ≤ 0,90), rund 4 z 4, hasze równe
- load: raport, mediana miejsc 0,775 × M2, miejsc < 0,70: 0 z 16, rund 6 z 6
- stages FEATURES: PASS, zysk 8,3% (mediana 20 obszarów, próg ≥ 3%), suma obszarów po / przed 0,904 [0,860–0,968], rund 4 z 4
- DP-276: raport, wł. / wył. 1,019 [1,008–1,085], rozrzut świata wanilii do ±0,070, rund 2 z 2

## 5. `load` z powtórzoną i z pierwszą, zakłóconą parą

Po DR-R / M2, mediana 6 par [min–max]. Mediana miejsc 0,775 z powtórzoną parą i 0,792 z zakłóconą.

| miejsce | z powtórzoną parą | z pierwszą, zakłóconą parą |
|---|---|---|
| poland / alder_carr_1 | 0,773 [0,744–0,907] | 0,792 [0,744–1,056] |
| poland / bog_woodland_1 | 0,807 [0,748–0,828] | 0,792 [0,748–0,828] |
| poland / floodplain_1 | 0,785 [0,737–0,811] | 0,801 [0,737–1,462] |
| poland / fresh_pine_1 | 0,743 [0,715–0,896] | 0,778 [0,715–1,455] |
| poland / lowland_beech_1 | 0,798 [0,744–0,846] | 0,807 [0,744–0,846] |
| poland / montane_spruce_1 | 0,775 [0,723–0,831] | 0,773 [0,723–0,831] |
| poland / oak_hornbeam_1 | 0,776 [0,733–0,837] | 0,779 [0,733–0,837] |
| poland / upland_fir_1 | 0,795 [0,774–0,833] | 0,795 [0,774–1,196] |
| poland_gameplay / alder_carr_1 | 0,766 [0,712–0,791] | 0,757 [0,684–0,791] |
| poland_gameplay / bog_woodland_1 | 0,741 [0,694–0,788] | 0,735 [0,694–0,788] |
| poland_gameplay / floodplain_1 | 0,771 [0,723–1,172] | 0,795 [0,723–6,106] |
| poland_gameplay / fresh_pine_1 | 0,720 [0,692–0,805] | 0,759 [0,692–0,852] |
| poland_gameplay / lowland_beech_1 | 0,807 [0,684–0,881] | 0,814 [0,684–1,984] |
| poland_gameplay / montane_spruce_1 | 0,794 [0,770–0,859] | 0,819 [0,774–1,201] |
| poland_gameplay / oak_hornbeam_1 | 0,746 [0,613–0,886] | 0,729 [0,613–0,886] |
| poland_gameplay / upland_fir_1 | 0,789 [0,738–0,876] | 0,807 [0,738–1,555] |
