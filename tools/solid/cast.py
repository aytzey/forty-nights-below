"""Who has a 3D body: how tall, where the joints are (read off tools/solid/grid), and how each one moves."""
from body import *

def beast(j, legs):
    """j: the spine and the head, from behind to the front; legs: name -> hip/shoulder, knee, ankle, toe on the left side."""
    b = {'root': (None, (0, 0, 0), (20, 0, 0))}
    s = j['spine']; names = ['pelvis', 'spine', 'chest', 'neck', 'head']
    for i, n in enumerate(names): b[n] = ('root' if i == 0 else names[i - 1], s[i], s[i + 1])
    # The body hangs on its middle: the pelvis turns by itself.
    t = j['tail']
    for i in range(len(t) - 1): b[f'tail{i+1}'] = ('pelvis' if i == 0 else f'tail{i}', t[i], t[i + 1])
    for i, e in enumerate(j.get('ears', [])):
        for sd, k in (('l', 1), ('r', -1)): b[f'ear{i or ""}_{sd}'] = ('head', (e[0][0], e[0][1] * k, e[0][2]), (e[1][0], e[1][1] * k, e[1][2]))
    L = {}
    for n, (par, h, k, a, z, pole) in legs.items():
        for sd, m in (('l', 1), ('r', -1)):
            q = lambda v: (v[0], v[1] * m, v[2]); w = f'{n}_{sd}'
            b[f'{w}1'], b[f'{w}2'], b[f'{w}3'] = (par, q(h), q(k)), (f'{w}1', q(k), q(a)), (f'{w}2', q(a), q(z)); L[w] = (f'{w}1', f'{w}2', f'{w}3', q(pole))
    return Body(b, L)

BOAR = beast(dict(spine=[(-78, 0, 112), (-30, 0, 118), (35, 0, 120), (90, 0, 116), (118, 0, 104), (168, 0, 70)], tail=[(-104, 0, 118), (-124, 12, 116), (-150, 28, 82)], ears=[((112, 34, 128), (104, 46, 146))]),
    dict(fore=('chest', (68, 36, 104), (56, 42, 72), (68, 43, 36), (84, 43, 5), (-1, 0, 0)), hind=('pelvis', (-66, 34, 102), (-52, 40, 70), (-82, 41, 38), (-68, 41, 5), (1, 0, 0))))

