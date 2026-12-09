"""Item textures of tools/art (step FA-M of the 1.1 plan, docs/07-wersja-1-1.md §2.5): the meat of the game animals.

Each item is a 16 x 16 sprite drawn from the mod's own shapes (unions of ellipses and capsules, not traced from any
vanilla item), shaded from the top left on a smooth height field and posterized to a short ramp, with a darker outline,
as vanilla's flat items read. Raw and cooked meat of one animal share the shape and differ in the ramp; the three
animals differ in shape: the wild boar's a haunch with a bone, the roe deer's a steak with a marrow bone, the red
squirrel's a small leg. Tones are kept close together (decision CP-A: smoother, less sharp textures).

generate.py writes them to src/main/resources/assets/polishforests/textures/item/<name>.png; check.py compares them and
runs lint_items() (size, binary alpha, coverage, margins, smoothness, raw versus cooked contrast, distinct shapes).
"""
import math

import numpy as np

import texlib as t

N = t.N

# Ramps dark -> light (outline first). Raw: red muscle; cooked: roasted browns. Fat and bone in cream tones.
RAMPS = {
    'raw_boar': [(70, 22, 26), (104, 34, 36), (136, 50, 48), (162, 70, 62), (184, 92, 80)],
    'cooked_boar': [(60, 34, 20), (92, 54, 30), (122, 76, 42), (148, 98, 56), (170, 122, 74)],
    'raw_venison': [(62, 18, 28), (92, 28, 38), (120, 42, 52), (146, 60, 68), (166, 80, 86)],
    'cooked_venison': [(54, 32, 24), (82, 50, 34), (108, 70, 48), (132, 90, 62), (152, 110, 78)],
    'raw_squirrel': [(110, 48, 50), (150, 72, 72), (180, 98, 94), (204, 124, 116), (222, 150, 140)],
    'cooked_squirrel': [(96, 56, 28), (134, 84, 42), (166, 112, 60), (190, 138, 80), (208, 162, 102)],
}
FAT = {'raw': [(176, 150, 128), (204, 184, 162), (222, 206, 186)],
       'cooked': [(150, 110, 66), (178, 138, 88), (198, 162, 110)]}
BONE = [(132, 122, 106), (188, 178, 158), (226, 218, 198)]
MARROW = {'raw': (150, 78, 70), 'cooked': (120, 84, 56)}
LIGHT = np.array([-0.55, -0.65, 0.52])          # from the top left, towards the viewer
LIGHT = LIGHT / np.linalg.norm(LIGHT)


def _grid():
    ys, xs = t.grid()
    return xs, ys


def ellipse(cx, cy, rx, ry, angle_deg=0.0):
    """Depth field of an ellipse: 1 at the centre, 0 on the edge, negative outside."""
    xs, ys = _grid()
    a = math.radians(angle_deg)
    u = (xs - cx) * math.cos(a) + (ys - cy) * math.sin(a)
    v = -(xs - cx) * math.sin(a) + (ys - cy) * math.cos(a)
    return 1.0 - (u / rx) ** 2 - (v / ry) ** 2


def capsule(x0, y0, x1, y1, r):
    """Depth field of a capsule (a segment with radius r)."""
    xs, ys = _grid()
    dx, dy = x1 - x0, y1 - y0
    k = np.clip(((xs - x0) * dx + (ys - y0) * dy) / (dx * dx + dy * dy), 0.0, 1.0)
    d = np.hypot(xs - (x0 + k * dx), ys - (y0 + k * dy))
    return 1.0 - (d / r) ** 2


def circle(cx, cy, r):
    return ellipse(cx, cy, r, r)


# ---------------------------------------------------------------------------------------------------- shapes
# Every shape returns (meat, fat, bone, marrow) depth fields; a pixel belongs to the first part with depth > 0 in the order
# bone, marrow, fat, meat (bone over meat), and the meat's height field shades it.

