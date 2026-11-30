# M3 „Drzewa całej Polski”: plan „najpierw gra” (projekt, 2026-11-30)

Perspektywa: **największa widoczna zmiana dla gracza na każdy dzień pracy**. Najpierw drzewa w lasach i krajobrazach, które gracz widzi najczęściej, potem reszta albo w wersji uproszczonej. Projekt jest jednym z trzech projektów M3 (`docs/00` G.81); sędziowie porównają go z projektami „wierność przyrodnicza” i „fundamenty techniczne”, a plan wykonawczy powstanie w `docs/05-m3-drzewa.md`. Repozytorium bez zmian.

Źródła: raporty M3 (**R-eko** = `docs/research/m3/research-ekologia.md`, **R-tech** = `research-technika.md`, **R-wyd** = `research-wydajnosc-gra.md`), `docs/BRIEF.md`, `docs/01` §8, `docs/04` §0–§2, §6 i kroki F (KF-1 … KF-7), `docs/00` G.36, G.37, G.78, G.81. Oznaczenia: **[Ź]** liczba ze źródła z odsyłaczem, **[S]** szacunek, **M3-x** decyzja, **DR-x** krok, **KD-x** kryterium ukończenia kroku, **CP-M3-x** punkt kontrolny.

---

## 0. Teza

Po wycinku wszystkie 18 lasów moda ma drzewa planera, a zastępstw M2 nie ma nigdzie [Ź R-eko §0 pkt 1; `docs/04` „Stan po F7”]. M3 nie „przepina palet”. Z perspektywy gracza zostają cztery widoczne luki, w tej kolejności:

1. **Las gospodarczy wygląda wszędzie tak samo.** Domyślny świat (tryb N) to w ok. 99% lądu las, a grąd, las mieszany, bór świeży i bór mieszany zajmują ok. 3/4 lądu [Ź R-wyd §3.1]. Ok. 85% wydzieleń jest gospodarczych (suwak D9, oba tryby) [Ź R-eko §0 pkt 2], ale nie ma w nich zrębów, upraw w rzędach, młodników ani drzewostanów brzozowych. Mozaika wydzieleń różnych wieków i składów to obraz „polskiego lasu”, który gracz rozpozna od razu.
2. **Kolory pór roku w najczęstszych lasach.** Złoty jesienią modrzew jest gotowy (bloki, drewno, sadzonki z TT4), ale rośnie tylko w Tatrach (`SpeciesRanges.TATRA_ONLY`) [Ź R-eko §1.3]. Osika (czerwona jesienią), czereśnia i grusza (kwitnące wiosną) dają duży efekt za mały koszt.
3. **Świat „Default + Polish Forests” (W1).** Obok lasów moda stoją dęby i brzozy wanilii w biomach nieleśnych, a 11 z 18 lasów moda nie występuje w W1 [Ź R-tech §1.12, §3]. Użytkownik sam o ten świat prosił (G.36 U-3).
4. **Pola trybu D bez drzewa.** Pola to ok. 48% lądu trybu D i nie mają żadnej reguły drzew [Ź R-wyd §3.1; R-eko §1.2]. Samotna grusza na miedzy i wierzby głowiaste przy rowach to tani i bardzo widoczny zysk.

Lasy regionalne, rzadkie gatunki, drzewa pomnikowe i pnie 2 × 2 są później albo w opcjach.

**Ograniczenie, które kształtuje kolejność:** norma lasu jest na progu (trzy miejsca ok. 0,69–0,71 × M2 w czterech pomiarach) [Ź R-wyd §1.2], a +1 ms na chunk to ok. −0,03 normy [S R-wyd §1.7]. Najczęściej widziane lasy są tymi samymi, w których mierzymy normę. Dlatego kroki w tych lasach mają być **kosztowo obojętne**: zręby i uprawy (tanie, mało liści) równoważą młodniki, nowe gatunki mają kształty istniejących archetypów. Każdy krok drzewostanu przechodzi bramkę `StandCostTest`, a optymalizacja OP3 czeka jako krok rezerwowy (M3-4).

**Technika tylko tyle, ile trzeba grze.** Nowy format kodu siedliska (32 bity zajęte) i `ForestBlend` ponad 31 lasów [Ź R-tech §1.5, §1.13] nie są potrzebne: plan używa 3 z 7 wolnych miejsc `Association` i nowego pola składu wydzielenia w `ForestStandMap` (czysta funkcja ziarna, bez zapisu). Tani krok DR0 daje test kompletności i bramkę kosztu.

## 1. Zakres

| Wchodzi | Uwagi |
|---|---|
| Mozaika lasu gospodarczego: typy składu wydzieleń (brzeziny; w trybie D sośniny na siedliskach lasowych i świerczyny sadzone), modrzew poza Tatrami | DR1, wszystkie lasy z wydzieleniami gospodarczymi |
| Klasa wieku I i zręby: uprawy w rzędach, młodniki, zręby z pniakami i biogrupami | DR3 |
| Nowe gatunki: osika, dąb bezszypułkowy, grusza polna, czereśnia, topola biała, klon polny (6) | DR2, DR5, DR7; drewno według M3-6 |
| Karta norm BMśw i LMśw (dziś brak kolumn) [Ź R-eko §0 pkt 3] | DR2 |
| W1: wszystkie lasy moda i drzewa planera w nieleśnych biomach wanilii | DR4 (M3-5) |
| Tryb D: samotne drzewa na polach, kępy śródpolne (same drzewa), wierzby głowiaste (forma `POLLARD`), drzewa torfowisk i wrzosowisk | DR5 (M3-7) |
| Kwitnienie gruszy i czereśni w kliencie (bez stanu bloku) | DR5 |
| Zespoły regionalne: puszcze NE ze świerkiem, kwaśne dąbrowy, grąd zboczowy | DR6, DR7 |
| Pomiar: bramki kosztu, A/B ×2 w dwóch sesjach (G.78), nowe miejsca jako raport | §5 |
| Opcje po CP-M3-1: drzewa pomnikowe z pniem 2 × 2 (DR8), rzadkie gatunki (DR9) | odcinane jako pierwsze |

| Nie wchodzi | Dokąd |
|---|---|
| podszyt, runo zrębów (trzcinnik, malina, wierzbówka), krzewy kęp śródpolnych (głóg, tarnina), bluszcz, owoce drzew (szyszki limby, jarząb, jabłka) | M4 |
| lasy Sudetów, Bieszczad, Pienin, Jury, torfowiska górskie, formy na zapas (krzywulec, sosna drzewokosa) | M5 |
| aleje przydrożne, sady i zieleń wsi, płoty upraw, linie oddziałowe | M5 / M8 |
| gatunki obce (daglezja, dąb czerwony, robinia, wejmutka, sosna czarna) | M8 |
| dynamika lasu (wzrost upraw w czasie, sukcesja, wiatrołomy) | M8 |
| nowy format kodu siedliska (T1), `ForestBlend` ponad 31 lasów (T2), tabele `ForestProfile` i `SpeciesShape` w JSON | gdy zabraknie miejsc (M5) |
| fauna nowych gatunków | M6, M7 |

