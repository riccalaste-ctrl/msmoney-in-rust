# -*- coding: utf-8 -*-
"""Misura la geometria di una schermata catturata dall'originale.

Uso: python tools/measure_page.py immagine.png x0 y0 x1 y1

Stampa:
  - le righe orizzontali (separatori) e i loro colori
  - le colonne verticali (separatori) e i loro colori
  - il colore di sfondo più frequente
Serve a ricavare spaziature e posizioni invece di stimarle a occhio.
"""
import sys
from collections import Counter

from PIL import Image

path = sys.argv[1]
img = Image.open(path).convert("RGB")
px = img.load()

if len(sys.argv) >= 6:
    x0, y0, x1, y1 = (int(v) for v in sys.argv[2:6])
else:
    w, h = img.size
    x0, y0, x1, y1 = 0, 0, w, h

common = Counter()
for y in range(y0, y1):
    for x in range(x0, x1, 2):
        common[px[x, y]] += 1
print("sfondo:", common.most_common(4))

print("\nrighe uniformi (separatori orizzontali):")
w = x1 - x0
for y in range(y0, y1):
    row = Counter(px[x, y] for x in range(x0, x1))
    color, count = row.most_common(1)[0]
    if count > w * 0.9 and color != common.most_common(1)[0][0]:
        print(f"  y={y} colore={color} copertura={count * 100 // w}%")

print("\ncolonne uniformi (separatori verticali):")
h = y1 - y0
for x in range(x0, x1):
    col = Counter(px[x, y] for y in range(y0, y1))
    color, count = col.most_common(1)[0]
    if count > h * 0.85 and color != common.most_common(1)[0][0]:
        print(f"  x={x} colore={color} copertura={count * 100 // h}%")

print("\nrighe con inchiostro (testo), y e pixel non di sfondo:")
bg = common.most_common(1)[0][0]
for y in range(y0, y1):
    ink = sum(1 for x in range(x0, x1) if px[x, y] != bg)
    if ink > 0:
        print(f"  y={y} inchiostro={ink}")
