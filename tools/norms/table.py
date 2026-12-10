"""Tables of the norms card (step V4 of docs/04-pionowy-wycinek.md, section 6) from the report of the in-game census
(build/norms/karta-norm.csv, written by ./gradlew runClientGameTest -Pgametest=slice): one table per forest type with
the norms of the natural and the managed column and the value of every plot (scale, mode, site) with its verdict, then
the transects (order of the indicators, the stretches and the widths of the transitions). The output is Markdown with
Polish headings for docs/.

Usage (Git Bash, project directory):
    python tools/norms/table.py [<karta-norm.csv>] [--out <file.md>] [--compare <older card.csv> [--compare-name <name>]]
                                [--fail-on-new [--allow-forests <prefix,...>]]
The default input is build/norms/karta-norm.csv; without --out the tables go to the standard output. Step FA9: --compare
adds the cells out of the tolerance that are new against an older card and those that are no longer out (by scale, mode,
plot, measure and part), e.g. the final card of the slice against the card of step F7.

Step DR0 (docs/05-m3-drzewa.md, DP-118, DP-207): the card of the game is repeatable in its verdicts, not in its values, so
two cards are compared by verdicts only. --compare also counts the new and the vanished ✗ by forest and the cells whose
verdict changed at all; the vanished ✗ are counted only on the plots of the newer card, so a card of a few forests
(slice -PnormsForests=...) compares with a full older card. --fail-on-new exits with status 1 when a new ✗ appears
(--allow-forests <prefix,...> excepts the forests of the step, whose new ✗ are reported but allowed; step DR1: the
prefix "transect" excepts the transect Bśw → BMśw → LMśw → grąd).
"""
import csv
import io
import sys

MARK = {'in': '✓', 'tolerance': '≈', 'out': '✗', 'none': ''}
SCALE = {'realistic': 'REAL', 'gameplay': 'GAME'}
MODE = {'natural': 'N', 'present_day': 'D'}
# Step F7: every forest with sample plots (the forests of the slice and of the steps F1-F6); a forest without a plot
# in the census (natural montane spruce forest, montane gray alder forest, dwarf pine scrub, ravine forest, osier
# scrub) has no table here (its card comes from the simulation, docs/04 "Stan po F6").
FORESTS = [('oak_hornbeam', 'Grąd', 'oak_hornbeam_natural', 'oak_hornbeam_managed'),
           ('fresh_pine', 'Bór świeży', 'fresh_pine_natural', 'fresh_pine_managed'),
           ('dry_pine', 'Bór suchy (F4)', 'dry_pine_natural', 'dry_pine_managed'),
           ('coastal_pine', 'Nadmorski bór bażynowy (F4)', 'coastal_pine_natural', 'coastal_pine_managed'),
           ('bog_woodland', 'Bór bagienny (F4)', 'bog_woodland_natural', 'bog_woodland_managed'),
           ('lowland_beech', 'Buczyna niżowa (F1)', 'lowland_beech_natural', 'lowland_beech_managed'),
           ('alder_carr', 'Ols (F2)', 'alder_carr_natural', 'alder_carr_managed'),
           ('ash_alder', 'Łęg jesionowo-olszowy (F2)', 'ash_alder_natural', 'ash_alder_managed'),
           ('willow_poplar', 'Łęg wierzbowo-topolowy (F5)', 'willow_poplar_natural', 'willow_poplar_managed'),
           ('elm_ash', 'Łęg wiązowo-jesionowy (F5)', 'elm_ash_natural', 'elm_ash_managed'),
           ('upland_fir', 'Wyżynna jedlina i buczyna (F3)', 'upland_fir_natural', 'upland_fir_managed'),
           ('montane_beech', 'Buczyna karpacka (F3)', 'montane_beech_natural', 'montane_beech_managed'),
           ('montane_spruce', 'Świerczyna górska (F6)', 'montane_spruce_natural', 'montane_spruce_managed'),
           # Step FA9: the two plots of the stone pine variant of the montane spruce forest in the Tatras (steps TT4, TT5,
           # C1); their rows have the forest montane_spruce_natural with the norms of the variant.
           ('tatra_stone_pine', 'Limbowa świerczyna Tatr (TT4, C1)', 'montane_spruce_natural', 'montane_spruce_managed'),
           # Step DR0 (docs/05-m3-drzewa.md §6.2): the mixed pine-oak forest (BMśw) and the mixed forest (LMśw).
           ('mixed_pine', 'Bór mieszany świeży (DR0)', 'mixed_pine_natural', 'mixed_pine_managed'),
           ('mixed_forest', 'Las mieszany świeży (DR0)', 'mixed_forest_natural', 'mixed_forest_managed')]