## 2. Decyzje dla użytkownika

Decyzje „do CP-M3-0” trzeba rozstrzygnąć przed startem. Pozostałe przechodzą domyślnie z rekomendacją („domyślne, do potwierdzenia”, zasada CP-A).

| # | Pytanie | Warianty (koszt) | Rekomendacja |
|---|---|---|---|
| **M3-1** (do CP-M3-0) | Zakres i kolejność | (a) **ten plan**: rdzeń DR0–DR7 i DR10, 16–20 dni pracy agentów, kalendarzowo 11–18 dni bez rezerwy; DR8 i DR9 jako opcje po CP-M3-1; (b) wąski: DR0, DR1, DR3, DR4, DR5 bez nowych gatunków, DR10: 9–12 dni pracy; (c) szeroki: do tego T1, T2, pnie 2 × 2 i lasy M5 w rdzeniu: 28–45 dni [S R-wyd §4.3] | **(a)**. Pierwsze cztery kroki gry (DR1–DR4) zmieniają ok. 3/4 lądu domyślnego świata i cały W1 w ok. 8–10 dni pracy |
| **M3-2** (do CP-M3-0) | Zręby, uprawy i młodniki w trybie N | (a) **w obu trybach według suwaka D9**, jak PW-2 (a); (b) tylko w trybie D, w N jak dziś; (c) w N rzadziej (zręby 1%, uprawy 2%) | **(a)**. Domyślny świat ma pokazać typowy polski las (argument PW-2). Koszt ten sam |
| **M3-3** (do CP-M3-0) | Nowe chunki starych światów | Kroki DR1–DR7 zmieniają drzewa w nowych chunkach (teren bez zmian), więc między starymi a nowymi chunkami będzie szew drzewostanu. (a) **przyjąć i opisać w liście „Do sprawdzenia”** (jak TT5-k); (b) ustawienie świata `forest_version` (brak pola = drzewa sprzed M3): +1–1,5 dnia i podwójne ścieżki w testach [S] | **(a)** |
| **M3-4** (do CP-M3-0) | Wydajność przy normie „na progu” (G.78) | (a) **bez OP3 na starcie**: bramka `StandCostTest` w każdym kroku drzewostanu (lasy pomiaru ≤ 1,02 × przed krokiem, DR3 ≤ 1,00), gęstość młodnika jako pierwsza zmienna, OP3 jako krok rezerwowy DR-R; (b) OP3 przed DR1: +2–3 dni i A/B ok. 4 h, zysk +0,005–0,015 normy [Ź R-wyd §1.10]; (c) zgoda na niższą normę (odrzucona w G.74) | **(a)**. OP2 pokazał, że zysk kilku procent ginie w rozrzucie sesji [Ź R-wyd §1.2]; lepiej nie dodawać kosztu |
| **M3-5** (do CP-M3-0) | Świat W1 | (a) **wszystkie 18 lasów moda w W1 i drzewa planera w nieleśnych biomach wanilii** (równiny, łąki; `grove` → świerczyna), zmiana W1-a; (b) tylko brakujące lasy; (c) bez zmian | **(a)**. Znika zgrzyt stylu na granicy lasów moda |
| **M3-6** (do CP-M3-0) | Nowe gatunki i ich drewno | (a) 6 gatunków, drewno wanilii albo rodzaju (osika i topola biała → topola, dąb bezszypułkowy → dąb, czereśnia → wiśnia, klon polny → klon; zasada U-8), grusza LITE (kłoda, drewno, okorowane, deski, liście, sadzonka); (b) **jak (a), ale grusza z pełnym zestawem** (`WoodSet` z FA7 i FA8: +0,5 dnia, +24 bloki, ok. +860 stanów [Ź R-tech §2.1]); (c) tylko modrzew i osika. Lista FULL 15 gatunków bez zmian (G.62-c, D1) | **(b)**. Użytkownik wybrał bogaty zakres wyrobów (P-2, G.79), a w FA7 wyroby powstają z jednego wpisu |
| **M3-7** (do CP-M3-0) | Drzewa trybu D poza lasem | (a) **w M3: samotne drzewa na polach, kępy śródpolne (drzewa), wierzby głowiaste przy rowach i ciekach, drzewa torfowisk i wrzosowisk**; aleje, sady i wsie w M5 / M8 (wymagają dróg i działek); (b) wszystko w M5 | **(a)**. Ok. 48% lądu trybu D, a koszt 0,05–0,8 ms tylko na polach, poza miejscami normy [Ź R-wyd §1.8 E] |
| M3-8 | Zespoły regionalne bez nowego formatu kodu siedliska | (a) **3 wolne miejsca `Association` (25 → 28 z 32) i typy składu wydzieleń**; (b) T1 w DR0: +2–3 dni, migracja proto-chunków [Ź R-tech §6.2] | (a); T1 dopiero, gdy zabraknie miejsc (M5) |
| M3-9 | Pinetyzacja i picetyzacja | (a) **tylko w trybie D**, brzeziny w obu trybach; (b) wszystkie w obu | (a): to zniekształcenia ludzkie, a tryb N ma skład docelowy ZHL |
| M3-10 | Kształt upraw | (a) **rzędy proste wewnątrz wydzielenia, kierunek z hasza, granice wydzieleń nieregularne** (ZW-6, Z10); drzewka z planera (pień r1 i liście), nie bloki sadzonek, które rosłyby losowym tickiem; (b) rzędy falujące | (a) |
| M3-11 | Gęstość upraw i młodników | (a) **wartości z R-eko §4.2** (uprawa 64–128 drzewek, młodnik 40–80 drzew na chunk) [S], przy bramce > 1,00 najpierw młodnik w dolnej granicy; (b) GAMEPLAY z połową gęstości | (a) |
| M3-12 | Brzoza omszona | (a) **forma brzozy jak dziś** (F-b); osobny gatunek w opcji DR9; (b) gatunek w DR5 | (a): różnicy gracz prawie nie zobaczy |
| M3-13 | Drzewa pomnikowe i pnie 2 × 2 | (a) **opcja DR8 po CP-M3-1**; (b) w rdzeniu; (c) M9 | (a) |
| M3-14 | Dynamika lasu, owoce drzew, gatunki obce | (a) **poza M3** (M8, M4, M8); kwitnienie gruszy i czereśni w kliencie wchodzi (DR5) | (a) |
| M3-15 | Nowe miejsca pomiaru | (a) **etapy w 6 miejscach F1–F6, 2 miejsca W1 (wobec świata Default z tą samą paczką bez moda), 1 miejsce trybu D: w M3 tylko raport**; stare 16 miejsc bez zmian [Ź R-wyd §1.9] | (a) |
| M3-16 | Karta norm lasów bez powierzchni | (a) **karta z symulacji (`StandCensusSimulationTest`) jawnie w raporcie**, porównanie werdyktów, nie wartości (DP-118, DP-207); przebieg dzielony według lasów | (a) |
| M3-17 | Punkty kontrolne i `pl-m2-baseline` | (a) **trzy punkty** (CP-M3-0, CP-M3-1 po DR4 z A/B nr 1, CP-M3-2 na końcu), pytania zebrane w jednym miejscu jak G.72; worktree zostaje do CP-M3-2, pytanie o usunięcie tylko, gdy M4 nie mierzy normy wobec M2 | (a) |

