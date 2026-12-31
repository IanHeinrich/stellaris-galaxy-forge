"""Frames the README and Workshop images as plates in the app's colours.

Run from the repo root: py scripts/plates.py [name ...]
With no names it builds every plate. It needs Pillow, ffmpeg on PATH and either
Segoe UI, which comes with Windows, or Noto Sans. workshop/README.md says how to add one.
"""
import subprocess
import sys
import tempfile
from pathlib import Path

try:
    from PIL import Image, ImageDraw, ImageFont
except ImportError:
    sys.exit('plates.py needs Pillow: py -m pip install Pillow')

ROOT = Path(__file__).resolve().parent.parent
SRC = ROOT / 'docs' / 'media' / 'source'
GUIDE = ROOT / 'guide' / 'images'
CAROUSEL = ROOT / 'workshop' / 'carousel' / 'source'
MEDIA = ROOT / 'docs' / 'media'
SHARED = ROOT / 'workshop' / 'images'  # the Workshop description shows these too

# app/src theme: --bg, --bg-panel, --border, --fg, --fg-muted, --accent
BG, PANEL, BORDER = (0x0b, 0x0f, 0x18), (0x11, 0x18, 0x27), (0x24, 0x30, 0x44)
FG, MUTED, ACCENT = (0xd6, 0xdd, 0xe8), (0x7f, 0x8c, 0xa3), (255, 209, 102)
TAGS = {'save': [('SAVE', (150, 200, 255))],
        'scenario': [('SCENARIO', (245, 195, 95))],
        'both': [('SAVE', (150, 200, 255)), ('SCENARIO', (245, 195, 95))],
        None: []}
FONTS = (r'C:\Windows\Fonts\seguisb.ttf', '/usr/share/fonts/truetype/noto/NotoSans-Bold.ttf')
SEMI = next((f for f in FONTS if Path(f).exists()), FONTS[0])

WIDTH, PAD, HEAD = 800, 16, 48
INNER = WIDTH - 2 * PAD
CELL = (INNER - PAD) // 2


def header(d, x, y, label, tag=None, size=20, height=HEAD):
    """A gold marker, the label, then the tags, in a band `height` tall."""
    f = ImageFont.truetype(SEMI, size)
    d.rectangle([x, y + height * 0.28, x + 3, y + height * 0.72], fill=ACCENT)
    asc = f.getbbox('Ag')
    ty = y + (height - asc[3]) / 2 - 1
    d.text((x + 13, ty), label, font=f, fill=FG)
    cx = x + 13 + f.getlength(label) + 12
    tf = ImageFont.truetype(SEMI, round(size * 0.55))
    th = round(size * 1.05)
    for text, col in TAGS[tag]:
        tw = sum(tf.getlength(c) + 1.5 for c in text)
        y0 = y + (height - th) / 2
        d.rounded_rectangle([cx, y0, cx + tw + 16, y0 + th], radius=th / 2, outline=col, width=1)
        xx = cx + 8
        for c in text:
            d.text((xx, y0 + th * 0.12), c, font=tf, fill=col)
            xx += tf.getlength(c) + 1.5
        cx += tw + 22


def outline(d, w, h):
    d.rectangle([0, 0, w - 1, h - 1], outline=BORDER, width=2)


def fitted(img, w, h=None):
    """Shrinks img to fit, never enlarges it."""
    s = min(1, w / img.width, (h / img.height) if h else 1)
    if s < 1:
        img = img.resize((round(img.width * s), round(img.height * s)), Image.LANCZOS)
    return img


