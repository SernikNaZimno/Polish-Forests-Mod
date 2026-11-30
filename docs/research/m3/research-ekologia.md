# Ekologia M3: pozostałe lasy, siedliska i gatunki drzew (raport badawczy, 2026-11-30)

Raport 1 z 3 do planu M3 (`docs/00` G.81). Pyta: co z drzew Polski świat moda ma już po pionowym wycinku, czego brakuje i w jakiej kolejności to dodać. Nie zmienia kodu.

**Oznaczenia.** [Ź …] liczba ze źródła z odsyłaczem (`06` = `docs/research/06-lasy-polski-fitosocjologia-stl.md`, `05` = `docs/research/05-krajobrazy-polski-geografia.md`, `W-eko` = `docs/research/wycinek/research-ekologia.md`, `03`, `04`, `00` = dokumenty planu, „kod” = stan repozytorium na `9a51fbe`). Liczby, które `06` sam oznacza „do weryfikacji”, mają dopisek „dw”. [S] = szacunek tego raportu. Udziały świata: procent **wszystkich** kolumn świata (z morzem, ok. 24%) z `docs/m2/m2_biome_shares.csv` (tryb N) i `m2_biome_shares_present_day.csv` (tryb D), stan sprzed Tatr (TT); W1 = udział w świecie „Default + Polish Forests” ze spisu `vanilla_forests` [Ź 04 „Kroki F”, spis typów lasów].

Przeliczenie gęstości: chunk = 256 m² = 0,0256 ha, więc **N drzew/ha × 0,0256 = pnie na chunk** (588/ha → 15, wzór karty [Ź W-eko §0]).

---

## 0. Najważniejsze wnioski

1. **Wszystkie 18 biomów leśnych ma drzewostan planera** (wydzielenia, piętra, martwe drewno, korzenie, `ForestBlend`); od F7 żadna paleta nie zawiera zastępstw M2 (`tree_substitute/` usunięte z datagenu) [Ź 04 „Projekt F7”]. Braki M3 to więc nie „przepięcie palet”, tylko: **las gospodarczy w pełni** (klasa wieku I, zręby, uprawy w rzędach), **brakujące zespoły wewnątrz biomów** (dąbrowy, lasy borealne NE, brzeziny, grąd zboczowy), **drzewa w krajobrazie rolniczym trybu D** i **brakujące gatunki**.
2. **Las gospodarczy to ok. 85% lasu świata** (suwak D9, domyślnie 85/15, działa w obu trybach N i D [Ź kod `PolandChunkGenerator.standMap`]), a nie ma w nim upraw, młodników ani zrębów (V9-b: „klasa I to M3”) [Ź 00 G.14 V9-b]. To największa i najczęściej widoczna luka.
3. **Bór mieszany świeży i las mieszany świeży nie mają kolumn karty norm** (`ForestNorms` ma 31 kolumn, brak `MIXED_PINE_*`, `MIXED_FOREST_*`) [Ź kod], choć w Polsce to ok. 22% i 15% lasów [Ź 06 §1.3 dw], a w świecie N 10,6 i 11,5% kolumn. Karta dla nich to tani i pilny krok.
4. **Brakuje gatunków, które wchodzą w składy ZHL najczęstszych siedlisk**: dąb bezszypułkowy (BMśw „So 70, Dbb 20”), modrzew poza Tatrami (domieszka „Md” w BMśw, LMśw, Lśw, BMwyż, LMwyż, LMG, LG) i osika („Os” w BMśw, LMśw, LMw) [Ź 06 §6.2]. Stała `SESSILE_OAK` istnieje bez kształtu planera; modrzew jest zamknięty w Tatrach (`SpeciesRanges.TATRA_ONLY`) [Ź kod].
5. **Tryb D: 34–36% kolumn świata to pole bez ani jednego drzewa** (`arable_land` nie ma reguły w `tree_stand`) [Ź docs/m2 CSV D; kod]. Samotne grusze i dęby, wierzby głowiaste przy rowach i kępy śródpolne to najtańszy duży zysk widoczności.
6. **Zespoły wewnątrz biomów są ograniczone polem `Association` (najwyżej 32 wpisy, zajęte 25)** [Ź kod `Association`]: M3 ma 7 wolnych miejsc. Proponowane nowe warianty (sekcja 2) mieszczą się w 5–7 miejscach albo wymagają poszerzenia pola (raport techniczny).
7. Gatunki obce (sosna wejmutka, dąb czerwony, robinia, daglezja, sosna czarna, topola kanadyjska) według `docs/01` §8 należą do **M8** („tryby świata i dynamika: … gatunki obce”). Rodzime gatunki sadzone poza zasięgiem (świerk na niżu, modrzew) to M3.
8. Lasy regionalne gór i wapieni (Sudety, Bieszczady, Pieniny, Jura) zależą od krajobrazów M5; M3 przygotowuje tylko ich gatunki i formy.

---

## 1. Stan po wycinku

### 1.1 Biomy leśne (18)

„Planer” = reguła `tree_stand` z piętrami (`stand`), drzewa `tree/<gatunek>` [Ź kod `tree_stand.json`, 42 reguły]. „Profil” = `StandProfile` (luki, gniazda; inne lasy `DEFAULT`) [Ź kod]. „Karta” = kolumny `ForestNorms` i powierzchnie `slice_plots.txt`; liczba ✗ z karty końcowej [Ź docs/wycinek/karta-norm-v17.md]. Udziały: N REAL / N GAME · D REAL / D GAME · W1.

| Las (biom) | STL / zespoły w kodzie | Udział N · D · W1 (%) | Planer, profil | Karta (✗) | Braki ważne dla M3 |
|---|---|---|---|---|---|
| grąd `oak_hornbeam_forest` | Lśw, Lw; warianty buk/świerk/grab przez flagi; `SLOPE` bez własnej palety | 23,6 / 23,0 · 4,6 / 4,3 · 13,4 | tak, `DEFAULT` | tak (59) | grąd zboczowy lipowo-klonowy, czereśnia, klon polny, jabłoń, grusza; Dbb w grądzie Galio-C. |
| las mieszany `mixed_forest` | LMśw, LMw | 11,5 / 11,1 · 3,7 / 3,3 · 4,5 | tak, `DEFAULT` | **brak** | kwaśne dąbrowy, Querco-Piceetum (NE), Dbb, Md, Os; norma |
| bór mieszany `mixed_pine_forest` | BMśw (Querco roboris-Pinetum) | 10,6 / 9,6 · 3,5 / 3,2 · 3,4 | tak, `DEFAULT` | **brak** | Dbb (ZHL!), Md, Os, Serratulo-/Vaccinio-Piceetum NE; norma |
| bór świeży `fresh_pine_forest` | Bśw | 11,4 / 10,2 · 8,6 / 7,2 · 0,7 | tak, `DEFAULT` | tak (47) | klasa I, zręby, brzeziny przedplonowe |
| buczyna niżowa `lowland_beech_forest` | Lśw/LMśw; kwaśna i żyzna (typ siedliska) | 4,2 / 3,9 · 1,1 / 0,8 · 2,3 | tak, `BEECH` | tak (10) | cis (Pomorze), buczyna storczykowa (Wolin, Kaszuby; wapń) |
| ols `alder_carr` | Ol, LMb (typ siedliska) | 2,4 / 1,9 · 0,34 / 0,41 · 1,2 | tak, `ALDER_CARR` | tak (14) | brzoza omszona jako gatunek, świerczyna na torfie NE |
| łęg jesionowo-olszowy `ash_alder_forest` | OlJ; Carici remotae-Fraxinetum, źródliskowy | 1,9 / 3,1 · 0,18 / 0,31 · — | tak, `ASH_ALDER` | tak (2) | — (drobne: wiąz górski) |
| łęg wiązowo-jesionowy `elm_ash_forest` | Lł twardy (Ficario-Ulmetum) | 2,1 / 1,9 · 0,16 / 0,14 · — | tak, `FLOODPLAIN` | tak (19) | klon polny (a2), wiąz szypułkowy z deskowatymi nabiegami |
| łęg wierzbowo-topolowy `willow_poplar_forest` | Salicetum albae, `POPULETUM_ALBAE` | 0,5 / 1,2 · 0,05 / 0,16 · — | tak, `FLOODPLAIN` | tak (0) | topola biała i czarna osobno, wierzba krucha, wierzby głowiaste (D) |
| jedlina wyżynna `upland_fir_forest` | BMwyż, LMwyż, Lwyż | 2,6 / 1,5 · 0,67 / 0,36 · — | tak, `FIR` | tak (16) | modrzew polski (Świętokrzyskie), cis |
| buczyna karpacka `montane_beech_forest` | LG, LMG; `ACIDOPHILOUS`, `SYCAMORE_RAVINE_FOREST` | 0,67 / 0,43 · 0,42 / 0,27 · 0,2 | tak, `MONTANE_BEECH` | tak (10) | modrzew, jawor-jaworzyny innych typów (M5) |
| świerczyna górska `montane_spruce_forest` | BG, BWG, BMG; `ABIETI_PICEETUM`, `GULLY_TALL_HERBS`, `POLYSTICHO_PICEETUM`, `PINO_CEMBRAE_PICEETUM`, `LARCH_SLOPE` | 0,004 / 0,012 · ~0 · 1,4 (+ Tatry) | tak, `MONTANE_SPRUCE`, `STONE_PINE` | tak (2) | Sudety (M5) |
| olszyna górska `gray_alder_forest` | LłG, OlJG | 0,47 / 0,44 · 0,20 / 0,24 · — | tak, `ASH_ALDER` | tak (0, mało pow.) | — |
| kosodrzewina `dwarf_pine_scrub` | subalpejskie | Tatry, szczyty Beskidów | tak, `DEFAULT` | tak | Karkonosze (M5) |
| bór wilgotny `moist_pine_forest` | Bw, BMw | 1,7 / 1,4 · 0,9 / 0,6 · — | tak, `DEFAULT` | kolumna jest, bez powierzchni (F4-q) | brzoza omszona, świerk (BMw NE) |
| bór bagienny `bog_woodland` | Bb, BMb (brzezina bagienna) | 0,50 / 0,73 · 0,18 / 0,27 · — | tak, `DEFAULT` | tak (22) | brzoza omszona jako gatunek |
| bór suchy `dry_pine_forest` | Bs | 0,30 / 1,12 · 0,34 / 1,23 · — | tak, `DEFAULT` | tak (12) | — |
| bór bażynowy `coastal_pine_forest` | `STUNTED`, `WINDSWEPT` | 0,04 / 1,48 · 0,04 / 1,29 · — | tak, `DEFAULT` | tak (10) | — |

