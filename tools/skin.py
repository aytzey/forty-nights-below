"""Puts photographed poses back into the strip whose poses they were taken after: same cells, same feet.

python3 tools/skin.py NAME OLD_STRIP SIZE SHEET_A SHEET_B [SIZE_A SIZE_B]     -> assets/units/NAME.png
Sheet a holds the first poses of the strip, sheet b the rest, each laid out as art/prompts/v17/lib.py lays out its guide.
SIZE is 1, or a little less for a body that would leave its cell. 
A variety that was photographed over the sheets of another body takes the two sizes that one printed, and its new strip as OLD_STRIP.
"""
import sys
from pathlib import Path
import numpy as np
from PIL import Image
from scipy import ndimage

def poses(path, grid):
    """Every figure of a sheet by itself, however far it reaches into the next cell."""
    im = np.array(Image.open(path).convert('RGBA')); im[im[..., 3] < 10] = 0; h, w = im.shape[:2]; c, r = grid
    lab, k = ndimage.label(im[..., 3] > 40, np.ones((3, 3))); size = ndimage.sum_labels(np.ones_like(lab), lab, range(1, k + 1)); mid = ndimage.center_of_mass(lab > 0, lab, range(1, k + 1))
    owner = np.full(k + 1, -1)
    for i, (y, x) in enumerate(mid):
        if size[i] >= 30: owner[i + 1] = min(int(y * r / h), r - 1) * c + min(int(x * c / w), c - 1)
        if size[i] > w * h / c / r * .75: sys.exit(f'{path}: two poses run into each other')
    near = ndimage.distance_transform_edt(lab == 0, return_distances=False, return_indices=True); own = owner[lab[near[0], near[1]]]
    for n in range(c * r):
        p = im.copy(); p[own != n] = 0
        if (p[..., 3] > 40).sum() < 4000: sys.exit(f'{path}: pose {n} is missing')
        # A picture larger than its cell, so that nothing is cut off yet.
        x, y = round((n % c - .5) * w / c), round((n // c - .5) * h / r)
        out = np.zeros((2 * h // r, 2 * w // c, 4), np.uint8); a = [max(y, 0), min(y + out.shape[0], h), max(x, 0), min(x + out.shape[1], w)]
        out[a[0] - y:a[1] - y, a[2] - x:a[3] - x] = p[a[0]:a[1], a[2]:a[3]]; yield out

def small(p, k):
    """Resized with the colour weighed by how solid it is: no pale fringe."""
    q = p.astype(np.float32); q[..., :3] *= q[..., 3:] / 255; size = (round(p.shape[1] * k), round(p.shape[0] * k))
    q = np.stack([np.array(Image.fromarray(q[..., i]).resize(size, Image.LANCZOS)) for i in range(4)], -1).clip(0, 255)
    q[..., :3] = np.where(q[..., 3:] > 0, q[..., :3] * 255 / np.maximum(q[..., 3:], 1), 0).clip(0, 255); return q.astype(np.uint8)

def floor(cell):
    rows = np.nonzero((cell[..., 3] > 90).sum(1) > 3)[0]; return rows.max() if len(rows) else 0

def strip(old, sheets, hero, fit=1, sizes=None):
    old = np.array(Image.open(old).convert('RGBA')); H = 512; W = 560 if hero else 640; n = old.shape[1] // W; done = []; cut = []; ratio = []
    for path in sheets:
        g = (2, 2) if not hero and not cut else (3, 2); k = min(1536 / g[0] / W, 1024 / g[1] / H); at = sum(len(c[1]) for c in cut); all_ = list(poses(path, g))[:n - at]
        cut.append((path, all_, 1536 / k / (all_[0].shape[1] / 2 * g[0]))); solid = lambda v: (v[..., 3] > 90).sum()
        ratio.append((sum(map(solid, all_)) * cut[-1][2] ** 2 / solid(old[:, at * W:(at + len(all_)) * W])) ** .5)
    # Both sheets at one size, or the body swells when it stops walking.
    sizes = sizes or [round(float(fit * min(ratio) / r), 4) for r in ratio]; print(Path(sheets[0]).stem, 'larger than the older strip by', [round(float(r), 3) for r in ratio], 'sizes', *sizes)
    for (path, all_, k), r in zip(cut, sizes):
        for p in all_:
            i = len(done); q = small(p, k * r); y, x = (q.shape[0] - H) // 2, (q.shape[1] - W) // 2
            was = old[:, i * W:(i + 1) * W]; down = floor(was) - (floor(q) - y)
            if abs(down) > 60: print(f'{path}: pose {i} stood {down} pixels off')
            cell = np.zeros((H, W, 4), np.uint8); a = y - down; src = q[max(a, 0):a + H, x:x + W]; cell[max(-a, 0):max(-a, 0) + len(src)] = src
            lost = (q[..., 3] > 90).sum() - (cell[..., 3] > 90).sum()
            if lost > 150: print(f'{path}: pose {i} loses {lost} pixels at the edge of its cell')
            done.append(cell)
    s = np.concatenate(done, 1); idx = ndimage.distance_transform_edt(s[..., 3] < 8, return_distances=False, return_indices=True); s[..., :3] = s[idx[0], idx[1], :3]
    return s

if __name__ == '__main__':
    name, old, fit, a, b, *sizes = sys.argv[1:]
    Image.fromarray(strip(old, [a, b], name.split('-')[0] in ('lal', 'boran', 'saye'), float(fit), [float(k) for k in sizes])).save(f'assets/units/{name}.png', optimize=True)
