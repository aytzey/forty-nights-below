"""Writes assets/solid/<name>.moves, what src/solid.rs reads: the bones, and where each is in every frame of its moves, in the engine's axes (y to the right).
u32 bones, u32 frames, f32 ground covered in one round of the legs; per bone: u8 length, name, i32 parent, 3 f32 place at rest; per frame and bone: 4 f32 turn from rest, 3 f32 place, f32 size."""
import os, struct, sys
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from cast import CAST, FAR
from body import timeline
def quat(m):
    q = np.array([m[2, 1] - m[1, 2], m[0, 2] - m[2, 0], m[1, 0] - m[0, 1], 1 + np.trace(m)])
    if q[3] < 1e-3:  # half a turn: the axis is what stays
        w, v = np.linalg.eigh((m + m.T) / 2); a = v[:, 2]; return np.r_[a, 0]
    return q / np.linalg.norm(q)
out = os.path.join(os.path.dirname(os.path.abspath(__file__)), '../../assets/solid'); os.makedirs(out, exist_ok=True)
for n, (body, moves) in CAST.items():
    names = list(body.bones); line = timeline(moves); b = struct.pack('<II', len(names), 75 + 6)
    for k in names: p, h, _ = body.bones[k]; b += struct.pack('<B', len(k)) + k.encode() + struct.pack('<i3f', names.index(p) if p else -1, h[0], -h[1], h[2])
    for f, spec in line:
        if f == 49 or f >= 80 and f % 2: continue
        R, P, size = body.pose(**spec)
        for k in names: q = quat(R[k]); b += struct.pack('<8f', -q[0], q[1], -q[2], q[3], P[k][0], -P[k][1], P[k][2], size.get(k, 1))
    assert len(line) - 6 == 49 + 25 + 6
    b = struct.pack('<IIf', len(names), 80, FAR[n]) + b[8:]; open(f'{out}/{n}.moves', 'wb').write(b); print(n, len(names), 'bones', len(b) >> 10, 'KB')
