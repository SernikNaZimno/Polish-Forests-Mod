# Galeria Modrinth: lista miejsc do zrzutów (V1-d12, R-6)

Zrzuty robi albo wybiera użytkownik (G.36: agenci nie oceniają wyglądu). Lista wskazuje miejsca komendami, nie współrzędnymi (U-9). Zasady:

- Świat nowy z paczki RC (`1.0.0-rc.N`), typ „Polska (skala rozgrywki)” albo 1:1 (pozycje 8 i 9 w 1:1), tryb N, jaskinie i Tatry włączone, ten sam ziarno dla całej serii. Zapisz ziarno.
- `find` wymaga uprawnień operatora (cheaty włączone). Po znalezieniu miejsca: `/tp`, a gdy komenda podaje „planned place”, uruchom ją ponownie na miejscu.
- Pora roku: z Serene Seasons komendą `/season set <pod-pora>`, np. `mid_autumn` (sprawdzić składnię w paczce); bez SS tylko kalendarz wbudowany (nowy świat startuje w późnej wiośnie, 12 dni gry na podsezon). Pora dnia: `/time set` (poranek ok. 1000, zachód ok. 12500).
- Rozmiar PNG: 1920x1080 lub większy, bez interfejsu (F1), bez ramki F3, domyślna paczka zasobów, ustawienia graficzne wysokie, odległość renderowania 16+, najlepiej z Sodium.
- Zakaz: nie używać zrzutów M2 z drzewami zastępczymi wanilii (`docs/m2/...`). Bez zrzutów użytkownika w galerii zostaje samo logo, a opis nie wskazuje obrazków (V1-d12).
- Wygląd ocenia użytkownik. Kolejność poniżej = proponowana kolejność w galerii (pierwszy zrzut jest okładką).

| # | Miejsce (komenda) | Pora roku i dnia | Podpis (EN) |
|---|---|---|---|
| 1 | `/polishforests find biome oak_hornbeam_forest`, potem wejść w las naturalny z lukami w koronach | koniec wiosny, poranek | Oak-hornbeam forest in full leaf |
| 2 | `/polishforests find biome fresh_pine_forest` | lato, południe | Scots pine forest with a lower tree layer and ground flora |
| 3 | `/polishforests find biome lowland_beech_forest` | jesień, popołudnie | Lowland beech forest in autumn |
| 4 | `/polishforests find biome alder_carr` | wczesne lato, wschód słońca | Alder carr by a stream |
| 5 | `/polishforests find oxbow_lake` | lato | Oxbow lake in a river valley |
| 6 | `/polishforests find coastal_dunes` (potem w stronę morza) albo `find lagoon` | lato, wieczór | Baltic beach and foredune |
| 7 | `/polishforests find biome montane_spruce_forest` (skala 1:1: widok z grzbietu, `find upper_montane`) | zima, śnieg na ziemi | Montane spruce forest in winter |
| 8 | `/polishforests find tarn` (świat z włączonymi Tatrami; w 1:1 patrz z odległości kilkuset bloków) | koniec lata | A tarn under the Tatra ridges |
| 9 | `/polishforests find cirque` albo `find waterfall` | wiosna | Glacial cirque in the Tatras |
| 10 | `/polishforests find anthill`, następnie obejrzeć skraj lasu; albo `find biome raised_bog` | jesień | Red wood ant mound on a forest edge |

## Do sprawdzenia przed publikacją

- Czy cele `tarn`, `cirque`, `waterfall` znajdują coś w świecie GAMEPLAY z tym ziarnem (`/polishforests find tatra` najpierw).
- Dodatkowe zdjęcia opcjonalne: sarna lub dzik (`/polishforests fauna` pokazuje, czy są w pobliżu), tryb „dzisiejsza Polska” (`/polishforests find stand spruce_planted`), zwalone drzewa w lesie naturalnym.
- Opcjonalnie świat „Default + Polish Forests” (DR4-lite): `/locate biome minecraft:plains` albo `minecraft:meadow` (samotne drzewa i kępy moda), `/locate biome minecraft:grove` (świerki moda na śniegu); podpis: „Lone trees of the mod on vanilla plains”.
- Okładka (pierwszy zrzut) i ikona: ikona jest w `src/main/resources/assets/polishforests/icon.png`.
