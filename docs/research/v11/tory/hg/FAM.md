stan: zamknięty (lekki reżim; czeka na INT: datagen, migawka rejestru, gametesty)
commit: (ostatni commit kroku na `v11/hg`, patrz „Commity”)

# FAM — mięso dzika, sarny i wiewiórki (tor HG, plan 1.1, `docs/07` §2.5, `docs/00` I.22)

Propozycja toru HG dla INT (pliki tylko INT: `docs/07`, `docs/00`, BRIEF, mapa testów, `src/test/resources/registry_snapshot.txt`, `src/main/generated/**`). Krok jednoetapowy, bez zmian generacji świata (teren i dekoracja bez zmian; złoty test terenu nietknięty).

Baza kroku: `9ac65ed` (po `git merge origin/main`, bez zmian — gałąź była aktualna). Gałąź `v11/hg`.

## Co zrobiono

- **Przedmioty** (`pl.polishforests.item.ModFoods`, enum `Meat` — stałe tylko dopisywane): `raw_boar_meat` 3/1,8 → `cooked_boar_meat` 8/12,8; `raw_venison` 3/1,8 → `cooked_venison` 6/9,6; `raw_squirrel` 2/1,2 → `cooked_squirrel` 4/4,8 (modyfikatory nasycenia 0,3/0,8/0,3/0,8/0,3/0,6 jak w `Foods` wanilii). Rejestrowane **na końcu** (koniec `ModEntities.registerContent()`, po łodziach), więc `GameRegistries` testów ich nie pomija.
- **Łup** (`ModEntityLoot`, datagen, wzór świni/krowy/królika wanilii): dorosły dzik 1–3 surowego mięsa, dorosła sarna 1–2 sarniny + 0–1 skóry, wiewiórka 0–1; każda liczba +0–1 za poziom *Grabieży* (`lootingMultiplier` wanilii); mięso pieczone, gdy zwierzę płonie albo broń ma `#smelts_loot` (`shouldSmeltLoot` wanilii). Encje dzika, sarny i wiewiórki straciły `noLootTable()` (klucz `polishforests:entities/<id>`); sójka i łodzie dalej bez tabeli. **Młode nic** — `LivingEntity.shouldDropLoot` wanilii pomija `isBaby()`; żadne zwierzę moda go nie nadpisuje (test).
- **Receptury** (`ModRecipeProvider`): piec 200 t, wędzarnia 200 t, ognisko 600 t, 0,35 PD — czasy jak schab w 26.3 (wędzarnia wanilii 26.3 też ma 200 w JSON); nazwy `cooked_<mięso>_from_smelting|_from_smoking|_from_campfire_cooking`.
- **Tagi** (`ModBlockTagProvider.Items`, na końcu): `#minecraft:meat` (surowe i pieczone; wilki: karmienie, oswajanie, rozmnażanie) oraz `#c:foods/raw_meat` i `#c:foods/cooked_meat` (zgodność z innymi modami).
- **Modele** (`ModBlockModels`, płaskie przedmioty jak jaja przyzywające), **tekstury** z `tools/art/items.py` (nowy moduł: własne kształty z elips i kapsuł, cieniowanie pola wysokości od lewej góry, krótka rampa, ciemny obrys; nic z wanilii), zapis w `generate.py`, sprawdzanie pikseli i nowy `items.lint_items` w `check.py` (16 × 16, alfa 0/255, pokrycie 15–60 %, margines 1 px, średni skok jasności ≤ 34 — „gładsze” z CP-A, 4–16 kolorów, surowe ≠ pieczone o ≥ 12 ΔE przy tym samym kształcie, kształty zwierząt różne). `CREDITS.md` bez zmian (opisuje już tekstury z `tools/art`).
- **Zakładka kreatywna**: mięso po jajach przyzywających (surowe, pieczone; dzik, sarna, wiewiórka); w zakładce wanilii „Jedzenie i napoje” po pieczonym króliku.
- **Języki** (blok toru HG na końcu `generateTranslations`, przed `polish()`/`english()`): „Raw Boar Meat”/„Surowe mięso z dzika”, „Cooked Boar Meat”/„Pieczone mięso z dzika”, „Raw Venison”/„Surowa sarnina”, „Cooked Venison”/„Pieczona sarnina”, „Raw Squirrel”/„Surowe mięso wiewiórki”, „Cooked Squirrel”/„Pieczone mięso wiewiórki”.

## Drobne wybory (domyślne, do CP-M3-1)

- **FAM-1** — *Grabież* jak w wanilii: +0–1 na poziom (maksimum +1 na poziom), także dla skóry sarny i mięsa wiewiórki.
- **FAM-2** — skóra sarny bez pieczenia (jak skóra krowy); mięso pieczone także po zabiciu bronią z `#smelts_loot` (wanilia).
- **FAM-3** — wędzarnia 200 ticków jak w JSON-ach 26.3 (nie 100 z dawnych wersji).
- **FAM-4** — dodatkowo tagi konwencji `c:foods/raw_meat` i `c:foods/cooked_meat`.
- **FAM-5** — wpis także w zakładce wanilii „Jedzenie i napoje” (po pieczonym króliku), jak jaja moda w zakładce jaj.
- **FAM-6** — nazwy polskie „mięso z dzika” zamiast „dziczyzna” (dziczyzna obejmuje też sarninę).

