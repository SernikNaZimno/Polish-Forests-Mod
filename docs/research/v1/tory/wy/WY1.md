stan: zamknięty
commit: ebe7250

# WY1: teksty wydania (propozycja toru WY dla INT)

Krok WY1 toru WY (`docs/06` §2.1, §6: R-1, R-3 … R-8, R-11 w części tekstów), 2026-12-02/03. Bez Gradle i bez gier (same teksty i metadane). Trzech pisarzy, potem sprawdzenie faktów w kodzie i poprawki.

## Stan kroku

| Punkt | Plik | Stan |
|---|---|---|
| R-1 | `src/main/resources/fabric.mod.json` | nowy jednozdaniowy `description`, `fabric-api >=0.161.0`, `treeharvester` w `suggests` (id z `FellingCompat.TREE_HARVESTER`); `authors` i `LICENSE` bez zmian (V1-5) |
| R-3 | `.github/workflows/release.yml` | wejście `dry_run` (boolean, domyślnie `false`; krok `mc-publish` z `if: ${{ !inputs.dry_run }}`, changelog, `fastTest` i build idą zawsze), domyślny kanał `release`, opcjonalne zależności `fallingtree` i `tree-harvester` (slugi Modrinth), wycinanie changelogu przez `index()` zamiast wyrażenia regularnego |
| R-4 | `CHANGELOG.md` | szkic `## [1.0.0]`: wstęp z zamrożeniem identyfikatorów (V1-d2), stare światy (V1-d1), „What is in this version”, „Known issues”; stara lista `[Unreleased]` jako surowiec pod „Changes since 0.2.0-alpha.2” z komentarzem HTML dla INT |
| R-5 | `docs/modrinth/description.md`, `docs/modrinth/summary.md` | opis przepisany od nowa (sekcja „Settings, game rules and commands”, wymagania, zgodność, znane problemy, roadmapa 1.x), krótki opis 214 znaków bez „Alpha” |
| R-6 | `docs/modrinth/galeria.md` | 10 miejsc z `/polishforests find …`, pora roku i dnia, podpisy EN, zasady zrzutów (V1-d12) |
| R-7 | `README.md` | sekcja „For players” (EN), nowy akapit „Stan”, trzeci typ świata, Tatry na ekranie „Dostosuj”, `find stand`, uprawnienia komend |
| R-8 | CHANGELOG, opis Modrinth | znane problemy ZP-1, 2, 3, 4, 6, 7, 8, 10, DP-213 i DP-20 (V1-d6), serwer niesprawdzony (V1-d8); ZP-5 usunięte (V1-d3), ZP-9 pominięte (S-2 w HG2) |
| — | `docs/modrinth/README.md` | kroki wydania 1.0 (kanał *release*, `release/1.0.0`, `dry_run`, moderacja), kategorie, wskazania nowych plików |
| — | `docs/modrinth/dp-213-serene-seasons.md` | tekst zgłoszenia DP-213 dla autorów Serene Seasons (wysyła użytkownik; pola `TODO`: stos wywołań, wersje Fabric API i GlitchCore, mody z przebiegu) |

Kontrole: `python -m json.tool` dla `fabric.mod.json` OK; `yaml.safe_load` dla `release.yml` OK; wycinanie changelogu (nowe polecenie awk) daje 41 wierszy dla `1.0.0`, 15 dla `0.2.0-alpha.2`, 0 dla nieistniejącej wersji (wtedy przepływ kończy się błędem, jak dotąd).

## Sprawdzone fakty (kod i dokumenty)

