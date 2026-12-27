"""What grows on a body, or was taken from one and is worn. Without a name this writes assets/solid/worn.txt, what src/solid.rs reads.
worn.py <name>...: how the generated models lie (ham/ to hiza/ in the folder above this one's parent): the way they are worn, their root over the origin, as large as on the archer or the boar.
Axes as in body.py: x forward, y left, z up. A part lies as it would on a beast's back: along the spine, its outer side up."""
import json, os, sys
import numpy as np
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE)
from body import V, euler, frame, quat
from cast import CAST, ARCHER, WARDEN, WITCH

# How the picture showed it: from its right side, from the front, or from outside with its front end up. Rows: forward, left, up, in Blender's axes (the eye looks along +y).
VIEW = dict(side=[(1, 0, 0), (0, 1, 0), (0, 0, 1)], front=[(0, -1, 0), (1, 0, 0), (0, 0, 1)], top=[(0, 0, 1), (-1, 0, 0), (0, -1, 0)], back=[(0, 1, 0), (-1, 0, 0), (0, 0, 1)])
# name: view, how much its nose has to go down, its root in the box around it (-1 to 1: forward, left, up), its longest side in cm
PART = {
 'fox-head': ('side', 0, (.02, 0, -.24), 68), 'shell-head': ('side', 0, (0, 0, -.8), 54), 'moth-head': ('front', 0, (0, 0, -.72), 64), 'boar-head': ('side', 0, (-.05, 0, .1), 48), 'toad-head': ('side', 0, (.08, 0, -.3), 66), 'newt-head': ('side', 0, (.2, 0, -.34), 66),
 **{f'{b}-eyes': ('front', 0, (-.2, 0, 0), 38) for b in ('fox', 'shell', 'moth', 'boar', 'toad', 'newt')},
 'fox-back': ('front', 0, (0, 0, .8), 78), 'shell-back': ('top', 0, (0, 0, -.6), 72), 'moth-back': ('back', 0, (0, -.95, -.25), 104), 'boar-back': ('side', 0, (0, 0, -.5), 84), 'toad-back': ('front', 0, (0, 0, -.75), 62), 'newt-back': ('side', 0, (0, 0, -.72), 88),
 'fox-arm': ('side', 34, (0, 0, .9), 70), 'shell-arm': ('side', 25, (0, 0, .9), 70), 'moth-arm': ('side', 33, (0, 0, .9), 74), 'boar-arm': ('side', 32, (0, 0, .9), 66), 'toad-arm': ('side', 25, (0, 0, .9), 68), 'newt-arm': ('side', 32, (0, 0, .9), 72),
 'fox-leg': ('side', 0, (-.2, 0, -1), 58), 'shell-leg': ('side', 0, (-.3, 0, -1), 54), 'moth-leg': ('side', 0, (-.2, 0, -1), 60), 'boar-leg': ('side', 0, (-.2, 0, -1), 54), 'toad-leg': ('side', 0, (-.5, 0, -1), 54), 'newt-leg': ('side', 0, (-.2, 0, -1), 58),
 'fox-tail': ('side', 0, (.95, 0, -.1), 88), 'shell-tail': ('side', 0, (.95, 0, 0), 80), 'moth-tail': ('side', -20, (.9, 0, .1), 76), 'boar-tail': ('side', 0, (.95, 0, .3), 66), 'toad-tail': ('side', 15, (.9, 0, .4), 66), 'newt-tail': ('side', 0, (.95, 0, -.6), 96),
 'wild-boils': ('top', 0, (0, 0, -.35), 40), 'wild-hearts': ('top', 0, (0, 0, -.2), 50), 'wild-jaw': ('side', 0, (0, 0, 0), 50), 'wild-crown': ('front', 0, (0, 0, -.45), 50), 'wild-arrow': ('side', 0, (-.8, 0, -.8), 56), 'wild-cloth': ('front', 0, (0, 0, .2), 50)}