## Dla INT (pliki tylko INT)

1. `./gradlew runDatagen` (slot heavy) i commit `src/main/generated` — nowe pliki: 6 × `assets/polishforests/items/*.json`, 6 × `models/item/*.json`, 9 receptur + 9 osiągnięć `advancement/recipes/food/`, 3 × `loot_table/entities/*.json`, `data/minecraft/tags/item/meat.json`, `data/c/tags/item/foods/{raw,cooked}_meat.json`, 6 kluczy w `en_us.json`/`pl_pl.json`. Potem `checkDatagen`.
2. Migawka rejestru (PW-11, świadomie, tylko dopisane): `./gradlew test --tests '*RegistrySnapshotTest*' -PwriteRegistrySnapshot` — oczekiwana różnica dokładnie 6 linii `item polishforests:{cooked_boar_meat,cooked_squirrel,cooked_venison,raw_boar_meat,raw_squirrel,raw_venison}` (bez zmian bloków, właściwości, encji, pól zapisu).
3. W torze `RegistrySnapshotTest` pada (brak tych 6 linii w migawce) i bez kroku 1 `MeatTest` (czyta `src/main/generated`) — znany skutek pliku tylko INT, nie regresja.

## Testy w torze

- Kompilacja (light): `compileJava compileClientJava compileTestJava` — OK.
- `checkArt` (`python tools/art/check.py`): 243 tekstury bloków i 6 przedmiotów zgodne, lint OK, fauna OK.
- JUnit (light, `-PtestForks=1`, z lokalnym `runDatagen`): `MeatTest` 7/7, `ModCreativeTabTest`, `LanguageParityTest`, `FaunaModelTest`, `FaunaProfileTest` — PASS; `RegistrySnapshotTest` — FAIL oczekiwany (pkt 3).
- Zamykający `tools/dev/run-tests fastTest -PtestForks=2` (heavy, z lokalnym `runDatagen`, potem `src/main/generated` przywrócone; drzewo `4d7198df6c5b`, 29 min): **FAIL tylko w `PerformanceThresholdsTest` (3 przypadki)** — znany skutek sparse checkout (brak `docs/wycinek/`), jak w poprzednich przebiegach toru. Uwaga: przebieg zgłasza 682 testy, tyle samo co przebiegi toru przed krokiem, więc nie każda klasa trafiła do raportu; dlatego `RegistrySnapshotTest` uruchomiony osobno (`fastTest --tests '*RegistrySnapshotTest*'`, light): 6/7, pada tylko `registryMatchesSnapshot` z dokładnie 6 dopisanymi liniami przedmiotów (oczekiwane, pkt 2 „Dla INT”), a `MeatTest` przeszedł osobno (7/7). INT: pełny `run-tests test` po datagenie i migawce.
- Strażnik gry: przed każdym przebiegiem heavy pusty (bez czekania, 0 min).

## Wpisy mapy testów (propozycja do `docs/mapa-testow.md`)

- Obszar `fauna`/`blocks`: `pl.polishforests.item.ModFoods`, `ModEntityLoot` — JUnit `MeatTest` (wartości jedzenia, łup, młode, receptury, tagi, nazwy), `ModCreativeTabTest`, `RegistrySnapshotTest`.
- Obszar `art`: `tools/art/items.py` — `checkArt` (piksele i `items.lint_items`).

## Zamówione gametesty (INT, partia Q2b)

- `runClientGameTest -Pgametest=ui` (zakładka kreatywna — kod `ModCreativeTab` się zmienił).
- `runClientGameTest -Pgametest=fauna` (spis fauny; zmiana typów encji: tylko tabela łupu, zachowanie bez zmian — kontrolnie).

## Linia BRIEF

- Tor HG: FAM (mięso dzika, sarny i wiewiórki: 6 przedmiotów, łup, receptury pieca/wędzarni/ogniska, `#minecraft:meat`) zrobiony w `v11/hg`; czeka na datagen i migawkę rejestru w INT.

## Do sprawdzenia w grze

1. `/polishforests find biome oak_hornbeam_forest`, potem `/polishforests fauna` (dziki i sarny w promieniu) — zabij dorosłego dzika: 1–3 „Surowe mięso z dzika”; warchlak nic; dzik zabity ogniem (krzesiwo, lawa) daje mięso pieczone; mieczem z *Grabieżą III* więcej. Bez czekania: jajo przyzywające dzika.
2. Tam samo (albo `/polishforests find biome fresh_pine_forest`): dorosła sarna — 1–2 „Surowa sarnina” i czasem skóra; koźlę nic; wiewiórka czasem 1 „Surowe mięso wiewiórki”; sójka nic.
3. Upiecz każde mięso w piecu, wędzarni i na ognisku; zjedz: pieczone mięso dzika napełnia jak pieczony schab, pieczona sarnina jak pieczona baranina, pieczona wiewiórka mniej niż królik.
4. Zakładka kreatywna „Polish Forests”: 6 rodzajów mięsa na końcu, po jajach; w „Jedzenie i napoje” po pieczonym króliku; ikony czytelne i różne (surowe czerwone, pieczone brązowe), nazwy w `pl_pl` i `en_us`.
5. Oswojony wilk je surowe i pieczone mięso moda (leczenie, rozmnażanie).
