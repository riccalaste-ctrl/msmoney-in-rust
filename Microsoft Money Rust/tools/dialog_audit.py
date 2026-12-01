"""Rapporto macchina e contact sheet della galleria dei 676 dialoghi.

Legge `.parity/dialog_audit_meta.json` (indice, modulo, id, titolo, ritaglio) e
le catture prodotte da `shell_pages.py`, scrive `audit.json` e le tavole in
`screenshots/dialoghi_audit/sheets/`.

    python tools/dialog_audit.py
"""

from __future__ import annotations

import json
from datetime import datetime, timezone
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "screenshots" / "dialoghi_audit"
META = ROOT / ".parity" / "dialog_audit_meta.json"
SHEETS = OUT / "sheets"

# Colori del vecchio cromo Money: se ricompaiono, il restyle è regredito.
LEGACY_BEIGE = {(221, 217, 205), (247, 247, 239), (205, 217, 221), (239, 247, 247)}
ACCENT = {(14, 116, 144), (11, 90, 112), (103, 197, 216)}
CELL_W, CELL_H = 268, 190
THUMB_W, THUMB_H = 260, 160
PER_SHEET = 20


def _font() -> ImageFont.ImageFont:
    try:
        return ImageFont.truetype("segoeui.ttf", 8)
    except OSError:
        return ImageFont.load_default()


def audit_row(entry: dict) -> dict:
    row = dict(entry)
    png = OUT / entry["png"]
    if not png.exists():
        row["error"] = "cattura mancante"
        return row
    with Image.open(png).convert("RGB") as image:
        size = list(image.size)
        pixels = list(image.getdata())
        beige = sum(1 for pixel in pixels if pixel in LEGACY_BEIGE)
        accent = sum(1 for pixel in pixels if pixel in ACCENT)
        dark = sum(
            1
            for r, g, b in pixels
            if (r * 299 + g * 587 + b * 114) // 1000 < 96
        )
    row.update(
        {
            "size": size,
            "sha256": __import__("hashlib").sha256(png.read_bytes()).hexdigest(),
            "legacy_beige_pixels": beige,
            "dark_pixels": dark,
            "accent_pixels": accent,
        }
    )
    return row


def write_sheets(rows: list[dict]) -> int:
    SHEETS.mkdir(parents=True, exist_ok=True)
    for old in SHEETS.glob("sheet_*.png"):
        old.unlink()
    font = _font()
    sheets = 0
    for start in range(0, len(rows), PER_SHEET):
        chunk = rows[start : start + PER_SHEET]
        sheet = Image.new("RGB", (CELL_W * 5, CELL_H * 4), "#FFFFFF")
        draw = ImageDraw.Draw(sheet)
        for slot, row in enumerate(chunk):
            column, line = slot % 5, slot // 5
            x, y = column * CELL_W, line * CELL_H
            draw.rectangle(
                (x + 1, y + 1, x + CELL_W - 2, y + CELL_H - 2),
                outline="#E2E8F0",
            )
            png = OUT / row["png"]
            if png.exists():
                with Image.open(png).convert("RGB") as image:
                    image.thumbnail((THUMB_W, THUMB_H))
                    sheet.paste(image, (x + 4, y + 4))
            caption = f"{row['index']} {row['module']}:{row['id']} {row['title']}"
            draw.text((x + 4, y + 170), caption[:52], fill="#111827", font=font)
        sheets += 1
        sheet.save(SHEETS / f"sheet_{sheets:02d}.png")
    return sheets


def main() -> None:
    meta = json.loads(META.read_text(encoding="utf-8"))
    rows = [audit_row(entry) for entry in meta]
    errors = [row for row in rows if "error" in row]
    legacy = [row for row in rows if row.get("legacy_beige_pixels", 0)]
    no_accent = [row for row in rows if not row.get("accent_pixels", 0)]
    no_dark = [row for row in rows if row.get("dark_pixels", 0) < 20]
    degenerate = [
        row
        for row in rows
        if row.get("size") and (row["size"][0] < 40 or row["size"][1] < 40)
    ]
    declared_empty = [
        [row["index"], row["module"], row["id"], row["title"]]
        for row in no_dark
        if row["title"].strip()
    ]
    report = {
        "tool": "shell_pages.py / cropcapq + tools/dialog_audit.py",
        "generated_at": datetime.now(timezone.utc).isoformat(timespec="seconds"),
        "captures": len(rows),
        "legacy_beige_pixels": sum(row.get("legacy_beige_pixels", 0) for row in rows),
        "screens_with_legacy": len(legacy),
        "screens_with_accent": len(rows) - len(no_accent),
        "screens_without_dark_text": len(no_dark),
        "degenerate_sizes": len(degenerate),
        "errors": [row["png"] + ": " + row["error"] for row in errors],
        "empty_but_declared": declared_empty,
        "tiny": [row["png"] for row in degenerate],
        "sheets": write_sheets(rows),
        "rows": rows,
    }
    (OUT / "audit.json").write_text(
        json.dumps(report, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
    )
    for key in (
        "captures",
        "legacy_beige_pixels",
        "screens_with_legacy",
        "screens_with_accent",
        "screens_without_dark_text",
        "degenerate_sizes",
        "sheets",
    ):
        print(key, report[key])
    if errors:
        print("errori", report["errors"])


if __name__ == "__main__":
    main()