Lesistość lądu: tryb N 99,2 / 97,4%, tryb D 33,5 / 32,2% [Ź docs/m2 CSV]; Polska 29,6% [Ź 06 §1.1]. W trybie N grąd zajmuje ok. 1/3 lasu, bo to roślinność potencjalna (grądy = 41,6% potencjalnej roślinności Polski [Ź 06 §3.5]); w trybie D bory to 54–57% lasu (Polska 50–51%) [Ź 03 §3.4.1; 06 §1.3].

### 1.2 Siedliska nieleśne i strefy z drzewami

| Siedlisko / strefa | Udział D (%) REAL / GAME | Drzewa dziś (na chunk) [Ź kod] | Braki |
|---|---|---|---|
| pole `arable_land` (tylko D) | 36,1 / 33,7 | **0** | samotne drzewa, kępy śródpolne, wierzby przy rowach |
| łąka świeża `hay_meadow` (D) | 5,0 / 5,0 | 0,1: dąb, lipa, brzoza, wierzba `SOLITARY` | grusza, czereśnia, klon polny |
| łąka wilgotna `wet_meadow` (D) | 6,1 / 8,0 | 0,1: wierzba `SOLITARY`, olsza | wierzby głowiaste, łozy |
| wrzosowisko `heath` | 1,2 / 1,4 | 0,5 + jałowiec | brzoza i osika z sukcesji, sosna-samosiew |
| torfowisko wysokie `raised_bog` | 0,45 / 0,53 | 0,3 (sosna niska) | brzoza omszona; w Podhalu kosodrzewina / sosna drzewokosa (M5) |
| torfowisko niskie `fen` | 0,61 / 0,51 | **0** | brzoza omszona, olsza pojedynczo, łozy (krzew) |
| wikliny `willow_scrub`, łachy | 0,09 / 0,002 | krzew wiklina `osier_*_thin` | młode wierzby białe i kruche |
| wydma szara `gray_dune` | 0,015 / 0,75 | 0,125: sosna `WINDSWEPT` i zwykła | — |
| szuwar, plaża, wydma biała, hala, turnie | — | 0 (słusznie) | — |
| strefa `riverside_willows` | 0,001 | 6 | — |
| strefa `shore_alders` | 0,003 | 8: olsza, brzoza | — |
| strefa `tree_row` (szpaler D) | ~0 | 8: olsza 850, wierzba 150 | wierzby głowiaste |
| strefa `willow_carr` (łozowisko) | 0,15 / 0,05 | 0 drzew, krzew wiklina | łoza (wierzba szara) jako krzew — M4 |
| strefa `timberline` | — | 4: świerk `DWARF`, jarząb; Tatry z limbą | — |

### 1.3 Gatunki bez planera i nieużywane

- `SESSILE_OAK` (zasięg w `SpeciesRanges.sessileOak`, „used from M3”), `YEW` (zasięg `yew`, „share ≤ 0,1%, used from M3”), `IVY` (zasięg `ivy`, „used from M4”) — bez bloków i bez kształtu [Ź kod].
- Krzewy M2 (`shrub/osier`, `hazel`, `juniper`, `alder_buckthorn`, `bird_cherry`) zarejestrowane, nieużywane w świecie; bliźniaki zastępników `TreeStandFeature.TWINS` martwe (F7-i, F7-j) [Ź 04 „Projekt F7”].
- Modrzew (`LARCH`) i jego zasięg wyżynny (`SpeciesRanges.larch`: 0,5 ≤ P < 0,8, 250–650 m) nieużywany poza Tatrami (TT4-j) [Ź 00 TT4-j; kod].

### 1.4 Luki struktury (wspólne dla wszystkich lasów)

| Luka | Stan | Źródło |
|---|---|---|
| Klasa wieku I (uprawy 1–10 lat, młodniki 10–20 lat), zręby, halizny | brak; `AgeClass` ma 3 stałe: drągowina, dojrzały, starodrzew | [Ź kod; 00 V9-b] |
| Uprawy w rzędach, bruzdy | brak | [Ź 06 §6.4] |
| Udział D9 w trybie N | suwak działa też w trybie N (85% gospodarczych przy roślinności naturalnej) | [Ź kod] — sprawa do decyzji (§6) |
| Drzewostany brzozowe i osikowe | brzoza tylko domieszką (5–15%), osiki brak; w Polsce brzoza panuje na 7,5% powierzchni | [Ź 06 §1.2] |
| Zasięgi regionalne w paletach | tylko 4 flagi kodu siedliska (buk, jodła, świerk, grab); Dbb, Md, cis bez flag | [Ź kod `Species`, `SpeciesRanges.flags`] |
| Karta norm | brak BMśw, LMśw; bez powierzchni: bór wilgotny, jaworzyna, wikliny, olszyna (mało) | [Ź kod `ForestNorms`; 00 F4-q, F3-s, F5-w] |

---

## 2. Brakujące lasy i siedliska

Dla każdego: gdzie w Polsce, jak to wpiąć (wariant w biomie, nowy biom albo strefa), skład, struktura, martwe drewno, tryby, liczby do karty. Martwe drewno w m³/ha według WISL 2010–2014: bory i bory mieszane nizinne 5, siedliska lasowe 17, grądy 13, bagienne i łęgowe 11, górskie 42, klasa I 3,6 (60% pniaki), V klasa 18,4, lasy chronione 15,2 [Ź 06 §4.3]; rezerwaty BPN 90–190 [Ź 06 §4.3]. Obiekty martwego drewna na chunk według konwencji karty (PW-5 b): las naturalny lasowy ok. 2, borowy ok. 1; gospodarczy ok. 0,25 kawałka + 1–2 pniaki [Ź 04 §6].

### 2.1 Bór mieszany świeży i las mieszany świeży: norma i pełny skład (istniejące biomy)

