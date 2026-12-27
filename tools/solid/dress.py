"""dress.py: what the cloth of the second and the third look of each class looks like. The same sum as NightsDress in engine/Shaders/Solid.ush: change both."""
import sys, numpy as np
from PIL import Image
# The hue of the cloth of each class, how far it reaches to both sides, from which strength of colour on, and hue and brightness in the second and the third look.
CLOTH = dict(archer=(.985, .035, .55, (.33, .7), (.585, 1.)), warden=(.125, .035, .5, (.99, .8), (.56, .72)), witch=(.83, .1, .2, (.47, 1.), (.985, 1.35, 1.5)))
def smooth(a, b, x): t = np.clip((x - a) / (b - a), 0, 1); return t * t * (3 - 2 * t)
def dress(rgb, who, look):
    at, wide, full, *to = CLOTH[who]; to, light, *more = to[look - 1]; c = rgb.astype(float) / 255; hi, lo = c.max(-1), c.min(-1); d = np.maximum(hi - lo, 1e-5); r, g, b = c[..., 0], c[..., 1], c[..., 2]
    h = np.where(hi == r, (g - b) / d % 6, np.where(hi == g, (b - r) / d + 2, (r - g) / d + 4)) / 6; s = (hi - lo) / np.maximum(hi, 1e-5)
    off = (h - at + .5) % 1 - .5; w = smooth(wide * 1.4, wide * .8, abs(off)) * smooth(full, full + .15, s) * smooth(.04, .12, hi)
    n = (to + off * .5) % 1; s = np.minimum(s * (more or [1])[0], .9); new = np.minimum(hi * light, 1)[..., None] * (1 + s[..., None] * .85 * (np.clip(abs((n[..., None] + np.array([1, 2 / 3, 1 / 3])) % 1 * 6 - 3) - 1, 0, 1) - 1))
    return ((c + (new - c) * w[..., None]) * 255).round().astype(np.uint8)
if __name__ == '__main__':
    # dress.py <painting> <class> <out.png>: the painting of a body in all three looks
    a = np.asarray(Image.open(sys.argv[1]).convert('RGB')); Image.fromarray(np.hstack([a] + [dress(a, sys.argv[2], l) for l in (1, 2)])).save(sys.argv[3])
