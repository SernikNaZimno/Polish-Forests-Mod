# Wersja 1.0 w tydzień. Plan wykonawczy

Data: 2026-12-02 (wersja 2, po uwagach dwóch sprawdzających: fakty i wykonalność, §9.1). Status: **zaakceptowany 2026-12-02 (CP-1.0-0, wszystkie rekomendacje; `docs/00` I.2)**. Prośba użytkownika: `docs/00` I.1. Do akceptacji M3 idzie dalej według `docs/05` (H.2): workflow M3 (łańcuch `make_p16*`) pracuje w `main` nad DR1. Ten łańcuch po DR1 sam przechodzi do DR2, DR3, DR4, DR-R i AB1 i każdy krok pushuje `main` [Ź `make_p16.py`, `_p16b_tmp.js`], więc plan zaczyna się od jego zatrzymania po DR1 (V1-6, §4.1 dzień 0). Plan nie zmienia zakresu całego moda (M4–M9). Wybiera tylko, co wchodzi do pierwszego wydania, a resztę przenosi do wersji 1.x.

**Podstawa.** Plan stoi na trzech raportach z `docs/research/v1/`:
- **R-zak** = `research-zakres.md`: co działa w grze, co trzeba ukryć lub naprawić, ile zostało w M3, warianty zakresu;
- **R-wyd** = `research-wydanie.md`: lista gotowości R-1 … R-29, metadane, zgodność, stare światy, Modrinth;
- **R-tor** = `research-tory.md`: worktree, RAM i procesor, czasy testów, lekki reżim testów, gorące pliki, przeróbka makerów.

Do tego `docs/05` §3 (kroki DR i kryteria KD), §5 (testy, progi, bramka, A/B) i §7 (harmonogram i plan skrócenia). Najważniejszy wniosek wszystkich trzech raportów: **gra jest dziś funkcjonalnie kompletna jak na pierwsze wydanie**. Do 1.0 brakuje głównie higieny, tekstów, testów wydania i jednego wieczoru gry, a nie nowych funkcji [Ź R-zak §0, R-wyd §0]. Wąskie gardło tygodnia to **jedna kolejka maszyny** (jeden klient gry, RAM) i wieczory użytkownika, a nie liczba agentów [Ź R-tor §0].

Oznaczenia:
- **[Ź]**: liczba ze źródła z odsyłaczem, **[S]**: szacunek planu;
- **V1-x**: decyzja do CP-1.0-0, **V1-dx**: decyzja domyślna;
- **CP-1.0-x**: punkt kontrolny użytkownika;
- **INT, HG, W1, WY, D2**: tory (§3); **P1 … P3**: partie integracji, **P5**: przegląd przed wydaniem (§4);
- **DR4-lite**: DR4 skrócone według `docs/05` §7 pkt 6 (okno W1 i drzewa na równinach i łąkach, §2.1);
- **agent-h**: godziny pracy agentów, **maszyna h**: godziny jednej kolejki przebiegów (gametesty, pełny `test`, pomiary).

**Dzień 0** to dzień akceptacji planu (godziny po CP-1.0-0, także wieczór i noc). **Dzień 1** to pierwszy pełny dzień po akceptacji, a 7 dni liczy się od dnia 1. Pory doby: **dzień** 8–17, **wieczór** 17–23 (użytkownik zwykle gra, więc plan nie liczy na maszynę), **noc** 23–8 (długie przebiegi i pomiary).

---

## 0. Decyzje dla użytkownika

Siedem dużych spraw do CP-1.0-0. Pozostałe przechodzą domyślnie (§0.2) z zasadą CP-A: drobne wybory domyślnie, w raporcie.

### 0.1 Decyzje do CP-1.0-0

| # | Pytanie | Warianty (koszt) | Rekomendacja |
|---|---|---|---|
| **V1-1** | Zakres 1.0 | (a) **minimum**: stan po DR1 + higiena (HG1, HG2) + teksty + testy wydania + przegląd przed wydaniem + wieczór gry. Koszt: **30–55 agent-h, 24–35 maszyny h**, 3–5 h gry użytkownika. Źródło: 24–42 agent-h i 13–21 maszyny h [Ź R-zak §5.1], do tego [S]: silnik torów `make_v1.py` z suchym przebiegiem (3–6 agent-h), R-10 i R-12 (2–4 agent-h), R-13 … R-15 (1–3 agent-h, 3,5–6 maszyny h), partie po 3–3,5 h zamiast 1,5–2,5 h [Ź R-tor §4] i powtórki DR1 (1–2 maszyny h). Wydanie w dniu 5–6, 1–2 dni zapasu. (b) **pośredni**: minimum + **DR4-lite** (okno W1 w `determinism`, drzewa planera w `plains`, `sunflower_plains` i `meadow` zamiast drzew wanilii, DP-125, DP-120, decyzja `grove`). 10 brakujących lasów W1, podmiana biomów nieleśnych wanilii i zasięg H modrzewia i Dbb w W1 przechodzą do 1.1 (`docs/05` §7 pkt 6). Koszt: **40–70 agent-h, 29–42 maszyny h** [S, §4.3]. Wydanie w dniu 6–7, ok. 1 dzień zapasu. Twarda bramka w dniu 4 o 12:00: jeśli DR4-lite nie jest scalone i zielone, wypada do 1.1 i plan wraca do (a). (c) **rozszerzony**: minimum + DR2, DR3, pełne DR4 i A/B nr 1. Koszt: 85–121 agent-h bez DR-R i 101–145 z DR-R, 40–55 maszyny h (+4 z DR-R) [Ź R-zak §5.2], do tego dodatki planu ok. 6–13 agent-h i 6–9 maszyny h [S]. Zapasu nie ma, szansa zmieszczenia się w 7 dniach to ok. 25–40% [Ź R-zak §5.2]. **Przepustowość maszyny** raporty liczą różnie: ok. 40–55 h w tygodniu [Ź R-zak §5.2] albo 65–75 h [Ź R-tor §4]. Wariant (b) mieści się w obu tylko przy dolnej połowie szacunku, dlatego ma bramkę i stop-listę (§4.4) | **(b) z automatycznym powrotem do (a).** DR4 ma najmniej wspólnych plików z resztą M3 i nie zmienia świata „Polska” (0 różnic), więc nie wymaga A/B przed wydaniem [Ź R-zak §3.3, §5.2]. Wersja lite odcina większą i bardziej ryzykowną część DR4 (podmiana biomów nieleśnych i 10 lasów, ok. 60% DR4 [S]) i zostawia to, co gracz widzi od razu: równiny W1 bez drzew wanilii. Zgodnie z `docs/05` §7 pkt 6. G-3 zostaje bez wyjątków. (c) **nie mieści się uczciwie w tygodniu**: etapy 2 DR2 i DR3 muszą iść po kolei, A/B zajmuje dwie noce, a DR-R „najpewniej się włączy” [Ź `docs/05` §5.3] |
| **V1-2** | Liczba torów i limit zużycia | (a) **pełny**: 3 tory kodu (HG, W1, D2) + WY + INT, w szczycie 9–10 agentów. (b) **zalecany**: 2 tory kodu (HG, W1) + WY + INT, w szczycie 8 agentów (6, gdy działa gametest, RV-9), zwykle 4–6. (c) **oszczędny**: 1 tor kodu (HG, a potem W1) + WY (1 agent) + INT, 3–4 agentów. DR4-lite zaczyna się wtedy w dniu 3, więc w praktyce wariant V1-1 (a). (d) **minimalny**: wszystko po kolei w `main` sprawdzonym `step()` z `make_p16`, tylko V1-1 (a), 2–3 agentów. Limity planu Claude są nieznane, więc: **punkt decyzji o zużyciu na koniec dnia 1** (20:00, §8 pkt 8) i automatyczne zejście w dół po dwóch pustych wynikach agenta (`null`) z rzędu | **(b)**. Więcej niż 2–3 tory kodu nie przyspieszy wydania, bo kolejka maszyny sprawdzi najwyżej 6–9 kroków dziennie [Ź R-tor §6 pkt 8]. Tor D2 (DR2 na zapas do 1.1) tylko przy V1-2 (a) i wtedy, gdy punkt decyzji z dnia 1 to pozwala (V1-6). Plan B dla nowego silnika torów: V1-2 (d) (stop-lista pkt 0b) |
| **V1-3** | Reżim testów w tygodniu | (a) **lekki**: tory uruchamiają tylko JUnit z `test_plan.py` i `fastTest -PtestForks=2`. Gametesty zamawiają przez `runs.md`. INT robi partię co 1–2 kroki (jeden pełny `test` i suma obszarów `--end`, 3–3,5 h [Ź R-tor §4]) i raz przegląd przed wydaniem (6–6,5 h [Ź R-tor §4], w dwóch częściach, §5.1). **Odstępstwo od mapy testów:** HG2 zmienia `entity/spawn/FrogSpawner` (S-1) i `sound/ForestAmbience` (S-2), a `test_plan.py` mapuje oba na obszar `fauna`, czyli na pełny spis fauny (276 min [Ź R-tor §3]). W lekkim reżimie **bez pełnego spisu fauny**; zamiast niego `fauna -Psites=sound`, `fauna -Psites=habitats` i `determinism -PdeterminismSpawnMobs` (R-zak §5.1 zakładał `fauna -Psites=census`). Opcja: spis w nocy 5/6 na rc.1 (4,6 h, zjada całą rezerwę tej nocy). (b) **dzisiejszy**: `test_plan.py --end` po każdym kroku, 3–4,5 h maszyny na krok [Ź R-tor §3]. Przy 4–5 krokach to 12–23 h, więc DR4-lite nie zmieści się z zapasem. (c) **ultralekki**: tylko przegląd przed wydaniem. Błąd wychodzi dopiero w dniu 4–5, za późno na poprawki | **(a)**, bez spisu fauny. To czasowa zmiana reguły U-7 (G.37) na tydzień 1.0. Krok zmieniający generację wspólną dla wszystkich lasów idzie w partii sam. Co nie może zniknąć: §5.2 |
| **V1-4** | Wieczór gry (CP-1.0-1) | (a) **wieczór dnia 5** na paczce `1.0.0-rc.1`, z listą ≤ 10 punktów (w tym własny świat z paczki dev, opcjonalnie serwer dedykowany, zrzuty do galerii i cała paczka, jeśli R-14 wypadło). Dzień 6 na poprawki i `rc.2`, dzień 7 zapas. (b) wieczór dnia 6: więcej czasu na DR4-lite, ale poprawki tylko w dniu 7, bez zapasu. (c) wieczór dnia 4 przy wariancie minimum i wydanie w dniu 5 | **(a)**. Przy V1-1 (a) wieczór może się przesunąć na dzień 4 (wariant c), jeśli przegląd przed wydaniem przejdzie w nocy 3/4 |
| **V1-5** | Numer wersji i publikacja | (a) **`1.0.0`, kanał *release***. Przed nim lokalne paczki `1.0.0-rc.N` (bez publikacji). Gałąź `release/1.0.0` od commitu po przeglądzie, jak przy alpha.2. Przepływ `Release` uruchamia **tylko użytkownik**, po CP-1.0-2 [Ź R-wyd §2]. (b) `1.0.0-beta.1`, kanał *beta*, a `1.0.0` po zgłoszeniach graczy (+1–2 tygodnie). (c) w tygodniu bez publikacji: „1.0 gotowe do wydania”, a publikacja, kiedy użytkownik zechce | **(a)**. **Od użytkownika w dniach 1–2** (bo moderacja pierwszej wersji nowego projektu ma nieznany czas [Ź R-wyd §0 pkt 2]): czy projekt `polish-forests` na Modrinth istnieje (jeśli nie: założyć i zgłosić), token *Create versions*, sekret `MODRINTH_TOKEN` i zmienna `MODRINTH_PROJECT_ID` w GitHubie, potwierdzenie, że repozytorium jest publiczne, i **pseudonim publiczny**: dziś `fabric.mod.json` ma `authors: ["henke"]`, a `LICENSE` mówi „Copyright (c) 2026 SernikNaZimno”. Który ma być w obu miejscach? Wszystko to robi użytkownik, agent nie zakłada kont i nie wpisuje tokenów |
| **V1-6** | Reszta M3 i kolejność z `docs/05` | (a) **plan 1.0 zastępuje kolejność `docs/05` na 7 dni.** **Workflow M3 zatrzymuje się po DR1:** główna sesja zatrzymuje go zaraz po kontroli git DR1, zanim ruszy DR2 (jeśli trzeba, wznawia DR1 makerem kończącym się na DR1, wzorem `make_p16b`…`d`) i zapisuje to w `docs/00` I. DR1 kończy jego własny workflow, a INT nic z DR1 nie dubluje. DR4-lite (przy V1-1 b) idzie przed DR2 i DR3. DR2, DR3, reszta DR4, A/B nr 1, CP-M3-1 i ewentualnie DR-R przechodzą do 1.1, DR5–DR6 do 1.2, DR7–DR9, A/B nr 2 i CP-M3-2 do 1.3 (§2.2). Punkty H.4 widoczne dla gracza (DR1-c, DR1-d) i drobne wybory DR4-lite potwierdza wieczór gry CP-1.0-1, a reszta H.3, H.4 zostaje do CP-M3-1. Worktree `pl-m2-baseline` zostaje do CP-M3-2. Opcja: tor D2 robi etap 1 DR2 (bloki osiki, `tools/art`, `SpeciesTraits`, JUnit) na gałęzi `v1/dr2` bez scalania przed wydaniem. Scala się do `main` dopiero po odcięciu `release/1.0.0`. (b) M3 stoi cały tydzień (bez D2). (c) M3 idzie równolegle według `docs/05` (DR2 po DR1, z gametestami). Bierze kolejkę maszyny, której potrzebuje wydanie, i łamie zasadę „nigdy dwa klienty gry” | **(a), D2 tylko przy V1-2 (a)** albo gdy limity pozwalają. Zysk D2: 1.1 startuje ok. 1–1,5 dnia wcześniej [S]. Strata przy limicie: zero, bo D2 odpada pierwszy |
| **V1-7** | Nowe worktree i ich usunięcie | (a) **trzy nowe worktree** `C:/Users/henke/Desktop/code/pl-v1-hg`, `pl-v1-w1`, `pl-v1-wy` (i `pl-v1-dr2` przy D2), ze sparse-checkout bez `docs/wycinek` i `docs/m2`. Każdy 0,2–0,6 GB, razem 1,5–3 GB [Ź R-tor §1] przy ok. 33 GB wolnego na C: (pomiar 2026-12-02). Zakładane w dniu 0. Zostają po wydaniu, a o usunięcie pytamy przy starcie 1.1. (b) worktree jednorazowe silnika (`isolation`) dla każdego agenta: nie działa dla kroku z 5–9 agentami na tym samym drzewie [Ź R-tor §6 pkt 1]. (c) bez nowych worktree: wszystko po kolei w `main`, tylko V1-1 (a) z V1-2 (d). Osobno: zwolnienie 2–3 GB starych wyników w `build` w `main` (dziś 3,86 GB [Ź R-tor §1]) | **(a)**. Sprzątanie `build` nie jest potrzebne (próg 15 GB jest daleko), więc domyślnie go nie robimy. Istniejące worktree zostają bez zmian. Każde usunięcie tylko za osobną zgodą |

### 0.2 Decyzje domyślne (do potwierdzenia przy CP-1.0-1, chyba że napisano inaczej)

| # | Sprawa | Domyślnie |
|---|---|---|
| V1-d1 | Stare światy po 1.0 (M3-9, duża sprawa dla graczy 1.x) | Przyjąć szew drzewostanu w nowych chunkach starych światów przy każdym wydaniu 1.x, które zmienia las. Teren bez zmian, zdanie w CHANGELOG i opisie. Bez ustawienia `forest_version` (+1–1,5 dnia [Ź `docs/05` M3-9]). Potwierdzenie przy CP-1.0-0, jeśli użytkownik chce inaczej |
| V1-d2 | Zamrożenie zapisu (PW-11) | Na stałe dla całej linii 1.x. Nowe identyfikatory tylko na końcu. Migawka obejmuje też biomy, presety, reguły gry i załącznik `column_climate` (R-12, HG2). Reguła obowiązuje także wtedy, gdy rozszerzenie testu R-12 wypadnie do 1.0.x (stop-lista pkt 7a) |
| V1-d3 | Przycisk „Alien & Invasive Species” (U-1) | Ukryć przycisk. Pole kodeka `alien_species` zostaje (stare światy). Wraca w M8 |
| V1-d4 | `/polishforests fauna` (U-3) | `requires(LEVEL_GAMEMASTERS)` jak w `find`. `here` i `list` zostają dla wszystkich |
| V1-d5 | DP-169 (`find` wskazuje odrzucone miejsca, U-5) | Poprawka w HG1, jeśli zmieści się w 2 agent-h, inaczej znany problem |
| V1-d6 | DP-20 (gałązki w pierwszych dniach świata, U-7), DP-213 (awaria SS przy wyjściu) | Znane problemy, bez zmiany kodu. DP-213 też zgłosić autorom SS (tekst przygotowuje WY, wysyła użytkownik) |
| V1-d7 | Distant Horizons i Iris | DH: jeden przebieg (R-15), jeśli da się go dodać przez Gradle z repozytorium Maven jak Sodium. Inaczej punkt listy wieczoru gry albo „niesprawdzone”. Iris: „niesprawdzone” (nie ma go w paczce, a pobieranie spoza Gradle jest zabronione) |
| V1-d8 | Serwer dedykowany (R-17) | Test robi użytkownik w wieczór gry, w swoim katalogu i z własną akceptacją EULA. Agent nigdy nie akceptuje EULA. Bez testu: „niesprawdzone” w znanych problemach |
| V1-d9 | Metadane (R-1, R-3) | `fabric-api >=0.161.0`, Tree Harvester w `suggests` i w opcjonalnych zależnościach `release.yml`, nowy jednozdaniowy `description` |
| V1-d10 | Numery paczek w tygodniu | Paczki po partiach dalej jako `0.3.0-dev.N`, licznik od ostatniej paczki workflow M3 + 1 (dziś ostatnia to `0.3.0-dev.37` w `build/distributions`; INT-0 czyta stan po DR1). Paczki do gry jako `1.0.0-rc.N` |
| V1-d11 | Zamrożenie zakresu i napisów | Koniec dnia 4 (23:00). Potem tylko poprawki usterek, bez nowych kluczy językowych poza poprawkami tekstu |
| V1-d12 | Galeria Modrinth | Agent przygotowuje listę 8–10 miejsc z `/polishforests find …` i porą roku, a zrzuty robi albo wybiera użytkownik (G.36). Bez zrzutów użytkownika usuwamy z opisu zrzuty M2 z drzewami wanilii, a w galerii zostaje logo |
| V1-d13 | `ModLanguageProvider` | Bez podziału na dzień 0. Każdy tor dopisuje klucze w swoim bloku na końcu metody, a INT scala |
| V1-d14 | Osobny projekt modpacka na Modrinth | W 1.x (decyzja użytkownika później) |
| V1-d15 | Kontrola R-13 (stare światy) | W dniu 2 INT tylko przygotowuje zapisy: buduje alpha.2 Gradle'em w istniejącym worktree `release-a2` (bez pobierania jaru) i tworzy świat w `0.3.0-dev.37` i w `0.2.0-alpha.2`. Właściwe otwarcie obu światów w buildzie RC idzie w przeglądzie (noc 4/5, 0,5 h), a po `rc.2` z poprawkami zapisu lub rejestru jeszcze raz (dzień 6, 0,5 h). Jeśli automatyzacja nie powstanie w 3 h, punkt przechodzi na listę wieczoru gry (własny świat użytkownika z paczki dev) |
| V1-d16 | Strażnik gry a nowe worktree | Strażnik pomija dziś procesy java z `Przyrodniczo zgodne lasy`, `pl-pre-`, `GradleDaemon` i `gradle-wrapper` w linii poleceń. Robotnicy testów i `runDatagen` w `pl-v1-*` mają w linii poleceń ścieżkę worktree, a klient alpha.2 ścieżkę `release-a2`, więc strażnik wziąłby je za grę użytkownika. Domyślnie INT-0 dopisuje do wykluczeń `pl-v1-` i `release-a2` i raz sprawdza strażnika w trakcie `fastTest` toru (strażnik ma wtedy zwrócić pustą listę). Wzorzec dla gier użytkownika (`steamapps`, `Epic Games` …) bez zmian |
| V1-d17 | Próba przepływu `Release` | Przepływ nie ma trybu próbnego (wejścia: wersja i kanał), a każde uruchomienie publikuje. Domyślnie: lokalna kontrola dokładnie jak w CI (RV-7) w dniu 3 i w dniu 6. Opcja dla użytkownika: WY dopisuje w dniach 1–2 wejście `dry_run` (pomija kroki publikacji), a użytkownik sam uruchamia próbę w dniu 3 |

---

## 1. Cel i definicja „1.0 gotowe”

**Cel:** w 7 dni kalendarzowych od CP-1.0-0 wydać `1.0.0` z dzisiejszej gry (stan po DR1), uporządkowanej i opisanej, a przy V1-1 (b) także z DR4-lite. Wydanie ma przejść te same bramki jakości co kroki wycinka.

**1.0 jest gotowe, gdy wszystkie punkty są spełnione:**

| # | Punkt | Dowód |
|---|---|---|
| G-1 | Commit wydania na `release/1.0.0` jest **zamkniętym krokiem**, nie WIP. DR1 zamknięty albo cofnięty (`git revert`, §7) | `git log`, „Stan po DR1” w `docs/05` |
| G-2 | Przegląd przed wydaniem (§5.1, obie części) PASS na commicie RC, w tym jeden pełny `tools/dev/run-tests test`, `checkDatagen`, `checkArt`, `checkSound` | `handoff/V1-RC/results.md` |
| G-3 | `determinism` bez paczki i z C2ME: teren identyczny (także w oknie W1), dekoracja tylko w zakresie zmian 1.0 (DR1, DR4-lite). Złote pliki terenu bit w bit. DR4-lite nie zastępuje biomów nieleśnych, więc G-3 nie ma wyjątków | logi gametestu |
| G-4 | `RegistrySnapshotTest` zielony. Migawka od `release/0.2.0-alpha.2` ma same dopisane wiersze (−0) i obejmuje biomy, presety, reguły gry i załącznik chunka (R-12), chyba że R-12 wypadło do 1.0.x według stop-listy pkt 7a | `git diff --stat`, JUnit |
| G-5 | Koszt: bramka DR1 `StandCostTest` ≤ 1,02 wobec DR0 (workflow DR1). Na commicie RC `costTest` z bramką wobec bazy DR0 bez nowych przekroczeń. Przy DR4-lite przebieg kontrolny 2 miejsc W1 (raport) | raport przeglądu |
| G-6 | Higiena widoczna dla gracza: U-1 … U-4 zrobione, U-5 zrobione albo w znanych problemach. Test parzystości kluczy `en_us`/`pl_pl` zielony (z jednym dozwolonym wyjątkiem, R-10) | JUnit, gametest `ui` |
| G-7 | Zapis i serwer: S-1 (DP-185), S-2 (DP-186), S-3 (DP-175) poprawione albo opisane. Jar wydania bez klas gametestów (S-9) | JUnit, lista plików jaru |
| G-8 | Stary świat z `0.3.0-dev.37` i z `0.2.0-alpha.2` otwiera się **w buildzie RC** bez błędów rejestru w logu (R-13 w przeglądzie, po `rc.2` powtórka albo punkt wieczoru gry) | log, lista z wieczoru |
| G-9 | Wieczór gry na `1.0.0-rc.N` zrobiony. Lista ≤ 10 punktów odhaczona, żadna usterka blokująca nie jest otwarta | odpowiedź użytkownika (CP-1.0-1) |
| G-10 | Materiały: `mod_version=1.0.0`, `fabric.mod.json` (R-1), `CHANGELOG.md` `## [1.0.0]` ze znanymi problemami (sekcję wycina awk z `release.yml`, sprawdzone lokalnie), opis i krótki opis Modrinth bez „Alpha” i ze zgodnymi liczbami (38 biomów, 18 typów lasu, 15 gatunków, **4 nowe zwierzęta i żaba trawna (wanilia) ze spawnerem moda**), `README.md` | `git diff`, skrypt kontroli liczb (liczy zwierzęta tak samo) |
| G-11 | Zgoda użytkownika na publikację (CP-1.0-2) zapisana w `docs/00` I. Przepływ `Release` uruchomiony przez użytkownika. Bez zgody stan to „1.0 gotowe do wydania” | `docs/00` I, tag `v1.0.0` |
| G-12 | `release/1.0.0` scalona z powrotem do `main` (`--no-ff`, bez force). BRIEF i `docs/01` §8 uaktualnia główna sesja | `git log` |

Moderacja Modrinth nie jest częścią definicji, bo nie mamy na nią wpływu. Jeśli wersja czeka w moderacji, 1.0 jest wydane na GitHub Releases.

---

## 2. Zakres

### 2.1 W 1.0

