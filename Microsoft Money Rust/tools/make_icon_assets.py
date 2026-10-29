# -*- coding: utf-8 -*-
"""Converte una selezione di icone originali in asset RGBA con intestazione.

Formato: 4 byte larghezza, 4 byte altezza (little endian), poi RGBA8888.
"""
import os
import struct

from PIL import Image

SRC = "assets/icons/money/mnyob99"
OUT = "assets/icons"

PICKS = {
    "logo": "ico_5000",
    "register": "ico_27001",
    "money": "ico_27002",
    "overdue": "ico_27003",
    "chart": "ico_27004",
    "invest": "ico_27005",
    "home": "ico_27006",
    "invoice": "ico_27014",
    "tips": "bmp_5208",
    "tips_alert": "bmp_5209",
}

os.makedirs(OUT, exist_ok=True)
for name, src in PICKS.items():
    img = Image.open(os.path.join(SRC, src + ".png")).convert("RGBA")
    # Il magenta delle bitmap originali è la chiave di trasparenza.
    px = img.load()
    for y in range(img.height):
        for x in range(img.width):
            r, g, b, a = px[x, y]
            if r > 240 and g < 40 and b > 240:
                px[x, y] = (0, 0, 0, 0)
    with open(os.path.join(OUT, name + ".rgba"), "wb") as f:
        f.write(struct.pack("<ii", img.width, img.height))
        f.write(img.tobytes())
    print(name, img.size, os.path.getsize(os.path.join(OUT, name + ".rgba")))
