"""Cuts the photographed sheets of everything that is not a figure into game files.

python3 tools/pieces.py RAW_DIR [NAME...]        NAME: a sheet of the table below; without one, all that are there
"""
import sys
from pathlib import Path
import numpy as np
from PIL import Image
from scipy import ndimage

OUT = Path('assets')
def bleed(a):
    i = ndimage.distance_transform_edt(a[..., 3] < 8, return_distances=False, return_indices=True); a[..., :3] = a[i[0], i[1], :3]; return a
def shrink(a, size):
    """Resized with the colour weighed by how solid it is: no pale fringe."""
    q = a.astype(np.float32); q[..., :3] *= q[..., 3:] / 255
    q = np.stack([np.array(Image.fromarray(q[..., i]).resize(size, Image.LANCZOS)) for i in range(4)], -1).clip(0, 255)
    q[..., :3] = np.where(q[..., 3:] > 0, q[..., :3] * 255 / np.maximum(q[..., 3:], 1), 0).clip(0, 255); return bleed(q.astype(np.uint8))
def save(a, name):
    p = OUT / f'{name}.png'; p.parent.mkdir(exist_ok=True); im = Image.fromarray(a); (im.convert('RGB') if a[..., 3].min() == 255 else im).save(p, optimize=True); print(name, im.size)
def things(im, cols, rows):
    """Each thing by itself, cut close."""
    im = im.copy(); im[im[..., 3] < 10] = 0; H, W = im.shape[:2]; lab, n = ndimage.label(ndimage.binary_dilation(im[..., 3] > 40, iterations=3)); cell = {}
    for k, b in enumerate(ndimage.find_objects(lab)):
        if (lab[b] == k + 1).sum() < 60: continue
        y, x = (b[0].start + b[0].stop) / 2, (b[1].start + b[1].stop) / 2; cell.setdefault(min(int(y * rows / H), rows - 1) * cols + min(int(x * cols / W), cols - 1), []).append(k + 1)
    for k in range(cols * rows):
        if k not in cell: continue
        q = im.copy(); q[~np.isin(lab, cell[k])] = 0; ys, xs = np.nonzero(q[..., 3] > 10); yield k, q[ys.min():ys.max() + 1, xs.min():xs.max() + 1]
def close(im, cols, rows, names, wide):
    for k, q in things(im, cols, rows):
        if k < len(names): w = wide(names[k]) if callable(wide) else wide; save(shrink(q, (w, round(q.shape[0] * w / q.shape[1]))), names[k])