def boar_shape():
    """A haunch: a rounded roast tilted to the lower left, a fat rim along its top, the bone out to the upper right."""
    meat = ellipse(6.9, 9.6, 5.9, 4.7, -32)
    fat = np.minimum(meat, 0.30 - meat) * (ellipse(6.0, 7.4, 5.6, 3.4, -32) > 0)    # a band along the upper edge
    bone = np.maximum.reduce([capsule(10.2, 6.6, 12.6, 3.9, 1.05), circle(13.4, 3.6, 1.25), circle(12.3, 2.7, 1.2)])
    return meat, fat, bone, np.full((N, N), -1.0)


def venison_shape():
    """A steak: a lopsided oval (wider to the lower right), a thin fat edge on top and a round marrow bone near its left
    end."""
    meat = np.maximum(ellipse(8.0, 8.4, 6.2, 3.9, 18), ellipse(10.4, 9.6, 3.8, 3.4, 0))
    fat = np.minimum(meat, 0.22 - meat) * (ellipse(8.6, 6.8, 6.0, 2.8, 22) > 0)
    bone = circle(5.2, 8.2, 1.9)
    marrow = circle(5.2, 8.2, 0.95)
    return meat, fat, bone, marrow


def squirrel_shape():
    """A small leg: a plump drumstick tilted up to the right, a thin bone to the lower left ending in a knob."""
    meat = ellipse(9.6, 6.6, 3.6, 4.7, 42)
    bone = np.maximum.reduce([capsule(7.2, 9.6, 4.2, 12.4, 0.85), circle(3.7, 13.1, 1.15), circle(4.7, 13.6, 1.0)])
    return meat, np.full((N, N), -1.0), bone, np.full((N, N), -1.0)


SHAPES = {'boar': boar_shape, 'venison': venison_shape, 'squirrel': squirrel_shape}

# Texture name -> (shape, state). The names are the item ids of ModFoods.Meat (raw_boar_meat ... cooked_squirrel).
ITEMS = {
    'raw_boar_meat': ('boar', 'raw'),
    'cooked_boar_meat': ('boar', 'cooked'),
    'raw_venison': ('venison', 'raw'),
    'cooked_venison': ('venison', 'cooked'),
    'raw_squirrel': ('squirrel', 'raw'),
    'cooked_squirrel': ('squirrel', 'cooked'),
}


def _shade(height):
    """Lambert light of a height field (0..1) from LIGHT, 0..1."""
    gy, gx = np.gradient(height * 3.0)
    nrm = np.stack([-gx, -gy, np.ones_like(height)], axis=-1)
    nrm /= np.linalg.norm(nrm, axis=-1, keepdims=True)
    return np.clip(nrm @ LIGHT, 0.0, 1.0)


def _tone(light, n):
    """Light 0..1 to a ramp index 0..n-1 (posterized, no dithering)."""
    return np.clip(np.floor(light * n), 0, n - 1).astype(int)


def make(name):
    """The RGBA image of one item texture."""
    shape, state = ITEMS[name]
    meat, fat, bone, marrow = SHAPES[shape]()
    ramp = RAMPS[f'{state}_{shape}']
    img = np.zeros((N, N, 4), np.uint8)
    inside = (meat > 0) | (bone > 0)
    # Smooth height: the depth of the union, softened; a gentle grain of the muscle (cooked: a little crust) from noise.
    height = np.sqrt(np.clip(np.maximum(meat, bone), 0, 1))
    rng = t.Rng('item:' + name.replace('raw_', '').replace('cooked_', ''))
    grain = t.fbm(rng, 2, 4, 4) - 0.5
    light = 0.18 + 0.82 * _shade(height) + 0.10 * grain
    # Muscle: tones 1..4 of the ramp (0 is the outline).
    tone = 1 + _tone(np.clip(light, 0, 0.999), len(ramp) - 1)
    for y in range(N):
        for x in range(N):
            if not inside[y, x]:
                continue
            if bone[y, x] > 0 and not marrow[y, x] > 0:
                c = BONE[min(2, max(0, int(light[y, x] * 3)))]
            elif marrow[y, x] > 0:
                c = MARROW[state]
            elif fat[y, x] > 0:
                c = FAT[state][min(2, max(0, int(light[y, x] * 3)))]
            else:
                c = ramp[tone[y, x]]
            img[y, x] = (*c, 255)
    # Outline: a pixel of the sprite next to a transparent one (4-neighbours) takes the darkest tone of its part.
    a = inside
    edge = a & ~(np.roll(a, 1, 0) & np.roll(a, -1, 0) & np.roll(a, 1, 1) & np.roll(a, -1, 1))
    for y, x in zip(*np.nonzero(edge)):
        if bone[y, x] > 0 and meat[y, x] <= 0:
            img[y, x, :3] = BONE[0]
        else:
            img[y, x, :3] = ramp[0]
    return img


