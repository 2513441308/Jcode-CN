"""Generate the Jcode Desktop app icon: yellow->blue gradient squircle with a red J.

Design (final):
  - 1024x1024 rounded square (corner radius 232), transparent corners
  - diagonal yellow (#FFCC30) -> warm orange -> blue (#2868F5) gradient with a
    soft top-left highlight
  - a single geometric red J (#FF4C3C -> #CE1C28) with a soft drop shadow

Outputs:
  assets/app-icon/icon-1024.png   (1024x1024 RGBA)
  assets/app-icon/icon.svg        (vector source, matches the raster)
  assets/app-icon/icon.ico        (multi-size Windows icon: 16..256)
  assets/icons/jcode.svg          (in-app Jcode mark, same design, viewBox 512)

Usage: python scripts/generate-app-icon.py
"""
import pathlib
import sys

from PIL import Image, ImageDraw, ImageFilter

ROOT = pathlib.Path(__file__).resolve().parents[2]
OUT = ROOT / "assets/app-icon"
OUT.mkdir(parents=True, exist_ok=True)

SIZE = 1024
RADIUS = 232

# Gradient stops: (position 0..1 along the diagonal, RGB)
STOPS = [
    (0.0, (255, 204, 48)),    # #FFCC30 yellow
    (0.34, (255, 190, 44)),   # #FFBE2C warm yellow
    (0.52, (255, 150, 64)),   # #FF9640 orange bridge
    (0.68, (120, 150, 255)),  # #7896FF light blue
    (1.0, (40, 104, 245)),    # #2868F5 blue
]
RED_TOP = (255, 76, 60)       # #FF4C3C
RED_BOTTOM = (206, 28, 40)    # #CE1C28


def lerp(a, b, t):
    return tuple(int(round(a[i] + (b[i] - a[i]) * t)) for i in range(3))


def ease(t):
    t = max(0.0, min(1.0, t))
    return t * t * (3 - 2 * t)


def gradient(stops, size=SIZE):
    img = Image.new("RGB", (size, size))
    px = img.load()
    for y in range(size):
        for x in range(size):
            t = (x * 0.45 + y * 0.55) / size
            c = stops[-1][1]
            for i in range(len(stops) - 1):
                t0, c0 = stops[i]
                t1, c1 = stops[i + 1]
                if t <= t1:
                    c = lerp(c0, c1, ease((t - t0) / max(1e-6, t1 - t0)))
                    break
            px[x, y] = c
    return img


def highlight(img, strength=0.22, size=SIZE):
    glow = Image.new("L", (size, size), 0)
    ImageDraw.Draw(glow).ellipse(
        (-size * 0.35, -size * 0.40, size * 0.72, size * 0.70), fill=255
    )
    glow = glow.filter(ImageFilter.GaussianBlur(size * 0.18))
    white = Image.new("RGB", (size, size), (255, 252, 235))
    return Image.composite(white, img, glow.point(lambda v: int(v * strength)))


def j_geometry(size=SIZE):
    """Return (stem_x, half_width, top_y, hook_y, hook_radius) in pixels."""
    s = size / 1024.0
    half = 75 * s
    hook_r = 195 * s
    cx = 512 * s
    stem_x = cx + hook_r
    top_y = 210 * s
    hook_y = 560 * s
    return stem_x, half, top_y, hook_y, hook_r


def j_layer(size, color, dy=0):
    img = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    stem_x, half, top_y, hook_y, hook_r = j_geometry(size)
    top_y += dy
    hook_y += dy
    d.rounded_rectangle([stem_x - half, top_y, stem_x + half, hook_y], radius=half, fill=color)
    cx = stem_x - hook_r
    outer = hook_r + half
    inner = hook_r - half
    d.pieslice([cx - outer, hook_y - outer, cx + outer, hook_y + outer], 0, 180, fill=color)
    d.pieslice([cx - inner, hook_y - inner, cx + inner, hook_y + inner], 0, 180, fill=color)
    d.ellipse([cx - outer, hook_y - half, cx - inner, hook_y + half], fill=color)
    return img