| Część | Treść | Wariant |
|---|---|---|
| Gra dziś | oba typy świata „Polska” w obu skalach i trybach N/D, 38 biomów, jaskinie i biomy jaskiniowe wanilii, Tatry, 18 typów lasu z drzewostanem planera, 15 gatunków z pełnym drewnem, runo, mchy, martwe drewno, pory roku, 4 nowe zwierzęta (sójka, wiewiórka, sarna, dzik) i żaba trawna (wanilia) ze spawnerem moda, wszystkie z dźwiękiem, mrowiska, W1 z 8 lasami moda [Ź R-zak §1; migawka rejestru] | (a), (b) |
| DR1 | typy składu wydzieleń gospodarczych (brzezina, sośnina i świerczyna sadzona w trybie D), modrzew poza Tatrami, `find stand`. Kończy go jego własny workflow M3: przebiegi etapu 2, bramka ABBA, pełny `run-tests`, recenzja, poprawki, kontrola git [Ź `docs/05` „Projekt DR1”] | (a), (b) |
| HG1 (higiena gracza) | U-1 przycisk gatunków obcych, U-2 podpowiedź suwaka lasów gospodarczych, U-3 uprawnienia `fauna`, U-4 DP-196, U-5 DP-169 (V1-d5), S-7 lista dozwolonych ostrzeżeń w logu (z logu `ui` INT, §6), S-9 jar bez gametestów [Ź R-zak §2] | (a), (b) |
| HG2 (zapis, serwer, testy wydania) | S-1 DP-185 żaby w zapisie (`entity/spawn/FrogSpawner`), S-2 DP-186 słuchacze pejzażu (`sound/ForestAmbience`), S-3 DP-175 ThreadLocal, R-10 test parzystości języków, R-12 rozszerzenie migawki. **Źródła R-12** (dziś `RegistrySnapshot.lines()` czyta tylko `BuiltInRegistries.BLOCK`, `ITEM` i `ENTITY_TYPE`, a biomy i presety to dane datapacka): biomy z listy plików `src/main/generated/data/polishforests/worldgen/biome` (38 plików), presety z `src/main/resources/data/polishforests/worldgen/world_preset` (`poland`, `default_polish_forests`), reguły gry `polishforests:*` z rejestracji (`FaunaRules` i inne), załącznik `column_climate` z `ColumnClimates`. R-12 to tier high z 1 h rezerwy [Ź R-zak §2.2, R-wyd §11; kod] | (a), (b) |
| WY (teksty) | R-1, R-3 … R-9, R-11: metadane, CHANGELOG `[1.0.0]`, opis Modrinth, README, znane problemy ZP-1 … ZP-11, lista galerii, `docs/02` „Testy zgodności”, `docs/modrinth/README.md` [Ź R-wyd §5, §6] | (a), (b) |
| Testy wydania | R-13 stare światy (w buildzie RC), R-14 cała paczka, R-15 DH (V1-d7), R-17 serwer (V1-d8), R-18 przegląd przed wydaniem, R-19 koszt [Ź R-wyd §11] | (a), (b) |
| DR4-lite | DR4a: okno W1 w `determinism` (DP-208) z referencją na `main` z DR1. Potem drzewa planera w `plains`, `sunflower_plains`, `meadow` (`SOLITARY` i kępy, mixin filtrujący dekorację drzew wanilii), decyzja `grove` (domyślnie zamienić na świerczynę), mocniejsze kryterium pni w `vanilla_forests` (DP-125), biom powierzchni na wysokich szczytach (DP-120), przebieg kontrolny 2 miejsc W1 [Ź `docs/05` DR4, §7 pkt 6] | tylko (b) |

**Nie wchodzi do 1.0:** DR2, DR3, z DR4: 10 brakujących lasów W1, podmiana biomów nieleśnych wanilii i zasięg H modrzewia i Dbb w W1 (DR1-c w W1), DR5–DR9, DR-R, A/B nr 1 i nr 2, opcje DR-O1 … DR-O3, render z listy porządkowej, Iris, ekran „Dostosuj” w W1, osobny projekt modpacka, pełny spis fauny (V1-3).

### 2.2 Po 1.0 (zakres moda bez zmian)

| Wersja | Zakres | Kamień | Uwagi |
|---|---|---|---|
| 1.0.x | poprawki po zgłoszeniach, tanie wpisy listy porządkowej (DP), DP-213 po odpowiedzi SS, R-12, jeśli wypadło (stop-lista pkt 7a) | — | bez zmian generacji, jeśli się da |
| **1.1** | DR2 (osika, dąb bezszypułkowy; etap 1 może być gotowy z toru D2), DR3 (zręby, uprawy, młodniki), reszta DR4 (10 lasów W1, biomy nieleśne, H modrzewia i Dbb; albo do M5 według `docs/05` §7 pkt 6, decyzja przy CP-M3-1), całe DR4, jeśli wypadło z 1.0, DP-211 i DP-212, **A/B nr 1**, **CP-M3-1**, DR-R według reguły `docs/05` §5.3 | M3 | szew w nowych chunkach (V1-d1); ok. 7–12 dni [S z Ź `docs/05` §7] |
| **1.2** | DR5 (grusza, czereśnia, kwitnienie), DR6 (drzewa pól trybu D, wierzby głowiaste, torfowiska) | M3 | nowe bloki tylko dopisywane (V1-d2) |
| **1.3** | DR7 (puszcze NE, kwaśne dąbrowy, brzoza omszona), DR8 (łęgi i grądy), DR9, **A/B nr 2**, **CP-M3-2**, pytanie o usunięcie `pl-m2-baseline` | M3 (koniec) | |
| 1.4 | piętra lasu: podszyt, krzewy, owoce, grzyby, fenologia | M4 | |
| 1.5 | pełna lista krajobrazów: Sudety, Bieszczady, Jura, reszta ok. 30 typów | M5 | |
| 1.6 | fauna: rdzeń (format gatunku, kolejne gatunki T1) | M6 | |
| 1.7 | fauna: rozbudowa (ptaki w trzech warstwach, T2) | M7 | |
| 1.8 | tryby świata i dynamika: rolnictwo, infrastruktura leśna, gatunki obce (wraca U-1), dynamika lasu | M8 | |
| 1.9 | dopracowanie: wydajność, render z listy porządkowej, Distant Horizons, Iris, balans | M9 | |

Numery 1.4+ są orientacyjne. Kolejność M4–M9 ustali użytkownik po 1.3.

---

## 3. Tory pracy

**Zasady wspólne** [Ź R-tor §5]:
- Tylko **INT** scala do `main`. Tylko INT używa klienta gry, pełnego `test` i pomiarów. To jedyny dysponent kolejki maszyny.
- Tory pracują na gałęziach `v1/<tor>` w swoich worktree. Na początku kroku robią `git merge main`. Bez rebase, bez force, pushują tylko swoją gałąź.
- **Każdy krok toru kończy się commitem zapisanym w propozycji** (`docs/research/v1/tory/<tor>/<krok>.md`, pole `commit: <sha>`). Partia scala dokładnie ten commit (`git merge --no-ff <sha>`), nie czubek gałęzi. W jednym worktree pisze naraz tylko jeden agent: poprawki po recenzji kroku N robi agent kroku N+1 po commicie swojego etapu (albo krótko żyjący worktree tego toru); recenzenci tylko czytają.
- **Pliki tylko INT:** `docs/BRIEF.md`, `docs/00`, `docs/04`, `docs/05`, `docs/06`, `docs/mapa-testow.md`, `tools/dev/test_plan.py`, `build.gradle`, `gradle.properties`, `src/test/resources/registry_snapshot.txt` i `src/main/generated/**` (tylko regeneracja). Tory składają propozycje w `docs/research/v1/tory/<tor>/<krok>.md`: stan kroku, commit, drobne wybory, wpisy mapy testów, zamówione gametesty, linia BRIEF.
- Tor nie commituje `src/main/generated`. Wolno mu zrobić **lokalny `runDatagen`** (ciężki slot, nigdy obok gametestu, strażnik gry przed startem), żeby jego JUnit widziały nowe klucze i palety (R-10, `SpeciesCompletenessTest`, `WoodSetTest`, `BiomeJsonTest`). Przed commitem kroku tor przywraca `src/main/generated` do stanu gałęzi. INT robi `runDatagen` i `checkDatagen` w commicie scalenia.
- Sole tylko nowe, stałe enumów tylko na końcu, `landscape/m1` nietknięte, rejestr tylko dopisywany.

| Tor | Zakres | Pliki własne | Worktree / gałąź | Agenci (naraz, model, wysiłek) | Zależności |
|---|---|---|---|---|---|
| **INT** integracja | krok INT-0 (dzień 0: sloty, strażnik, licznik paczek); partie P1 … P3 i przegląd P5; R-2, R-13, R-14, R-15, R-18, R-19, R-20; paczki; gałąź `release/1.0.0`; dokumentacja z propozycji torów. **DR1 kończy jego własny workflow M3; INT nic z DR1 nie dubluje** | pliki tylko INT (wyżej), `CHANGELOG.md` przy scalaniu, gametesty świata (`DeterminismClientGameTest` poza oknem W1, `HabitatsClientGameTest`) | `main` (główny katalog), gałąź `main` | 1–2 naraz: integrator (Opus, high), uruchamiacz przebiegów (Sonnet, medium), kontrola git (Sonnet, low) | **warunek startu kolejki:** workflow M3 zatrzymany po kontroli git DR1, `tools/dev/kill-stale-gametest --list` pusty, brak procesów Gradle tego repo (nigdy dwa klienty gry) |
| **HG** higiena kodu | HG1 (tier low): U-1 … U-5, S-7, S-9. HG2 (tier high: spawner, rejestr): S-1, S-2, S-3, R-10, kod testu R-12. Potem poprawki z przeglądu i wieczoru gry | `client/screen/PolandWorldOptionsScreen`, `command/` (`FaunaCommand`, `HabitatTargets`), `client/datagen/ModLanguageProvider` (właściciel w tygodniu), `entity/spawn/FrogSpawner`, `sound/ForestAmbience`, `block/RegistrySnapshot` i nowe testy JUnit | `pl-v1-hg`, `v1/hg` | 2–3 naraz: wykonawca (Opus; HG1 medium, HG2 high), recenzent (Opus, medium; HG2: 2 recenzentów), poprawki (Sonnet, medium) | HG2 po scaleniu HG1 (P1), bo oba dotykają `ModLanguageProvider` |
| **W1** krok DR4-lite | DR4a: okno W1 w `determinism` (pierwszy podkrok). DR4-lite: mixin drzew w `plains`, `sunflower_plains`, `meadow`, decyzja `grove`, DP-120, DP-125 | `worldgen/vanilla/*` (`VanillaForests`, `VanillaForestWorld`), nowy mixin dekoracji, `mixin/ChunkGeneratorVanillaForestsMixin`, **własny blok na końcu `client/datagen/ModVegetation`**, **`gametest/VanillaForestsClientGameTest` (DP-125)**, `gametest/ForestPerformance` (2 miejsca W1), okno W1 w `DeterminismClientGameTest` (wyjątek, tylko DR4a); klucze językowe w swoim bloku | `pl-v1-w1`, `v1/w1` | 2–3 naraz: wykonawca (Opus, high), 2 recenzentów (Opus, high), poprawki (Sonnet, medium) | po zamknięciu DR1 (`git merge main`); referencja okna W1 liczona przez INT w P1 na `main` z DR1, przed zmianą drzew W1 |
| **WY** wydanie (bez Gradle) | R-1, R-3 … R-9, R-11: CHANGELOG, opis i krótki opis Modrinth, README, ZP-1 … ZP-11, lista galerii, `docs/02` „Testy zgodności”, `docs/modrinth/README.md`, tekst zgłoszenia DP-213 dla SS; opcjonalnie wejście `dry_run` w `release.yml` (V1-d17) | `CHANGELOG.md` (szkic i treść), `docs/modrinth/*`, `README.md`, `CREDITS.md`, `.github/workflows/release.yml`, `src/main/resources/fabric.mod.json`, `docs/02` (sekcja zgodności) | `pl-v1-wy` (sparse), `v1/wy` | 2–3 naraz w dniach 1–3 (każdy agent ma inne pliki): pisarze (Sonnet, medium), 1 sprawdzający fakty i liczby wobec kodu i „Stan po …” (Opus, medium); w dniach 4–6 1 agent | bez Gradle; końcowa sekcja znanych problemów po zamrożeniu zakresu (dzień 4) i po wieczorze gry |
| **D2** (opcja, V1-6) | etap 1 DR2: `SpeciesTraits`, `ASPEN` z pełnym zestawem bloków, wpis w `tools/art`, Dbb z korą i liśćmi, JUnit. Bez gametestów, bez scalania przed odcięciem `release/1.0.0` | `block/*` (dopisy na końcu `ModBlocks`; przedmioty rejestruje `ModBlocks`, byty `ModEntities`), `tools/art/`, `worldgen/habitat/Species*`, `worldgen/tree/SpeciesShape`; do `ModVegetation` dopisuje dopiero po odcięciu `release/1.0.0` | `pl-v1-dr2`, `v1/dr2` | 1–2 naraz: wykonawca (Opus, high), recenzent (Opus, medium) | od dnia 3, tylko przy V1-2 (a) i zgodzie punktu decyzji z dnia 1; odpada jako pierwszy |

**Agenci naraz w zalecanym trybie V1-2 (b):** INT 1–2, HG 2–3, W1 2–3, WY 2–3, czyli w szczycie 8 (semafor `MAXAGENTS = 8`), a gdy działa gametest, 6 (RV-9). Zwykle 4–6. Priorytet przy semaforze: INT > W1 > HG > WY > D2. Limit silnika to min(16, CPU−2) = 10.

**Gradle w torach:** naraz najwyżej 1 lekki przebieg obok gametestu (kompilacja, wybrane klasy z `-PtestForks=1`). Bez gametestu 1 ciężki i 1 lekki albo 2 × `fastTest -PtestForks=2`. W czasie pomiaru zero Gradle w torach [Ź R-tor §2]. Pilnują tego sloty plikowe z §8. **Przed każdym `fastTest -PtestForks=2` i lokalnym `runDatagen` tor uruchamia strażnika gry** (to długi przebieg, 22–30 min) i przy grze czeka jak INT. Do zamknięcia DR1 workflow M3 nie bierze slotów, więc tory nie uruchamiają wtedy Gradle w nocy (23–8, bramka ABBA DR1), a w dzień tylko lekki przebieg, gdy `kill-stale-gametest --list` pokazuje gametest.

---

## 4. Harmonogram dzień po dniu (wariant zalecany V1-1 b)

### 4.1 Tabela torów

| Dzień | INT (maszyna) | HG | W1 | WY | Użytkownik |
|---|---|---|---|---|---|
| **0** (dzień akceptacji, po CP-1.0-0) | workflow M3 kończy DR1 w `main` (etap 2, bramka, recenzja, poprawki, kontrola git); **główna sesja zatrzymuje go po kontroli git DR1** (wpis w `docs/00` I); pisze `make_v1.py` i robi suchy przebieg (§8 pkt 0); INT-0 (sloty, strażnik V1-d16, licznik paczek); worktree (V1-7) i pierwsze kompilacje po kolei jako lekki przebieg | — | — | — | CP-1.0-0 (V1-1 … V1-7) |
| **1** dzień | jeśli DR1 trwa: czeka (DR1 robi jego workflow); kolejka startuje po spełnieniu warunku startu (§3); pierwsze kompilacje worktree, jeśli nie skończyły się w dniu 0 | HG1: kod, JUnit, recenzja | DR4a (okno W1 w `determinism`, sam kod gametestu); „Projekt DR4-lite” | 3 pisarzy: CHANGELOG (szkic z „Stan po …”), opis Modrinth, README z metadanymi (R-1, R-3); opcjonalnie `dry_run` | V1-5: Modrinth, token, sekrety, pseudonim, repozytorium publiczne |
| 1, 20:00 | **punkt decyzji o zużyciu** (§8 pkt 8): wariant (b) zostaje albo od razu (a) i V1-2 (c) | — | — | sprawdzanie faktów | gra (testy czekają) |
| 1 noc | workflow DR1: bramka ABBA, pełny `run-tests`, powtórki po rundach recenzji (cisza, tory bez Gradle) | — | — | — | — |
| **2**, 08:00 | **bramka DR1**: DR1 zamknięty? Nie → stop-lista pkt 0 (wariant a) | | | | |
| **2** dzień | **P1**: HG1 + DR4a, referencja okna W1 na `main` z DR1 (`determinism` ×2), `ui` (log do S-7), paczka dev; po P1 pierwsze `vanilla_forests` dla W1 (priorytet 1); R-13: tylko przygotowanie zapisów (V1-d15) | HG2: kod i JUnit (spawner, migawka, parzystość) | DR4-lite etap 1 (mixin równin) z liczbami `vanilla_forests` z P1 | opis Modrinth gotowy, lista galerii, ZP-1 … ZP-11, `docs/modrinth/README.md` | — |
| 2 wieczór | — (maszyna nie liczona) | recenzja HG2 (2 osoby, bez maszyny) | etap 1 dalej | — | gra |
| 2 noc | R-14 cała paczka (1–2 h), R-15 DH (1–1,5 h) | — | — | — | — |
| **3** dzień | krótkie `vanilla_forests` dla etapu 2 W1 rano (priorytet 1); poprawki HG2 do 12:00; **P2 najpóźniej o 13:00**: HG2 + WY (metadane, README), migawka przegenerowana (tylko dopisy), pełny `test`, `determinism` bez paczki i `-PdeterminismSpawnMobs`, `fauna -Psites=sound`, `ui`; paczka dev. Lokalna kontrola wydania (RV-7) | poprawki HG2; S-7 potwierdzone przez INT | DR4-lite etap 2 (DP-125, DP-120, `grove`), commit do 17:00; recenzja (2) wieczorem; poprawki do 22:00 | CHANGELOG pełny szkic; `docs/02` szkic | opcjonalnie próba `Release` z `dry_run` (V1-d17) |
| 3 noc | **P3**: DR4-lite (pełny `test`, `determinism` ×2 z oknem W1, `vanilla_forests`, `caves`, `cave_biomes` w W1, `checkDatagen`) z rezerwą na powtórkę obszaru | — | — | — | — |
| **4** dzień | wyniki P3; jedna runda poprawek i powtórka obszarów W1 (0,5–1,5 h); **bramka DR4 o 12:00**; potem **przegląd cz. 1** (obszary niezależne od DR4, §5.1, 2,5–3 h) | poprawki z P2 i przeglądu cz. 1 | poprawki z P3 | znane problemy według zakresu | — |
| 4, 23:00 | zamrożenie zakresu i napisów (V1-d11) | — | — | — | gra |
| 4 noc | **przegląd cz. 2** (§5.1): pełny `test`, `determinism` w obu wersjach, karta, obszary W1, R-13 w buildzie RC (0,5 h), na końcu w ciszy przebieg kontrolny W1 (1 h), MSPT i `costTest` z bramką wobec DR0 | — | — | — | — |
| **5** dzień | wyniki przeglądu; powtórki tylko zmienionych obszarów (0,5–2 h, do 14:00); **paczka `1.0.0-rc.1` o 16:00 z tego, co przeszło** i lista „Do sprawdzenia w grze” ≤ 10 punktów | poprawki z przeglądu | poprawki z przeglądu | CHANGELOG `[1.0.0]` prawie gotowy; lista galerii z komendami | — |
| 5 wieczór | nic (użytkownik gra) | — | — | — | **CP-1.0-1: wieczór gry** na rc.1 (2–3 h): lista, własny świat z dev, opcjonalnie serwer (V1-d8) i zrzuty |
| 5 noc | rezerwa (albo spis fauny przy wyborze opcji w V1-3) | — | — | — | — |
| **6** dzień | obszary zmienione po wieczorze i pełny `test` (1–3 h); `rc.2`, jeśli były poprawki; R-13 jeszcze raz, jeśli poprawki dotknęły zapisu lub rejestru; lokalna kontrola wydania (RV-7) na wersji `1.0.0`; gałąź `release/1.0.0` | poprawki z wieczoru (2–6 agent-h) | poprawki z wieczoru | znane problemy ostatecznie; `docs/02` z wynikami R-13 … R-17 | **CP-1.0-2**: zgoda na publikację |
| **7** | zapas; po zgodzie scalenie `release/1.0.0` do `main` | — | — | — | uruchamia przepływ `Release` (wersja `1.0.0`, kanał *release*) |

**Reguła rc.1:** `rc.1` powstaje o 16:00 dnia 5 z tego, co przeszło. Usterki nieblokujące idą do znanych problemów. Przy usterce blokującej w DR4-lite DR4 wypada przez `git revert -m 1` scalenia P3 (i powtórka `determinism` ×2, ok. 1 h) jeszcze w dniu 5, zanim wieczór gry przesunąłby się na dzień 6.

**P2 bez HG2:** jeśli poprawki HG2 nie są gotowe o 13:00 dnia 3, P2 idzie bez HG2 (WY i dokumenty), a HG2 wchodzi do P3 w nocy (wspólna partia, +0,5–1 h). Jeśli i wtedy nie jest gotowe, S-1 albo S-3 przechodzi do znanych problemów (stop-lista pkt 7), a R-12 do 1.0.x (pkt 7a).

Tor D2 (opcja) pracuje w dniach 3–6 bez maszyny i scala się do `main` dopiero po odcięciu `release/1.0.0`.

**Wariant minimum (V1-1 a):** bez kolumny W1, bez P3 i bez okna W1 w P1. Przegląd w nocy 3/4 (cz. 1 w dzień 3 po P2, cz. 2 w nocy), rc.1 w dniu 4, wieczór gry w dniu 4 (albo 5), wydanie w dniu 5–6, dni 6–7 to zapas.

### 4.2 Ścieżka krytyczna

Zatrzymanie workflow M3 po DR1 (dzień 0) → DR1 zamknięty (najpóźniej dzień 2, 08:00) → P1 z referencją okna W1 (dzień 2) → DR4-lite z 2 recenzentami (dni 2–3) → P3 (noc 3/4) → bramka DR4 (dzień 4, 12:00) → przegląd cz. 1 (dzień 4) i cz. 2 (noc 4/5) → rc.1 (dzień 5, 16:00) → wieczór gry (5) → poprawki i rc.2 (6) → CP-1.0-2 → `Release` (6–7).

Teksty (WY), HG i testy wydania R-13 … R-15 leżą poza ścieżką krytyczną: mają 1–2 dni luzu. Bez DR4-lite ścieżka skraca się o ok. 1 dzień.

### 4.3 Kolejka maszyny (jeden klient gry)

Partia liczona na 3–3,5 h czystego czasu [Ź R-tor §4] i 0,5–1 h rezerwy na powtórkę obszaru po poprawce. Wieczory mają **0 h**: strażnik zatrzymuje gametesty, gdy użytkownik gra, a plan zakłada, że gra co wieczór. Krótkie zamówienia torów idą w dzień z priorytetem 1.

| Doba | Dzień 8–17 | Wieczór 17–23 | Noc 23–8 | Razem maszyny h [S] |
|---|---|---|---|---|
| 0–1 | DR1 (własny workflow M3) 3–4 | 0 | DR1: bramka ABBA i powtórki po recenzji 1–2 | 4–6 |
| 2 | P1 3–3,5 + rezerwa 0,5–1, R-13 przygotowanie 1–1,5, krótkie W1 0,3 | 0 | R-14 1–2, R-15 1–1,5 | 6,8–9,8 |
| 3 | krótkie W1 0,3, P2 3–3,5 + rezerwa 0,5–1, kontrola wydania 0,5 | 0 | P3 3–3,5 + rezerwa 0,5–1 | 7,8–9,8 |
| 4 | powtórki po P3 0,5–1,5, przegląd cz. 1 2,5–3 | 0 | przegląd cz. 2 3–3,5, R-13 w RC 0,5, w ciszy: kontrolny W1 1, MSPT 0,2, `costTest` 0,5 | 8,2–10,2 |
| 5 | powtórki 0,5–2, rc.1 0,3 | 0 (wieczór gry) | rezerwa 0–2 | 0,8–2,3 (+ rezerwa) |
| 6 | obszary zmienione i `test` 1–3, rc.2 0,3, R-13 0–0,5, kontrola wydania 0,5 | 0 | rezerwa 0–2 | 1,8–4,3 (+ rezerwa) |
| 7 | rezerwa 0–4 | 0 | — | 0 (+ rezerwa) |
| **Razem** | | | | **29–42 h pracy + 0–8 h rezerwy** |

Najcięższe doby to 3 i 4: 8–10 h czystego czasu, czyli z przerwami między agentami (20–30% [Ź R-tor §4]) 10–13 h z 17 h dnia i nocy. Każda noc ma więc co najmniej 1,5–2,5 h luzu (noc 4/5 najmniej) na jedno przerwanie przez grę (zanotowane 42–112 min [Ź R-tor §4]). Pomiary są tylko w nocy 4/5, a bramka DR4 zapada w dzień 4, nie w tej samej nocy.