def quad(b, far, duty, high, order, heavy=1., gallop=0.):
    """All moves of a four-legged body. far: cm of ground in one round of the legs. order: when each foot comes down."""
    out = {}; legs = list(b.legs)
    def idle(t):
        w = wave(t); return dict(move=(0, .6 * wave(t, .2), 1.2 * w), rot={'chest': (-.8 * w, 0, 0), 'neck': (1.6 * wave(t, .12), 1.5 * wave(t, .3), 0), 'head': (1.4 * wave(t, .22), 1.2 * wave(t, .4), 0),
            'tail1': (3 * w, 9 * wave(t, .1), 0), 'tail2': (4 * w, 12 * wave(t, .25), 0), 'tail3': (0, 14 * wave(t, .4), 0), 'ear_l': (4 * wave(t, .3), 0, 0), 'ear_r': (4 * wave(t, .5), 0, 0)})
    def run(t):
        f = {k: step(t - order[k], duty, far, high) for k in legs}
        g = wave(t, .1); bob = (5 + 5 * gallop) * (wave(2 * t, .1) if not gallop else wave(t, .15)) / heavy
        return dict(move=(0, 0, bob - 3), feet=f, rot={'pelvis': (-7 * gallop * g + 1.5 * wave(2 * t), 0, 2 * wave(t)), 'spine': (9 * gallop * g, 0, 0), 'chest': (5 * gallop * g, 0, -2 * wave(t)), 'neck': (-7 * gallop * g + 4 * wave(2 * t, .2) / heavy, 0, 0), 'head': (4 * wave(2 * t, .3), 0, 0),
            'tail1': (-14 + 10 * g, 5 * wave(t), 0), 'tail2': (10 * wave(t, .2), 7 * wave(t, .15), 0), 'tail3': (10 * wave(t, .3), 8 * wave(t, .3), 0), 'ear_l': (-22, 0, 0), 'ear_r': (-22, 0, 0)})
    out['idle'], out['run'] = idle, run
    back = lambda x, z=0, p=0: {'fore_l': (x, 0, z, p), 'fore_r': (x * .6, 0, z, p)}
    out['wind'] = dict(move=(-26, 0, -14), rot={'pelvis': (6, 0, 0), 'chest': (8, 0, 0), 'neck': (16, 0, 0), 'head': (-4, 0, 0), 'tail1': (-25, 0, 0), 'ear_l': (-30, 0, 0), 'ear_r': (-30, 0, 0)}, feet={'fore_l': (12, 0, 0, 0), 'fore_r': (4, 0, 0, 0)})
    out['hit'] = dict(move=(46, 0, 4), rot={'pelvis': (-6, 0, 0), 'spine': (-6, 0, 0), 'chest': (-8, 0, 0), 'neck': (-24, 0, 0), 'head': (-22, 0, 0), 'tail1': (22, 0, 0)}, feet={'fore_l': (52, 0, 16, -20), 'fore_r': (38, 0, 4, -10), 'hind_l': (-4, 0, 0, 30), 'hind_r': (8, 0, 0, 24)})
    out['leap'] = dict(move=(8, 0, 26), rot={'pelvis': (-14, 0, 0), 'chest': (-6, 0, 0), 'neck': (10, 0, 0), 'tail1': (-20, 0, 0)}, feet={'fore_l': (44, 0, 58, -30), 'fore_r': (34, 0, 52, -30), 'hind_l': (-40, 0, 26, 60), 'hind_r': (-30, 0, 22, 60)})
    out['hurt'] = dict(move=(-22, 0, -8), rot={'pelvis': (-4, 8, 0), 'spine': (0, 8, 6), 'chest': (-8, 6, 6), 'neck': (-16, 22, 10), 'head': (6, 14, 14), 'tail1': (24, -20, 0), 'ear_l': (-40, 0, 0), 'ear_r': (-40, 0, 0)}, feet={'fore_l': (-14, 0, 0, 0), 'fore_r': (10, 0, 12, 20)})
    out['call'] = dict(move=(-8, 0, 2), rot={'chest': (-8, 0, 0), 'neck': (-26, 0, 0), 'head': (-16, 0, 0), 'tail1': (-22, 0, 0), 'ear_l': (-24, 0, 0), 'ear_r': (-24, 0, 0)}, feet={'fore_l': (6, 0, 0, 0)})
    side = b.bones['chest'][1][2]
    out['down'] = dict(move=(0, side * .82, 44), limp=True, rot={'root': (0, 0, 82), 'spine': (4, 6, 0), 'neck': (8, 10, 0), 'head': (10, 8, 0), 'tail1': (30, 0, 0)},
        feet={'fore_l': (22, 6, 26, 30), 'fore_r': (-8, 0, 14, 40), 'hind_l': (-20, 8, 22, 50), 'hind_r': (12, 0, 12, 40)})
    return out
# The ground one round of the legs covers, as in the run of each.
FAR = {'archer': 330, 'warden': 330, 'witch': 330, 'boar': 300, 'fox': 330, 'shell': 150, 'toad': 210, 'newt': 200, 'moth': 260}
CAST = {'boar': (BOAR, quad(BOAR, 300, .33, 26, dict(hind_l=0, hind_r=.12, fore_l=.45, fore_r=.6), 1.2, .8))}

FOX = beast(dict(spine=[(-62, 0, 98), (-22, 0, 101), (28, 0, 103), (66, 0, 106), (84, 0, 104), (118, 0, 82)], tail=[(-62, 2, 108), (-84, 24, 112), (-104, 52, 114), (-118, 90, 114)], ears=[((82, 15, 116), (86, 23, 142))]),
    dict(fore=('chest', (56, 19, 96), (44, 21, 64), (54, 23, 25), (70, 24, 4), (-1, 0, 0)), hind=('pelvis', (-56, 19, 94), (-42, 23, 64), (-68, 24, 38), (-52, 25, 4), (1, 0, 0))))
CAST['fox'] = (FOX, quad(FOX, 330, .3, 30, dict(hind_l=0, hind_r=.1, fore_l=.42, fore_r=.54), .8, 1.1))

SHELL = beast(dict(spine=[(-78, 0, 84), (-34, 0, 88), (30, 0, 86), (56, 0, 82), (92, 0, 88), (118, 0, 82)], tail=[(-108, 6, 62), (-126, 24, 50), (-144, 46, 46)]),
    dict(fore=('chest', (42, 44, 74), (42, 54, 48), (46, 58, 22), (68, 60, 5), (-1, .3, 0)), hind=('pelvis', (-50, 48, 70), (-48, 62, 46), (-54, 70, 22), (-26, 74, 5), (1, .3, 0))))
