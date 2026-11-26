"""Recolor the Kenney palette strips with medieval colors from the concept art.

Usage: python tools/make_palette.py  (needs numpy and matplotlib)
Writes assets/palettes/medieval.png and assets/palettes/medieval-preview.png.
"""
from pathlib import Path

import matplotlib.pyplot as plt
import numpy as np

ROOT = Path(__file__).resolve().parent.parent
SRC = ROOT / "assets/palettes/kenney.png"
OUT = ROOT / "assets/palettes/medieval.png"
PREVIEW = ROOT / "assets/palettes/medieval-preview.png"

STRIP = 32
ROW_A = (256, 384)
ROW_B = (384, 512)

# (row, pair index) -> (role, target color). Each pair is a flat strip and a gradient strip.
TARGETS = {
    (ROW_A, 0): ("roof: moss green", "#7f9e5e"),
    (ROW_A, 1): ("roof: thatch", "#e9b45e"),
    (ROW_A, 2): ("roof: orange tile", "#d98766"),
    (ROW_A, 3): ("roof: red tile", "#c45a48"),
    (ROW_A, 4): ("glass", "#4a696a"),
    (ROW_A, 5): ("glass highlight", "#7ba2a1"),
    (ROW_A, 6): ("roof: blue slate", "#6f8fa8"),
    (ROW_B, 0): ("roof: default", "#c45a48"),
    (ROW_B, 1): ("stone trim", "#8d8170"),
    (ROW_B, 2): ("light stone", "#a79c85"),
    (ROW_B, 3): ("off-white frames", "#f2e9dd"),
    (ROW_B, 4): ("timber", "#836754"),
    (ROW_B, 5): ("dark timber", "#58413b"),
    (ROW_B, 6): ("foundation stone", "#b3a68c"),
    (ROW_B, 7): ("plaster", "#eadcbd"),
}


def hex_rgb(h):
    return np.array([int(h[i:i + 2], 16) for i in (1, 3, 5)], dtype=float) / 255


def luminance(rgb):
    return rgb @ np.array([0.2126, 0.7152, 0.0722])


def main():
    src = plt.imread(SRC)
    out = src.copy()
    rgb = src[:, :, :3]
    for ((y0, y1), pair), (_, color) in TARGETS.items():
        x0 = pair * 2 * STRIP
        flat = rgb[y0:y1, x0:x0 + STRIP].reshape(-1, 3).mean(axis=0)
        ref = max(luminance(flat), 1e-3)
        region = rgb[y0:y1, x0:x0 + 2 * STRIP]
        ratio = np.clip(luminance(region) / ref, 0.0, 1.15)[..., None]
        out[y0:y1, x0:x0 + 2 * STRIP, :3] = np.clip(hex_rgb(color) * ratio, 0, 1)
    plt.imsave(OUT, out)

    fig, axes = plt.subplots(1, 2, figsize=(10, 3))
    for ax, img, title in zip(axes, (src, out), ("kenney", "medieval")):
        ax.imshow(img[256:], interpolation="nearest")
        ax.set_title(title)
        ax.set_axis_off()
    fig.tight_layout()
    fig.savefig(PREVIEW, dpi=100)
    print("wrote", OUT, "and", PREVIEW)


if __name__ == "__main__":
    main()
