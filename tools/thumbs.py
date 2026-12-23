"""Small standing portraits for the Grove, one per blood: the first pose of each unit strip.

python3 tools/thumbs.py    (reads assets/units, writes assets/grove)
"""
from pathlib import Path
from PIL import Image
root = Path(__file__).parent.parent / 'assets'
(root / 'grove').mkdir(exist_ok=True)
own = {'fox': 'swift', 'shell': 'shell', 'moth': 'wings', 'boar': 'tusks', 'toad': 'venom', 'newt': 'ember'}
for body, gift in own.items():
    for g in ['1', *(g for g in own.values() if g != gift)]:
        cell = Image.open(root / f'units/{body}-{g}.png').convert('RGBA').crop((0, 0, 640, 512))
        cell.resize((320, 256), Image.LANCZOS).save(root / f'grove/{body}-{g}.png', optimize=True)