## 3. Kroki

**Tempo.** Wycinek: 61 kroków w 46 dni; seria 7–8 kroków to 4–5 dni kalendarzowych, kroki F z 1–3 lasami po ok. 0,5 dnia kalendarzowego na etap 1 i 2 [Ź R-wyd §4.1–4.2]. Szacunki niżej to dni pracy agentów w skali kroków F (1–2 dni na krok), z etapem 2 i jedną rundą przeglądu. Każdy krok kończy lista „Do sprawdzenia w grze” (3–6 punktów, miejsca przez `/polishforests find …`, U-9) i paczka `.mrpack`.

| Id | Krok | Dni [S] | Ryzyko | Pomiar |
|---|---|---|---|---|
| DR0 | przygotowanie: test kompletności, bramka kosztu, karta według werdyktów | 0,5–1 | niskie | baza `StandCostTest` |
| DR1 | mozaika lasu gospodarczego: brzeziny, modrzew, sośniny i świerczyny sadzone | 1,5–2 | średnie | bramka |
| DR2 | osika i dąb bezszypułkowy, karta BMśw i LMśw | 2–2,5 | średnie | bramka |
| DR3 | zręby, uprawy w rzędach, młodniki | 2,5–3 | wysokie | bramka ≤ 1,00 |
| DR4 | W1: wszystkie lasy moda, drzewa planera na równinach i łąkach | 1,5–2 | średnie | przebieg kontrolny W1 (raport) |
| P1 | **A/B nr 1**, dwie sesje (§5) | 1–2 noce maszyny | — | pełny |
| CP-M3-1 | wieczór gry: las gospodarczy, jesień, W1 | 1–4 dni czekania | — | — |
| DR5 | tryb D: grusza, czereśnia z kwitnieniem, wierzby głowiaste, drzewa pól i torfowisk | 2,5–3 | średnie | przebieg kontrolny trybu D (raport) |
| DR6 | puszcze NE ze świerkiem i kwaśne dąbrowy | 2–2,5 | średnie | bramka |
| DR7 | topola biała, klon polny, czereśnia w grądzie, grąd zboczowy | 2 | niskie | bramka |
| DR8 | (opcja) drzewa pomnikowe z pniem 2 × 2 | 2–3 | wysokie | bramka |
| DR9 | (opcja) cis, brzoza omszona, wierzba iwa, jabłoń, świetlista dąbrowa | 2,5–3,5 | średnie | bramka |
| DR10 | zamknięcie: przebieg zbiorczy, karta całości, **A/B nr 2**, FPS, MSPT, spis fauny | 1,5–2 (+2 noce) | średnie | pełny |
| DR-R | (rezerwa) OP3: szybszy kształt drzewa bez zmiany świata | 2–3 (+4 h) | średnie | bramka + A/B |

### DR0. Przygotowanie (A, 0,5–1 dnia)

- **Cel:** fundamenty tylko pod kroki gry; świat bez zmian. W grze nic nowego (jak V0).
- **Zakres:** (1) test kompletności gatunku i lasu (każdy gatunek z `SpeciesShape` ma pień, okorowany, nabieg, liście, krzywą, sadzonkę, ficzer, przepis tekstur, tłumaczenia, łup, tagi; każdy las z `ForestBlend.FORESTS` ma profil, normy albo wpis „z symulacji”, okno `determinism` albo powód) [Ź R-tech §2.3 C]; (2) `SpeciesTraits` w zakresie potrzebnym nowym gatunkom (iglasty, zimozielony, odrośla, marcescencja, złomy), z DP-10; (3) `StandCostTest`: miejsca dla wszystkich 18 lasów, wynik bazowy na kodzie PD1; (4) karta norm: porównanie werdyktów (DP-118, DP-207), przebieg dzielony `-PnormsForests=`, poprawka komentarza czasu karty w `test_plan.py` (ok. 22 min); (5) drobne DP-11, DP-16, DP-32, DP-199, DP-211, DP-212 (próbnik sterownika pomiaru przed A/B nr 1); (6) sprawdzić DP-160 po C1.
- **Pliki:** `worldgen/tree/SpeciesShape`, nowy `SpeciesTraits`, `TreeStandFeature`, `ProceduralTreeFeature`, `DeadwoodPlan`, `PolandChunkGenerator`, `block/WoodSet`, testy `src/test/`, `tools/dev/test_plan.py`, `tools/norms/table.py`, uprząż `StandCostTest`, sterownik pomiaru.
- **Testy:** według `test_plan.py <commit przed DR0>`; dowód: hasz planów (OP2) bez zmian, `determinism` 0 różnic wobec referencji PD1, złote pliki bit w bit.
- **Pomiar:** baza `StandCostTest` (ok. 0,5 h, spokojna maszyna).
- **Ukończony, gdy:** test kompletności przechodzi na obecnych danych; `StandCostTest` ma wyniki 18 lasów; karta porównuje werdykty; świat identyczny.
- **Ryzyko:** niskie.

### DR1. Mozaika lasu gospodarczego (A, 1,5–2 dni)

- **Cel:** idąc przez cztery najczęstsze lasy, gracz mija wydzielenia różnego składu: jasne brzeziny, złote jesienią modrzewie, a w trybie D sośniny na żyznych siedliskach i rzędy sadzonych świerków.
- **Zakres:** (1) pole **typu składu wydzielenia gospodarczego** w `ForestStandMap` (nowa sól `feature.stand.composition`, granice jak wydzielenia, ZW-6): podstawowy (ZHL jak dziś), brzezina (Brz 50–80, So 10–30, Św 0–30 na NE; 8–10% wydzieleń gospodarczych Bśw, BMśw, LMśw, Bw, BMw [S R-eko §2.6]), w trybie D sośnina na siedlisku lasowym (20–30% gospodarczych LMśw i grądu) i świerczyna sadzona poza flagą świerka (5–10% BMśw i LMśw) [S R-eko §4.4]; (2) **modrzew poza Tatrami** bez nowych bloków: domieszka Md 0–20% okapu gospodarczego BMśw, LMśw, grądu, jedliny i buczyn (składy ZHL [Ź R-eko §2.1, §3.2]), w lesie naturalnym tylko w zasięgu `SpeciesRanges.larch`; palety Tatr bez zmian; (3) martwe drewno brzozy (złomy, posusz); (4) cel `find stand <typ>` (`HabitatTargets`).
- **Pliki:** `worldgen/tree/ForestStandMap`, `StandProfile`, `StandMap`, `feature/TreeStandFeature`, `plan/TreeStandPlan`, `habitat/SpeciesRanges`, datagen `ModVegetation`, `worldgen/norms/ForestNorms`, `command/HabitatTargets`.
- **Testy:** `test_plan.py` (obszary `generation`, `norms`): `StandMapTest` z udziałami typów, `determinism` z nową referencją (zmiana zamierzona tylko w wydzieleniach gospodarczych z typem innym niż podstawowy i w modrzewiach), karta czterech lasów wycinka, `habitats` (KF-1), `ecotones`.
- **Pomiar:** bramka `StandCostTest` ABBA, lasy pomiaru ≤ 1,02.
- **Ukończony, gdy:** KD-1 … KD-4, KD-6, KD-7; udziały typów w 1000 wydzieleń ±2 p.p. od celu; 0 modrzewi w lesie naturalnym poza zasięgiem; w Tatrach 0 różnic bloków.
- **W grze:** `find stand birch` (brzezina w obu skalach), jesienią (X) złote modrzewie w `find biome mixed_pine_forest`, zimą nagie; w trybie D `find stand spruce_planted`.
- **Dni:** 1,5–2. **Ryzyko:** średnie: zmienia nowe chunki czterech najczęstszych lasów (M3-3).

