"""Skeletons and moves. No Blender in here: places are cm, x forward, y left, z up, angles degrees (pitch: nose down, yaw: to the left, roll: left side up).
A pose is worked out from where the feet and hands are, so feet stay on the ground whatever the body does."""
import numpy as np
V = lambda *a: np.array(a, float)
def turn(axis, deg):
    a, t = np.asarray(axis, float), np.radians(deg); a = a / np.linalg.norm(a); c, s = np.cos(t), np.sin(t)
    K = np.array([[0, -a[2], a[1]], [a[2], 0, -a[0]], [-a[1], a[0], 0]]); return np.eye(3) * c + s * K + (1 - c) * np.outer(a, a)
def euler(p=0, y=0, r=0): return turn((0, 0, 1), y) @ turn((0, 1, 0), p) @ turn((1, 0, 0), r)
def swing(a, b):
    """The shortest turn that takes a to b."""
    a, b = a / np.linalg.norm(a), b / np.linalg.norm(b); x = np.cross(a, b); s = np.linalg.norm(x); c = a @ b
    if s < 1e-7: return np.eye(3) if c > 0 else turn((0, 0, 1) if abs(a[2]) < .9 else (0, 1, 0), 180)
    return turn(x, np.degrees(np.arctan2(s, c)))
def frame(z, x):
    """A turn whose third axis is z and whose first is as near to x as that allows."""
    z = z / np.linalg.norm(z); x = x - z * (x @ z); x = x / np.linalg.norm(x); return np.stack([x, np.cross(z, x), z], 1)
def quat(m):
    q = np.array([m[2, 1] - m[1, 2], m[0, 2] - m[2, 0], m[1, 0] - m[0, 1], 1 + np.trace(m)])
    if q[3] < 1e-3:  # half a turn: the axis is what stays
        w, v = np.linalg.eigh((m + m.T) / 2); a = v[:, 2]; return np.r_[a, 0]
    return q / np.linalg.norm(q)

class Body:
    """bones: name -> (parent, head, tail). legs: name -> (upper, lower, foot, pole). arms: name -> (upper, lower, hand, pole)"""
    def __init__(s, bones, legs, arms=None):
        s.bones, s.legs, s.arms = {k: (p, V(*h), V(*t)) for k, (p, h, t) in bones.items()}, legs, arms or {}
        s.aim = {}; s.limb = {b: (k, l, q is s.arms) for q in (legs, s.arms) for k, l in q.items() for b in l[:3]}
    def pose(s, move=(0, 0, 0), rot=None, feet=None, hands=None, size=None, limp=False, pin=None):
        """move: how far the root of the body is from its place. rot: bone -> (pitch, yaw, roll) on top of its parent's.
        feet: leg -> (dx, dy, dz, pitch) from where it stands, or from the body when that is limp. hands: arm -> dict(at=from the shoulder in arm lengths, way=fingers, thumb=), in the body's axes, or the chest's with chest=1
        pin: bone -> (another, place on it at rest): held there"""
        rot, feet, hands, size, pin = rot or {}, feet or {}, hands or {}, size or {}, pin or {}; R, P = {}, {}
        for b, (par, h, t) in s.bones.items():
            if b in P: continue
            if par is None: R[b], P[b] = euler(*rot.get(b, (0, 0, 0))), V(0, 0, 0) + h; continue
            base = P[par] + R[par] @ (h - s.bones[par][1])
            if s.bones[par][0] is None: base = base + V(*move)
            if b in pin:
                o, v = pin[b]; P[b] = s.world(R, P, o, v); t0 = t - h
                R[b] = R[par] if b not in s.aim else swing(R[par] @ t0, s.world(R, P, *s.aim[b]) - P[b]) @ R[par]; continue
            k, limb, arm = s.limb.get(b, (None, None, False))
            if k is None or (arm and k not in hands): P[b], R[b] = base, R[par] @ euler(*rot.get(b, (0, 0, 0))); continue
            up, lo, end, pole = limb; H, K, A, Z = s.bones[up][1], s.bones[lo][1], s.bones[end][1], s.bones[end][2]
            if not arm:
                f = feet.get(k, (0, 0, 0, 0)); foot = euler(f[3], f[4] if len(f) > 4 else 0)
                # The tip of the foot is what stands: the ankle follows from it.
                goal, last, pole = Z + V(*f[:3]) + foot @ (A - Z), foot, R[par] @ V(*pole)
                if limp: goal, last = R['root'] @ goal + V(*move), R['root'] @ foot
            else:
                g = hands[k]; C = R[par] if g.get('chest') else R['root']; goal = base + C @ V(*g['at']) * (np.linalg.norm(K - H) + np.linalg.norm(A - K))
                rest = frame(Z - A, V(1, 0, 0)); last = C @ frame(V(*g['way']), V(*g['thumb'])) @ rest.T; pole = C @ V(*g.get('pole', pole))
            a, c = np.linalg.norm(K - H), np.linalg.norm(A - K); d = goal - base; n = np.linalg.norm(d); d = d / n
            n = np.clip(n, abs(a - c) * 1.02, (a + c) * .998); goal = base + d * n
            q = pole - d * (pole @ d); q = q / np.linalg.norm(q); x = (a * a - c * c + n * n) / (2 * n); knee = base + d * x + q * np.sqrt(max(a * a - x * x, 0))
            # Turned so that the plane of the knee turns along.
            def seg(v0, v1, m0, m1): return frame(v1, m1) @ frame(v0, m0).T
            m0 = np.cross(A - H, V(*limb[3])); m1 = np.cross(d, q)
            P[up], R[up], P[lo], R[lo], P[end], R[end] = base, seg(K - H, knee - base, m0, m1), knee, seg(A - K, goal - knee, m0, m1), goal, last
        return R, P, size
    def world(s, R, P, b, v): return P[b] + R[b] @ (V(*v) - s.bones[b][1])

