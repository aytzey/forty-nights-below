"""Gives every painted figure a skeleton: joints for each pose, and a mesh whose corners follow them.

python3 tools/rig.py look OUT.png SHEET...    joints drawn over the poses
python3 tools/rig.py fit [SHEET...]           joints of the drawn-by-hand sheets -> every sheet of the same body (tools/joints.json)
python3 tools/rig.py build [SHEET...]         tools/joints.json -> assets/rig/figures.bin

HAND holds the joints that a person read off a few sheets, in pixels of a pose cell. All sheets of a body are painted in the
same poses, so `fit` carries them over: each joint looks for the spot that resembles its own. FIX holds what that got wrong.
"""
import json, multiprocessing, struct, sys
from pathlib import Path
import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage, sparse
from scipy.sparse.csgraph import dijkstra
from scipy.sparse.linalg import splu
from joints import HAND, FIX

ROOT = Path(__file__).parent.parent
NOTE = Path(__file__).parent / 'joints.json'
# Joints of each kind of body. Legs and arms: a is the one farther back in the picture, b the one farther to the front.
JOINTS = {
    'beast': 'hip chest neck nose ear tail0 tail1 tail2 ha_k ha_f hb_k hb_f fa_k fa_f fb_k fb_f'.split(),
    'moth': 'hip chest neck beak feeler legs knees claws nu nu_t nl nl_t fu fu_t fl fl_t'.split(),
    'hero': 'hip chest neck top hair cape0 cape1 cape2 a_k a_f b_k b_f ea ha eb hb tip butt'.split(),
}
# Bones as (from, to, where along the first joint's side it takes hold).
BONES = {
    'beast': [('hip', 'chest', 0), ('chest', 'neck', .3), ('neck', 'nose', 0), ('neck', 'ear', .35), ('tail0', 'tail1', .1), ('tail1', 'tail2', 0),
              ('hip', 'ha_k', .45), ('ha_k', 'ha_f', 0), ('hip', 'hb_k', .45), ('hb_k', 'hb_f', 0), ('chest', 'fa_k', .45), ('fa_k', 'fa_f', 0), ('chest', 'fb_k', .45), ('fb_k', 'fb_f', 0)],
    'moth': [('hip', 'chest', 0), ('chest', 'neck', .3), ('neck', 'beak', 0), ('neck', 'feeler', .35), ('legs', 'knees', 0), ('knees', 'claws', 0),
             ('chest', 'nu', .4), ('nu', 'nu_t', 0), ('chest', 'nl', .5), ('nl', 'nl_t', 0), ('chest', 'fu', .4), ('fu', 'fu_t', 0), ('chest', 'fl', .5), ('fl', 'fl_t', 0)],
    'hero': [('hip', 'chest', 0), ('neck', 'top', .1), ('neck', 'hair', .4), ('cape0', 'cape1', .2), ('cape1', 'cape2', 0),
             ('hip', 'a_k', .35), ('a_k', 'a_f', 0), ('hip', 'b_k', .35), ('b_k', 'b_f', 0), ('chest', 'ea', .4), ('ea', 'ha', 0), ('chest', 'eb', .4), ('eb', 'hb', 0),
             ('butt', 'tip', 0)],
}

def body(name):
    return name.split('-')[0]
def kind(name):
    return 'hero' if body(name) in ('lal', 'boran', 'saye') or name.endswith('-figure') else 'moth' if body(name) == 'moth' else 'beast'
def sheet(name):
    return np.array(Image.open(ROOT / 'assets' / ('props' if name == 'hare' else 'folk' if name.endswith('-figure') else 'units') / f'{name}.png').convert('RGBA'))