SEQUENCE = {'fresh_pine_forest': 'Bśw', 'mixed_pine_forest': 'BMśw', 'mixed_forest': 'LMśw', 'oak_hornbeam_forest': 'grąd'}


PLACE = {'natural_1': 'nat1', 'natural_2': 'nat2', 'managed_1': 'gosp1', 'managed_2': 'gosp2',
         'managed_pole_stage': 'drąg', 'managed_mature': 'dojrz', 'managed_old_growth': 'stary',
         'natural_pole_stage': 'nat-drąg'}


# Step DR1 (docs/05-m3-drzewa.md, DR1-h): the columns of the composition types; a plot or site whose center lies in a
# managed stand of a type is measured against the type's column and labelled with it.
COMPOSITION = {'birch_managed': 'brzezina', 'pine_planted_managed': 'sośnina', 'spruce_planted_managed': 'świerczyna sadz.'}
# Step DR3 (docs/05-m3-drzewa.md §6.2): the columns of the young stages of the managed stands, labelled like the types.
COMPOSITION.update({'plantation_managed': 'uprawa', 'thicket_managed': 'młodnik', 'clearcut_managed': 'zrąb'})


def label(place, forest):
    """Short name of a place: a site of V4 by its number with the column of the card by its stand (step V9), a sample
    plot by stand (step V9) by its kind; step DR1: with the composition type of its column."""
    for prefix, _, _, _ in FORESTS:
        if place.startswith(prefix + '_'):
            rest = place[len(prefix) + 1:]
            if rest in PLACE:
                return PLACE[rest] + (f" ({COMPOSITION[forest]})" if forest in COMPOSITION else '')
            return 'm' + rest + (f" ({COMPOSITION[forest]})" if forest in COMPOSITION
                                 else ' (nat)' if forest.endswith('natural') else ' (gosp)')
    return place


def cell(row):
    mark = MARK[row['verdict']]
    return row['value'] + (' ' + mark if mark else '') if row['value'] else '—'


def plots(rows, out):
    for prefix, title, natural, managed in FORESTS:
        mine = [r for r in rows if r['place'].startswith(prefix) and not r['part']]
        if not mine:
            continue
        columns = []
        for r in mine:
            key = (r['scale'], r['mode'], r['place'])
            if key not in columns:
                columns.append(key)
        metrics = []
        for r in mine:
            if r['metric'] not in metrics:
                metrics.append(r['metric'])
        by = {(r['scale'], r['mode'], r['place'], r['metric']): r for r in mine}
        norm = {}
        for r in mine:
            if r['norm']:
                norm[(r['forest'], r['metric'])] = r['norm']
        forest = {(r['scale'], r['mode'], r['place']): r['forest'] for r in mine}
        heads = [f"{SCALE[s]} {MODE[m]} {label(p, forest[(s, m, p)])}" for s, m, p in columns]
        out.write(f"\n**{title}** (norma nat.: kolumna lasu naturalnego, norma gosp.: gospodarczego; od V9 kolumna każdej "
                  f"powierzchni według wydzielenia w jej środku: m1, m2 to miejsca V4, nat1, nat2, gosp1, gosp2, drąg, nat-drąg, dojrz, "
                  f"stary to powierzchnie według wydzieleń; ✓ w normie, ≈ w tolerancji, ✗ poza nią)\n\n")
        out.write('| Miara | Norma nat. | Norma gosp. | ' + ' | '.join(heads) + ' |\n')
        out.write('|---|---|---|' + '---|' * len(heads) + '\n')
        for m in metrics:
            values = [cell(by[c + (m,)]) if c + (m,) in by else '' for c in columns]
            out.write(f"| `{m}` | {norm.get((natural, m), '')} | {norm.get((managed, m), '')} | " + ' | '.join(values) + ' |\n')



