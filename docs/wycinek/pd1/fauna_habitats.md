# PD1 — spis fauny według siedlisk (KFA-5, B3-3, B3-4)

Przebieg `runClientGameTest -Pgametest=fauna -Psites=habitats -PgametestStall=120 -PtimingsReportOnly` na kodzie PD1 (2026-11-30, EXIT 0). 400 ticków postoju, kwadrat 192 × 192 bloki wokół najbliższej kolumny biomu każdego siedliska, oba tryby razem. Krotność = gęstość / (rzeczywista × waga siedliska); pasmo KFA-5 ×20–50. Profile: sarna 0,085 / ha (generacja ×30, spawner ×45), dzik 0,030 / ha (×34, ×50), wiewiórka 0,25 / ha (**×30, ×30**, limit 10 przy graczu; FA9: ×20, ×24), sójka 0,30 / ha (**×30, ×30**, limit 10; FA9: ×20, ×24).

| Gatunek | REAL („Polska”) | GAMEPLAY | „Default + Polish Forests” | FA9 (REAL / GAMEPLAY / W1) |
|---|---|---|---|---|
| sarna | ×24,0 **in** (61 na 40,9 ha) | ×39,7 **in** (57 na 23,6 ha) | ×22,5 **in** (8 na 6,5 ha) | ×25,6 / ×33,4 / ×16,9 out |
| dzik | ×42,7 **in** (33 na 39,2 ha) | ×46,8 **in** (19 na 23,1 ha) | ×71,7 out (10 na 6,5 ha) | ×42,7 / ×39,4 / ×35,8 |
| wiewiórka | ×26,5 **in** (180 na 39,2 ha) | ×29,2 **in** (118 na 23,1 ha) | ×21,7 **in** (26 na 6,5 ha) | ×16,8 / ×18,3 / ×13,4 out |
| sójka | ×24,2 **in** (165 na 35,0 ha) | ×27,1 **in** (98 na 17,3 ha) | ×24,4 **in** (29 na 6,5 ha) | ×16,0 / ×19,9 / ×14,3 out |

Siedliska z co najmniej 5 zwierzętami poza pasmem: sarna REAL buczyna niżowa ×81 (8), GAMEPLAY bór nadmorski ×75 (12), bór mieszany ×60 (7), las mieszany ×71 (5); dzik REAL buczyna niżowa ×206 (12), W1 grąd ×100 (5); wiewiórka REAL łęg wiązowo-jesionowy ×16 (6), jedlina ×20 (14, na granicy), W1 świerczyna ×18 (5); sójka REAL bór świeży ×53 (7), łęg wiązowo-jesionowy ×15 (11), olszyna górska ×18 (6), GAMEPLAY jedlina ×50 (7, na granicy).

Odczyt (DP-204): spis po 400 tickach mierzy głównie kalibrację generacji (×30), nie równowagę spawnera. Dzik W1 ×71,7 przy 10 zwierzętach na 6,5 ha (FA9: 5 zwierząt, ×35,8) — profil dzika bez zmian, próba mała (jak B3-4 sarny); zgłoszone w „Stan po PD1”.