**Przepustowość:** 65–75 h w tygodniu według R-tor §4, ok. 40–55 h według R-zak §5.2. Plan (b) zajmuje 29–42 h: ok. 40–65% przepustowości z R-tor, a przy dolnym szacunku R-zak (40 h) górna granica planu już go przekracza. Dlatego bramka DR4 i stop-lista (§4.4) są twarde. Wariant (a) potrzebuje 24–35 h i mieści się w obu szacunkach. Wariant (c) potrzebowałby 46–68 h [S, V1-1], czyli więcej niż dolny szacunek i 70–100% górnego.

**Ciężki slot poza kolejką:** pierwsze kompilacje 3 worktree (4 z D2) po 5–10 min po kolei (blokady cache Loom) i pierwszy `fastTest` w torze (30–40 min) przy jego pierwszym kroku [Ź R-tor §1]. Razem 1,5–2,5 h ciężkiego slotu w dniach 0–1, poza maszyną h.

**Zasady kolejki:**
- długie przebiegi (`determinism`, przegląd, R-14, R-15, kontrolny W1) w nocy i do południa;
- krótkie zamówienia (≤ 10 min: `ui`, `vanilla_forests`, karta jednego lasu) w dzień, z priorytetem 1;
- wieczorem przebieg tylko wtedy, gdy strażnik nie widzi gry, i tylko ≤ 10 min (bonus, nie plan);
- pomiary (`costTest`, kontrolny W1, MSPT w przeglądzie) tylko w nocy i tylko bez Gradle w torach (slot `quiet`, §8); bramkę ABBA DR1 robi workflow M3;
- strażnik gry użytkownika przed każdym przebiegiem i co 60 s, czekanie w raporcie.

### 4.4 Stop-lista (co wycinamy najpierw, gdy dzień się opóźnia)

Kolejność jest stała. Decyzję podejmuje integrator i zapisuje ją w „Stan po partii”.

| # | Co wypada | Kiedy | Zysk [S] |
|---|---|---|---|
| 0 | DR4-lite do 1.1 od razu (wariant a); W1 zostawia DR4a na gałęzi `v1/w1` na 1.1 | DR1 niezamknięty w dniu 2 o 08:00 | 1 dzień |
| 0b | silnik torów: powrót do sprawdzonego `step()` z `make_p16` kolejno w `main`, wariant (a), V1-2 (d); WY dalej jako zwykli agenci bez kolejki maszyny | silnik torów zawodzi w dniu 1 (np. dwa klienty gry, dwóch agentów w jednym worktree, żaden krok toru nie zamknięty do 17:00) | dzień 1 uratowany |
| 1 | tor D2 | punkt decyzji z dnia 1, pierwsze ostrzeżenie o zużyciu albo `MAXLANES` < 4 | agenci, 0 maszyny |
| 2 | DR4-lite bez `grove` i DP-120 | recenzja DR4-lite nie zielona o 22:00 dnia 3 | 2–3 agent-h, P3 zostaje w nocy 3/4 |
| 3 | całe DR4-lite do 1.1 (`git revert -m 1` scalenia P3, bez resetu i force; okno W1 z DR4a zostaje jako zabezpieczenie) | P3 czerwona po 1 rundzie poprawek albo bramka DR4 o 12:00 dnia 4 nie zielona | 0,5–1 dnia |
| 4 | R-15 DH → „niesprawdzone” | noc 2 zajęta przez powtórkę | 1–1,5 h |
| 4a | odchudzony przegląd: bez `tatra` (Tatry i ich okna w `determinism` sprawdza i tak `determinism`), `fauna -Psites=habitats` zastąpione samym `sound` (S-1 dotyka tylko wczytywania żab), karta 31 min tylko przy zmianie świata „Polska” po DR1 | przegląd cz. 1 albo cz. 2 nie mieści się w swojej porze | 1,5–2 h |
| 5 | R-13 dla alpha.2 (dev.37 zostaje; awaryjnie punkt wieczoru gry) | R-13 trwa > 3 h | 1,5 h |
| 6 | U-5 (DP-169) i S-7 → znane problemy | HG1 przekracza 6 agent-h | 2–3 agent-h |
| 7 | S-1 (DP-185) albo S-3 → znany problem z opisem | B3 w HG2 po 1 rundzie albo HG2 nie gotowe na P3 | 3 agent-h, 0,5 h maszyny |
| 7a | rozszerzenie migawki R-12 → 1.0.x; reguła V1-d2 obowiązuje bez rozszerzenia testu | R-12 przekracza swoją rezerwę 1 h albo HG2 nie gotowe na P3 | 2–4 agent-h |
| 8 | serwer dedykowany i galeria → „niesprawdzone” i logo | brak czasu użytkownika | czas użytkownika |
| 8a | R-14 łączy się z wieczorem gry (użytkownik gra na pełnej paczce) | noc 2 zajęta przez powtórkę albo R-14 czerwone bez poprawki do dnia 4 | 1–2 h |

**Nigdy nie wycinamy:** zamknięcia (albo cofnięcia) DR1, przeglądu przed wydaniem z pełnym `test` i `determinism` w obu wersjach, `RegistrySnapshotTest` z dzisiejszym zakresem, wieczoru gry, CHANGELOG i opisu Modrinth, zgody CP-1.0-2.

---

## 5. Testy

### 5.1 Lekki reżim (V1-3 a)

| Kiedy | Co | Kto | Czas [S] |
|---|---|---|---|
| **Po kroku w torze** | kompilacja; z `python tools/dev/test_plan.py <baza kroku>` tylko JUnit (wybrane klasy: `stand`, `vanilla_world`, `RegistrySnapshotTest`, `MixinTargetsTest` i klasy kroku), `checkArt` i lint przy `tools/art`; przy nowych kluczach lub paletach lokalny `runDatagen` (§3); na koniec kroku `fastTest -PtestForks=2` przez `run-tests` (w wolnym slocie ciężkim, po strażniku gry). Gametesty z planu jako zamówienie w `runs.md` | tor | 15–35 min Gradle |
| **Krótkie zamówienie toru** | jeden gametest ≤ 10 min, gdy krok potrzebuje liczby z gry do iteracji (np. `vanilla_forests` dla DR4-lite, pierwsze już w dniu 2 po P1) | INT (kolejka, w dzień) | ≤ 10 min |
| **Partia INT (P1 … P3), co 1–2 kroki** | scalenie zapisanych commitów w stałej kolejności (HG → W1 → WY); `runDatagen` i `checkDatagen`; migawka przez `-PwriteRegistrySnapshot` tylko z dopisami; **jeden** pełny `run-tests test`; suma obszarów z `test_plan.py <main przed partią> --end` (`determinism` bez paczki i z C2ME przy zmianie świata, także z oknem W1 od P1, `vanilla_forests`, `caves`/`cave_biomes` W1 przy DR4-lite, `ui` przy HG1, `fauna -Psites=sound` i `-PdeterminismSpawnMobs` przy S-1 zamiast spisu fauny, V1-3); paczka `0.3.0-dev.N` | INT | 3–3,5 h + 0,5–1 rezerwy |
| **Przegląd cz. 1 (dzień 4, po bramce DR4)** | obszary niezależne od DR4: `tatra` 42; `fauna -Psites=habitats` 48 i `sound` 26; `habitats` 21; `ecotones` 6; `present_day` 6,5; `probes` 3,5; `ui` 1,7 [Ź R-tor §3, §4] | INT | 2,5–3 h |
| **Przegląd cz. 2 (noc 4/5, commit RC)** | pełny `test` 45; `determinism` bez paczki 35 i z C2ME 25, `SpawnMobs` 24; karta `slice -Psites=none` 31; `vanilla_forests` 2,5; `vegetation` 7; `caves` 8,5 i `cave_biomes` 3,5; `checkDatagen`, `checkArt`, `checkSound` 6; R-13 w buildzie RC 30; na końcu w ciszy: przebieg kontrolny W1 60, MSPT 11, `costTest` z bramką wobec DR0 32 [Ź R-tor §3, §4] | INT | ok. 5,3 h (3,1 h bez R-13 i pomiarów) |
| **Po wieczorze gry** | tylko obszary zmienione przez poprawki (`test_plan.py <rc.1> --end`) i jeden pełny `test`; R-13 jeszcze raz, jeśli poprawki dotknęły zapisu lub rejestru | INT | 1–3 h |

Recenzenci i kontrola git nie uruchamiają gier: biorą wyniki z `handoff/<krok>/results.md`, logów i `run-tests --reuse` (bez zmian wobec U-7). Zrzuty tylko przy zmianach renderu: w tygodniu 1.0 żaden krok ich nie wymaga. Pełny spis fauny (276 min) nie wchodzi: to jawne odstępstwo z V1-3 (S-1 i S-2 leżą w obszarze `fauna` według `test_plan.py`). Zamiast niego `fauna -Psites=sound`, `fauna -Psites=habitats` i `determinism -PdeterminismSpawnMobs`. Opcja: spis w nocy 5/6 na rc.1.

### 5.2 Co nie może zniknąć

1. **Determinizm:** `determinism` bez paczki i z C2ME w każdej partii, która zmienia świat, i w przeglądzie. Bloki, nigdy zrzuty. Złoty test terenu (`GoldenTerrainTest`) w każdym pełnym `test`. Okno W1 dostaje referencję na kodzie przed zmianą drzew W1 (DR4a w P1).
2. **Stare światy:** `RegistrySnapshotTest` z samymi dopisami (G-4); R-13 w buildzie RC albo punkt wieczoru gry (G-8); zasada „brak pola = dawne znaczenie” w `PolandSettings` bez zmian.
3. **Bramka kosztu:** bramka DR1 ABBA ≤ 1,02 (workflow DR1). Na commicie RC `costTest` z bramką wobec bazy DR0 (mediana 1,107 ms na chunk [Ź R-wyd §9]). Przy DR4-lite przebieg kontrolny W1 (raport, bez progu, `docs/05` §5.4).
4. **Strażnik gry użytkownika** (z wykluczeniami V1-d16) i `-PtimingsReportOnly`, gdy maszyna nie jest spokojna.
5. **Jeden pełny `run-tests test`** na koniec każdej partii i w przeglądzie.

### 5.3 Pomiar wydajności

W tygodniu 1.0 **nie ma pełnego A/B**. Ani DR1, ani DR4-lite, ani higiena nie dodaje nowej warstwy w lasach pomiaru: DR4-lite nie zmienia świata „Polska”, a DR1 ma bramkę [Ź R-wyd §9, R-zak §5.2]. Pomiary w tygodniu:
- bramka DR1 (0,5 h, workflow M3, noc 1 albo wcześniej);
- przebieg kontrolny W1 (1 h, noc 4/5, raport);
- `costTest` z bramką i MSPT fauny w przeglądzie (ok. 45 min, noc 4/5).

Norma lasu zostaje „na progu” według G.78 i trafia do znanych problemów (ZP-3). A/B nr 1 przechodzi do 1.1, po DR3 i po DR4 (reszcie DR4 albo całym DR4, jeśli wypadło z 1.0) według `docs/05` §5.4 („A/B nr 1, po DR4”). Pomiary tylko na spokojnej maszynie, bez drugiej pracy użytkownika. Jeśli druga praca trwa całą noc, pomiar idzie z `-PtimingsReportOnly` jako raport, a werdykt kosztu przesuwa się na noc 5/6.

---

## 6. Lista kontrolna wydania

Na podstawie R-wyd §11, uzupełniona o higienę z R-zak §2. Właściciel to tor odpowiedzialny za punkt.

| # | Punkt | Właściciel | Kiedy |
|---|---|---|---|
| R-1 | `fabric.mod.json`: opis, `fabric-api >=0.161.0`, Tree Harvester w `suggests`, `authors` według V1-5 (dziś `henke` wobec `SernikNaZimno` w `LICENSE`) | WY | dzień 1–2 |
| R-2 | `gradle.properties` `mod_version=1.0.0` | INT | P2 |
| R-3 | `release.yml`: opcjonalne zależności FallingTree i Tree Harvester, kanał *release*; opcjonalnie wejście `dry_run` (V1-d17) | WY | dzień 1–2 |
| R-4 | `CHANGELOG.md` `## [1.0.0]` ze znanymi problemami i zdaniem o starych światach | WY (treść), INT (scalenie) | szkic dzień 3, koniec dzień 6 |
| R-5 | opis Modrinth, krótki opis, kategorie, sekcja „Settings, game rules and commands”; zwierzęta jako „4 nowe zwierzęta i żaba trawna (wanilia) ze spawnerem moda” | WY | dzień 1–2 |
| R-6 | lista 8–10 miejsc do galerii (`find`, pora roku); zrzuty | WY; użytkownik | dzień 2–5 |
| R-7 | `README.md`: stan i sekcja dla gracza | WY | dzień 1–2 |
| R-8 | znane problemy ZP-1 … ZP-11 (i wynik R-15 … R-17) | WY | dzień 4, 6 |
| R-9 | `docs/02` „Testy zgodności” | WY (z wyników INT) | dzień 6 |
| R-10 | test parzystości kluczy `en_us`/`pl_pl`. Dziś `en_us` ma 878 kluczy, `pl_pl` 879; **dozwolony wyjątek (jedyny):** `modmenu.descriptionTranslation.polishforests` tylko w `pl_pl` | HG (HG2) | P2 |
| R-11 | zamrożenie napisów i kontrola tłumaczeń nowych kluczy | INT (skrypt z R-wyd §4) | dzień 4, 23:00 |
| R-12 | PW-11 na stałe (V1-d2) i migawka biomów, presetów, reguł gry, załącznika `column_climate` (źródła: §2.1 HG2); tier high, 1 h rezerwy | HG (test), INT (migawka) | P2 |
| R-13 | stare światy (dev.37, alpha.2): zapisy w dniu 2, otwarcie w buildzie RC | INT; awaryjnie użytkownik | dzień 2 (przygotowanie), noc 4/5 (RC), dzień 6 (rc.2, jeśli trzeba) |
| R-14 | cała paczka (`-Poptimization` + SS + FallingTree), trzy typy świata, log bez wyjątków | INT | noc 2 |
| R-15 | Distant Horizons (V1-d7) | INT | noc 2 |
| R-16 | Iris: wpis „niesprawdzone” | WY | dzień 4 |
| R-17 | serwer dedykowany (V1-d8) | użytkownik; INT czyta log | wieczór 5 |
| R-18 | przegląd przed wydaniem (§5.1, cz. 1 i 2) | INT | dzień 4, noc 4/5 |
| R-19 | kontrola kosztu wobec DR0 | INT | noc 4/5 |
| R-20 | paczka `1.0.0-rc.N` i lista „Do sprawdzenia w grze” | INT | dzień 5 (rc.1), 6 (rc.2) |
| R-21 | wieczór gry i poprawki | użytkownik; HG, W1 | wieczór 5, dzień 6 |
| R-22 | Modrinth: projekt, token, sekret, zmienna, moderacja | użytkownik | dzień 1–2 |
| R-23 | gałąź `release/1.0.0`, przepływ `Release`, scalenie do `main` | INT (gałąź, scalenie); użytkownik (uruchomienie) | dzień 6–7 |
| R-24 | repozytorium publiczne, zielony przepływ `Tests` na commicie wydania | użytkownik; INT sprawdza | dzień 6 |
| R-25 … R-27 | licencje, tłumaczenia, zgodność Sodium, Lithium, C2ME, SS, ModMenu, FallingTree, Tree Harvester | gotowe; INT potwierdza w przeglądzie | noc 4/5 |
| R-28 | progi wydajności | INT (§5.3) | noc 4/5 |
| R-29 | wersje modów paczki zamrożone na tydzień | INT | cały tydzień |
| U-1 … U-5, S-9 | higiena gracza, jar | HG (HG1) | P1 |
| S-7 | lista dozwolonych ostrzeżeń w logu: HG1 buduje ją z logu `ui` z ostatniego `handoff/<krok>` (tor nie uruchamia gier), INT potwierdza na logu `ui` z P1 | HG (HG1), INT | P1 |
| S-1 … S-3 | DP-185, DP-186, DP-175 | HG (HG2) | P2 |
| M-7 | paczka `.mrpack` 1.0.0 (lokalna, nie publikowana) | INT | dzień 6 |

---

## 7. Ryzyka i plan B

| # | Ryzyko | Skutek | Plan B |
|---|---|---|---|
| RV-1 | **Brak limitu zużycia** (agenci zwracają `null`) | tory stają, krok może zostać przerwany w połowie | punkt decyzji na koniec dnia 1 (§8 pkt 8) i automatyczne zejście `MAXLANES`. Kolejność cięcia: D2 → W1 (DR4-lite do 1.1, wariant minimum) → WY do 1 agenta → HG po kolei w INT. Wariant minimum działa przy 2–3 agentach [Ź R-zak §5.1]. Po wyniku `null` agent wznawia krok od ostatniego commitu kroku; niezatwierdzone zmiany w worktree toru zostają nietknięte (bez stash i resetu) do decyzji integratora. Przy całkowitym braku limitu workflow czeka i wznawia od ostatniego zamkniętego kroku (`handoff/<krok>`) |
| RV-2 | **Poważna usterka w dniu 5–6** (wieczór gry albo przegląd) | wydanie zagrożone | (1) poprawka w torze właściciela, partia tylko obszarów zmienionych i `rc.2`; (2) jeśli to DR4-lite, `git revert -m 1` scaleń DR4-lite i przegląd tylko obszarów W1 (1–2 h); (3) jeśli to DR1, cofnięcie DR1 (`git revert` commitów DR1, baza DR0 `d9bb7c2`) i przegląd w nocy 6/7; (4) jeśli usterka jest w kodzie sprzed tygodnia i nie ma poprawki w 1 dzień: znany problem albo przesunięcie wydania o 1–2 dni, o czym decyduje użytkownik przy CP-1.0-2 |
| RV-3 | **Konflikt scalania** | ręczne scalanie, błędy | właściciel pliku (§3), pliki tylko INT, `src/main/generated` tylko regenerowane, propozycje torów zamiast edycji docs, scalanie zapisanych commitów kroków; konflikt w kodzie rozwiązuje integrator. Gdy dotyka logiki, wraca do toru jako poprawka (`git merge main` w torze). Nigdy rebase ani force-push |
| RV-4 | **Brak miejsca na dysku** | przebiegi padają | plan potrzebuje 1,5–3 GB + przebiegi (do 3,5 GB na `main`) przy ok. 33 GB wolnego (2026-12-02) [Ź R-tor §1; df]. INT-0 sprawdza ≥ 15 GB zapasu przed każdą partią. Przy < 15 GB: stop partii i pytanie użytkownika o zgodę na zwolnienie starych wyników w `build` (2–3 GB) albo usunięcie worktree. Nic nie usuwamy bez zgody |
| RV-5 | DR1 trafia na B3 po 2 rundach | brak zamkniętego commitu do wydania | 1.0 z DR0: `git revert` commitów DR1 na `main` (bez resetu), DR1 do 1.1. Koszt: przegląd bez zmian, −0,5 dnia pracy |
| RV-6 | Moderacja Modrinth trwa dłużej niż tydzień | wersja niewidoczna na Modrinth | R-22 w dniach 1–2. Wydanie na GitHub Releases liczy się jako 1.0 (G-11) |
| RV-7 | Przepływ `Release` nigdy nie był uruchomiony [Ź R-wyd §0 pkt 2] i nie ma trybu próbnego | błąd przy pierwszym uruchomieniu w dniu 7, czyli w jedynym zapasie | **w dniu 3** (i ponownie w dniu 6) lokalnie dokładnie to, co CI: `./gradlew fastTest build -x test -PtestForks=2 -Pmod_version=1.0.0` oraz awk z kroku „Changelog of this version” na sekcji `## [1.0.0]` (wynik niepusty); sprawdzenie, że przepływ `Tests` jest zielony. Opcjonalnie próba z `dry_run` przez użytkownika (V1-d17). Przy błędzie w CI poprawka `release.yml` i ponowne uruchomienie przez użytkownika |
| RV-8 | Użytkownik gra dłużej albo w dzień (druga praca, Unreal, emulator) | mniej godzin maszyny, brak ciszy do pomiarów | wieczory mają w planie 0 h, a noce 1,5–2,5 h luzu (§4.3). Pomiary w nocy, w dzień `-PtimingsReportOnly`; gdy noc 4/5 nie jest cicha, werdykt kosztu przechodzi na noc 5/6 |
| RV-9 | RAM: gametest, JUnit i agenci naraz, fałszywe zawieszenia (DP-212) | przebieg zwalnia albo pada (`-PgametestStall=120`) | sloty `machine`, `heavy`, `quiet` (§8); obok gry tylko `-PtestForks=1`. Sesje agentów to ok. 0,7 GB każda [Ź R-tor §2], przy 8 agentach 3–5 GB [S], a tło 12–13 GB, klient 9 GB i lekki Gradle 5 GB dają już 26–27 GB z 32. Dlatego: gdy działa gametest, `MAXAGENTS = 6` (recenzenci czekają), a slot `machine` startuje tylko przy ≥ 4 GB wolnego RAM. Powtórka przebiegu z zawieszeniem raz, potem wpis w raporcie |
| RV-10 | DR4-lite (tier high: mixin dekoracji, brak złotego testu W1) [Ź `docs/05` R-M3-6] | zmiana W1 bez dowodu, B3 | okno W1 z referencją przed zmianą (DR4a w P1), stop-lista pkt 2 i 3, bramka o 12:00 dnia 4 |
| RV-11 | **Workflow M3 nie zatrzymuje się po DR1** albo DR1 trwa dłużej (DR0: ok. 45 h zegarowych od akceptacji do zamknięcia przy planie 2–3 dni [Ź git: 2026-11-30 21:50 → 2026-12-02 19:25]) | DR2 ląduje w `main` wbrew V1-6, dwa klienty gry albo INT czeka bez końca | główna sesja zatrzymuje workflow M3 zaraz po kontroli git DR1 (dzień 0, wpis w `docs/00` I); INT startuje kolejkę dopiero przy warunku startu z §3. Tory bez maszyny (HG, W1, WY) startują od razu. DR1 niezamknięty w dniu 2 o 08:00 → stop-lista pkt 0 (wariant a). DR1 niezamknięty w dniu 3 o 08:00 → pytanie do użytkownika: czekać dalej czy cofnąć DR1 (RV-5) |
| RV-12 | Rozrost zakresu po wieczorze gry | wydanie odsuwa się | po zamrożeniu (dzień 4) nowe prośby idą do 1.0.x albo 1.1. Wyjątek: usterki blokujące |
| RV-13 | **Nowy silnik torów** (`make_v1.py`: równoległe tory, `onMachine`, sloty, semafor) nigdy nie działał; dotychczasowe workflow szły kolejno w `main` | dwa klienty gry przez złe sloty, kolizja agentów w worktree, stracony dzień 1 | suchy przebieg w dniu 0 (agenci-zaślepki, sloty na `echo`, zero Gradle); stop-lista pkt 0b: powrót do `step()` z `make_p16` kolejno w `main` i wariant (a) |
| RV-14 | Strażnik gry bierze przebieg toru za grę użytkownika | tor czeka bez końca albo INT zabija własny przebieg | wykluczenia `pl-v1-` i `release-a2` (V1-d16), sprawdzone raz w trakcie `fastTest` toru w dniu 1 |

---

## 8. Wykonanie przez workflow

**Generator.** Nowy skrypt `.dev-handoff/slice2/make_v1.py` na prefiksie `make_p15.py` (`RULES`, `RUNGUARD`, `baseFor`, `commitsFor`) i z `step()` z `make_p16*.py`. Obiekt toru ma już `root` i `branch` [Ź R-tor §6]. Makery i narzędzia tygodnia leżą w `.dev-handoff/` (wykluczone przez `.git/info/exclude`), więc nie wymagają commitu i nie wchodzą w drogę kontroli git DR1. Zmiany [S z Ź R-tor §6]:

0. **Dzień 0: silnik i suchy przebieg** (główna sesja albo agent Opus, high; 3–6 agent-h [S], wliczone w V1-1):
   - zatrzymanie workflow M3 po kontroli git DR1 (V1-6; jeśli DR1 jeszcze trwa, wznowienie DR1 makerem kończącym się na DR1) i wpis w `docs/00` I;
   - `make_v1.py` z punktami 1–9 niżej;
   - suchy przebieg: agenci-zaślepki, sloty z `echo` zamiast Gradle, zero gier; sprawdza, że `onMachine` puszcza naraz jeden przebieg, że w jednym worktree pisze jeden agent i że `integrate()` scala zapisany commit kroku;
   - plan B: stop-lista pkt 0b.