Najczęstsze siedliska Polski po Bśw: BMśw ok. 22%, LMśw ok. 15% powierzchni lasów [Ź 06 §1.3 dw]; gleby rdzawe (najczęstsze gleby leśne) to w 73% BMśw [Ź 06 §1.3]. W świecie N 10,6 / 9,6% i 11,5 / 11,1% kolumn.

- **BMśw** (Querco roboris-Pinetum; NE Serratulo-Pinetum ze świerkiem): a1 So 50–80, Db (szyp. i bezszyp.) 10–30, Brz 5–15, zwarcie 60–80%, 22–30 m; a2 10–40% (Db, Gb na żyźniejszych, Lp, Jrz, Św NE, Bk NW); podszyt 20–50% (leszczyna, kruszyna, jarząb, jałowiec, trzmielina brodawkowata); runo 50–80%; mchy 20–60% [Ź 06 §3.2]. ZHL (tryb D): So 70, Dbb 20, Md i in. 10; So 60, Św 30, Brz 10 (NE); So 60, Bk 20, Dbb 20 (NW); pomocnicze Kl, Lp, Jrz, Gb, Os [Ź 06 §6.2].
- **LMśw**: Db 40–50, So 30–40, Bk 20–30 (W), Św (NE), Md, Lp, Jw, Brz; a2 Gb, Lp; So 28–32 m, Db 25–30 m; podszyt bogaty; runo 60–90%; mchy 10–40% [Ź 06 §2.2]. ZHL: So 50, Db 40, Md 10; Db 50, So 30, Md 20; So 40, Bk 30, Db 20, Md 10; Db 40, Św 30, Brz 20, So 10 [Ź 06 §6.2].
- Dziś paleta gospodarcza BMśw: So 650, Db 200, Brz 80, Bk/Św 70; LMśw: Db 350, So 400, Bk/Św 120, Gb/Lp 80, Brz 50 [Ź kod]. Brak Dbb, Md, Os.

| # | Miara | BMśw naturalny | BMśw gospodarczy | LMśw naturalny | LMśw gospodarczy | Źródło |
|---|---|---|---|---|---|---|
| N1 | pnie na chunk | 9–14 (kępy różnowiekowe) | drągowina 14–16, dojrzały 10–12, starodrzew 8–10 | 10–15 | drągowina 13–16, dojrzały 9–12, starodrzew 7–10 | [S; wzór 04 §6, 06 §6.1: 600–900/ha w 50 lat, 300–400/ha w 100 lat] |
| N2 | piętra | a1 22–30 bl.; a2 10–40% | a1 22–30 bl. (drągowina 11–17); a2 0–20% | a1 25–32 bl.; a2 Gb/Lp wyraźne | a1 25–30 bl.; a2 słabe | [Ź 06 §3.2, §2.2; 00 V9-k] |
| N3 | skład a1 | So 50–80, Db 10–30 (Dbb ≥ 1/3 dębów w W i S), Brz 5–15, Św 0–30 (NE), Bk 0–20 (NW) | So 60–70, Dbb 20, Md 0–10, Brz, Św (NE 30) | Db 40–50, So 30–40, Bk 0–30 (W), Św 0–30 (NE), Md, Lp, Brz | So 40–50, Db 30–40, Md 10–20, Bk 0–30 | [Ź 06 §3.2, §6.2] |
| N4 | zwarcie | 60–80% | 60–80% | 70–90% [S] | 70–85% [S] | [Ź 06 §3.2] |
| N5 | luki | 2–6% [S] | brak (gniazda dębowe w dojrzałych, 0,1–0,5 ha) | 3–8% [S, jak grąd] | brak | [Ź 06 §6.1] |
| N7 | podszyt | 20–50% | 10–30% | 20–50% [S] | 10–30% | [Ź 06 §3.2] |
| N8 | runo (M4) | 50–80%, borówka płatami, orlica | jw. | 60–90% | jw. | [Ź 06 §2.2, §3.2] |
| N9 | mchy | 20–60% | 20–60% | 10–40% | 10–40% | [Ź 06 §2.2, §3.2] |
| N10 | martwe drewno | ok. 1 obiekt (bór), 30–80 m³/ha [S] | 0,1–0,25 kawałka + 1–2 pniaki, ok. 5 m³/ha | ok. 1,5 obiektu [S], 50–100 m³/ha | 0,25 + 1–2 pniaki, 8–12 m³/ha [S] | [Ź 06 §4.3] |

### 2.2 Kwaśne dąbrowy (Quercion robori-petraeae, N2000 9190)

- **Zespoły i zasięg** [Ź 06 §3.2, §3.7]: Calamagrostio arundinaceae-Quercetum petraeae (Wielkopolska, Śląsk, Dolny Śląsk, Ziemia Lubuska; stoki morenowe), Fago-Quercetum petraeae (Pomorze), Betulo-Quercetum roboris (Pomorze Zach. i Środk., wybrzeże), Molinio-Quercetum (LMw, Łódzkie, Wielkopolska, Śląsk; gleby glejowe), Luzulo luzuloidis-Quercetum petraeae (pogórza: Kaczawskie, Ślęża, Jura, Świętokrzyskie, Pogórze Karpackie; suche stoki S i W). STL: LMśw, LMw (uboższe). Wysokość: niż do ok. 500 m.
- **Jak wpiąć**: wariant (zespół) w `mixed_forest` (nowy biom zmienia klasyfikator i udziały M2, F-d [Ź 00 F-d]); warunek: zasięg Dbb (`SpeciesRanges.sessileOak`: O ≥ 0,35 lub P ≥ 0,4, H ≤ 600) i wypukłość/stok S; Molinio-Q. na wilgotnej części LMw; Betulo-Q. przy wysokim O. Udział [S]: 15–25% lasu mieszanego w zasięgu Dbb, poza nim ok. 5% (Molinio-Q.). Jedno miejsce w `Association` (`ACIDOPHILOUS_OAK`) wystarczy, odmiany przez flagi zasięgu i wilgotność.
- **Skład**: Calamagrostio-Q./Fago-Q.: a1 Dbb 60–90 (+ Bk 10–30 w Fago-Q.), So, Brz; 18–28 m; zwarcie 60–80%; a2 Bk, Gb słabo. Betulo-Q.: Db szyp. 40–70, Brz brodawkowata i omszona 20–40; 18–25 m. Molinio-Q.: Db szyp. 60–90, Brz omszona, So, Os, Ol. Luzulo-Q.: Dbb 70–95, Bk, So, Brz; 15–25 m, zwarcie 60–80% [Ź 06 §3.2, §3.7].
- **Podszyt**: kruszyna, jarząb, leszczyna, jałowiec, buk i dąb w podroście 10–30%; Betulo-Q. z wiciokrzewem pomorskim (pnącze) [Ź 06 §3.2].
- **Martwe drewno**: dąb umiera stojąc (posusz, złomy konarów, dziuple), rzadko wykroty [Ź 06 §9.2].
- **Tryb D**: drzewostany dębowe i dębowo-sosnowe LMśw (ZHL „Db 50, So 30, Md i in. 20”) [Ź 06 §6.2]; często sośnina na tym siedlisku (§4.4).

### 2.3 Świetlista dąbrowa (Potentillo albae-Quercetum, *91I0)

- **Zasięg**: Polska E i środkowa (Mazowsze: Puszcza Biała, obrzeża Kampinosu; Lubelszczyzna, Roztocze, Wyżyna Małopolska, Niecka Nidziańska, Białowieża reliktowo, Wielkopolski PN); Lśw, LMśw, Lwyż na ciepłych stokach; zanika bez wypasu [Ź 06 §3.7]. Pokrewne: Sorbo torminalis-Quercetum (Ślęża, Bardzkie, Jura; z brekinią) i jedyne stanowisko dębu omszonego w Bielinku (pominąć) [Ź 06 §3.7].
- **Jak wpiąć**: wariant w `oak_hornbeam_forest` i `mixed_forest` na stokach S i wypukłościach w części kontynentalnej (O < 0,4) [S]; udział 1–3% tych biomów [S]; w trybie D rzadziej (zarasta grabem). Jedno miejsce w `Association`.
- **Skład**: a1 Db szyp. i bezszyp. 60–90, So 10–30, Brz, Os, Lp, Gb (wkraczający); 18–25 m; **zwarcie 50–70%**; podszyt 5–20% (leszczyna, trzmielina brodawkowata, głóg, jałowiec, dereń, tarnina, szakłak, róża, berberys); runo 70–100%, bardzo bogate (50–80 gatunków; M4) [Ź 06 §3.7].
- **Wartość dla gracza**: jasny las z wielkimi dębami i kwiecistym runem; mało pni na chunk.