def align(n):
    import trimesh
    H = os.path.abspath(f'{HERE}/../..'); view, down, root, size = PART[n]; m = trimesh.load(f'{H}/ham/{n}.glb', force='mesh', process=False); X = np.asarray(m.vertices); X = np.c_[X[:, 0], -X[:, 2], X[:, 1]]
    R = euler(down) @ V(*VIEW[view]); W = X @ R.T; lo, hi = np.percentile(W, .3, 0), np.percentile(W, 99.7, 0); k = size / (hi - lo).max()
    M = np.eye(4); M[:3, :3] = k * R; M[:3, 3] = -k * ((lo + hi) / 2 + (hi - lo) / 2 * V(*root)); json.dump(M.tolist(), open(f'{H}/hiza/{n}.json', 'w')); print(n, ((hi - lo) * k).round(), len(m.faces))

LINES = []
def hang(who, what, model, bone, at, turn=(0, 0, 0), size=1., flip=False, swing=(0, 0, 0), pace=0.):
    """at: its root on the body at rest. swing: how far it goes round which axis of the body. flip: the same on the other side, mirrored."""
    b = CAST[who][0].bones; assert bone in b, (who, bone); R = turn if isinstance(turn, np.ndarray) else euler(*turn); at, m = V(*at), np.diag([1., -1., 1.])
    if flip:
        # A mirrored thing is one turned inside out by a size below nothing, and then half round.
        R = m @ R @ m @ np.diag([-1., 1., -1.]); at = m @ at; size = -size; swing = (-swing[0], swing[1], -swing[2]); bone = bone.replace('_l', '_r')
    q = quat(R); d = at - b[bone][1]; LINES.append(' '.join([who, what, model, bone] + [f'{x:.4g}' for x in (-q[0], q[1], -q[2], q[3], d[0], -d[1], d[2], size, -swing[0], swing[1], -swing[2], pace)]))
def both(*a, **k): hang(*a, **k); hang(*a, **k, flip=True)

WAG = dict(swing=(0, 0, .16), pace=1.9); BEAT = dict(swing=(.13, 0, 0), pace=5.2); ALL = ('fox', 'shell', 'moth', 'boar', 'toad', 'newt')
# ---- people: where the middle of the head is, the eyes, the back over the cape, the root of a tail, and how much larger than the archer
for who, man, head, eyes, back, tail, k in (('archer', ARCHER, (-12, 0, 199), (2, 0, 199), (-36, 0, 158), (-38, 0, 104), 1.), ('warden', WARDEN, (-22, 0, 208), (-6, 0, 206), (-52, 0, 160), (-56, 0, 108), 1.12), ('witch', WITCH, (-13, 0, 213), (2, 0, 213), (-40, 0, 166), (-42, 0, 110), 1.)):
    b = man.bones; neck = b['neck'][1]
    for o in ALL:
        hang(who, f'{o}-head', f'{o}-head', 'head', head, size=k); hang(who, f'{o}-eyes', f'{o}-eyes', 'head', eyes, size=k)
        if o == 'fox': hang(who, 'fox-back', 'fox-back', 'chest', neck + V(-4, 0, 4), (4, 0, 0), k)
        elif o == 'moth': both(who, 'moth-back', 'moth-back', 'chest', V(*back) + V(0, 3, 8), (0, 24, 14), k, **BEAT)
        else: hang(who, f'{o}-back', f'{o}-back', 'chest', back, (-84, 0, 0), k)
        # On the arm that is nearer to the eye when they face what comes from the right.
        el, wr, tip = b['arm_r2'][1], b['hand_r'][1], b['grip_r'][2]; d = tip - el; hang(who, f'{o}-arm', f'{o}-arm', 'arm_r2', el - d * .06, frame(-d, V(1, 0, 0)), np.linalg.norm(d) / 52)
        an = b['foot_l'][1]; f = .35 if (who, o) == ('witch', 'toad') else 1.  # its open top would stand beside the robe
        both(who, f'{o}-leg', f'{o}-leg', 'leg_l2', (an[0], an[1] * f, 0), (0, 9, 0), k)
        hang(who, f'{o}-tail', f'{o}-tail', 'pelvis', tail, (-28, 0, 0), k, **WAG)