def spline(keys, t):
    """Through (time, value...) keys, round and round, without a corner (Catmull-Rom)."""
    k = [np.array(q, float) for q in keys]; n = len(k); t = t % 1
    i = max(j for j in range(n) if k[j][0] <= t) if t >= k[0][0] else -1
    g = lambda j: np.r_[k[j % n][0] + j // n, k[j % n][1:]]
    a, b, c, d = g(i - 1), g(i), g(i + 1), g(i + 2); u = (t - b[0]) / (c[0] - b[0])
    m1 = (c[1:] - a[1:]) / (c[0] - a[0]) * (c[0] - b[0]); m2 = (d[1:] - b[1:]) / (d[0] - b[0]) * (c[0] - b[0])
    return (2 * u**3 - 3 * u**2 + 1) * b[1:] + (u**3 - 2 * u**2 + u) * m1 + (-2 * u**3 + 3 * u**2) * c[1:] + (u**3 - u**2) * m2
def step(t, duty, far, high, tip=35):
    """One foot over one round: on the ground it goes back as fast as the body goes forward, then it swings to the front on a spline."""
    t %= 1; L = duty * far
    if t < duty:
        u = t / duty; return (L * (.5 - u), 0, 0, -8 * max(0, 1 - 5 * u) + tip * .5 * max(0, (u - .75) * 4))
    u = (t - duty) / (1 - duty); e = u * u * (3 - 2 * u)
    return (L * (-.5 + e), 0, high * np.sin(np.pi * min(1, u * 1.08))**1.0 if u < .926 else 0, tip * (1 - u) * np.sin(np.pi * min(1, u + .25)) - 8 * u)
wave = lambda t, at=0: np.sin(2 * np.pi * (t - at))

STILL = ['wind', 'hit', 'leap', 'hurt', 'down', 'call']
def timeline(moves):
    """Everything a body can do on one line: standing for 48 frames, running for 24, both round and round, then what it holds still, two frames each."""
    return [(f, moves['idle'](f / 48)) for f in range(49)] + [(50 + f, moves['run'](f / 24)) for f in range(25)] + [(80 + 2 * i + k, moves[n]) for i, n in enumerate(STILL) for k in (0, 1)]