### 2.4 Lasy borealne NE: świerczyny i bory ze świerkiem („polska tajga”)

- **Zasięg**: Polska NE (Białowieża, Puszcza Knyszyńska, Augustowska, Romincka, Borecka, Suwalszczyzna) — naturalny zasięg świerka niżowego; w świecie flaga świerka O < 0,3 (38–41% lądu ma naturalny świerk) [Ź 06 §1.6, §3.3; 03 §3.2].
- **Zespoły** [Ź 06 §3.2, §3.3]:
  - Querco-Piceetum (LMw/BMw): a1 Św 40–70, So 10–30, Db 10–20, Brz omszona, Ol, Os; 25–32 m; a2 Św, Gb, Lp.
  - Sphagno girgensohnii-Piceetum (LMb/BMb, „świerczyna na torfie”): a1 Św 60–90, 15–25 m, Brz omszona 10–30; zwarcie 50–70%; mchy 90–100%.
  - Vaccinio-Piceetum (BMśw/BMw): Św 80–100, So, Brz, Os; 25–32 m; borówka 40–70%.
  - Serratulo-Pinetum (BMśw NE): So 50–70, Św 10–30, Db 10–20, Brz, Os; 25–30 m.
- **Stan**: palety mają już alternatywę „świerk zamiast buka/dębu” przy fladze świerka [Ź kod], więc Serratulo-Pinetum jest przybliżony. Brak lasu, w którym **świerk panuje** na niżu.
- **Jak wpiąć**: wariant w `mixed_forest` (Querco-Piceetum na wilgotnej części), w `bog_woodland` i `alder_carr` na LMb (Sphagno-Piceetum) oraz w `mixed_pine_forest` (Vaccinio-Piceetum) przy fladze świerka i O < 0,3 [S]; udział [S]: 30–50% LMw, ok. 20% LMb, 10–20% BMśw w tym zasięgu. Jedno lub dwa miejsca w `Association`.
- **Martwe drewno**: świerk to główny gatunek wykrotów (płytki talerz 10–40 cm) i posuszu kornikowego [Ź 06 §9.2]; w BPN świerk daje 37% ubytku drzewostanu [Ź W-eko §0.5]. Na kłodach odnowienie świerka w rzędach [Ź 06 §3.3].
- **Tryb D**: drzewostany Św-So, Św-Db-So (ZHL BMw, LMw: „So 40, Św 30, Db 20, Brz 10”) [Ź 06 §6.2].

### 2.5 Grądy: warianty regionalne i grąd zboczowy

- Trzy grądy wikaryzujące [Ź 06 §3.5]: Tilio-Carpinetum (środek, E i S; a1 Db 20–50, Lp 10–40, Kl, Js, Św NE do 30, Jd S; a2 Gb 40–90), Galio sylvatici-Carpinetum (W i SW; a1 Db szyp. i bezszyp. 30–60, Lp 10–30, **Bk do 30**, Js, Jw; bez świerka), Stellario holosteae-Carpinetum (Pomorze; Db szyp. 40–70, Bk 10–30, Lp, Js, Kl, Jw, Brz; a2 Gb 30–70). Różnice drzew dają dziś flagi buka i świerka [Ź kod]; brakuje Dbb w Galio-C. i czereśni, jabłoni, klonu polnego (Ch Carpinion [Ź 06 §3.5]). **Bez nowego wpisu `Association`** (zasięg z O i flag).
- **Grąd zboczowy** (Acer platanoides-Tilia cordata, 9170-3): Lp 40–70, Kl, Db, Wz górski, Gb; strome zbocza dolin Wisły, Odry, Bugu, jezior mazurskich, wąskie pasy [Ź 06 §3.5]. Zespół `SLOPE` istnieje, ale `tree_stand` nie ma dla niego reguły [Ź kod] — wystarczy paleta (bez nowego miejsca).
- Klonowo-lipowe lasy stokowe Sudetów (Aceri-Tilietum, lipa szerokolistna) — M5 (Sudety) [Ź 06 §3.5].

### 2.6 Brzeziny i osiczyny (drzewostany pionierskie i przedplonowe)

- **Fakt**: brzoza panuje na 7,5% powierzchni lasów (tyle co dąb), osika ok. 0,4% (dw) [Ź 06 §1.2]; gatunki przedplonowe na gruntach porolnych: sosna, modrzew, brzoza, olsza, osika [Ź 06 §6.1]; ZHL Bw/BMw: „Brz 50, Św 30, So 20”, „Brz 50, Św 20, So 20, Dbb 10” [Ź 06 §6.2].
- **Jak wpiąć**: nie jako zespół, tylko jako **typ drzewostanu gospodarczego** (wydzielenie z panującą brzozą) w Bśw, BMśw, LMśw, Bw, BMw: [S] 8–10% wydzieleń gospodarczych tych lasów, głównie drągowiny i dojrzałe (brzoza: wiek rębności 80, max 100–150) [Ź 06 §9.2]. Osika: domieszka 1–5% w BMśw, LMśw, LMw i grupy klonalne na skrajach, w lukach i na zrębach [S; 06 §9.2: odrośla korzeniowe].
- **Sukcesja** (wrzosowisko, tryb D na porzuconych gruntach): brzoza, osika, sosna-samosiew, jałowiec; [S] 0,5 → 1–2 drzewa na chunk w płatach.
- **Martwe drewno**: brzoza — złomy i posusz, kora zostaje jako biała „rura” [Ź 06 §9.2]; osika — zgnilizna rdzenia, złomy, dziuple [Ź 06 §9.2].

| # | Miara | Brzezina (drągowina / dojrzała, gospodarcza) | Źródło |
|---|---|---|---|
| N1 | pnie na chunk | 15–20 / 10–14 | [S; brzoza 8–12 m korony wolnostojącej, 4–6 w zwarciu, 06 §9.2] |
| N2 | wysokość a1 | 12–17 / 18–25 bl. | [Ź 06 §9.2] |
| N3 | skład a1 | Brz 50–80, So 10–30, Św 0–30 (NE), Os 0–10 | [Ź 06 §6.2] |
| N4 | zwarcie | 60–80% (korony ażurowe) | [S] |
| N7 | podszyt | 10–30% (kruszyna, jarząb) | [S; 06 §2.2] |
| N9 | mchy | 20–60% | [S] |
| N10 | martwe drewno | 0,25 kawałka + 1–2 pniaki | [Ź 04 §6 wzór] |

### 2.7 Lasy regionalne gór i wapieni (poza M3: krajobrazy M5)

Te lasy potrzebują krajobrazów, których świat jeszcze nie ma (Sudety, Bieszczady, Pieniny, Jura, Roztocze jako osobne typy) [Ź 01 §8 M5]. M3 przygotowuje tylko gatunki i formy z kolumny „gatunek”.

