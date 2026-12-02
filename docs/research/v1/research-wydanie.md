# Wydanie 1.0: lista gotowości

Data: 2026-12-02. Raport badawczy do planu „1.0 w tydzień” (`docs/00` I.1, plan w `docs/06-wersja-1-0.md`). Tylko odczyt: bez Gradle, gier i zmian w kodzie. Liczby ze źródeł oznaczam **[Ź]** z odsyłaczem, szacunki **[S]**. Koszty to godziny pracy agenta (h) albo czas maszyny, jeśli tak napisano.

## 0. Wnioski w skrócie

1. **Kod i zasoby są prawie gotowe do wydania. Najwięcej pracy jest w tekstach.** `CHANGELOG.md` ostatnio zmieniono 2026-11-04 (krok P1). Brakuje w nim W1, F1–F7, TT1–TT7, C1–C3, FA1–FA8, PD1 i M3 [Ź `git log -- CHANGELOG.md`; 0 trafień „Tatra”, „roe deer”, „boat”]. Opis Modrinth jest z 2026-10-28. Pisze w nim „Alpha”, „nine species”, „36 habitat biomes” i „Ground flora, deadwood and animals come next” [Ź `docs/modrinth/description.md`]. Galeria ma zrzuty z M2, a więc drzewa wanilii.
2. **Nic nie zostało nigdy wydane przez przepływ `Release`.** Na `origin` nie ma tagów `v0.2.0-alpha.*`, są tylko `m2-baseline*` [Ź `git ls-remote --tags origin`]. Przepływ `release.yml` sam tworzy tag `v<wersja>`, więc najpewniej ani razu go nie uruchomiono. Nie wiadomo, czy istnieje projekt na Modrinth, sekret `MODRINTH_TOKEN` i zmienna `MODRINTH_PROJECT_ID` (brak `gh` w środowisku). **Ryzyko dla terminu:** pierwsza wersja nowego projektu czeka na moderację Modrinth [Ź `docs/modrinth/README.md`]. Czas moderacji jest nieznany, od godzin do kilku dni [S].
3. **Tłumaczenia są kompletne.** `en_us` ma 878 kluczy, `pl_pl` 879 (jeden nadmiarowy to `modmenu.descriptionTranslation.polishforests`). Brakuje 0 kluczy, wszystkie 433 przedmioty mają nazwę, a 30 bloków bez klucza to tabliczki ścienne z `overrideDescription` [Ź skrypt niżej]. W kodzie są tylko 4 `Component.literal`, wszystkie dla liczb i identyfikatorów.
4. **Licencje i pochodzenie zasobów są w porządku.** MIT dla kodu, CC BY 4.0 dla zasobów. `LICENSE`, `LICENSE-assets` i `CREDITS.md` są w jarze. `checkArt` pilnuje, że każda tekstura bloku pochodzi z `tools/art` (jest 1 plik w `overrides/`, tylko README). Tekstury desek i wyrobów liczy klient z wanilii gracza, bez pikseli Mojang w repo [Ź `LICENSE-assets`, `tools/art/check.py`].
5. **Rejestr zapisu jest dopisywany od alpha.2.** Od `release/0.2.0-alpha.2` do `main` przybyło w migawce 1788 wierszy i nie ubył ani jeden [Ź `git diff --stat`]. Alpha.1 nie miała bloków moda. Światy dev i alpha powinny się wczytać, ale żaden test tego nie sprawdza. Rekomendacja: 1.0 zamraża rejestr na stałe dla 1.x i dopisuje do migawki identyfikatory biomów.
6. **Zgodność:** Sodium, Lithium i C2ME są w każdym przebiegu `-Poptimization` (ostatnio A/B FA10 2026-11-26, OP2 2026-11-27, `determinism` z C2ME w PD1 2026-11-30). Serene Seasons jest domyślnie w każdym przebiegu dev. ModMenu jest w paczce, w którą gra użytkownik. **Distant Horizons i Iris nie były nigdy uruchomione z modem.** Zbiorczy test całej paczki był 2026-10-02, jeszcze przed M2 [Ź `docs/02` „Testy zgodności”, `git log -L`]. **Serwer dedykowany nigdy nie był testowany**, a test wymaga akceptacji EULA, którą może dać tylko użytkownik.
7. **Progi wydajności:** norma lasu bez jaskiń jest „na progu” i użytkownik ją przyjął (G.78). FA10: 0,691–0,797 × M2 (3 z 16 miejsc pod 0,70). OP2: 0,672–0,752, mediana 0,713 (6 z 16 pod 0,70 w wolniejszej sesji). Pozostałe progi spełnione. DR1 zmienia świat, więc jeśli 1.0 bierze kroki M3, potrzebny jest co najmniej szybki przebieg kontrolny kosztu (`StandCostTest`, baza DR0).
8. **Do 1.0 trzeba od użytkownika:** zgody na publikację, numeru i kanału wersji, zrzutów do galerii (agenci nie oceniają wyglądu, G.36), jednego wieczoru gry na RC, decyzji o polu `authors` i ewentualnie akceptacji EULA do testu serwera (§12).