CAST['shell'] = (SHELL, quad(SHELL, 150, .62, 14, dict(hind_l=0, fore_l=.25, hind_r=.5, fore_r=.75), 2.6))
# It keeps its shell level: only what sticks out of it moves much, and in danger it draws its head in.
CAST['shell'][1]['hurt'].update(move=(-10, 0, -26), rot={'neck': (6, 0, 0), 'head': (18, 0, 0), 'tail1': (0, 30, 0)}, size={'neck': .8, 'head': .92}, feet={})
CAST['shell'][1]['hit'].update(move=(22, 0, -4), rot={'neck': (-14, 0, 0), 'head': (20, 0, 0)}, feet={'fore_l': (30, 0, 14, -14), 'fore_r': (10, 0, 0, 0)})
CAST['shell'][1]['down'].update(move=(0, 40, 92))
TOAD = beast(dict(spine=[(-56, 0, 52), (-24, 0, 62), (16, 0, 66), (36, 0, 66), (48, 0, 68), (84, 0, 72)], tail=[(-74, 0, 48), (-100, 0, 28)]),
    dict(fore=('chest', (30, 36, 56), (32, 48, 36), (34, 46, 14), (60, 50, 3), (-.6, 1, 0)), hind=('pelvis', (-44, 44, 44), (-6, 62, 48), (-52, 60, 18), (-8, 66, 3), (.9, .9, .15))))
def hops(b):
    """One hop for each round: it gathers itself, flies and lands on its hands."""
    out = quad(b, 210, .3, 20, dict.fromkeys(b.legs, 0), 1.6)
    # time, height, how far the feet of behind and of the front are from under it, how high they are, nose down
    K = [(0, -8, 12, -6, 0, 0, 0), (.14, -12, 2, -20, 0, 0, 6), (.30, 20, -36, 6, 2, 26, -18), (.52, 52, -30, 30, 40, 46, -4), (.74, 26, 0, 36, 32, 10, 12), (.88, -5, 14, 18, 10, 0, 8)]
    def run(t):
        z, hx, fx, hz, fz, p = spline(K, t); air = max(0, min(1, z / 40))
        return dict(move=(0, 0, z), rot={'pelvis': (p, 0, 0), 'chest': (p * .3, 0, 0), 'head': (-p * .9, 0, 0), 'tail1': (-p, 0, 0)}, feet={'fore_l': (fx, 4, fz, 24 * air), 'fore_r': (fx, -4, fz, 24 * air), 'hind_l': (hx, 0, hz, 50 * air), 'hind_r': (hx, 0, hz, 50 * air)})
    out['run'] = run
    out['wind'].update(move=(-14, 0, -18), rot={'pelvis': (-8, 0, 0), 'chest': (-4, 0, 0), 'neck': (-10, 0, 0), 'head': (-10, 0, 0)}, size={'chest': 1.08}, feet={})
    out['hit'].update(move=(26, 0, 6), rot={'pelvis': (8, 0, 0), 'neck': (6, 0, 0), 'head': (-14, 0, 0)}, feet={'fore_l': (20, 2, 0, 0), 'fore_r': (20, -2, 0, 0), 'hind_l': (-8, 0, 0, 20), 'hind_r': (-8, 0, 0, 20)})
    out['leap'] = dict(out['leap'], **{k: v for k, v in run(.4).items()}, size={}); out['down'].update(move=(0, 40, 62))
    return out
CAST['toad'] = (TOAD, hops(TOAD))

NEWT = beast(dict(spine=[(-50, 4, 46), (-18, 0, 50), (22, 0, 50), (52, 4, 46), (66, 8, 44), (100, 14, 38)], tail=[(-62, 8, 48), (-92, 36, 62), (-116, 12, 88), (-84, -58, 114)], ears=[((64, 22, 48), (48, 46, 60))]),
    dict(fore=('chest', (40, 30, 42), (34, 45, 30), (44, 44, 12), (66, 46, 3), (-.6, 1, 0)), hind=('pelvis', (-40, 28, 42), (-34, 44, 30), (-60, 40, 12), (-46, 47, 3), (.6, 1, 0))))