| Las | Gdzie, wysokość | Drzewostan | Gatunek / forma do przygotowania w M3 | Źródło |
|---|---|---|---|---|
| buczyna storczykowa (Carici-Fagetum, Cephalanthero-Fagenion) | Pieniny, Tatry Zach., Jura, Niecka Nidziańska, Wolin, Kaszuby; rędziny | Bk 60–90, Jd, Jw, So, Lp szerokolistna, cis; 15–28 m, zwarcie 60–80% | cis, lipa szerokolistna | [Ź 06 §3.6] |
| jaworzyna z języcznikiem (Phyllitido-Aceretum) | wapienne żleby: Pieniny, Tatry Zach., Jura, Sudety | Jw 40–80, Bk, Jd, Wz górski, Lp szer., Js | wiąz górski | [Ź 06 §3.8] |
| jaworzyna karpacka (Sorbo-Aceretum) | 1000–1400 m na piargach: Tatry, Babia Góra, Gorce, Bieszczady | Jw 50–80, Jrz 10–30; krzywe 8–18 m, zwarcie 40–70% | forma „krzywulec” jaworu | [Ź 06 §3.8] |
| buczyna ziołoroślowa (Aceri-Fagetum, „krzywulcowa”) | górna granica lasu Bieszczad 1100–1250 m, Babia Góra, Śnieżnik | Bk 40–70 karłowaty 5–15 m, Jw 20–50 | forma `DWARF`/krzywulec buka | [Ź 06 §3.8; 05 §5] |
| olszyna zielona (Pulmonario-Alnetum viridis) | Bieszczady 1100–1250 m | olsza zielona 2–4 m | krzew olsza zielona | [Ź 06 §3.4] |
| świerczyny Sudetów (Calamagrostio villosae-Piceetum), kosodrzewina sudecka | Karkonosze 1000–1250 m, kosodrzewina 1250–1450 m (granice o ok. 250 m niższe niż w Tatrach) | Św 90–100; modrzew sudecki do 850 m | zasięg modrzewia, brzoza karpacka | [Ź 06 §2.4, §3.4; 05 §5] |
| reliktowe laski sosnowe (Erico-Pinion) | Pieniny (Sokolica), Tatry Zach. | So 8–15 m na skałkach | forma sosny skalnej (`STUNTED` wystarczy) | [Ź 06 §3.1] |
| torfowiska górskie z kosodrzewiną i sosną drzewokosą (Pino mugo-Sphagnetum) | Kotlina Nowotarska, Karkonosze, Izery | kosodrzewina 30–70%, sosna drzewokosa, Św karłowaty | sosna drzewokosa = forma sosny | [Ź 06 §3.4] |
| bór trzcinnikowy (Calamagrostio villosae-Pinetum) | Bory Dolnośląskie, Góry Stołowe | So + Św, Brz | — | [Ź 06 §3.1] |

Wyjątek: Kotlina Nowotarska (Podhale) już istnieje w świecie z Tatrami (TT1, TT7) [Ź 04 „Stan po TT7”]; torfowiska z kosodrzewiną mogą wejść razem z Tatrami, jeśli klasyfikator da tam torfowisko (do sprawdzenia w raporcie technicznym).

### 2.8 Drzewa poza lasem

**Krajobraz rolniczy trybu D** (pole, łąki). W Polsce grunty orne 36–40%, łąki i pastwiska 10–11% powierzchni [Ź 05 §6]. Dokumenty nie podają gęstości zadrzewień śródpolnych; liczby poniżej to [S].

| Element | Gatunki | Gęstość [S] | Gdzie | M3 czy później |
|---|---|---|---|---|
| samotne drzewa na polu | grusza polna (ikona miedzy), dąb szypułkowy, lipa, czereśnia | 0,02–0,05 drzewa na chunk pola (1 na 20–50 chunków) | pole przy nach < 5° | M3 (forma `SOLITARY`) |
| kępy śródpolne (remizy) | dąb, grusza, brzoza, osika, sosna; krzewy głóg, tarnina, róża, bez czarny | 1 kępa 10–30 m na 50–100 chunków | pole, wypukłości, oczka | M3 drzewa, krzewy M4 |
| wierzby głowiaste | wierzba biała (ogłowiona na 2–3 m) [Ź 06 §9.2] | rzędy co 5–8 m przy rowach i ciekach klasy C, na łąkach wilgotnych | łąka wilgotna, szpaler `tree_row` | M3 (forma `POLLARD`) |
| miedze i aleje przydrożne | grusza, czereśnia, lipa, klon, topola | linie | wymagają działek i dróg | M8 (tryb rolniczy, infrastruktura) [Ź 01 §8] |

**Torfowisko niskie i przejściowe** (`fen`): pojedyncze karłowate sosny, brzozy omszone, wierzba szara i uszata, kruszyna na skraju [Ź 06 §3.12]; łozowiska to stadium sukcesji turzycowisk ku olsom [Ź 06 §3.10]. Propozycja [S]: 0,15–0,3 drzewa na chunk (Brz omszona 600, olsza 250, sosna 150, forma niska), krzewy łozy w M4.

**Torfowisko wysokie**: na kopule bezdrzewne lub karłowate sosny 1–5 m, na obrzeżach (okrajek) sosna i brzoza omszona, bór bagienny [Ź 06 §3.12]. Dziś 0,3 sosny niskiej; propozycja [S]: dodać brzozę omszoną 20–30% i rampę gęstości od środka kopuły (0) do okrajka (1–2 na chunk).

**Wrzosowisko**: sukcesja brzozy, osiki, sosny, jałowczyska na porzuconych pastwiskach (Kampinos, Kurpie, Podlasie, Bory Tucholskie) [Ź 06 §3.11].

**Wydmy, wybrzeże**: stan wystarczający (sosna wiatrowa F7). Sosna czarna i rokitnik nasadzane — M8 i M4.

---

## 3. Gatunki drzew

### 3.1 Co jest dziś w `Species` [Ź kod]

| Gatunek | Planer `tree/` | Drewno | Uwagi |
|---|---|---|---|
| sosna, świerk, brzoza, dąb szypułkowy, buk, grab, lipa, jesion, klon zwyczajny | tak (wycinek) | sosna, grab, lipa, buk, jesion, klon — własne (P2, FA7, FA8); dąb, brzoza, świerk — wanilia | brzoza = też brzoza omszona (forma `MULTI_STEM`) [Ź 00 F-b] |
| olsza czarna, wiąz, jodła, jawor, wierzba biała, olsza szara, jarząb | tak (F2–F6) | własne | wiąz = jeden gatunek dla trzech [Ź 00 F-b] |
| topola | tak (F5) | wanilia (`poplar_log`) | jedna dla białej i czarnej „do M3” [Ź kod `TreeTrunk`] |
| limba, modrzew | tak (TT4) | własne | tylko Tatry |
| dąb bezszypułkowy, cis | **nie** | — | stałe bez bloków |
| krzewy: kosodrzewina, wiklina, leszczyna, jałowiec, kruszyna, czeremcha | tak (cienkie formy) | patyki | bluszcz (`IVY`) bez bloków |

Razem 21 drzew (19 z planerem) i 7 krzewów. 15 drewien moda z pełnym zestawem (FA7: drzwi, klapa, półka, tabliczki; FA8: łodzie) [Ź BRIEF FA7, FA8]; zasada U-8 / D2: **bez własnego drewna, gdy wanilia ma odpowiednik** (topola → `poplar_log`) [Ź kod `TreeTrunk`]. Wanilia 26.3 ma też drewno wiśni (`cherry`), więc czereśnia nie potrzebuje własnego drewna [S].

### 3.2 Kandydaci do M3

Priorytet: **1** = odblokowuje składy najczęstszych siedlisk albo duży zysk widoczności; **2** = ważny dla jednego lasu lub krajobrazu D; **3** = rzadki, realizm. Wysokości i pierśnice z `06` §9.2 i §7.1; liczby „planer” to propozycja `ByAge` (drągowina / dojrzały / starodrzew, wysokość w blokach i pierśnica w cm) w stylu istniejących (dąb 15/27/31 bl., 14/45/78 cm [Ź kod `SpeciesShape`]) [S].