def red_fill(size):
    img = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    stem_x, half, top_y, hook_y, hook_r = j_geometry(size)
    y0 = top_y
    y1 = hook_y + hook_r + half
    px = img.load()
    for y in range(size):
        t = ease((y - y0) / max(1.0, y1 - y0))
        c = lerp(RED_TOP, RED_BOTTOM, t)
        for x in range(size):
            px[x, y] = (*c, 255)
    return img


def render_png(size=SIZE):
    bg = highlight(gradient(STOPS, size), size=size).convert("RGBA")
    mask = Image.new("L", (size, size), 0)
    radius = int(round(RADIUS * size / SIZE))
    ImageDraw.Draw(mask).rounded_rectangle([0, 0, size - 1, size - 1], radius=radius, fill=255)
    bg.putalpha(mask)

    shadow_mask = j_layer(size, (0, 0, 0, 255), int(size * 0.028)).split()[3]
    shadow_mask = shadow_mask.filter(ImageFilter.GaussianBlur(size * 0.02))
    shadow = Image.new("RGBA", (size, size), (10, 30, 110, 0))
    shadow.putalpha(shadow_mask.point(lambda v: int(v * 0.36)))

    red = red_fill(size)
    red.putalpha(j_layer(size, (255, 0, 0, 255)).split()[3])
    out = Image.alpha_composite(bg, shadow)
    return Image.alpha_composite(out, red)


def svg(size):
    stem_x, half, top_y, hook_y, hook_r = j_geometry(size)
    cx = stem_x - hook_r
    end_x = cx - hook_r
    stroke = 2 * half
    def n(v):
        return f"{v:.1f}".rstrip("0").rstrip(".")
    path = (
        f"M {n(stem_x)} {n(top_y)} L {n(stem_x)} {n(hook_y)} "
        f"A {n(hook_r)} {n(hook_r)} 0 0 1 {n(end_x)} {n(hook_y)}"
    )
    radius = RADIUS * size / SIZE
    return f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {size} {size}" width="{size}" height="{size}" role="img" aria-labelledby="title desc">
<title id="title">Jcode Desktop</title>
<desc id="desc">A red letter J on a yellow-to-blue gradient rounded square.</desc>
<defs>
  <linearGradient id="bg" x1="0" y1="0" x2="1" y2="1">
    <stop offset="0" stop-color="#FFCC30"/>
    <stop offset="0.34" stop-color="#FFBE2C"/>
    <stop offset="0.52" stop-color="#FF9640"/>
    <stop offset="0.68" stop-color="#7896FF"/>
    <stop offset="1" stop-color="#2868F5"/>
  </linearGradient>
  <linearGradient id="red" x1="0" y1="0" x2="0" y2="1">
    <stop offset="0" stop-color="#FF4C3C"/>
    <stop offset="1" stop-color="#CE1C28"/>
  </linearGradient>
</defs>
<rect x="0" y="0" width="{size}" height="{size}" rx="{n(radius)}" ry="{n(radius)}" fill="url(#bg)"/>
<path d="{path}" fill="none" stroke="url(#red)" stroke-width="{n(stroke)}" stroke-linecap="round" stroke-linejoin="round"/>
</svg>
'''


def main():
    png = render_png(SIZE)
    png.save(OUT / "icon-1024.png")
    (OUT / "icon.svg").write_text(svg(1024), encoding="utf-8")
    ico_sizes = [16, 24, 32, 48, 64, 128, 256]
    png.save(OUT / "icon.ico", format="ICO", sizes=[(s, s) for s in ico_sizes])
    (ROOT / "assets/icons/jcode.svg").write_text(svg(512), encoding="utf-8")
    print("wrote", OUT / "icon-1024.png")
    print("wrote", OUT / "icon.svg")
    print("wrote", OUT / "icon.ico")
    print("wrote", ROOT / "assets/icons/jcode.svg")


if __name__ == "__main__":
    main()
