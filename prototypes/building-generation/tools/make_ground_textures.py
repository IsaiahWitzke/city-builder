"""Make simple, tileable toy-style ground textures (grass, dirt, cobblestone).

Usage: python tools/make_ground_textures.py  (needs numpy and matplotlib)
Writes assets/textures/toy/{ground_grass,ground_dirt,stone_pattern}.png.
"""
from pathlib import Path

import matplotlib.pyplot as plt
import numpy as np

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "assets/textures/toy"
SIZE = 128
rng = np.random.default_rng(4)


def hex_rgb(h):
    return np.array([int(h[i:i + 2], 16) for i in (1, 3, 5)], dtype=float) / 255


def tileable_noise(octaves=((4, 1.0), (8, 0.5), (16, 0.25))):
    """Sum of random periodic sine waves, so the result tiles exactly."""
    y, x = np.mgrid[0:SIZE, 0:SIZE] / SIZE * 2 * np.pi
    total = np.zeros((SIZE, SIZE))
    for freq, amp in octaves:
        for _ in range(6):
            fx, fy = rng.integers(-freq, freq + 1, 2)
            total += amp * np.sin(fx * x + fy * y + rng.uniform(0, 2 * np.pi))
    return total / np.abs(total).max()


def flat(color, variation, noise):
    return np.clip(hex_rgb(color) * (1 + variation * noise)[..., None], 0, 1)


def cobblestones(stone, mortar, cells=14):
    """Tileable Voronoi stones with rounded edges and a small color change per stone."""
    pts = rng.uniform(0, SIZE, (cells, 2))
    y, x = np.mgrid[0:SIZE, 0:SIZE]
    d = np.full((cells, SIZE, SIZE), np.inf)
    for i, (px, py) in enumerate(pts):
        for ox in (-SIZE, 0, SIZE):
            for oy in (-SIZE, 0, SIZE):
                d[i] = np.minimum(d[i], np.hypot(x - px - ox, y - py - oy))
    order = np.sort(d, axis=0)
    edge = np.clip((order[1] - order[0]) / 6.0, 0, 1)
    owner = np.argmin(d, axis=0)
    shade = rng.uniform(0.9, 1.08, cells)[owner]
    base = hex_rgb(stone) * shade[..., None] * (0.85 + 0.15 * edge[..., None])
    return np.where(edge[..., None] < 0.25, hex_rgb(mortar), base)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    plt.imsave(OUT / "ground_grass.png", flat("#9cb86a", 0.06, tileable_noise()))
    plt.imsave(OUT / "ground_dirt.png", flat("#b8936a", 0.07, tileable_noise()))
    plt.imsave(OUT / "stone_pattern.png", cobblestones("#c4b8a2", "#8f8574"))
    print("wrote", sorted(p.name for p in OUT.glob("*.png")))


if __name__ == "__main__":
    main()