## 1. Metadane moda (`src/main/resources/fabric.mod.json`)

| Pole | Stan [Ź] | Ocena | Działanie |
|---|---|---|---|
| `version` | `${version}` z `project.version` = `mod_version`. W `gradle.properties` stoi `mod_version=0.1.0` (nieaktualne). Paczki dev dostają `-Pmod_version=0.3.0-dev.N` [Ź `docs/wycinek/v17/do-sprawdzenia-w-grze.md`] | do zrobienia | ustawić `mod_version=1.0.0`, żeby build bez parametru nie dawał jara `0.1.0` |
| `name`, `id` | `Polish Forests`, `polishforests` | gotowe | — |
| `description` | „…at true 1:1 scale, with ecologically accurate forests, flora and fauna, and Serene Seasons integration.” | do zrobienia | nie wspomina skali rozgrywki ani typu świata „Default + Polish Forests”; nowy tekst z opisu Modrinth (1 zdanie) |
| `authors` | jeden wpis, inny niż właściciel praw w `LICENSE` i `LICENSE-assets` | **decyzja użytkownika** | ujednolicić (pseudonim publiczny) |
| `contact` | homepage `modrinth.com/mod/polish-forests`, sources i issues na GitHubie | do sprawdzenia | homepage działa tylko, gdy istnieje projekt o tym slugu; sources i issues tylko przy publicznym repozytorium (nie sprawdzono) |
| `license` | `["MIT", "CC-BY-4.0"]` | gotowe | — |
| `icon` | 16, 32, 64, 128 i 512 px, pliki są (440 B … 43 KB) | gotowe | — |
| `environment` | `*` (klient i serwer) | gotowe | strona Modrinth: klient *Required*, serwer *Required* (bloki i encje moda) |
| `depends` | `fabricloader >=0.19.5`, `minecraft ~26.3`, `java >=25`, `fabric-api *`, `geckolib >=5.5.7`, `smartbrainlib >=2.0.3` | do zrobienia (drobne) | `fabric-api` dostaje `>=0.161.0` (wersja kompilacji z `gradle.properties`, dziś `*` przepuszcza starsze API) [S]; GeckoLib i SBL bez górnej granicy to zwyczaj Fabric, zostawić |
| `recommends` / `suggests` | `sereneseasons *` / `fallingtree *` | do zrobienia (drobne) | dopisać Tree Harvester do `suggests` (id moda wziąć z jego `fabric.mod.json`; zgodność jest od G1) |
| ModMenu | brak `custom.modmenu`, brak ekranu konfiguracji; `pl_pl` ma klucz opisu dla ModMenu | gotowe | ekran konfiguracji nie jest potrzebny (mod nie ma pliku konfiguracji, §10) |

## 2. Schemat wersji i sposób wydawania

**Jak było [Ź]:**
- `0.2.0-alpha.1`: wersja pierwszego dnia przepływu `Release` (`2ada4dd`, 2026-10-15). Użytkownik w nią grał („po grze w 0.2.0-alpha.1”, `docs/00` l. 446).
- `0.2.0-alpha.2`: gałąź `release/0.2.0-alpha.2` (ostatni commit 2026-10-25 21:32, „Changelog 0.2.0-alpha.2: chunk loading after O1”), potem scalona do `main`. Na gałęzi poprawiano tylko changelog i tekst strony.
- `0.3.0-dev.1 … 0.3.0-dev.37`: lokalne paczki `.mrpack` dla użytkownika (`pack()` w skryptach workflow, `./gradlew assemble -Pmod_version=…`, `python tools/build_mrpack.py`, wynik w `build/distributions/`). Nigdy niepublikowane.
- `CHANGELOG.md`: sekcje `## [Unreleased]`, `## [0.2.0-alpha.2]`, `## [0.2.0-alpha.1]`, styl „Keep a Changelog”, po angielsku, z „Known issues”. Przepływ `release.yml` wycina sekcję `## [<wersja>]` awkiem i bez niej kończy się błędem.
- `release.yml` (workflow_dispatch: `version`, `version_type` alpha/beta/release) robi `fastTest build -Pmod_version=…` i wysyła przez `Kir-Antipov/mc-publish@v3.3` na Modrinth i GitHub Releases z tagiem `v<wersja>` (prerelease, gdy kanał nie jest `release`). Zależności na Modrinth: fabric-api, geckolib, smartbrainlib (wymagane), serene-seasons (opcjonalna). FallingTree i Tree Harvester nie są wpisane.

