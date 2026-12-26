#!/usr/bin/env python3
"""Cuts, layers and levels the sounds that version 15 needs besides the older ones, from public domain recordings.
sounds.py <raw folder> [name...]   The raw folder (kontrol/yapim-13/art/sound/raw) has fs/<freesound number>.ogg and kenney/. Needs ffmpeg, numpy, scipy.
Whoever changes a line here changes the table in docs/CREDITS.md."""
import subprocess, sys, wave
from pathlib import Path
import numpy as np
from scipy.signal import butter, fftconvolve, sosfilt

SR, OUT = 44100, Path(__file__).resolve().parent.parent / "assets/audio"
RAW = Path(sys.argv[1])

def load(name, a, b, speed):
    file = next(RAW.glob(f"kenney/*/Audio/{name[2:]}.ogg")) if str(name).startswith("k:") else RAW / f"fs/{name}.ogg"
    cut = ["-ss", str(a)] + (["-t", str(b - a)] if b else [])
    raw = subprocess.run(["ffmpeg", "-v", "error", *cut, "-i", str(file), "-f", "f32le", "-ac", "1", "-ar", str(int(SR / speed)), "-"], capture_output=True, check=True).stdout
    return np.frombuffer(raw, np.float32).astype(float)
def band(x, kind, f, order=2):
    return sosfilt(butter(order, f, kind, fs=SR, output="sos"), x)
def fade(x, rise, fall):
    w, i, o = np.ones(len(x)), min(int(rise * SR), len(x)), min(int(fall * SR), len(x))
    w[:i] = np.sin(np.linspace(0, np.pi / 2, i)) ** 2
    w[len(x) - o:] *= np.cos(np.linspace(0, np.pi / 2, o)) ** 2
    return x * w
def part(name, a=0, b=None, g=0, sp=1, at=0, rise=.002, fall=.06, hp=60, lp=None):
    """One recording from a to b seconds, g dB, sp times as fast, at seconds later."""
    x = band(load(name, a, b, sp), "high", hp)
    if lp: x = band(x, "low", lp)
    loud = np.abs(x)
    x = x[max(0, np.flatnonzero(loud > loud.max() * .03)[0] - 130):]
    return at, fade(x / np.abs(x).max(), rise, fall) * 10 ** (g / 20)
def room(x, wet, t):
    r, n = np.random.default_rng(7), int(t * 1.3 * SR)
    ir = r.standard_normal(n) * 10 ** (-3 * np.arange(n) / SR / t)
    ir[:int(.012 * SR)] = 0
    ir = band(band(ir, "low", 3200), "high", 180)
    return np.concatenate([x, np.zeros(n - 1)]) + wet * fftconvolve(x, ir / np.sqrt((ir ** 2).sum()))
def level(x):
    """The loudest 50 ms in dB, weighted roughly like an ear."""
    y = band(x, "high", 120, 1)
    y = y + .6 * band(y, "high", 1800, 1)
    return 10 * np.log10(np.convolve(y ** 2, np.ones(2205) / 2205, "same").max())
def mix(layers, db, cut, wet=0, t=.6, tail=.12):
    y = np.zeros(max(int(a * SR) + len(x) for a, x in layers))
    for a, x in layers: y[int(a * SR):int(a * SR) + len(x)] += x
    if wet: y = room(y, wet, t)
    y = fade(y[:int(cut * SR)], .001, tail)
    y *= 10 ** ((db - level(y)) / 20)
    # A soft ceiling at -1 dB.
    k, over = .7, np.abs(y) > .7
    return np.where(over, np.sign(y) * (k + (.89 - k) * np.tanh((np.abs(y) - k) / (.89 - k))), y)
def save(name, y):
    d = np.clip(y * 32767, -32768, 32767).astype("<i2")
    d[0] = d[-1] = 0
    with wave.open(str(OUT / f"{name}.wav"), "wb") as w:
        w.setparams((1, 2, SR, 0, "NONE", ""))
        w.writeframes(d.tobytes())

P = part
SOUNDS = {
    # Iron and glass: twice as hard as usual.
    "crit": lambda: [mix([P("k:impactMetal_heavy_00" + a, g=-4, hp=200), P("k:impactGlass_medium_00" + a, g=1, sp=1.15), P("k:impactGlass_heavy_00" + a, g=-3, at=.03), P("k:impactPunch_heavy_001", g=-6, sp=.8)], -11, .6, wet=.1) for a in "02"],
    # A string snaps, then nothing.
    "snap": lambda: [mix([P("k:pluck_001", sp=.5, g=-4), P(536068, sp=.7), P(452570, 0, .3, at=.03, g=-2)], -10, .45, tail=.08)],
    "laugh-high": lambda: [mix([P(344001, .04, 1, sp=.92)], -13, 1.4, wet=.15, t=1.2, tail=.4)],
    "laugh-low": lambda: [mix([P(344001, .04, 1, sp=.6)], -13, 1.9, wet=.15, t=1.2, tail=.4)],
    # Wet and deep.
    "burst": lambda: [mix([P(90143, 0, .7, g=-14, lp=2500), P(589835, 0, .3, sp=.6), P(442772, 0, .5, g=-2, sp=.55, at=.05), P(573282, 0, 1.2, g=-1, sp=.6)], -9.5, 1.3, wet=.1, tail=.5)],
    "glass": lambda: [mix([P(447699, 0, 1.2, g=-1), P("k:impactGlass_heavy_00" + a, g=-3), P("k:impactGlass_light_00" + a, g=-8, at=.16), P("k:impactGlass_light_002", g=-12, at=.29)], -12, 1.1, wet=.12, tail=.4) for a in "13"],
    "howl": lambda: [mix([P(743078, .3, 3.4, sp=.95, rise=.12, fall=1.1, lp=5000)], -12, 3.4, wet=.35, t=1.8, tail=1)],
    "oof-high": lambda: [mix([P(874443, 0, .4, sp=s, fall=.15)], -14, .42) for s in (1.04, .95)] + [mix([P(874428, .06, .3, sp=.97, fall=.12)], -14, .3)],
    "oof-low": lambda: [mix([P(874443, 0, .4, sp=s, fall=.2, lp=4500)], -13, .6) for s in (.62, .56)] + [mix([P(874428, .06, .3, sp=.58, fall=.15, lp=4000)], -13, .45)],
    # Old steps under a boot, and a spade in black earth.
    "stair": lambda: [mix([P(233065, s - .03, s + .4, hp=80, lp=4000, at=.44 * i, g=-4 * i) for i, s in enumerate((2.24, 3.43, 4.6, 5.17))], -14, 2.1, wet=.2, t=1, tail=.4)],
    "dig": lambda: [mix([P(260130, a, a + .9, lp=4500), P(353907, b, b + .62, g=-2, lp=2200)], -13, .8, tail=.25) for a, b in ((11.05, 4.98), (8.3, 6.95))],
}
for name in sys.argv[2:] or SOUNDS:
    takes = SOUNDS[name]()
    for i, y in enumerate(takes):
        save(name if i == 0 else f"{name}-{i + 1}", y)
        print(f"{name} {i + 1}: {len(y) / SR:.2f} s, {level(y):.1f} dB, peak {np.abs(y).max():.2f}")
