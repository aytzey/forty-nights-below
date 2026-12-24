"""Turn a painted pose sheet (transparent PNG) into a game strip: one row, equal cells, one scale, feet on one line.

python3 tools/cut.py art/raw/fox-2.png assets/units/fox-2.png --grid 2x2 [--cell 640x512] [--fill .84] [--air 1,3]
--grid COLSxROWS read left to right, top row first. --fill is the first pose's height as a share of the cell.
--onto STRIP keeps that strip and adds this sheet's poses after the first one. The first pose repeats pose --like of the strip (its first) and only sets the scale (times --grow).
--air lists poses (from 0) that keep their height above the ground line instead of being set down on it.
Fails when a pose touches its neighbour or the sheet edge: paint that sheet again with more room.
"""
import argparse, sys
import numpy as np
from PIL import Image
from scipy import ndimage

def pair(s): return tuple(int(v) for v in s.split('x'))
a = argparse.ArgumentParser()
a.add_argument('sheet'); a.add_argument('out')
a.add_argument('--grid', type=pair, default=(2, 2)); a.add_argument('--cell', type=pair, default=(640, 512))
a.add_argument('--fill', type=float, default=.84); a.add_argument('--air', default=''); a.add_argument('--onto'); a.add_argument('--like', type=int, default=0); a.add_argument('--grow', type=float, default=1)
o = a.parse_args()
im = np.array(Image.open(o.sheet).convert('RGBA')); h, w = im.shape[:2]
im[im[..., 3] < 12] = 0
cols, rows = o.grid; n = cols * rows; W, H = o.cell; base = H - 20
lab, k = ndimage.label(im[..., 3] > 40, np.ones((3, 3)))
if not k: sys.exit('empty sheet: is the background really transparent?')
size = ndimage.sum_labels(np.ones_like(lab), lab, range(1, k + 1)); box = ndimage.find_objects(lab)
mid = ndimage.center_of_mass(lab > 0, lab, range(1, k + 1)); owner = np.full(k + 1, -1)
for i in range(k):
    if size[i] < w * h * .00004: continue
    y, x = mid[i]; owner[i + 1] = int(y * rows / h) * cols + int(x * cols / w)
    if size[i] > w * h * .004:
        s = box[i]; ch, cw = s[0].stop - s[0].start, s[1].stop - s[1].start
        if cw > w / cols * 1.25 or ch > h / rows * 1.25: sys.exit(f'pose near {int(x)},{int(y)} runs into its neighbour')
        if (s[0].start < 2 or s[1].start < 2 or s[0].stop > h - 2 or s[1].stop > w - 2) and min(ch, cw) > 60:
            print(f'warning: pose near {int(x)},{int(y)} touches the sheet edge', file=sys.stderr)
near = ndimage.distance_transform_edt(lab == 0, return_distances=False, return_indices=True)
own = owner[lab[near[0], near[1]]]
poses = []
for f in range(n):
    p = im.copy(); p[own != f] = 0
    ys, xs = np.nonzero(p[..., 3] > 40)
    if len(ys) < 400: sys.exit(f'pose {f} is missing')
    t, b, l, r = ys.min(), ys.max() + 1, xs.min(), xs.max() + 1
    poses.append((p[t:b, l:r], (xs - l).mean(), (f // cols + 1) * h / rows - b))
floor = poses[0][2]; air = {int(v) for v in o.air.split(',') if v}
scale = min([o.fill * H / poses[0][0].shape[0]] + [(W - 8) / 2 / max(cx, p.shape[1] - cx) for p, cx, _ in poses]
            + [(base - 4) / (p.shape[0] + (max(0, up - floor) if f in air else 0)) for f, (p, _, up) in enumerate(poses)])
if o.onto:
    old = Image.open(o.onto).convert('RGBA'); first = np.nonzero(np.array(old.crop((W * o.like, 0, W * o.like + W, H)))[..., 3] > 40)
    fit, scale = scale, sum(np.ptp(v) + 1 for v in first) / sum(poses[0][0].shape[:2]) * o.grow
    if fit < scale * .97: print(f'{o.out}: poses need {fit / scale:.0%} to fit the cell', file=sys.stderr)
    poses, air, n = poses[1:], {v - 1 for v in air}, n - 1
strip = Image.new('RGBA', (W * n, H))
for f, (p, cx, up) in enumerate(poses):
    q = p.astype(np.float32); q[..., :3] *= q[..., 3:] / 255          # resize premultiplied: no pale fringe
    k = min(scale, (W - 8) / 2 / max(cx, p.shape[1] - cx), (base - 4) / p.shape[0])
    sz = (max(1, round(p.shape[1] * k)), max(1, round(p.shape[0] * k)))
    q = np.stack([np.array(Image.fromarray(q[..., c]).resize(sz, Image.LANCZOS)) for c in range(4)], -1).clip(0, 255)
    q[..., :3] = np.where(q[..., 3:] > 0, q[..., :3] * 255 / np.maximum(q[..., 3:], 1), 0).clip(0, 255)
    lift = min(round(max(0, up - floor) * k), base - sz[1]) if f in air else 0
    strip.paste(Image.fromarray(q.astype(np.uint8), 'RGBA'), (W * f + round(W / 2 - cx * k), base - sz[1] - lift))
s = np.array(strip); idx = ndimage.distance_transform_edt(s[..., 3] < 8, return_distances=False, return_indices=True)
s[..., :3] = s[idx[0], idx[1], :3]                                    # bleed colour under the alpha edge
if o.onto:
    s = np.concatenate([np.array(old), s], 1); n = s.shape[1] // W
Image.fromarray(s).save(o.out, optimize=True)
prev = Image.new('RGBA', (W * n // 2, H // 2 + 130), (52, 70, 58, 255)); v = Image.fromarray(s)
prev.alpha_composite(v.resize((W * n // 2, H // 2), Image.LANCZOS), (0, 0))
prev.alpha_composite(v.resize((W * n // 4, H // 4), Image.LANCZOS), (0, H // 2))
prev.convert('RGB').save('/tmp/cut-' + o.out.replace('/', '_')); print(f'{n} poses, scale {scale:.2f}, look at /tmp/cut-' + o.out.replace('/', '_'))
