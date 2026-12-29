#!/usr/bin/env python3
"""Build the m&mac app icon set from the approved 3D liquid-glass source art.

Source: `brand/mmac-icon-source.png` — a frosted glass squircle with a polished
3D ice-blue ampersand on a soft white studio background.

The script:
  1. trims the studio margin to the glass tile bounds,
  2. applies a clean macOS-style squircle alpha mask (transparent exterior —
     no boxy white square in the Dock),
  3. writes all PNG sizes, a multi-resolution .icns, .ico and the UI brand image.
"""
import io
import os
import struct

from PIL import Image, ImageDraw, ImageFilter

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SRC = os.path.join(ROOT, "brand", "mmac-icon-source.png")
ICONS = os.path.join(ROOT, "src-tauri", "icons")
ASSETS = os.path.join(ROOT, "src", "assets")
os.makedirs(ICONS, exist_ok=True)
os.makedirs(ASSETS, exist_ok=True)

# Measured glass-tile bounds in the 1024x1024 source (edges at ~198..824).
CROP_BOX = (200, 200, 823, 823)  # 623x623, slightly inside the outer halo
CORNER_RADIUS_RATIO = 0.225  # macOS squircle corner ratio


def build_master(size=1024):
    src = Image.open(SRC).convert("RGB")
    tile = src.crop(CROP_BOX).resize((size, size), Image.LANCZOS).convert("RGBA")

    # Antialiased rounded-rect (squircle) alpha mask: 4x supersampling.
    ss = 4
    mask = Image.new("L", (size * ss, size * ss), 0)
    md = ImageDraw.Draw(mask)
    radius = int(round(size * ss * CORNER_RADIUS_RATIO))
    md.rounded_rectangle([0, 0, size * ss - 1, size * ss - 1], radius=radius, fill=255)
    mask = mask.resize((size, size), Image.LANCZOS)

    # Pull the mask 1px inward to remove any white halo at the tile rim.
    erode = Image.new("L", (size, size), 0)
    ed = ImageDraw.Draw(erode)
    inset = max(1, size // 320)
    radius_i = int(round((size - 2 * inset) * CORNER_RADIUS_RATIO))
    ed.rounded_rectangle(
        [inset, inset, size - 1 - inset, size - 1 - inset], radius=radius_i, fill=255
    )
    erode = erode.filter(ImageFilter.GaussianBlur(max(0.6, size / 900)))

    from PIL import ImageChops

    alpha = ImageChops.multiply(mask, erode)
    tile.putalpha(alpha)
    return tile


def save_pngs(master):
    sizes = {
        "32x32.png": 32,
        "128x128.png": 128,
        "128x128@2x.png": 256,
        "icon.png": 1024,
    }
    for name, sz in sizes.items():
        master.resize((sz, sz), Image.LANCZOS).save(os.path.join(ICONS, name), "PNG")
    # Header brand image for the UI
    master.resize((256, 256), Image.LANCZOS).save(os.path.join(ASSETS, "app-icon.png"), "PNG")
    # Extra large preview icon
    master.resize((512, 512), Image.LANCZOS).save(os.path.join(ICONS, "icon-512.png"), "PNG")


def save_icns(master):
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
    body = b""
    for ostype, sz in chunks:
        buf = io.BytesIO()
        master.resize((sz, sz), Image.LANCZOS).save(buf, "PNG")
        png = buf.getvalue()
        body += ostype + struct.pack(">I", len(png) + 8) + png
    icns = b"icns" + struct.pack(">I", len(body) + 8) + body
    with open(os.path.join(ICONS, "icon.icns"), "wb") as f:
        f.write(icns)


def save_ico(master):
    master.resize((256, 256), Image.LANCZOS).save(
        os.path.join(ICONS, "icon.ico"),
        format="ICO",
        sizes=[(16, 16), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)],
    )


if __name__ == "__main__":
    master = build_master(1024)
    save_pngs(master)
    save_icns(master)
    save_ico(master)
    print("icon set generated from", SRC)