def single(out, src, label, tag=None):
    img = fitted(Image.open(src).convert('RGB'), INNER)
    c = Image.new('RGB', (WIDTH, HEAD + img.height + PAD), BG)
    d = ImageDraw.Draw(c)
    header(d, PAD, 0, label, tag)
    d.rectangle([PAD, HEAD, PAD + INNER - 1, HEAD + img.height - 1], fill=PANEL)
    c.paste(img, (PAD + (INNER - img.width) // 2, HEAD))
    outline(d, *c.size)
    c.save(out, optimize=True)


def pair(out, left, right):
    """Two (src, label, tag) images in equal cells, each at the top of its cell."""
    imgs = [fitted(Image.open(p[0]).convert('RGB'), CELL) for p in (left, right)]
    ch = max(i.height for i in imgs)
    c = Image.new('RGB', (WIDTH, HEAD + ch + PAD), BG)
    d = ImageDraw.Draw(c)
    for k, (img, (_, label, tag)) in enumerate(zip(imgs, (left, right))):
        x = PAD + k * (CELL + PAD)
        header(d, x, 0, label, tag)
        d.rectangle([x, HEAD, x + CELL - 1, HEAD + ch - 1], fill=PANEL)
        c.paste(img, (x + (CELL - img.width) // 2, HEAD))
    outline(d, *c.size)
    c.save(out, optimize=True)


def encode(src, base, x, y, w, out):
    """Lays the GIF, scaled to w wide, onto the base picture at (x, y)."""
    with tempfile.TemporaryDirectory() as tmp:
        base_path = Path(tmp) / 'base.png'
        base.save(base_path)
        graph = (f'[0:v]scale={w}:-2:flags=lanczos[g];[1:v][g]overlay={x}:{y}:shortest=1,'
                 'split[a][b];[a]palettegen=max_colors=160:stats_mode=diff[p];'
                 '[b][p]paletteuse=dither=none:diff_mode=rectangle')
        subprocess.run(['ffmpeg', '-v', 'error', '-y', '-i', str(src), '-loop', '1',
                        '-i', str(base_path), '-filter_complex', graph, str(out)], check=True)


def gif(out, src, label, tag=None):
    first = Image.open(src)
    w = min(INNER, first.width)
    w -= w % 2
    h = round(first.height * w / first.width / 2) * 2
    c = Image.new('RGB', (WIDTH, HEAD + h + PAD), BG)
    d = ImageDraw.Draw(c)
    header(d, PAD, 0, label, tag)
    d.rectangle([PAD, HEAD, PAD + INNER - 1, HEAD + h - 1], fill=PANEL)
    outline(d, *c.size)
    encode(src, c, PAD + (INNER - w) // 2, HEAD, w, out)


def grid(out, src, labels):
    """A 2x2 GIF grid whose cells carry their own labels: the frame goes over it."""
    band = 36
    cell = INNER // 2
    c = Image.new('RGB', (WIDTH, INNER + 2 * PAD), BG)
    encode_base = c.copy()
    over = Image.new('RGBA', c.size, (0, 0, 0, 0))
    d = ImageDraw.Draw(over)
    d.rectangle([0, 0, WIDTH - 1, PAD - 1], fill=BG + (255,))
    d.rectangle([0, c.height - PAD, WIDTH - 1, c.height - 1], fill=BG + (255,))
    d.rectangle([0, 0, PAD - 1, c.height - 1], fill=BG + (255,))
    d.rectangle([WIDTH - PAD, 0, WIDTH - 1, c.height - 1], fill=BG + (255,))
    for k, label in enumerate(labels):
        x, y = PAD + (k % 2) * cell, PAD + (k // 2) * cell
        d.rectangle([x, y, x + cell - 1, y + band - 1], fill=BG + (255,))
        header(d, x + 8, y, label, size=17, height=band)
    d.rectangle([PAD + cell - 1, PAD, PAD + cell, PAD + INNER - 1], fill=BORDER + (255,))
    d.rectangle([PAD, PAD + cell - 1, PAD + INNER - 1, PAD + cell], fill=BORDER + (255,))
    d.rectangle([PAD, PAD, PAD + INNER - 1, PAD + INNER - 1], outline=BORDER + (255,), width=1)
    outline(d, *c.size)
    with tempfile.TemporaryDirectory() as tmp:
        base_path, over_path = Path(tmp) / 'base.png', Path(tmp) / 'over.png'
        encode_base.save(base_path)
        over.save(over_path)
        graph = (f'[0:v]scale={INNER}:{INNER}:flags=lanczos[g];'
                 f'[1:v][g]overlay={PAD}:{PAD}:shortest=1[m];[m][2:v]overlay=0:0,'
                 'split[a][b];[a]palettegen=max_colors=160:stats_mode=diff[p];'
                 '[b][p]paletteuse=dither=none:diff_mode=rectangle')
        subprocess.run(['ffmpeg', '-v', 'error', '-y', '-i', str(src), '-loop', '1',
                        '-i', str(base_path), '-i', str(over_path),
                        '-filter_complex', graph, str(out)], check=True)


PLATES = {
    'galaxy': lambda: single(MEDIA / 'galaxy.png', SRC / 'galaxy.png',
                             'A save open in Galaxy Forge'),
    'save-editing': lambda: grid(SHARED / 'save-editing.gif', SRC / 'save-editing-grid.gif',
                                 ['Move a system', 'Draw a lane',
                                  'Cut a lane', 'Connect a selection']),
    'rotate': lambda: gif(MEDIA / 'rotate.gif', SRC / 'rotate.gif',
                          'Rotate a selection', 'both'),
    'special-picker': lambda: single(MEDIA / 'special-picker.png',
                                     GUIDE / 'edit' / 'special-picker.png',
                                     'Add a system', 'save'),
    'star-builder': lambda: single(MEDIA / 'star-builder.png',
                                   GUIDE / 'edit' / 'star-builder.png',
                                   'Build a multi-star system', 'save'),
    'heights': lambda: gif(MEDIA / 'heights.gif', SRC / 'heights.gif',
                           'Raise and sink systems', 'save'),
    'system-view': lambda: gif(SHARED / 'system-view.gif', SRC / 'system-view.gif',
                               'The system view', 'save'),
    'megastructures': lambda: gif(MEDIA / 'megastructures.gif',
                                  CAROUSEL / '05-megastructures.gif',
                                  'Add a megastructure', 'save'),
    'planet-empire': lambda: pair(MEDIA / 'planet-empire.png',
                                  (SRC / 'planet-page.png', 'Planet page', 'save'),
                                  (SRC / 'empire-page.png', 'Empire page', 'save')),
    'scenario': lambda: single(SHARED / 'scenario.png', SRC / 'scenario.png',
                               'A scenario open in Galaxy Forge', 'scenario'),
    'scenario-editing': lambda: gif(SHARED / 'scenario-editing.gif',
                                    SRC / 'scenario-editing.gif',
                                    'Add a system and set a spawn point', 'scenario'),
    'prepare-setup': lambda: pair(MEDIA / 'prepare-setup.png',
                                  (GUIDE / 'scenario' / 'prepare-section.png',
                                   'Prepare for a new game', 'scenario'),
                                  (GUIDE / 'scenario' / 'game-setup.png',
                                   'Game setup', 'scenario')),
    'initializer-browser': lambda: single(MEDIA / 'initializer-browser.png',
                                          GUIDE / 'scenario' / 'initializer-browser.png',
                                          'Initializer browser', 'scenario'),
    'shape-tool': lambda: gif(MEDIA / 'shape-tool.gif', SRC / 'shape-tool.gif',
                              'The Shape tool', 'both'),
    'paint-symmetry': lambda: gif(SHARED / 'paint-symmetry.gif', SRC / 'paint-symmetry.gif',
                                  'Paint with symmetry', 'scenario'),
    'inspectors': lambda: pair(SHARED / 'inspectors.png',
                               (SRC / 'inspector-save.png', 'A system in a save', 'save'),
                               (GUIDE / 'scenario' / 'scenario-system-inspector.png',
                                'A system in a scenario', 'scenario')),
    'layers-scripts': lambda: pair(MEDIA / 'layers-scripts.png',
                                   (SRC / 'layers-menu.png', 'Layers menu', 'both'),
                                   (SRC / 'scripts-tab.png', 'Scripts tab', 'scenario')),
    'search': lambda: single(MEDIA / 'search.png', SRC / 'search.png', 'Search', 'both'),
}


def main():
    names = sys.argv[1:] or list(PLATES)
    unknown = [n for n in names if n not in PLATES]
    if unknown:
        sys.exit(f'no plate named {", ".join(unknown)}; the plates are {", ".join(PLATES)}')
    for name in names:
        PLATES[name]()
        print(name)


if __name__ == '__main__':
    main()
