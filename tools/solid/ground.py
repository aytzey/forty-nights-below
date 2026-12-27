"""ground.py <t-ground.png> <out folder>: the board and the land round it as .obj (cm, the engine's axes), and the ground's paintings, made to repeat without a seam.
Every hex is a worn slab of its own. How high the stones stand is read from the painting, so the light falls on real edges, and the finest of it goes into the normals."""
import sys, os, numpy as np
from PIL import Image
from scipy.ndimage import gaussian_filter, map_coordinates
pic, out = sys.argv[1:3]; os.makedirs(out, exist_ok=True); N, TILE = 2048, 560.
W, HI, S = 166., 127., 166 * 1.1547 / 127          # as src/field.rs lays them; S: how much deeper the ground is than its picture
R = W / 3**.5; rng = np.random.default_rng(4)
a = np.asarray(Image.open(pic).convert('RGB').resize((N, N), 1), np.float32) / 255
def seamless(a):
    r = np.roll(a, (N // 2, N // 2), (0, 1)); t = np.minimum(np.arange(N), N - 1 - np.arange(N)) / (N * .16); w = np.minimum.outer(t, np.ones(N)); w = np.minimum(w, np.minimum.outer(np.ones(N), t)); w = np.clip(w, 0, 1)[..., None]; w = w * w * (3 - 2 * w)
    return a * w + r * (1 - w)
a = seamless(a); g = lambda x, s: gaussian_filter(x, s, mode='wrap')
mx, mn = a.max(2), a.min(2); sat = (mx - mn) / np.maximum(mx, .02); lum = a @ np.array([.3, .59, .11], np.float32)
stone = 1 / (1 + np.exp((g(sat, 5) - .43) * 22)); stone = (stone - stone.min()) / np.ptp(stone)
h = 1.0 * g(stone, 4) + .55 * (lum - g(lum, 24)) + .25 * (g(lum, 3) - g(lum, 40)); h = (h - h.min()) / np.ptp(h)
fine = h * 26; dx, dy = np.roll(fine, -1, 1) - np.roll(fine, 1, 1), np.roll(fine, -1, 0) - np.roll(fine, 1, 0); n = np.stack([-dx, -dy, np.ones_like(dx) * 2.2], 2); n /= np.linalg.norm(n, axis=2, keepdims=True)
save = lambda x, k: Image.fromarray((np.clip(x, 0, 1) * 255).astype(np.uint8)).save(f'{out}/{k}.png')
ao = np.clip(1 - 2.2 * np.maximum(g(h, 14) - h, 0), .25, 1)
save(a, 'ground_d'); save(n * .5 + .5, 'ground_n'); save(np.stack([ao, .92 - .22 * stone, np.clip(h, 0, 1)], 2), 'ground_m')
soft, dots = g(h, 6), {}
high = lambda x, y, s=6.: map_coordinates(soft, [(y / TILE % 1) * N, (x / TILE % 1) * N], order=1, mode='wrap') * s   # texture: u along y of the world, v along -x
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
# ---- the board: rings of points from the middle of each slab to its worn edge and down its side
V, F, U = [], [], []
def rim(t, r):  # a hexagon with a point up and soft corners, r: of the way to the edge
    t = np.asarray(t); d = np.cos((t - np.pi / 6) % (np.pi / 3) - np.pi / 6); return r / np.maximum(d, .5)
for q in range(40):
    X, Y = q % 8, q // 8; cx = -(Y * HI * .75) * S; cy = (X - 3.75 + (Y & 1) * .5) * W; lift = rng.uniform(-1.6, 1.6); tilt = rng.uniform(-.012, .012, 2); base = len(V); K = 48; ap = W / 2 - 3.2
    rings = [(.0, 0), (.16, 0), (.32, 0), (.48, 0), (.63, 0), (.76, 0), (.86, 0), (.925, 0), (.965, -.9), (.988, -2.6), (1.0, -5.6), (1.006, -30)]
    for j, (r, z) in enumerate(rings):
        t = 2 * np.pi * np.arange(K if j else 1) / K; c, q6 = r > .9, np.cos(6 * (t - np.pi / 2)) > .9
        rr = rim(t, ap) * r * (1 - .035 * (q6 & c)) + noise(np.cos(t) * 40 + cx, np.sin(t) * 40 + cy, 13, 7) * 2.2 * c
        x, y = cx + np.cos(t) * rr, cy + np.sin(t) * rr
        zz = lift + (x - cx) * tilt[0] + (y - cy) * tilt[1] + z + (high(y, -x, 5.) - 2.5 + noise(x, y, 60, 3) * .8) * (1 if j < 9 else .4 if j < 11 else 0)
        V += list(zip(x, y, zz)); U += [((X + .5) / 8, 1 - (Y + .5) / 5)] * len(t)  # the engine turns the second one over
    F += [(base, base + 1 + (i + 1) % K, base + 1 + i) for i in range(K)]
    for j in range(len(rings) - 2):
        p, o = base + 1 + j * K, base + 1 + (j + 1) * K; F += [(p + i, p + (i + 1) % K, o + (i + 1) % K, o + i) for i in range(K)]
F = [t[::-1] for t in F]; write('board', V, F, U)
# ---- the land: flat and mossy between the slabs, rising where the valley ends
gx, gy = np.concatenate([np.linspace(-1500, -820, 14), np.linspace(-780, 160, 48), np.linspace(200, 2600, 44)]), np.concatenate([np.linspace(-2600, -860, 28), np.linspace(-820, 780, 74), np.linspace(820, 2600, 28)])
X, Y = np.meshgrid(gx, gy, indexing='ij'); out_x = np.maximum(np.maximum(X - 110, -690 - X), 0); out_y = np.maximum(np.maximum(Y - 720, -740 - Y), 0); d = np.hypot(out_x, out_y); s = np.clip(d / 90, 0, 1); s = s * s * (3 - 2 * s)
Z = -9 + s * 8 + noise(X, Y, 95, 1) * 7 * s + noise(X, Y, 34, 2) * 2.2 + np.maximum(out_y - 160, 0) * .16 * (1 + .5 * noise(X, Y, 260, 5)) + np.maximum(X - 700, 0) * .06 + high(Y, -X, 7.) - 3.5
Z = np.where((X > -720) & (X < 130) & (Y > -760) & (Y < 740), np.minimum(Z, -6), Z)
V = np.stack([X, Y, Z], 2).reshape(-1, 3); U = np.zeros((len(V), 2)); w = len(gy); F = [(i * w + j, i * w + j + 1, (i + 1) * w + j + 1, (i + 1) * w + j) for i in range(len(gx) - 1) for j in range(w - 1)]
# Under the middle of a slab nobody ever sees it, and through a pool one would.
def hidden(t):
    c = V[list(t)].mean(0); r = round(-c[0] / (HI * .75 * S)); return 0 <= r < 5 and any(np.hypot(c[0] + r * HI * .75 * S, c[1] - (q - 3.75 + (r & 1) * .5) * W) < 52 for q in range(8))
F = [t for t in F if not hidden(t)]; write('land', V, [t[::-1] for t in F], U)
# The wood far behind: a painting that stands upright where the valley closes. Only a strip of its middle is ever seen.
write('far', [(0, -1700, -500), (0, 1700, -500), (0, 1700, 633), (0, -1700, 633)], [(0, 3, 2, 1)], [(0, 0), (1, 0), (1, 1), (0, 1)])
# Shafts of the low sun between the trees: long sheets that lie in the light's own way and turn their face to the eye.
L, EYE = np.array([-.370, .696, -.616]), np.array([-1656.3, 0, 962.5]); V, F, U = [], [], []
for x, y, wide, up in ((90, -470, 95, 620), (150, -300, 45, 700), (40, -640, 130, 560), (230, -20, 80, 640), (260, 170, 40, 700), (200, 470, 110, 620), (300, 700, 60, 660)):
    foot = np.array([x, y, -20.]); top = foot - L * up; side = np.cross(L, (foot + top) / 2 - EYE); side = side / np.linalg.norm(side) * wide / 2; b = len(V)
    V += [top - side, top + side, foot + side, foot - side]; U += [(0, 0), (1, 0), (1, 1), (0, 1)]; F.append((b, b + 1, b + 2, b + 3))
write('shaft', V, F, U)
# One hexagon each for water, ice and whatever lies in a hole.
t = np.pi / 6 + np.arange(6) * np.pi / 3
for n in ('water', 'ice', 'pit'): write(n, [(0, 0, 0)] + [(np.sin(q) * R * .99, np.cos(q) * R * .99, 0) for q in t - np.pi / 6 + np.pi / 6], [(0, 1 + (i + 1) % 6, 1 + i) for i in range(6)], [(.5, .5)] + [(.5 + .5 * np.sin(q), .5 + .5 * np.cos(q)) for q in t])
