#!/usr/bin/env python3
"""Fit esaustivo della faccia del corpo template su mnyob99:131.

Il renderer legge MONEY_DIALOG_FACE/PX/WEIGHT/QUALITY/LINE_H, quindi ogni
candidato viene disegnato dallo stesso percorso GDI della replica e catturato
offscreen. Il punteggio e' il numero di pixel RGB diversi dall'originale nel
blocco testo (x 130..425, y 105..195).
"""
from __future__ import annotations

import os
import subprocess
import sys
from pathlib import Path

from PIL import Image, ImageChops

ROOT = Path(__file__).resolve().parent.parent
ORIG = ROOT / "screenshots/ref/mnyob99__130/shot.png"
REPLICA = ROOT / "screenshots/replica/mnyob99__130/shot.png"
REGION = (130, 105, 426, 196)


def ink(img: Image.Image) -> int:
    return sum(1 for p in img.convert("L").getdata() if p < 128)


def text_diff(path: Path) -> int:
    a = Image.open(ORIG).convert("RGB").crop(REGION)
    b = Image.open(path).convert("RGB").crop(REGION)
    # Un candidato che sopprime o clippa l'inchiostro non è valido anche se
    # lascia meno pixel diversi: il numero basso verrebbe dall'assenza di testo.
    if ink(b) < int(ink(a) * 0.70):
        return 10**9
    d = ImageChops.difference(a, b).convert("L")
    return sum(1 for p in d.getdata() if p)


def run(face: str, px: int, weight: int, quality: int, line_h: int, tracking: int = 0) -> int:
    env = os.environ.copy()
    env.update(
        MONEY_DIALOG_FACE=face,
        MONEY_DIALOG_PX=str(px),
        MONEY_DIALOG_WEIGHT=str(weight),
        MONEY_DIALOG_QUALITY=str(quality),
        MONEY_DIALOG_LINE_H=str(line_h),
        MONEY_DIALOG_TRACKING=str(tracking),
    )
    proc = subprocess.run(
        [sys.executable, str(ROOT / "tools/record_replica.py"), "--only=130"],
        cwd=ROOT,
        env=env,
        capture_output=True,
        text=True,
        timeout=120,
    )
    if proc.returncode != 0 or not REPLICA.exists():
        raise RuntimeError(proc.stdout[-800:] + proc.stderr[-800:])
    return text_diff(REPLICA)


def main() -> int:
    candidates = []
    # 8-12 px e 8-9 pt (a 96 DPI 8 pt = 11 px, 9 pt = 12 px); i due weight e
    # le famiglie realmente presenti sul sistema.
    for face in ("Tahoma", "MS Sans Serif", "Arial"):
        for px in (8, 9, 10, 11, 12):
            for weight in (400, 700):
                candidates.append((face, px, weight, 5, 13, 0))
    seen = set()
    rows = []
    for c in candidates:
        if c in seen:
            continue
        seen.add(c)
        score = run(*c)
        rows.append((score, *c))
        print(f"{score:6d}  {c[0]:12s} {c[1]:2d}px w{c[2]} q{c[3]} lh{c[4]}", flush=True)
    rows.sort()
    best = rows[0]
    # Rifinisce il vincitore su qualita', passo di riga e spaziatura, senza
    # cambiare famiglia: il fitter deve provare anche il tracking.
    for quality in (4, 5):
        for line_h in (12, 13, 14):
            for tracking in (-2, -1, 0, 1, 2):
                c = (best[1], best[2], best[3], quality, line_h, tracking)
                if c in seen:
                    continue
                seen.add(c)
                score = run(*c)
                rows.append((score, *c))
                print(
                    f"{score:6d}  {c[0]:12s} {c[1]:2d}px w{c[2]} "
                    f"q{c[3]} lh{c[4]} tr{c[5]}",
                    flush=True,
                )
    rows.sort()
    lines = [
        "# Fit esaustivo font mnyob99:131",
        "",
        "Renderer: `MONEY_DIALOG_FACE/PX/WEIGHT/QUALITY/LINE_H`; cattura offscreen del lotto.",
        "Punteggio: pixel RGB diversi nel blocco testo (x 130..425, y 105..195).",
        "",
        "| # | Pixel | Famiglia | px | weight | quality | line_h | tracking |",
        "|---:|---:|---|---:|---:|---:|---:|---:|",
    ]
    for i, (score, face, px, weight, quality, line_h, tracking) in enumerate(rows, 1):
        lines.append(
            f"| {i} | {score} | {face} | {px} | {weight} | {quality} | "
            f"{line_h} | {tracking} |"
        )
    lines += [
        "",
        f"Vincitore: **{best[1]} {best[2]}px w{best[3]} q{best[4]} "
        f"lh{best[5]} tr{best[6]}** — {best[0]} px.",
    ]
    (ROOT / "DIALOG_FONT_FIT.md").write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")

    # Lascia la cattura del vincitore sul disco.
    run(*best[1:])
    print(f"BEST {best}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