def summary(rows, out):
    """Step F7: per forest the number of cells in the norm, in the tolerance and out of it, and the indicators out of
    the tolerance with their worlds (scale, mode, plot)."""
    out.write('\n**Podsumowanie** (liczba komórek: ✓ w normie, ≈ w tolerancji, ✗ poza nią; miary poza tolerancją z '
              'powierzchniami)\n\n')
    out.write('| Las | ✓ | ≈ | ✗ | Poza tolerancją |\n|---|---|---|---|---|\n')
    for prefix, title, _, _ in FORESTS:
        mine = [r for r in rows if r['place'].startswith(prefix) and not r['part']]
        if not mine:
            continue
        count = {k: sum(1 for r in mine if r['verdict'] == k) for k in ('in', 'tolerance', 'out')}
        bad = {}
        for r in mine:
            if r['verdict'] == 'out':
                bad.setdefault(r['metric'], []).append(f"{SCALE[r['scale']]} {MODE[r['mode']]} {label(r['place'], r['forest'])}")
        text = '; '.join(f"`{m}` ({', '.join(v)})" for m, v in bad.items()) or '—'
        out.write(f"| {title} | {count['in']} | {count['tolerance']} | {count['out']} | {text} |\n")


# Kinds of the palette transitions (step Z1).
KIND = {'trees': 'drzewa', 'ground': 'runo', 'field': 'pole'}

def transects(rows, out):
    mine = [r for r in rows if r['place'] == 'transect']
    if not mine:
        return
    worlds = []
    for r in mine:
        if (r['scale'], r['mode']) not in worlds:
            worlds.append((r['scale'], r['mode']))
    out.write('\n**Transekt Bśw → BMśw → LMśw → grąd** (pas ±8 bloków; szerokość przejścia 10–90% krzywej logistycznej '
              'wskaźnika „mchy − ściółka liściasta”, m·k; od Z1 także przejścia palet: drzewostanu, runa i pola mieszania)\n\n')
    out.write('| Świat | Kolejność | Przejścia | ' + ' | '.join(f'{v} (iglaste / mchy / ściółka %)' for v in SEQUENCE.values()) + ' |\n')
    out.write('|---|---|---|' + '---|' * len(SEQUENCE) + '\n')
    for s, m in worlds:
        rs = [r for r in mine if r['scale'] == s and r['mode'] == m]
        order = next((cell(r) for r in rs if r['metric'] == 'N15.order'), '')
        bounds = {(r['metric'], r['part']): r['value'] for r in rs
                  if r['metric'] in ('N15.transition_width_low', 'N15.transition_width_high')}

        def interval(part):
            lo = bounds.get(('N15.transition_width_low', part), '')
            hi = bounds.get(('N15.transition_width_high', part), '')
            return f" [{lo}–{hi}]" if lo and hi else ''
        widths = ', '.join(f"{'→'.join(SEQUENCE[p] for p in r['part'].split('>'))} {cell(r)}{interval(r['part'])}"
                           for r in rs if r['metric'] == 'N15.transition_width')
        palettes = []
        for r in rs:
            if r['metric'] != 'N15.palette_width':
                continue
            kind, pair = r['part'].split(':', 1)
            palettes.append(f"{KIND.get(kind, kind)} {'→'.join(SEQUENCE[p] for p in pair.split('>'))} {cell(r)}")
        if palettes:
            widths += '; palety: ' + ', '.join(palettes)
        stretch = []
        for part in SEQUENCE:
            v = {r['metric']: r['value'] for r in rs if r['part'] == part}
            stretch.append(f"{v.get('N15.conifers', '')} / {v.get('N9.moss', '')} / {v.get('N8.litter', '')}")
        out.write(f"| {SCALE[s]} {MODE[m]} | {order} | {widths} | " + ' | '.join(stretch) + ' |\n')


def forest_of(place):
    """(index, title) of the forest of a plot, the transect last."""
    for i, (prefix, title, _, _) in enumerate(FORESTS):
        if place.startswith(prefix + '_'):
            return i, title
    return len(FORESTS), 'Transekt' if place == 'transect' else place


