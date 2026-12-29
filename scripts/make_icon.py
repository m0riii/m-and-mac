#!/usr/bin/env python3
"""Generate the minimalist ice-blue prism infinity 'm&m' app icon.

No purple anywhere: ice-blue -> sapphire gradient on a bright frosted glass
rounded-square tile. Produces PNG sizes + a real multi-resolution .icns.
"""
import math
import os
import struct
from PIL import Image, ImageDraw, ImageFilter

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ICONS = os.path.join(ROOT, "src-tauri", "icons")
ASSETS = os.path.join(ROOT, "src", "assets")
os.makedirs(ICONS, exist_ok=True)
os.makedirs(ASSETS, exist_ok=True)

S = 2048  # supersampled canvas
BASE = S // 2


def lerp(a, b, t):
    return int(round(a + (b - a) * t))


def lerp_color(c1, c2, t):
    return tuple(lerp(c1[i], c2[i], t) for i in range(3))


def draw_icon(size=1024):
    # --- rounded-square frosted tile -------------------------------------------------
    pad = int(S * 0.055)
    rad = int(S * 0.225)
    tile = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    px = tile.load()
    # vertical ice-blue gradient with gentle radial light at top-left
    for y in range(S):
        ty = y / (S - 1)
        base_col = lerp_color((246, 252, 255), (196, 228, 252), ty)
        for x in range(S):
            dx = (x - S * 0.32) / (S * 0.75)
            dy = (y - S * 0.22) / (S * 0.75)
            d = max(0.0, 1.0 - math.sqrt(dx * dx + dy * dy))
            glow = d * d * 0.55
            col = (
                min(255, int(base_col[0] + (255 - base_col[0]) * glow)),
                min(255, int(base_col[1] + (255 - base_col[1]) * glow)),
                min(255, int(base_col[2] + (255 - base_col[2]) * glow)),
                255,
            )
            px[x, y] = col

    # rounded mask
    mask = Image.new("L", (S, S), 0)
    md = ImageDraw.Draw(mask)
    md.rounded_rectangle([pad, pad, S - pad, S - pad], radius=rad, fill=255)

    # inner soft border / specular rim
    rim = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    rd = ImageDraw.Draw(rim)
    rd.rounded_rectangle(
        [pad + 10, pad + 10, S - pad - 10, S - pad - 10],
        radius=rad - 8,
        outline=(255, 255, 255, 235),
        width=14,
    )
    rim = rim.filter(ImageFilter.GaussianBlur(2))

    tile.putalpha(mask)
    tile = Image.alpha_composite(tile, rim)
    tile.putalpha(mask)

    # --- central infinity / "m&m" prism loop ---------------------------------------
    cx, cy = S / 2, S / 2 + S * 0.005
    a = S * 0.265
    b = S * 0.205
    stroke = int(S * 0.068)
    steps = 1100

    # glow layer
    glow = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    gd = ImageDraw.Draw(glow)
    pts = []
    for i in range(steps + 1):
        t = 2 * math.pi * i / steps
        denom = 1 + math.sin(t) ** 2
        x = cx + a * math.cos(t) / denom
        y = cy + b * math.sin(t) * math.cos(t) / denom
        pts.append((x, y))
    for i in range(steps):
        x0, y0 = pts[i]
        x1, y1 = pts[i + 1]
        gd.line([(x0, y0), (x1, y1)], fill=(120, 196, 255, 160), width=stroke + 40)
        r = (stroke + 40) / 2
        gd.ellipse([x0 - r, y0 - r, x0 + r, y0 + r], fill=(120, 196, 255, 160))
    glow = glow.filter(ImageFilter.GaussianBlur(46))

    # main gradient stroke
    loop = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    ld = ImageDraw.Draw(loop)
    c_left = (120, 205, 255)
    c_mid = (47, 143, 232)
    c_right = (14, 78, 160)
    half = stroke / 2
    for i in range(steps):
        x0, y0 = pts[i]
        x1, y1 = pts[i + 1]
        # color shifts smoothly from ice-blue left to deep sapphire right
        tx = (x0 - (cx - a)) / (2 * a)
        if tx < 0.5:
            col = lerp_color(c_left, c_mid, max(0.0, min(1.0, tx * 2)))
        else:
            col = lerp_color(c_mid, c_right, max(0.0, min(1.0, (tx - 0.5) * 2)))
        # subtle vertical glass shading
        ty = (y0 - cy) / b
        shade = max(0.0, min(1.0, (ty + 1) / 2))
        col = lerp_color(col, (col[0] // 2, col[1] // 2, col[2] // 2), shade * 0.12)
        ld.line([(x0, y0), (x1, y1)], fill=col + (255,), width=stroke)
        ld.ellipse([x0 - half, y0 - half, x0 + half, y0 + half], fill=col + (255,))

    # top specular highlight on the loop (clipped by a mask of the loop)
    loop_mask = loop.split()[3]
    spec = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    sd = ImageDraw.Draw(spec)
    sd.arc(
        [cx - a * 1.05, cy - b * 1.75, cx + a * 1.05, cy + b * 1.05],
        start=195,
        end=345,
        fill=(255, 255, 255, 175),
        width=int(stroke * 0.26),
    )
    spec = spec.filter(ImageFilter.GaussianBlur(8))
    spec.putalpha(Image.composite(spec.split()[3], Image.new("L", (S, S), 0), loop_mask))
    loop = Image.alpha_composite(loop, spec)

    # small white sparkle stars
    stars = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    std = ImageDraw.Draw(stars)
    star_specs = [
        (S * 0.245, S * 0.27, S * 0.032),
        (S * 0.76, S * 0.25, S * 0.024),
        (S * 0.77, S * 0.72, S * 0.030),
        (S * 0.26, S * 0.735, S * 0.020),
    ]
    for sx, sy, sr in star_specs:
        std.line([(sx - sr, sy), (sx + sr, sy)], fill=(255, 255, 255, 220), width=max(3, int(S * 0.006)))
        std.line([(sx, sy - sr), (sx, sy + sr)], fill=(255, 255, 255, 220), width=max(3, int(S * 0.006)))
        std.ellipse([sx - sr * 0.28, sy - sr * 0.28, sx + sr * 0.28, sy + sr * 0.28], fill=(255, 255, 255, 255))
    stars = stars.filter(ImageFilter.GaussianBlur(1.2))

    out = Image.alpha_composite(tile, glow)
    out = Image.alpha_composite(out, loop)
    out = Image.alpha_composite(out, stars)
    out.putalpha(mask)
    return out.resize((size, size), Image.LANCZOS)


def save_pngs(base):
    sizes = {
        "32x32.png": 32,
        "128x128.png": 128,
        "128x128@2x.png": 256,
        "icon.png": 1024,
    }
    pngs = {}
    for name, sz in sizes.items():
        img = base.resize((sz, sz), Image.LANCZOS)
        img.save(os.path.join(ICONS, name), "PNG")
        pngs[sz] = os.path.join(ICONS, name)
    # Header brand image for the UI
    base.resize((256, 256), Image.LANCZOS).save(os.path.join(ASSETS, "app-icon.png"), "PNG")
    # OG/screenshot icon
    base.resize((512, 512), Image.LANCZOS).save(os.path.join(ICONS, "icon-512.png"), "PNG")
    return pngs


def save_icns(base):
    # ICNS chunk types -> pixel sizes (all PNG-encoded, which modern macOS supports).
    chunks = [
        (b"icp4", 16),
        (b"icp5", 32),
        (b"icp6", 64),
        (b"ic07", 128),
        (b"ic08", 256),
        (b"ic09", 512),
        (b"ic10", 1024),
        (b"ic11", 32),
        (b"ic12", 64),
        (b"ic13", 256),
        (b"ic14", 512),
    ]
    import io
    body = b""
    for ostype, sz in chunks:
        img = base.resize((sz, sz), Image.LANCZOS)
        buf = io.BytesIO()
        img.save(buf, "PNG")
        png = buf.getvalue()
        body += ostype + struct.pack(">I", len(png) + 8) + png
    icns = b"icns" + struct.pack(">I", len(body) + 8) + body
    with open(os.path.join(ICONS, "icon.icns"), "wb") as f:
        f.write(icns)


def save_ico(base):
    img = base.resize((256, 256), Image.LANCZOS)
    img.save(
        os.path.join(ICONS, "icon.ico"),
        format="ICO",
        sizes=[(16, 16), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)],
    )


if __name__ == "__main__":
    icon = draw_icon(1024)
    save_pngs(icon)
    save_icns(icon)
    save_ico(icon)
    print("icons written to", ICONS)
