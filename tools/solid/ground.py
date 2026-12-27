"""ground.py <folder with t-slab, t-soil, t-pool, t-ice, t-far2> <out folder>: the board, the land round it, its pools and the wood behind as .obj (cm, the engine's axes), and their paintings; stone and soil repeat without a seam.
Every hex is a paving stone of its own, cut to the exact hexagon, and moss swells out of the joints. How high things stand is read from the painting, so the light falls on real edges."""
import sys, os, numpy as np
from PIL import Image
from scipy.ndimage import gaussian_filter, map_coordinates
src, out = sys.argv[1:3]; os.makedirs(out, exist_ok=True); N, TILE = 2048, 430.
COLS, ROWS, W, HI, S = 12, 7, 332 / 3, 254 / 3, 166 * 1.1547 / 127          # as src/field.rs lays them; S: how much deeper the ground is than its picture
MID = (COLS - 1) / 2 + .25; BOARD = [(q % COLS, q // COLS) for q in range(COLS * ROWS)]
R = W / 3**.5; rng = np.random.default_rng(4); g = lambda x, s: gaussian_filter(x, s, mode='wrap')
def seamless(a):
    r = np.roll(a, (N // 2, N // 2), (0, 1)); t = np.minimum(np.arange(N), N - 1 - np.arange(N)) / (N * .16); w = np.minimum.outer(t, np.ones(N)); w = np.minimum(w, np.minimum.outer(np.ones(N), t)); w = np.clip(w, 0, 1)[..., None]; w = w * w * (3 - 2 * w)
    return a * w + r * (1 - w)
def skin(pic, name, rough):
    """The three paintings of a ground, and how high it stands."""
    a = seamless(np.asarray(Image.open(f'{src}/{pic}.png').convert('RGB').resize((N, N), 1), np.float32) / 255); lum = a @ np.array([.3, .59, .11], np.float32)
    h = .7 * (g(lum, 1) - g(lum, 26)) + .5 * (g(lum, 5) - g(lum, 60)); h = np.clip(.5 + h / (6 * h.std()), 0, 1); fine = h * 30
    dx, dy = np.roll(fine, -1, 1) - np.roll(fine, 1, 1), np.roll(fine, -1, 0) - np.roll(fine, 1, 0); n = np.stack([-dx, -dy, np.ones_like(dx) * 2.2], 2); n /= np.linalg.norm(n, axis=2, keepdims=True)
    ao = np.clip(1 - 1.6 * np.maximum(g(h, 12) - h, 0), .35, 1)
    for x, k in ((a, 'd'), (n * .5 + .5, 'n'), (np.stack([ao, rough - .15 * h, h], 2), 'm')): Image.fromarray((np.clip(x, 0, 1) * 255).astype(np.uint8)).save(f'{out}/{name}_{k}.png')
    return g(h, 6)
slab, soil, dots = skin('t-slab', 'slab', .9), skin('t-soil', 'soil', .95), {}
# The skins of the other lands lie on the same stones and the same earth.
for f in sorted(os.listdir(src)):
    n = f[2:-4]
    if f[:2] == 't-' and n[1:2] == '-' and n[-4:] in ('slab', 'soil'): skin(f[:-4], n, .9 if n[-4:] == 'slab' else .95)
    if f[:2] == 't-' and n[-4:] == '-far': Image.open(f'{src}/{f}').convert('RGB').save(f'{out}/{n}_d.png')
for pic, name in (('t-pool', 'water'), ('t-ice', 'ice')): Image.open(f'{src}/{pic}.png').convert('RGB').resize((512, 512), 1).save(f'{out}/{name}_d.png')
Image.open(f'{src}/t-far2.png').convert('RGB').save(f'{out}/far_d.png')
high = lambda soft, x, y, s: map_coordinates(soft, [(y / TILE % 1) * N, (x / TILE % 1) * N], order=1, mode='wrap') * s   # texture: u along y of the world, v along -x
def noise(x, y, size, seed):
    q = dots.setdefault(seed, np.random.default_rng(seed).random((64, 64))); return map_coordinates(q, [(y / size) % 64, (x / size) % 64], order=3, mode='wrap') * 2 - 1
def write(name, V, F, U, U2=None):
    with open(f'{out}/{name}.obj', 'w') as f:
        f.write(f'o {name}\ns 1\n'); f.writelines('v %.3f %.3f %.3f\n' % tuple(v) for v in V); f.writelines('vt %.5f %.5f\n' % tuple(u) for u in U); f.writelines('f ' + ' '.join(f'{i+1}/{i+1}' for i in t) + '\n' for t in F)
    print(name, len(V), 'points', len(F), 'faces')
# Clouds of three sizes in one small picture that repeats: cheaper for the graphics card than working them out for every point.
def cloud(k, seed, n=256):
    g = np.random.default_rng(seed).random((k, k)); t = np.arange(n) * k / n; i = t.astype(int); f = t - i; f = f * f * (3 - 2 * f); j = (i + 1) % k
    a, b = g[i][:, i] * (1 - f) + g[i][:, j] * f, g[j][:, i] * (1 - f) + g[j][:, j] * f; return a * (1 - f)[:, None] + b * f[:, None]
Image.fromarray((np.stack([cloud(8, 1), cloud(16, 2), cloud(32, 3)], 2) * 255).astype(np.uint8)).save(f'{out}/cloud_m.png')
# ---- the board: rings of points from the middle of each stone to its worn edge, over the moss in the joint to the exact hexagon, and down its side
def rim(t, r):  # a hexagon with a point away from the eye, r: of the way to the edge
    return r / np.cos(np.asarray(t) % (np.pi / 3) - np.pi / 6)
assert abs(rim(np.pi / 2, 1) - 1) < 1e-9 and abs(rim(0, 1) - 1.1547) < 1e-3  # its neighbours in a row lie flat against it
MOSS = 9
def stones(name, cells, K):
  V, F, U = [], [], []
  for X, Y, sink in cells:
    cx = -(Y * HI * .75) * S; cy = (X - MID + (Y & 1) * .5) * W; lift = rng.uniform(-1, 1) - sink; tilt = rng.uniform(-.012, .012, 2) * (1 + sink * .5); base = len(V)
    rings = [(0, 0), (.2, 0), (.38, 0), (.54, 0), (.68, 0), (.79, 0), (.87, -.1), (.918, -.8), (.944, -2.6), (.96, -1.7), (.98, -.5), (1, -.2), (1, -30)]
    for j, (r, z) in enumerate(rings):
        t = 2 * np.pi * np.arange(K if j else 1) / K; stone = 5 < j < MOSS; c6 = np.cos(6 * t) > .9
        rr = rim(t, W / 2) * r * (1 - .022 * (c6 & stone)) + noise(np.cos(t) * 40 + cx, np.sin(t) * 40 + cy, 11, 7) * 1.5 * stone; x, y = cx + np.cos(t) * rr, cy + np.sin(t) * rr
        zz = z + (lift + (x - cx) * tilt[0] + (y - cy) * tilt[1] + high(slab, y, -x, 5.) - 2.5 + noise(x, y, 60, 3) if j < MOSS else noise(x, y, 14, 9) * 1.3 * (j < len(rings) - 1) - sink)
        V += list(zip(x, y, np.broadcast_to(zz, x.shape))); U += [((X + .5) / COLS, 1 - (Y + .5) / ROWS)] * len(t)  # the engine turns the second one over
    F += [(base, base + 1 + (i + 1) % K, base + 1 + i) for i in range(K)]
    for j in range(len(rings) - 2):
        p, o = base + 1 + j * K, base + 1 + (j + 1) * K; F += [(p + i, p + (i + 1) % K, o + (i + 1) % K, o + i) for i in range(K)]
  write(name, V, [t[::-1] for t in F], U)
stones('board', [(*q, 0) for q in BOARD], 30)
# The paving goes on where nobody fights: sunken, crooked, grown over, and here and there a stone is gone.
YARD = [(X, Y, rng.uniform(1.5, 5)) for Y in range(-3, ROWS + 2) for X in range(-3, COLS + 3) if (X, Y) not in BOARD and rng.random() > (.5 if Y < -1 or X < -1 or X > COLS else .12)]
stones('yard', YARD, 18)
# ---- the land: it closes tightly round the board, stays under the stones, and rises where the valley ends
gx, gy = np.concatenate([np.linspace(-1100, -820, 10), np.linspace(-800, 160, 56), np.linspace(180, 520, 18)]), np.concatenate([np.linspace(-1700, -860, 24), np.linspace(-840, 820, 92), np.linspace(840, 1700, 24)])
X, Y = np.meshgrid(gx, gy, indexing='ij'); near = np.full(X.shape, 1e9)
for x, y in BOARD + [t[:2] for t in YARD]:
    dx, dy = np.abs(X + (y * HI * .75) * S), np.abs(Y - (x - MID + (y & 1) * .5) * W); near = np.minimum(near, np.maximum(dy, dy * .5 + dx * .8660254) - W / 2)
s = np.clip(near / 80, 0, 1); s = s * s * (3 - 2 * s); side = np.maximum(np.maximum(Y - 880, -900 - Y), 0)
Z = -5 + s * 9 + noise(X, Y, 95, 1) * 8 * s + noise(X, Y, 34, 2) * 3 * s + side * .2 * (1 + .5 * noise(X, Y, 260, 5)) + np.maximum(X - 330, 0) * .1 + (high(soil, Y, -X, 8.) - 4) * s
# Under the board it lies lower than any water: a pool ends at the moss of its neighbours.
inside = np.min([np.maximum(np.abs(Y - (x - MID + (y & 1) * .5) * W), np.abs(Y - (x - MID + (y & 1) * .5) * W) * .5 + np.abs(X + (y * HI * .75) * S) * .8660254) for x, y in BOARD], 0) < W / 2 + 12
Z = np.where(near < -24, -40, np.where(inside, np.minimum(Z, -20), Z))
V = np.stack([X, Y, Z], 2).reshape(-1, 3); U = np.zeros((len(V), 2)); w = len(gy); F = [(i * w + j, i * w + j + 1, (i + 1) * w + j + 1, (i + 1) * w + j) for i in range(len(gx) - 1) for j in range(w - 1)]
F = [t for t in F if V[list(t), 2].min() > -40]; write('land', V, [t[::-1] for t in F], U)
# The wood behind: a painting that stands upright where the valley closes. The page sees only its lower part.
write('far', [(0, -1300, -30), (0, 1300, -30), (0, 1300, 300), (0, -1300, 300)], [(0, 3, 2, 1)], [(0, .1), (1, .1), (1, .48), (0, .48)])
# Shafts of the low sun between the trees: long sheets that lie in the light's own way and turn their face to the eye.
L, EYE = np.array([-.370, .696, -.616]), np.array([-1642., 0, 1225.5]); V, F, U = [], [], []
for x, y, wide, up in ((90, -470, 95, 620), (150, -300, 45, 700), (40, -640, 130, 560), (230, -20, 80, 640), (260, 170, 40, 700), (200, 470, 110, 620), (300, 700, 60, 660)):
    foot = np.array([x, y, -20.]); top = foot - L * up; side = np.cross(L, (foot + top) / 2 - EYE); side = side / np.linalg.norm(side) * wide / 2; b = len(V)
    V += [top - side, top + side, foot + side, foot - side]; U += [(0, 0), (1, 0), (1, 1), (0, 1)]; F.append((b, b + 1, b + 2, b + 3))
write('shaft', V, F, U)
# One hexagon each for water, ice and whatever lies in a hole.
t = np.pi / 6 + np.arange(6) * np.pi / 3
for n in ('water', 'ice', 'pit'): write(n, [(0, 0, 0)] + [(np.sin(q) * R * .99, np.cos(q) * R * .99, 0) for q in t - np.pi / 6 + np.pi / 6], [(0, 1 + (i + 1) % 6, 1 + i) for i in range(6)], [(.5, .5)] + [(.5 + .5 * np.sin(q), .5 + .5 * np.cos(q)) for q in t])