- 38 biomów: 38 plików w `src/main/generated/data/polishforests/worldgen/biome`. 18 typów lasu: `docs/06` G-10, BRIEF F6 (`ForestBlend` z 18 lasami).
- **15 to rodzaje nowego drewna, nie gatunki drzew:** `WoodSet` ma 15 stałych (sosna zwyczajna, grab, lipa, buk, jesion, klon, olsza czarna, wiąz, jodła, jawor, wierzba biała, olsza szara, jarząb, limba, modrzew). Dąb, brzoza i świerk mają drewno wanilii, topola nie ma własnego drewna. Pni (`TreeTrunk`) jest 19 gatunków drzew; sadzonek 22 (19 drzew i 3 krzewy: kosodrzewina, wierzba wiciowa, czeremcha). Pisarze mieli „18 forest types of 15 own tree species” (`fabric.mod.json`) i listę 15 gatunków ze świerkiem, brzozą i dębem (README): poprawione na „19 gatunków drzew, 15 rodzajów nowego drewna”. **Uwaga dla G-10 i skryptu kontroli liczb:** „15 gatunków” w `docs/06` znaczy 15 drewien.
- Zwierzęta: 4 encje moda (`roe_deer`, `wild_boar`, `red_squirrel`, `eurasian_jay`) i żaba trawna jako **wariant żaby wanilii** `polishforests:common_frog` z teksturą moda (`FrogSpawner`), spawner przy wodzie. Opis Modrinth miał „vanilla common frog”, CHANGELOG „common frog (vanilla)”: poprawione na „a new variant of the vanilla frog”.
- Reguły gry: `forest_fauna` (zwierzęta moda **i** spawner żab, `FrogSpawner` l. 153), `boar_rooting` (razem z `mob_griefing`), `forest_ambience`; wszystkie domyślnie `true`.
- Domyślne ustawienia (`PolandSettings.DEFAULT`, presety `poland*.json`): lasy gospodarcze 85% (podpowiedź: tylko grądy i bory), pokrywa „Thin (Gameplay)”, jaskinie włączone, Tatry włączone w presetach.
- Typy składu DR1 (`StandComposition`): brzezina w obu trybach, sośnina i świerczyna sadzona tylko w trybie D (świerczyna poza zasięgiem świerka). Poprawione zdania w CHANGELOG i opisie (pisarze: „plantations of birch, pine and spruce in the present-day mode” i „managed stands of pine, spruce and birch mix species”).
- Cele `find` z galerii i opisu (`tarn`, `cirque`, `waterfall`, `anthill`, `coastal_dunes`, `oxbow_lake`, `lagoon`, `upper_montane`, `tatra`) są w `PolishForestsCommands.Target`; biomy galerii są w liście 38 biomów.
- Mrowiska: bory (skraje, luki, widne stare drzewostany), BRIEF FA8; opis miał „on forest edges”: poprawione.
- Komenda pory roku Serene Seasons w galerii: `/season set <pod-pora>` zamiast niesprawdzonego `/sereneseasons setseason` (do sprawdzenia w paczce, zostawione w tekście).

## Drobne wybory (domyślne, do potwierdzenia przy CP-1.0-1; INT przenosi do `docs/00` I)

- WY1-a: teksty opisują stan 1.0 po HG1: przycisk „Alien & Invasive Species” jest ukryty (V1-d3), więc nie ma go w tabeli ustawień ani w znanych problemach; `/polishforests fauna` tylko dla operatorów (V1-d4). **Jeśli HG1 nie zrobi U-1 albo U-3, INT przywraca wiersz ZP-5 i zdanie o `fauna` dla wszystkich.**
- WY1-b: `release.yml` ma domyślny kanał `release` (wcześniej `alpha`); wydania alpha i beta wybiera się ręcznie.
- WY1-c: wycinanie changelogu przez `index()` (dosłowne porównanie początku wiersza) zamiast wyrażenia regularnego: kropki w numerze wersji nie są już symbolami wieloznacznymi. Powód: lokalny gawk 5.0 w Git Bash psuł `"\\["` w tym wyrażeniu i nie znajdował sekcji (na Ubuntu stare polecenie najpewniej działało, ale nie da się tego sprawdzić bez uruchomienia przepływu).
- WY1-d: DP-20 (gałązki w pierwszych dniach świata) i DP-213 (awaria SS po wyjściu ze świata) wpisane do znanych problemów w obu plikach (V1-d6).
- WY1-e: zależności opcjonalne w `release.yml` podane slugami Modrinth (`fallingtree`, `tree-harvester`), bo ID projektów nie znamy; `mc-publish` 3.3 przyjmuje slug albo ID. Slugów nie sprawdzono na stronie Modrinth.
- WY1-f: roadmapa w opisie według `docs/06` §2.2 (1.1–1.8), bez numerów wersji.