def strip(im, cols, rows, name, size, across, fill=.96):
    """All in one sheet of square cells."""
    out = np.zeros((size * -(-cols * rows // across), size * across, 4), np.uint8)
    for k, q in things(im, cols, rows):
        s = size * fill / max(q.shape[:2]); q = shrink(q, (max(1, round(q.shape[1] * s)), max(1, round(q.shape[0] * s)))); y, x = k // across * size + (size - q.shape[0]) // 2, k % across * size + (size - q.shape[1]) // 2; out[y:y + q.shape[0], x:x + q.shape[1]] = q
    save(bleed(out), name)
def hole(im, name):
    """Cell 0 is what fills the hole; cells 1 to 6 are its bank on one side each, fading inwards."""
    a, b = [shrink(q, (378, 291)) for _, q in things(im, 2, 1)]; W, H = 378, 291; y, x = np.mgrid[0:H, 0:W].astype(np.float32); u, v = (x + .5) / W * 2 - 1, (y + .5) / H * 2 - 1
    # Outward normals of the six sides of a pointed-top hexagon, squeezed to the cell: right, lower right, lower left, left, upper left, upper right.
    far = np.stack([u] + [s * u * .5 + t * v for s, t in ((1, 1), (-1, 1))] + [-u] + [s * u * .5 + t * v for s, t in ((-1, -1), (1, -1))]); inside = np.clip((1 - far.max(0)) * 120, 0, 1); near = far.argmax(0)
    b[..., 3] = 255 * np.clip((1.012 - far.max(0)) * 90, 0, 1); out = [b]
    for d in range(6):
        others = np.delete(far, d, 0).max(0); wall = np.clip((far[d] - .5) / .16, 0, 1) * np.clip((far[d] - others) / .1 + 1, 0, 1); c = a.copy(); c[..., 3] = c[..., 3] * wall; out.append(c)
    s = np.concatenate(out, 1); save(s, name)
def ring(im, name):
    q = [q for _, q in things(im, 1, 1)][0]; q = shrink(q, (512, 390)); g = q[..., :3].mean(2, keepdims=True); q[..., :3] = np.clip((q[..., :3] * .75 + g * .25) * 1.25 + 6, 0, 255); save(q, name)      # paler: it has to stand out from leaves and mud
def lift(a):
    """Lighter, with more between dark and light: these are looked at thirty pixels wide."""
    a = a.astype(np.float32); c = a[..., :3]; l = c.max(-1); low = np.percentile(l, 8) * .7; k = np.clip((l - low) / max(np.percentile(l, 97) - low, 1), 0, 1) ** .72 * 250
    c = c * (k / np.maximum(l, 1))[..., None]; g = c.mean(-1, keepdims=True); a[..., :3] = np.clip(g + (c - g) * 1.08, 0, 255); return a.astype(np.uint8)
def photos(im, names):
    """A grid of square photographs with black gaps."""
    m = im[..., :3].max(2); g = lambda dark: [(l, r) for l, r in zip(*[np.flatnonzero(np.diff(np.r_[True, dark, True].astype(int)))[i::2] for i in (0, 1)]) if r - l > 150]
    n = round(len(names) ** .5); W = im.shape[1]; at = [(round(W * k / n) + 9, round(W * (k + 1) / n) - 9) for k in range(n)]
    xs, ys = g((m < 16).mean(0) > .9), g((m < 16).mean(1) > .9); xs, ys = xs if len(xs) == n else at, ys if len(ys) == n else at
    for k, name in enumerate(names):
        (l, r), (t, b) = xs[k % n], ys[k // n]; d = min(r - l, b - t) - 8; x, y = (l + r - d) // 2, (t + b - d) // 2; save(lift(np.array(Image.fromarray(im[y:y + d, x:x + d]).resize((256, 256), Image.LANCZOS))), name)
def like(q, name):
    """In the place of the older picture of the same name: same canvas, same ground, as large as it fits."""
    o = np.array(Image.open(OUT / f'{name}.png').convert('RGBA')); ys, xs = np.nonzero(o[..., 3] > 40); w, h = xs.max() + 1 - xs.min(), ys.max() + 1 - ys.min()
    k = min(w / q.shape[1], h / q.shape[0]); q = shrink(q, (round(q.shape[1] * k), round(q.shape[0] * k))); out = np.zeros_like(o); y = ys.max() + 1 - q.shape[0]; x = xs.min() + (w - q.shape[1]) // 2
    out[y:y + q.shape[0], x:x + q.shape[1]] = q; save(bleed(out), name)
def likes(im, cols, rows, names):
    for k, q in things(im, cols, rows):
        if k < len(names): like(q, names[k])
def whole(im, name, size): save(np.array(Image.fromarray(im).resize(size, Image.LANCZOS)), name)

KIT = {'hollow': ['rock', 'stone', 'tree', 'knot', 'stones'], 'grotto': ['rock', 'stone', 'tree'], 'frost': ['rock', 'stone', 'tree'], 'brink': ['rock', 'stone', 'tree']}
ICONS = sorted(p.stem for p in (OUT / 'icons').glob('*.png') if p.stem not in ('flies', 'bites', 'kin', 'claws', 'is-weak')); ICONS = ['icons/' + n for n in ICONS] + ['goods/' + n for n in ('chest', 'fire', 'home', 'lair')]
T = {}
for land, big in KIT.items():
    T[f'{land}-big'] = lambda im, land=land, big=big: close(im, 3, 2 if len(big) > 3 else 1, [f'kit/{land}-{n}' for n in big], 420)
    T[f'{land}-low'] = lambda im, land=land: close(im, 4, 2, [f'kit/{land}-{k}{n}' for k in ('up', 'lie') for n in range(1, 5)], lambda n: 150 if '-up' in n else 240)
    for k in ('pool', 'pit', 'ice'): T[f'{land}-{k}'] = lambda im, land=land, k=k: hole(im, f'kit/{land}-{k}')
    for k in ('', '2', '3'): T[f'{land}-plate{k}'] = lambda im, land=land, k=k: whole(im, f'kit/{land}-plate{k}', (1672, 941))
T['hollow-bramble'] = lambda im: ring(im, 'kit/hollow-bramble')
for k in range(10): T[f'icons-{k}'] = lambda im, k=k: photos(im, ICONS[k * 9:k * 9 + 9])
for b in ('boar', 'fox', 'moth', 'newt', 'shell', 'toad'): T[f'parts-{b}'] = lambda im, b=b: strip(im, 3, 2, f'parts/{b}', 256, 6)
T['parts-wild'] = lambda im: strip(im, 4, 2, 'parts/wild', 256, 8)
T['fx-big'] = lambda im: strip(im, 3, 2, 'ui/fx-big', 512, 3); T['fx'] = lambda im: strip(im, 4, 4, 'ui/fx', 256, 4); T['shots'] = lambda im: strip(im, 3, 2, 'ui/shots', 256, 3); T['props-things'] = lambda im: strip(im, 3, 2, 'props/things', 512, 3)
T['props-camp'] = lambda im: likes(im, 2, 2, ['props/camp', 'props/grave', 'props/mound', 'props/ring'])
T['props-chest'] = lambda im: likes(im, 2, 2, ['props/chest-open', 'props/chest-shut', 'props/fruit', 'props/rope'])
T['props-lantern'] = lambda im: likes(im, 2, 1, ['props/lantern', 'props/lantern-lit'])
T['props-flat'] = lambda im: likes(im, 1, 2, ['props/flame', 'props/arrow'])
def crown(im):
    """The Elder's crown lies in the last field of the wild parts."""
    _, q = next(things(im, 1, 1)); k = 244 / max(q.shape[:2]); q = shrink(q, (round(q.shape[1] * k), round(q.shape[0] * k)))
    wild = np.array(Image.open(OUT / 'parts/wild.png')); wild[:, 7 * 256:] = 0; y, x = (256 - q.shape[0]) // 2, 7 * 256 + (256 - q.shape[1]) // 2; wild[y:y + q.shape[0], x:x + q.shape[1]] = q; save(bleed(wild), 'parts/wild')
T['crown'] = crown
T['parts-head'] = lambda im: likes(im, 2, 1, ['parts/head-boar', 'parts/head-moth'])
T['ui-small'] = lambda im: likes(im, 3, 2, ['ui/stake', 'ui/heart', 'ui/heart-broken'])
for n in 'rim fork down fire wood end-dark end-dawn story-1 story-2 story-3 story-4 story-5 story-6 story-7'.split(): T[n] = lambda im, n=n: whole(im, f'fields/{n}', (1672, 941))
T['folk-edda'] = lambda im: whole(im[:round(im.shape[0] * .86), round(im.shape[1] * .1):round(im.shape[1] * .96)], 'folk/edda', (384, 384))
T['icon-weak'] = lambda im: photos(im, ['icons/is-weak'])
T['ways'] = lambda im: photos(im, ['icons/flies', 'icons/bites', 'icons/kin', 'icons/claws'])
T['below'] = lambda im: whole(im, 'art/below', Image.open(OUT / 'art/below.png').size)
for k, n in (('archer', 'lal'), ('warden', 'boran'), ('witch', 'saye')):
    for x in ('', '-b', '-c'): T[f'face-{k}{x}'] = lambda im, n=n + x: whole(im[:round(im.shape[0] * .86), round(im.shape[1] * .1):round(im.shape[1] * .96)], f'people/{n}', (384, 384))
def six(raw):
    """The six gifts of the beasts, from two sheets."""
    a, b = (np.array(Image.open(Path(raw) / f'{n}.png').convert('RGBA')) for n in ('ui-small', 'ui-small2')); q = [t for k, t in things(a, 3, 2) if k > 2] + [t for _, t in things(b, 3, 1)]; out = np.zeros((384, 2304, 4), np.uint8)
    for k, t in enumerate(q):
        s = 360 / max(t.shape[:2]); t = shrink(t, (round(t.shape[1] * s), round(t.shape[0] * s))); y, x = (384 - t.shape[0]) // 2, k * 384 + (384 - t.shape[1]) // 2; out[y:y + t.shape[0], x:x + t.shape[1]] = t
    save(bleed(out), 'ui/parts')
if __name__ == '__main__':
    raw, *names = sys.argv[1:]
    for n in [n for n in names if n != 'six'] or [n for n in T if (Path(raw) / f'{n}.png').exists()]: T[n](np.array(Image.open(Path(raw) / f'{n}.png').convert('RGBA')))
    if not names or 'six' in names: six(raw)
