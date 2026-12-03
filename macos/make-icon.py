#!/usr/bin/env python3
"""Draw the macOS app icon, assets/icon/icon-macos.png, on Apple's icon grid.

macOS app icons sit on a 1024 px canvas with the body an 824 px rounded square in the
middle (100 px clear all round) and a soft shadow under it, so they line up with the
Dock's other icons. assets/icon/icon.png fills its whole canvas, which is right for
Windows and Linux but shows a size too big in the Dock.

The artwork is the same as assets/icon/icon.png: the crescent and the faint ring on
near-black. Needs Pillow and NumPy:  python3 macos/make-icon.py
"""
import os

import numpy as np
from PIL import Image, ImageFilter

SS = 4  # drawn this many times larger, then scaled down: smooth edges
N = 1024 * SS
BODY = 824 / 512  # the artwork's own units (a 512 square) to the body's size
OFF = 100  # the clear margin round the body, at 1024

y, x = np.mgrid[0:N, 0:N].astype(np.float32) / SS
# In the artwork's units, its top left at the body's.
u = (x - OFF) / BODY
v = (y - OFF) / BODY


def cov(d):
    """A signed distance (negative inside, in artwork units) to coverage."""
    px = 1.0 / BODY  # one pixel at 1024, in artwork units
    return np.clip(0.5 - d / px, 0.0, 1.0)


def rounded_square(u, v, size=512.0, r=115.0):
    # Apple's body corners: about 22.5% of the side.
    qx = np.abs(u - size / 2) - (size / 2 - r)
    qy = np.abs(v - size / 2) - (size / 2 - r)
    outside = np.hypot(np.maximum(qx, 0), np.maximum(qy, 0))
    inside = np.minimum(np.maximum(qx, qy), 0)
    return outside + inside - r


def circle(u, v, cx, cy, r):
    return np.hypot(u - cx, v - cy) - r


# The crescent's colour: lilac at its top left to pink at its bottom right.
start, end = np.array([180, 126, 233], np.float32), np.array([226, 82, 168], np.float32)
t = np.clip(((u + v) - 330) / 370, 0, 1)[..., None]
grad = start + (end - start) * t

bg = np.array([11, 11, 16], np.float32)
rgb = np.broadcast_to(bg, (N, N, 3)).copy()

# The faint ring round it, in the crescent's colours.
ring = cov(np.abs(circle(u, v, 256, 256, 180.5)) - 3.5)[..., None] * 0.38
rgb = rgb * (1 - ring) + grad * ring

# The crescent: the disc, less the one that eclipses it.
moon = np.minimum(cov(circle(u, v, 255.7, 255.6, 143.3)), 1 - cov(circle(u, v, 303.5, 215.3, 128.7)))[..., None]
rgb = rgb * (1 - moon) + grad * moon

# A whisper of light at the top edge, as macOS's own icons have.
sheen = (np.clip(1 - v / 512, 0, 1) ** 3 * 0.06)[..., None]
rgb = rgb + (255 - rgb) * sheen

body_a = cov(rounded_square(u, v))
body = Image.fromarray(np.dstack([rgb, body_a * 255]).astype(np.uint8), "RGBA")
body = body.resize((1024, 1024), Image.LANCZOS)

# The shadow: soft, a little below, well inside the 100 px margin.
shadow_a = Image.fromarray((body_a * 255).astype(np.uint8)).resize((1024, 1024), Image.LANCZOS)
shadow_a = shadow_a.filter(ImageFilter.GaussianBlur(14))
shadow_a = shadow_a.point(lambda a: int(a * 0.32))
shadow = Image.new("RGBA", (1024, 1024), (0, 0, 0, 0))
shadow.putalpha(Image.new("L", (1024, 1024), 0))
shadow.paste(Image.new("RGBA", (1024, 1024), (0, 0, 0, 255)), (0, 10), shadow_a)

out = Image.alpha_composite(shadow, body)
out.save(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "assets", "icon", "icon-macos.png"), optimize=True)
print("made assets/icon/icon-macos.png")