def make_all():
    """name -> RGBA image, in the order of ITEMS."""
    return {name: make(name) for name in ITEMS}


# ---------------------------------------------------------------------------------------------------- lint
COVERAGE = (0.15, 0.60)       # share of opaque pixels (vanilla food items cover about a fifth to a half of the item)
MAX_STEP = 34.0               # mean luma step between opaque 4-neighbours inside the sprite (CP-A: smooth)
MIN_RAW_COOKED_DE = 12.0      # mean color of raw versus cooked meat, CIE76 delta E
MAX_SHAPE_IOU = 0.75          # overlap of the masks of two animals' meat


def lint_items(images):
    """Problems of the item textures (empty when they pass)."""
    err = []
    masks = {}
    for name, img in images.items():
        if img.shape != (N, N, 4):
            err.append(f'{name}: size {img.shape[1]} x {img.shape[0]}, expected 16 x 16 RGBA')
            continue
        a = img[..., 3]
        if not ((a == 0) | (a == 255)).all():
            err.append(f'{name}: semi-transparent texels')
        m = a == 255
        masks[name] = m
        share = float(m.mean())
        if not COVERAGE[0] <= share <= COVERAGE[1]:
            err.append(f'{name}: covers {share:.0%} of the item, expected {COVERAGE[0]:.0%}-{COVERAGE[1]:.0%}')
        if m[0].any() or m[-1].any() or m[:, 0].any() or m[:, -1].any():
            err.append(f'{name}: touches the edge of the item')
        lum = t.luma(img[..., :3].astype(np.float64))
        inner = m & np.roll(m, 1, 0) & np.roll(m, -1, 0) & np.roll(m, 1, 1) & np.roll(m, -1, 1)
        steps = [abs(lum[y, x] - lum[y, x + 1]) for y, x in zip(*np.nonzero(inner[:, :-1] & inner[:, 1:]))]
        steps += [abs(lum[y, x] - lum[y + 1, x]) for y, x in zip(*np.nonzero(inner[:-1, :] & inner[1:, :]))]
        if steps and float(np.mean(steps)) > MAX_STEP:
            err.append(f'{name}: mean luma step {np.mean(steps):.1f} inside the sprite, at most {MAX_STEP}')
        colors = len({tuple(c) for c in img[m][:, :3]})
        if not 4 <= colors <= 16:
            err.append(f'{name}: {colors} colors, expected 4-16')
    for raw in [n for n in images if n.startswith('raw_')]:
        cooked = 'cooked_' + raw[4:]
        if cooked in images and raw in masks and cooked in masks:
            if not (masks[raw] == masks[cooked]).all():
                err.append(f'{raw} and {cooked} differ in shape')
            de = t.delta_e(_mean(images[raw]), _mean(images[cooked]))
            if de < MIN_RAW_COOKED_DE:
                err.append(f'{raw} and {cooked}: mean colors only {de:.1f} apart (delta E), at least {MIN_RAW_COOKED_DE}')
    raws = [n for n in images if n.startswith('raw_') and n in masks]
    for i, p in enumerate(raws):
        for q in raws[i + 1:]:
            iou = float((masks[p] & masks[q]).sum() / max(1, (masks[p] | masks[q]).sum()))
            if iou > MAX_SHAPE_IOU:
                err.append(f'{p} and {q}: shapes overlap {iou:.0%}, at most {MAX_SHAPE_IOU:.0%}')
    return err


def _mean(img):
    m = img[..., 3] == 255
    return tuple(float(v) for v in img[m][:, :3].mean(axis=0))
