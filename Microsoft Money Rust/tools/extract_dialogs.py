# -*- coding: utf-8 -*-
"""Estrae i template di dialogo dai dump di risorse in un JSON compatto.

Uso: python tools/extract_dialogs.py [cartella_dump] [uscita]

I dump sono quelli prodotti da `scan_resources.py` e salvati in
`verifica-2026-10-18/ui/dialogs/*.txt`: per ogni DIALOG riportano titolo,
dimensioni in DLU e l'elenco dei controlli con posizione, dimensione, classe
e testo. Il catalogo dell'applicazione li disegna 1:1, quindi qui serve
conservare tutto senza reinterpretare nulla.
"""
import glob
import json
import os
import re
import sys

SRC = sys.argv[1] if len(sys.argv) > 1 else "../verifica-2026-10-18/ui/dialogs"
OUT = sys.argv[2] if len(sys.argv) > 2 else "assets/dialogs.json"

HEADER = re.compile(
    r'^DIALOG\s+(\d+)\s+lang=\d+\s+"(.*?)"\s+(\d+)x(\d+)\s+DLU', re.M
)
CONTROL = re.compile(
    r'^\s*\[\s*(\d+)\]\s+(\S+)\s+id=(\d+)\s+'
    r'x=\s*(-?\d+)\s+y=\s*(-?\d+)\s+w=\s*(-?\d+)\s+h=\s*(-?\d+)\s+"(.*)"\s*$'
)
STYLE = re.compile(r'^\s*style:\s*(.*)$')
FONT = re.compile(r'^\s*font\s+"([^"]+)"\s+([\d.]+)pt', re.M)

# I marcatori dei template ({fnts=6}, {html}, ...) non sono testo visibile.
MARKUP = re.compile(r"\{\{[^{}]*\}\}")


def clean_text(value: str) -> str:
    # Le virgolette doppie sono raddoppiate nei dump per uscire dal campo.
    text = value.replace('""', '"')
    text = MARKUP.sub("", text)
    return text


def main() -> int:
    files = sorted(glob.glob(os.path.join(SRC, "*.txt")))
    if not files:
        print(f"nessun dump in {SRC}")
        return 1
    templates = []
    skipped = 0
    for path in files:
        module = os.path.splitext(os.path.basename(path))[0]
        raw = open(path, encoding="utf-8", errors="replace").read()
        blocks = re.split(r"^=+\s*$", raw, flags=re.M)
        for block in blocks:
            head = HEADER.search(block)
            if not head:
                continue
            font = FONT.search(block)
            controls = []
            current = None
            lines = block.splitlines()
            index = 0
            while index < len(lines):
                line = lines[index]
                index += 1
                # Il testo di alcuni controlli va a capo nel dump: si unisce
                # fino alla virgoletta di chiusura, altrimenti il controllo
                # sparirebbe dal catalogo (37 casi nei file originali).
                if line.lstrip().startswith("[") and "id=" in line:
                    probe = line
                    while probe.count('"') % 2 == 1 and index < len(lines):
                        probe += " " + lines[index].strip()
                        index += 1
                    line = probe
                match = CONTROL.match(line)
                if match:
                    current = {
                        "id": int(match.group(3)),
                        "class": match.group(2),
                        "x": int(match.group(4)),
                        "y": int(match.group(5)),
                        "w": int(match.group(6)),
                        "h": int(match.group(7)),
                        "text": clean_text(match.group(8)),
                    }
                    controls.append(current)
                    continue
                style = STYLE.match(line)
                if style and current is not None:
                    current["style"] = style.group(1).strip()
            if not controls:
                # Alcuni blocchi sono solo intestazioni ripetute: si contano
                # come salti, non come errori.
                skipped += 1
            templates.append(
                {
                    "module": module,
                    "id": int(head.group(1)),
                    "title": clean_text(head.group(2)),
                    "w": int(head.group(3)),
                    "h": int(head.group(4)),
                    "font": font.group(1) if font else "Tahoma",
                    "font_size": float(font.group(2)) if font else 8.0,
                    "controls": controls,
                }
            )
    os.makedirs(os.path.dirname(OUT) or ".", exist_ok=True)
    with open(OUT, "w", encoding="utf-8") as fh:
        json.dump({"templates": templates}, fh, ensure_ascii=False, separators=(",", ":"))
    titles = {t["title"] for t in templates}
    controls = sum(len(t["controls"]) for t in templates)
    print(
        f"{len(templates)} template, {len(titles)} titoli, {controls} controlli, "
        f"{skipped} blocchi senza controlli -> {OUT}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