| P | Gatunek | Decyzja | Gdzie (siedliska, zasięg) | H typ / max (m) [Ź 06 §9.2] | Planer `ByAge` [S] | Pokrój, korona | Kora | Jesień / zima | Drewno |
|---|---|---|---|---|---|---|---|---|---|
| 1 | **dąb bezszypułkowy** *Quercus petraea* | nowy kształt dla stałej `SESSILE_OAK` | BMśw, LMśw, kwaśne i świetliste dąbrowy, grąd Galio-C.; W, S, Pomorze; do 600 m | 25–30 / ~40; d 40–80 | 15/26/30; 13/40/70 | regularniejsza i węższa niż szyp., pień prosty, przechodzi w koronę | jak szyp., płytsze bruzdy | żółtobrązowa; marcescencja młodych jak dąb | dąb wanilii |
| 1 | **modrzew** poza Tatrami *Larix decidua* (ssp. *polonica*, var. *sudetica*) | zasięg i palety (gatunek jest) | domieszka Md 10–20 w składach ZHL na całym niżu (sadzony); naturalnie Świętokrzyskie, Sudety do 850 m | 25–35 / ~45 | jest (15/28/32) | luźna stożkowa, gałęzie poziome | gruba, spękana | **złoty X–XI**, zimą nagi | własne (jest) |
| 1 | **osika** *Populus tremula* | nowa stała `ASPEN` | domieszka BMśw, LMśw, LMw, Lśw; pionier zrębów, luk, skrajów; cała Polska | 20–28 / 41; d 30–50 | 15/24/28; 12/32/50 | luźna, wysoka, wąska; grupy klonalne z odrośli korzeniowych (jak odrośla olszy F2) | zielonkawoszara gładka z rombowymi przetchlinkami, u dołu czarna | **żółta do czerwonopomarańczowej** (X); drżące liście (opcja klienta) | topola wanilii (ten sam rodzaj) |
| 2 | **topola czarna** *Populus nigra* | `POPLAR` = czarna (bez zmiany id) | Salicetum albae, Populetum albae, doliny dużych rzek | 25–35 / ~40; d 80–150 | 18/31/36; 16/60/110 | ogromna, rozłożysta, nieregularna; guzy i narośla | ciemnoszara-czarna, głęboko bruzdowana | żółta (X–XI) | topola wanilii |
| 2 | **topola biała** *Populus alba* | nowa stała `WHITE_POPLAR` | Populetum albae (30–70%); wyższe partie międzywala | 25–30 / 35–40; d 60–120 | 17/28/33; 15/50/85 | szeroka nieregularna; kępy klonalne | biało-szara z czarnymi rombami, u dołu czarna | liście białe od spodu (srebrne drzewo), żółte jesienią | topola wanilii |
| 2 | **wierzba głowiasta** | forma `POLLARD` wierzby białej (nie gatunek) | rowy, miedze, łąki wilgotne, brzegi cieków (D) | ogłowiona na 2–3 m [Ź 06 §9.2] | pień 2–3 bl., d 50–100, głowa pędów | „głowa” prostych pędów | jak wierzba | jak wierzba | wierzba (jest) |
| 2 | **czereśnia ptasia** *Prunus avium* | nowa stała `WILD_CHERRY` | Ch Carpinion; domieszka „Czr” w Lśw, Lw, Lwyż; skraje, zadrzewienia | 15–25 / ~30; d 25–50 | 13/20/24; 12/30/45 | wąsko jajowata, **okółkowe piętra gałęzi** | **czerwonobrązowa lśniąca, poziome pasy i przetchlinki** | kwitnie biało IV (przed liśćmi), jesień czerwonopomarańczowa | wiśnia wanilii (`cherry`) |
| 2 | **klon polny** *Acer campestre* | nowa stała `FIELD_MAPLE` | a2 łęgu wiązowo-jesionowego i grądów S i W (do Wisły), zarośla, miedze | 10–15 / 20; d 20–40 | 8/13/16; 10/25/40 | kulista, gęsta, często wielopniowa | korkowe listwy na pędach | **złotożółta** (X) | klon (jest, ten sam rodzaj) |
| 2 | **grusza polna** *Pyrus pyraster* | nowa stała `WILD_PEAR` | grądy, dąbrowy, skraje, miedze; S i środek | 8–15 / ~20; d 20–40 | 7/11/14; 10/25/40 | kulista/stożkowa, ciernista; wolnostojąca na polu | ciemnoszara w drobne prostokątne płytki | kwitnie biało V; jesień czerwonopomarańczowa | LITE własne [S] |
| 2 | **brzoza omszona** *Betula pubescens* | nowa stała `DOWNY_BIRCH` (dziś forma brzozy) | Bb, BMb, LMb, Bw, Ol, brzeziny bagienne, torfowiska; ssp. *carpatica* w górach | 12–20 / 25–30; d 15–35 | 11/17/20; 9/22/34 | często krzywa, wielopniowa; gałązki nie zwisają | biało-szara matowa, bez czarnych bruzd u dołu | żółta (X) | brzoza wanilii |
| 2 | **cis** *Taxus baccata* | kształt dla stałej `YEW`, nowy archetyp | podszyt i a2 buczyn pomorskich, jedlin, Pienin, Beskidów; rezerwaty (Wierzchlas 3500 cisów); `SpeciesRanges.yew` | 5–15 / ~20; d 20–50 | 4/8/12; 10/30/60 (bardzo wolny) | gęsta, ciemna, wielopniowa, korona od ziemi; najbardziej cienioznośny | czerwonobrązowa, łuszcząca się płatami; pień żłobkowany | zimozielony; czerwone osnówki IX–X; trujący | LITE własne [S] |
| 3 | **jabłoń dzika** *Malus sylvestris* | nowa stała `CRAB_APPLE` | grądy, dąbrowy, skraje, zarośla; ZHL „Jb” | 5–10 / 15; d 15–40 | 5/8/10; 10/20/35 | kulista, krzywa | — | kwitnie biało-różowo V; jabłuszka IX–X; jesień żółta | LITE własne albo bez drewna (decyzja) |
| 3 | **wierzba iwa** *Salix caprea* | nowa stała `GOAT_WILLOW` | zręby, skraje, przydroża; pionier; cała Polska | 6–12 / 15 | 6/9/11; 8/18/28 | drzewko/krzew, szeroka | — | **srebrne bazie III–IV** (pierwszy pożytek wiosny) | wierzba (jest) |
| 3 | **brekinia** *Sorbus torminalis* | nowa stała razem ze świetlistą dąbrową | ciepłolubne dąbrowy (Ślęża, Jura, Wielkopolska, Kujawy); chroniona | 10–20 | 10/16/20; 12/30/45 | — | — | pomarańczowoczerwona | jarząb (jest) |
| 3 | wiąz górski / polny / szypułkowy | **zostaje `ELM`**; forma nabiegów deskowatych dla łęgów | górski: góry, jaworzyny; polny: łęgi i grądy S i W; szypułkowy: łęgi | 15–35 | jest | szypułkowy: deskowate nabiegi | — | żółta | wiąz (jest) |
| 3 | lipa szerokolistna *Tilia platyphyllos* | wariant lipy w M5 (Sudety, Pieniny, Jura) | — | jak lipa | — | — | — | — | lipa |
| 3 | wierzba krucha *Salix fragilis* | forma wierzby białej (wielopniowa) | łęgi wierzbowe | 10–20 / ~25 | — | wielopniowa, gałązki łamliwe | — | — | wierzba |
| — | sosna drzewokosa, brzoza karłowata i niska, olsza zielona, jarząb szwedzki i mączny | M5 (krajobrazy gór i torfowisk) | — | — | — | — | — | — | — |

**Cechy dla planera z tabeli, których dziś brakuje** [S]: grupy klonalne z odrośli korzeniowych (osika, topola biała, wiąz polny) — mechanizm odrośli olszy z F2 rozszerzony na korzenie; okółkowe piętra gałęzi liściastego drzewa (czereśnia) — z archetypu jodły; głowa pędów (wierzba głowiasta); korona od ziemi i wiele pni (cis) — nowy archetyp; drzewo ciernisto-krzywe wolnostojące (grusza, jabłoń). Marcescencja nowych gatunków: tylko dąb bezszypułkowy (jak dąb). Zimozielony: tylko cis.

### 3.3 Krzewy drzewiaste: M3 czy M4

Podszyt to M4 (`docs/01` §8). W M3 tylko krzewy potrzebne drzewom poza lasem i zrębom [S]:
- M3: głóg (krzew drzewkowaty 2–10 m na skrajach i w kępach śródpolnych), tarnina (łany przy kępach) — tylko jeśli kępy śródpolne wchodzą do M3; inaczej razem z nimi do M4.
- M4: bez czarny i koralowy, dereń świdwa, trzmielina, kalina, porzeczki, malina, jeżyna, wierzba szara i uszata (łoza), róża, szakłak, ligustr, berberys, żarnowiec, wawrzynek, wiciokrzewy, olsza zielona [Ź 06 §7.2].
- Bluszcz: M4, mechanizmem pnącza chmielu z F5 (na pniach, zimozielony; obficie w grądzie Galio-C. i buczynach W) [Ź 06 §3.5; kod `SpeciesRanges.ivy`].

### 3.4 Lista docelowa FULL i LITE (D1)

D1 rozstrzygnięto dla wycinka (LITE sosny); lista dla wszystkich gatunków miała przyjść w M3 [Ź 00 D1]. FA7–FA8 dały pełny zestaw 15 drewnom (zakres do potwierdzenia, G.62-c) [Ź BRIEF FA7]. Propozycja [S]:

| Zestaw | Gatunki | Uzasadnienie |
|---|---|---|
| FULL (własne, jest) | sosna, grab, lipa, buk, jesion, klon zwyczajny, olsza czarna, wiąz, jodła, jawor, wierzba biała, olsza szara, jarząb, limba, modrzew (15) | potwierdzić G.62-c bez zmian |
| FULL wanilii (bez własnego drewna) | dąb szyp. i bezszyp. (dąb), brzoza i brzoza omszona (brzoza), świerk, topola czarna, topola biała, osika (topola), czereśnia (wiśnia) | zasada U-8: wanilia ma odpowiednik |
| drewno rodzaju (bez nowego zestawu) | klon polny → klon; wierzba iwa, wierzba krucha → wierzba; brekinia → jarząb | ten sam rodzaj, podobne drewno; mniej bloków w rejestrze |
| LITE (kłoda, drewno, okorowane, deski, liście, sadzonka) | cis, grusza (+ jabłoń, jeśli dostaje drewno) | rzadkie, ale rozpoznawalne drewno; FULL później jako opcja (jak sosna w O3) |

---

## 4. Las gospodarczy

### 4.1 Klasy wieku

| Klasa | Udział (LP, WISL 2015–2019) | W grze dziś (V9-b) | Propozycja gospodarczych [S] |
|---|---|---|---|
| powierzchnia niezalesiona (zręby, halizny) | 2,6% LP, 4,7% prywatne [Ź 06 §1.4] | brak | 3% |
| I (1–20 lat: uprawa 1–10, młodnik 10–20) | ok. 8–9% [Ź 06 §1.4 dw] | brak | uprawa 4%, młodnik 5% |
| II (21–40, drągowina) | ok. 15% [Ź 06 §1.4 dw] | drągowina 20% | 16% |
| III–IV (41–80) | 23,1% + 20,4% [Ź 06 §1.4] | dojrzały 58% | 52% |
| V i starsze (> 80) | V ok. 15% (dw) + > 100 lat 13,9% LP [Ź 06 §1.4] | starodrzew 22% | 20% |

Lasy naturalne (15%) bez klas I i zrębów; młode pokolenie tylko w lukach (jak dziś).

### 4.2 Uprawy i młodniki

- **Definicje ZHL**: uprawa — do zwarcia koron (ok. 1–10 lat), młodnik — od zwarcia do początku wydzielania (ok. 10–20 lat), drągowina 20–40 lat, pnie 7–20 cm [Ź 06 §6.1].
- **Więźba** (dw): sosna 1,5 × 0,5–0,7 m (8–10 tys./ha), dąb 1,2–1,5 × 0,5 m (6–8 tys./ha), buk 1,5 × 1 m, świerk 2 × 1,5 m (3–4 tys./ha), modrzew 3 × 2 m, jodła pod osłoną [Ź 06 §6.1].
- **W grze** [Ź 06 §6.4]: rzędy co 2 bloki, drzewka 1–3 bloki; bruzdy w glebie (na zmianę odsłonięta gleba i ściółka); często płot 2 m (płoty to infrastruktura, M8 [Ź 06 §10.22; 01 §8]). Młodnik: rzędy jeszcze widoczne, zwarte korony, ciemno, bez runa [S].
- **Liczby do karty** [S]: uprawa sosny 64–128 drzewek na chunk (rzędy co 2 bl., w rzędzie co 1–2 bl.; rzeczywiście 205–256 na chunk przy 1:1) o wysokości 1–3 bl.; młodnik 40–80 na chunk, 3–8 bl., zwarcie 80–100%; drągowina jak dziś (14–16) [Ź 04 §6 N1]. Liczba obiektów w uprawie to ryzyko wydajności (raport wydajności): młode drzewa to małe obiekty bez korzeni i martwego drewna.
- **Gatunki upraw według siedliska**: składy odnowień ZHL (Tab. 3) [Ź 06 §6.2]; w trybie D z modrzewiem, Dbb i osiką z sekcji 3.

### 4.3 Zręby

| Forma rębni zupełnej | Szerokość | Pow. max | Gdzie | Źródło |
|---|---|---|---|---|
| Ia wielkopowierzchniowa | 61–80 m | 6 ha | lite sośniny, brzozowo-sosnowe | [Ź 06 §6.1] |
| Ib pasowa | 31–60 m | 4 ha | lite drzewostany światłożądne | [Ź 06 §6.1] |
| Ic smugowa | 15–30 m | 2 ha | lite świerczyny | [Ź 06 §6.1] |

- Głównie bory i olsy; **nie przy źródliskach, rzekach i jeziorach**; biogrupy starodrzewu ≥ 6 arów, razem do 5% zrębu (1–2 kępy po ok. 25 m) [Ź 06 §6.1].
- Na zrębie: pniaki w regularnym rozstawie poprzedniego drzewostanu (300–400/ha w 100 lat → 8–10 pniaków na chunk [Ź 06 §6.1, przeliczenie]), stosy gałęzi, zachwaszczenie (trzcinnik, wrzos, malina, jeżyna, naparstnica, wierzbówka — M4) [Ź 06 §6.4]. Martwe drewno klasy I: 3,6 m³/ha, w 60% pniaki [Ź 06 §4.3].
- Rębnie złożone (dąb, buk, jodła): gniazda 0,1–0,5 ha z młodym pokoleniem pod osłoną [Ź 06 §6.1] — gniazda buka i jodły są (`StandProfile.BEECH`, `FIR`, `MONTANE_*`); brakuje **gniazd dębowych w sośninach BMśw/LMśw** [S].
- Skala zrębu: wydzielenia rosną z k (240 m·k), a luki są 1:1 (PW-12) [Ź 00 V9-a, V9-c]; zrąb to wycinka całego wydzielenia lub pasa, więc [S] szerokość w m·k jak wydzielenia, z minimum ok. 15 bloków (zrąb musi być czytelny w GAMEPLAY).

### 4.4 Drzewostany jednowiekowe i monokultury

- Wydzielenie gospodarcze ma już jedną klasę wieku (ols od F2, reszta od V9) [Ź kod `StandProfile`].
- **Pinetyzacja**: sośnina na siedlisku lasowym (BMśw/LMśw w stanie zniekształconym, runo trawiaste z trzcinnikiem) [Ź 06 §2.1] — w trybie D [S] 20–30% wydzieleń gospodarczych LMśw i Lśw z okapem sosnowym. Powojenne zalesienia 933,5 tys. ha → dziś wielkie, jednowiekowe sośniny 55–80 lat na gruntach porolnych [Ź 06 §1.4].
- **Picetyzacja**: świerczyny sadzone poza zasięgiem (Sudety, Śląsk, Beskid Śląski i Żywiecki; na niżu „świerk tylko sadzony”) [Ź 06 §1.6, §3.3] — w trybie D [S] 5–10% wydzieleń gospodarczych BMśw/LMśw poza flagą świerka, w rzędach.
- **Przedplony**: brzoza, osika, modrzew, olsza na porolnych [Ź 06 §6.1] (sekcja 2.6).
- **Domyślny las gracza**: gospodarcza sośnina 40–80 lat, sosny 18–26 bl., rozstaw 3–5 bl. [Ź 06 §10.4] — jest od wycinka.

### 4.5 Tryby N i D

- Tryb N: roślinność potencjalna (lesistość ok. 99%), ale drzewostany też według suwaka D9 (85% gospodarczych) [Ź kod]. Pytanie do planu (§6): czy tryb N ma być w 100% naturalny.
- Tryb D: zręby, uprawy, pinetyzacja, picetyzacja, brzeziny przedplonowe i drzewa poza lasem tylko tu albo tu znacznie częściej [S].

### 4.6 Gatunki obce (M8)

`docs/01` §8: „M8 — tryby świata i dynamika: tryb rolniczy, infrastruktura leśna, gatunki obce, dynamika lasu”. Wszystkie poniżej to **M8**; M3 tylko nie zamyka drogi (palety przyjmują nowe gatunki jednym wpisem).