def crawls(b):
    """A quick low run on crossed legs, and its back swings like a rope with it."""
    out = quad(b, 200, .5, 16, dict(hind_l=0, fore_r=.06, hind_r=.5, fore_l=.56), 2.2); run = out['run']
    def snake(t):
        p = run(t); w = lambda s: wave(t, s)
        p['rot'] = {**p['rot'], 'pelvis': (0, 9 * w(0), 3 * w(.1)), 'spine': (0, -9 * w(.1), 0), 'chest': (0, -8 * w(.2), -3 * w(.1)), 'neck': (0, 7 * w(.3), 0), 'head': (0, 5 * w(.35), 0), 'tail1': (0, -14 * w(.15), 0), 'tail2': (0, -16 * w(.3), 0), 'tail3': (0, -16 * w(.45), 0)}
        return p
    out['run'] = snake
    out['wind'].update(move=(-18, 0, -8), rot={'pelvis': (4, 0, 0), 'chest': (-6, 0, 0), 'neck': (-12, 0, 0), 'head': (-10, 0, 0), 'tail1': (-14, 0, 0), 'tail2': (-12, 0, 0), 'ear_l': (-26, 0, 0), 'ear_r': (-26, 0, 0)})
    out['down'].update(move=(0, 30, 44))
    return out
CAST['newt'] = (NEWT, crawls(NEWT))

def moth():
    """It never touches the ground: four wings, six legs that hang, and a body between them that rises when the wings go down."""
    b = {'root': (None, (0, 0, 0), (20, 0, 0)), 'pelvis': ('root', (18, 0, 84), (50, 0, 92)), 'chest': ('pelvis', (50, 0, 92), (84, 0, 96)), 'head': ('chest', (86, 0, 96), (126, 0, 97)),
         'tail1': ('pelvis', (14, 0, 82), (-34, 0, 76)), 'tail2': ('tail1', (-34, 0, 76), (-96, 0, 60))}
    for sd, m in (('l', 1), ('r', -1)):
        for n, par, h, k, t in (('wing', 'chest', (52, 34, 116), (50, 104, 130), (48, 194, 142)), ('low', 'chest', (42, 34, 82), (36, 96, 66), (28, 146, 40))):
            b[f'{n}_{sd}1'] = (par, (h[0], h[1] * m, h[2]), (k[0], k[1] * m, k[2])); b[f'{n}_{sd}2'] = (f'{n}_{sd}1', (k[0], k[1] * m, k[2]), (t[0], t[1] * m, t[2]))
        b[f'ear_{sd}'] = ('head', (112, 7 * m, 116), (72, 30 * m, 156))
        for i, (par, h, t) in enumerate([('chest', (78, 20, 62), (84, 38, 6)), ('pelvis', (34, 24, 58), (22, 44, 4)), ('pelvis', (-4, 18, 54), (-44, 24, 6))]): b[f'leg{i}_{sd}'] = (par, (h[0], h[1] * m, h[2]), (t[0], t[1] * m, t[2]))
    B = Body(b, {})
    def flies(up, back, late=0., legs=0, **more):
        """up: how high the wings stand, back: how far they are swept. The tips come after, and the lower pair after them."""
        rot = {}
        for sd, m in (('l', 1), ('r', -1)):
            rot |= {f'wing_{sd}1': (0, back * m, up * m), f'wing_{sd}2': (0, back * .3 * m, (up * .35 - late) * m), f'low_{sd}1': (0, back * .8 * m, (up * .75 - late * .5) * m), f'low_{sd}2': (0, 0, -late * .7 * m)}
            rot |= {f'leg{i}_{sd}': (legs + 6 * i, 0, 0) for i in range(3)}
        return dict(more, rot={**rot, **more.get('rot', {})})
    def beat(t, n, mid, wide): w = wave(n * t); return mid + wide * w, 26 * wave(n * t, -.25)
    def idle(t):
        up, late = beat(t, 6, 24, 34); return flies(up, 14, late, 4 * wave(t), move=(0, 4 * wave(t), 40 + 5 * wave(6 * t, .22) + 4 * wave(t, .3)), rot={'chest': (2 * wave(t), 0, 0), 'head': (2 * wave(t, .2), 5 * wave(t, .4), 0), 'tail1': (4 * wave(6 * t, .1), 0, 0), 'tail2': (6 * wave(6 * t, .2), 0, 0)})
    def run(t):
        up, late = beat(t, 2, 20, 44); return flies(up, 26, late, 34, move=(0, 0, 44 + 9 * wave(2 * t, .22)), rot={'pelvis': (14, 0, 0), 'chest': (4, 0, 0), 'head': (-14, 0, 0), 'tail1': (-8 + 5 * wave(2 * t, .1), 0, 0), 'tail2': (7 * wave(2 * t, .2), 0, 0)})
    return B, dict(idle=idle, run=run,
        wind=flies(62, 10, -10, -10, move=(-24, 0, 56), rot={'pelvis': (-22, 0, 0), 'chest': (-6, 0, 0), 'head': (18, 0, 0), 'tail1': (24, 0, 0), 'tail2': (16, 0, 0)}),
        hit=flies(-26, 34, 16, -34, move=(40, 0, 36), rot={'pelvis': (10, 0, 0), 'chest': (6, 0, 0), 'head': (-20, 0, 0), 'tail1': (-14, 0, 0)}),
        leap=flies(48, 30, 10, 20, move=(8, 0, 60), rot={'pelvis': (12, 0, 0), 'head': (-10, 0, 0)}),
        hurt=flies(30, -18, -20, 16, move=(-26, 0, 30), rot={'pelvis': (-20, 10, 12), 'chest': (-8, 0, 0), 'head': (16, 16, 0), 'tail1': (28, 0, 0)}),
        down=flies(-8, 16, 4, 52, move=(0, 0, -46), rot={'root': (4, 0, 9), 'chest': (6, 0, 0), 'head': (22, 14, 8), 'tail1': (-6, 0, 0)}),
        call=flies(38, -8, -16, -6, move=(-6, 0, 58), rot={'pelvis': (-16, 0, 0), 'chest': (-6, 0, 0), 'head': (-10, 0, 0), 'tail1': (18, 0, 0)}))