**Rekomendacja [S]:**
- `1.0.0` (SemVer, zgodne z porządkiem wersji Fabric: `1.0.0` > `0.3.0-dev.37`), kanał *release*.
- Przed nią lokalna paczka `1.0.0-rc.1` (oraz `rc.2` po poprawkach) na wieczór gry użytkownika. Nie publikować RC, chyba że trzeba wcześniej uruchomić moderację Modrinth (punkt R-22).
- Gałąź `release/1.0.0` od zaakceptowanego commitu, tak jak przy alpha.2. Na niej tylko changelog, teksty i poprawki z wieczoru gry, potem scalenie do `main`. Gałąź izoluje wydanie od workflow M3, który dalej commituje do `main`.
- Wydanie tylko z commitu po pełnym `run-tests` i po wieczorze gry [Ź zasada z `docs/modrinth/README.md`: „Wydajemy tylko z commitów, które przeszły pełny zestaw testów i testy w grze”].

## 3. Licencje i pochodzenie zasobów

| Sprawa | Stan [Ź] | Ocena |
|---|---|---|
| Licencja kodu | `LICENSE` MIT, copyright 2026 | gotowe |
| Licencja zasobów | `LICENSE-assets` CC BY 4.0 z pełnym tekstem i zdaniem o zasobach Minecrafta (tylko po id) i teksturach liczonych w kliencie | gotowe |
| Pliki w jarze | `LICENSE_polishforests`, `LICENSE-assets_polishforests`, `CREDITS_polishforests.md` (jar `0.3.0-dev.37`, 4,3 MB) | gotowe |
| Tekstury bloków | 243 PNG w `textures/block/`, generowane przez `tools/art`; `checkArt` sprawdza piksele, brak obcych plików, lint i aktualność `CREDITS.md` | gotowe (sprawdzić `checkArt` w przebiegu końcowym) |
| Zwierzęta | 20 PNG w `textures/entity/` i 4 jaja z `tools/fauna` (walidator w `checkArt`) | gotowe |
| Dźwięki | 40 OGG z syntezy `tools/sound`, `checkSound` i manifest CC BY 4.0, bez nagrań | gotowe |
| Deski i wyroby z drewna | liczone w kliencie z tekstur wanilii gracza (P2, FA7, FA8) | gotowe; zdanie jest w `LICENSE-assets` i `CREDITS.md` |
| Zdjęcia palet | tylko CC0 i domena publiczna, z autorami w `CREDITS.md`; zdjęć nie ma w repo | gotowe |
| Ikona i logo | `tools/logo`, `docs/logo` | gotowe |

Do zrobienia nie ma nic poza zwykłym `checkArt` w przebiegu końcowym (`tools/dev/run-tests`).

## 4. Tłumaczenia

Skrypt (scratchpad, czyta `src/main/generated/assets/polishforests/lang/*.json` i `src/test/resources/registry_snapshot.txt`) [Ź]:

| Miara | Wynik |
|---|---|
| klucze `en_us` / `pl_pl` | 878 / 879 |
| brak w `pl_pl` | 0 |
| tylko w `pl_pl` | 1 (`modmenu.descriptionTranslation.polishforests`, poprawne) |
| ta sama wartość w obu językach | 2 (`polishforests.command.fauna_species`: format; `polishforests.soil.ranker`: nazwa gleby) |
| podział `en_us` | block 420, polishforests 294, biome 38, tag 35, item 35, entity 34, subtitles 15, generator 4, gamerule 3 |
| bloki / przedmioty w migawce bez nazwy | 30 z 450 (tabliczki ścienne, nazwa przez `overrideDescription`, jak w wanilii) / 0 z 433 |

Oba języki pisze jeden `ModLanguageProvider` (datagen). Parzystość języków sprawdzają tylko testy cząstkowe (`SpeciesCompletenessTest`, `WoodSetTest`, `ModSoundsTest`, `BiomeJsonTest`). **Do zrobienia:** ogólny test parzystości kluczy `en_us`/`pl_pl` (0,5 h [S]) i „zamrożenie napisów” na dzień przed RC. Nowe napisy z kroków M3 tłumaczy agent kroku w tym samym `ModLanguageProvider`, więc dodatkowa praca to tylko kontrola [S]. **Do sprawdzenia:** podpowiedź `polishforests.options.managed_share.tooltip` mówi „in the oak-hornbeam and pine forests”. Od F1–F7 suwak może dotyczyć wszystkich lasów, więc tekst może być nieaktualny (0,25 h [S]). Przycisk `alien_species` jest opisany jako „will take effect in future versions” (patrz §6).

## 5. Strona Modrinth i teksty