1. **Krok INT-0 (dzień 0, tier low, Sonnet):**
   - narzędzie slotów `.dev-handoff/slice2/v1/slot.sh` (blokady `mkdir` w `%TEMP%/polishforests-slots/{machine,heavy1,heavy2,quiet}`), wołane bezwzględną ścieżką ze wszystkich worktree; śledzone `tools/dev/run-tests` bez zmian w tygodniu;
   - branie slotu idzie do promptu uruchamiacza (`RUNGUARD`) i do promptów torów jako owijka wywołań `run-tests`, `runDatagen` i Gradle (`slot.sh run heavy -- tools/dev/run-tests …`), **nie** do `run_gt.sh`: ten skrypt pisze uruchamiacz osobno dla każdego kroku w `handoff/<krok>/`;
   - gametest bierze `machine` (przy ≥ 4 GB wolnego RAM, RV-9); `run-tests` z 3 forkami bierze `heavy*`, a przy zajętym `machine` przechodzi na `-PtestForks=1`; `machine` liczy się też jako zajęty, gdy `kill-stale-gametest --list` coś pokazuje (dopóki workflow DR1 działa bez slotów);
   - pomiar bierze `quiet` i wtedy tory nie uruchamiają Gradle;
   - strażnik gry: wykluczenia `pl-v1-` i `release-a2` (V1-d16), sprawdzenie raz w trakcie `fastTest` toru w dniu 1;
   - licznik paczek: ostatni `0.3.0-dev.N` z `build/distributions` albo z dziennika workflow M3 po DR1, maker v1 startuje od N+1 (V1-d10);
   - pomiar wolnego miejsca (≥ 15 GB, RV-4).
2. **Worktree:** agent przygotowania (Sonnet, low), za zgodą z V1-7, w dniu 0:
   - `git worktree add "C:/Users/henke/Desktop/code/pl-v1-<tor>" -b v1/<tor> main`, sparse-checkout bez `docs/wycinek` i `docs/m2`;
   - pierwsze kompilacje (`compileJava compileTestJava`) po kolei, 5–10 min każda [Ź R-tor §1], jako lekki przebieg (obok gametestu DR1 dozwolony), nigdy dwie naraz; pierwszy `fastTest` toru dopiero przy jego pierwszym kroku;
   - sprawdzenie ≥ 15 GB wolnego.
3. **Tory równolegle:**
   - `const LANES = [{id:'HG', root, branch:'v1/hg', steps:[HG1, HG2]}, {id:'W1', …, steps:[DR4a, DR4L]}, {id:'WY', …}, {id:'D2', …}]`;
   - `await parallel(LANES.slice(0, MAXLANES).map(l => () => laneLoop(l)))`, z `MAXLANES = 3` w trybie V1-2 (b);
   - eskalacja (B3) zatrzymuje tylko swój tor (`halted(l)`).
4. **Krok w torze:**
   - etapy 1 i 2 łączą się w jednego agenta, gdy krok nie potrzebuje liczb z gry (HG1, HG2, WY, DR4a);
   - DR4-lite zostaje dwuetapowy, a liczby do etapu 2 dają krótkie zamówienia w kolejce (w dzień, od dnia 2);
   - agent `przebiegi` w torze uruchamia tylko JUnit, `checkArt` i lokalny `runDatagen` (sloty, strażnik);
   - recenzja: tier low 1 recenzent i 1 runda, tier high 2 recenzentów i do 2 rund, ponowna recenzja na Sonnecie;
   - recenzja kroku N może iść równolegle z etapem 1 kroku N+1 tego samego toru (recenzent czyta `git diff base..<commit kroku N>` i nic nie pisze); poprawki po recenzji robi agent kroku N+1 po commicie swojego etapu albo krótko żyjący worktree, nigdy drugi piszący agent w tym samym drzewie;
   - krok kończy się commitem zapisanym w propozycji (`commit: <sha>`), i to ten commit scala partia.
5. **Kolejka maszyny:**
   - mutex w JS: `let machine = Promise.resolve(); const onMachine = f => (machine = machine.then(f, f))` i do tego sloty plikowe (agent sam uruchamia Bash);
   - przez `onMachine` idą tylko: zamówienia krótkie torów (priorytet 1, w dzień), partie INT (2), testy wydania R-13 … R-15 (3), nocne pomiary i przegląd cz. 2 (4, okno 23–7);
   - start kolejki dopiero przy warunku startu INT (§3);
   - uruchamiacz to zawsze Sonnet, medium, ze strażnikiem gry;
   - przerwany przebieg wraca na początek kolejki po zniknięciu gry.
6. **`integrate(batch)`** (Opus, high, w `main`, przez `onMachine`):
   - `git merge --no-ff <zapisany commit kroku>` w stałej kolejności (HG → W1 → WY);
   - `runDatagen`, `checkDatagen`, migawka (tylko dopisy, liczba w opisie commita);
   - przeniesienie propozycji torów do `docs/06` („Stan po partii Pn”), `docs/05` (DR4-lite), `docs/04` (DP), `docs/00` I (drobne wybory V1-d), BRIEF (1–2 linie);
   - suma `test_plan.py <main przed partią> --end`, jedna runda poprawek na `main` (w rezerwie 0,5–1 h partii) albo zwrot do toru (`git revert -m 1` scalenia, gdy już wypchnięte);
   - `pack()` i kontrola git (Sonnet, low).
7. **`pack()` tylko po partii:** paczki `0.3.0-dev.N` od licznika z INT-0 (V1-d10), RC jako `1.0.0-rc.N`, wynik w `build/distributions/`, z listą „Do sprawdzenia w grze” z partii (miejsca przez `/polishforests find …`, `list`, `here`, nigdy stałe współrzędne).
8. **Agenci naraz i zużycie:** semafor `MAXAGENTS = 8` (V1-2 b; 10 przy V1-2 a), 6 w czasie gametestu (RV-9), priorytet INT > W1 > HG > WY > D2.
   - **Punkt decyzji na koniec dnia 1 (20:00):** główna sesja odczytuje zużycie z dnia 1 (`get_usage` albo raport sesji) i mnoży przez 7 wobec okna planu. Prognoza powyżej limitu → od razu wariant (a) i V1-2 (c). Zużycie nieznane → jedno krótkie pytanie do użytkownika; bez odpowiedzi do 08:00 dnia 2 → wariant (a). D2 rusza tylko przy wyraźnym zapasie.
   - **Zejście w dół:** dwa wyniki `null` z rzędu dają przerwę 30 min, `MAXLANES − 1` i cięcie według RV-1. Przerwany agent: krok wznawia się od ostatniego commitu kroku, niezatwierdzone zmiany zostają w worktree bez stash i resetu do decyzji integratora. Kroki zatrzymanego toru przechodzą do kolejki pozostałych (kolejność w `LANES[].steps`).
9. **Punkty zatrzymania** (workflow kończy turę i czeka na odpowiedź użytkownika, bez odpytywania):
   - **CP-1.0-0**: akceptacja tego planu i odpowiedzi V1-1 … V1-7 (przed generowaniem skryptu);
   - **bramka DR4** (12:00 dnia 4): decyzja automatyczna według §4.4, tylko zapis w raporcie;
   - **CP-1.0-1**: po zbudowaniu `rc.1` workflow zatrzymuje się i czeka na listę z wieczoru gry;
   - **CP-1.0-2**: po `rc.2` (albo rc.1 bez poprawek) i odcięciu `release/1.0.0` workflow zatrzymuje się. Publikację uruchamia tylko użytkownik, a agent niczego nie publikuje;
   - poza tym zatrzymuje się na: B3 w DR1, DR1 niezamkniętym w dniu 3 o 08:00 (RV-11), nieznanym zużyciu w punkcie decyzji z dnia 1, braku miejsca na dysku (RV-4) i każdej sprawie wymagającej zgody (worktree, usuwanie, EULA: tę zawsze robi użytkownik).
10. **Czego workflow nie robi:** nie akceptuje EULA, nie zakłada kont i nie wpisuje tokenów, nie publikuje, nie usuwa worktree ani wyników bez zgody, nie robi force-push ani amend opublikowanych commitów, nie zmienia soli, kolejności enumów ani `landscape/m1`, nie ocenia wyglądu ze zrzutów (G.36).

---

## 9. Pochodzenie elementów planu

| Element | Źródło |
|---|---|
| warianty zakresu (minimum, pośredni, rozszerzony), koszty i szansa wariantu (c) | R-zak §5.1, §5.2; dodatki planu [S] w V1-1 |
| DR4-lite (okno W1 i drzewa na równinach, lasy W1 później) | `docs/05` §7 pkt 6, DR4 |
| lista higieny U-1 … U-7, S-1 … S-9, M-1 … M-7 | R-zak §2 |
| macierz plików DR1–DR4 i równoległość DR4 | R-zak §3.3; `docs/05` DR4 „Pliki” |
| polityka starych światów (V1-d1), plan 1.1–1.3 | R-zak §4.1, §5.3; `docs/05` M3-9 |
| lista kontrolna R-1 … R-29, znane problemy ZP-1 … ZP-11 | R-wyd §6, §11 |
| schemat wersji `1.0.0` z `rc.N` i gałęzią `release/1.0.0` | R-wyd §2 |
| ryzyko moderacji i nieużywanego przepływu `Release`, lokalna kontrola jak w CI | R-wyd §0 pkt 2; `.github/workflows/release.yml` |
| PW-11 na stałe i migawka biomów (V1-d2, R-12), źródła migawki | R-wyd §8; `RegistrySnapshot.java`, `ColumnClimates`, pliki `worldgen` |
| zgodność (DH, Iris, serwer, cała paczka) | R-wyd §7 |
| progi i rezygnacja z pełnego A/B w tygodniu | R-wyd §9; `docs/05` §5.2–§5.4 |
| koszt worktree i dysk (V1-7, RV-4) | R-tor §1; `df` 2026-12-02 |
| budżet RAM, sloty i przebiegi, które muszą iść same | R-tor §2 |
| czasy testów i przegląd przed wydaniem 6–6,5 h, partia 3–3,5 h | R-tor §3, §4 |
| lekki reżim testów (V1-3) i przepustowość 65–75 h (R-tor) albo 40–55 h (R-zak) | R-tor §4; R-zak §5.2 |
| obszar `fauna` dla `entity/` i `sound/` | `tools/dev/test_plan.py` |
| łańcuch workflow M3 po DR1 (DR2, DR3, DR4, DR-R, AB1, push `main`) | `.dev-handoff/slice2/make_p16.py`, `_p16b_tmp.js` |
| własność plików, pliki tylko INT, regeneracja datagenu | R-tor §5 |
| przeróbka makerów (`laneLoop`, `onMachine`, `integrate`, `pack` po partii, tryby agentów) | R-tor §6 |
| kryteria KD, kroki DR4 i DR2, plan skrócenia | `docs/05` §3, §7 |
| podział na tory (INT, HG, W1, WY, D2), harmonogram, kolejka doby, stop-lista, definicja „1.0 gotowe” | synteza tego planu [S] |

### 9.1 Uwagi sprawdzających (wersja 2)

Wszystkie uwagi sprawdzono w kodzie, raportach i `docs/05`. Przyjęte (z miejscem poprawki): łańcuch M3 po DR1 (V1-6, §4.1 dzień 0, RV-11, §8 pkt 0); strażnik gry a worktree (V1-d16, §3, RV-14); R-13 w buildzie RC (V1-d15, G-8, §6); spis fauny jako jawne odstępstwo (V1-3, §5.1); własność `VanillaForestsClientGameTest` i `ModVegetation` (§3); ścieżki klas i `run_gt.sh` (§3, §8 pkt 1); liczby ze źródeł i rozbieżność przepustowości (V1-1, §4.3); A/B nr 1 po DR4 (§5.3); 33 GB (V1-7, RV-4); komenda z `release.yml` (RV-7); 4 zwierzęta i żaba (G-10, §2.1, R-5); wyjątek parzystości (R-10); lokalny `runDatagen` (§3); S-7 z logu INT (§6); źródła R-12 (§2.1); pseudonim (V1-5); licznik paczek (V1-d10); doba 4 i bramka DR4 (§4.1, §4.3); dzień 0 i suchy przebieg (§8 pkt 0, RV-13); DR4-lite według `docs/05` §7 pkt 6 (V1-1, §2.1); G-3 bez wyjątków (G-3); wieczory 0 h (§4.3); partie 3–3,5 h (§4.3, §5.1); jedna reguła DR1 (§3, RV-11, stop-lista pkt 0); commit kroku i jeden piszący agent (§3, §8 pkt 4); nowe pozycje stop-listy (§4.4); punkt decyzji o zużyciu i `null` (§8 pkt 8, RV-1); RAM agentów (RV-9); P2 najpóźniej 13:00 (§4.1); ciężki slot w dniach 0–1 (§4.3); kontrola wydania w dniu 3 (RV-7).

Przyjęte ze zmianą albo odrzucone w części:
- **INT-0 na gałęzi `v1/int` w osobnym worktree:** zamiast tego narzędzie slotów leży w `.dev-handoff/` (nieśledzone), a `tools/dev/run-tests` się nie zmienia. Kontrola git DR1 nie widzi więc żadnych plików INT-0, a dodatkowy worktree nie jest potrzebny.
- **„40–50 h maszyny w (b)”:** liczba zakładała pełne DR4 z P4. Przy DR4-lite P4 znika i rachunek od dołu daje 29–42 h + 0–8 h rezerwy [S, §4.3]. Długość partii 3–3,5 h przyjęta.
- **„Zegar 7 dni startuje w dniu zamknięcia DR1”:** odrzucone, bo celem użytkownika jest 7 dni od akceptacji. Zamiast tego DR1 jest liczony jawnie w dniach 0–2 (§4.3) z twardą datą w stop-liście (pkt 0).
- **„Zużycie nieznane → od razu wariant (a)”:** limity są z założenia nieznane, więc ta reguła zawsze zabijałaby (b). Przy braku danych najpierw jedno pytanie do użytkownika, a wariant (a) dopiero bez odpowiedzi do 08:00 dnia 2.
- **Próbne uruchomienie `Release` w dniach 2–3:** przepływ nie ma trybu próbnego ani szkicu (wejścia `version` i `channel`), więc każde uruchomienie publikuje. Zostaje lokalna kontrola jak w CI w dniu 3 i opcjonalne wejście `dry_run` (V1-d17).
- **Przegląd bez `tatra` i bez `fauna -Psites=habitats`:** dodane jako pozycja 4a stop-listy, nie jako stan domyślny. Pełny przegląd zostaje, dopóki mieści się w swojej porze.
- **Bramka DR4 „na noc 3/4”:** P3 idzie w nocy 3/4, a decyzja zapada w dzień 4 o 12:00, po jednej możliwej rundzie poprawek. Przegląd dzieli się na cz. 1 (dzień 4) i cz. 2 (noc 4/5), a nie na noce 3/4 i 4/5, bo noc 3/4 zajmuje P3.

---

## Stan po partii P1 (2026-12-03/04; etap 1 INT: scalenie i przygotowanie przebiegów, etap 2: ocena, runda poprawek, zamknięcie)

**Baza partii:** `3144ab4` (`main` z DR1; paczka DR1 `.dev-handoff/sprawdz/DR1.md`, `0.3.0-dev.38`). Partia ruszyła wieczorem dnia 1 (21:13), przed planowanym dniem 2, bo DR1 był zamknięty, a kolejka maszyny pusta.

**Scalone** (`git merge --no-ff`, kolejność HG → W1, oba bez konfliktów):

| Krok | Tor | Commit | Propozycja | Co wnosi |
|---|---|---|---|---|
| HG1 | HG | `d2f8c1a` | `docs/research/v1/tory/hg/HG1.md` | U-1 przycisk „Alien & Invasive Species” ukryty (pole kodeka `alien_species` zachowuje wartość starego świata); U-2 podpowiedź suwaka „Managed Forests” o lasach wszystkich siedlisk; U-3 `/polishforests fauna` tylko dla mistrza gry (`CommandPermissionsTest`); U-4 DP-196; U-5 DP-169 jako znany problem (V1-d5); S-7 `tools/dev/log-allowlist.txt` i `release_check.py log`, ostrzeżenie `flower_amount` usunięte w `ModBlockModels`; S-9 jar bez gametestów, `release_check.py jar` |
| DR4a | W1 | `4cc7355` | `docs/research/v1/tory/w1/DR4a.md` | okno W1 w `determinism` (5 światów „Default + Polish Forests”, 4 okna, `W1Windows`, linie `w1window`), strefy W1, `-PdeterminismStepW1`, `-Pscales=w1`, `W1WindowsTest`; DP-208 zamknięty |

Oba kroki mają w propozycji wyniki lekkiego reżimu (kompilacja, klasy kroku, `fastTest -PtestForks=2` przez `run-tests`) i ostatni commit kroku; pola „stan: zamknięty” propozycje nie mają (format sprzed reguły), więc za zamknięcie uznano zapisany commit kroku z kompletem wyników.

**W scaleniu (INT):**
- `runDatagen` (slot heavy, strażnik gry pusty): 17 plików `blockstates` kwiatów sezonowych bez członu `flower_amount 1|2|3|4` w modelu 1 i 2 + 1 linie `en_us`/`pl_pl` (U-2, U-4), dokładnie jak w propozycji HG1; `checkDatagen`: 4638 plików bez zmian po ponownym `runDatagen`.
- Migawka rejestru bez zmian (partia nie dodaje bloków ani przedmiotów; `RegistrySnapshotTest` 6/6).
- `build.gradle`: flaga `-PdeterminismStepW1` z propozycji DR4a.
- Dokumenty: `docs/05` „Stan po DR4a” i „Projekt DR4-lite (szkic)”; `docs/04` DP-196 i DP-208 zamknięte, DP-169 jako znany problem 1.0; `docs/00` I.3 (HG1-a … HG1-e, V1-d5) i I.4 (DR4a-a … DR4a-f); BRIEF; `docs/mapa-testow.md` pkt 3 (okna W1); `tools/dev/test_plan.py` (`W1Windows` i `W1WindowsTest` w obszarze `vanilla_world`, tam też `determinism -Pscales=w1`).
- Nie przeniesione: tekst znanego problemu DP-169 do `CHANGELOG.md` `[1.0.0]` — sekcję `[1.0.0]` z „Known issues” pisze tor WY (`v1/wy`), więc tekst z propozycji HG1 idzie do WY przy scaleniu WY w P2, żeby nie robić konfliktu w `CHANGELOG.md`. Pozycja „release” w `test_plan.py` (propozycja HG1, opcjonalna) nie weszła: `release_check.py jar` należy do listy wydania (G-7, RV-7), nie do mapy testów.
- Lekki przebieg INT po scaleniu (slot light): kompilacja `main`, `client`, `gametest`, `test`; `CommandPermissionsTest` 1/1, `W1WindowsTest` 8/8, `RegistrySnapshotTest` 6/6, `PolandSettingsTest` 7/7, `DeterminismWindowsTest` 3 (1 pominięty), `MixinTargetsTest` 2/2.
- `PerformanceThresholdsTest` w torach: 3 błędy `NoSuchFileException: docs/wycinek/f7/ab_f7.md` przez sparse checkout worktree torów (obie propozycje). Znany skutek (zasady 1.0); w głównym katalogu sprawdza go pełny `test` partii. Bez zmiany sparse checkout w tygodniu.

**Przebiegi partii** (kolejka INT, polecenia w `handoff/v1/INT/P1/runs.md` scratchpadu workflow; strażnik gry przed każdym i co 60 s):

| # | Przebieg | Slot | Oczekiwane | Wynik |
|---|---|---|---|---|
| 1 | `ui` + `release_check.py log` (S-7) | machine | EXIT 0; ekran opcji z 6 wierszami; 0 niedozwolonych wpisów logu (bez `flower_amount`) | try 1 EXIT 1 (`/polishforests find biome willow_scrub`: „Gave up searching … after 60 s”, niestabilność czasowa wyszukiwania, DP-218); powtórka EXIT 0 (2 min 34 s). `release_check.py log`: 1 niedozwolony wpis — własne ostrzeżenie gametestu `[ui] /polishforests find anthill: found, but at the plan's position` (FA8: kopiec w niewczytanym chunku), dopisane w etapie 2 do `log-allowlist.txt` (sekcja `dev`, P1-d); po dopisaniu 0 niedozwolonych; `flower_amount`: 0 |
| 2 | `determinism` bez paczki wobec referencji „Polska” DR1 (`handoff/DR1/determinism_step/plain.txt`) | machine | EXIT 0; 68 obszarów „Polska” 0 różnic; 4 okna W1 znalezione, 0 różnic terenu i dekoracji stałej kolejności; ostrzeżenia „no entry w1window” (referencja sprzed DR4a); kopia = **referencja okna W1** `handoff/v1/INT/P1/determinism_w1/` | EXIT 1 po ok. 35 min — **usterka DR4a**: 68 obszarów „Polska” w stałej kolejności 0 różnic, ale okno W1 `forest_edge` wypadło w (−64, −64), obok punktu odrodzenia, i jego chunki były już udekorowane przy wczytaniu świata („Chunk -4, -4 was decorated before the terrain hash”); przebieg przerwany przed oknami W1 i przed porównaniem z referencją, `determinism_w1/plain.txt` nieważny (przeniesiony do `determinism_w1/invalid_try1/`). Poprawka i powtórki: pkt 2a–2d |
| 2a | `determinism -Pscales=w1` bez paczki (po poprawce odstępu od punktu odrodzenia) | machine | — | EXIT 1 po 3 min: okna znalezione poza punktem odrodzenia (`forest_edge` (960, −64), `plains` (2720, 32), `meadow` (−96, 3008), `grove` (−1792, 1792)), stała kolejność 0 różnic terenu i dekoracji we wszystkich 4 oknach, swobodna 0,000% bloków; ale odwrócona kolejność `plains` 5,576% bloków (limit 5%; pnie dżungli z pnączami na brzegu równiny, śnieg i świerki w `grove` 4,552%) — porządek cech wanilii, nie moda (P1-b) |
| 2b | jak 2a po zmianie: odwrócona kolejność w oknach W1 tylko raport | machine | EXIT 0 | **EXIT 0** (3 min): teren 0 różnic we wszystkich porównaniach; dekoracja stałej kolejności 0; swobodna `forest_edge` 0,000%, `plains` 0,005%, `meadow` 0,000%, `grove` 0,003% bloków (limit 0,5%, ryzyko z DR4a nie wystąpiło); odwrócona (raport) 0,441 / 5,576 / 0,887 / 4,552%. Kopia = **referencja okna W1** `handoff/v1/INT/P1/determinism_w1/plain.txt` (tylko wpisy W1, przebieg `-Pscales=w1`) |
| 3 | `determinism -Poptimization` wobec referencji z pkt 2 | machine | EXIT 0; raport zestawów modów także dla `w1 default <i>` (teren W1 ≤ 16 bloków J1-q albo wpis `KNOWN_TERRAIN`, DR4a-e); `w1window … as in the reference` | EXIT 1 po ok. 22 min, ta sama usterka (chunk −4, −4); bez raportu W1. Powtórki: pkt 2c, 2d |
| 2c | `determinism -Pscales=w1 -Poptimization` wobec 2b | machine | — | EXIT 1 (4 min): narożniki „as in the reference”, teren `plains` z C2ME 10 883 bloków w 684 kolumnach (jaskinie i warstwy wodonośne wanilii, Y −36 … 28; okno powierzchni 19 kolumn, limit 32) — przypadek DR4a-e; pozostałe okna 4 bloki / identyczne |
| 2d | jak 2c po wpisie `KNOWN_TERRAIN` „w1 plains” (P1-c) | machine | EXIT 0 | **EXIT 0** (2 min): teren 2 z 4 okien różny, poza znanymi najwyżej 4 bloki (limit 16), `w1 plains` 10 883 (limit 13 059, ta sama liczba co w 2c); dekoracja najwyżej 19 kolumn w oknie powierzchni (limit 32); swobodna kolejność 0,088 / 3,697 / 0,321 / 1,486% (limit z paczką 8%) |
| 2e | `determinism -Pscales=realistic,gameplay` bez paczki wobec referencji DR1 (porównanie z referencją, którego pkt 2 nie doszedł) | machine | EXIT 0, 68 obszarów jak w DR1 | **EXIT 0** (35 min): wobec DR1 teren 68 z 68 obszarów identyczny, dekoracja 68 z 68 obszarów 0 różnych kolumn; w przebiegu stała kolejność 0 różnic (P1 nie zmienia świata „Polska”). Kopia `handoff/v1/INT/P1/determinism_poland/plain.txt` |
| 4 | `vanilla_forests` (pierwsze krótkie dla toru W1, priorytet 1) | machine | EXIT 0; liczby pni na 1000 kolumn lasów i drzew na równinach i łąkach jako baza gęstości DR4-lite | EXIT 0 (ok. 3 min). Pnie planera na 1000 własnych kolumn lasu (z kolumnami pod wodą): grąd 30,1, bór świeży 53,2, buczyna niżowa 22,6, ols 45,7, buczyna górska 51,8, świerczyna górska 58,8; na suchych kolumnach np. grąd 11,1 i buczyna 10,8 pnia na chunk (obwiednia N1 6,4–19,2); kłody wanilii jako pnie: 0 we wszystkich lasach. Raport nie liczy drzew na równinach i łąkach (tylko udziały biomów: `plains` 11,9%, `meadow` 1,1%, `grove` 0,7%, `sunflower_plains` 0,8%) |
| 5 | pełny `tools/dev/run-tests test` | machine | PASS (w tym `PerformanceThresholdsTest`, `GoldenTerrainTest`) | PASS w 2956 s na `a2daf1d` (drzewo `3e1262489175`); po rundzie poprawek: pkt 5a |
| 5a | pełny `tools/dev/run-tests test` po rundzie poprawek | machine | PASS | **PASS** w 2204 s (drzewo `e044b5b55e26`, kod i dokumenty po rundzie poprawek; potem w dokumentach dopisany tylko ten wynik) |
| 6 | R-13 przygotowanie (V1-d15): światy „Polska” z `ui` w buildzie P1 (świat równoważny `0.3.0-dev.38`: `git diff 3144ab4` w `src/main` to tylko komendy, rejestr i generacja bez zmian) i w `0.2.0-alpha.2` (worktree `release-a2`, przywrócenie usuniętych plików roboczych `git restore .`, `assemble`, `ui`) | heavy + machine | zapisy w `handoff/v1/INT/P1/r13/`; limit 3 h, potem punkt wieczoru gry | zrobione (ok. 10 min): 2 zapisy „New World”, „New World (1)” z `ui` P1 w `r13/dev38`; `release-a2`: `git restore .` OK, `assemble` EXIT 0 (`polishforests-0.1.0.jar`), `ui` EXIT 0, 2 zapisy w `r13/alpha2` |