CAST['moth'] = moth()

def man(c, j, cape, capes='chest'):
    """c: how far behind the middle of the feet the body stands. j: joints of the left side and the spine."""
    m = lambda v: (v[0], -v[1], v[2]); b = {'root': (None, (0, 0, 0), (20, 0, 0))}; s = j['spine']; names = ['pelvis', 'spine', 'chest', 'neck', 'head']
    for i, n in enumerate(names): b[n] = ('root' if i == 0 else names[i - 1], (c, 0, s[i]), (c + (4 if n == 'head' else 0), 0, s[i + 1]))
    for sd, q in (('l', lambda v: v), ('r', m)):
        sh, el, wr, tip = map(q, j['arm']); hp, kn, an, toe = map(q, j['leg']); kn2 = tuple(np.add(wr, np.multiply(np.subtract(tip, wr), .48)))
        b[f'clav_{sd}'] = ('chest', (c, sh[1] * .25, sh[2] - 4), sh); b[f'arm_{sd}1'], b[f'arm_{sd}2'], b[f'hand_{sd}'], b[f'grip_{sd}'] = (f'clav_{sd}', sh, el), (f'arm_{sd}1', el, wr), (f'arm_{sd}2', wr, kn2), (f'hand_{sd}', kn2, tip)
        b[f'leg_{sd}1'], b[f'leg_{sd}2'], b[f'foot_{sd}'] = ('pelvis', hp, kn), (f'leg_{sd}1', kn, an), (f'leg_{sd}2', an, toe)
    for i in range(len(cape) - 1): b[f'cape{i+1}'] = (capes if i == 0 else f'cape{i}', cape[i], cape[i + 1])
    legs = {sd: (f'leg_{sd}1', f'leg_{sd}2', f'foot_{sd}', (1, .12 * k, 0)) for sd, k in (('l', 1), ('r', -1))}
    arms = {sd: (f'arm_{sd}1', f'arm_{sd}2', f'hand_{sd}', (-.6, .5 * k, -.6)) for sd, k in (('l', 1), ('r', -1))}
    B = Body(b, legs, arms); B.palm = {sd: V(*b[f'hand_{sd}'][1]) + (V(*b[f'grip_{sd}'][2]) - V(*b[f'hand_{sd}'][1])) * .5 + V(2, -4 * k, 0) for sd, k in (('l', 1), ('r', -1))}; return B
H = lambda at, way, thumb, **k: dict(at=at, way=way, thumb=thumb, **k)
FIST = {'grip_r': (0, 0, 82), 'grip_l': (0, 0, -82)}

