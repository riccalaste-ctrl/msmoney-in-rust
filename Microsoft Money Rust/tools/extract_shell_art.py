# -*- coding: utf-8 -*-
"""Estrae dalla cattura dell'originale le parti che sono pittura, non layout.

La fascia del titolo è un disegno con i filamenti celesti. Il titolo però lo
scrive il codice (cambia con il nome del conto), quindi si prende solo la parte
a destra del testo — x >= 700, dove nell'originale nessuna pagina scrive — e la
si copia così com'è. La sfumatura fra il crema e il disegno (x 355..700) la
disegna il guscio riga per riga, prendendo come arrivo il primo pixel
dell'immagine: così resta giusta anche se il titolo è più lungo.

Uso: python tools/extract_shell_art.py
"""
import os

from PIL import Image

OUT = "assets/shell"
HEADER_Y = 20
# La fascia del titolo finisce a 66: 46 righe. Prima si prendevano 54 righe
# (fino a 74) e le otto righe di pagina che finivano nell'immagine venivano
# ridipinte sopra al corpo delle pagine.
HEADER_H = 46
ART_X = 700          # da qui in poi la fascia è solo disegno
RIGHT = 1360

SOURCES = {
    "header_home": "screenshots/o1_home.png",        # area Panoramica (azzurro)
    "header_conti": "screenshots/o4_menu.png",       # area Conti (verde)
    "header_pagamenti": "screenshots/orig/pagamenti.png",  # area Pagamenti (globo)
    # Area Investimenti: oro e filamenti. La striscia delle sotto-linguette
    # (y 66..74) è dipinta sopra dal guscio, quindi i suoi pixel qui non contano.
    "header_investimenti": "screenshots/orig/investimenti_portafoglio.png",
    # Area Rendiconti: rosa e filamenti. Il titolo del selettore finisce molto
    # prima di x=700, quindi la striscia estratta non contiene testo.
    "header_rendiconti": "screenshots/orig/rendiconti.png",
}

# La barra laterale dell'area Investimenti non ha comandi nella pagina
# d'ingresso: al loro posto c'è un'illustrazione (monete e grafici) che è
# pittura, non layout. Si prende da y=86 in giù, sotto la fascia dell'area.
SIDEBAR_ART = {
    "sidebar_investimenti": ("screenshots/orig/investimenti.png", (0, 86, 144, 678)),
    # Area Pianificazione: l'orologio occupa la colonna dalla riga sotto la
    # fascia (66) fino a 500, su fondo nero (25,25,25).
    "sidebar_pianificazione": ("screenshots/orig/pianificazione.png", (0, 66, 144, 500)),
}

# Icone della barra dei rendiconti: quattro glifi da 12-15 px e il segno della
# personalizzazione. Sono pittura, non impaginazione: si accostano così come
# sono, ritagliati dalla cattura certificata del rendiconto aperto.
REPORT_ICONS = {
    "report_page": ("screenshots/orig/rendiconto_destinazioni.png", (15, 702, 27, 716)),
    "report_bars": ("screenshots/orig/rendiconto_destinazioni.png", (41, 701, 57, 716)),
    "report_line": ("screenshots/orig/rendiconto_destinazioni.png", (71, 701, 87, 716)),
    "report_pie": ("screenshots/orig/rendiconto_destinazioni.png", (102, 701, 117, 716)),
    "report_custom": ("screenshots/orig/rendiconto_destinazioni.png", (216, 700, 234, 716)),
}

# Icone di riga dei Pagamenti: la freccia sottile con il gambo e il riquadro
# nero, 11x9 px, misurata sulla cattura certificata. Sono tre glifi puri (rosso
# pagamento, verde deposito, blu trasferimento) su fondo crema: il fondo viene
# sostituito da un colore sentinella, così il guscio può ridisegnarlo con il
# colore della riga (crema normale, giallo della riga scelta).
ROW_ICON_SIZE = (11, 9)
ROW_ICONS = {
    "row_payment": ("screenshots/orig/pagamenti.png", (165, 185, 176, 194)),
    "row_deposit": ("screenshots/orig/pagamenti.png", (165, 233, 176, 242)),
    "row_transfer": ("screenshots/orig/pagamenti.png", (165, 297, 176, 306)),
}
# Sentinella al posto del fondo crema (255,254,249).
KEY_COLOR = (255, 0, 255)

# La freccia dei sottomenu della barra laterale: un triangolo pieno di 4x7 px,
# non il glifo «>» che il guscio disegnava prima. Il fondo è quello della barra
# (55,55,55) e va sentinella, perché la stessa freccia cade anche sulla barra
# dell'area Investimenti, che è più scura.
SIDEBAR_ARROW = ("row_arrow", "screenshots/orig/pagamenti.png", (134, 218, 138, 225))
SIDEBAR_BG = (55, 55, 55)