| Gatunek | Rola w lasach Polski | Źródło |
|---|---|---|
| daglezja *Pseudotsuga menziesii* | domieszka „Dg” w ZHL LMśw, Lśw; najwyższe drzewo Polski 59,4 m | [Ź 06 §6.2, §11] |
| sosna wejmutka *Pinus strobus* | sadzona w lasach gospodarczych (brak liczb w dokumentach) | [S] |
| dąb czerwony *Quercus rubra* | inwazyjny w borach; czerwone liście X | [Ź 06 §7.1] |
| robinia akacjowa *Robinia pseudoacacia* | inwazyjna na piaskach W Polski; ok. 0,3% (dw) | [Ź 06 §1.2, §7.1] |
| sosna czarna *Pinus nigra* | wydmy nadmorskie, wapienie | [Ź 06 §7.1] |
| topola kanadyjska *P. × canadensis* | aleje, plantacje w dolinach | [Ź 06 §7.1] |
| czeremcha amerykańska, klon jesionolistny | inwazyjne krzewy/drzewa borów W i łęgów | [Ź 06 §7.2] |

Łącznie obce ok. 1–3% lasów, głównie zachód [Ź 06 §10.21, §7.1].

---

## 5. Proponowana kolejność

Ocena: **P** = powierzchnia w lasach Polski, **W** = widoczność w świecie moda (udział kolumn w N i D, W1), **G** = wartość dla gracza (rozpoznawalność, pory roku, drewno). Skala 1–3 [S].

| # | Zakres | P | W | G | Uzasadnienie |
|---|---|---|---|---|---|
| 1 | **Las gospodarczy**: klasa I (uprawy w rzędach, młodniki), zręby z pniakami i biogrupami, nowe udziały klas wieku, pinetyzacja i picetyzacja (D) | 3 | 3 | 3 | ok. 85% lasu świata to las gospodarczy; „polski las” z rzędami i zrębami; bez nowych gatunków; dotyka wszystkich 18 lasów (ryzyko wydajności upraw) |
| 2 | **Dąb bezszypułkowy, modrzew poza Tatrami, osika** + palety BMśw/LMśw według ZHL + **karta norm BMśw i LMśw** | 3 | 3 | 2–3 | BMśw + LMśw ok. 37% lasów Polski i ok. 22% kolumn świata N; modrzew złoty jesienią i osika czerwona to widoczne kolory; karta to stały test |
| 3 | **Brzeziny i osiczyny** (typ wydzielenia gospodarczego, sukcesja na wrzosowiskach) | 3 | 2 | 2 | brzoza panuje na 7,5% lasów, dziś tylko domieszka; tani (gatunki są poza osiką) |
| 4 | **Lasy borealne NE** (Querco-, Sphagno-, Vaccinio-Piceetum) i **kwaśne dąbrowy** jako warianty | 2 | 2 | 2 | regiony z wyraźnym charakterem (puszcze NE, dąbrowy W); 2–3 miejsca `Association` |
| 5 | **Drzewa w krajobrazie rolniczym D** (grusza, czereśnia, dąb `SOLITARY`, wierzby głowiaste, kępy śródpolne) i drzewa torfowisk niskich | 1 | 3 | 3 | 34–36% kolumn trybu D bez drzewa; grusza na miedzy i wierzby głowiaste to ikony; grusza i czereśnia to nowe gatunki |
| 6 | **Topola biała i czarna osobno, klon polny, grąd zboczowy (paleta `SLOPE`), czereśnia w grądach** | 1 | 2 | 2 | łęgi i grądy dokładniejsze; mały koszt po kroku 5 |
| 7 | **Cis, brzoza omszona, wierzba iwa, jabłoń, świetlista dąbrowa z brekinią** | 1 | 1 | 2 | rzadkie, ale rozpoznawalne (cis, bazie iwy, kwiecista dąbrowa); na koniec M3 albo jako opcje |
| — | Lasy regionalne gór i wapieni, torfowiska górskie | — | — | — | M5 (krajobrazy); M3 przygotowuje formy (krzywulec, sosna drzewokosa) tylko, gdy tanie |
| — | Gatunki obce, płoty upraw, linie oddziałowe, aleje drogowe | — | — | — | M8 |

**Dlaczego ta kolejność.** Krok 1 zmienia najwięcej kolumn świata i nie wymaga nowych bloków, więc najpierw buduje mechanizm (nowe klasy wieku i zręby w `ForestStandMap`), z którego korzystają wszystkie późniejsze lasy. Krok 2 daje gatunki, bez których składy ZHL najczęstszych siedlisk są niepełne, i domyka kartę norm dla 1/3 lasów świata. Kroki 3–4 to warianty z gotowych gatunków (tanie, jeśli krok 2 jest zrobiony). Krok 5 ma najmniejszą powierzchnię leśną, ale ogromną widoczność w trybie D; można go przesunąć przed krok 3, jeśli plan „najpierw gra” wygra. Kroki 6–7 to realizm.

---

## 6. Niepewności i sprawy do decyzji (kandydaci na M3-x)

1. **Tryb N a D9**: czy w trybie N wszystkie drzewostany mają być naturalne (dziś 85% gospodarczych)? Rekomendacja [S]: tak dla nowych światów N albo osobny domyślny suwak w N (np. 0,15); zmienia stare światy N tylko w nowych chunkach.
2. **Pole `Association` 25/32**: proponowane warianty (kwaśna dąbrowa, świetlista dąbrowa, 1–2 borealne NE) zajmują 3–4 miejsca; reszta (brzeziny, pinetyzacja, regionalne grądy) przez typ wydzielenia i flagi. Rozszerzenie pola — raport techniczny.
3. **Flagi zasięgów** (Dbb, modrzew, cis) nie mieszczą się w 4 bitach kodu siedliska; O i P są na chunk w `ChunkHabitats` [Ź 03 §9], więc mogą wystarczyć — raport techniczny.
4. **Gęstość upraw** (64–128 drzewek na chunk) vs koszt generacji i rysowania — raport wydajności; ewentualnie mniejsza gęstość w GAMEPLAY.
5. **Zadrzewienia śródpolne**: brak źródła liczb w dokumentach (wszystko [S]); do sprawdzenia przy pisaniu planu (BDL GUS, „zadrzewienia”).
6. **Udziały gatunków poza czołówką** (jodła ~3%, modrzew ~1%, osika ~0,4%) i klasy I, II, V są w `06` „do weryfikacji” (wykresy raportów LP nieodczytane) [Ź 06 §11].
7. **Jabłoń**: własne drewno LITE czy bez drewna (łup patyki i jabłka)? Rekomendacja [S]: bez drewna, łup jak krzewy; jabłka sezonowo w M4.
8. **Brzoza omszona jako osobny gatunek** czy forma brzozy (stan F-b)? Rekomendacja [S]: osobna stała z własną korą i liśćmi, drewno brzozy wanilii (różnica widoczna w brzezinach bagiennych i olsach, gdzie panuje).

---

## 7. Źródła

- `docs/research/06-lasy-polski-fitosocjologia-stl.md`: §1 statystyki (GUS, LP, WISL), §2 STL, §3 zespoły, §4.3 martwe drewno, §6 las gospodarczy (ZHL 2012), §7 lista gatunków, §9 wymiary, §10–11.
- `docs/research/05-krajobrazy-polski-geografia.md`: §5 piętra, §6 użytkowanie ziemi.
- `docs/research/wycinek/research-ekologia.md`: §0 liczby grądu i boru (Miścicki 2016, GIOŚ, Popiołek 1978).
- `docs/03-m2-biomy.md`: §2 biomy, §3.4 udziały, §9 zasięgi; `docs/m2/m2_biome_shares*.csv`, `m2_zone_shares.csv`.
- `docs/04-pionowy-wycinek.md`: §6 karta norm, „Kroki F” (spis typów lasów, udziały W1), „Projekt F7”, „Stan po FA9” („Co uogólnić w M3”); `docs/wycinek/karta-norm-v17.md`.
- `docs/00-decyzje-do-podjecia.md`: D1, D9, V9-a … V9-n, G.41 (F-a … F-h), TT-h, TT4-j, G.81.
- `docs/01-architektura.md` §8 (kamienie milowe M3–M8).
- Kod (`9a51fbe`): `worldgen/habitat/Species`, `Association`, `HabitatBiome`, `SpeciesRanges`, `Calibration`; `worldgen/tree/StandProfile`, `SpeciesShape`, `TreeForm`, `AgeClass`; `worldgen/norms/ForestNorms`; `block/WoodSet`, `TreeTrunk`; `src/main/generated/data/polishforests/worldgen/feature/tree_stand.json`, `understory.json`, `waterside_zones.json`.
