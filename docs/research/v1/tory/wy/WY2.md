stan: zamknięty
commit: b2b3ce0

# WY2: teksty wydania, część 2 (propozycja toru WY dla INT)

Krok WY2 toru WY (plan 1.0), 2026-12-04. Same teksty i dokumentacja; bez Gradle i bez gier. Sprawdzenie faktów w kodzie i poprawki zrobione przed commitem.

## Co zrobione

- CHANGELOG `[1.0.0]`: usunięty komentarz szkicu WY1, pełna linia Requires, sekcja „Compatibility” (R-14: zalecana paczka, wymienione mody i reszta jej modów w testach automatycznych), wynik Distant Horizons (R-15) w znanych problemach.
- Usunięte z „Changes since 0.2.0-alpha.2” trzy punkty dopisane przez pisarza (drzewa otwartego terenu, żaby i dźwięk na serwerze, `fauna` tylko dla operatorów): świat „Default + Polish Forests”, fauna i dźwięk nie istniały w 0.2.0-alpha.2 (P3-b); treść jest w „Three world types” i w linii Commands.
- Opis Modrinth: przetestowane mody według R-14, status Distant Horizons 3.3.2, Iris nieprzetestowany; teksty o DR4-lite wpisane przez INT.
- `docs/02` „Testy zgodności”: wyniki R-14 i R-15, serwer i Iris niesprawdzone; poprawione dwa błędy względem `docs/06` „Stan po partii RT” (trzy typy świata: Polska 1:1, Polska w skali rozgrywki, „Default + Polish Forests”; nieudana kontrola żab DP-219 dotyczyła grądu świata „Default + Polish Forests”); dopisane, że Dynamic FPS był tylko w R-14a.
- Galeria: opcjonalny kadr otwartego terenu w „Default + Polish Forests”.
- Zakres po bramce DR4: zielona, DR4-lite jest w 1.0 (`docs/06` „Stan po partii P3”, 33af49a).

Sprawdzone i zgodne z kodem: `fabric.mod.json` (poprawny JSON, 38 biomów, 18 lasów, Loader >= 0.19.5, Java >= 25, Fabric API >= 0.161.0, GeckoLib, SmartBrainLib); `release.yml` (poprawny YAML, awk daje 45 wierszy dla 1.0.0); 38 plików biomów w generated; `fauna`, `find`, `elevation`, `highest` wymagają LEVEL_GAMEMASTERS; przycisk „Alien & Invasive Species” ukryty od HG1 (ZP-5 słusznie poza tekstami); `FrogSpawner.dropsOnUnload` chroni tylko żaby z nazwą, na smyczy, jadące lub z persistenceRequired, i tylko gdy na serwerze jest gracz (znany problem „even if you fed or bred it” jest prawdziwy); wyniki R-14 (84 ścinki, 125–128 modów) i R-15 (DH 3.3.2, DP-221, aktualizacja 3.4.0) zgodne z „Stan po partii RT”.

## Drobne wybory (do potwierdzenia przy CP-1.0-1)

- WY2-a: w „Changes since 0.2.0-alpha.2” tylko zmiany wobec tej wersji; rzeczy nowe w 1.0 opisane w „What is in this version” i „Three world types”.
- WY2-b: „Compatibility” mówi o zalecanej paczce (wymienione mody i reszta jej modów w testach automatycznych), nie o gwarancji zgodności z modami spoza listy.
- WY2-c: „około 3% terenu” (wartość wewnętrzna z `docs/05`) nie trafia do tekstów dla gracza.
- Brak nowych V1-d.

## Zamówione gametesty dla INT

Brak: krok nie zmienia kodu ani zasobów gry. Jar sprawdza partia INT.

## Wpisy mapy testów i test_plan.py

Brak wpisów do `docs/mapa-testow.md`; `test_plan.py` nie istnieje w tym katalogu.

## Linia BRIEF (propozycja)

- **WY2 zrobione** (2026-12-04, `docs/research/v1/tory/WY/WY2.md`): CHANGELOG `[1.0.0]` z Compatibility (R-14) i wynikiem DH (R-15), opis Modrinth z testowanymi modami, `docs/02` „Testy zgodności”, kadr w galerii; zakres po DR4: zielona, DR4-lite w 1.0.

## Do sprawdzenia w grze

- `/polishforests find tatra`, `find tarn`, `find waterfall` w świecie Polska: cele istnieją i teleport działa.
- `/polishforests find anthill` w borze: mrowisko widoczne na skraju lub w luce.
- Świat „Default + Polish Forests”: drzewa na otwartym terenie, żaby przy wodzie.
- Konto bez uprawnień operatora: `/polishforests fauna` odmowa.

## Otwarte sprawy

- V1-5 (pseudonim publiczny) nadal czeka na użytkownika.
- Slugi `fallingtree` i `tree-harvester` na Modrinth do sprawdzenia przy próbie `dry_run`.
- Serwer i Iris niesprawdzone (opisane w tekstach).

problemy blokujące: []

drobne do kroku porządkowego: []