Suma obszarów `test_plan.py 3144ab4 --end` (lekki reżim): `unit` (pełny `test`, pkt 5), `vanilla_world` (JUnit w pełnym `test`, `vanilla_forests` pkt 4, `determinism -Pscales=w1` pokrywa pkt 2), `blocks`/`datagen` (`checkDatagen` i `RegistrySnapshotTest` zrobione w scaleniu; gametest mechaniki zbędny: modele te same, inny tylko zapis warunku), `ui` (pkt 1), `mixins` (`MixinTargetsTest` zrobiony; `probes` tylko dla mixinów renderu — nie dotyczy), `render` (bez zrzutów, HG1: render bez zmian), `gametest_code` (kompilacja zrobiona, `PerformanceThresholdsTest` w pkt 5).

**Do sprawdzenia w grze (P1, z propozycji):**
1. Nowy świat → typ „Polska” → „Dostosuj”: brak przycisku „Gatunki obce i inwazyjne”, sześć wierszy mieści się na ekranie; podpowiedź suwaka „Lasy gospodarcze” mówi o lasach wszystkich siedlisk.
2. Świat bez kodów (albo gracz bez operatora): `/polishforests fauna` niedostępne, `/polishforests here` i `/polishforests list` działają; z kodami `fauna` działa jak dotąd.
3. `/polishforests find biome oak_hornbeam_forest`, potem `/polishforests fauna`: stan sójki po polsku „siedzi w koronie”.
4. Po wczytaniu świata w `latest.log` nie ma ostrzeżeń „flower_amount … is always true”; kwiaty runa wiosną (`/polishforests find biome oak_hornbeam_forest`) wyglądają jak wcześniej.

**Wynik `vanilla_forests` dla toru W1:** pkt 4 wyżej (pliki `handoff/v1/INT/P1/vanilla_forests/report.txt`, `load.txt`). Uwaga do DR4-lite (DP-125): liczby na 1000 własnych kolumn liczą też kolumny pod wodą (grąd: 2064 z 6684 pod wodą), więc proponowana granica „≥ 30 na 1000 kolumn lasu” (`docs/05` „Projekt DR4-lite” pkt 5, zmierzone kiedyś 76,5 i 90,2) nie przejdzie dla grądu (30,1) i buczyny niżowej (22,6); tor W1 powinien liczyć granicę na suchych kolumnach (np. ≥ 6,4 pnia na chunk, dolny brzeg N1) albo dobrać ją z tych liczb. Liczby drzew na równinach i łąkach wanilii trzeba dopisać do raportu w DR4-lite (dziś ich nie ma).

**Ocena (etap 2 INT, 2026-12-03 23:48 – 2026-12-04):** jedna usterka kodu z DR4a (okno W1 przy punkcie odrodzenia) i dwie liczby do decyzji INT, które DR4a zapowiadał (odwrócona kolejność wanilii w oknach W1, teren W1 z C2ME). Naprawione w jednej rundzie poprawek na `main` (bez cofania scalenia): HG1 przeszedł bez poprawek kodu (tylko wpis listy ostrzeżeń).

**Runda poprawek (INT, drobne wybory `docs/00` I.5):**
- P1-a: okna W1 trzymają ≥ 32 chunki od chunka punktu odrodzenia świata (`W1Windows.SPAWN_APART`, `clearOfSpawn`, punkt z `ServerLevel.getRespawnData()`, funkcja ziarna); okno bliżej szukane ponownie z przesuniętego początku jak przy spotkaniu okien. `forest_edge` przeszło z (−64, −64) na (960, −64), pozostałe okna bez zmian. `W1WindowsTest` 10/10 (nowe: `windowsKeepClearOfTheSpawn`, `clearOfSpawnMeasuresTheGapInChunks`).
- P1-b: w oknach W1 porównanie stałej z odwróconą kolejnością tylko jako raport (`Mode.REPORT`, dopisek „(W1: report only)”); swobodna kolejność (kolejność prawdziwej gry) zostaje z limitem 0,5% / 8%, teren dokładnie.
- P1-c: `TerrainBlocks.KNOWN_TERRAIN` dostaje wpis `w1 plains 10 883` (granica 13 059), `TerrainBlocks.known` czyta nazwy okien W1 dla klucza `w1 …`; `TerrainBlocksTest` i `W1WindowsTest` sprawdzają, że wpis W1 nie pasuje do obszaru „Polska” o tym samym indeksie.
- P1-d: `tools/dev/log-allowlist.txt`, sekcja `dev`: własne ostrzeżenie `UiAndCommandsClientGameTest` o niepotwierdzonym `find` (kopiec w niewczytanym chunku albo wyszukiwanie ucięte po 60 s).
- P1-e: referencja okna W1 dla DR4-lite pochodzi z przebiegu `-Pscales=w1` (tylko wpisy W1); tor W1 porównuje z nią przez `-Pscales=w1`, „Polska” wobec referencji DR1.
- Lekki przebieg po poprawkach (slot light): `compileGametestJava`, `W1WindowsTest` 10/10, `TerrainBlocksTest` 10/10, `DeterminismWindowsTest` 3 (1 pominięty).

**Cofnięcia:** brak (`git revert` niepotrzebny).

**Czekanie na grę użytkownika:** 23 min (2026-12-03 21:22–21:46, WarThunder `beac_wt_mlauncher.exe`) przed pierwszym przebiegiem; potem 0 min, żaden przebieg nie został przerwany przez grę. Dwa przebiegi pełnego `test` w etapie 2 zatrzymałem sam po kilku minutach (zmiana kodu gametestu w trakcie), wynik bez znaczenia.

**Do przekazania:** torowi W1 — referencja `handoff/v1/INT/P1/determinism_w1/plain.txt` (+ `plain_terrain.txt.gz`, z C2ME `optimization.txt`), narożniki okien, liczby `vanilla_forests` i uwaga o DP-125 wyżej; torowi WY — tekst znanego problemu DP-169 z propozycji HG1 do `CHANGELOG.md` `[1.0.0]` (P2).

## Stan po partii RT (2026-12-04, noc 2/3; etap 1 INT: przygotowanie przebiegów, etap 2: ocena wyników i zamknięcie)

**Baza partii:** `64c6ace` (`main` po partii P1). Partia tylko z przebiegami: testy wydania R-14 (cała paczka) i R-15 (Distant Horizons) według §4.1 (noc 2) i §6; żaden tor nie miał kroku do scalenia.

**W etapie 1 (INT):**
- `build.gradle`: flaga `-PfullPack` dodaje mody klienta zalecanej paczki, których `-Poptimization` nie ma (Dynamic FPS 3.11.10, Mod Menu 21.0.0, Placeholder API 3.2.0+26.3), a `-PdistantHorizons` opcjonalny Distant Horizons 3.3.2-26.3 (V1-d7: przez Gradle z repozytorium Maven Modrinth, jak Sodium). Te same identyfikatory wersji co `tools/build_mrpack.py`, `-PexcludeMods` działa też na nie, tylko środowisko deweloperskie (jar bez zmian). Drobne wybory: `docs/00` I.6.
- Zgodność paczki z Gradle (R-14, R-29): 38 z 38 modów `tools/build_mrpack.py` ma w gametestach te same wersje Modrinth (`-Poptimization`, `-PfullPack`, `-PdistantHorizons`, Serene Seasons, GlitchCore, FallingTree, GeckoLib, SmartBrainLib z `gradle.properties`); Fabric API `bNnaTiuM` = 0.161.0+26.3 z `gradle.properties`. Wersje nowych modów potwierdzone dla 26.3 w API Modrinth; Gradle rozwiązuje wszystkie (bez `FAILED`). `release_check.py jar` na `0.3.0-dev.39.mrpack`: OK (39 plików, 3 opcjonalne po stronie klienta: Nvidium, DH, FallingTree; konfiguracje SS i FallingTree w `overrides/config`).
- Lekko (slot light): `MixinTargetsTest` PASS (`test_plan.py 64c6ace`: obszary `unit`, `mixins`; `fastTest` obejmuje pełny `test` w przebiegach).
- Paczki `.mrpack` nie da się uruchomić w Modrinth App ani launcherze (zlecenie partii RT: bez Modrinth App), więc „cała paczka” to klient gametestu z tymi samymi modami przez Gradle (`-Poptimization -PfullPack -PtreeFelling=fallingtree`, SS domyślnie), jak przeloty FA10 z paczką.

**Przebiegi partii RT** (kolejka INT, polecenia w `handoff/v1/INT/RT/runs.md` scratchpadu workflow; strażnik gry przed każdym i co 60 s; po każdym `logsum.sh`: `release_check.py log`, wyjątki, raporty awarii, wersje modów; kod `b8f2b7d`, 2026-12-04 01:33–04:31; wyniki w `handoff/v1/INT/RT/results.md` i `rt_*_summary.txt`):

| # | Przebieg | Slot | Oczekiwane | Wynik |
|---|---|---|---|---|
| R-14a | `ui` z całą paczką (REAL, GAMEPLAY, `find`, `here`) | machine | EXIT 0; wersje Sodium, C2ME, SS, FallingTree, Mod Menu, Dynamic FPS, Nvidium w logu; 0 awarii; 0 ERROR moda | **EXIT 0**, 3 min; 128 modów (z Dynamic FPS 3.11.10, który klienta w tle nie dławi — powtórka bez niego niepotrzebna); bez zawieszenia i bez limitu `find` |
| R-14b | `vanilla_forests` z całą paczką bez Dynamic FPS („Default + Polish Forests”) | machine | EXIT 0; pnie lasów jak w P1 (raport) | **EXIT 0**, 3 min; pnie grądu 30,1 na 1000 kolumn (P1: 30,1) |
| R-14c | przeloty `performance -Psites=slice -PperfSites=oak_hornbeam_1,fresh_pine_1 -PtimingsReportOnly` z całą paczką | machine | EXIT 0; liczby tylko raport | **EXIT 0**, 15 min (plus ok. 50 min czekania na slot); 125 modów; FPS REAL grąd korona 1354 / oko 1567, bór świeży 1303 / 1426; GAMEPLAY 1306 / 1554 i 1365 / 1507 (tylko raport, druga praca w toku) |
| R-14d | `slice -Psites=felling` z całą paczką (FallingTree) | machine | EXIT 0; ścinki bez problemów | **EXIT 0**, 13 min; 84 ścinki FallingTree, 0 z problemami; najdłuższe łamanie 58,2 ms, najwolniejsze opadanie liści 60 ticków |
| R-14e | `fauna -Psites=sound` z całą paczką (3 typy świata, upływ czasu z SS) | machine | EXIT 0 bez `FAIL` | **EXIT 1**, 25 min; jedyny `FAIL`: `default_polish_forests frogs` w grądzie (1 żaba trawna w promieniu 96 bloków, ale w rzece, 0 w biomie; spawner bez losowania, bo cel gęstości spełniała ta żaba) — słabość kontroli, nie paczki ani moda (DP-219); reszta PASS: tło ptaków (świt / dzień 4,27, zmierzch / dzień 1,71, styczeń 0,23), skrzek sójki słyszany przez 5–6, żaby w olsach 4–8 we wszystkich trzech światach, w grądzie GAMEPLAY i REAL po 1 |
| R-15a | `ui` z całą paczką i DH | machine | EXIT 0; DH 3.3.2 w logu; bez niezgodności z Nvidium (inaczej powtórka `-PnoNvidium`) | **EXIT 1** ×3 (`rt_dh_ui`, `_r2`, `_nonv` z `-PnoNvidium`), po 4 min: praca testu wykonana, potem zawieszenie przy zamykaniu świata (STALL 120 s w `UiAndCommandsClientGameTest.commands:223`); Nvidium nie jest przyczyną (DP-221) |
| R-15b | przeloty jak R-14c z DH (LOD w tle) | machine | EXIT 0; brak wyjątków DH z generatorem moda | **EXIT 1**, 12 min: przeloty REAL wykonane (FPS z DH: grąd 298 / 434, bór 312 / 440), potem to samo zawieszenie (`PerformanceClientGameTest.forest:245`, STALL 180 s), GAMEPLAY nieosiągnięty; **0 wyjątków DH z `PolandChunkGenerator` ani `pl.polishforests`** |
| R-15c | `vanilla_forests` z DH | machine | EXIT 0 | **EXIT 1**, 4 min: cała praca testu wykonana, potem to samo zawieszenie (`VanillaForestsClientGameTest.runTest:190`) |
| 3 | pełny `tools/dev/run-tests test` | machine | PASS | **PASS**, 36 min (2167 s), drzewo `f7d953bb64ae` (kod `b8f2b7d`) |

**Log (`release_check.py log`, wszystkie przebiegi):** 0 raportów awarii, 0 wpisów ERROR moda; linie wyjątków tylko środowisko (Realms SignedJWT, JNA `Win32Exception`) i asercja R-14e. Niedozwolone wpisy (24–31 rodzajów, 35–48 wpisów na przebieg; w R-14e 467, z czego 427 to DP-220) według źródła:
- **inne mody paczki** (nie porażka R-14): ModernFix (ERROR „No rules matched mixin 'perf.dynamic_resources'”, opcje nadpisane przez C2ME, czasy ładowania), Mixinsquared-canceller (mixiny Async Particles anulowane), Sodium-Workarounds (obejście sterownika NVIDIA), rrls (przeładowanie tekstur menu), FabricLoader/Mixin (konflikt `@Overwrite` `Biome#getTemperature` między Lithium i ModernFix — mod nie nadpisuje tej metody, tylko wstrzykuje `@Inject` na początku (`BiomeTemperatureMixin`), a Mixin stosuje wstrzyknięcia po scaleniu nadpisań; R-14b w świecie W1 przeszedł; brak klasy VulkanMod w mixinie innego moda), FabricLoader/Resolution, Dynamic FPS; przy DH: „Partially Incompatible … Chunky” i „GN Garbage collector detected” z DH, `IntegratedWatchdog` przy zawieszeniu;
- **środowisko deweloperskie**: brak refmapy Entity Culling (jak SS i GlitchCore w sekcji `dev`), własne ostrzeżenie testu ścinki `[felling] oak_old_growth: the WINDTHROW could not be written` (`FellingSamples`, próbka wiatrołomu, 0 problemów ścinki);
- **mod przez Fabric API**: `(AttachmentChange) Received attachment change for unknown target!` dla `polishforests:column_climate` w światach W1, także bez paczki (DP-220);
- `tools/dev/log-allowlist.txt` bez zmian (RT-f).

**Wynik R-14: sprawdzone ze znanymi problemami.** Cała paczka w trzech typach świata: 4 z 5 gametestów EXIT 0, bez awarii i bez błędów moda; jedyna porażka to kontrola żab w grądzie świata W1 (DP-219, słabość testu, nie zgodności). Wpisy logu innych modów nie dotyczą moda; ostrzeżenie DP-220 jest też bez paczki. Punkt „cała paczka” zostaje na liście wieczoru gry (V1-4), bo R-14e nie jest zielone, i obejmuje żaby przy wodzie w grądzie.

**Wynik R-15: niesprawdzone** (V1-d7): DH 3.3.2 przez Gradle działa w grze testowej (start, LOD, przeloty, generator moda bez wyjątków), ale każdy przebieg kończy się zawieszeniem zatrzymania serwera przy zamknięciu świata w kliencie gametestu (DP-221); zachowania u gracza nie ustalono. Punkt wieczoru gry: przelot z DH i wyjście ze świata; wynik idzie do znanych problemów (WY, R-8). Mod Menu podał dostępną aktualizację DH 3.4.0-26.3 (tylko informacja; paczka zostaje przy 3.3.2). Ekran aktualizatora DH się nie pojawił, `DistantHorizons.toml` nieruszany; rozmiaru świata DH nie mierzono.

**Runda poprawek i cofnięcia:** brak. Partia nie scalała kroków; usterki R-14e i R-15 dotyczą testów i środowiska gametestu, nie kodu moda wydania (próg recenzji: nie widać ich w grze), więc idą do listy „Do kroku porządkowego” w `docs/04` (DP-219 … DP-221) i na listę wieczoru gry. Powtórek nie było poza dwiema powtórkami R-15a zaplanowanymi w `runs.md` (`_r2`, `_nonv`).

**Odstępstwa:** (1) R-14e bez powtórki: przyczyna porażki wynika z logu (spawner bez losowania, żaba w rzece) i nie zależy od paczki. (2) R-15 tylko z całą paczką, bez przebiegu DH bez paczki (zalecany w DP-221 przy 1.9). (3) Limit czasu skryptu-strażnika (`LIMIT_MIN`) liczył też czekanie na slot: przy R-14c strażnik zakończony ręcznie po 50 min czekania (sam przebieg poszedł dalej, gry użytkownika nie było), dalsze przebiegi z limitem 120–200 min. (4) Wpisy logu innych modów sklasyfikowane w tym dokumencie, nie w `tools/dev/log-allowlist.txt` (RT-f). (5) Etap 2 bez zmian kodu: ostatni commit (tylko dokumentacja) opiera się na pełnym teście kodu `b8f2b7d`.

**Szkic `docs/02` „Testy zgodności” (dla toru WY; `docs/02` zmienia WY, w P2 albo w dniu 6, R-9):**
- Cała paczka (36 modów wymaganych, opcjonalne Nvidium i FallingTree; Serene Seasons z konfiguracją paczki): 2026-12-04, kod `0.3.0-dev.39` + flagi RT, klient gametestu z modami paczki przez Gradle (te same wersje Modrinth co `.mrpack`, 125–128 modów z zależnościami); światy „Polska” REAL i GAMEPLAY oraz „Default + Polish Forests”: ekran opcji i komendy, spis lasów, przeloty z wczytywaniem nowych chunków, ścinka FallingTree, dźwięki i fauna z upływem czasu. Wynik: działa — bez awarii i bez błędów moda; jedna kontrola testu fauny (żaby w grądzie świata „Default + Polish Forests”) nie przeszła z powodu samego testu. Ostrzeżenia innych modów paczki w logu (ModernFix, Async Particles, Lithium/ModernFix) nie dotyczą moda.
- Distant Horizons 3.3.2 (opcjonalny w paczce): niesprawdzone. W teście automatycznym DH generuje LOD dla świata moda bez błędów, ale zamknięcie świata w środowisku testowym zawiesza się; zachowania przy zwykłym wyjściu ze świata nie sprawdzono (wieczór gry).
- Iris: niesprawdzone (R-16; nie ma go w paczce, pobieranie spoza Gradle zabronione).
- Serwer dedykowany: (R-17, wieczór gry użytkownika, V1-d8).
- Mody nieuruchomione w teście: żaden z paczki; Dynamic FPS tylko w R-14a.

**Czekanie na grę użytkownika:** 0 min (strażnik ani razu nie wykrył gry; `waits.log` nie powstał). Czekanie na sloty innych torów: ok. 50 min przed R-14c (01:40–02:30).

## Stan po partii P2 (2026-12-04, dzień 3; etap 1 INT: scalenie i przygotowanie przebiegów, etap 2: ocena wyników i zamknięcie)

**Baza partii:** `f00e8c8` (`main` po partii RT). Etap 1 ruszył w nocy 2/3 → 3 (04:37), przed planowym „najpóźniej o 13:00”, bo oba kroki miały propozycje „stan: zamknięty”.

**Scalone** (`git merge --no-ff`, kolejność HG → WY, oba bez konfliktów):

| Krok | Tor | Commit | Propozycja | Co wnosi |
|---|---|---|---|---|
| HG2 | HG | `7bc08de` | `docs/research/v1/tory/hg/HG2.md` | S-1 (DP-185) żaby spawnera usuwane przy zrzucie chunka (`PersistentEntitySectionManagerMixin`, HEAD `processChunkUnload`; zostają nazwane, na smyczy, jadące, `persistenceRequired`, a bez graczy na serwerze wszystkie); S-2 (DP-186) `ForestAmbience.LISTENERS` jako `ConcurrentHashMap`, wpis gracza znika przy rozłączeniu; S-3 (DP-175) `HELD_HABITATS` ustawiane albo czyszczone w HEAD `spawnOriginalMobs`; R-10 `LanguageParityTest` (878/879 kluczy, jeden wyjątek, argumenty formatu); R-12 migawka z biomami, typami wymiaru, presetami, regułami gry i trwałymi załącznikami (`RegistrySnapshotTest.savedDataNamesAreThoseOfTheMod`) |
| WY1 | WY | `ebe7250` | `docs/research/v1/tory/wy/WY1.md` | R-1 `fabric.mod.json` (opis, `fabric-api >=0.161.0`, Tree Harvester w `suggests`); R-3 `release.yml` (wejście `dry_run`, kanał `release`, opcjonalne FallingTree i Tree Harvester, wycinanie changelogu przez `index()`); R-4 szkic `CHANGELOG.md` `[1.0.0]`; R-5 opis i krótki opis Modrinth; R-6 lista galerii; R-7 README dla gracza; R-8 znane problemy; tekst zgłoszenia DP-213 dla Serene Seasons |

Czubki gałęzi (`origin/v1/hg` `2e05a2a`, `origin/v1/wy` `77f1531`) mają po commicie kroku tylko dopiski propozycji (pole „stan”, otwarte sprawy); ostateczne wersje obu propozycji skopiowane na `main` w commicie INT.

**W scaleniu (INT):**
- `runDatagen` (slot heavy, strażnik gry pusty): 0 zmian w `src/main/generated` (krok HG2 bez nowych kluczy); `checkDatagen`: 4638 plików bez zmian.
- Migawka rejestru `-PwriteRegistrySnapshot`: **+49, −0** (38 biomów, 2 typy wymiaru, 3 presety, 3 reguły gry, 3 załączniki), dokładnie lista z propozycji HG2 (G-4).
- Lekki przebieg INT po scaleniu (slot light): kompilacja `main`, `client`, `gametest`, `test`; `RegistrySnapshotTest` 7/7, `LanguageParityTest` 3/3, `MixinTargetsTest` 3/3, `ForestAmbienceTest` 8/8, `ModSoundsTest` 4/4, `CommonFrogTest` 5/5, `FaunaModelTest` 16/16, `FaunaProfileTest` 14/14, `VanillaForestsTest` 8/8, `VanillaClimateTest` 13/13, `BorderFreezeTest` 1/1, `W1WindowsTest` 10/10, `CommandPermissionsTest` 1/1.
- `CHANGELOG.md` `[1.0.0]` i `docs/modrinth/description.md`, „Known issues”: dopisane DP-169 (`find waterfall`, `karst_spring`, `cave_mouth`; tekst z propozycji HG1, zapowiedziany w „Stan po partii P1”) i ograniczenie żab spawnera (nakarmiona albo rozmnożona żaba bez nazwy znika przy wyładowaniu chunka; HG2-b). Awk z kroku „Changelog of this version” `release.yml` na `[1.0.0]`: 43 wiersze (33 niepuste).
- Dokumenty: `docs/04` DP-175, DP-185, DP-186 zamknięte, drobiazg DP-222 (z propozycji HG2: test R-12 liczy wywołania w surowym tekście źródeł); `docs/00` I.7 (HG2-a … HG2-f), I.8 (WY1-a … WY1-g); BRIEF; `docs/mapa-testow.md` pkt 11 (mixin zrzutu żab) i 11a (obszar `lang`, migawka R-12); `tools/dev/test_plan.py` (obszar `lang` z `LanguageParityTest`; `PersistentEntitySectionManagerMixin` → `unit`, `mixins`, `fauna`, `sound`; języki wygenerowane i `ModLanguageProvider` → `lang`).
- `mod_version` bez zmian do RC (zlecenie partii; §6 R-2 przewidywał P2). `docs/05` bez zmian (partia bez kroku W1).