| Materiał | Stan [Ź] | Do zrobienia | Koszt [S] |
|---|---|---|---|
| `docs/modrinth/description.md` (EN) | 2026-10-28: „Alpha”, 9 gatunków, 36 biomów (dziś 38), roadmapa sprzed runa i fauny, bez Tatr, W1, fauny, dźwięków, drewna, łodzi, jaskiń, komend `stand`/`fauna`/`list`, reguł gry | przepisać od nowa: typy świata, ustawienia „Dostosuj”, 18 typów lasu, 15+ gatunków, runo, martwe drewno, Tatry, 5 zwierząt, dźwięk, drewno, zgodność, znane problemy, wymagania, roadmapa 1.x | 2–3 h |
| krótki opis (summary) | „… 36 phytosociologically accurate habitat biomes. Alpha.” | nowy, bez „Alpha” | 0,1 h |
| kategorie | Worldgen (główna), Adventure | rozważyć *Mobs* (fauna) i *Decoration* (drewno) [S] | 0,1 h |
| galeria | 9 zrzutów z M2 (`docs/m2/...`), drzewa zastępcze | nowe zrzuty: lista miejsc z `/polishforests find …` przygotowana przez agenta, zrzuty robi lub wybiera użytkownik (G.36) | agent 1 h, użytkownik ok. 1 h |
| `docs/modrinth/README.md` (PL, instrukcja) | kroki jednorazowe i wydanie; przykłady „alpha” | dopisać kanał *release*, gałąź `release/1.0.0`, moderację | 0,5 h |
| `README.md` (PL, GitHub) | akapit „Stan (2026-10-14)” | uaktualnić stan i sekcję „W grze” | 1–2 h |
| `CHANGELOG.md` `## [1.0.0]` | `[Unreleased]` kończy się na P1 | scalić `[Unreleased]` z W1, F, TT, C, FA, PD1 i częścią M3 z 1.0; „Known issues”; zdanie o starych światach | 3–4 h + 0,5 h na końcu |
| `docs/02` „Testy zgodności” | stan 2026-10-02 | wpisać wyniki testów R-14 … R-17 | 0,5 h |

Wszystkie te teksty da się pisać równolegle z kodem (bez gry i Gradle). Tylko końcowe uzupełnienie changelogu i znanych problemów czeka na zamrożenie zakresu.

## 6. Znane problemy: proponowana lista do 1.0

| # | Problem | Źródło | Do tekstu |
|---|---|---|---|
| ZP-1 | `/locate structure` dla struktury nieobecnej w pobliżu blokuje serwer na 5–30 s | [Ź `docs/02` „Znane problemy”] | changelog, Modrinth |
| ZP-2 | Bez Sodium FPS w nowych lasach wyraźnie spada (decyzja CP-B: zostaje) | [Ź CHANGELOG alpha.2, G.16] | Modrinth „Requirements” |
| ZP-3 | Nowe chunki wczytują się wolniej niż w M2: ok. 0,67–0,80 × bez jaskiń, z jaskiniami REAL 0,39–0,62 × (norma „na progu”, G.78) | [Ź `docs/wycinek/v17/ab_v17.md`, `op2/ab_op2.md`] | Modrinth: zalecana paczka, Chunky, skala rozgrywki |
| ZP-4 | Stare światy: na granicy chunków sprzed i po aktualizacji drzewostan może się zmieniać skokowo (szew); teren bez zmian; jaskinie, cienka pokrywa i Tatry tylko w nowych światach | [Ź G F-e, M3-9, J1-l, K1, TT-c] | changelog |
| ZP-5 | Przycisk „Alien & Invasive Species” niczego nie zmienia („future versions”) | [Ź `ModLanguageProvider` l. 437, 451] | changelog; albo ukryć przycisk (decyzja drobna, domyślnie: zostawić z opisem) |
| ZP-6 | FallingTree domyślnie ścina najwyżej 100 bloków, a stare drzewa moda mają do ok. 360: trzeba podnieść `maxSize` i `maxScanSize` | [Ź `docs/modrinth/description.md`] | Modrinth „Compatibility” (już jest) |
| ZP-7 | Bez paczki Serene Seasons startuje w innym podsezonie: ustawić `starting_sub_season = 3`, `sub_season_duration = 12` | [Ź CHANGELOG Unreleased] | Modrinth (już jest) |
| ZP-8 | Distant Horizons i Iris niesprawdzone (jeśli R-15/R-16 nie zostaną zrobione) | [Ź `docs/02` l. 99] | Modrinth „Compatibility” |
| ZP-9 | Serwer dedykowany: lista słuchaczy pejzażu czyszczona tylko przy zatrzymaniu serwera (DP-186, drobne) | [Ź `docs/04` DP-186] | tylko gdy nie poprawione |
| ZP-10 | Świat 1:1 ma wysokość do Y 2031: dużo pamięci i światła; na słabszym komputerze lepsza skala rozgrywki | [Ź `docs/02` „Zmiany w samym modzie”] | Modrinth „Recommended settings” |
| ZP-11 | Zakres: puszcze NE, część gatunków, rolnictwo, fauna poza 5 gatunkami, Sudety: w 1.x (według planu `docs/06`) | [S] | Modrinth „Roadmap” |

## 7. Zgodność z modami

