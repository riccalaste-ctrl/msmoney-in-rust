# -*- coding: utf-8 -*-
"""Elenca le righe di testo di una cattura, con la x del primo pixel.

Uso: python tools/text_rows.py immagine.png x0 x1 y0 y1 [soglia]

Stampa una riga per ogni banda di inchiostro: y iniziale, altezza, x minima,
colore più scuro. Serve a ricavare le coordinate esatte del testo invece di
stimare le righe a occhio.
"""
import sys
from collections import Counter

from PIL import Image

path = sys.argv[1]
x0, x1, y0, y1 = (int(v) for v in sys.argv[2:6])
threshold = int(sys.argv[6]) if len(sys.argv) > 6 else 200

img = Image.open(path).convert("RGB")
px = img.load()

bg = Counter(px[x, y] for y in range(y0, y1) for x in range(x0, x1)).most_common(1)[0][0]


def ink(x, y):
    r, g, b = px[x, y]
    return (r + g + b) / 3 < threshold


bands = []
start = None
for y in range(y0, y1):
    has = any(ink(x, y) for x in range(x0, x1))
    if has and start is None:
        start = y
    elif not has and start is not None:
        bands.append((start, y - 1))
        start = None
if start is not None:
    bands.append((start, y1 - 1))

print("sfondo", bg, "bande", len(bands))
for top, bottom in bands:
    cols = [x for x in range(x0, x1) for y in range(top, bottom + 1) if ink(x, y)]
    darkest = min(
        (px[x, y] for x in range(x0, x1) for y in range(top, bottom + 1) if ink(x, y)),
        key=lambda c: sum(c),
    )
    print(f"y={top}..{bottom} h={bottom - top + 1} x={min(cols)}..{max(cols)} colore={darkest}")