**Przebiegi partii** (kolejka INT, polecenia w `handoff/v1/INT/P2/runs.md` scratchpadu workflow; strażnik gry przed każdym i co 60 s; `python tools/dev/test_plan.py f00e8c8 --end`: obszary `unit`, `generation`, `vanilla_world`, `blocks`, `lang`, `mixins`, `fauna`, `sound`, zakres według V1-3 (a) i §4.1 dzień 3):

| # | Przebieg | Slot | Oczekiwane | Wynik |
|---|---|---|---|---|
| 1 | `determinism` bez paczki (REAL, GAMEPLAY, okna W1) wobec referencji DR1; wiersze W1 wobec referencji P1 (`diff`) | machine | EXIT 0; „Polska” 68/68 obszarów 0 różnic terenu i dekoracji; okna W1 z narożnikami P1, wiersze identyczne z `determinism_w1/plain.txt` (inaczej 1a: `-Pscales=w1` wobec P1) | **EXIT 0**, 31 min: „Polska” 68/68 obszarów teren identyczny i dekoracja 0 kolumn różnic wobec DR1; okna W1 z narożnikami P1, `diff` wierszy W1 z P1 0 linii, więc bez 1a; 0 raportów awarii, 0 ERROR moda |
| 2 | `determinism -PdeterminismSpawnMobs` wobec nr 1 (DP-178, S-3) | machine | EXIT 0; bloki = nr 1; zwierzęta przy generacji w obu światach stałej kolejności identyczne | **EXIT 0**, 31 min: bloki 72/72 identyczne z nr 1; zwierzęta przy generacji stałej kolejności identyczne w 72/72 obszarach (874 zwierzęta w obszarach świata 1); odwrócona kolejność różna w 15/72 (tylko raport); 0 awarii |
| 3 | `fauna -Psites=sound` (S-1, S-2) | machine | EXIT 0 bez `FAIL` (dopuszczalny tylko znany DP-219); żaby w olsach jak w RT | **EXIT 0**, 26 min, 0 `FAIL` (DP-219 tym razem nie wystąpił: 1 żaba w grądzie w każdym świecie): żaby w olsach 6 / 7 / 4 (GAMEPLAY / REAL / „Default + Polish Forests”), wszystkie ze spawnera, 0 wariantów wanilii; ptaki świt / dzień 4,27, zmierzch / dzień 1,71, styczeń 0,23 (jak RT); sójka słyszana 3 / 10 / 5 |
| 4 | `fauna -Psites=habitats` (zamówione przez HG2) | machine | EXIT 0; gęstości według siedlisk jak w FA10/PD1 | **EXIT 0**, 48 min, 0 `FAIL`: gęstości w paśmie KFA-5 ×20–50 we wszystkich 12 zestawieniach (×22,6–×44,3; sarna REAL 58 zwierząt ×22,8, dzik GAMEPLAY ×44,3) |
| 5 | `ui` + `release_check.py log` | machine | EXIT 0; 0 niedozwolonych wpisów; loader przyjmuje `fabric-api >=0.161.0` | **EXIT 0**, 2 min: `release_check` 0 niedozwolonych wpisów; Fabric API 0.161.0+26.3 bez błędu zależności; `find biome willow_scrub` 20,3 s |
| 6 | pełny `tools/dev/run-tests test` | machine | PASS (G-4 migawka, G-6 `LanguageParityTest`, `PerformanceThresholdsTest`, `GoldenTerrainTest`) | **PASS**, 40 min (`run-tests` 2355 s, drzewo `6cce11e1b3f3`, kod `823d96c`): 814 testów w 157 klasach, 0 porażek, 6 pominiętych; `RegistrySnapshotTest` 7/7, `LanguageParityTest` 3/3, `PerformanceThresholdsTest` 7/7, `GoldenTerrainTest` 2/2 |
| 7 | RV-7: `./gradlew fastTest build -x test -PtestForks=2 -Pmod_version=1.0.0`, `release_check.py jar`, awk `[1.0.0]` | heavy | BUILD SUCCESSFUL; `polishforests-1.0.0.jar` bez gametestów; `fabric.mod.json` w jarze z wersją 1.0.0; notatki wydania niepuste | **BUILD SUCCESSFUL**, 27 min: `fastTest` 668 testów (127 klas), 0 porażek; `polishforests-1.0.0.jar` (4,4 MB) i `-sources`; `release_check.py jar` OK (5828 wpisów, bez klas i punktów wejścia gametestów); w jarze `"version": "1.0.0"`, `fabric-api` `>=0.161.0`, nowy opis; notatki wydania z awk 43 wiersze |

**Odstępstwa (etap 1):** (1) Scalone commity kroków z listy zlecenia, nie czubki gałęzi (czubki to tylko dopiski propozycji, przeniesione plikami). (2) Bez `determinism -Poptimization`, `vanilla_forests`, spisu `fauna` i `slice -Psites=samples` z mapy: HG2 nie zmienia bloków ani modeli, a sprawdzenie rejestru gry zastępuje pełny `test` (propozycja HG2). (3) Zielonego przepływu `Tests` na GitHubie (RV-7) nie sprawdzono w etapie 1 (brak `gh` na maszynie).

**Czekanie na grę użytkownika (etap 1):** 0 min (strażnik pusty przed slotem heavy o 04:38).

**Ocena (etap 2 INT, 2026-12-04 04:46–08:13; przebiegi jednym łańcuchem pod strażnikiem gry, wyniki w `handoff/v1/INT/P2/results.md`):** 7 z 7 przebiegów zgodnych z oczekiwaniami, bez usterki kroku. HG2 nie zmienia świata: teren i dekoracja „Polska” identyczne z DR1 (68/68), okna W1 identyczne z P1, zwierzęta przy generacji stałej kolejności identyczne we wszystkich 72 obszarach, więc S-3 (`HELD_HABITATS` w HEAD `spawnOriginalMobs`) nie przenosi siedlisk między chunkami. S-1 i S-2 w `fauna -Psites=sound`: po teleportach między miejscami żab w olsach 4–7 (RT 4–8), 0 żab poza spawnerem, pejzaż ptaków z tymi samymi proporcjami co w RT. Migawka rejestru +49 (G-4) i `LanguageParityTest` (G-6) zielone w pełnym teście. RV-7 lokalnie zielona: jar 1.0.0 bez gametestów, notatki wydania niepuste.

**Log (`release_check.py log`):** 0 raportów awarii i 0 wpisów ERROR moda we wszystkich pięciu gametestach; linie wyjątków tylko środowisko (Realms SignedJWT, HTTP 401, JNA `Win32Exception`). Niedozwolone wpisy tylko znane: `(AttachmentChange) Received attachment change for unknown target!` dla `polishforests:column_climate` (DP-220; 7 / 22 / 372 / 1572 wpisów w `determinism`, `determinism` z fauną, `sound`, `habitats`) i w nr 1 ostrzeżenia „reference … has no entry w1…” (referencja DR1 nie ma okien W1, oczekiwane). `ui`: 0 niedozwolonych wpisów.

**Runda poprawek i cofnięcia:** brak (bez usterki; żadnego `git revert`). Powtórek nie było; przebieg 1a niepotrzebny (`diff` W1 pusty).

**Odstępstwa (etap 2):** (1) Zielonego przepływu `Tests` na GitHubie (część RV-7) dalej nie sprawdzono (brak `gh`); punkt dla użytkownika (strona Actions repozytorium) przed RC. (2) Odwrócona kolejność zwierząt przy generacji różna w 15 z 72 obszarów: test zapisuje ją tylko jako raport (porównanie stałej kolejności jest kryterium DP-178), bez wpisu DP. (3) `fauna -Psites=habitats` trwał 48 min wobec 20–30 min z `runs.md` (jak 37–48 min we wcześniejszych krokach); limit 60 min wystarczył. (4) Etap 2 bez zmian kodu: ostatni commit (tylko dokumentacja) opiera się na pełnym teście kodu `823d96c`.

**Czekanie na grę użytkownika (etap 2):** 0 min (strażnik co 60 s przez cały łańcuch nie wykrył gry; `waits.log` pusty); czekanie na sloty innych torów 0 min.

**Do sprawdzenia w grze (wieczór gry, CP-1.0-1):** lista z „Do sprawdzenia w grze” etapu 1 bez zmian (żaby w olsie po teleporcie, żaba z metką i na smyczy, zapis i wczytanie przy żabach, ptaki po powrocie do świata, Mod Menu i Fabric Loader, uprawnienia komend, ekran „Dostosuj”) oraz strona Actions: ostatni przebieg `Tests` na `main` zielony.

## Stan po partii P3 (2026-12-04, dzień 3; etap 1 INT: scalenie i przygotowanie przebiegów, etap 2: ocena wyników, bramka DR4 i zamknięcie)

**Baza partii:** `4a84d4f` (`main` po partii P2). Etap 1 ruszył w dzień 3 (08:46), przed planową nocą 3/4, bo krok DR4L miał propozycję „stan: zamknięty”; przebiegi idą w kolejce INT (§4.1 noc 3/4), bramka DR4 dzień 4 o 12:00.

**Scalone** (`git merge --no-ff`, bez konfliktów):

| Krok | Tor | Commit | Propozycja | Co wnosi |
|---|---|---|---|---|
| DR4L (DR4-lite) | W1 | `3d12179` | `docs/research/v1/tory/w1/DR4L.md` | W świecie „Default + Polish Forests” `plains`, `sunflower_plains` i `meadow` z drzewami planera (samotne `SOLITARY` i kępy w ok. 3% terenu), `grove` ze świerkami planera (biom i teren bez zmian); drzewa wanilii tych biomów pomijane mixinem `ChunkGeneratorVanillaTreesMixin` tylko przy źródle W1, `trees_meadow` (dęby z ulami) zostaje po drzewach planera; maska `open_trees` w `ChunkHabitats`; dwie stałe `Association` na końcu (`FIELD_COPSE`, `GROVE_SPRUCES`); DP-120 (sonda Y 319) i DP-125 (≥ 30 pni na 1000 suchych kolumn, spis otwartego terenu); przebieg kontrolny W1 `-Psites=w1` |

Czubek gałęzi `origin/v1/w1` (`1964e05`) ma po commicie kroku tylko dopisek propozycji (wyniki etapu 2, runda 1, otwarte sprawy); ostateczna wersja propozycji skopiowana na `main` w scaleniu.

**W scaleniu (INT):**
- `runDatagen` (slot heavy, strażnik gry pusty; przed nim usunięta pamięć `src/main/generated/.cache`, uwaga z propozycji DR4L): `tree_stand.json` +62 (2 reguły drzew otwartego terenu), `en_us.json` i `pl_pl.json` po +2 (nazwy zespołów `field_copse`, `grove_spruces`) — dokładnie jak w propozycji; `checkDatagen`: 4638 plików bez zmian.
- Migawka rejestru bez zmian (krok bez nowych bloków, przedmiotów i danych zapisu w rejestrze; `RegistrySnapshotTest` 7/7 zielony bez `-PwriteRegistrySnapshot`).
- Lekki przebieg INT po scaleniu (slot light): kompilacja `main`, `client`, `gametest`, `test`; JUnit 71 testów w 16 klasach, 0 porażek: `VanillaForestsTest` 12, `W1OpenLandPaletteTest` 4 (czyta paletę generowaną), `ChunkHabitatsTest` 4, `VanillaClimateTest` 13, `BorderFreezeTest` 1, `W1WindowsTest` 10, `RegistrySnapshotTest` 7, `LanguageParityTest` 3, `MixinTargetsTest` 3, `StandPlanHashTest` 1, `ChanceCeilingTest` 3, `StandStructureCensusTest` 3, `ForestCompletenessTest` 1, `SpeciesCompletenessTest` 1, `StandCompositionDr1Test` 4, `SpeciesRangeRampFeasibilityTest` 1. `fastTest -PtestForks=2` przez `run-tests` (slot heavy): PASS, 677 testów w 128 klasach, 0 porażek, 5 pominiętych (25 min, drzewo `01b837bb2f8b`).
- Pliki spoza listy toru W1 (§3) przyjęte: `PerformanceClientGameTest` (4 linie trybu `-Psites=w1`), `TreeStandFeature`, `ChunkHabitats`, `Association`, `TopOfWorldPlacement`, jedno wywołanie w środku `ModVegetation`; klucze językowe w bloku `static {}` zamiast bloku toru (DP-227).
- Dokumenty: `docs/05` „Stan po DR4-lite”; `docs/04` DP-120 i DP-125 zamknięte, drobiazgi DP-223 … DP-227 z propozycji; `docs/00` I.10 (DR4L-a … DR4L-o); BRIEF; `docs/mapa-testow.md` pkt 12a; `tools/dev/test_plan.py` (obszar `vanilla_world`: `W1OpenLandPaletteTest`, `ChunkHabitatsTest`, krokowe `-PdeterminismStepW1`; na koniec kroku przebieg kontrolny `-Psites=w1` w ciszy).
- `CHANGELOG.md` bez zmian w etapie 1 (wpis DR4-lite do `[1.0.0]` po wyniku bramki DR4; tekst z propozycji: równiny, łąki i gaj W1 z drzewami moda).

**Przebiegi partii** (kolejka INT, polecenia w `handoff/v1/INT/P3/runs.md` scratchpadu workflow; strażnik gry przed każdym i co 60 s; `python tools/dev/test_plan.py 4a84d4f --end`: obszary `unit`, `terrain`, `tatra`, `generation`, `norms`, `stand`, `vanilla_world`, `blocks`, `datagen`, `lang`, `mixins`, `render`, `gametest_code`; zakres według §4.1 noc 3/4):

| # | Przebieg | Slot | Oczekiwane | Wynik |
|---|---|---|---|---|
| 1 | `determinism` bez paczki (REAL, GAMEPLAY, okna W1) z `-PdeterminismStepW1` wobec wyniku P2 (`handoff/v1/INT/P2/determinism/plain.txt`: „Polska” = DR1, W1 = P1) | machine | EXIT 0; „Polska” 68/68 obszarów 0 różnic terenu i dekoracji; okna W1 z narożnikami P1, teren 0 różnic, dekoracja wobec P2 różna tylko w strefach `W`, `E`, `f`; stała kolejność 0; swobodna ≤ 0,5% | **EXIT 0**, 33 min: „Polska” 72/72 porównań (68 obszarów) teren identyczny i dekoracja 0 kolumn różnic wobec P2 (= DR1); okna W1 z narożnikami P1, teren 0 różnic; dekoracja wobec P2 tylko na otwartym terenie 6/2833, 882/4175, 334/5230, 5201/5833 (jak w torze), brak linii „away from the plains”; stała kolejność 0; swobodna: forest_edge 0, plains 0,06%, meadow 0,03%, grove 0,20% kolumn (≤ 0,5%); 0 awarii, 0 ERROR moda |
| 2 | `determinism -Poptimization` (C2ME) wobec wyniku nr 1 | machine | EXIT 0; teren poza `KNOWN_TERRAIN` ≤ 16 bloków (J1-q), `w1 plains` ok. 10 883; dekoracja ≤ 32 kolumny w oknie powierzchni; swobodna ≤ 8% | **EXIT 0**, 22 min: `w1 plains` 10 883 bloków (limit 13 059), teren poza znanymi obszarami ≤ 9 bloków na obszar (limit 16); okno powierzchni ≤ 19 kolumn (limit 32); okna meadow i grove 0 różnic; 0 awarii, 0 ERROR moda |
| 3 | `vanilla_forests` | machine | EXIT 0, `report.txt` PASS; drewno wanilii 0 na równinie i w gaju; pnie planera > 0 (równina ok. 0,5, gaj ok. 5,5 na chunk); DP-125 ≥ 30 we wszystkich lasach; liczniki DR4-lite > 0; łąka: drewno wanilii możliwe (dęby z ulami, DR4L-n), tylko raport | **EXIT 0**, 3 min, `report.txt` PASS: drewno wanilii 0 na równinie, łące i w gaju; pnie planera równina 8 (0,47 na chunk otwartego terenu), łąka 4 (0,12), gaj 51 (5,56); liście wanilii tylko ≤ 12 bloków od lasu moda (łąka 351, gaj 177, dalej 0); DP-125 43,5 / 63,9 / 42,3 / 49,2 / 51,8 / 58,8 pni na 1000 suchych kolumn; liczniki: 121 drzew zaplanowanych, 787 pominiętych cech, 105 chunków bez kolumny lasu |
| 4 | `caves` (REAL, GAMEPLAY) | machine | EXIT 0 (gametest nie ma świata W1: sprawdza, że filtr cech w `applyBiomeDecoration` nie zmienia jaskiń „Polski”) | **EXIT 0**, 8 min 39 s, bez `FAIL`; 0 awarii, 0 ERROR moda |
| 5 | `cave_biomes` (REAL, GAMEPLAY) | machine | EXIT 0 (jak nr 4; biomy jaskiniowe, `trees_plains` w `dripstone_caves`/`deep_dark` dotyczy tylko W1) | **EXIT 0**, 3 min 37 s, bez `FAIL`; 0 awarii, 0 ERROR moda |
| 6 | pełny `tools/dev/run-tests test` | machine | PASS (`GoldenTerrainTest`, `GoldenTatraTest`, `RegistrySnapshotTest`, `LanguageParityTest`, `PerformanceThresholdsTest`, `ForestIsolationTest`, `StandCensusVerdictTest`) | **PASS**, 38,5 min (`run-tests` 2310 s, drzewo `01a42de1bb00`, kod `69ee271`): 823 testy w 159 plikach wyników, 0 porażek, 6 pominiętych (P2: 814/157/6) |
| 7 | (w ciszy, tylko bez drugiej pracy) przebieg kontrolny W1 `-Pgametest=performance -Psites=w1 -PtimingsReportOnly` | quiet | raport `W1 control run … ratio` (M3-19, bez progu); inaczej odłożony do przeglądu cz. 2 (noc 4/5, §4.3) | nie uruchomiony (opcjonalny): odłożony do przeglądu cz. 2 (noc 4/5, §4.3) |

**Odstępstwa (etap 1):** (1) Scalony commit kroku z listy zlecenia, nie czubek gałęzi (czubek to tylko dopisek propozycji, przeniesiony plikiem). (2) `caves` i `cave_biomes` nie mają świata W1 (iterują skale „Polski”); biegną zgodnie z zakresem P3 jako kontrola, że mixin dekoracji nie zmienia „Polski”, a W1 (w tym `trees_plains` na wierzchu biomów jaskiniowych) sprawdza `vanilla_forests` i `determinism`. (3) Bez karty norm `slice -Psites=none`, `tatra`, `costTest -PstandCostSet=all` z `--end`: nowe reguły palety pasują tylko do kodów W1 (`Association` `FIELD_COPSE`, `GROVE_SPRUCES`), więc „Polska” bez zmian z konstrukcji; dowodem jest nr 1 („Polska” 68/68 wobec DR1, w tym obszary Tatr), a złote pliki Tatr i terenu sprawdza nr 6. (4) Osobne `determinism -Pscales=w1` z propozycji (pkt 2, 3) zastąpione pełnymi przebiegami nr 1 i 2 (wiersze W1 pełnego przebiegu są takie jak w `-Pscales=w1`, P2). (5) `CHANGELOG.md` bez wpisu DR4-lite do bramki DR4.

**Czekanie na grę użytkownika (etap 1):** 0 min (strażnik pusty przed slotem heavy o 08:47).

**Ocena (etap 2 INT, 2026-12-04 09:24–11:17 przebiegi, ocena 11:20; przebiegi jednym łańcuchem pod strażnikiem gry, wyniki w `handoff/v1/INT/P3/results.md`):** 6 z 6 obowiązkowych przebiegów zgodnych z oczekiwaniami, bez usterki kroku. DR4-lite nie zmienia „Polski”: teren i dekoracja wszystkich 72 porównań identyczne z P2 (= DR1), `caves`, `cave_biomes` i złote pliki terenu i Tatr w pełnym teście zielone. W oknach W1 teren bez różnic, dekoracja zmienia się tylko na otwartym terenie (liczby jak w torze), stała kolejność powtarzalna, swobodna ≤ 0,20% kolumn (`forest_edge` 0, `plains` 0,06%, `meadow` 0,03%, `grove` 0,20%). Z C2ME teren `w1 plains` w znanym obszarze (10 883 bloki, jak w torze) i okno powierzchni ≤ 19 kolumn. `vanilla_forests`: 0 drewna wanilii na równinie, łące i w gaju, drzewa planera na otwartym terenie w gęstościach DR4L-d, DP-125 (≥ 30) we wszystkich lasach z zapasem (42,3–63,9).

**Runda 1 toru (`3d12179`, dęby z ulami łąki po drzewach planera)** pierwszy raz w grze: wszystkie przebiegi zielone, 0 ERROR moda. Spis łąki (8711 kolumn, ok. 34 chunki) nie trafił na dąb z ulem (drewno wanilii 0), co przy rzadkości `trees_meadow` (ok. 1 na 100 chunków, DR4L-n) jest oczekiwane (szansa ok. 70%); działanie widać tylko w grze (punkt 5 listy) — bez wpisu DP.

**Log (`release_check.py log`):** 0 raportów awarii i 0 wpisów ERROR moda we wszystkich pięciu gametestach; linie wyjątków tylko środowisko (HTTP 401, Realms SignedJWT, JNA `Win32Exception`). Niedozwolone wpisy tylko znane: `(AttachmentChange) Received attachment change for unknown target!` (DP-220; 5 / 422 / 35 w nr 1 / 2 / 3), a w nr 2 (pełna paczka) ostrzeżenia ModernFix, anulowane mixiny `asyncparticles` i 13 wpisów `IntegratedWatchdog` (tick > 40 s przy generowaniu obszaru testu w jednym ticku; P1 `-Poptimization` miał ich 14, RT `pack_w1` 1) — bez zmian wobec wcześniejszych przebiegów z paczką.

**BRAMKA DR4 (§4.4 pkt 3, V1-1 b): zielona — DR4-lite zostaje scalone w 1.0.** Ocena 2026-12-04 ok. 11:20 (dzień 3), przed terminem dzień 4 12:00; „Ukończony, gdy” DR4 w wariancie DR4-lite spełnione (`docs/05` „Stan po DR4-lite”). Stop-lista pkt 2 i 3 niepotrzebne; okno W1 z DR4a zostaje bez zmian.

**Runda poprawek i cofnięcia:** brak (bez usterki; żadnego `git revert`, bez powtórek).

**W zamknięciu (INT, etap 2):** `CHANGELOG.md` `[1.0.0]` i `docs/modrinth/description.md` (punkt „Three world types”): równiny, łąki i gaj *Default + Polish Forests* z samotnymi drzewami i kępami drzew moda (wpis zapowiedziany w etapie 1 do wyniku bramki). DP-225 (stare zapisy W1 bez pola `open_trees`) bez wpisu w „Known issues”: świat *Default + Polish Forests* nie istniał w żadnym wydaniu publicznym (0.2.0-alpha.2 go nie ma), więc dotyczy tylko światów wersji rozwojowych (P3-b, `docs/00` I.11).

**Odstępstwa (etap 2):** (1) Przebieg nr 7 (kontrolny W1 w ciszy) nieuruchomiony — opcjonalny w P3, odłożony do przeglądu cz. 2 (noc 4/5); uwaga DR4L-k (zimny JVM, Default „z modem”) do zapisu przy jego wyniku. (2) Swobodna kolejność z C2ME w oknach W1 4–49% kolumn (wiersze swobodnej kolejności tylko raport; P1 z C2ME podobnie, np. `river` 33,7% → 40,9%); kryterium C2ME to teren i okno powierzchni. (3) Etap 2 bez zmian kodu: ostatni commit (dokumentacja, `CHANGELOG`, opis Modrinth) opiera się na pełnym teście kodu `69ee271`.

**Czekanie na grę użytkownika (etap 2):** 0 min (strażnik przed każdym przebiegiem i co 60 s przez cały łańcuch nie wykrył gry; `waits.log` nie powstał); czekanie na sloty innych torów 0 min; `kill-stale-gametest --list` pusty.

**Do sprawdzenia w grze (wieczór gry, CP-1.0-1; z propozycji DR4L):**
1. Nowy świat „Default + Polish Forests”, `/locate biome minecraft:plains`: samotne szerokie drzewa planera (dąb, lipa, brzoza, wierzba) i rzadkie kępy kilku drzew zamiast dębów i brzóz wanilii; na trawie bez runa i mchu moda.
2. `/locate biome minecraft:grove`: smukłe świerki planera na śniegu gaju zamiast świerków wanilii; śnieg i śnieg sypki jak w wanilii.
3. `/locate structure minecraft:village_plains`: wieś na równinie bez drzew w zabudowie i na ulicach.
4. `/polishforests find biome oak_hornbeam_forest`: brzeg grądu przy równinie z płaszczem krzewów, bez wanilijnych dębów; samotne drzewa dalej na równinie.
5. `/locate biome minecraft:meadow`: łąka górska z rzadkimi drzewami planera, czasem duży dąb wanilii z ulem; `/polishforests here` na kępie pokazuje „kępa drzew na otwartym terenie”.