| Mod (wersja z paczki) | Co testowano | Kiedy | Ocena 1.0 | Działanie |
|---|---|---|---|---|
| Sodium 0.9.2 (+ Nvidium, Sodium Extra) | przeloty FPS z paczką (`-Poptimization`), 20 PASS ≥ 0,8 × M2; użytkownik gra na paczkach dev | FA10, 2026-11-25/26 [Ź `ab_v17.md` „FPS z paczką”] | gotowe | — |
| Lithium 0.26.1 | w każdym przebiegu `-Poptimization` (load, FPS); osobnego testu nie ma | OP2 2026-11-27, PD1 2026-11-30 [Ź `build.gradle` l. 85–121] | gotowe | — |
| C2ME 0.4.2-alpha.0.88 | A/B wczytywania, `determinism` z C2ME EXIT 0 | PD1 2026-11-30, DR0 2026-12-02 [Ź BRIEF PD1, DR0] | gotowe | powtórzyć w przebiegu końcowym (`determinism` jest w planie testów) |
| Serene Seasons 26.1.2.0.7 (+ GlitchCore) | dev uruchamia się z SS domyślnie; test klimatu bez SS (`-PnoSeasons`) | każdy gametest; S10 [Ź `build.gradle` l. 62–68] | gotowe | — |
| ModMenu 21.0.0 | w paczce, w grze użytkownika; brak integracji (nie jest potrzebna) | paczki dev do `0.3.0-dev.37` [Ź `pack-contents.md`] | gotowe | — |
| FallingTree, Tree Harvester | zgodność G1 i P1, gametest z `-PtreeFelling=…` | G1, P1 (2026-11-04) [Ź `build.gradle` l. 70–83] | gotowe | wpisać Tree Harvester do `suggests` i opcjonalnych zależności w `release.yml` |
| Distant Horizons 3.3.2 | **nigdy** (w paczce jako opcjonalny; wyłączony z testu 2026-10-02) | — [Ź `docs/02` l. 99] | do zrobienia albo opis | R-15: jeden przebieg (świat Polska i W1, LOD w tle, brak awarii w logu); generuje LOD przez generator chunków moda w swoich wątkach, więc ryzyko jest realne [S] |
| Iris | **nigdy**; nie ma go w paczce | — | opis „nie testowano” | R-16 opcjonalnie: start z Iris bez shaderów; pakiet shaderów pobiera tylko użytkownik |
| cała paczka (36 modów) | jeden start, trzy światy, bez awarii | **2026-10-02, przed M2** [Ź `git log -L99,99:docs/02-wydajnosc.md`] | do zrobienia | R-14: start z `-Poptimization` + SS + FallingTree, światy REAL, GAMEPLAY i W1, `here`/`find`, 5 min chodzenia, log bez wyjątków |
| serwer dedykowany | **nigdy** (DP-186 wspomina serwer tylko teoretycznie) | — | do zrobienia albo opis | R-17: `runServer` + jeden klient; **EULA akceptuje użytkownik**, agent nigdy |

## 8. Stare światy i zamrożenie zapisu (PW-11)

**Stan [Ź]:**
- Migawka `src/test/resources/registry_snapshot.txt` (1956 wierszy) obejmuje bloki z właściwościami i kolejnością wartości (450), przedmioty (433), a od V8 także typy encji z polami zapisu. `RegistrySnapshotTest` jest w `fastTest`.
- Historia migawki: wiersze usunięto tylko raz, 2026-10-17 (`85cfe51`: stany liści, przed zamrożeniem po CP-B). Od `release/0.2.0-alpha.2` są same dopisania (+1788, −0).
- Alpha.1 (`2ada4dd`) nie miała bloków moda (`block/` zawierał tylko `package-info.java`).
- Ustawienia świata: `PolandSettings` czyta brakujące pola jako stare znaczenie (`LEGACY_M1`, `caves`/`tatra`/`loose_cover` false lub realistyczna pokrywa), więc stare światy nie dostają szwu terenu.
- Dekoracja nowych chunków starych światów zmienia się bez migracji (F-e, M3-9 „przyjąć szew”).
- **Biomów (38 id, zapisywanych w chunkach), presetów świata, reguł gry i załącznika `polishforests:column_climate` migawka nie obejmuje.**

**Ocena:** światy z alpha.1, alpha.2 i `0.3.0-dev.N` powinny się wczytać w 1.0, ale **nikt tego nie sprawdził w grze**. Najważniejsze są światy użytkownika z paczek dev.

**Rekomendacja [S]:**
1. 1.0 ogłasza zamrożenie na stałe dla całej linii 1.x. Identyfikatory bloków, przedmiotów, encji, biomów, presetów, reguł gry i pól ustawień świata zostają, a nowe dochodzą tylko na końcu. Zmiana świata w 1.x dotyczy tylko nowych chunków (szew opisany w changelogu) albo idzie za nowym polem ustawień (jak `caves`, `tatra`).
2. Dopisać do migawki identyfikatory biomów, presetów, reguł gry i załączników chunka (2–3 h, test w `fastTest`; plik migawki świadomie przegenerowany, same dopisane wiersze).
3. Test wczytania starych światów (R-13). (a) Świat z `0.3.0-dev.37` (paczka jest w `build/distributions`) i (b) świat z `0.2.0-alpha.2` (jar zbudowany w osobnym worktree z gałęzi `release/0.2.0-alpha.2`) wczytane w buildzie 1.0. Sprawdzić: brak błędów rejestru w logu, chunki stare zostają, nowe się generują, `here` działa. Koszt: 3–5 h agenta, dwa uruchomienia klienta po kolei, poza wieczorami.

