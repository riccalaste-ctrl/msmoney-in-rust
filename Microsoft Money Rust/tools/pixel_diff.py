# -*- coding: utf-8 -*-
"""Differenza al pixel fra due catture.

Uso:
    python tools/pixel_diff.py a.png b.png [--max PERCENTO] [--map out.png]
    python tools/pixel_diff.py --self-test

Stampa quanti pixel differiscono, la percentuale sull'area confrontata e il
rettangolo che li contiene. Con `--max` esce con codice 1 se la percentuale
supera la soglia: è così che una fase si dichiara chiusa, non a occhio.

Se le due immagini hanno dimensioni diverse il confronto avviene sull'area
comune (angolo in alto a sinistra) e lo segnala: una cattura più piccola non
può mai risultare identica per un ritaglio.
"""
import sys

from PIL import Image, ImageChops


def _mask(a, b):
    """Pixel che differiscono in **almeno un canale**.

    `ImageChops.difference(...).convert("L")` pesa i canali e arrotonda: due
    colori come (52,52,138) e (57,56,139) possono cadere sulla stessa
    luminanza e sparire dal conteggio. Per un cancello a zero serve il
    confronto RGB vero, quindi si prende il massimo dei tre canali.
    """
    diff = ImageChops.difference(a, b)
    r, g, b = diff.split()
    return ImageChops.lighter(ImageChops.lighter(r, g), b).point(
        lambda v: 255 if v else 0
    )


def diff(a_path, b_path, map_path=None, rows=None):
    a = Image.open(a_path).convert("RGB")
    b = Image.open(b_path).convert("RGB")
    note = ""
    if a.size != b.size:
        w = min(a.size[0], b.size[0])
        h = min(a.size[1], b.size[1])
        note = f"dimensioni diverse {a.size} vs {b.size}: confronto su {w}x{h}"
        a = a.crop((0, 0, w, h))
        b = b.crop((0, 0, w, h))

    mask = _mask(a, b)
    histogram = mask.histogram()
    total = a.size[0] * a.size[1]
    differing = histogram[255] if len(histogram) > 255 else 0
    bbox = mask.getbbox()

    if rows:
        frm, to = rows
        a = a.crop((0, frm, a.size[0], to))
        b = b.crop((0, frm, b.size[0], to))
        mask = _mask(a, b)
        histogram = mask.histogram()
        total = a.size[0] * a.size[1]
        differing = histogram[255] if len(histogram) > 255 else 0
        bbox = mask.getbbox()
        if bbox:
            bbox = (bbox[0], bbox[1] + frm, bbox[2], bbox[3] + frm)

    if map_path:
        # Mappa leggibile: la cattura in grigio con i pixel diversi in rosso.
        base = a.convert("L").convert("RGB")
        red = Image.new("RGB", a.size, (255, 0, 0))
        base.paste(red, (0, 0), mask)
        base.save(map_path)

    pct = 100.0 * differing / total if total else 0.0
    return {
        "size": a.size,
        "total": total,
        "differing": differing,
        "percent": pct,
        "bbox": bbox,
        "note": note,
    }


def self_test():
    a = Image.new("RGB", (200, 100), (243, 243, 243))
    b = a.copy()
    assert diff_images(a, b)["differing"] == 0, "immagini uguali devono dare 0"

    c = a.copy()
    c.paste((255, 0, 0), (10, 10, 20, 20))  # blocco 10x10
    r = diff_images(a, c)
    assert r["differing"] == 100, f"blocco 10x10: attesi 100 pixel, letti {r['differing']}"
    assert r["bbox"] == (10, 10, 20, 20), f"rettangolo atteso (10,10,20,20), letto {r['bbox']}"
    assert abs(r["percent"] - 0.5) < 1e-9, "100 su 20000 pixel = 0,5%"

    # Un pixel di differenza deve contare uno, non un blocco.
    d = a.copy()
    d.putpixel((199, 99), (0, 0, 0))
    assert diff_images(a, d)["differing"] == 1

    # Due colori con la stessa luminanza (Rec.601 arrotondata) devono contare:
    # è il caso della frangia ClearType che il confronto a luminanza perdeva.
    e = Image.new("RGB", (10, 10), (52, 52, 138))
    f = Image.new("RGB", (10, 10), (48, 53, 141))
    assert e.convert("L").tobytes() == f.convert("L").tobytes(), "caso di prova non valido"
    assert diff_images(e, f)["differing"] == 100
    print("self-test ok: 0 pixel, blocco 10x10, singolo pixel, canale singolo")


def diff_images(a, b):
    mask = _mask(a, b)
    histogram = mask.histogram()
    total = a.size[0] * a.size[1]
    differing = histogram[255] if len(histogram) > 255 else 0
    return {
        "total": total,
        "differing": differing,
        "percent": 100.0 * differing / total if total else 0.0,
        "bbox": mask.getbbox(),
    }


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    if "--self-test" in sys.argv:
        self_test()
        return 0
    if len(args) < 2:
        print(__doc__.strip())
        return 2

    rows = None
    if "--rows" in sys.argv:
        spec = sys.argv[sys.argv.index("--rows") + 1].split(":")
        rows = (int(spec[0]), int(spec[1]))

    max_pct = None
    map_path = None
    if "--max" in sys.argv:
        max_pct = float(sys.argv[sys.argv.index("--max") + 1].replace(",", "."))
    if "--map" in sys.argv:
        map_path = sys.argv[sys.argv.index("--map") + 1]

    r = diff(args[0], args[1], map_path, rows)
    print(
        f"{r['size'][0]}x{r['size'][1]} · {r['differing']} pixel diversi su {r['total']} "
        f"({r['percent']:.3f}%)"
        + (f" · differenza in {r['bbox']}" if r["bbox"] else " · nessuna differenza")
    )
    if r["note"]:
        print(r["note"])
    if max_pct is not None and r["percent"] > max_pct:
        print(f"OLTRE LA SOGLIA: {r['percent']:.3f}% > {max_pct:.3f}%")
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