## Stan po partii P5a (2026-12-04, dzień 3; etap 1 INT: scalenie i przygotowanie przebiegów, etap 2: ocena wyników i zamknięcie)

**Baza partii:** `33af49a` (`main` po partii P3). Partia łączy krok WY2 z **przeglądem przed wydaniem cz. 1** (§4.1 dzień 4, §5.1: obszary niezależne od DR4). Bramka DR4 zapadła w P3 (zielona), więc przegląd cz. 1 rusza w dzień 3 zamiast w dzień 4 po 12:00. Zamrożenie zakresu i napisów 2026-12-06 23:00 (V1-d11).

**Scalone** (`git merge --no-ff`, bez konfliktów):

| Krok | Tor | Commit | Propozycja | Co wnosi |
|---|---|---|---|---|
| WY2 (teksty wydania, cz. 2) | WY | `b2b3ce0` | `docs/research/v1/tory/wy/WY2.md` | `CHANGELOG.md` `[1.0.0]`: bez komentarza szkicu WY1, pełna linia *Requires*, sekcja *Compatibility* (R-14), wynik Distant Horizons (R-15) w znanych problemach, z „Changes since 0.2.0-alpha.2” usunięte trzy punkty o rzeczach nowych w 1.0; opis Modrinth: mody przetestowane według R-14, status DH 3.3.2, Iris nieprzetestowany; `docs/02` „Testy zgodności” z wynikami R-14 i R-15 (serwer i Iris niesprawdzone, poprawione trzy typy świata i świat kontroli żab DP-219); w galerii opcjonalny kadr otwartego terenu „Default + Polish Forests” |

Czubek gałęzi `origin/v1/wy` (`8987525`) ma po commicie kroku tylko propozycję; plik propozycji skopiowany na `main` w scaleniu. Krok bez zmian kodu i zasobów gry; sprawdzenia faktów w kodzie opisane w propozycji (`fabric.mod.json`, `release.yml`, 38 biomów, uprawnienia komend, `FrogSpawner.dropsOnUnload`).

**W scaleniu (INT):**
- `runDatagen` i `checkDatagen` (slot heavy, strażnik gry pusty o 11:28; 11:29–11:31): `runDatagen` 4638 plików, 0 zapisanych (0 zmian w `src/main/generated`), `checkDatagen`: 4638 plików bez zmian.
- Migawka rejestru bez zmian (partia bez bloków i przedmiotów; bez `-PwriteRegistrySnapshot`).
- Awk notatek wydania z `release.yml` (sekcja `[1.0.0]`): 45 wierszy, jak w propozycji.
- `python tools/dev/test_plan.py 33af49a --end`: „no tests needed” (same dokumenty). Kod gry i testów identyczny z `69ee271` (pełny `run-tests test` PASS w P3); testy czytają z `docs/` tylko `docs/wycinek/`.
- Dokumenty: `docs/00` I.12 (WY2-a … WY2-c), BRIEF; `docs/04` bez zmian (krok bez wpisów DP); `docs/mapa-testow.md` i `tools/dev/test_plan.py` bez zmian (propozycja ich nie wnosi).

**Przebiegi partii** (kolejka INT, polecenia w `handoff/v1/INT/P5a/runs.md` scratchpadu workflow; strażnik gry przed każdym i co 60 s; zakres przeglądu cz. 1 z §5.1; WY2 nie zamawia gametestów):

| # | Przebieg | Slot | Oczekiwane | Wynik |
|---|---|---|---|---|
| 1 | `tatra` (obie skale) | machine | EXIT 0 (DR1: 43 min); cele `find` znalezione (w tym `tatra_foreland`, `foreland_gorge`), szczyt 2450–2530 m, łaty złotego pliku zgodne z modelem, KF-1 0 kłód wanilii, stawy bez przecieków | **EXIT 0** (2. próba, 44 min; 1. przerwana po 33 min fałszywym alarmem strażnika), 0 `FAIL` w `report.txt`; szczyt 2504,8 m REAL i 2520,1 m GAMEPLAY; `find` `tarn`, `snow_patch`, `tatra_foreland`, `foreland_gorge` znalezione; łaty modelu bez szczytów poza modelem; KF-1 0 kłód wanilii w 7 + 7 próbkach (10,6–15,0 pni na chunk, kosodrzewina 0,7–1,9) |
| 2 | `fauna -Psites=habitats` | machine | EXIT 0 bez `FAIL`; KFA-5 12/12 w paśmie ×20–50 (P2: ×22,6–×44,3) | **EXIT 0** (2. próba, 48 min; 1. przerwana po 4 min, gra użytkownika), 0 `FAIL`; KFA-5 w paśmie ×22,6–×43,0 w 11 z 12 zestawień; wyjątek: świat *Default + Polish Forests*, sarna ×11,3 (raport „few”: 4 zwierzęta na 6,5 ha, bez progu) |
| 3 | `fauna -Psites=sound` | machine | EXIT 0 bez `FAIL` (dopuszczalny tylko DP-219: żaby w grądzie świata W1); żaby w olsach 4–8 (P2: 6/7/4); ptaki tylko raport; pierwszy przebieg po DR4-lite | **EXIT 0**, 26 min, 0 `FAIL`; żaby w olsach 6 / 6 / 4 (GAMEPLAY / REAL / Default), w grądzie 1 / 1 / 1 (bez porażki DP-219); alarm sójki słyszany przez 6 / 12 / 5 zwierząt, bliskie tak, dalekie nie |
| 4 | `habitats` (obie skale) | machine | EXIT 0; BIOMES w budżetach M2-10, gleby 11 miejsc zgodne, mrowiska ok. 0,66–0,68 / ha (norma 0,65 ± 35%) | **EXIT 0** dopiero w 3. przebiegu `p5a_habitats_r3` z `-PtimingsReportOnly` (20 min 41 s). r1 i r2 bez tej flagi: **EXIT 1** na limicie czasu BIOMES (beskids 0,312 ms przy 0,3; lowland 0,218 ms przy 0,2), bez usterki funkcjonalnej. W r3: BIOMES ponad budżetem M2-10 (tylko raport) — REAL lowland 0,216 / 0,169, beskids 0,307 / 0,289, river 0,252 / 0,260 ms; GAMEPLAY 0,231 / 0,308, 0,353 / 0,334, 0,259 / 0,242 ms; mrowiska 0,66 / ha (REAL) i 0,68 / ha (GAMEPLAY) w borach (norma 0,65 ± 35%), zapisane 0,68 i 0,63 (WRITTEN_SHARE 0,66 ± 0,15); gleby zgodne we wszystkich miejscach obu skal; `generator.validate()` i 38 biomów zielone; `release_check` EXIT 0 |
| 5 | `present_day` (obie skale) | machine | EXIT 0; wsie z 5 punktów, w trybie D żadna w lesie, kontrole wsi zielone, tryb po ponownym otwarciu ten sam | **EXIT 0**, 6 min; wsie znalezione w obu trybach (GAMEPLAY: wieś `village_taiga` 360 bloków od startu, leśna wieś w `mixed_pine_forest` 89%), kontrole wsi zielone, `locate` 0–170 ms |
| 6 | `ecotones` (obie skale) | machine | EXIT 0; 7 granic znalezionych w obu skalach (zrzuty bez oceny, G.36) | **EXIT 0**, 7 min; wszystkie granice znalezione w obu skalach, każda z linią kamery (zrzuty bez oceny) |
| 7 | `probes` w 2 zestawach (wanilia z SS, `-Poptimization` z SS) | machine | 2 × EXIT 0 (P5: 6 × EXIT 0) | **2 × EXIT 0** (po ok. 4 min); 6 linii przebiegów (wanilia / Sodium / Nvidium × SS / bez SS), 0 `FAIL` |
| 8 | `ui` + `release_check.py log` | machine | EXIT 0; 0 niedozwolonych wpisów logu; zależność `fabric-api >=0.161.0` bez błędu | **EXIT 0**, 2 min; `fabric-api 0.161.0+26.3` załadowane bez błędu zależności; 0 niedozwolonych wpisów logu |

**Odstępstwa (etap 1):** (1) Scalony commit kroku z listy zlecenia, nie czubek gałęzi (czubek to tylko propozycja, przeniesiona plikiem). (2) Bez pełnego `run-tests test` w P5a (wbrew §5.2 pkt 5): kod gry i testów identyczny z `69ee271` (P3: PASS, 823 testy), a pełny `test` biegnie w przeglądzie cz. 2 (noc 4/5) na commicie RC. (3) Bez RV-7: `release.yml` i `fabric.mod.json` bez zmian od P2 (RV-7 zielone w P2); awk notatek sprawdzony w scaleniu; RV-7 na wersji `1.0.0` w dniu 6 (§4.1). (4) `probes` w 2 z 6 zestawów (kod renderu bez zmian od P5, gdzie przeszło 6 zestawów); `-PnoSeasons` i `-PnoNvidium` poza zakresem. (5) Przegląd cz. 1 w dzień 3, nie w dzień 4 (bramka DR4 już zielona, P3).

**Czekanie na grę użytkownika (etap 1):** 0 min (strażnik pusty przed slotem heavy o 11:28; `kill-stale-gametest --list` i `slot.sh status` puste).

**Ocena (etap 2, kod `3e99295`, czyste drzewo):** 8 z 8 przebiegów przeglądu cz. 1 zielonych funkcjonalnie, bez `git revert` i bez zmian kodu. Jedyna porażka to `habitats` r1 i r2 na limitach czasu BIOMES (M2-10), w różnych miejscach i o mały margines (4–9%). Przyczyna po stronie zlecenia: polecenie w `runs.md` nie miało `-PtimingsReportOnly`, choć maszyna nie była cicha (działał VS Code z serwerem języka Java), a zasady każą tak uruchamiać testy czasowe. Runda poprawek: jedna powtórka `p5a_habitats_r3` z flagą w slocie machine (15:53–16:14) — EXIT 0, reszta testu (`locate`, gleby, mrowiska, ziele wysokie, półka brzegu) zielona. Czasy BIOMES zostają raportem (P5a-c, `docs/00` I.12): koszt generowania w tygodniu 1.0 ocenia bramka kosztu (`costTest` w przeglądzie cz. 2), a kod biomów nie zmienił się od zamknięcia M3.

**Log (`release_check.py log`):** 0 raportów awarii poza zamierzonym zakończeniem `habitats` r1/r2 po asercji (`Minecraft has crashed!` po `FormattedException`), 0 wpisów ERROR moda. EXIT 1 tylko przez wpisy znane: DP-220 `AttachmentChange` (1572 w `fauna -Psites=habitats`, 372 w `sound`), w `probes -Poptimization` ModernFix, anulowane mixiny asyncparticles, refmap entityculling i ostrzeżenia Resolution, w `tatra` jeden nowy łagodny WARN „Failed to deliver packet, sending fallback system_chat” (P5a-d). EXIT 0: `ecotones`, `present_day`, `probes` wanilia, `ui`, `habitats` r3. Linie wyjątków tylko środowisko (Realms SignedJWT, HTTP 401, JNA `Win32Exception`).

**Odstępstwa (etap 2):** (1) `habitats` w 3 przebiegach zamiast 1 (r1, r2 bez `-PtimingsReportOnly`; r3 z flagą); wyniki r1/r2 tylko jako pomiar na niecichej maszynie. (2) `tatra` i `fauna -Psites=habitats` po dwa starty (przerwania strażnika). (3) Strażnik gry (`game.ps1` w scratchpadzie) wziął `java.exe` rozszerzenia VS Code `redhat.java` za grę; dopisane wykluczenie `vscode.extensions` (tylko kopia w scratchpadzie; wzorzec strażnika w zleceniach do poprawki przy następnej partii). (4) Etap 2 bez zmian kodu; ostatni commit (dokumentacja) opiera się na pełnym teście kodu `69ee271` (P3), pełny `test` w przeglądzie cz. 2.

**Cofnięcia:** brak.

**Czekanie na grę użytkownika (etap 2):** 74 min — 59 min (13:09–14:09, War Thunder; `fauna -Psites=habitats` przerwany po 4 min i ponowiony) i 15 min (12:06–12:21, fałszywy alarm: serwer języka Java VS Code; `tatra` przerwany po 33 min). Czas maszyny przeglądu cz. 1 z powtórkami: ok. 4,5 h (11:33–16:14).

**Do sprawdzenia w grze (wieczór gry, CP-1.0-1; z propozycji WY2):**
1. Świat „Polska”: `/polishforests find tatra`, `find tarn`, `find waterfall` — cele istnieją, teleport działa.
2. `/polishforests find anthill` w borze: mrowisko widoczne na skraju albo w luce.
3. Świat „Default + Polish Forests”: drzewa na otwartym terenie, żaby przy wodzie.
4. Konto bez uprawnień operatora: `/polishforests fauna` odmawia.

## Stan po partii P5b (2026-12-04, dzień 3; etap 1 INT: przygotowanie przebiegów, etap 2: ocena wyników, decyzja o rc.1)

**Baza partii:** `5943bf0` (`main` po partii P5a). Partia to **przegląd przed wydaniem cz. 2** (§4.1 noc 4/5, §5.1, §5.2) na commicie RC. **Bez scaleń:** lista kroków partii pusta (żaden tor nie ma nowego kroku „stan: zamknięty”), więc bez propozycji do przeniesienia i bez zamówionych gametestów torów. Kod gry, testów, `build.gradle` i `tools/` identyczny z `69ee271` (P3: pełny `run-tests test` PASS, 823 testy); od P3 zmieniały się tylko dokumenty. Partia gotowa w dzień 3 (16:30), dzień przed planem (P5a i bramka DR4 zamknięte w dzień 3); przebiegi w kolejce INT, pomiary tylko w nocy w ciszy.

**W etapie 1 (INT):**
- `runDatagen` i `checkDatagen` (slot heavy, strażnik gry pusty o 16:23; 16:23–16:25): `runDatagen` 4638 plików, 0 zapisanych; `checkDatagen`: 4638 plików bez zmian.
- Migawka rejestru bez zmian (partia bez bloków i przedmiotów; bez `-PwriteRegistrySnapshot`).
- `python tools/dev/test_plan.py 5943bf0 --end`: „no tests needed” (0 zmienionych plików); przebiegi to zakres przeglądu cz. 2, nie skutek zmian.
- Narzędzia przebiegów w scratchpadzie workflow (`handoff/v1/INT/P5b/`): kopie `guarded.sh`, `logsum.sh`, `game.ps1` (z wykluczeniem `vscode.extensions` z P5a), `kill_gradle.ps1`; nowe: `r13.sh` i `r13_kill.ps1` (R-13: otwarcie starych światów w kliencie deweloperskim z `-Pmod_version=1.0.0-rc.1` przez `--quickPlaySingleplayer`, P5b-a) i `cost_vs_dr0.py` (porównanie `costTest -PstandCostSet=all` z `docs/wycinek/dr0/koszt-bazowy-all.txt`, P5b-b).
- Dokumenty: `docs/00` I.13 (P5b-a … P5b-d), BRIEF (1 linia). `docs/04`, `docs/05`, `docs/mapa-testow.md`, `tools/dev/test_plan.py` bez zmian (brak propozycji).

**Przebiegi partii** (kolejka INT, polecenia w `handoff/v1/INT/P5b/runs.md` scratchpadu workflow; strażnik gry przed każdym i co 60 s; nr 13–15 tylko w nocy w slocie quiet):

| # | Przebieg | Slot | Oczekiwane | Wynik |
|---|---|---|---|---|
| 1 | pełny `tools/dev/run-tests test` | machine | PASS (P3: 823 testy, 0 porażek, 6 pominiętych; ten sam kod) | **PASS**: pierwsze wywołanie 2 s (Gradle `UP-TO-DATE`, te same wejścia co PASS z 11:16), więc dodatkowo `run-tests test --rerun` 33 min 46 s: 823 testy, 0 porażek, 0 błędów, 6 pominiętych, 158 plików wyników |
| 2 | `determinism` bez paczki wobec P3 (`handoff/v1/INT/P3/determinism/plain.txt`) | machine | EXIT 0; „Polska” 72/72 i okna W1: teren i dekoracja 0 różnic (ten sam kod), stała kolejność 0, swobodna ≤ 0,5% | **EXIT 0**, 32 min: „Polska” 72/72 porównań teren i dekoracja identyczne z P3; 4 okna W1 teren identyczny, dekoracja 0/16 384 kolumn; stała kolejność 0; swobodna (limit na blokach): `forest_edge` 0/171 044, `plains` 10/187 858 (0,005%), `meadow` 0/228 705, `grove` 6/204 058 (0,003%) bloków — te same liczby co P3; w kolumnach (raport) 0,01 / 0,07 / 0,00 / 1,83% (P3 0,00 / 0,06 / 0,03 / 0,20%), `river` w „Polsce” 1,29% kolumn i 0 bloków |
| 3 | `determinism -Poptimization` (C2ME) wobec nr 2 | machine | EXIT 0; teren poza znanymi ≤ 16 bloków na obszar, `w1 plains` ok. 10 883 (limit 13 059), okno powierzchni ≤ 32 kolumny | **EXIT 0**, 22 min: `w1 plains` 10 883 bloki (limit 13 059, jak P3), teren poza znanymi ≤ 9 bloków na obszar (limit 16, jak P3), okno powierzchni ≤ 19 kolumn (limit 32, jak P3); 36 wpisów `IntegratedWatchdog` (P3: 39, znane P3-d); 0 ERROR moda |
| 4 | `determinism -PdeterminismSpawnMobs` wobec nr 2 | machine | EXIT 0; bloki jak nr 2, zwierzęta w obu światach stałej kolejności identyczne | **EXIT 0**, 32 min: zwierzęta stałej kolejności identyczne we wszystkich obszarach (np. `oak_hornbeam` 27, `floodplain` 34–41); odwrócona kolejność różna w `oak_hornbeam` i `floodplain` (tylko raport) |
| 5 | karta `slice -Psites=none` + `table.py --compare` karta DR1 `--fail-on-new` | machine | EXIT 0; 11 134 komórki, ✗ 245, 0 nowych i 0 znikłych | **EXIT 0**, 26 min: 11 134 komórki, ✗ 245 = DR1 245, nowe ✗ 0, znikłe 0, zmienione werdykty 0; `table.py` EXIT 0 |
| 6 | `vanilla_forests` | machine | EXIT 0, PASS; liczby jak P3 (drewno wanilii 0 na otwartym terenie, DP-125 ≥ 30) | **EXIT 0**, 3 min, PASS: wiersze raportu (`locate`, miary lasów, drewno wanilii 0 na otwartym terenie) jak P3 poza czasami; liczniki sesji zależne od liczby chunków (972 wobec 969): drzewa 9179 / 9150, DR4-lite planer 128 / 121, pominięte cechy wanilii 791 / 787 |
| 7 | `vegetation` | machine | EXIT 0 bez `FAIL` | **EXIT 0**, 7 min, bez `FAIL` |
| 8 | `caves` | machine | EXIT 0 | **EXIT 0**, 8,5 min, bez `FAIL` |
| 9 | `cave_biomes` | machine | EXIT 0 | **EXIT 0**, 3,5 min |
| 10 | `checkDatagen`, `checkArt`, `checkSound`, `tools/art/lint.py` | heavy | BUILD SUCCESSFUL, lint EXIT 0, drzewo czyste | **EXIT 0**, 3 min: `checkDatagen` 4638 plików bez zmian, `checkArt`, `checkSound`, lint 243 tekstury; drzewo czyste |
| 11 | build RC `build -x test -Pmod_version=1.0.0-rc.1` + `release_check.py jar` | heavy | jar `polishforests-1.0.0-rc.1.jar`, kontrola OK, `gradle.properties` bez zmian | **EXIT 0**, 15 s: `polishforests-1.0.0-rc.1.jar`, `release_check.py jar` OK (5832 wpisy, bez klas i punktów wejścia gametestów, `fabric-api >=0.161.0`); `gradle.properties` bez zmian |
| 12 | R-13: 4 stare światy (2 × dev.38, 2 × alpha.2) w kliencie RC (`r13.sh`) | machine | 4 × wejście gracza, `polishforests 1.0.0-rc.1`, 0 ERROR moda, 0 awarii, bez błędów rejestru | **EXIT 1** (21 min, bez obejść, bez powtórki): 4/4 światy bez wejścia gracza w 300 s, klient żywy; moduł `polishforests 1.0.0-rc.1`, 0 ERROR moda, 0 raportów awarii, linie „registry” to tylko szum OSHI/JNA (Perflib); log kończy się na „Loaded 2108 advancements” (pakiety danych świata wczytane, `session.lock` założony) — najpewniej ekran potwierdzenia → lista wieczoru gry (V1-d15, P5b-f) |
| 13 | (cisza) przebieg kontrolny W1 `performance -Psites=w1 -PtimingsReportOnly` | quiet | linia `W1 control run` z ilorazem (raport, M3-19; zastrzeżenie DR4L-k) | **EXIT 0** (noc 2026-12-08/09, 23:07–23:13, wpis z etapu 1 P6): `w1_plains` 44,1 chunka/s w „Default + Polish Forests” wobec 41,5 w „Default”, iloraz **1,062**; `w1_oak_hornbeam` 40,1 wobec 48,5, iloraz **0,827** (raport bez progu, M3-19; zastrzeżenie DR4L-k); 0 ERROR moda; dwa wcześniejsze starty przerwane przez fałszywy alarm strażnika (P6-c) |
| 14 | (cisza) MSPT `fauna -Psites=mspt -PtimingsReportOnly` | quiet | ≤ 0,05 ms na zwierzę i tick (PD1: 0,008–0,050) | **EXIT 0** (23:14–23:25, `-PtimingsReportOnly`): sarna 0,0163, dzik 0,0169, wiewiórka 0,0070, sójka 0,0123, **żaba 0,0461**, scena mieszana 0,0190 ms na zwierzę i tick (zwierzęta moda 0,0136, żaby 0,0499) — wszystko ≤ 0,05; `release_check` 0 niedozwolonych wpisów, 0 ERROR moda |
| 15 | (cisza) `costTest -PstandCostSet=all` + `cost_vs_dr0.py` | quiet | `VERDICT PASS` (mediana ilorazów miejsc ≤ 1,04, P5b-b) wobec DR0 1,107 ms | **VERDICT PASS** (23:25–23:30): 36 miejsc, mediana ilorazów RC/DR0 **0,978** [0,930–1,339]; wszystkie miejsca RC 1,084 ms wobec DR0 1,107 ms (0,979); jedyny iloraz > 1,10 to `gameplay dwarf_pine_scrub` 1,339 przy 0,083 ms na chunk (kosodrzewina, wartości bezwzględne najmniejsze w zestawie), dopuszczony regułą P5b-b; bez wpisu w „Known issues” |

**Odstępstwa (etap 1):** (1) Partia bez scaleń (lista pusta), więc bez przenoszenia propozycji. (2) Bez `tatra`, `habitats`, `ecotones`, `present_day`, `probes`, `ui`, `fauna -Psites=habitats|sound` — przegląd cz. 1 (P5a) na tym samym kodzie gry. (3) R-13 w kliencie deweloperskim (`runClient`) z wersją RC zamiast w jarze RC w osobnym launcherze: te same źródła co jar nr 11, bez Modrinth App i bez pobierania (P5b-a). (4) MSPT i kontrolny W1 zawsze z `-PtimingsReportOnly` (budżet ocenia etap 2 z liczb; P5b-c). (5) Paczki `.mrpack` rc.1 nie buduje łańcuch przebiegów: robi ją krok pack po etapie 2 z `-Pmod_version=1.0.0-rc.1` tylko w poleceniu budowy (bez commitu `gradle.properties`).

**Czekanie na grę użytkownika (etap 1):** 0 min (strażnik pusty o 16:23; `kill-stale-gametest --list` i `slot.sh status` puste).

**Reguła rc.1 (§4.1) i znane problemy (propozycja dla WY):** rc.1 powstaje z tego, co przejdzie w P5b. Blokujące: różnica w nr 2 wobec P3 (determinizm przy tym samym kodzie), porażka pełnego `test` poza środowiskiem, błąd rejestru albo awaria przy otwarciu starego świata w nr 12. Nieblokujące (do „Known issues” `CHANGELOG.md` `[1.0.0]` i opisu Modrinth, jeśli wystąpią): R-13 niezautomatyzowane dla świata (punkt wieczoru gry), `costTest` z werdyktem `REPORT` (norma „na progu”, ZP-3), MSPT żaby ponad 0,05 w raporcie, nowe ✗ karty przy identycznym świecie.

