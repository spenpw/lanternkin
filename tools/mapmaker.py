"""Grows the wild areas and the outer isles, writing src/world/isles.rs. Run: python3 -I tools/mapmaker.py
Each layout is retried until every keeper, treasure and exit can be reached on foot."""
import random, re, math, os, subprocess
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
rd = lambda p: open(os.path.join(ROOT, p)).read()
NAMES = re.findall(r'^    s\("([^"]+)"', rd('core/src/data/species.rs'), re.M) + re.findall(r'^    r\("([^"]+)"', rd('core/src/data/roster.rs'), re.M)
ID = {n: i for i, n in enumerate(NAMES)}
assert len(NAMES) == 258  # the last two are legends, and never go on a map's wild list
U, D, L, R = 'UP', 'DOWN', 'LEFT', 'RIGHT'
DV = {U: (0, -1), D: (0, 1), L: (-1, 0), R: (1, 0)}

def grow(seed, w, h, exits, cave, wall, ponds, keepers, items, extras):
    """exits: list of (side, marker, fogs). Returns rows and {char: (under, facing)} or None."""
    rnd = random.Random(seed)
    fill, floor, road, tall = wall, ('o' if cave else '.'), ('o' if cave else ':'), ('u' if cave else '"')
    g = [[fill] * w for _ in range(h)]
    inside = lambda x, y, m=1: m <= x < w - m and m <= y < h - m
    def disc(cx, cy, rx, ry, c, only=None, wob=0.0):
        for y in range(h):
            for x in range(w):
                d = ((x - cx) / rx) ** 2 + ((y - cy) / ry) ** 2 + rnd.uniform(-wob, wob)
                if d <= 1 and inside(x, y, 2) and (only is None or g[y][x] in only): g[y][x] = c
    ends = []
    for side, mk, fogs in exits:
        t = rnd.randint(8, (w if side in (U, D) else h) - 9)
        ends.append({U: (t, 1), D: (t, h - 2), L: (1, t), R: (w - 2, t)}[side])
    rooms = [(rnd.randint(6, w - 7), rnd.randint(5, h - 6)) for _ in range(5 + w * h // 260)]
    for i, (x, y) in enumerate(rooms):
        disc(x, y, rnd.uniform(4, 6.5), rnd.uniform(3, 4.8), floor, None, 0.12)
        px, py = rooms[i - 1] if i else rooms[-1]
        while (px, py) != (x, y):
            if px != x and (py == y or rnd.random() < 0.5): px += (x > px) - (x < px)
            else: py += (y > py) - (y < py)
            for dx in range(3):
                for dy in range(2):
                    if inside(px + dx - 1, py + dy, 2): g[py + dy][px + dx - 1] = floor
    # The road: from the first exit through the middle to each of the others.
    mid = min(rooms, key=lambda q: abs(q[0] - w // 2) + abs(q[1] - h // 2))
    def pave(x, y):
        for dx in range(2):
            for dy in range(2):
                if inside(x + dx, y + dy, 1): g[y + dy][x + dx] = road
        if cave: return
        for dx in range(-1, 3):
            for dy in range(-1, 3):
                if inside(x + dx, y + dy, 2) and g[y + dy][x + dx] == fill: g[y + dy][x + dx] = floor
    for (side, mk, fogs), (ex, ey) in zip(exits, ends):
        x, y = ex, ey
        steps = 4
        vx, vy = DV[side]
        for _ in range(steps): pave(x, y); x -= vx; y -= vy
        turn = rnd.randint(2, 5)
        while (x, y) != mid:
            if side in (U, D): go_x = y == mid[1] or (abs(y - ey) >= turn + 3 and x != mid[0])
            else: go_x = x != mid[0] and (abs(x - ex) < turn + 3 or y == mid[1])
            if go_x and x != mid[0]: x += (mid[0] > x) - (mid[0] < x)
            elif y != mid[1]: y += (mid[1] > y) - (mid[1] < y)
            else: x += (mid[0] > x) - (mid[0] < x)
            pave(x, y)
    for i, (x, y) in enumerate(rooms):
        if i % 3 != 2: disc(x + rnd.randint(-2, 2), y + rnd.randint(-1, 1), rnd.uniform(2.8, 4.6), rnd.uniform(1.9, 3.1), tall, floor if not cave else 'o', 0.1)
        elif ponds: disc(x, y, rnd.uniform(2, 3.4), rnd.uniform(1.6, 2.4), '~', floor)
    for y in range(h):
        for x in range(w):
            if g[y][x] == floor and not cave and rnd.random() < 0.05: g[y][x] = ','
            if cave and g[y][x] == 'o' and rnd.random() < 0.025 and sum(g[y + b][x + a] in '%#' for a, b in DV.values()) == 1: g[y][x] = '^'
    entities = {}
    for (side, mk, fogs), (ex, ey) in zip(exits, ends):
        vx, vy = DV[side]
        for k in range(2):
            x, y = (ex + k, ey) if side in (U, D) else (ex, ey + k)
            g[y + vy][x + vx] = mk
            for j, f in enumerate(fogs): g[y - vy * j][x - vx * j] = f
            # Nothing may slip past the mouth of a fogged exit.
        for j in range(len(fogs)):
            for k in (-1, 2):
                x, y = (ex + k, ey - vy * j) if side in (U, D) else (ex - vx * j, ey + k)
                g[y][x] = fill
    open_ = lambda x, y: g[y][x] in '.,:"ou'
    start = {U: (ends[0][0], ends[0][1] + 1), D: (ends[0][0], ends[0][1] - 1), L: (ends[0][0] + 1, ends[0][1]), R: (ends[0][0] - 1, ends[0][1])}[exits[0][0]]
    def reach(block=()):
        seen, q = {start: 0}, [start]
        for p in q:
            for a, b in DV.values():
                n = (p[0] + a, p[1] + b)
                if n not in seen and 0 <= n[0] < w and 0 <= n[1] < h and (open_(*n) or g[n[1]][n[0]] in fogset) and n not in block: seen[n] = seen[p] + 1; q.append(n)
        return seen
    fogset = {f for e in exits for f in e[2]}
    dist = reach()
    placed = []
    lawn = [p for p in dist if g[p[1]][p[0]] in ('.,' if not cave else 'o')]
    # Treetops reach two tiles up, so nothing important may stand just behind one.
    def clear(p): return cave or wall != 'T' or all(g[min(h - 1, p[1] + b)][p[0] + a] != 'T' for a in (-1, 0, 1) for b in (1, 2, 3))
    lawn = [p for p in lawn if clear(p)]
    def free(p, r=3): return all(abs(p[0] - q[0]) + abs(p[1] - q[1]) > r for q in placed + ends)
    for mk in keepers:
        spots = []
        for p in lawn:
            if not free(p, 6): continue
            for d, (a, b) in DV.items():
                n = (p[0] + a, p[1] + b)
                if n in dist and g[n[1]][n[0]] == (road if not cave else 'o') and sum((p[0] + i, p[1] + j) in dist for i, j in DV.values()) == 3: spots.append((p, d))
        if not spots: return None
        p, d = rnd.choice(spots); placed.append(p); entities[mk] = (p, d)
    far = sorted(lawn, key=lambda p: -dist[p])
    for i, mk in enumerate(extras + items):
        near_road = i >= len(extras)
        pool = [p for p in far if free(p, 4) and sum((p[0] + a, p[1] + b) in dist for a, b in DV.values()) >= (3 if mk in extras else 1)]
        if not pool: return None
        p = pool[0] if mk in extras[:1] else rnd.choice(pool[:max(1, len(pool) // 2)]); placed.append(p); entities[mk] = (p, D)
    under = {}
    for mk, (p, d) in entities.items(): under[mk] = (floor, d); g[p[1]][p[0]] = mk
    dist = reach({p for p, _ in entities.values()})
    ok = all(any((p[0] + a, p[1] + b) in dist for a, b in DV.values()) for p, _ in entities.values())
    ok = ok and all(any((x + a, y + b) in dist for a, b in DV.values()) for y in range(h) for x in range(w) if g[y][x] in [e[1] for e in exits])
    grass = sum(r.count(tall) for r in g)
    if not ok or grass < w * h * 0.07: return None
    return [''.join(r) for r in g], under

look = lambda s: 'look::' + s
def npc(l, *t): return ('N', l, t)
A = []
def area(const, name, biome, tune, size, lit, lv, wild, exits, keepers, items, extra, sky='Clear', cave=False, wall='T', ponds=True, dark=False):
    A.append(dict(const=const, name=name, biome=biome, tune=tune, size=size, lit=lit, lv=lv, wild=wild, exits=exits, keepers=keepers, items=items, extra=extra, sky=sky, cave=cave, wall=wall, ponds=ponds, dark=dark))

# exits: (side, marker, [fog flag expressions], destination, marker there)
area('DOWN_', 'Buttercup Down', 'Meadow', 'Road', (30, 24), 'F_START', (2, 6), 'Fernfawn Hopscotch Quackling Nubbear Pebblet Wispwing Puddlet Leafleck Glowgrub Dandelark Burrlet Tickadee',
     [(R, '1', [], 'WICK', '8')], [16], [('DEW', 2), ('LANTERN', 3), ('HONEY', 1)],
     [npc('ELDER', ('F_ALWAYS', 'Every kin has a temper. Eager ones are quick, Sturdy ones are tough. Look at their details page.'), ('F_BEACON', "Points! Each level earns a kin one training point. Spend them from the Kin menu, and change your mind any time."))])
area('WHISPER', 'Whisperwood', 'Forest', 'Whisper', (34, 28), 'F_BEACON', (10, 13), 'Truffin Sporelet Drizzlamb Matchit Duskitten Twigling Vinecoil Gloomlet Cawlico Blotlet Sootle Bookwyrm Tanglemop Honeysuckler Tuffet',
     [(R, '1', [], 'FERN', '8')], [10, 11], [('HONEY', 2), ('FERNHEART', 1), ('BRIGHT', 2)], [('Q', 7, 'MOSS')], sky='Fog')
area('GROTTO', 'Glimmer Grotto', 'Cave', 'Grotto', (32, 24), 'F_ALWAYS', (9, 13), 'Geminnow Glimble Claypot Fumelet Buzzbulb Geodillo Fossilet Beamling Driplet Eelet Coglet Salamantle Sconcelet Cobbin',
     [(R, '1', [], 'CAVE', '8')], [17, 18], [('COALHEART', 1), ('EMBERSEED', 1), ('HONEY', 2)], [npc('MINER', ('F_ALWAYS', 'See that glow in the rock? Heartstones. Hold one near the right kin and it turns into something you never expected.'))], cave=True, wall='%', dark=True)
area('FELL', 'Skyreach Fell', 'Fell', 'Fell', (36, 28), 'F_BEACON + 1', (15, 19), 'Menhirk Wickub Singelet Weathercock Snuffleup Woolwick Dawnkit Wyrmlet Fizzkit Pinwheelk Marbleo Tramster Thrumbee Dustbun Crickle',
     [(L, '1', [], 'KILN', '9')], [12, 13], [('GALEHEART', 1), ('HONEY', 3), ('CRAGHEART', 1)], [('G', 'Auroryx', 24, 92)], sky='Gale', wall='#')
area('VAULT', 'Sunken Vault', 'Cave', 'Vault', (32, 28), 'F_ALWAYS', (21, 25), 'Narwink Starfishio Firefry Brinecoil Quillpus Joltoise Steepotter Geminnow Sparkoil Windshell Kelpendant Lumedusa',
     [(D, '1', [], 'SHORE', '8')], [14, 15], [('RILLHEART', 1), ('EMBERSEED', 2), ('NIGHTHEART', 1)], [('G', 'Fathomaw', 27, 93), ('Q', 8, 'ELDER')], cave=True, wall='%', dark=True)
area('RIME', 'Rimeholm', 'Snow', 'Rime', (36, 28), 'F_ALWAYS', (24, 27), 'Flurrybunt Tuskadee Frostoat Icebloom Icicool Floeling Zephyrabbit Moonmoth Haloon Slushlet',
     [(R, '1', [], 'LOW', '2'), (U, '2', [], 'ASH', '1')], [19, 20], [('HONEY', 3), ('RILLHEART', 1), ('EMBERSEED', 2)], [('G', 'Borealisk', 32, 94), npc('SAILOR', ('F_ALWAYS', 'In fog, aim for something big. In rain, bring Tide or Spark. In wind, hold on to your hat.'))])
area('CIDER', 'Cider Isle', 'Orchard', 'Cider', (34, 28), 'F_ALWAYS', (26, 29), 'Applejack Bumblebarrow Cidermander Clovermew Grinnygourd Conewarden Honeysuckler Kettlekin Prayerie Roostoker Tinderfly Cayenne',
     [(D, '1', [], 'LOW', '3'), (U, '2', [], 'NIGHT', '1')], [21, 22], [('HONEY', 4), ('FERNHEART', 1), ('BRIGHT', 4)], [('G', 'Eldergrove', 34, 95), npc('ROSE', ('F_ALWAYS', 'Gilded kin are one in two hundred. I saw one once and dropped my whole basket.'))], sky='Sun')
area('FLATS', 'Thunder Flats', 'Flats', 'Flats', (38, 26), 'F_ALWAYS', (28, 31), 'Thunderhen Ohmadillo Teslamb Staticow Telegrackle Hiccrab Gustrel Ampferret Pinwheelk Thrumbee',
     [(L, '1', [], 'LOW', '4'), (R, '2', [], 'FOUNDRY', '1')], [23, 24], [('BOLTHEART', 1), ('HONEY', 4), ('EMBERSEED', 2)], [('G', 'Thundraught', 35, 96)], sky='Rain')
area('ASH', 'Ashfall Crater', 'Ash', 'Ash', (34, 28), 'F_ALWAYS', (30, 33), 'Cinderling Lavalamb Pumicelot Smoulderake Basaltoad Samovarg Hobgrate Smeltmole Salamantle Waxipede',
     [(D, '1', [], 'RIME', '2')], [25, 26], [('COALHEART', 1), ('HONEY', 5), ('BRIGHT', 5)], [('G', 'Calderon', 37, 97)], sky='Sun', wall='#', ponds=False)
area('FOUNDRY', 'The Old Foundry', 'Foundry', 'Foundry', (34, 26), 'F_ALWAYS', (32, 35), 'Rivetail Ironclam Brasspire Gearwright Geodillo Locomole Filamander Tankasaurus Coglet',
     [(L, '1', [], 'FLATS', '2')], [27, 28], [('CRAGHEART', 1), ('BOLTHEART', 1), ('EMBERSEED', 3)], [('G', 'Chronocog', 38, 98)], wall='#', ponds=False)
area('NIGHT', 'The Nightgarden', 'Night', 'Night', (36, 28), 'F_ALWAYS', (33, 36), 'Nightjarra Bellarose Velvole Shadowlynx Moonmoth Morelurk Duskdrake Mopewell Sparkoil Hushling',
     [(D, '1', [], 'CIDER', '2'), (U, '2', ['FRITH', 'TOLLA', 'COLE'], 'STAR', '1')], [29, 30], [('NIGHTHEART', 1), ('DAYHEART', 1), ('HONEY', 5)], [npc('INDIGO', ('F_ALWAYS', 'Three banks of fog lie on the last road. One for each isle warden: Rimeholm, Thunder Flats and Ashfall Crater. Best them and it will let you by.'))], sky='Fog')
area('STAR', 'Starfall', 'Star', 'Star', (36, 28), 'F_ALWAYS', (37, 41), 'Cometkin Astrolabbit Orrery Voidle Sunvixen Vesperoar Candelabruin Lanternfin Crowdial',
     [(D, '1', [], 'NIGHT', '2')], [31, 32, 33], [('DAYHEART', 1), ('GALEHEART', 1), ('EMBERSEED', 5)], [('G', 'Starwarden', 45, 99)], ponds=True)

out = ['//! Wild areas and outer isles. Generated by tools/mapmaker.py: edit the notes there, not here.', 'use crate::engine::audio::Tune;', 'use crate::data::*;', 'use crate::world::maps::{Biome, Entity::*, Map, *};', 'use crate::features::skills::{Thing::*, CRUMBLE, PRUNE, SHINE};', '']
# Cave mouths carved into a finished layout, for the puzzle ruins: (column, row, marker, destination).
MOUTHS = {'GROTTO': (12, 1, '2', 'GALLERY'), 'VAULT': (8, 14, '2', 'HALL')}
# The way north into Candlewood, and the sign beside it, over the same finished layout.
DOORS = {'WHISPER': (13, 2, '2', 'CANDLEWOOD', 'S', "CANDLEWOOD, a few steps north. Mind the kin. They are shy of lanterns.")}
# Places for skills to open, likewise laid over a finished layout: (column, row, tiles) and the entities among them.
# Only walls, trees and water are ever changed, so nobody's old save is left standing in a rock. See src/features/skills/mod.rs.
PATCHES = {
    'DOWN_': ([(22, 8, 'g'), (19, 3, 'd.e'), (20, 4, 'ff')], "('g', '.', Nook(3, Find(&[Prize::Item(HONEY, 1)]))), ('d', '.', Nook(4, Snag(PRUNE))), ('e', '.', Nook(5, Find(&[Prize::Item(BALM, 2), Prize::Item(DEW, 2)])))"),
    'WHISPER': ([(13, 6, 'g'), (30, 6, 'd'), (29, 5, 'e.'), (29, 6, 'f')], "('g', '.', Nook(19, Find(&[Prize::Item(HONEY, 2)]))), ('d', '.', Nook(20, Snag(PRUNE))), ('e', '.', Nook(21, Find(&[Prize::Item(BRIGHT, 2)])))"),
    'GROTTO': ([(20, 17, 'g'), (6, 17, 'd'), (6, 18, 'ooooooooo'), (15, 18, 'e'), (10, 19, 'i')], "('g', 'o', Nook(18, Find(&[Prize::Item(RILLHEART, 1)]))), ('d', 'o', Nook(15, Snag(CRUMBLE))), ('e', 'o', Nook(16, Snag(SHINE))), ('i', 'o', Nook(17, Find(&[Prize::Item(HONEY, 2), Prize::Item(BRIGHT, 1)])))"),
    'FELL': ([(7, 12, 'g'), (22, 17, 'd...')], "('g', '.', Nook(23, Find(&[Prize::Item(HONEY, 2)]))), ('d', '.', Nook(22, Snag(CRUMBLE)))"),
    'VAULT': ([(19, 17, 'g'), (26, 14, 'doo'), (27, 15, 'oe'), (6, 24, 'i'), (6, 25, 'oj')], "('g', 'o', Nook(28, Find(&[Prize::Item(HONEY, 3)]))), ('d', 'o', Nook(24, Snag(SHINE))), ('e', 'o', Nook(25, Find(&[Prize::Charm(LAST_WICK)]))), ('i', 'o', Nook(26, Snag(CRUMBLE))), ('j', 'o', Nook(27, Find(&[Prize::Item(EMBERSEED, 2)])))"),
    'RIME': ([(7, 10, 'g'), (31, 8, 'd'), (30, 7, 'e.'), (30, 8, 'f')], "('g', '.', Nook(29, Find(&[Prize::Item(HONEY, 3)]))), ('d', '.', Nook(30, Snag(PRUNE))), ('e', '.', Nook(31, Find(&[Prize::Item(BRIGHT, 3), Prize::Item(BALM, 2)])))"),
    'CIDER': ([(22, 13, 'd'), (21, 12, 'e.'), (21, 13, 'f')], "('d', '.', Nook(32, Snag(PRUNE))), ('e', '.', Nook(33, Find(&[Prize::Item(HONEY, 3), Prize::Item(EMBERSEED, 1)])))"),
    'FLATS': ([(14, 15, 'g.')], "('g', '.', Nook(34, Find(&[Prize::Item(BOLTHEART, 1)])))"),
    'ASH': ([(25, 16, 'd'), (25, 15, '.'), (25, 14, '.')], "('d', '.', Nook(35, Snag(CRUMBLE)))"),
    'FOUNDRY': ([(30, 10, 'd'), (30, 9, '.e')], "('d', '.', Nook(36, Snag(CRUMBLE))), ('e', '.', Nook(37, Find(&[Prize::Item(EMBERSEED, 3)])))"),
    'NIGHT': ([(7, 13, 'g'), (30, 10, 'd'), (29, 9, 'e.'), (29, 10, 'f')], "('g', '.', Nook(38, Find(&[Prize::Item(HONEY, 4)]))), ('d', '.', Nook(39, Snag(PRUNE))), ('e', '.', Nook(40, Find(&[Prize::Item(NIGHTHEART, 1)])))"),
    'STAR': ([(29, 5, 'g')], "('g', '.', Nook(41, Find(&[Prize::Item(DAYHEART, 1), Prize::Item(BRIGHT, 3)])))"),
}
def broken(line, width=76):
    """Breaks long strings with a backslash at the end of the line. rustfmt gives up on code around a string that is too wide."""
    def split(m):
        parts = [''.join(p) for p in re.findall(r'(.{1,%d})( |$)' % width, m.group(1))]
        return '"' + '\\\n'.join(parts) + '"'
    return line if line.startswith('    "') else re.sub(r'"((?:[^"\\]|\\.)*)"', lambda m: split(m) if len(m.group(1)) > width else m.group(0), line)
item_no = 14
skies = []
for a in A:
    w, h = a['size']
    kms = [chr(ord('a') + 0) for _ in ()]  # markers come from capital letters unused by terrain
    marks = iter('ABCEFGHIJKMN')
    km = [next(marks) for _ in a['keepers']]; im = [next(marks) for _ in a['items']]; xm = [next(marks) for _ in a['extra']]
    ex = []
    fogs = iter('$@!')
    fogmap = {}
    for side, mk, fl, to, tm in a['exits']:
        f = [next(fogs) for _ in fl]; fogmap.update(zip(f, fl)); ex.append((side, mk, f))
    # The first extra (a guardian or a guide) takes the farthest spot.
    for seed in range(4000):
        got = grow(hash(a['const'] == '') * 0 + sum(map(ord, a['const'])) * 1000 + seed, w, h, ex, a['cave'], a['wall'], a['ponds'], km, im, xm)
        if got: break
    else: raise SystemExit('no layout for ' + a['name'])
    rows, under = got
    e = []
    ground = 'o' if a['cave'] else ':'
    for side, mk, fl, to, tm in a['exits']: e.append(f"('{mk}', '{ground}', Warp({to}, '{tm}', {side}))")
    if a['const'] in MOUTHS:
        x, y, mk, to = MOUTHS[a['const']]
        assert rows[y][x] == a['wall'] and rows[y + 1][x] == ground, a['name'] + ': the cave mouth no longer fits'
        rows[y] = rows[y][:x] + mk + rows[y][x + 1:]
        e.append(f"('{mk}', 'V', Warp({to}, '1', {U}))")
    if a['const'] in DOORS:
        x, y, mk, to, sg, words = DOORS[a['const']]
        assert rows[y][x:x + 2] == a['wall'] * 2 and rows[y + 1][x] == '.', a['name'] + ': the door no longer fits'
        rows[y] = rows[y][:x] + mk + sg + rows[y][x + 2:]
        e.append(f"('{mk}', ':', Warp({to}, '1', {U})), ('{sg}', '.', Sign(\"{words}\"))")
    for f, fl in fogmap.items(): e.append(f"('{f}', '{ground}', Fog({fl}))")
    fl0 = 'o' if a['cave'] else '.'
    for m, k in zip(km, a['keepers']): e.append(f"('{m}', '{fl0}', Keeper({k}, {under[m][1]}))")
    for m, (it, n) in zip(im, a['items']): e.append(f"('{m}', '{fl0}', Item({item_no}, {it}, {n}))"); item_no += 1
    for m, x in zip(xm, a['extra']):
        if x[0] == 'N': e.append(f"('{m}', '{fl0}', Npc(look::{x[1]}, DOWN, &[" + ', '.join('(%s, "%s")' % (f, t) for f, t in x[2]) + "]))")
        elif x[0] == 'G': e.append(f"('{m}', '{fl0}', Guardian({ID[x[1]]}, {x[2]}, {x[3]}))")
        else: e.append(f"('{m}', '{fl0}', Asker({x[1]}, look::{x[2]}, DOWN))")
    tiles, more = PATCHES.get(a['const'], ([], ''))
    for x, y, new in tiles:
        assert all(c in '~%#T' for c in rows[y][x:x + len(new)]), a['name'] + ': a patch covers open ground'
        rows[y] = rows[y][:x] + new + rows[y][x + len(new):]
    if more: e.append(more)
    names = a['wild'].split()
    wild = ', '.join(f'({ID[n]}, {max(3, 14 - i)})' for i, n in enumerate(names))
    out.append(f"\npub const {a['const'].strip('_')}_MAP: Map = Map {{ name: \"{a['name']}\", biome: Biome::{a['biome']}, tune: Tune::{a['tune']}, roof: 0, lit_by: {a['lit']}, dark: {str(a['dark']).lower()}, wild: &[{wild}], lvls: {a['lv']}, rows: &[")
    out += ['    "' + r.replace('"', '\\"') + '",' for r in rows]
    out.append('    ], entities: &[' + ', '.join(e) + '] };')
    if a['sky'] != 'Clear': skies.append((a['const'].strip('_'), a['sky']))
    print(a['name'], 'seed', seed); print('\n'.join(rows))
out.append('\n/// Weather that hangs over a place.\npub fn local_sky(map: usize) -> Weather {\n    match map { MARSH | ' + ' | '.join(c for c, s in skies if s == 'Fog') + ' => Weather::Fog, ' + ', '.join(' | '.join(c for c, q in skies if q == s) + f' => Weather::{s}' for s in ('Gale', 'Sun', 'Rain')) + ', _ => Weather::Clear }\n}')
path = os.path.join(ROOT, 'src/world/isles.rs')
open(path, 'w').write('\n'.join(broken(l) for l in out) + '\n')
subprocess.run(['rustfmt', '--edition', '2021', path], check=True)
