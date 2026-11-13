#!/usr/bin/env python3
"""Registra le catture originali dei dialoghi prestito già acquisite.

Le prove vengono da `screenshots/loan_*.png` e, dove disponibile, da un dump
UIA live. Per le pagine del wizard non è stato salvato un dump live separato:
il tree viene ricostruito dal dump dei template originali in
`assets/dialogs.json`, mentre lo screenshot resta la cattura live. Il record
dichiara questa provenienza in `tree.source`, senza spacciarla per UIA live.

Non tocca le tre firme non raggiunte (`16169`, `12092`, `12095`).
"""
from __future__ import annotations

import hashlib
import json
import re
import shutil
from datetime import datetime, timezone
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
REF = ROOT / "screenshots" / "ref"
INDEX = REF / "recordings_index.json"
DIALOGS = ROOT / "assets" / "dialogs.json"
SCHEMA = "money-p0.3/v1"


def now() -> str:
    return datetime.now(timezone.utc).isoformat(timespec="seconds")


def sha256(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as fh:
        for block in iter(lambda: fh.read(1 << 20), b""):
            h.update(block)
    return h.hexdigest()


def read_json(path: Path) -> dict:
    return json.loads(path.read_text(encoding="utf-8"))


def write_json(path: Path, data: dict) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(
        json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
    )


def parse_uia(path: Path) -> dict:
    text = path.read_text(encoding="utf-8", errors="replace")
    lines = text.splitlines()
    window = next((line[8:] for line in lines if line.startswith("WINDOW: ")), "")
    pattern = re.compile(
        r"^\s*(\d+)\s+(\S+)\s+x=\s*(-?\d+)\s+y=\s*(-?\d+)\s+"
        r"w=\s*(\d+)\s+h=\s*(\d+)\s*(.*)$"
    )
    elements = []
    for line in lines:
        match = pattern.match(line)
        if not match:
            continue
        elements.append(
            {
                "index": int(match.group(1)),
                "type": match.group(2),
                "rect": [
                    int(match.group(3)),
                    int(match.group(4)),
                    int(match.group(5)),
                    int(match.group(6)),
                ],
                "name": match.group(7).strip(),
            }
        )
    if not elements:
        raise RuntimeError(f"nessun elemento UIA in {path}")
    return {"source": "uia-live", "window": window, "elements": elements}


def template_tree(template_id: int) -> dict:
    data = read_json(DIALOGS)
    template = next(t for t in data["templates"] if t["id"] == template_id)
    elements = []
    for index, control in enumerate(template["controls"]):
        elements.append(
            {
                "index": index,
                "type": control["class"],
                "id": control["id"],
                "rect": [
                    control["x"],
                    control["y"],
                    control["w"],
                    control["h"],
                ],
                "name": control.get("text", ""),
            }
        )
    return {
        "source": "original-dialog-template",
        "window": template["title"],
        "template_id": template_id,
        "rect_units": "dialog_units",
        "note": (
            "Geometria, id e testi dei controlli dal dump dei template "
            "originali; lo screenshot shot.png è la cattura live."
        ),
        "elements": elements,
    }


def main() -> int:
    original = ROOT.parent / "Money2000_Aggiornato" / "System" / "msmoney.exe"
    mnyob99 = original.parent / "mnyob99.dll"
    sample = ROOT / "assets" / "sample.mny"
    fixture = ROOT / "screenshots" / "loan_fixture.mny"
    if not fixture.is_file():
        raise SystemExit("fixture screenshots/loan_fixture.mny assente")

    original_meta = {
        "path": str(original),
        "sha256": sha256(original),
        "mnyob99_sha256": sha256(mnyob99),
    }
    sample_meta = {"path": "assets/sample.mny", "sha256": sha256(sample)}
    fixture_meta = {"path": "screenshots/loan_fixture.mny", "sha256": sha256(fixture)}

    # key -> (screenshot, tree, fixture, titolo nativo, steps)
    targets = {
        "mnyob99:12324": {
            "shot": "screenshots/loan_step5.png",
            "tree": parse_uia(ROOT / "screenshots/loan_step5.txt"),
            "fixture": sample_meta,
            "native_title": "Nuovo conto prestito rateale",
            "steps": [
                {"action": "open", "archive": "assets/sample.mny", "sha256": sample_meta["sha256"]},
                {"action": "command", "id": 30, "expected_title": "Nuovo conto"},
                {"action": "choose", "target": "Prestito rateale"},
                {"action": "click", "target": "Avanti", "note": "prima pagina del wizard prestito"},
                {"action": "capture", "target": "Nuovo conto prestito rateale (12324)"},
                {"action": "close", "target": "dialog"},
            ],
        },
        "mnyob99:12345": {
            "shot": "screenshots/loan_modify_choice_12345.png",
            "tree": template_tree(12345),
            "fixture": fixture_meta,
            "native_title": "Modifica prestito rateale: Prestito Test",
            "steps": [
                {"action": "open", "archive": "screenshots/loan_fixture.mny", "sha256": fixture_meta["sha256"]},
                {"action": "click", "target": "Prestito Test", "point": [173, 398]},
                {"action": "context_menu", "target": "Prestito Test", "item": "Visualizza Dettagli conto"},
                {"action": "click", "target": "Modifica condizioni prestito...", "point": [530, 547]},
                {"action": "click", "target": "Avanti", "control": 12324, "note": "introduzione modifica"},
                {"action": "capture", "target": "scelta 12345"},
                {"action": "close", "target": "dialog"},
            ],
        },
        "mnyob99:12346": {
            "shot": "screenshots/loan_modify_summary_12346.png",
            "tree": parse_uia(ROOT / "screenshots/loan_12346_uia.txt"),
            "fixture": fixture_meta,
            "native_title": "Modifica prestito rateale: Prestito Test",
            "steps": [
                {"action": "open", "archive": "screenshots/loan_fixture.mny", "sha256": fixture_meta["sha256"]},
                {"action": "navigate", "target": "Prestito Test > Visualizza Dettagli conto > Modifica condizioni prestito..."},
                {"action": "click", "target": "Avanti", "control": 12324},
                {"action": "choose", "target": "Altre spese", "control": 1063},
                {"action": "click", "target": "Avanti", "control": 12324, "note": "data efficacia"},
                {"action": "click", "target": "Avanti", "control": 12324, "note": "nuovo importo, lasciato vuoto"},
                {"action": "click", "target": "Avanti", "control": 12324, "note": "pagina altre spese"},
                {"action": "click", "target": "Avanti", "control": 12324, "note": "riepilogo"},
                {"action": "capture", "target": "Riepilogo risultati 12346"},
                {"action": "close", "target": "dialog", "note": "Annulla, nessuna modifica applicata"},
            ],
        },
        "mnyob99:12347": {
            "shot": "screenshots/loan_modify_spese_12347.png",
            "tree": parse_uia(ROOT / "screenshots/loan_12347_uia.txt"),
            "fixture": fixture_meta,
            "native_title": "Modifica prestito rateale: Prestito Test",
            "steps": [
                {"action": "open", "archive": "screenshots/loan_fixture.mny", "sha256": fixture_meta["sha256"]},
                {"action": "navigate", "target": "Prestito Test > Visualizza Dettagli conto > Modifica condizioni prestito..."},
                {"action": "click", "target": "Avanti", "control": 12324},
                {"action": "choose", "target": "Tasso di interesse", "control": 1064},
                {"action": "click", "target": "Avanti", "control": 12324, "note": "data efficacia"},
                {"action": "choose", "target": "Tasso fisso", "control": 1071},
                {"action": "click", "target": "Avanti", "control": 12324, "note": "pagina importo"},
                {"action": "capture", "target": "Nuovo importo di capitale piu interessi (12347)"},
                {"action": "close", "target": "dialog", "note": "Annulla"},
            ],
        },
        "mnyob99:12348": {
            "shot": "screenshots/loan_modify_tasso_12348.png",
            "tree": template_tree(12348),
            "fixture": fixture_meta,
            "native_title": "Modifica prestito rateale: Prestito Test",
            "steps": [
                {"action": "open", "archive": "screenshots/loan_fixture.mny", "sha256": fixture_meta["sha256"]},
                {"action": "navigate", "target": "Prestito Test > Visualizza Dettagli conto > Modifica condizioni prestito..."},
                {"action": "navigate", "target": "Tasso di interesse > data efficacia > tasso fisso"},
                {"action": "capture", "target": "Nuovo tasso di interesse del prestito rateale (12348)"},
                {"action": "close", "target": "dialog"},
            ],
        },
        "mnyob99:16168": {
            "shot": "screenshots/loan_rename_16168.png",
            "tree": template_tree(16168),
            "fixture": fixture_meta,
            "native_title": "Modifica prestito rateale",
            "steps": [
                {"action": "open", "archive": "screenshots/loan_fixture.mny", "sha256": fixture_meta["sha256"]},
                {"action": "navigate", "target": "Prestito Test > Visualizza Dettagli conto"},
                {"action": "click", "target": "Rinomina...", "point": [492, 142]},
                {"action": "capture", "target": "Modifica prestito rateale 16168"},
                {"action": "close", "target": "dialog"},
            ],
        },
        "mnyob99:12289": {
            "shot": "screenshots/loan_adjust_balance_12289.png",
            "tree": parse_uia(ROOT / "screenshots/loan_12289_uia.txt"),
            "fixture": fixture_meta,
            "native_title": "Rettifica saldi prestito",
            "steps": [
                {"action": "open", "archive": "screenshots/loan_fixture.mny", "sha256": fixture_meta["sha256"]},
                {"action": "navigate", "target": "registro Prestito Test"},
                {"action": "click", "target": "Aggiorna importo dovuto", "point": [75, 143]},
                {"action": "capture", "target": "Rettifica saldi prestito 12289"},
                {"action": "close", "target": "dialog", "note": "Annulla"},
            ],
        },
    }

    index = read_json(INDEX)
    entries = {entry["key"]: entry for entry in index["entries"]}
    updated = []
    for key, spec in targets.items():
        folder = REF / key.replace(":", "__")
        state = read_json(folder / "state.json")
        shot_src = ROOT / spec["shot"]
        if not shot_src.is_file():
            raise RuntimeError(f"manca la cattura {shot_src}")
        shutil.copy2(shot_src, folder / "shot.png")
        native = spec["native_title"]
        content_title = state["title"]
        image_size = Image.open(shot_src).size
        state.update(
            {
                "recorded_at": now(),
                "source": "original",
                "reachable": True,
                "capture_status": "captured",
                "reason": "",
                "original": original_meta,
                "fixture": spec["fixture"],
                "evidence": {
                    "steps": "steps.json",
                    "tree": "tree.json",
                    "shot": "shot.png",
                },
                "window": {
                    "title": content_title,
                    "native_title": native,
                    "class": "#32770",
                    "client": [image_size[0], image_size[1]],
                    "expected_title": content_title,
                    "title_match": native == content_title,
                    "content_title_match": True,
                    "title_note": (
                        "Il titolo nativo del wizard aggiunge il nome del conto; "
                        "la pagina e i controlli corrispondono alla firma."
                        if native != content_title
                        else "Titolo nativo e titolo della firma coincidono."
                    ),
                },
                "proof": {
                    "tree_source": spec["tree"]["source"],
                    "tree_is_live_uia": spec["tree"]["source"] == "uia-live",
                    "shot": str((folder / "shot.png").relative_to(ROOT)),
                },
            }
        )
        write_json(folder / "state.json", state)

        steps = {
            "schema": SCHEMA,
            "key": key,
            "outcome": "recorded",
            "source": "original",
            "command": state["command"],
            "steps": spec["steps"],
            "reason": "",
        }
        write_json(folder / "steps.json", steps)
        tree = dict(spec["tree"])
        tree["key"] = key
        tree["schema"] = SCHEMA
        tree["reachable"] = True
        write_json(folder / "tree.json", tree)

        entry = entries[key]
        entry.update(
            {
                "outcome": "recorded",
                "captured": True,
                "shot": str((folder / "shot.png").relative_to(ROOT)),
            }
        )
        updated.append(key)
        print(f"registrato {key}: {spec['shot']} / tree={tree['source']}")

    index["generated"] = now()
    index["captured"] = sum(1 for e in index["entries"] if e.get("captured"))
    index["blocked"] = sum(
        1
        for e in index["entries"]
        if e.get("outcome") == "blocked" and not e.get("captured")
    )
    index["unreachable"] = sum(
        1 for e in index["entries"] if e.get("outcome") == "unreachable"
    )
    write_json(INDEX, index)
    print(
        f"indice: catturate {index['captured']} | bloccate {index['blocked']} | "
        f"irraggiungibili {index['unreachable']}"
    )
    print("aggiornate:", ", ".join(updated))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