## TODO dla użytkownika i INT

- **V1-5 (użytkownik):** pseudonim publiczny. `fabric.mod.json` ma `authors: ["henke"]`, `LICENSE` „SernikNaZimno”. Po decyzji ujednolicić `fabric.mod.json`, `LICENSE`, `LICENSE-assets`, tekst w `CREDITS.md` (generowany przez `tools/art/credits.py`) i notkę w `docs/modrinth/README.md`.
- INT (zamrożenie, dzień 4): przepisać „Changes since 0.2.0-alpha.2” w CHANGELOG (W1, F1–F7, TT, C, FA, PD1, DR1, HG1, HG2, DR4-lite) i usunąć komentarz HTML; zdanie DR1 sprawdzić po etapie 2 DR1; dopisać wynik U-5 (DP-169), R-15 (DH) i R-17 (serwer) w znanych problemach i w „Compatibility”; ZP-9, jeśli S-2 nie wejdzie.
- INT/użytkownik: sprawdzić slugi `fallingtree` i `tree-harvester` na Modrinth (albo wpisać ID projektów) przed pierwszym uruchomieniem przepływu; najlepiej próba z `dry_run` (V1-d17) w dniu 3.
- `docs/02` „Testy zgodności” (R-9) i wpis Iris (R-16) czekają na wyniki INT (dzień 4–6).
- Liczby w tekstach (38, 18, 19, 15, 4 + żaba) sprawdzić skryptem kontroli liczb z G-10 po DR4-lite (W1 może dostać nowe lasy, ale typów lasu i biomów moda to nie zmienia).

## Wpisy mapy testów, zamówione gametesty

Brak: krok nie zmienia kodu Java ani zasobów gry poza `fabric.mod.json` (opis i zakres wersji Fabric API). Test JUnit nie dotyczy; jar sprawdzi partia INT (loader przyjmuje `fabric-api >=0.161.0`).

## Linia BRIEF (propozycja)

- **WY1 zrobione** (2026-12-03, `docs/research/v1/tory/wy/WY1.md`): `fabric.mod.json` (opis, Fabric API ≥ 0.161.0, Tree Harvester), `release.yml` (`dry_run`, kanał `release`, opcjonalne FallingTree i Tree Harvester), szkic CHANGELOG `[1.0.0]`, opis i krótki opis Modrinth, README dla gracza, lista galerii, tekst DP-213 dla SS; `authors` czeka na pseudonim (V1-5).

## Do sprawdzenia w grze (wieczór gry, CP-1.0-1)

1. Lista modów (Mod Menu): opis Polish Forests to nowe zdanie, Fabric Loader nie zgłasza konfliktu `fabric-api` z wersją z paczki.
2. `/polishforests list` i `/polishforests here` działają bez uprawnień operatora; `/polishforests fauna` tylko z cheatami (po HG1).
3. Ekran „Dostosuj”: bez przycisku „Alien & Invasive Species” (po HG1), Tatry i jaskinie domyślnie włączone, pokrywa „Thin (Gameplay)”: zgodnie z tabelą w opisie Modrinth.
4. Zrzuty do galerii według `docs/modrinth/galeria.md` (`/polishforests find biome oak_hornbeam_forest`, `find tarn`, `find anthill` …), jeśli użytkownik chce galerię w 1.0.

## Zamówione gametesty dla INT

Brak (krok bez zmian kodu Java). Wpisy do `docs/mapa-testow.md` i `test_plan.py`: brak.

## Otwarte sprawy

Zob. „TODO dla użytkownika i INT” (V1-5, slugi Modrinth, wynik HG1 dla WY1-a).

## Problemy blokujące

problemy blokujące: []

## Drobne do kroku porządkowego

drobne do kroku porządkowego: []