### DR2. Osika, dąb bezszypułkowy i karta BMśw i LMśw (A, 2–2,5 dnia)

- **Cel:** czerwone jesienią osiki na skrajach i w lukach, dąb bezszypułkowy w borach mieszanych; karta norm dla 1/3 lasów świata.
- **Zakres:** (1) **osika** `ASPEN` (nowa stała na końcu `Species`): archetyp SLENDER, wąska wysoka korona, kora zielonkawoszara z ciemną podstawą, jesień żółta do czerwonopomarańczowej, drewno topoli wanilii, sadzonki S1, ścinka G1, martwe drewno (złomy), grupy przy skrajach i w lukach; domieszka 1–5% w BMśw, LMśw, LMw, Lśw [S R-eko §3.2]; (2) **dąb bezszypułkowy** dla istniejącej stałej `SESSILE_OAK`: archetyp BROAD (węższa, regularniejsza korona), własna kora i liście z marcescencją jak dąb, drewno dębu wanilii; zasięg `SpeciesRanges.sessileOak` z pól O i P chunka (`ChunkHabitats`), bez bitu w kodzie siedliska; gdyby się nie dało: cały niż, zapis w G; (3) palety BMśw i LMśw według ZHL (So 70 / Dbb 20 / Md, Db 40–50 / So 30–40) [Ź R-eko §2.1]; (4) **karta norm BMśw i LMśw** (nowe kolumny §6 z tabeli R-eko §2.1, powierzchnie `-PfindSlicePlots` w obu skalach), powierzchnia boru wilgotnego (F4-q, DP-152); (5) tekstury jednym wpisem gatunku w `tools/art` [Ź R-tech §2.3 F].
- **Pliki:** `habitat/Species`, `SpeciesRanges`, `tree/SpeciesShape`, `block/TreeTrunk`, `StrippedTrunk`, `RootFlare`, `TreeFoliage`, `ModBlocks` (stałe na końcu), `season/FoliageCurve`, `DeadwoodPlan`, datagen (`ModTrees`, `ModVegetation`, modele, łup, tagi, lang), `tools/art`, `ForestNorms`, `table.py`, `slice_plots.txt`.
- **Testy:** KD-5 (`checkDatagen`, `checkArt`, `RegistrySnapshotTest` z opisem: ok. +12 bloków, ok. +740 stanów [S R-tech §2.1], `slice -Psites=samples,leaves,saplings,axe` z modami do ścinania; zrzuty tylko tablic nowych gatunków, bez oceny wyglądu), `determinism`, karta.
- **Pomiar:** bramka ≤ 1,02.
- **Ukończony, gdy:** KD-1 … KD-7; karta BMśw i LMśw w normie albo tolerancji (gra lub symulacja, odstępstwa jawnie do CP-M3-1).
- **W grze:** jesienią czerwone osiki w `find biome mixed_forest`; ścięta osika daje kłody topoli, dąb bezszypułkowy kłody dębu; sadzonki obu w trzech rozmiarach.
- **Dni:** 2–2,5. **Ryzyko:** średnie (nowe bloki, PW-11 tylko dopisywanie).

### DR3. Zręby, uprawy w rzędach i młodniki (A, 2,5–3 dni)

- **Cel:** najbardziej „polski” widok lasu gospodarczego: zrąb z pniakami i kępą starych drzew, obok uprawa sosny w rzędach, dalej ciemny gęsty młodnik.
- **Zakres:** (1) nowe stałe na końcu `AgeClass` (`PLANTATION`, `THICKET`) i stan zrębu w `ForestStandMap`; udziały wydzieleń gospodarczych: zrąb 3 / uprawa 4 / młodnik 5 / drągowina 16 / dojrzały 52 / starodrzew 20% [S R-eko §4.1]; dotyczy wszystkich profili (świadome włączenie ścieżki `standsVary` [Ź R-tech §1.3], jedna nowa referencja `determinism`); las naturalny bez zmian; (2) **zrąb**: pniaki w rozstawie poprzedniego drzewostanu (8–10 na chunk [S R-eko §4.3]), stosy gałęzi z cienkich pni r 1–2, 1–2 biogrupy starodrzewu (≥ 6 arów, do 5% zrębu), szerokość ≥ 15 bloków, skraj z płaszczem jak skraj lasu (F7); nigdy w strefach nadwodnych i przy źródliskach; w buczynach i jedlinach gniazda zamiast zrębów; (3) **uprawa**: rzędy co 2 bloki (M3-10), drzewka planera 1–3 bloki w nowym rozmiarze „siewka”, bruzdy (na zmianę odsłonięta gleba i ściółka, w ficzerze, bez zmiany terenu), gatunki według składu wydzielenia (DR1) i odnowień ZHL; (4) **młodnik**: drzewa 3–8 bloków, zwarcie 80–100%, drugi wzór kandydatów z nową solą `feature.stand.thicket` (wzór M2 bez zmian, ZW-2); (5) martwe drewno klasy I (3,6 m³/ha, w 60% pniaki [Ź R-eko §4.3]), z DP-31 i DP-131; (6) cele `find stand clearcut|plantation|thicket`.
- **Pliki:** `tree/AgeClass`, `StandProfile`, `ForestStandMap`, nowy czysty `tree/PlantationPlan` (ZW-1), `TreeShapePlan` (rozmiar siewki), `feature/TreeStandFeature`, `plan/TreeStandPlan`, `DeadwoodPlan`, `DeadwoodFeature`, `ModVegetation`, `ForestNorms` (nowe miary §6), `HabitatTargets`.
- **Testy:** `test_plan.py` (`generation`, `norms`); nowe JUnit `PlantationPlanTest` (rozstaw rzędów, brak podstaw na wodzie, niezależność od kolejności chunków), `StandMapTest` (udziały klas); `determinism` (nowa referencja, zmiany tylko w wydzieleniach gospodarczych), karta z nowymi wierszami uprawy, młodnika i zrębu (symulacja i gra), `habitats` (N1 według klas), `ecotones`, `vegetation`.
- **Pomiar:** bramka ≤ 1,00 (zręby i uprawy mają zrównoważyć młodniki); przy przekroczeniu najpierw młodnik w dolnej granicy gęstości (M3-11), potem DR-R.
- **Ukończony, gdy:** KD-1 … KD-7; udziały klas ±2 p.p.; uprawa 64–128 drzewek, młodnik 40–80 drzew i zwarcie ≥ 80%, zrąb 8–10 pniaków na chunk (±20%); 0 zrębów w strefach nadwodnych; 0 bloków sadzonek w uprawach.
- **W grze:** `find stand clearcut`, `plantation`, `thicket` w obu trybach i skalach; drzewko uprawy ścięte ręką i FallingTree; wiewiórka na młodniku nie utyka.
- **Dni:** 2,5–3. **Ryzyko:** wysokie: LIGHT młodników, zmiana wydzieleń wszystkich lasów, fauna na nowych kształtach.