**Ocena (etap 2, kod `1d28a51`, czyste drzewo; przebiegi 16:26–19:45 jednym łańcuchem pod strażnikiem gry, wyniki w `handoff/v1/INT/P5b/results.md`, ocena 19:50):** 11 z 12 przebiegów dziennych zgodnych z oczekiwaniami, bez usterki kodu, bez rundy poprawek i bez `git revert`. Determinizm przy tym samym kodzie potwierdzony: nr 2 identyczny z P3 w terenie i dekoracji wszystkich 72 porównań „Polski” i 4 okien W1. Zgłoszone przez uruchamiacz odchylenie swobodnej kolejności w `grove` (1,83% kolumn wobec 0,20% w P3) nie jest odchyleniem: limit 0,5% w `DeterminismClientGameTest` (`FREE_ORDER_TOLERANCE_PLAIN`) dotyczy bloków niepowietrznych okna, a tych różni się 6 z 204 058 (0,003%), dokładnie jak w P3 (te same rodzaje: `snow/short_grass`, `grass_block`); procent kolumn to raport zależny od kolejności wątków (P5b-e). Karta norm, `vanilla_forests`, jaskinie, kontrole zasobów i jar RC zielone. **R-13 (nr 12)** nie otworzył żadnego świata automatycznie, ale bez sygnału blokującego (0 awarii, 0 ERROR moda, 0 błędów rejestru; pakiety danych każdego świata wczytane) — według P5b-a i V1-d15 punkt przechodzi na listę wieczoru gry. Pomiary w ciszy (nr 13–15) czekają na noc 4/5.

**Decyzja rc.1:** reguła rc.1 spełniona — brak różnic w nr 2, pełny `test` PASS (823), brak błędu rejestru i awarii w nr 12. **Commit RC = `1d28a51`** (kod gry jak `69ee271`); ten commit etapu 2 zmienia tylko dokumenty. Paczkę `1.0.0-rc.1` (jar i `.mrpack`) buduje krok pack (`./gradlew build -x test -Pmod_version=1.0.0-rc.1`, `python tools/build_mrpack.py`, `release_check.py jar`), bez commitu `gradle.properties`; nic nie jest publikowane.

**Znane problemy (propozycja dla WY do „Known issues” `CHANGELOG.md` `[1.0.0]` i opisu Modrinth):** na dziś żaden punkt z listy nieblokujących nie potwierdził się jako problem moda — R-13 to brak automatyzacji, nie usterka (wpis tylko, jeśli wieczór gry pokaże kłopot ze starym światem). `costTest` (werdykt `REPORT`) i MSPT żaby dochodzą po nocy 4/5.

**Log (`release_check.py log`):** 0 raportów awarii we wszystkich przebiegach, 0 wpisów ERROR moda. EXIT 1 w nr 2, 3, 4 i 6 tylko przez znane wpisy (DP-220 `AttachmentChange`, ModernFix, `IntegratedWatchdog` z paczką); linie wyjątków tylko środowisko (Realms SignedJWT, HTTP 401, JNA `Win32Exception`, OSHI Perflib).

**Odstępstwa (etap 2):** (1) Pełny test drugi raz z `--rerun` (pierwsze wywołanie zwróciło PASS z pamięci Gradle `UP-TO-DATE` w 2 s); wynik oceniany z przebiegu `--rerun`. (2) R-13 bez powtórki i bez obejść (P5b-a): przyczyna nieustalona, najpewniej ekran potwierdzenia po wczytaniu danych świata (P5b-f). (3) Nr 13–15 nieuruchomione w etapie 2 (łańcuch skończył się o 19:47, pomiary tylko 23–8 w slocie quiet): zostają w kolejce INT na noc 4/5 według `runs.md`; przy braku ciszy do 07:30 raport z `-PtimingsReportOnly`, werdykt kosztu w nocy 5/6 (P5b-d, P5b-g). (4) Liczniki sesji `vanilla_forests` (drzewa, DR4-lite) nieporównywane wprost z P3 — zależą od liczby chunków sesji; wiersze raportu niezależne od sesji identyczne.

**Cofnięcia:** brak.

**Czekanie na grę użytkownika (etap 2):** 0 min (`waits.log` pusty, bez przerwań; łańcuch 16:26–19:45). Etap 2 bez przebiegów Gradle.

**Do sprawdzenia w grze (wieczór gry, CP-1.0-1; z P5b):**
1. R-13 ręcznie: własny stary świat (paczka dev albo `0.2.0-alpha.2`) otwarty w rc.1 — jeśli pojawi się ekran potwierdzenia (np. ustawienia eksperymentalne albo kopia zapasowa), zanotuj jego treść i przejdź dalej; gra wchodzi do świata, lasy i bloki moda na miejscu, `/polishforests here` działa.
2. W rc.1 `/polishforests list` i `/polishforests find biome oak_hornbeam_forest`: teleport działa, w menu modów wersja `1.0.0-rc.1`.

**Pomiary w ciszy nr 13–15 (dopisane w etapie 1 partii P6):** biegi nocy 2026-12-08/09 (kod `f7b0ecb` = kod RC `1d28a51`, slot quiet, 23:01–23:30) — wyniki w tabeli wyżej, logi w `handoff/v1/INT/P5b/` (`night.log`, `p5b_perf_w1*`, `p5b_mspt*`, `p5b_cost_vs_dr0.txt`). MSPT wszystkich zwierząt w budżecie 0,05 ms (żaba 0,046), bramka kosztu RC wobec DR0 **PASS** (mediana 0,978), więc bez wpisu w „Known issues” (`CHANGELOG.md` `[1.0.0]`). Zastrzeżenie: w tym czasie działała druga praca (testy Rust w worktree `.claude/worktrees/…`); strażnik zatrzymał przez nią kontrolny W1 dwa razy na 1–2 min (fałszywy alarm, P6-c), ale równoległy proces mógł lekko podbić czasy — wszystkie trzy wyniki to raport albo PASS z zapasem.

## Stan po partii P6 (2026-12-08/09, noc dnia 6/7; etap 1 INT: scalenie i przygotowanie przebiegów, etap 2: ocena wyników, decyzja o rc.2)

**Baza partii:** `f7b0ecb` (`main` po P5b i uwagach z wieczoru gry, `docs/00` I.14). Partia to **runda poprawek rc.2** po wieczorze gry na `1.0.0-rc.1` (decyzja użytkownika: 1.0 teraz, CP1-b w 1.1). Etap 1 ruszył dopiero po nocnych biegach P5b nr 13–15 (23:30), żeby nie zmieniać drzewa roboczego pod pomiarem w ciszy.

**Scalone** (`git merge --no-ff`, w kolejności zlecenia, wszystkie propozycje „stan: zamknięty”, bez konfliktów — kroki nie dzielą plików):

| Krok | Tor | Commit | Co wnosi | Propozycja |
|---|---|---|---|---|
| F1 | HG | `9c63d81` | **CP1-c:** zakładka trybu kreatywnego `polishforests:polishforests` („Polish Forests”, ikona sadzonki sosny) ze wszystkimi przedmiotami moda, w porządku rodzin (drewno gatunek po gatunku, pnie, liście, sadzonki, runo, mchy, gleby, mrowisko, skały Tatr, jaja spawnu); wpisy w zakładkach wanilii bez zmian (FA7-f). **DP-220:** klimat kolumn synchronizowany tylko dla chunka, który holder wysyła (`ColumnClimateSync.clientHasChunk`), więc zmiana przy przeniesieniu z proto-chunka nie trafia do klienta bez chunka; format zapisu i pakietu bez zmian | `docs/research/v1/tory/hg/F1.md` |
| F2 | W1 | `c3a5264` | **CP1-d:** leżące martwe drewno leży na gruncie — `DeadwoodPlan.fit` biegnie tylko po kolumnach z gruntem tuż pod podstawą (`MIN_RESTING` 1,0, `MAX_GAP_RUN` 0), bloki „leżące” (pień, konary płasko, pęd korzeni, nasada wykrotu) tylko nad gruntem kolumny, a przy zapisie blok leżący tylko nad blokiem, który go podpiera (`DeadwoodFeature.supports`); łańcuch ucinany na pierwszym niepodpartym bloku. Gametest `slice -Psites=deadwood` w torze: bloki `resting` REAL 10 811, GAMEPLAY 9 677, **niepodparte 0**. Świat zmieniony tylko w martwym drewnie i jego otoczeniu (nowe chunki) | `docs/research/v1/tory/w1/F2.md` |
| F3 | WY | `9da4d80` | **CP1-e:** Snow Under Trees 1.7 (`FAIO7HK2`) i Forge Config API Port 26.3.1 w paczce (`tools/build_mrpack.py`, wymagane); hak `SnowUnderTreesSnowMixin` (`@Pseudo`, `require = 0`, tylko przy wczytanym SUT) nie pozwala SUT zastąpić śniegiem bloku moda (runo przeżywa zimę); `fabric.mod.json` „suggests”. Wersja 1.7, bo 1.7.1 wymaga Serene Seasons ≥ 26.1.2.0.11 (w paczce 26.1.2.0.7). **CP1-a:** dziury przy dużym zasięgu to wyrzucanie regionów przez Nvidium przy pełnym budżecie VRAM — znany problem z zaleceniem zasięgu 12–24 + DH (CHANGELOG, opis Modrinth, README); Nvidium zostaje w paczce | `docs/research/v1/tory/wy/F3.md` |

**W etapie 1 (INT):**
- `runDatagen` i `checkDatagen` (slot heavy, strażnik gry pusty o 23:31): +1 klucz `itemGroup.polishforests` w `en_us.json` i `pl_pl.json` (2 pliki zapisane); `checkDatagen`: 4638 plików bez zmian.
- **Migawka rejestru bez zmian** (bez `-PwriteRegistrySnapshot`): zakładka nie trafia do zapisu świata, więc `RegistrySnapshot` jej nie wypisuje (F1-a); `RegistrySnapshotTest` zielony. Zlecenie przewidywało dopis zakładki — odstępstwo (1).
- Wybrane klasy JUnit (slot light, `-PtestForks=1`): `ModCreativeTabTest`, `ColumnClimateSyncTest`, `SnowUnderTreesCompatTest`, `DeadwoodPlanTest`, `RegistrySnapshotTest`, `LanguageParityTest`, `MixinTargetsTest`, `VanillaClimateTest` — 45 testów, 0 porażek.
- Gametesty INT do zamówień torów: nowy `slice -Psites=snow_under_trees` (`SnowUnderTreesSamples`: dwie działki GAMEPLAY, zima Serene Seasons i deszcz, liczby bloków bez zrzutów — śnieg pod koronami moda, 0 bloków moda zamienionych w śnieg, hak SUT odmówił; potem późna wiosna jako raport) i linia zakładki w `ui` (`[ui] creative tab …: registered, title …, N items`). `-PfullPack` w `build.gradle` dodaje Snow Under Trees 1.7 i Forge Config API Port (zamówienie F3; Gradle rozwiązuje oba wpisy).
- `docs/mapa-testow.md` pkt 12b i `tools/dev/test_plan.py`: katalog `item/` (obszary `blocks`, `ui`), `ColumnClimateSyncTest` w `vanilla_world`, nowe obszary `deadwood` (`DeadwoodPlanTest`, `slice -Psites=deadwood`) i `snow_under_trees` (`SnowUnderTreesCompatTest`, `slice -Psites=snow_under_trees` z całą paczką).
- Dokumenty: `docs/00` I.15–I.18 (drobne wybory F1, F2, F3 i INT), `docs/04` DP-220 zamknięty, BRIEF (1 linia). `docs/05` bez zmian (partia nie dotyczy DR4-lite).
- Pomiary w ciszy P5b nr 13–15 dopisane do tabeli „Stan po partii P5b” (wyżej).

**Przebiegi partii** (kolejka INT, polecenia w `handoff/v1/INT/P6/runs.md` scratchpadu workflow; strażnik gry przed każdym i co 60 s):

| # | Przebieg | Slot | Oczekiwane | Wynik |
|---|---|---|---|---|
| 1 | pełny `tools/dev/run-tests test` | machine | PASS (ok. 833 testy: P5b 823 + 10 nowych) | **PASS**, 33 min 35 s (pierwsze wywołanie bez `UP-TO-DATE`, bez `--rerun`): **832 testy**, 0 porażek, 6 pominiętych = P5b 823 + 9 nowych `@Test` z F1–F3 (oczekiwane „ok. 833” było przybliżeniem) |
| 2 | `determinism` bez paczki wobec P5b, `-PdeterminismStepZones` (KF-3) | machine | EXIT 0; teren „Polski” 72/72 i 4 okien W1 identyczny; dekoracja różna tylko w lasach, ich pasach i zasięgu (`elsewhere 0`, w oknach W1 `.` = 0); w obrębie budowy stała kolejność 0, swobodna ≤ 0,5% bloków; nowa referencja 1.0 z opisem | **EXIT 0**, 32 min: teren „Polski” 72/72 porównań i 4 okien W1 identyczny z P5b; dekoracja różna tylko w lasach i ich pasie (np. `natural` 13: 27 z 12 925 kolumn, `present_day` 4: 15 z 15 706 w lasach i 1 z 678 w pasie, pas lasów wycinka do 20 z 8 404), `elsewhere 0` we wszystkich obszarach, w oknach W1 0; w obrębie budowy stała kolejność 0 wszędzie, swobodna w `plains` 10 z 187 855 bloków (0,005%), reszta 0; nowa referencja 1.0: `handoff/v1/INT/P6/determinism/plain.txt` (P6-f) |
| 3 | `slice -Psites=deadwood` (F2) | machine | EXIT 0; `resting blocks in the world N, unsupported 0` w obu skalach, `no air 100.0%`, 0 nad wodą i ścieżką | **EXIT 0**, 12 min: REAL — LOG 964, SNAG 467, BROKEN 267, WINDTHROW 141; leżące 1310, całą długością na gruncie 100,0%, bloki leżące 10 797 bez powietrza 100,0%, nad wodą i ścieżką 0; **`resting` 10 868, niepodparte 0**. GAMEPLAY — LOG 865, SNAG 430, BROKEN 243, WINDTHROW 134; leżące 1205 (100,0%); **`resting` 9 700, niepodparte 0** (tor: 10 811 / 9 677 na `5198841`) |
| 4 | `ui` | machine | EXIT 0; linia zakładki (zarejestrowana, tytuł, N > 0); 0 wpisów DP-220 | **EXIT 0**, 2 min: `creative tab polishforests:polishforests: registered, title "Polish Forests", 433 items`; „unknown target” 0 |
| 5 | `vanilla_forests` | machine | EXIT 0, PASS; 0 wpisów DP-220 (było 13); śnieg i lód klimatu kolumn jak P5b | **EXIT 0**, PASS, 3 min: „unknown target” **0** (rc.1: 13 w gametescie, 4049 u użytkownika); śnieg klienta i serwera zgodny (różnica 0), sondy zamarzania poprawne; DR4-lite 150 drzew planera w sesji |
| 6 | cała paczka + Snow Under Trees: `slice -Psites=snow_under_trees -Poptimization -PtreeFelling=fallingtree -PfullPack` (jak R-14, zima) | machine | EXIT 0; `snowundertrees 1.7` w logu, 0 ERROR moda i SUT, 0 `NoSuchFieldError`; śnieg pod koronami > 0, bloki moda zamienione w śnieg 0, hak odmówił > 0 | **EXIT 0**, 10 min, 130 modów: `snowundertrees 1.7`, `forgeconfigapiport 26.3.1`, `sereneseasons 26.1.2.0.7`; 0 ERROR moda, 0 `NoSuchFieldError`/`NoSuchMethodError`, 0 raportów awarii. Po 120 s deszczu w `mid_winter`: `oak_hornbeam` śnieg pod koronami **251** (29,7% miejsc pod koronami), `fresh_pine` **67** (3,1%), bloki moda zamienione w śnieg **0** w obu; hak odmówił 273 909 razy (roślin moda w miejscach 2011). Po 60 s `late_spring` (raport): 149 / 45 |
| 7 | `checkDatagen`, `checkArt` | heavy | BUILD SUCCESSFUL, drzewo czyste | **EXIT 0**, 3 min: `checkDatagen` 4638 plików bez zmian (0 zapisanych), `checkArt` OK, drzewo czyste |
| 8 | RV-7 na `1.0.0`: `fastTest build -x test -PtestForks=2 -Pmod_version=1.0.0`, `release_check.py jar`, awk `[1.0.0]` | heavy | BUILD SUCCESSFUL; jar 1.0.0 bez gametestów, `snowundertrees` w „suggests”; notatki niepuste z SUT i CP1-a | **EXIT 0**, 23 min: `fastTest` zielony; `polishforests-1.0.0.jar`, `release_check.py jar` OK (bez klas gametestów, `fabric-api >=0.161.0`, `snowundertrees` w „suggests”); notatki `[1.0.0]` 48 linii z Snow Under Trees i zaleceniem zasięgu (Nvidium, CP1-a) |
| 9 | (opcjonalny) karta norm `slice -Psites=none` wobec DR1 | machine | ✗ 245; nowe ✗ tylko w wierszach martwego drewna jako raport | **EXIT 0**, 27 min (uruchomiony): 11 134 komórki, ✗ 245 = DR1 245, nowe ✗ 0, znikłe 0; `table.py` EXIT 0 |

**Odstępstwa (etap 1):** (1) Migawka rejestru nieprzegenerowana — zakładka nie jest w zapisie świata (F1-a), test zielony bez zmian. (2) Zestaw przebiegów to zakres zlecenia i zamówienia torów, nie pełne `test_plan.py f7b0ecb --end`: mapa wybiera prawie wszystko przez 1 linię rejestracji w `PolishForests.java` (nieznany plik); bez `tatra`, jaskiń, fauny, dźwięków, `probes`, C2ME i pomiarów (P6-b). (3) `determinism` z `-PdeterminismStepZones` zamiast dokładnego porównania: F2 zmienia martwe drewno we wszystkich lasach, więc dokładne porównanie z P5b musiałoby paść; KF-3 pilnuje, że dekoracja zmienia się tylko w lasach, a teren nigdzie (P6-a). Bloków różnic między budowami nie porównujemy (referencja P5b ma tylko hasze kolumn); rodzaje bloków różnic w obrębie budowy daje `plain_window_diff.txt`. (4) Gametest Snow Under Trees napisał INT (zamówienie F3, pkt 2), bo tor WY nie ma gametestów świata.

**Czekanie na grę użytkownika (etap 1):** 0 min (strażnik pusty o 23:31; przed etapem 1 ok. 16 min czekania na koniec nocnych biegów P5b w slocie quiet, bez czekania na grę).

**Ocena (etap 2, kod `613ace9`, czyste drzewo; przebiegi 23:40–02:11 jednym łańcuchem pod strażnikiem gry, wyniki w `handoff/v1/INT/P6/results.md`, ocena 02:15):** 9 z 9 przebiegów zgodnych z oczekiwaniami, bez usterki kodu, bez rundy poprawek i bez `git revert`. Wszystkie trzy kroki weszły:
- **F1 (CP1-c, DP-220):** zakładka zarejestrowana z 433 przedmiotami; ostrzeżenie „Received attachment change for unknown target!” zniknęło z `vanilla_forests`, `ui` i całego łańcucha (0 wpisów; w rc.1 13 w gametescie). Kontrola logów (`release_check.py log`) bez nieoczekiwanych wpisów w nr 2–5 i 9.
- **F2 (CP1-d):** w świecie 0 niepodpartych bloków leżącego drewna w obu skalach (10 868 i 9 700 bloków `resting`), 100% leżących obiektów na gruncie całą długością. Liczby obiektów o ok. 0,2–0,5% inne niż w torze (`5198841` wobec scalonego `c3a5264`, sesja wczytuje inne chunki) — bez znaczenia. Determinizm (nr 2): teren nigdzie się nie zmienił, dekoracja tylko w lasach i pasie (martwe drewno), `elsewhere 0`; w obrębie budowy powtarzalny.
- **F3 (CP1-e, CP1-a):** cała paczka ze Snow Under Trees startuje i wczytuje świat, śnieg pod koronami moda pada (251 i 67 bloków), żaden blok moda nie zamienił się w śnieg, hak działa. Mały udział w borze (3,1%) to skutek F3-b: w gęstej borówce i mchu moda SUT nie kładzie śniegu, tylko na gołej ziemi między roślinami (P6-g). `release_check` z paczką EXIT 1 tylko przez wpisy modów paczki (asyncparticles, ModernFix, Sodium, rrls, dynamic_fps; jak R-14), 0 wpisów moda i SUT.
- Karta norm bez nowych ✗ (martwe drewno nie przesunęło żadnej normy); `checkDatagen`, `checkArt` i RV-7 na `1.0.0` zielone.

**Decyzja rc.2:** reguła z §4.1 i zlecenia spełniona — pełny `test` PASS (832), determinizm terenu bez różnic, brak błędu rejestru i awarii, wszystkie kroki F1–F3 zamknięte. **Commit rc.2 = commit etapu 2 partii P6** (ten wpis; kod gry identyczny z `613ace9`, etap 2 zmienia tylko dokumenty). Paczkę `1.0.0-rc.2` (jar i `.mrpack` z Snow Under Trees 1.7 i Forge Config API Port) buduje krok pack (`./gradlew build -x test -Pmod_version=1.0.0-rc.2`, `python tools/build_mrpack.py`, `release_check.py jar`) bez commitu `gradle.properties`; nic nie jest publikowane. **R-13 bez powtórki:** F1–F3 nie zmieniają formatu zapisu, pakietów ani rejestru (migawka bez zmian, zakładka poza zapisem świata), a V1-d15 każe powtarzać R-13 tylko przy poprawkach zapisu lub rejestru (P6-h).

**Znane problemy (stan po P6, `CHANGELOG.md` `[1.0.0]` i opis Modrinth z F3):** CP1-a — dziury w terenie przy bardzo dużym zasięgu z Nvidium (zalecenie: 12–24 chunki + Distant Horizons, Nvidium wyłączyć powyżej 32). Bez nowych wpisów z P6. CP1-b (drzewa moda w pozostałych biomach wanilii) — pierwszy krok 1.1 (`docs/00` I.14), nie znany problem 1.0.

**Odstępstwa (etap 2):** (1) Karta norm (opcjonalna nr 9) uruchomiona — łańcuch skończył się o 02:11, przed świtem; wynik bez nowych ✗. (2) Licznik testów `fastTest` z nr 8 (1372) nieoceniany — uruchamiacz liczył katalogi wyników podwójnie; liczy się nr 1 (832, JUnit XML). (3) Późna wiosna w nr 6 to tylko raport: po 60 s część śniegu jeszcze leży (149 / 45), topnienie zależy od losowych ticków Serene Seasons; punkt na liście gry (nr 6). (4) Etap 2 bez przebiegów Gradle (wszystko z łańcucha etapu 1).

**Cofnięcia:** brak.

**Czekanie na grę użytkownika (etap 2):** 0 min (strażnik pusty przed każdym przebiegiem, `waits.log` nie powstał, bez przerwań; łańcuch 23:40–02:11). Łącznie w partii P6: 0 min czekania na grę (plus ok. 16 min w etapie 1 na koniec nocnych pomiarów P5b).

**Do sprawdzenia w grze (rc.2, krótkie sprawdzenie przed wydaniem; z propozycji F1–F3):**
1. Tryb kreatywny, ekwipunek: zakładka „Polish Forests” (ikona sadzonki sosny) — drewno gatunek po gatunku, potem pnie, liście, sadzonki, runo, mchy, gleby, mrowisko, skały Tatr i jaja spawnu; te same przedmioty nadal w zakładkach wanilii.
2. Świat „Default + Polish Forests”, zasięg 32 chunki, `/polishforests find biome oak_hornbeam_forest` i kilka teleportów dalej: w `logs/latest.log` brak „Received attachment change for unknown target!”; zimą (albo w chłodnym miejscu podczas opadów) śnieg i deszcz jak w rc.1.
3. `/polishforests find biome oak_hornbeam_forest` (las naturalny) i `/polishforests find biome lowland_beech_forest` (pagórki): kłody i wykroty na zboczach i przy dołkach leżą całą długością na ziemi, żaden blok kłody ani płaskiego konara nie wisi nad niższym gruntem; na krawędzi kłoda kończy się przed spadkiem. Uwaga: cienki pień leżący jest rysowany na środku bloku, więc pod cienką kłodą zostaje kilka pikseli przerwy (styl cienkich pni; zgłoś, jeśli to nadal wygląda na „wiszenie”).
4. `/polishforests find biome fresh_pine_forest` i `/polishforests find biome montane_spruce_forest`: wykroty świerków — talerz z korzeniami nad dołem, pień leży na gruncie za talerzem.
5. Paczka rc.2: w menu modów `Snow Under Trees 1.7` i `Forge Config API Port`; gra startuje, świat się wczytuje.
6. Zima: `/polishforests find biome fresh_pine_forest`, `/season set mid_winter`, `/weather rain` (kilka minut albo `/gamerule random_tick_speed 100`): pod koronami sosen śnieg na ziemi i mchu; kępy borówki i ściółka zostają. Wiosną (`/season set early_spring`) śnieg znika, runo na miejscu.
7. Zasięg rysowania 16–24 + Distant Horizons: bez dziur w terenie; z Nvidium przy 56 chunkach dziury mogą wrócić (znany problem CP1-a).