# Il triangolo che apre l'elenco delle viste dei Pagamenti: otto pixel di base e
# quattro righe, color (42,42,42). GDI lo disegnava pieno e nero, due pixel più
# stretto e una riga più alto.
VIEW_TRIANGLE = ("view_triangle", "screenshots/orig/pagamenti.png", (165, 133, 173, 137))

# Le frecce della barra dell'elenco: due triangoli di 10x6 px con il bordo
# sfumato del disegno originale, su fondo piatto (240,240,240) che il guscio
# dipinge uguale, quindi si copiano senza sentinella.
SCROLL_ARROWS = {
    "scroll_up": ("screenshots/orig/pagamenti.png", (1333, 171, 1343, 177)),
    "scroll_down": ("screenshots/orig/pagamenti.png", (1333, 234, 1343, 240)),
}

# Il punto interrogativo della Guida, in cima a destra della barra dei comandi:
# un cerchio con il «?» che GDI non sa disegnare uguale, quindi si prende dalla
# cattura. È identico in tutte le pagine, su fondo piatto (91,91,91).
HELP_ICON = ("help_icon", "screenshots/orig/rendiconti.png", (1338, 2, 1354, 18))

# La striscia dei comandi cambia con la cronologia: su una pagina raggiunta
# con una linguetta il pulsante Indietro è acceso (in `nav_icons` è spento,
# perché viene dalla Panoramica d'apertura). Il disegno è lo stesso, il
# grigio no: si prendono le due strisce dalle catture. Sono alte 22 righe, non
# 20: le due righe sotto la cella portano l'arco inferiore dei cerchi.
NAV_IDLE = ("nav_icons", "screenshots/orig/home.png", (0, 0, 156, 23))
NAV_HISTORY = ("nav_icons_back", "screenshots/orig/rendiconti.png", (0, 0, 156, 23))


def save_bgra(img, name):
    img = img.convert("RGBA")
    raw = img.tobytes("raw", "BGRA")
    path = os.path.join(OUT, name + ".bgra")
    with open(path, "wb") as handle:
        handle.write(raw)
    print(f"{path} {img.width}x{img.height} {len(raw)} byte")


def save_keyed(img, name, key, background=(255, 254, 249)):
    """Come `save_bgra`, ma il fondo diventa il colore sentinella.

    Se il fondo non viene trovato il ritaglio è sbagliato (cattura diversa o
    coordinate cambiate): il guscio dipingerebbe un rettangolo del colore
    sbagliato sulla riga scelta, quindi ci si ferma qui.
    """
    pixels = img.convert("RGB")
    keyed = 0
    for y in range(pixels.height):
        for x in range(pixels.width):
            if pixels.getpixel((x, y)) == background:
                pixels.putpixel((x, y), key)
                keyed += 1
    if not keyed:
        raise SystemExit(f"{name}: nessun pixel di fondo nel ritaglio")
    save_bgra(pixels, name)


# Il raccordo fra il crema e il disegno: una striscia alta una riga, la stessa
# per tutte le righe della fascia (misurato: righe 21, 40 e 64 identiche). Il
# codice la copia su ognuna delle 46 righe. Riga 21 perché il titolo comincia
# a 30: a 24 il suo inchiostro arriverebbe dentro la striscia. Vale 345 colonne
# da 355 a 700, cioè dal crema al primo pixel del disegno.
FADE_Y = 21
FADE_X = 355


def build(img):
    return img.crop((ART_X, HEADER_Y, RIGHT, HEADER_Y + HEADER_H)).convert("RGB")


def build_fade(img):
    return img.crop((FADE_X, FADE_Y, ART_X, FADE_Y + 1)).convert("RGB")


def main():
    os.makedirs(OUT, exist_ok=True)
    for name, source in SOURCES.items():
        img = Image.open(source)
        save_bgra(build(img), name)
        save_bgra(build_fade(img), name.replace("header_", "header_fade_"))
    for name, (source, box) in SIDEBAR_ART.items():
        save_bgra(Image.open(source).crop(box), name)
    for name, (source, box) in REPORT_ICONS.items():
        save_bgra(Image.open(source).crop(box), name)
    name, source, box = HELP_ICON
    save_bgra(Image.open(source).crop(box), name)
    for name, source, box in (NAV_IDLE, NAV_HISTORY):
        save_bgra(Image.open(source).crop(box), name)
    for name, (source, box) in ROW_ICONS.items():
        img = Image.open(source).crop(box)
        if (img.width, img.height) != ROW_ICON_SIZE:
            raise SystemExit(f"{name}: ritaglio {img.size}, atteso {ROW_ICON_SIZE}")
        save_keyed(img, name, KEY_COLOR)
    name, source, box = SIDEBAR_ARROW
    save_keyed(Image.open(source).crop(box), name, KEY_COLOR, SIDEBAR_BG)
    name, source, box = VIEW_TRIANGLE
    save_bgra(Image.open(source).crop(box), name)
    for name, (source, box) in SCROLL_ARROWS.items():
        save_bgra(Image.open(source).crop(box), name)


if __name__ == "__main__":
    main()