### DR4. W1: wszystkie lasy moda i drzewa planera na równinach i łąkach (A, 1,5–2 dni)

- **Cel:** w świecie wanilii z polskimi lasami gracz nie widzi już wanilijnych dębów i brzóz obok lasów moda i spotyka wszystkie typy lasu.
- **Zakres:** (1) brakujące lasy moda w W1 według reguł z map wysokości i klimatu wanilii (C2): bory suchy, wilgotny, bagienny i bażynowy, łęgi przy rzekach wanilii, jedlina, olszyna górska przy potokach, kosodrzewina nad granicą lasu (lista reguł jako drobne wybory w G); (2) drzewa planera w nieleśnych biomach wanilii (`plains`, `sunflower_plains`, `meadow`): drzewa `SOLITARY` i kępy (wzór F7) zamiast drzew wanilii, `grove` → świerczyna; dżungle, namorzyny, blady ogród, gaj wiśniowy i sawanny zostają wanilijne; wsie bez zmian; (3) okno W1 w `determinism` (DP-208), mocniejsze kryterium pni w `vanilla_forests` (DP-125), biom powierzchni na wysokich szczytach (DP-120); (4) 2 miejsca pomiaru W1 (raport).
- **Pliki:** `worldgen/vanilla/VanillaForests`, `VanillaForestWorld`, mixiny W1, `ModVegetation`, gametesty `DeterminismClientGameTest`, `vanilla_forests`, `ForestPerformance`.
- **Testy:** `test_plan.py` (`mixins`, `generation`): `vanilla_forests`, `determinism` z pierwszą referencją W1, `caves` i `cave_biomes` w W1 tylko gdy mapa je wypisze; „Polska” 0 różnic.
- **Pomiar:** przebieg kontrolny 2 miejsc W1 wobec świata Default bez moda (raport, bez progu, M3-15).
- **Ukończony, gdy:** KD-1 w W1 dla każdego obecnego lasu; każdy z 18 lasów osiągalny przez `find biome` w W1 dla ziarna testowego; 0 kłód wanilii jako pni na równinach i łąkach poza strukturami; „Polska” bez zmian.
- **W grze:** nowy świat W1: `find biome dry_pine_forest`, `elm_ash_forest`; równina wanilii z samotnymi drzewami planera; wsie bez drzew w środku zabudowy.
- **Dni:** 1,5–2. **Ryzyko:** średnie (mixiny, struktury, zmiana W1-a).

### DR5. Drzewa krajobrazu rolniczego trybu D i torfowisk (A, 2,5–3 dni)

- **Cel:** pola trybu D przestają być puste: samotna grusza na miedzy, wierzby głowiaste przy rowach, kępy śródpolne; wiosną kwitną grusze i czereśnie.
- **Zakres:** (1) **grusza polna** `WILD_PEAR` (archetyp BROAD, korona kulista, krzywa, pełny zestaw drewna według M3-6) i **czereśnia** `WILD_CHERRY` (SLENDER z okółkami, kora czerwonobrązowa w pasy, drewno wiśni wanilii); kwitnienie białe przed liśćmi jako faza modelu klienta (`SeasonalModel`, kafel kwiatów z `tools/art`, bez stanu bloku); (2) forma `POLLARD` na końcu `TreeForm`: wierzba biała ogłowiona na 2–3 bloki z głową prostych pędów, w rzędach co 5–8 bloków przy rowach i ciekach klasy C, na łąkach wilgotnych i w szpalerach `tree_row`; (3) pole `arable_land`: samotne drzewa (grusza, dąb, lipa, czereśnia `SOLITARY`) 0,02–0,05 na chunk na płaskim, kępy śródpolne 10–30 m co 50–100 chunków na wypukłościach i przy oczkach [S R-eko §2.8]; łąka świeża z gruszą i czereśnią; (4) torfowisko niskie 0,15–0,3 drzewa na chunk (brzoza `MULTI_STEM`, olsza, sosna niska), torfowisko wysokie z rampą gęstości od kopuły do okrajka, wrzosowisko z brzozą, osiką i sosną w płatach [S R-eko §2.8].
- **Pliki:** jak DR2, do tego `tree/TreeForm`, datagen `ModTrees.FORMS`, klient `SeasonalModel`, `ClientSeasonModels`, `season/FoliageCurve`, reguły pól w `ModVegetation`, `HabitatTargets`.
- **Testy:** KD-5; `present_day`, `vegetation`, `determinism` (okna trybu D); nowy spis drzew poza lasem (drzewa na chunk pola, łąki, torfowiska); testy `*season*` (faza kwitnienia).
- **Pomiar:** przebieg kontrolny miejsca trybu D (raport wobec wyniku z A/B nr 1); miejsca normy (tryb N) bez zmian palet lasu, więc bez bramki.
- **Ukończony, gdy:** KD-1, KD-3 … KD-7; pole 0,02–0,05 drzewa na chunk (±30%), 0 drzew na wodzie i w strukturach; wierzby głowiaste przy rowach łąk wilgotnych; kwitnienie widoczne w liczbach stanów modeli klienta.
- **W grze:** tryb D: `find biome arable_land` → samotna grusza; `find zone tree_row` → wierzby głowiaste; w IV–V kwitnące grusze i czereśnie; `find biome fen` → pojedyncze brzozy.
- **Dni:** 2,5–3. **Ryzyko:** średnie (nowe bloki, nowa faza klienta).

### DR6. Puszcze NE ze świerkiem i kwaśne dąbrowy (A, 2–2,5 dnia)