# ---- beasts. A gift looks like the part of the beast it comes from.
GIFT = dict(swift='fox-tail', shell='shell-back', wings='moth-back', tusks='boar-head', venom='toad-back', ember='newt-back')
BEAST = {
 'fox': dict(shell=('spine', (-2, 0, 112), (4, 0, 0), 1.35), wings=('chest', (32, 12, 116), (0, 18, 32), 1.2), tusks=('head', (96, 0, 84), (18, 0, 0), .95), venom=('pelvis', (-30, 0, 112), (0, 0, 0), 1.05), ember=('spine', (2, 0, 114), (0, 0, 0), 1.5),
    two=('chest', (50, 20, 132), (-26, 34, 0), 1.0), jaw=('head', (98, 0, 76), (26, 0, 0), .8), crown=('head', (80, 0, 122), (6, 0, 0), .95), boils=[('chest', (34, 24, 104), (0, 0, -55), .95), ('pelvis', (-42, -14, 108), (0, 0, 24), .85), ('neck', (62, 8, 116), (0, 0, -20), .55)], hearts=('spine', (0, 26, 90), (0, 0, -72), .9), arrow=('spine', (-12, -8, 110), (0, 160, 0), .9), cloth=('neck', (62, 0, 98), (70, 0, 0), 1.15)),
 'shell': dict(swift=('pelvis', (-112, 0, 58), (24, 0, 0), 1.35), wings=('spine', (20, 26, 128), (0, 18, 32), 1.45), tusks=('head', (96, 0, 78), (8, 0, 0), 1.15), venom=('spine', (-28, 0, 138), (0, 0, 0), 1.5), ember=('spine', (-2, 0, 138), (0, 0, 0), 1.75),
    two=('chest', (44, 30, 116), (-26, 34, 0), 1.0), jaw=('head', (100, 0, 68), (10, 0, 0), .9), crown=('head', (96, 0, 98), (0, 0, 0), .95), boils=[('spine', (30, 46, 112), (0, 0, -45), 1.3), ('spine', (-58, -34, 112), (0, 0, 35), 1.15), ('neck', (80, 12, 92), (0, 0, -30), .6)], hearts=('spine', (2, 72, 92), (0, 0, -58), 1.25), arrow=('spine', (-14, -12, 132), (0, 160, 0), 1.2), cloth=('neck', (68, 0, 78), (78, 0, 0), 1.2)),
 'moth': dict(swift=('tail1', (-30, 0, 78), (10, 0, 0), 1.4), shell=('pelvis', (26, 0, 112), (4, 0, 0), 1.1), tusks=('head', (110, 0, 88), (4, 0, 0), .9), venom=('pelvis', (-8, 0, 108), (0, 0, 0), 1.6), ember=('chest', (44, 0, 118), (0, 0, 0), 1.35),
    two=('chest', (66, 22, 132), (-26, 34, 0), 1.0), jaw=('head', (112, 0, 82), (4, 0, 0), .72), crown=('head', (104, 0, 118), (0, 0, 0), .95), boils=[('chest', (62, 20, 110), (0, 0, -40), .85), ('pelvis', (14, -12, 104), (0, 0, 20), .75), ('head', (104, 8, 114), (0, 0, -25), .5)], hearts=('chest', (52, 24, 88), (0, 0, -76), .75), arrow=('pelvis', (18, -6, 106), (0, 160, 0), .9), cloth=('tail1', (2, 0, 84), (84, 0, 0), .95)),
 'boar': dict(swift=('pelvis', (-104, 0, 118), (12, 0, 0), 1.6), shell=('spine', (-22, 0, 142), (6, 0, 0), 2.0), wings=('chest', (34, 28, 152), (0, 18, 32), 1.7), venom=('pelvis', (-46, 0, 144), (6, 0, 0), 1.7), ember=('spine', (0, 0, 152), (6, 0, 0), 2.3),
    two=('chest', (70, 34, 168), (-26, 32, 0), 1.0), jaw=('head', (138, 0, 66), (16, 0, 0), 1.25), crown=('head', (114, 0, 138), (14, 0, 0), 1.5), boils=[('chest', (42, 46, 132), (0, 0, -55), 1.5), ('pelvis', (-56, -34, 132), (0, 0, 35), 1.3), ('neck', (92, 22, 140), (0, 0, -25), .8)], hearts=('spine', (-4, 54, 108), (0, 0, -76), 1.4), arrow=('spine', (-30, -14, 146), (0, 160, 0), 1.4), cloth=('fore_l2', (62, 43, 48), (0, 0, 0), .95)),
 'toad': dict(swift=('pelvis', (-84, 0, 42), (28, 0, 0), 1.3), shell=('spine', (-20, 0, 88), (-10, 0, 0), 1.75), wings=('chest', (14, 26, 94), (0, 18, 32), 1.3), tusks=('head', (62, 0, 62), (4, 0, 0), 1.45), ember=('spine', (-14, 0, 98), (-8, 0, 0), 1.6),
    two=('chest', (20, 30, 104), (-26, 36, 0), 1.0), jaw=('head', (60, 0, 52), (6, 0, 0), 1.35), crown=('head', (54, 0, 98), (4, 0, 0), 1.35), boils=[('spine', (0, 40, 84), (0, 0, -50), 1.05), ('pelvis', (-46, -26, 84), (0, 0, 28), .95), ('head', (50, 20, 94), (0, 0, -20), .55)], hearts=('spine', (-2, 52, 66), (0, 0, -66), 1.05), arrow=('pelvis', (-26, -10, 96), (0, 160, 0), 1.0), cloth=('fore_l2', (33, 47, 26), (0, 0, 0), .8)),
 'newt': dict(swift=('pelvis', (-58, 0, 52), (22, 0, 0), 1.2), shell=('spine', (-6, 0, 62), (0, 0, 0), 1.25), wings=('chest', (28, 14, 66), (0, 18, 32), 1.15), tusks=('head', (72, 8, 40), (4, 8, 0), .95), venom=('pelvis', (-24, 0, 62), (0, 0, 0), .95),
    two=('chest', (38, 18, 74), (-28, 34, 0), 1.0), jaw=('head', (76, 8, 34), (4, 8, 0), .8), crown=('head', (66, 7, 58), (4, 8, 0), .9), boils=[('spine', (18, 24, 58), (0, 0, -45), .8), ('pelvis', (-34, -14, 60), (0, 0, 24), .75), ('neck', (56, 12, 54), (0, 0, -20), .5)], hearts=('spine', (0, 30, 48), (0, 0, -64), .8), arrow=('spine', (-10, -8, 60), (0, 160, 0), .8), cloth=('neck', (52, 4, 44), (78, 6, 0), .95))}
for who, has in BEAST.items():
    for what, s in has.items():
        model = GIFT.get(what) or (f'{who}-two' if what == 'two' else f'wild-{what}'); more = BEAT if what == 'wings' else WAG if what == 'swift' else dict(swing=(0, .1, .16), pace=1.1) if what == 'two' else {}
        for bone, at, turn, size in s if isinstance(s, list) else [s]: (both if what in ('wings', 'hearts') else hang)(who, what, model, bone, at, turn, size, **more)

if __name__ == '__main__':
    if len(sys.argv) > 1: [align(n) for n in sys.argv[1:]]
    else: open(f'{HERE}/../../assets/solid/worn.txt', 'w').write('# who, what of it, model, bone: turn, place from the bone, size, how far it swings round which axis, how fast. Written by tools/solid/worn.py.\n' + '\n'.join(LINES) + '\n'); print(len(LINES), 'things')
