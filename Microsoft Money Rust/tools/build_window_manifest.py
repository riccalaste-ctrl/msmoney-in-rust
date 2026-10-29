# -*- coding: utf-8 -*-
"""Costruisce il manifest delle 238 finestre dai template RT_DIALOG.

Uso: python tools/build_window_manifest.py [assets/dialogs.json] [assets/windows.json]

Le 238 finestre sono i 237 titoli distinti più il gruppo «senza titolo»:
è lo stesso conteggio che il catalogo mostra in testata.
"""
from __future__ import annotations

import json
import sys
from collections import Counter, OrderedDict

SRC = sys.argv[1] if len(sys.argv) > 1 else "assets/dialogs.json"
OUT = sys.argv[2] if len(sys.argv) > 2 else "assets/windows.json"

# Classi Win32 standard: se una finestra ne usa solo di queste, il motore a
# template può già disegnarla e cablarla senza controlli custom.
STANDARD = {
    "static",
    "button",
    "edit",
    "combobox",
    "listbox",
    "scrollbar",
    "syslistview32",
    "systreeview32",
    "msctls_updown32",
    "msctls_progress32",
    "systabcontrol32",
}

# Titoli delle funzioni più usate: servono solo a ordinare il cablaggio.
CORE = (
    "nuovo conto",
    "operazione",
    "registro",
    "riconcilia",
    "prestito",
    "fattura",
    "rendiconto",
    "stampa",
    "password",
    "opzioni",
    "importa",
    "esporta",
    "budget",
    "investiment",
    "scadenz",
    "categoria",
    "conto",
    "titolo",
    "quotazioni",
    "backup",
    "archivia",
    "preferiti",
    "trova",
    "assegni",
)


def main() -> int:
    data = json.load(open(SRC, encoding="utf-8"))["templates"]
    groups: "OrderedDict[str, list[dict]]" = OrderedDict()
    for template in data:
        title = template["title"].strip() or "(senza titolo)"
        groups.setdefault(title, []).append(template)

    windows = []
    for title, variants in groups.items():
        variants = sorted(variants, key=lambda t: (t["module"], t["id"]))
        first = variants[0]
        classes = {c["class"].lower() for t in variants for c in t["controls"]}
        standard = classes <= STANDARD
        wizard = (
            len(variants) >= 3
            and "classbarnpict" in classes
            and any("avanti" in c["text"].lower() for t in variants for c in t["controls"])
        ) or "guidata" in title.lower()
        low = title.lower()
        if title == "(senza titolo)":
            priority = 3
        elif any(word in low for word in CORE):
            priority = 1
        else:
            priority = 2
        windows.append(
            {
                "title": title,
                "key": f"{first['module']}:{first['id']}",
                "role": "wizard" if wizard else "dialog",
                "priority": priority,
                "standard_controls": standard,
                "variants": [
                    {
                        "module": t["module"],
                        "id": t["id"],
                        "controls": len(t["controls"]),
                        "w": t["w"],
                        "h": t["h"],
                    }
                    for t in variants
                ],
                "controls": sum(len(t["controls"]) for t in variants),
                "wired": False,
            }
        )

    windows.sort(key=lambda w: (w["priority"], w["title"].lower()))
    summary = Counter()
    for window in windows:
        summary[window["role"]] += 1
        summary["standard" if window["standard_controls"] else "custom"] += 1
    out = {
        "source": "RT_DIALOG dei binari originali (lang 1040)",
        "window_count": len(windows),
        "title_count": sum(1 for w in windows if w["title"] != "(senza titolo)"),
        "summary": dict(summary),
        "windows": windows,
    }
    with open(OUT, "w", encoding="utf-8") as fh:
        json.dump(out, fh, ensure_ascii=False, indent=1)
    print(
        f"{len(windows)} finestre ({out['title_count']} titoli + senza titolo), "
        f"{summary['dialog']} dialoghi, {summary['wizard']} wizard, "
        f"{summary['standard']} con soli controlli standard, "
        f"{summary['custom']} con controlli custom -> {OUT}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
