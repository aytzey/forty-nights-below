"""The shape under the paint: reads assets/<name>.png, writes assets/relief/<name>.png with half its size.
Red and green are the slope (0.5 is flat), blue is the height, near is bright. Needs a graphics card and the first MoGe (MIT; the later ones may not be used in a game that is sold):
  pip install torch git+https://github.com/microsoft/MoGe.git
  python tools/relief.py units/fox-1 kit/hollow-plate ...      no names: everything that stands in the world"""
import glob, os, re, sys
import numpy as np, torch
from PIL import Image, ImageFilter
from moge.model.v1 import MoGeModel

ROOT = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "assets")
LAND = re.compile(r"kit/\w+-(plate|front)|fields/")


def poses(name, w, h):
    """The same cuts as `cut` in src/paint.rs, but only sheets have more than one square."""
    if name.startswith(("units/lal", "units/boran", "units/saye")):
        return round(w / h / (560 / 512))
    if name.startswith("units/"):
        return round(w / h / (1 if name == "units/hart" else 1.25))
    return 7 if w == 2646 else 1


def look(model, rgb):
    """Slope and nearness. The slope comes from the points in space, over a few pixels, so that noise is no bump."""
    with torch.inference_mode():
        out = model.infer(torch.tensor(rgb / 255, dtype=torch.float32, device="cuda").permute(2, 0, 1), resolution_level=9, apply_mask=False)
    at = out["points"].permute(2, 0, 1)[None]
    at = torch.nn.functional.avg_pool2d(torch.nn.functional.pad(at, (2, 2, 2, 2), mode="replicate"), 5, 1)[0]
    dx, dy = torch.gradient(at, dim=2)[0], torch.gradient(at, dim=1)[0]
    n = torch.nn.functional.normalize(torch.cross(dy, dx, dim=0), dim=0)
    n = n * -torch.sign(n[2:3])
    return n.permute(1, 2, 0).cpu().numpy(), at[0, 2].cpu().numpy() if at.dim() == 4 else at[2].cpu().numpy()


def relief(model, name):
    im = Image.open(f"{ROOT}/{name}.png").convert("RGBA")
    a = np.asarray(im).astype(np.float32)
    n = poses(name, *im.size)
    out = np.full((a.shape[0], a.shape[1], 3), 0.5, np.float32)
    for i in range(n):
        x0, x1 = round(i * a.shape[1] / n), round((i + 1) * a.shape[1] / n)
        c = a[:, x0:x1]
        on = c[..., 3] > 100
        if not on.any():
            continue
        k = c[..., 3:] / 255
        normal, depth = look(model, c[..., :3] * k + 150 * (1 - k))
        inv = np.where(np.isfinite(depth) & (depth > 0), 1 / np.maximum(depth, 1e-6), 0)
        lo, hi = np.percentile(inv[on], [2, 98])
        slope = normal[..., :2]
        if LAND.match(name):
            slope = slope - np.median(slope[on], 0)
        cell = np.concatenate([slope * 0.5 + 0.5, np.clip((inv - lo) / max(hi - lo, 1e-6), 0, 1)[..., None]], -1)
        out[:, x0:x1] = np.where(on[..., None], cell, 0.5)
    to = f"{ROOT}/relief/{name}.png"
    os.makedirs(os.path.dirname(to), exist_ok=True)
    shape = Image.fromarray((np.clip(out, 0, 1) * 255 + 0.5).astype(np.uint8)).resize((im.width // 2, im.height // 2), Image.BOX)
    if name.startswith(("art/", "fields/")):
        # What is near takes the soft edge of its paint along when it slides.
        r, g, b = shape.split()
        shape = Image.merge("RGB", (r, g, b.filter(ImageFilter.MaxFilter(5)).filter(ImageFilter.GaussianBlur(0.8))))
    shape.save(to)


if __name__ == "__main__":
    names = sys.argv[1:] or [os.path.relpath(f, ROOT)[:-4] for d in ("units", "kit", "folk", "village", "props") for f in sorted(glob.glob(f"{ROOT}/{d}/*.png"))]
    model = MoGeModel.from_pretrained("Ruicheng/moge-vitl").cuda().eval()
    for name in names:
        relief(model, name)