## 9. Progi wydajności

| Próg (CP-D.5, `PerformanceThresholds`) | Ostatni wynik | Źródło | Ocena |
|---|---|---|---|
| norma lasu bez jaskiń ≥ 0,70 × M2 (cel 0,75) | FA10 0,691–0,797 (mediana 0,739, 3 FAIL); OP2 0,672–0,752 (mediana 0,713, 6 pod 0,70 w wolniejszej sesji) | [Ź `ab_v17.md`, `op2/ab_op2.md`] | przyjęte „na progu” (G.78) |
| strażnik z jaskiniami REAL ≥ 0,40, GAMEPLAY ≥ 0,55, góry 0,35/0,45 | FA10 15 PASS / 1 FAIL (GAMEPLAY `floodplain_1` 0,543); OP1 i OP2 16 z 16 | [Ź `ab_v17.md`, G.77] | gotowe |
| FEATURES ≤ 2,0 × M2 i ≤ 10 ms; LIGHT ≤ 1,75 ×; cały chunk ≤ 48 ms | 20 PASS w każdej metryce (FEATURES do 1,71 ×) | [Ź `ab_v17.md` „Werdykty”] | gotowe |
| FPS z paczką ≥ 0,8 × M2 | 20 PASS, 12 REPORT (przeloty nad okapem 0,755–0,922) | [Ź `ab_v17.md`] | gotowe |
| MSPT fauny ≤ 0,05 ms na zwierzę | sarna 0,0145, dzik 0,0164, wiewiórka 0,0080, sójka 0,0126, żaba 0,0432 | [Ź `ab_v17.md`] | gotowe (żaba blisko budżetu) |
| koszt drzewostanu (`StandCostTest`) | baza DR0: mediana 1,107 ms na chunk, 36 miejsc | [Ź BRIEF DR0] | DR1 zmienia świat: przebieg kontrolny przed 1.0 |

Pełny A/B w stylu FA10 trwał ok. 10 h maszyny (2026-11-25 23:06 → 11-26 08:34 i 0,75 h przelotów) [Ź], a OP2 bez przelotów ok. 4 h [Ź]. Wymaga spokojnej maszyny, więc nie wieczorem. **Rekomendacja [S]:** w tygodniu 1.0 bez pełnego A/B, chyba że plan wpuszcza do 1.0 krok, który wyraźnie zmienia koszt generacji (nowa warstwa w całym lesie). Wystarczy jeden przebieg kontrolny `StandCostTest`/`costTest` na commicie RC wobec bazy DR0 (0,5 h + ok. 1 h maszyny) i werdykt w changelogu wewnętrznym.

## 10. Konfiguracja i komendy dla graczy

Mod nie ma pliku konfiguracji. Gracz ustawia [Ź `en_us.json`, `PolishForestsCommands.java`]:
- **Typy świata:** `Poland (1:1 Scale)`, `Poland (Gameplay Scale)`, `Default + Polish Forests`.
- **Ekran „Poland World Customization”:** Scale, Landscape (Natural / Present-Day Poland), Managed Forests %, Region Size %, Loose Cover (Realistic / Thin), Caves, Tatras, Alien & Invasive Species (bez działania).
- **Reguły gry:** `polishforests:forest_fauna`, `polishforests:boar_rooting` (z `mob_griefing`), `polishforests:forest_ambience`.
- **Komendy:** `/polishforests find <cel>`, `find biome <id>`, `find zone <id>`, `find stand <typ>`, `elevation`, `highest` (poziom uprawnień 2), a dla każdego `list`, `here` i `fauna [promień]`. F3 pokazuje siedlisko.
- **Konfiguracja innych modów:** Serene Seasons `seasons.toml` (start i długość), FallingTree `maxSize`/`maxScanSize` (paczka ustawia 2048, `tools/modpack/config/`).

**Ocena:** wszystko działa i jest przetłumaczone. Brakuje opisu dla gracza po angielsku w jednym miejscu: opis Modrinth wymienia tylko `find`, `find biome`, `find zone`, `here`, bez reguł gry i ustawień. **Do zrobienia:** sekcja „Settings, game rules and commands” w opisie Modrinth (wchodzi w koszt R-5). Paczka `.mrpack` nie jest publiczna. Opcja na 1.x: osobny projekt modpacka na Modrinth (decyzja użytkownika).

## 11. Lista kontrolna wydania