def cells(name):
    im = sheet(name)
    if name == 'hart' and im.shape[0] != 1000: im = np.array(Image.fromarray(im).resize((im.shape[1] * 1000 // im.shape[0], 1000), Image.LANCZOS))
    h = im.shape[0]; w = h if name in ('hart', 'hare') else h * 560 // 512 if kind(name) == 'hero' else h * 5 // 4
    return [im[:, i * w:(i + 1) * w] for i in range(im.shape[1] // w)]

def known():
    """Every sheet's joints: by hand, or carried over and put right."""
    all_ = json.loads(NOTE.read_text()) if NOTE.exists() else {}
    all_.update(HAND)
    for name, poses in FIX.items():
        for pose, at in poses.items():
            for joint, xy in at.items(): all_[name][pose][JOINTS[kind(name)].index(joint)] = xy
    return all_
def look(out, names):
    rows, notes = [], known()
    for name in names:
        J = notes[name]; row = []
        for c, joints in zip(cells(name), J):
            h, w = c.shape[:2]; bg = Image.new('RGBA', (w, h), (110, 132, 124, 255)); bg.alpha_composite(Image.fromarray(c)); d = ImageDraw.Draw(bg)
            at = dict(zip(JOINTS[kind(name)], joints)); k = h / 512
            for i, (a, b, hold) in enumerate(BONES[kind(name)]):
                if at[a] is None or at[b] is None: continue
                p, q = np.array(at[a], float), np.array(at[b], float); col = f'hsl({i * 47 % 360},100%,60%)'
                d.line([tuple(p), tuple(q)], (0, 0, 0), round(7 * k)); d.line([tuple(p + (q - p) * hold), tuple(q)], col, round(4 * k))
                for v in (p, q): d.ellipse([*(v - 5 * k), *(v + 5 * k)], col, (0, 0, 0))
            row.append(bg.resize((round(w * 300 / h), 300), Image.LANCZOS))
        s = Image.new('RGB', (sum(r.width for r in row), 300)); x = 0
        for r in row: s.paste(r.convert('RGB'), (x, 0)); x += r.width
        rows.append(s)
    s = Image.new('RGB', (max(r.width for r in rows), 300 * len(rows)))
    for i, r in enumerate(rows): s.paste(r, (0, 300 * i))
    s.save(out); print(s.size)

def lay(mould, cell):
    """Size and shift that make one painting cover the other best."""
    a, b = (c[::8, ::8, 3] > 90 for c in (mould, cell)); h, w = b.shape; B = np.fft.rfft2(b, (2 * h, 2 * w)); best = (0,)
    for k in np.arange(.72, 1.4, .04):
        m = np.array(Image.fromarray(a).resize((round(w * k), round(h * k)))); m = m[:2 * h, :2 * w]
        both = np.fft.irfft2(B * np.conj(np.fft.rfft2(m, (2 * h, 2 * w))), (2 * h, 2 * w)); y, x = np.unravel_index(both.argmax(), both.shape)
        best = max(best, (both[y, x] / (m.sum() + b.sum() - both[y, x]), k, (x - 2 * w if x >= w else x) * 8, (y - 2 * h if y >= h else y) * 8))
    return best[1:]

Q = 4                       # pixels of the search
def look_of(cell):
    """What a painting looks like around each point: outline, brush strokes by direction, colour."""
    im = Image.fromarray(cell); im = np.asarray(im.resize((im.width // Q, im.height // Q), Image.BOX), float) / 255; a = im[..., 3]; rgb = im[..., :3] * a[..., None] + .45 * (1 - a[..., None])
    lum = rgb @ (.3, .59, .11); out = []
    for v, much in ((lum, 1.), (a, 1.5)):
        gx, gy = ndimage.gaussian_filter(v, 1, (0, 1)), ndimage.gaussian_filter(v, 1, (1, 0)); m = np.hypot(gx, gy); way = np.arctan2(gy, gx) % np.pi / np.pi * 6
        for b in range(6): out.append(ndimage.gaussian_filter(m * np.clip(1 - np.abs((way - b + 3) % 6 - 3), 0, 1), 1.2) * 9 * much)
    out += [ndimage.gaussian_filter(v, 1.5) * k for v, k in ((a - .5, .7), (rgb[..., 0] - lum, 2.), (rgb[..., 2] - lum, 2.))]
    return np.stack(out)

LIMBS = {'nose': 1.6, 'beak': 1.6}
def tree(k):
    up = {t: f for f, t, _ in BONES[k]}
    if k == 'beast': up['tail0'] = 'hip'
    if k == 'moth': up['legs'] = 'hip'
    return up

def carry(k, mould, cell, joints):
    """Joints of one painting on another of the same pose. Each looks for the place that resembles its own, and the bones hold them together."""
    z, dx, dy = lay(mould, cell); h, w = cell.shape[:2]; m = Image.fromarray(mould).resize((round(w * z), round(h * z)), Image.LANCZOS)
    pad = 80; A = np.pad(look_of(np.asarray(m)), ((0, 0), (pad // Q,) * 2, (pad // Q,) * 2), 'edge'); B = look_of(cell); C, H, W = B.shape
    at = {n: np.array(j, float) * z for n, j in zip(JOINTS[k], joints) if j is not None}; cost = {}
    gy, gx = np.mgrid[:H, :W]
    for n, p in at.items():
        total = 0
        for r in (6, 13):
            x, y = ((p + pad) / Q).round().astype(int); y0, x0 = max(y - r, 0), max(x - r, 0); P = A[:, y0:y + r + 1, x0:x + r + 1]
            yy, xx = np.mgrid[y0 - y:y0 - y + P.shape[1], x0 - x:x0 - x + P.shape[2]]; g = np.exp(-(yy ** 2 + xx ** 2) / (r * .6) ** 2 / 2); size = (H + 2 * r, W + 2 * r)
            fp = np.fft.rfft2(P * g, size); both = np.fft.irfft2((np.fft.rfft2(np.pad(B, ((0, 0), (r, r), (r, r)), 'edge'), size) * np.conj(fp)).sum(0), size)
            power = np.fft.irfft2(np.fft.rfft2(np.pad((B ** 2).sum(0), r, 'edge'), size) * np.conj(np.fft.rfft2(g, size)), size)
            top = lambda v: np.roll(v, (-(y0 - y + r), -(x0 - x + r)), (0, 1))[:H, :W]; both, power = top(both), top(power)
            total = total + 1 - both / np.sqrt(np.maximum(power, 1e-3) * (P ** 2 * g).sum())
        away = np.hypot(gx * Q - p[0] - dx, gy * Q - p[1] - dy); cost[n] = total * LIMBS.get(n, 1.) * 3 + (away / 90) ** 2
    up = tree(k); kids = {}
    for n in at:
        f = up.get(n)
        while f is not None and f not in at: f = up.get(f)
        if f: kids.setdefault(f, []).append(n)
    best = {}
    def gather(n):
        v = cost[n].copy()
        for c in kids.get(n, []):
            u = gather(c); d = (at[c] - at[n]) / Q; soft = 11 if c.startswith(('tail', 'ear', 'n', 'f', 'legs', 'knees', 'claws')) and k == 'moth' or c.startswith(('tail', 'ear')) else 6; R = 24; pick = []
            for axis in (1, 0):
                o = d[1 - axis]; base = int(round(o)); lines = []
                for t in range(-R, R + 1): lines.append(shift(u, -(base + t), axis) + ((base + t - o) / soft) ** 2)
                lines = np.stack(lines); arg = lines.argmin(0); u = np.take_along_axis(lines, arg[None], 0)[0]; pick.append((arg - R + base))
            best[c] = pick; v += u
        return v
    root = 'hip'; v = gather(root); y, x = np.unravel_index(v.argmin(), v.shape); found = {root: (x, y)}
    def spread(n):
        x, y = found[n]
        for c in kids.get(n, []):
            px, py = best[c]; yy = y + py[y, x]; xx = x + px[min(max(yy, 0), H - 1), x]; found[c] = (min(max(xx, 0), W - 1), min(max(yy, 0), H - 1)); spread(c)
    spread(root)
    return [None if j is None else [int(found[n][0] * Q + Q // 2), int(found[n][1] * Q + Q // 2)] for n, j in zip(JOINTS[k], joints)]

def shift(v, by, axis):
    """v moved along an axis; what comes in from outside costs a lot."""
    out = np.full_like(v, 99.); n = v.shape[axis]
    if abs(by) < n:
        a, b = [slice(None)] * 2, [slice(None)] * 2; a[axis], b[axis] = slice(max(by, 0), n + min(by, 0)), slice(max(-by, 0), n - max(by, 0)); out[tuple(a)] = v[tuple(b)]
    return out

def fit_one(name):
    # Mina's scarf was painted onto the sheet of the same age: that one, put right, is the closest mould.
    plain = name.removesuffix('-mina'); hand = name if name in HAND else plain if plain != name else next((k for k in HAND if body(k) == body(name)), None)
    if not hand: return name, None
    c = cells(name); J = HAND[name][:len(c)] if hand == name else [carry(kind(name), a, b, j) for a, b, j in zip(cells(hand), c, known()[hand] if plain != name else HAND[hand])]
    print(name, len(c), flush=True)
    return name, J
def fit(names):
    all_ = sorted(f.stem for f in [*(ROOT / 'assets/units').glob('*.png'), *(ROOT / 'assets/folk').glob('*-figure.png')]) + ['hare']; notes = json.loads(NOTE.read_text()) if NOTE.exists() else {}
    with multiprocessing.Pool(3) as crew: notes.update((n, J) for n, J in crew.imap(fit_one, names or all_) if J)
    NOTE.write_text('{\n' + ',\n'.join(f'{json.dumps(k)}: {json.dumps(v)}' for k, v in sorted(notes.items())) + '\n}\n')

KINDS = ['beast', 'moth', 'hero']
CELL, STEP = 4, 10          # pixels of the solver, pixels between two corners of the mesh; a cell is 512 high

def wings(cell):
    """The violet paint of a moth's wings on somebody who has no bones for them. Left alone it hangs on the nearest tail."""
    c = cell.astype(int); m = (c[..., 3] > 90) & (c[..., 0] - c[..., 1] > 28) & (c[..., 2] - c[..., 1] > 28)
    return ndimage.binary_opening(ndimage.binary_closing(m, iterations=8), iterations=4)
def shares(alpha, bones, stiff=None):
    """How much each pixel of a figure belongs to each bone: heat that flows out of the bones and stays inside the outline. `stiff` paint goes with the trunk."""
    h, w = alpha.shape; H, W = h // CELL, w // CELL
    small = alpha[:H * CELL, :W * CELL].reshape(H, CELL, W, CELL).max((1, 3)) > 60
    idx = np.full((H, W), -1); ys, xs = np.nonzero(small); n = len(ys); idx[ys, xs] = np.arange(n)
    pairs = []
    for dy, dx, d in ((0, 1, 1), (1, 0, 1), (1, 1, 1.414), (1, -1, 1.414)):
        y, x = ys + dy, xs + dx; ok = (y < H) & (x >= 0) & (x < W); to = np.full(n, -1); to[ok] = idx[y[ok], x[ok]]
        k = np.nonzero(to >= 0)[0]; pairs.append((k, to[k], np.full(len(k), d)))
    a, b, d = (np.concatenate(v) for v in zip(*pairs))
    near = ndimage.distance_transform_edt(~small, return_distances=False, return_indices=True)
    source, owner = [], []
    for i, bone in enumerate(bones):
        if bone is None: continue
        p, q, hold = bone; p = p + (q - p) * hold
        for t in np.linspace(0, 1, 2 + int(np.hypot(*(q - p)) / CELL)):
            x, y = np.clip((p + (q - p) * t) / CELL, 0, (W - 1, H - 1)).astype(int); k = idx[near[0, y, x], near[1, y, x]]
            source.append(k); owner.append(i)
    if stiff is not None:
        k = idx[stiff[:H * CELL:CELL, :W * CELL:CELL] & small]; source += list(k); owner += [0] * len(k)
    owned = dict(zip(source, owner))
    road = sparse.coo_matrix((d, (a, b)), (n, n)).tocsr()
    dist, _, first = dijkstra(road, directed=False, indices=list(owned), min_only=True, return_predecessors=True)
    lost = ~np.isfinite(dist); dist[lost] = 1e3
    whose = np.array([owned.get(f, 0) for f in first]); 
    if lost.any():                      # a loose leaf or spark goes with the nearest limb
        tree = np.array(list(owned)); far = np.hypot(ys[lost][:, None] - ys[tree], xs[lost][:, None] - xs[tree]).argmin(1); whose[lost] = [owned[t] for t in tree[far]]; dist[lost] = 1
    heat = 1.6 / np.maximum(dist, .7) ** 2
    L = sparse.coo_matrix((np.concatenate([1 / d, 1 / d]), (np.concatenate([a, b]), np.concatenate([b, a]))), (n, n)).tocsr()
    A = sparse.diags(np.asarray(L.sum(1)).ravel() + heat) - L
    P = np.zeros((n, len(bones))); P[np.arange(n), whose] = heat
    w_ = splu(A.tocsc()).solve(P)
    return w_[idx[near[0], near[1]]], small

def mesh(alpha, bones, stiff=None):
    w, small = shares(alpha, bones, stiff); H, W = small.shape; near = ndimage.binary_dilation(alpha > 8, iterations=9)
    gy, gx = (s // STEP + 1 for s in alpha.shape); used = np.zeros((gy + 1, gx + 1), bool)
    for y in range(gy):
        for x in range(gx):
            if near[y * STEP:(y + 1) * STEP, x * STEP:(x + 1) * STEP].any(): used[y:y + 2, x:x + 2] = True
    ys, xs = np.nonzero(used); v = w[np.minimum(ys * STEP // CELL, H - 1), np.minimum(xs * STEP // CELL, W - 1)]
    best = np.argsort(-v, 1)[:, :4]; share = np.take_along_axis(v, best, 1); share[share < .02] = 0
    share = np.round(share / share.sum(1, keepdims=True) * 255).astype(np.uint8)
    return np.concatenate([np.stack([xs, ys], 1), best, share], 1).astype(np.uint8)

def build(names):
    notes = known()
    out = [b'RIG1', struct.pack('<H', len(notes))]
    for name, poses in notes.items():
        k = kind(name); im = cells(name); q = 512 / im[0].shape[0]
        out.append(struct.pack('<B', len(name)) + name.encode() + struct.pack('<BBBf', KINDS.index(k), len(poses), len(JOINTS[k]), im[0].shape[1] * q))
        for c, joints in zip(im, poses):
            at = dict(zip(JOINTS[k], joints)); a = np.array(Image.fromarray(c[..., 3]).resize((round(c.shape[1] * q), 512), Image.BILINEAR)) if q != 1 else c[..., 3]
            pt = lambda j: None if at[j] is None else np.array(at[j], float) * q
            m = mesh(a, [None if at[f] is None or at[t] is None else (pt(f), pt(t), hold) for f, t, hold in BONES[k]], wings(c) if k == 'beast' and name.endswith('-wings') else None)
            for j in JOINTS[k]: out.append(struct.pack('<ff', *((np.nan, np.nan) if at[j] is None else pt(j))))
            out.append(struct.pack('<H', len(m)) + m.tobytes())
    (ROOT / 'assets/rig').mkdir(exist_ok=True); new = ROOT / 'assets/rig/new'; new.write_bytes(b''.join(out)); new.rename(ROOT / 'assets/rig/figures.bin')
    print(len(notes), 'sheets,', sum(map(len, out)) // 1024, 'KB')

if __name__ == '__main__':
    what, *rest = sys.argv[1:]
    if what == 'look': look(rest[0], rest[1:])
    if what == 'fit': fit(rest)
    if what == 'build': build(rest)