def people(b, stand, low, holds, **own):
    """stand: how the feet are placed. low: where the hands are at rest. holds: which hands are closed. own: what this one does besides."""
    out = {}; fist = {k: v for k, v in FIST.items() if k[-1] in holds}; fist.update({k: tuple(.35 * x for x in v) for k, v in FIST.items() if k[-1] not in holds}); extra = own.pop('extra', {})
    def spec(move=(0, 0, 0), rot=None, feet=None, hands=None, **k): return {**extra, **dict(move=move, rot={**fist, **(rot or {})}, feet=feet if feet is not None else stand, hands={**low, **(hands or {})}), **k}
    def idle(t):
        w = wave(t); h = {k: {**v, 'at': tuple(np.add(v['at'], (0, 0, .012 * wave(t, .1))))} for k, v in low.items()}
        return spec((.8 * wave(t, .3), 1.2 * wave(t, .2), -5 + .9 * w), {**own['turn'], 'chest': np.add(own['turn'].get('chest', (0, 0, 0)), (-1.4 * w, 0, 0)), 'head': np.add(own['turn'].get('head', (0, 0, 0)), (1.2 * wave(t, .15), 2 * wave(t, .35), 0)),
            'cape1': (2 * wave(t, .2), 0, 1.5 * wave(t)), 'cape2': (4 * wave(t, .4), 0, 2 * wave(t, .2))}, hands=h)
    def run(t):
        f = {'l': step(t, .3, 330, 34, 50), 'r': step(t - .5, .3, 330, 34, 50)}; g = wave(t, -.1)
        a = {k: {**v, 'at': tuple(np.add(v['at'], (.32 * g * (1 if k == 'r' else -1) * (.45 if k in holds else 1), 0, .1)))} for k, v in low.items()}
        return spec((0, 0, -7 + 5 * wave(2 * t, .2)), {'pelvis': (12, -7 * g, 3 * wave(t)), 'spine': (4, 6 * g, 0), 'chest': (4, 8 * g, -2 * wave(t)), 'neck': (-9, -5 * g, 0), 'head': (-6, -2 * g, 0), 'cape1': (30 + 6 * wave(2 * t), 0, 3 * g), 'cape2': (16 + 10 * wave(2 * t, .2), 0, 5 * g)}, f, a)
    out['idle'], out['run'] = idle, run
    out['leap'] = spec((10, 0, 30), {'pelvis': (14, 0, 0), 'chest': (10, 0, 0), 'neck': (-14, 0, 0), 'cape1': (45, 0, 0), 'cape2': (20, 0, 0)}, {'l': (34, 0, 52, -10), 'r': (-26, 0, 34, 55)}, {k: {**v, 'at': tuple(np.add(v['at'], (.1, .25 * (1 if k == 'l' else -1), .45)))} for k, v in low.items()})
    out['hurt'] = spec((-16, 0, -12), {'pelvis': (-8, 14, 0), 'spine': (-8, 10, 5), 'chest': (-12, 12, 5), 'neck': (16, 16, 8), 'head': (12, 14, 8), 'cape1': (-10, 0, 0), 'cape2': (22, 0, 0)}, {'l': (16, 6, 0, -14, 12), 'r': (-34, -4, 0, 10, -30)}, {k: {**v, 'at': tuple(np.add(v['at'], (.15, .3 * (1 if k == 'l' else -1), .3)))} for k, v in low.items()})
    out['down'] = dict(extra, move=(104, 0, own.pop('thick', 34)), limp=True, rot={**{k: tuple(.3 * x for x in v) for k, v in FIST.items()}, 'root': (-86, 0, 0), 'pelvis': (0, 0, 6), 'chest': (4, 10, 0), 'neck': (4, 16, 0), 'head': (4, 22, 0)},
        feet={'l': (4, 8, 12, 20, 14), 'r': (0, -8, 0, 30, -24)}, hands={'l': H((-.15, .75, -.5), (0, .8, -.6), (1, 0, 0)), 'r': H((-.1, -.6, .3), (0, -.7, .5), (1, 0, 0))})
    out['call'] = spec((0, 0, -4), {'spine': (-5, 0, 0), 'chest': (-10, 0, 0), 'neck': (-6, 0, 0), 'head': (-12, 0, 0)}, hands={'r': H((.25, -.35, .85), (.2, -.1, 1), (-.4, .3, .3))} | ({} if 'l' in holds else {'l': H((.1, .8, .3), (0, .8, .6), (0, 0, 1))}))
    for n, k in own.items():
        if n not in ('turn',): out[n] = spec(**k)
    return out

ARCHER = man(-12, dict(spine=[106, 126, 150, 178, 190, 214], arm=[(-14, 22, 166), (-13, 42, 143), (-1, 55, 119), (3, 62, 97)], leg=[(-12, 12, 100), (-10, 21, 58), (-12, 27, 14), (12, 29, 4)]), [(-30, 0, 168), (-33, 0, 128), (-34, 0, 88)])
WARDEN = man(-20, dict(spine=[110, 130, 154, 185, 197, 225], arm=[(-22, 31, 172), (-22, 50, 141), (-10, 62, 113), (-7, 70, 86)], leg=[(-20, 16, 104), (-15, 25, 62), (-17, 31, 16), (16, 33, 4)]), [(-46, 0, 182), (-52, 0, 138), (-56, 0, 84)])
WITCH = man(-12, dict(spine=[118, 138, 160, 192, 203, 228], arm=[(-15, 23, 181), (-8, 42, 150), (6, 57, 123), (12, 64, 100)], leg=[(-12, 12, 112), (-8, 19, 62), (-11, 26, 16), (16, 29, 4)]), [(-32, 0, 128), (-37, 0, 84), (-40, 0, 40)], 'pelvis')