def world(r):
    return f"{SCALE.get(r['scale'], r['scale'])} {MODE.get(r['mode'], r['mode'])}"


def metric_name(r):
    return f"`{r['metric']}`" + (f" ({r['part']})" if r['part'] else '')


def compare(rows, older, name, out, allow=()):
    """Step FA9: the cells out of the tolerance that are new against an older card (on the plots of both cards, and on
    plots the older card did not have) and the cells that were out and are no longer (with the verdict now). Step DR0:
    by verdicts only (DP-118, DP-207); the vanished ✗ only on the plots of this card (a card of some forests compares with
    a full older card); per forest the new and the vanished ✗; the number of cells whose verdict changed. Returns the
    number of new ✗ outside the forests of ``allow`` (prefixes of FORESTS)."""
    def key(r):
        return r['scale'], r['mode'], r['place'], r['metric'], r['part']
    now = {key(r): r for r in rows}
    places_now = {(r['scale'], r['mode'], r['place']) for r in rows}
    then = {key(r): r for r in older if (r['scale'], r['mode'], r['place']) in places_now}
    places_then = {r['place'] for r in older}
    only_older = sorted({(r['scale'], r['mode'], r['place']) for r in older} - places_now)
    new = [r for k, r in now.items() if r['verdict'] == 'out' and (k not in then or then[k]['verdict'] != 'out')]
    gone = [r for k, r in then.items() if r['verdict'] == 'out' and (k not in now or now[k]['verdict'] != 'out')]
    changed = sum(1 for k, r in now.items() if k in then and then[k]['verdict'] != r['verdict'])
    common = sum(1 for k in now if k in then)

    def order(r):
        return forest_of(r['place'])[0], r['metric'], r['part'], r['scale'], r['mode'], r['place']
    new.sort(key=order)
    gone.sort(key=order)
    on_new_plots = sum(1 for r in new if r['place'] not in places_then)
    count_now = sum(1 for r in rows if r['verdict'] == 'out')
    count_then = sum(1 for r in then.values() if r['verdict'] == 'out')
    head = f'| Las | Świat | Powierzchnia | Miara | Wartość ({name}) | Wartość teraz |\n|---|---|---|---|---|---|\n'
    out.write(f"\n**Porównanie z kartą {name}** (werdykty, nie wartości: DP-118, DP-207; komórki ✗ na powierzchniach tej "
              f"karty: teraz {count_now}, w karcie {name} {count_then}; nowe ✗: {len(new)}, w tym {on_new_plots} na "
              f"powierzchniach, których karta {name} nie miała; znikłe ✗: {len(gone)}; zmienione werdykty: {changed} z "
              f"{common} wspólnych komórek; powierzchnie tylko w karcie {name}: {len(only_older)})\n\n")
    titles = [t for _, t, _, _ in FORESTS] + ['Transekt']
    per = {}
    for r in new:
        per.setdefault(forest_of(r['place'])[1], [0, 0])[0] += 1
    for r in gone:
        per.setdefault(forest_of(r['place'])[1], [0, 0])[1] += 1
    if per:
        out.write('| Las | Nowe ✗ | Znikłe ✗ |\n|---|---|---|\n')
        for t in sorted(per, key=lambda t: titles.index(t) if t in titles else len(titles)):
            out.write(f"| {t} | {per[t][0]} | {per[t][1]} |\n")
        out.write('\n')
    out.write('Nowe komórki poza tolerancją:\n\n')
    if new:
        out.write(head)
        for r in new:
            old = then.get(key(r))
            before = cell(old) if old else ('nowa powierzchnia' if r['place'] not in places_then else 'brak miary')
            out.write(f"| {forest_of(r['place'])[1]} | {world(r)} | {label(r['place'], r['forest'])} | {metric_name(r)} "
                      f"| {before} | {cell(r)} |\n")
    else:
        out.write('—\n')
    out.write('\nKomórki, które przestały być poza tolerancją:\n\n')
    if gone:
        out.write(head)
        for r in gone:
            cur = now.get(key(r))
            out.write(f"| {forest_of(r['place'])[1]} | {world(r)} | {label(r['place'], r['forest'])} | {metric_name(r)} "
                      f"| {cell(r)} | {cell(cur) if cur else 'brak w karcie'} |\n")
    else:
        out.write('—\n')
    allowed = [p for p, _, _, _ in FORESTS if p in allow]
    # Step DR1: 'transect' allows the transect of the slice (its four forests are those of a step that changes them).
    return sum(1 for r in new if not any(r['place'].startswith(p + '_') for p in allowed)
               and not (r['place'] == 'transect' and 'transect' in allow))