- **Cel:** inny charakter regionów: na północnym wschodzie ciemne lasy ze świerkiem, na zachodzie i południu jasne dąbrowy.
- **Zakres:** (1) trzy nowe wpisy na końcu `Association` (25 → 28 z 32): `SPRUCE_OAK` (Querco-Piceetum w LMw, Św 40–70, w zasięgu świerka O < 0,3), `SPRUCE_BOG` (Sphagno-Piceetum na LMb i w borze bagiennym NE, Św 60–90, Brz 10–30), `ACIDOPHILOUS_OAK` (kwaśne dąbrowy w LMśw i LMw na stokach S i wypukłościach w zasięgu dębu bezszypułkowego, Dbb 60–90, z Bk przy fladze buka) [Ź R-eko §2.2, §2.4]; Vaccinio-Piceetum jako typ składu wydzielenia BMśw (mechanizm DR1) przy fladze świerka, bez miejsca w `Association`; (2) mozaika zespołów z nową solą i pasem przejścia jak zespoły Tatr (TT3); (3) martwe drewno świerka (wykroty, posusz) i dębu (posusz, złomy konarów); (4) karta norm trzech zespołów (symulacja i powierzchnie, gdzie trafiają); (5) cele `find`.
- **Pliki:** `habitat/Association`, `HabitatClassifier`, `Calibration`, `StandProfile`, `ModVegetation`, `ForestNorms`, `HabitatTargets`.
- **Testy:** `test_plan.py` (klasyfikator wybierze też złoty test; teren musi zostać bit w bit), `habitats`, `determinism`, karta.
- **Pomiar:** bramka ≤ 1,02; koszt planera nowych zespołów ≤ najdroższego lasu dziś (REAL grąd 1,46 ms [Ź R-wyd §1.10]).
- **Ukończony, gdy:** KD-1 … KD-7; udziały zespołów w zasięgu ±5 p.p. od celu (30–50% LMw, ok. 20% LMb, 15–25% LMśw w zasięgu Dbb [S R-eko §2.2, §2.4]).
- **W grze:** `find spruce_oak`, `find acidophilous_oak` w obu skalach; przejście dąbrowy w las mieszany bez prostej linii.
- **Dni:** 2–2,5. **Ryzyko:** średnie (zmiana klasyfikatora w nowych chunkach).

### DR7. Łęgi i grądy dokładniej (A, 2 dni)

- **Cel:** srebrne topole białe w łęgach, złote jesienią klony polne, wiosną kwitnące czereśnie w grądzie, lipy na stromych zboczach dolin.
- **Zakres:** **topola biała** `WHITE_POPLAR` (szeroka nieregularna korona, biało-szara kora, jasny spód liści w teksturze, drewno topoli wanilii; Populetum albae 30–70%); istniejąca `POPLAR` zostaje topolą czarną (bez zmiany id); **klon polny** `FIELD_MAPLE` (a2 łęgu wiązowo-jesionowego i grądów S i W, często wielopniowy, drewno klonu); czereśnia (z DR5) 1–3% w grądzie i na skrajach; paleta zespołu `SLOPE` (grąd zboczowy: Lp 40–70, Kl, Db, Wz, Gb), bez nowego miejsca [Ź R-eko §2.5].
- **Pliki:** jak DR2.
- **Testy:** KD-5, `determinism`, karta grądu i łęgów.
- **Pomiar:** bramka ≤ 1,02 (grąd to miejsce pomiaru).
- **Ukończony, gdy:** KD-1 … KD-7.
- **W grze:** `find biome willow_poplar_forest` (topole białe), `find biome elm_ash_forest` jesienią, `find biome oak_hornbeam_forest` w IV.
- **Dni:** 2. **Ryzyko:** niskie.

### DR8 (opcja). Drzewa pomnikowe z pniem 2 × 2 (A, 2–3 dni)

Rzadkie stare dęby, lipy, buki i jodły (≤ 1 na 20–50 chunków lasu naturalnego i na skrajach [S]) z pniem z czterech kolumn kłód i nabiegami, cel `find monument_tree`. Średni koszt prawie zerowy [Ź R-wyd §1.8 D]. Pliki: `TreeShapePlan`, `TreeVoxels`, `RootPlan`, `compat/TreeWood` (ścinka). Testy: KD-1 … KD-7, spis `fauna` tylko prób wspinaczki wiewiórki. Ryzyko wysokie (planer, kolizje, ścinka).

### DR9 (opcja). Rzadkie gatunki (A, 2,5–3,5 dnia)

Cis (nowy archetyp: korona od ziemi, wiele pni, zimozielony, LITE drewno), brzoza omszona jako gatunek, wierzba iwa (bazie wiosną jako faza klienta), jabłoń dzika, świetlista dąbrowa z brekinią (czwarte miejsce `Association`) [Ź R-eko §2.3, §3.2]. Najwyżej jeden nowy archetyp w kroku [Ź R-tech §6.2].

### DR10. Zamknięcie M3 (A, 1,5–2 dni i A/B nr 2)

- **Zakres:** przebieg zbiorczy (`test_plan.py <commit przed DR0> --end`, jeden pełny `run-tests test`), karta norm całości `docs/m3/karta-norm-m3.md`, **A/B nr 2** w dwóch sesjach z przelotami FPS nad okapem nowych drzewostanów (raport, ≤ +0,5 ms czasu klatki wobec M2 w tej samej scenie) i MSPT fauny na spokojnej maszynie (powtórka pomiaru PD1 przy drugiej pracy [Ź R-wyd §1.6]), spis `fauna -Psites=habitats` (wiewiórka i sójka na nowych drzewach, ok. 4,6 h), zbiorcza lista „Do sprawdzenia w grze”, stan w `docs/05`, BRIEF, `docs/01` §8.
- **Ukończony, gdy:** testy PASS poza znanymi i opisanymi odstępstwami; werdykty A/B według §5; lista i paczka gotowe do CP-M3-2.

### DR-R (rezerwa). OP3

Optymalizacja kształtu drzewa bez zmiany świata (`TreeShapePlan.columns`, `countLeaves`, `distances`, `hollowAt`: ok. 73% kosztu planera w teście kosztu), szacunek +0,005–0,015 normy, 2–3 dni i A/B ok. 4 h [Ź R-wyd §1.10]. Tylko gdy bramka kroku po zmniejszeniu gęstości albo A/B nr 1 pokaże spadek normy.

## 4. Punkty kontrolne

| Punkt | Kiedy [S] | Co użytkownik ogląda | Co rozstrzyga |
|---|---|---|---|
| **CP-M3-0** | przed DR0 | ten plan (bez gry) | M3-1 … M3-7; reszta domyślnie |
| **CP-M3-1** | po DR4 i A/B nr 1, ok. 6.–9. dnia | jeden wieczór gry z paczki dev: świat „Polska” N i D (brzeziny, modrzewie i osiki jesienią, zręby, uprawy, młodniki), W1 (wszystkie lasy, równiny bez drzew wanilii); zbiorcza lista ≤ 10 punktów | gęstość młodników i częstość zrębów; wynik A/B nr 1 (miejsce < 0,70: DR-R albo przyjęcie); opcje DR8 i DR9; drobne wybory DR0–DR4 |
| **CP-M3-2** | po DR10, ok. 13.–18. dnia | wieczór gry: tryb D (pola, wierzby głowiaste, kwitnienie), puszcze NE i dąbrowy, łęgi; karta całości i A/B nr 2 | przyjęcie M3, odstępstwa, `pl-m2-baseline`, następny kamień (M4) |

Kalendarz zależy od gry użytkownika i czekania na decyzje (1–4 dni na punkt) [Ź R-wyd §4.2].

## 5. Wydajność i pomiar

**Progi bez zmian** (CP-D.5, G.78, `PerformanceThresholds`) [Ź R-wyd §1.1]:

| Miara | Próg | Gdzie |
|---|---|---|
| norma lasu, chunki/s z C2ME bez jaskiń | ≥ 0,70 × M2 (cel 0,75), dwie sesje | 16 miejsc (8 lasów × 2 skale, tryb N) |
| strażnik z jaskiniami | REAL ≥ 0,40 ×, GAMEPLAY ≥ 0,55 ×; lasy górskie 0,35 / 0,45 | te same 16 miejsc |
| FEATURES / LIGHT / cały chunk | ≤ 2,0 × i ≤ 10 ms / ≤ 1,75 × i ≤ 12 ms / ≤ 48 ms | 20 obszarów `stages` (+ 6 miejsc F1–F6 jako raport) |
| FPS z paczką | ≥ 0,8 × M2; nad okapem lasów F1–F6 i nowych drzewostanów raport | przeloty |
| MSPT fauny | ≤ 0,05 ms na zwierzę i tick | sceny po 40 zwierząt |

**Budżety kroków:**
- Bramka `StandCostTest` ABBA przed i po kroku w tej samej sesji (ok. 0,5 h) [Ź R-wyd §2.2]: w lasach pomiaru ≤ 1,02, w DR3 ≤ 1,00; nowy las lub zespół: koszt planera ≤ REAL grąd (1,46 ms na chunk), liście na chunk ≤ grąd (1000–1500) [Ź R-wyd §1.10].
- Reguła orientacyjna: +1 ms FEATURES albo LIGHT ≈ −0,03 normy; +10% planera ≈ −0,005 … −0,012 [S R-wyd §1.7].
- Drzewa poza lasem (DR4, DR5) nie dotykają miejsc normy (tryb N); mierzone jako raport w miejscach W1 i trybu D.

**Kiedy pełne A/B** (zasada z 2026-10-27: rzadko): A/B nr 1 po DR4 (zmiany DR1–DR3 w lasach pomiaru, nowe miejsca jako baza raportu przed DR5) i A/B nr 2 w DR10. Każde w dwóch sesjach (G.78): sesja = 6 rund ABBA `load`, 4 z jaskiniami, 4 `stages`, ok. 4,5–5 h z nowymi miejscami; dwie noce albo noc i dzień bez gry użytkownika; werdykt z mediany 12 par rund; gdy mediany sesji dla miejsca różnią się o > 0,03, trzecia sesja tylko dla miejsc 0,68–0,72, bez powtórek „do skutku” [S R-wyd §2.1]. Pozostałe kroki: bez pomiarów czasu poza bramką albo jednym przebiegiem kontrolnym (raport).

**Spokojna maszyna:** strażnik gry użytkownika przed każdym przebiegiem i co 60 s w trakcie, przerwanie tylko procesów tego repo; druga praca w innym katalogu = brak pomiarów czasu, testy z `-PtimingsReportOnly`; czekanie zapisane w raporcie kroku (doliczać 0–1,5 h na sesję [S R-wyd §2.3]). Worktree `pl-m2-baseline` jest bazą do końca M3; baza M2 nie ma W1, więc W1 porównujemy ze światem Default z tą samą paczką bez moda (M3-15).

## 6. Karta norm i testy

**Kryteria kroków KD** (KF-1 … KF-7 z kroków F, `docs/04` §3, z poprawkami M3):
- **KD-1 (drzewostan):** spis `habitats` (i `vanilla_forests`, gdy dotyczy): pnie planera według N1 dla klasy wieku i typu składu, 0 kłód wanilii jako pni w głębi lasów moda.
- **KD-2 (karta):** nowe kolumny §6 w normie albo tolerancji w symulacji i w grze; lasy bez powierzchni jawnie „z symulacji” (M3-16); karta porównywana werdyktami (`table.py --compare`); przebieg dzielony według lasów kroku.
- **KD-3 (zgodność):** złote pliki bit w bit; `determinism`: teren identyczny, dekoracja różni się tylko w zakresie kroku (spis różnic według biomu i typu wydzielenia); zmiany zamierzone w wielu lasach (DR1, DR3) z jedną nową referencją i opisem; migawka rejestru tylko z dopisanymi blokami; stałe enumów na końcu; nowe sole (`feature.stand.composition`, `feature.stand.thicket`, `feature.plantation.rows` …), stare literały bez zmian; `landscape/m1` nietknięte.
- **KD-4 (Z10):** granice typów składu, klas wieku i zespołów nieregularne; `ForestBlendTest`, `EcotoneTest`, `ecotones`, `vegetation` PASS. Rzędy upraw proste tylko wewnątrz wydzielenia (M3-10).
- **KD-5 (bloki):** jak KF-5 (`checkDatagen`, `checkArt`, lint, `RegistrySnapshotTest`, `WoodSetTest`, tablice `samples`, `leaves`, `saplings`, `axe`, `planks`; zrzuty tylko tablic nowych gatunków, bez oceny wyglądu) oraz test kompletności z DR0.
- **KD-6 (koszt):** bramka z §5 albo przebieg kontrolny (raport).
- **KD-7 (dokumentacja):** „Projekt DR<n>” i „Stan po DR<n>” w `docs/05`, `runs.md` według `test_plan.py`, drobne wybory w `docs/00` (nowa sekcja M3), 1–2 linie w BRIEF, lista „Do sprawdzenia w grze” 3–6 punktów z `find`; jeden pełny `run-tests test` na koniec; bez recenzji wizualnej.

**Nowe kolumny karty** (liczby [S] z R-eko; tabela w §6 `docs/05`):

| Las / stan | N1 pnie na chunk | Inne miary | Źródło |
|---|---|---|---|
| BMśw nat. / gosp. | 9–14 / 8–16 według klasy | So 50–80, Db 10–30, zwarcie 60–80%, mchy 20–60% | R-eko §2.1 |
| LMśw nat. / gosp. | 10–15 / 7–16 | Db 40–50, So 30–40, zwarcie 70–90% | R-eko §2.1 |
| brzezina gosp. | 15–20 / 10–14 | Brz 50–80, a1 12–25 bl. | R-eko §2.6 |
| uprawa | 64–128 drzewek | wysokość 1–3 bl., rzędy co 2 bl. | R-eko §4.2 |
| młodnik | 40–80 | 3–8 bl., zwarcie 80–100% | R-eko §4.2 |
| zrąb | 0 żywych poza biogrupami | 8–10 pniaków, biogrupy ≤ 5% | R-eko §4.3 |
| zespoły DR6 | według R-eko §2.2, §2.4 | Św 40–90 (NE), Dbb 60–90 | R-eko |

**Testy według mapy (`docs/mapa-testow.md`):** w trakcie kroku tylko to, co wypisze `test_plan.py <commit przed krokiem>`; na koniec jeden przebieg `--end`. Zmiany w `worldgen/tree/` i `feature/` wybierają `determinism` i kartę (razem ok. 45 min) [Ź R-tech §4]; pełny zestaw 39–44 min, `fastTest` 21–22 min [Ź R-tech §0 pkt 6]. Gametest powtarzamy tylko po zmianie kodu jego obszaru. Recenzenci i kontrola nie uruchamiają gier; biorą wyniki z `handoff/<krok>/results.md`, logów i `run-tests --reuse`. Powtarzalność świata tylko blokami (`determinism`), nigdy zrzutami.