# ---- the bow has a string that goes to the fingers and an arrow that is only there while it is drawn
P = ARCHER.palm['l']; back = V(0, -.30, .95); NOCK = P + back * 14
ARCHER.bones['string'] = ('hand_l', NOCK, NOCK + back * 8); ARCHER.bones['arrow'] = ('string', NOCK, NOCK - back * 60); ARCHER.aim['arrow'] = ('hand_l', tuple(P + V(3, 0, 0)))
hook = tuple(ARCHER.palm['r'] + V(0, 0, -5))
SIDE = {'l': (20, 2, 0, 0, 10), 'r': (-22, -4, 0, 0, -48)}
DRAWN = {'pelvis': (0, -28, 0), 'spine': (0, -18, 0), 'chest': (-3, -22, 0), 'neck': (0, 34, 0), 'head': (0, 30, 0)}
BOWARM = H((.985, .06, .02), (1, .05, 0), (0, 0, 1), pole=(0, .4, -1))
CAST['archer'] = (ARCHER, people(ARCHER, {'l': (10, 2, 0, 0, 8), 'r': (-14, -3, 0, 0, -28)}, {'l': H((.42, .30, -.76), (.55, .25, -.8), (.75, -.1, .65)), 'r': H((.12, -.30, -.88), (.25, -.1, -1), (1, .2, 0))}, 'l',
    turn={'pelvis': (0, -10, 0), 'chest': (2, -8, 0), 'neck': (0, 8, 0), 'head': (0, 10, 0)}, extra=dict(size={'arrow': .01}),
    wind=dict(move=(-4, 0, -6), rot={**DRAWN, 'grip_r': (0, 0, 70)}, feet=SIDE, hands={'l': BOWARM, 'r': H((.62, .30, .04), (1, .2, 0), (0, .25, 1), pole=(-.7, -1, .45))}, pin={'string': ('hand_r', hook), 'arrow': ('hand_r', hook)}, size={}),
    hit=dict(move=(-7, 0, -6), rot={**DRAWN, 'chest': (-6, -26, 0), 'grip_r': (0, 0, 20)}, feet=SIDE, hands={'l': BOWARM, 'r': H((-.05, -.35, .12), (.7, -.3, .3), (0, .25, 1), pole=(-1, -1, .3))})))
GUARD = {'l': H((.62, .02, -.42), (.30, -1, .05), (0, .15, 1), pole=(0, 1, -.5)), 'r': H((.34, -.34, -.62), (.95, -.1, -.35), (.45, -.15, 1))}
CAST['warden'] = (WARDEN, people(WARDEN, {'l': (16, 6, 0, 0, 10), 'r': (-16, -6, 0, 0, -30)}, GUARD, 'lr', thick=50, turn={'pelvis': (3, -8, 0), 'chest': (5, -6, 0), 'neck': (-4, 8, 0), 'head': (-2, 6, 0)},
    wind=dict(move=(-14, 0, -8), rot={'pelvis': (-6, -16, 0), 'spine': (-6, -12, 0), 'chest': (-10, -16, -4), 'neck': (8, 20, 0), 'head': (6, 18, 0)}, feet={'l': (24, 6, 0, -12, 10), 'r': (-26, -6, 0, 0, -36)}, hands={'l': H((.75, .10, -.20), (.3, -1, .2), (0, 0, 1), pole=(0, 1, -.5)), 'r': H((-.10, -.30, .74), (-.25, 0, 1), (-1, .1, -.05), pole=(0, -1, .2))}),
    hit=dict(move=(26, 0, -24), rot={'pelvis': (20, 10, 0), 'spine': (12, 12, 0), 'chest': (12, 16, 0), 'neck': (-22, -14, 0), 'head': (-14, -12, 0), 'cape1': (18, 0, 0)}, feet={'l': (52, 6, 0, 0, 8), 'r': (-30, -6, 0, 34, -20)}, hands={'l': H((.15, .55, -.55), (0, -.6, -.8), (.8, .3, .4), pole=(-1, 1, 0)), 'r': H((.88, .16, -.42), (.9, .15, -.5), (.85, 0, .30))})))