def header(path, rows, out):
    """Step DR0 (DP-152): the head of the card: the file, its date and the build the tables were written on (the commit
    of the working tree), and the forests of the card without a plot in this census, whose card comes from the
    simulation only (StandCensusSimulationTest, src/test/resources/stand_census_verdicts.txt; the reasons are in
    SlicePlotsTest.F_MISSING and ForestCompletenessTest)."""
    import datetime
    import os
    import subprocess
    try:
        build = subprocess.run(['git', 'rev-parse', '--short', 'HEAD'], capture_output=True, text=True, check=True).stdout.strip()
        dirty = subprocess.run(['git', 'status', '--porcelain', '--untracked-files=no'], capture_output=True, text=True,
                               check=True).stdout.strip()
        build += ' (z niezatwierdzonymi zmianami)' if dirty else ''
    except (OSError, subprocess.CalledProcessError):
        build = 'nieznany'
    date = datetime.date.fromtimestamp(os.path.getmtime(path)).isoformat()
    name = path.replace('\\', '/')
    out.write(f"Karta: `{name}` z {date}, tabele na buildzie {build}.\n\n")
    places = {r['place'] for r in rows}
    missing = [title for prefix, title, _, _ in FORESTS if not any(q.startswith(prefix + '_') for q in places)]
    if missing:
        out.write('Lasy karty bez powierzchni w tym spisie (karta tylko z symulacji, `stand_census_verdicts.txt`; powody: '
                  '`SlicePlotsTest.F_MISSING`, `ForestCompletenessTest`): ' + ', '.join(missing) + '.\n\n')


def main(argv):
    path = 'build/norms/karta-norm.csv'
    target = None
    older = None
    name = None
    args = list(argv)
    if '--out' in args:
        i = args.index('--out')
        target = args[i + 1]
        del args[i:i + 2]
    if '--compare' in args:
        i = args.index('--compare')
        older = args[i + 1]
        del args[i:i + 2]
    fail_on_new = '--fail-on-new' in args
    if fail_on_new:
        args.remove('--fail-on-new')
    allow = ()
    if '--allow-forests' in args:
        i = args.index('--allow-forests')
        allow = tuple(args[i + 1].split(','))
        del args[i:i + 2]
    if '--compare-name' in args:
        i = args.index('--compare-name')
        name = args[i + 1]
        del args[i:i + 2]
    if args:
        path = args[0]
    with open(path, encoding='utf-8', newline='') as f:
        rows = list(csv.DictReader(f))
    buf = io.StringIO()
    header(path, rows, buf)
    seasons = sorted({r['season'] for r in rows})
    buf.write(f"Pora roku przy pomiarze: {', '.join(seasons)}.\n")
    summary(rows, buf)
    if older:
        with open(older, encoding='utf-8', newline='') as f:
            old_rows = list(csv.DictReader(f))
        base = older.replace('\\', '/').rsplit('/', 1)[-1]
        new_out = compare(rows, old_rows, name or base.removeprefix('karta-norm-').removesuffix('.csv').upper(), buf, allow)
    else:
        new_out = 0
    plots(rows, buf)
    transects(rows, buf)
    if target:
        with open(target, 'w', encoding='utf-8', newline='\n') as f:
            f.write(buf.getvalue())
    else:
        sys.stdout.reconfigure(encoding='utf-8')
        sys.stdout.write(buf.getvalue())
    if fail_on_new and new_out:
        sys.stderr.write(f'{new_out} new cell(s) out of the tolerance outside the allowed forests\n')
        return 1
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