## 7. Harmonogram i plan skrócenia

| Odcinek | Kroki | Dni pracy [S] | Dzień kalendarzowy [S] |
|---|---|---|---|
| start | CP-M3-0, DR0 | 0,5–1 | 1 |
| las gospodarczy i kolory | DR1, DR2, DR3 | 6–7,5 | 2–5 |
| W1 i pomiar | DR4, A/B nr 1 | 1,5–2 + 2 noce | 5–7 |
| punkt kontrolny | CP-M3-1 | — | 6–9 (+1–4 czekania) |
| krajobraz D, regiony, łęgi | DR5, DR6, DR7 | 6,5–7,5 | 9–14 |
| opcje (jeśli wybrane) | DR8, DR9 | 4,5–6,5 | +2–4 |
| zamknięcie | DR10, A/B nr 2, CP-M3-2 | 1,5–2 + 2 noce | 13–18 |
| **rdzeń razem** | DR0–DR7, DR10 | **16–20** | **11–18** bez rezerwy |

Rezerwa: +30–50% na kroki dodane po punktach kontrolnych (w wycinku zakres urósł ok. 3,4 raza) i DR-R (2–3 dni) [Ź R-wyd §4.3]. Realny kalendarz z rezerwą: 15–25 dni.

**Plan skrócenia** (co odpada pierwsze): (1) DR9; (2) DR8; (3) DR7 skrócony do palety grądu zboczowego (0,5 dnia); (4) DR6 tylko puszcze NE (bez kwaśnych dąbrów, −0,5 dnia); (5) DR5 bez gruszy i czereśni: samotne drzewa z istniejących gatunków i wierzby głowiaste (−1 dzień); (6) DR4 tylko drzewa na równinach i łąkach (−0,5 dnia). Nie skracamy DR0, DR1, DR3 i DR10 (bramki, pomiar, największa zmiana widoczna).

## 8. Ryzyka

| # | Ryzyko | Ograniczenie |
|---|---|---|
| R-M3-1 | Norma spada pod 0,70 w lasach pomiaru (zapas 0–0,01 [Ź R-wyd §1.8]) | kroki kosztowo obojętne, bramka w każdym kroku drzewostanu, A/B już po DR4, DR-R w rezerwie |
| R-M3-2 | Młodniki podnoszą LIGHT (gęste małe korony) | gęstość dobrana bramką (M3-11), zręby i uprawy z małą liczbą liści w tym samym kroku |
| R-M3-3 | Determinizm: `standsVary` i maksima globalne (`gapChanceMax`, `surelyTreeless`) zmieniają las poza nowym zakresem [Ź R-tech §1.3–1.4] | szanse nowych zespołów pod maksimum; zmiany wielolasowe tylko w DR1 i DR3, z jedną nową referencją i spisem różnic |
| R-M3-4 | Szwy drzewostanu w starych światach | M3-3 (a), opis w listach; teren bez zmian |
| R-M3-5 | Bloki sadzonek w uprawach rosłyby losowym tickiem w las (lag, dynamika) | drzewka z planera, nie sadzonki (M3-10); test „0 sadzonek w uprawach” |
| R-M3-6 | W1: mixiny, struktury, wsie, carvery | zmiany tylko w dekoracji; struktury wyłączone ze spisu; okno W1 w `determinism` (DP-208) |
| R-M3-7 | Pełny kod siedliska (32 bity) | 3 z 7 wolnych miejsc `Association`; zasięgi z pól O i P, bez nowych flag; T1 dopiero w M5 |
| R-M3-8 | Czas testów rośnie z kartą (85 powierzchni, 22 min) [Ź R-tech §4] | przebieg karty według lasów kroku, symulacja dla lasów bez powierzchni |
| R-M3-9 | Gra użytkownika przerywa przebiegi i A/B (FA9: 256 min czekania [Ź R-tech §6.1]) | strażnik, A/B nocą, rezerwa w kalendarzu |
| R-M3-10 | Rozrost zakresu po punktach kontrolnych | tylko 2 punkty z grą, opcje odcinane jako pierwsze, plan skrócenia od startu |
| R-M3-11 | Fauna na nowych kształtach (wiewiórka na drzewkach, pnie 2 × 2) | próby wspinaczki w DR3 i DR8, pełny spis `fauna` raz w DR10 |
| R-M3-12 | Rejestr: 6 gatunków (5 z drewnem wanilii, grusza FULL) to ok. +55 bloków i ok. +2700 stanów [S R-tech §2.1, §6.1] | mieści się (FerriteCore); migawka z opisem w każdym kroku |

## 9. Lista „Do kroku porządkowego” w M3

Stan: ok. 187 otwartych wpisów, z tego ok. 60 dotyczy kodu drzew [Ź R-tech §5]. Do M3 wchodzą tylko wpisy, które blokują kroki gry albo ich testy, oraz tanie wpisy w plikach, których krok i tak dotyka.

| Krok | Wpisy | Powód |
|---|---|---|
| DR0 | DP-10, DP-11, DP-16, DP-32, DP-199, DP-118, DP-207, DP-211, DP-212; sprawdzenie DP-160 | nowe gatunki iglaste i liczniki, pamięć, karta jako stały test, próbnik przed A/B nr 1 |
| DR1 | DP-15, DP-17, DP-19 (drzewostan i przejścia, jeśli w tych samych plikach) | `ForestStandMap`, `StandProfile` |
| DR2 | DP-137, DP-152 (powierzchnie karty), przy okazji DP-2, DP-138 (planer), DP-40, DP-41, DP-44, DP-188 (nabiegi nowych gatunków), DP-74, DP-75, DP-135 (ścinka) | te same pliki |
| DR3 | DP-31, DP-131 (martwe drewno w lesie gospodarczym), przy okazji DP-26, DP-30, DP-33, DP-35, DP-36, DP-45 | zręby to nowe pniaki i stosy gałęzi |
| DR4 | DP-208, DP-125, DP-120 | W1 z oknem `determinism` i mocniejszym spisem |
| DR5 / DR7 | przy okazji DP-57, DP-60, DP-61, DP-86, DP-159 (liście, fazy klienta) | nowa faza kwitnienia |
| poza M3 | DP-163, DP-147 (owoce drzew → M4); DP-52 (mech na kłodach → M4); DP-146, DP-149 (kosodrzewina, nietknięta w M3); render do M9 (DP-1, 3, 4, 28, 37, 38, 42, 88, 89, 119); kalendarz (DP-20, 56, 58); karta wycinka (DP-9, 12, 148, 153); grupy M4, M5, M6 i narzędzia testów | nie blokują kroków gry |

DP-39, DP-134, DP-145 i DP-209 (pomiary) obejmie A/B dwiema sesjami (G.78) bez osobnej pracy [Ź R-tech §5].