CAST['witch'] = (WITCH, people(WITCH, {'l': (12, 3, 0, 0, 10), 'r': (-12, -3, 0, 0, -24)}, {'r': H((.62, -.24, -.70), (1, -.1, 0), (.08, 0, 1)), 'l': H((.42, .28, -.62), (.9, .1, .1), (0, .5, 1))}, 'r', thick=40, turn={'pelvis': (2, 8, 0), 'chest': (8, 6, 0), 'neck': (4, -6, 0), 'head': (-8, -6, 0)},
    wind=dict(move=(-10, 0, -2), rot={'pelvis': (-4, 10, 0), 'spine': (-6, 6, 0), 'chest': (-12, 8, 0), 'neck': (4, -8, 0), 'head': (-6, -8, 0)}, hands={'r': H((.34, -.30, .52), (.5, 0, .8), (-.45, .1, 1)), 'l': H((.30, .70, .40), (.3, .6, .8), (-.6, 0, .5))}),
    hit=dict(move=(18, 0, -12), rot={'pelvis': (12, 14, 0), 'spine': (8, 10, 0), 'chest': (8, 12, 0), 'neck': (-14, -14, 0), 'head': (-8, -12, 0)}, feet={'l': (0, 3, 0, 20, 10), 'r': (30, -3, 0, 0, -6)}, hands={'r': H((.94, .05, .06), (1, .05, -.1), (.80, 0, .62)), 'l': H((-.25, .62, -.35), (-.4, .6, -.5), (.6, 0, .6))})))

def hold(col, palm, grip):
    """The place of a weapon: where its own x, y and z go, and that the point `grip` of it lies in the palm."""
    M = np.eye(4); M[:3, :3] = np.stack([V(*c) / np.linalg.norm(c) for c in col], 1); M[:3, 3] = V(*palm) - M[:3, :3] @ V(*grip); return M.tolist()
def cord(bpy, n):
    """string and arrow, made here"""
    import math
    T = [P + V(76, 0, 0) + back * 13, NOCK, P - V(75, 0, 0) + back * 13]; vs, fs, mats = [], [], []
    def rod(a, b, r0, r1, k=5):
        d = (b - a) / np.linalg.norm(b - a); x = np.cross(d, (0, 1, 0)); x /= np.linalg.norm(x); y = np.cross(d, x); i = len(vs)
        for c, r in ((a, r0), (b, r1)):
            for q in range(k): t = 2 * math.pi * q / k; vs.append(tuple(c + r * (x * math.cos(t) + y * math.sin(t))))
        fs.extend([(i + q, i + (q + 1) % k, i + k + (q + 1) % k, i + k + q) for q in range(k)])
    rod(T[0], T[1], .5, .5); rod(T[1], T[2], .5, .5); a = len(vs); tip = NOCK - back * 74; rod(NOCK, tip, .8, .8); rod(tip, tip - back * 9, 2.4, .1)
    f = len(vs)
    for s in ((1, 0, 0), (-1, 0, 0), (0, 1, 0)): i = len(vs); vs.extend([tuple(NOCK - back * 3), tuple(NOCK - back * 3 + 4 * V(*s)), tuple(NOCK - back * 14 + 4 * V(*s)), tuple(NOCK - back * 18)]); fs.append((i, i + 1, i + 2, i + 3))
    m = bpy.data.meshes.new(n); m.from_pydata(vs, [], fs); u = m.uv_layers.new(); o = bpy.data.objects.new(n, m); bpy.context.scene.collection.objects.link(o); t = bpy.data.materials.new('cord'); t.diffuse_color = (.6, .5, .35, 1); m.materials.append(t); o['a'] = a; return o
def corded(o):
    a, n = o['a'], len(o.data.vertices); return {'hand_l': list(range(0, 5)) + list(range(15, 20)), 'string': list(range(5, 15)), 'arrow': list(range(a, n))}
WEAPONS = {'archer': {'w-bow': ('hand_l', hold([back, np.cross((1, 0, 0), back), (1, 0, 0)], P, (-13, 0, 74))), 'cord': (corded, cord)},
    'warden': {'w-hammer': ('hand_r', hold([(0, 0, -1), (0, 1, 0), (1, 0, 0)], WARDEN.palm['r'], (0, 0, 26))), 'w-shield': ('hand_l', hold([(0, 0, 1), (0, -1, 0), (1, 0, 0)], WARDEN.palm['l'] + V(0, 13, 10), (0, 0, 48)))},
    'witch': {'w-staff': ('hand_r', hold([(0, 0, -1), (0, 1, 0), (1, 0, 0)], WITCH.palm['r'], (0, 0, 122)))}}
REFINE = {}
# What the generator made up and nobody wants.
TRIM = {'w-shield': lambda v: v.y < -21 or v.y < -6 and v.x < -16 and 24 < v.z < 43}