Kolumna „Równolegle”: **tak** = bez gry i bez Gradle, może iść obok workflow kodu; **Gradle** = krótki przebieg Gradle; **gra** = okno gry, strażnik gry użytkownika, nigdy wieczorem ani dwa klienty naraz, kolejka z gametestami M3.

| # | Punkt | Ocena | Koszt [S] | Równolegle |
|---|---|---|---|---|
| R-1 | `fabric.mod.json`: opis, `fabric-api >=0.161.0`, `suggests` Tree Harvester, `authors` według decyzji | do zrobienia | 0,5 h | tak (sprawdzenie w buildzie końcowym) |
| R-2 | `gradle.properties` `mod_version=1.0.0` | do zrobienia | 0,1 h | tak |
| R-3 | `release.yml`: opcjonalne zależności FallingTree i Tree Harvester (id projektów Modrinth do sprawdzenia), kanał *release* | do zrobienia | 0,5–1 h | tak |
| R-4 | `CHANGELOG.md` `## [1.0.0]` z „Known issues” i zdaniem o starych światach | do zrobienia | 3–4 h + 0,5 h po zamrożeniu zakresu | tak |
| R-5 | opis Modrinth (EN), summary, kategorie, sekcja ustawień, reguł i komend | do zrobienia | 2–3 h | tak |
| R-6 | galeria: lista 8–10 miejsc z komendami `find` i porą roku (agent), zrzuty (użytkownik) | do zrobienia | agent 1 h; użytkownik ok. 1 h | tak (lista); gra (użytkownik) |
| R-7 | `README.md`: stan i sekcja dla gracza | do zrobienia | 1–2 h | tak |
| R-8 | znane problemy ZP-1 … ZP-11 w changelogu i na stronie | do zrobienia | 1 h | tak |
| R-9 | `docs/02` „Testy zgodności” po R-14 … R-17 | do zrobienia | 0,5 h | tak (po testach) |
| R-10 | test parzystości kluczy `en_us`/`pl_pl` | do zrobienia | 0,5 h | Gradle (`fastTest`) |
| R-11 | zamrożenie napisów i kontrola tłumaczeń nowych kluczy M3 (skrypt z §4) | gotowe do dziś; kontrola na końcu | 0,5 h | tak |
| R-12 | decyzja PW-11 na stałe i migawka biomów, presetów, reguł i załączników | do zrobienia | 2–3 h | Gradle (`fastTest`) |
| R-13 | test wczytania starych światów (dev.37, alpha.2) | do zrobienia | 3–5 h | gra |
| R-14 | test całej paczki (`-Poptimization` + SS + FallingTree), trzy typy świata | do zrobienia | 1–2 h | gra |
| R-15 | Distant Horizons: jeden przebieg albo wpis „niesprawdzone” | do zrobienia | 1–2 h (albo 0) | gra |
| R-16 | Iris bez shaderów albo wpis „niesprawdzone” | do zrobienia | 1 h (albo 0) | gra |
| R-17 | serwer dedykowany z jednym klientem (po akceptacji EULA przez użytkownika) albo wpis „niesprawdzone” | do zrobienia | 1–2 h | gra |
| R-18 | przebieg końcowy `test_plan.py <baza> --end` (jeden pełny `tools/dev/run-tests test`, `checkArt`, gametesty obszarów, `determinism`) na commicie RC | do zrobienia | 2–4 h maszyny | gra/Gradle |
| R-19 | kontrola kosztu `StandCostTest`/`costTest` wobec DR0 (pełny A/B tylko przy dużej zmianie kosztu) | do zrobienia | 0,5 h + ok. 1 h maszyny (A/B: 4–10 h) | Gradle, spokojna maszyna |
| R-20 | paczka `1.0.0-rc.1` (`assemble -Pmod_version=1.0.0-rc.1`, `build_mrpack.py`) i lista „Do sprawdzenia w grze” na wieczór | do zrobienia | 1 h | Gradle |
| R-21 | wieczór gry użytkownika i poprawki z niego (`rc.2` w razie potrzeby) | do zrobienia | użytkownik 1 wieczór; poprawki 2–6 h | gra |
| R-22 | Modrinth: projekt, token, sekret i zmienna GitHuba, moderacja pierwszej wersji (najlepiej wcześnie w tygodniu) | **nieznane / do zrobienia** | użytkownik 0,5 h; moderacja nieznana | tak (użytkownik) |
| R-23 | gałąź `release/1.0.0`, uruchomienie `Release` (wersja `1.0.0`, kanał *release*), scalenie do `main` | do zrobienia | 1 h + przebieg CI | tak (po zgodzie użytkownika) |
| R-24 | repozytorium publiczne (linki „sources” i „issues”) i zielony przepływ `Tests` na commicie wydania | nieznane | 0,25 h | tak |
| R-25 | licencje, `CREDITS.md`, ikona | gotowe | 0 | — |
| R-26 | tłumaczenia stanu na dziś | gotowe | 0 | — |
| R-27 | zgodność Sodium, Lithium, C2ME, SS, ModMenu, FallingTree, Tree Harvester | gotowe | 0 | — |
| R-28 | progi wydajności (stan po OP2, G.78) | gotowe dla stanu OP2; po DR1 → R-19 | — | — |
| R-29 | wersje modów w paczce zamrożone na tydzień wydania (bez aktualizacji zależności) | gotowe (zasada) | 0 | — |

**Suma [S]:**
- Teksty i strona (R-1 … R-9, R-11): ok. 11–16 h agenta. Na 3–4 równoległych torach to ok. 1 dzień kalendarzowy.
- Kod i testy wydania (R-10, R-12): ok. 3 h.
- Testy w grze (R-13 … R-17): 7–12 h. Są szeregowe, poza wieczorami i w kolejce z gametestami M3, więc rozkładają się na 2–3 dni.
- Przebieg końcowy, RC i wydanie: ok. 1 dzień z wieczorem gry.

## 12. Sprawy wymagające użytkownika

1. **Zgoda na publikację** na Modrinth i GitHub Releases, wyraźna, przed R-23. Agent nie publikuje bez niej.
2. **Numer i kanał wersji:** `1.0.0`, kanał *release* (rekomendacja). Inne opcje: `1.0.0-beta.1` jako *beta*, albo RC publiczne.
3. **Konto Modrinth:** czy projekt `polish-forests` istnieje. Jeśli nie, utworzyć go według `docs/modrinth/README.md`, wygenerować token *Create versions*, dodać sekret `MODRINTH_TOKEN` i zmienną `MODRINTH_PROJECT_ID` w GitHubie. Ze względu na moderację najlepiej w pierwszych dwóch dniach tygodnia.
4. **Zrzuty ekranu do galerii:** zrobić albo wybrać z miejsc wskazanych przez agenta. Agenci nie oceniają wyglądu (G.36).
5. **Jeden wieczór gry** na `1.0.0-rc.N` z listą „Do sprawdzenia w grze”, w tym otwarcie własnego świata z paczki dev.
6. **Pole `authors` i nazwa publiczna:** ujednolicić z właścicielem praw w `LICENSE`.
7. **EULA do testu serwera dedykowanego** (R-17): akceptuje tylko użytkownik, we własnym `run/server`. Bez tego punkt trafia do znanych problemów jako „niesprawdzone”.
8. **Repozytorium publiczne:** potwierdzić, bo linki „sources” i „issues” w `fabric.mod.json` i na stronie wskazują GitHub.
9. **Decyzje drobne** (domyślne, do raportu): PW-11 na stałe dla 1.x (rekomendacja: tak), przycisk „Alien & Invasive Species” (rekomendacja: zostawić z opisem), DH i Iris (rekomendacja: DH sprawdzić, Iris opisać jako niesprawdzony), osobny projekt modpacka (rekomendacja: w 1.x).

## 13. Wnioski dla planu tygodnia

- **Tor tekstów** (R-1 … R-9, R-11) może ruszyć pierwszego dnia, obok kodu, na 2–4 agentach bez worktree, bo tylko pliki tekstowe. Pliki rozdzielić między agentów, żeby się nie nakładały: changelog, opis Modrinth, README z docs, metadane z `release.yml`.
- **Tor testów wydania w grze** (R-13 … R-17) idzie szeregowo w kolejce z gametestami M3. To wąskie gardło tygodnia razem z wieczorami użytkownika.
- **Zamrożenie zakresu i napisów** dzień przed RC, potem R-18 → R-20 → wieczór gry → R-21 → R-23.
- **Moderację Modrinth** uruchomić jak najwcześniej (R-22), bo jej czasu nie da się skrócić pracą agentów.

## Źródła

`src/main/resources/fabric.mod.json`, `gradle.properties`, `build.gradle` (l. 62–121, 132–154), `CHANGELOG.md`, `LICENSE`, `LICENSE-assets`, `CREDITS.md`, `README.md`, `docs/modrinth/README.md`, `docs/modrinth/description.md`, `.github/workflows/release.yml`, `.github/workflows/tests.yml`, `tools/build_mrpack.py`, `build/distributions/pack-contents.md` (`0.3.0-dev.37`), `tools/art/check.py`, `src/main/generated/assets/polishforests/lang/{en_us,pl_pl}.json`, `src/test/resources/registry_snapshot.txt`, `block/RegistrySnapshot.java`, `worldgen/chunk/PolandSettings.java`, `command/PolishForestsCommands.java`, `docs/02-wydajnosc.md`, `docs/wycinek/v17/ab_v17.md`, `docs/wycinek/op2/ab_op2.md`, `docs/BRIEF.md` (stan FA10, OP1, OP2, PD1, DR0, DR1), `docs/00` G.74–G.78, H, I.1, `docs/05` M3-9, `git log`/`git diff` gałęzi `release/0.2.0-alpha.2`, `git ls-remote --tags origin`.
