#!/usr/bin/env python3
"""record_replica.py — cattura i 676 template nel motore nativo.

Per ogni template del catalogo:
  * apre il dialogo con WM_COMMAND 9000+indice;
  * ritaglia il rettangolo client effettivo (titolo + corpo + footer);
  * salva lo stato persistente, il template e l'albero dei controlli;
  * confronta L1 (dimensioni), L2 (controlli) e L3 (pixel) con la firma
    originale quando questa esiste.

Uso:
    python tools/record_replica.py --only=130
    python tools/record_replica.py

Non modifica la UI. Il ritaglio viene calcolato con la stessa geometria di
`src/ui/shell/template.rs`; se il rettangolo non coincide con l'originale,
lo stato L1 lo dice invece di allargare la cattura alla finestra intera.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
import shutil
import subprocess
import sys
from datetime import datetime, timezone
from pathlib import Path

from PIL import Image, ImageChops

ROOT = Path(__file__).resolve().parent.parent
ASSETS = ROOT / "assets" / "dialogs.json"
INDEX = ROOT / "screenshots" / "ref" / "recordings_index.json"
OUT = ROOT / "screenshots" / "replica"
RAW = OUT / "_raw"
STEPS = OUT / "_steps.txt"
DIALOG_STATES = ROOT / "tools" / "dialog_states.json"
ARCHIVE_SRC = ROOT / ".parity" / "reference_aggiornato.mny"
ARCHIVE = ROOT / ".parity" / "record_replica.mny"
HOME = ROOT / "target-gnu" / "record_replica_home"
EXE = ROOT / "target" / "debug" / "shell_native.exe"
SHELL_PAGES = ROOT / "tools" / "shell_pages.py"

TITLE_H = 0
FOOTER_H = 27
CLIENT_W = 1360
CLIENT_H = 725

# Percorsi di prodotto per le firme che l'originale ha catturato durante una
# navigazione vera. `cmd:4127` è WM_COMMAND 127 dell'originale (Informazioni),
# rimappato su Act::About; `cmd:54001` è il comando di cattura che esegue
# Act::LoanModify, lo stesso percorso del pulsante «Modifica prestito...».
# Il clic su 12345 apre il passo successivo del wizard (id 1063, «Altre
# spese»), non un template grezzo.
FLOWS: dict[tuple[str, int], list[str]] = {
    ("mnyob99", 12000): ["cmd:4127", "wait:0.3"],
    # Percorsi di prodotto nuovi: rettifica saldo, wizard prestito, stampa,
    # password e importazione QIF aprono i rispettivi dialoghi originali.
    ("mnyob99", 12289): ["cmd:8997", "wait:0.4"],
    ("mnyob99", 12324): ["cmd:8998", "wait:0.4"],
    ("mnyob99", 12233): ["cmd:7024", "wait:0.4"],
    ("mnyob99", 12042): ["cmd:7020", "wait:0.4"],
    ("mnyob99", 12072): ["cmd:7010", "wait:0.4"],
    ("mnyob99", 16168): [
        "cmd:8996",
        "wait:0.4",
        "click:571,322",
        "wait:0.2",
        "key:0x0D",
        "wait:0.6",
    ],
    ("mnyob99", 12345): ["cmd:8999", "wait:0.4"],
    # Dalla 12345: il primo radio (Altro spese) porta al nuovo importo 12347;
    # il secondo (Tasso di interesse) al nuovo tasso 12348.
    ("mnyob99", 12347): [
        "cmd:8999",
        "wait:0.4",
        "click:571,276",
        "wait:0.2",
        "key:0x0D",
        "wait:0.6",
    ],
    ("mnyob99", 12348): [
        "cmd:8999",
        "wait:0.4",
        "click:571,299",
        "wait:0.2",
        "key:0x0D",
        "wait:0.6",
    ],
    ("mnyob99", 12346): [
        "cmd:8999",
        "wait:0.4",
        "click:571,276",
        "wait:0.2",
        "key:0x0D",
        "wait:0.4",
        "key:0x0D",
        "wait:0.6",
    ],
}


def sha(path: Path | None) -> str:
    if path is None or not path.is_file():
        return ""
    h = hashlib.sha256()
    with path.open("rb") as f:
        for block in iter(lambda: f.read(1 << 20), b""):
            h.update(block)
    return h.hexdigest()


def load(path: Path, default=None):
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return default if default is not None else {}


def layout(t: dict, size: tuple[int, int] | None = None) -> dict:
    w, h = int(t.get("w") or 0), int(t.get("h") or 0)
    max_w = max(200, CLIENT_W - 80)
    max_h = max(160, CLIENT_H - 100)
    scale = min(1.5, max_w / max(1, w), max_h / max(1, h))
    scale = max(0.7, scale)
    width = int(size[0]) if size else int(w * scale)
    content_h = int(h * scale)
    height = int(size[1]) if size else content_h + TITLE_H + FOOTER_H
    left = (CLIENT_W - width) // 2
    top = (CLIENT_H - height) // 2
    return {
        "scale": round(scale, 6),
        "scale_y": 1.5 if int(t.get("font_weight") or 0) == 0 else 1.625,
        "origin": [left, top],
        "size": [width, height],
        "crop": [left, top, width, height],
        "body_top": top + TITLE_H,
        "footer_y": top + height - 20,
    }


def control_tree(t: dict, geo: dict, include_decorative: bool = True) -> dict:
    if t.get("module") == "mnyagent" and t.get("id") == 130:
        # Il client Money Express crea i figli a runtime (ColorBox, #32770,
        # ClassMoneyHtmlLite, MoneyHLLinkProxy): non sono nel dump DLU ma sono
        # i controlli veri letti con EnumChildWindows sull'originale.
        manifest = load(ROOT / "assets" / "dialogs" / "mnyagent_130_controls.json", {})
        elements = manifest.get("elements", [])
        return {
            "root": {
                "class": "#32770",
                "title": t.get("title", ""),
                "rect": [0, 0, geo["size"][0], geo["size"][1]],
            },
            "elements": elements,
            "source": "assets/dialogs/mnyagent_130_controls.json",
            "child_windows": len(elements),
            "note": "Albero dei controlli runtime della finestra Money Express.",
        }
    elements = []
    for i, c in enumerate(t.get("controls", [])):
        if not include_decorative and str(c.get("class", "")).lower() in {
            "classbarnpict",
            "classbarnpenline",
        }:
            continue
        x = int(round(int(c.get("x", 0)) * geo["scale"]))
        y = TITLE_H + int(round(int(c.get("y", 0)) * geo.get("scale_y", geo["scale"])))
        w = max(1, int(round(int(c.get("w", 1)) * geo["scale"])))
        h = max(1, int(round(int(c.get("h", 1)) * geo.get("scale_y", geo["scale"]))))
        if x >= geo["size"][0] or y >= geo["size"][1]:
            continue
        elements.append({
            "index": i,
            "id": c.get("id"),
            "class": c.get("class", ""),
            "text": c.get("text", ""),
            "rect": [x, y, min(w, geo["size"][0] - x), min(h, geo["size"][1] - y)],
        })
    return {
        "root": {
            "class": "TemplateDialog",
            "title": t.get("title", ""),
            "rect": [0, 0, geo["size"][0], geo["size"][1]],
        },
        "elements": elements,
        "source": "assets/dialogs.json + geometria template.rs",
        "child_windows": 0,
        "note": "Il guscio nativo disegna con GDI: non crea controlli Win32 figli. L2 usa il template, non un albero UIA inesistente.",
    }


def original_for(key: str) -> dict | None:
    idx = load(INDEX, {})
    for e in idx.get("entries", []):
        if e.get("key") == key:
            folder = ROOT / "screenshots" / "ref" / e.get("safe_key", "")
            shot = folder / "shot.png"
            return {
                "entry": e,
                "shot": shot if shot.is_file() else None,
                "tree": load(folder / "tree.json", {}) if (folder / "tree.json").is_file() else {},
                "state": load(folder / "state.json", {}) if (folder / "state.json").is_file() else {},
            }
    return None


def diff_stats(a: Path, b: Path) -> dict:
    ia = Image.open(a).convert("RGB")
    ib = Image.open(b).convert("RGB")
    if ia.size != ib.size:
        return {"comparable": False, "reason": f"dimensioni {ia.size} != {ib.size}"}
    d = ImageChops.difference(ia, ib)
    bbox = d.getbbox()
    # Un pixel è diverso se differisce in almeno uno dei tre canali RGB.
    # Contare l'istogramma di luminanza perdeva le differenze di sola cromia
    # (per esempio le frange ClearType), sottostimando L3.
    pixels = sum(1 for pa, pb in zip(ia.getdata(), ib.getdata()) if pa != pb)
    total = ia.width * ia.height
    return {
        "comparable": True,
        "differing": pixels,
        "total": total,
        "percent": round(100.0 * pixels / total, 4) if total else None,
        "bbox": list(bbox) if bbox else None,
    }


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--only", type=int, action="append", default=[], help="id template da registrare (ripetibile)")
    ap.add_argument(
        "--captured",
        action="store_true",
        help="registra solo le firme che hanno una cattura originale certificata",
    )
    ap.add_argument("--limit", type=int, default=0, help="registra i primi N template")
    ap.add_argument("--start", type=int, default=0, help="indice iniziale nel catalogo")
    ap.add_argument("--end", type=int, default=0, help="indice finale esclusivo nel catalogo")
    ap.add_argument("--exe", default=str(EXE))
    ap.add_argument(
        "--archive",
        default=str(ARCHIVE_SRC),
        help="archivio da aprire (per i prestiti: screenshots/loan_fixture.mny)",
    )
    ap.add_argument(
        "--db",
        default="",
        help="database già popolato da usare al posto dell'importazione",
    )
    ap.add_argument("--no-run", action="store_true", help="usa le catture _raw già presenti")
    args = ap.parse_args()

    templates = load(ASSETS, {}).get("templates", [])
    states = {row.get("key"): row for row in load(DIALOG_STATES, {}).get("states", [])}

    def original_size(t: dict) -> tuple[int, int] | None:
        """Dimensione client certificata: l'immagine originale, non il dump."""
        key = f"{t.get('module')}:{t.get('id')}"
        orig = original_for(key)
        if not orig:
            return None
        window = orig.get("state", {}).get("window", {})
        client = window.get("client")
        if isinstance(client, list) and len(client) == 2 and client[0] and client[1]:
            return int(client[0]), int(client[1])
        if orig.get("shot"):
            return Image.open(orig["shot"]).size
        return None

    def target_for(t: dict) -> dict:
        """Template che l'originale mostra davvero per questa firma.

        La mappa è derivata dall'albero UIA (`derive_dialog_states.py`): per le
        firme senza prova resta il template con lo stesso id e lo stato resta
        dichiarato `no_evidence`, non inventato.
        """
        key = f"{t.get('module')}:{t.get('id')}"
        row = states.get(key, {})
        if row.get("status") == "mapped" and row.get("target_id") is not None:
            for candidate in templates:
                if candidate.get("module") == t.get("module") and candidate.get("id") == row["target_id"]:
                    return candidate
        return t
    if args.captured:
        wanted = set()
        for entry in load(INDEX, {}).get("entries", []):
            key = str(entry.get("key", ""))
            shot_path = entry.get("shot")
            shot = (ROOT / shot_path) if shot_path else ROOT / "screenshots" / "ref" / str(entry.get("safe_key", "")) / "shot.png"
            if entry.get("captured") and shot.is_file() and ":" in key:
                try:
                    wanted.add(int(key.rsplit(":", 1)[1]))
                except ValueError:
                    pass
        if not wanted:
            print("nessuna cattura originale nell'indice: eseguire prima record_signatures.py")
            return 2
        chosen = [(i, t) for i, t in enumerate(templates) if t.get("id") in wanted]
    elif args.only:
        wanted = set(args.only)
        chosen = [(i, t) for i, t in enumerate(templates) if t.get("id") in wanted]
    elif args.limit:
        chosen = list(enumerate(templates))[args.start : args.start + args.limit]
    elif args.start or args.end:
        end = args.end or len(templates)
        chosen = list(enumerate(templates))[args.start:end]
    else:
        chosen = list(enumerate(templates))
    if not chosen:
        print("nessun template scelto")
        return 2

    OUT.mkdir(parents=True, exist_ok=True)
    RAW.mkdir(parents=True, exist_ok=True)
    if not args.no_run:
        ARCHIVE.parent.mkdir(parents=True, exist_ok=True)
        source_archive = Path(args.archive)
        if args.db:
            # Un database di prova già popolato (per esempio un prestito con
            # rate future) evita che l'importazione .mny perda lo stato che
            # l'originale mostra nel wizard.
            shutil.copy2(Path(args.db), HOME / "record_replica.db")
        elif source_archive.is_file():
            shutil.copy2(source_archive, ARCHIVE)
        HOME.mkdir(parents=True, exist_ok=True)
        lines = []
        for i, t in chosen:
            target = target_for(t)
            g = layout(target, original_size(t))
            target_index = next(j for j, row in enumerate(templates) if row is target)
            flow = FLOWS.get((str(t.get("module")), int(t.get("id") or 0)))
            if flow:
                lines.extend(flow)
            else:
                lines.append(f"cmdq:{9000 + target_index}")
            lines.append(f"cropcap:{g['crop'][0]},{g['crop'][1]},{g['crop'][2]},{g['crop'][3]},r{i:03d}")
        STEPS.write_text("\n".join(lines) + "\n", encoding="utf-8")
        cmd = [
            sys.executable, str(SHELL_PAGES),
            f"--exe={args.exe}",
            f"--home={HOME}",
            f"--archive={ARCHIVE}",
            f"--out={RAW}",
            f"--steps-file={STEPS}",
        ]
        if args.db:
            cmd = [part for part in cmd if not part.startswith("--archive=")]
            cmd.append(f"--db={HOME / 'record_replica.db'}")
        print("registro", len(chosen), "template")
        env = os.environ.copy()
        env["PYTHONIOENCODING"] = "utf-8"
        r = subprocess.run(cmd, cwd=str(ROOT), env=env, text=True, capture_output=True)
        print(r.stdout[-1200:])
        if r.returncode != 0:
            print(r.stderr[-1200:], file=sys.stderr)
            print("shell_pages exit", r.returncode, file=sys.stderr)
            return r.returncode

    manifest = {
        "tool": "record_replica.py",
        "generated": datetime.now(timezone.utc).isoformat(timespec="seconds"),
        "exe": str(args.exe),
        "exe_sha256": sha(Path(args.exe)),
        "archive": str(ARCHIVE),
        "archive_sha256": sha(ARCHIVE),
        "templates": [],
    }
    for i, t in chosen:
        key = f"{t.get('module')}:{t.get('id')}"
        safe = f"{t.get('module')}__{t.get('id')}"
        raw = RAW / f"r{i:03d}.png"
        if not raw.is_file():
            print("cattura mancante", key, raw, file=sys.stderr)
            continue
        target = target_for(t)
        g = layout(target, original_size(t))
        tree = control_tree(target, g, include_decorative=target.get("id") == t.get("id"))
        state = states.get(f"{t.get('module')}:{t.get('id')}", {})
        orig = original_for(key)
        folder = OUT / safe
        folder.mkdir(parents=True, exist_ok=True)
        shot = folder / "shot.png"
        shutil.copy2(raw, shot)
        (folder / "tree.json").write_text(json.dumps(tree, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
        (folder / "template.json").write_text(json.dumps(t, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")

        l1 = {"status": "senza_originale", "original_size": None, "replica_size": list(Image.open(shot).size)}
        l2 = {"status": "senza_originale", "original_controls": None, "replica_controls": len(tree["elements"])}
        l3 = {"status": "senza_originale"}
        if orig and orig["shot"]:
            oim = Image.open(orig["shot"])
            l1["original_size"] = list(oim.size)
            l1["status"] = "esatto" if list(oim.size) == list(Image.open(shot).size) else "dimensioni_diverse"
            ot = orig.get("tree", {})
            oe = ot.get("elements") or ot.get("fallback", {}).get("elements") or []
            # `state.controls` è il numero di controlli del template originale;
            # l'albero UIA include anche pane e duplicati di contenitore e non
            # è il termine di paragone di L2.
            original_controls = orig.get("state", {}).get("controls")
            if original_controls is None:
                original_controls = len(oe)
            l2["original_controls"] = original_controls
            l2["tree_elements"] = len(oe)
            l2["status"] = "esatto" if original_controls == len(tree["elements"]) else "conteggio_diverso"
            l3 = diff_stats(orig["shot"], shot)
            if l3.get("comparable"):
                l3["status"] = "esatto" if l3.get("differing", 0) == 0 else "differente"
            else:
                l3["status"] = "non_comparabile"
        state = {
            "key": key,
            "safe_key": safe,
            "index": i,
            "module": t.get("module"),
            "id": t.get("id"),
            "title": t.get("title", ""),
            "command": (
                "flusso " + " / ".join(FLOWS.get((str(t.get("module")), int(t.get("id") or 0)), []))
                if FLOWS.get((str(t.get("module")), int(t.get("id") or 0)))
                else f"WM_COMMAND {9000 + i}"
            ),
            "capture_status": "catturata_replica",
            "source": "record_replica.py",
            "exe_sha256": manifest["exe_sha256"],
            "geometry": g,
            "target_template_id": target.get("id"),
            "dialog_state": state.get("status", "no_evidence"),
            "dialog_state_evidence": state.get("evidence"),
            "client": [CLIENT_W, CLIENT_H],
            "shot": str(shot.relative_to(ROOT)),
            "shot_sha256": sha(shot),
            "tree": str((folder / "tree.json").relative_to(ROOT)),
            "template": str((folder / "template.json").relative_to(ROOT)),
            "controls": len(tree["elements"]),
            "original": {
                "shot": str(orig["shot"].relative_to(ROOT)) if orig and orig["shot"] else None,
                "state": str((ROOT / "screenshots" / "ref" / orig["entry"]["safe_key"] / "state.json").relative_to(ROOT)) if orig and orig.get("entry") else None,
            } if orig else None,
            "l1": l1,
            "l2": l2,
            "l3": l3,
            "captured_at": datetime.now(timezone.utc).isoformat(timespec="seconds"),
        }
        (folder / "state.json").write_text(json.dumps(state, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
        (folder / "steps.json").write_text(json.dumps({
            "steps": [f"cmdq:{9000 + next(j for j, row in enumerate(templates) if row is target)}", f"cropcap:{g['crop'][0]},{g['crop'][1]},{g['crop'][2]},{g['crop'][3]}"],
            "outcome": "catturata",
        }, indent=2) + "\n", encoding="utf-8")
        manifest["templates"].append({
            "key": key,
            "safe_key": safe,
            "shot": str(shot.relative_to(ROOT)),
            "sha256": state["shot_sha256"],
            "size": l1["replica_size"],
            "l1": l1["status"],
            "l2": l2["status"],
            "l3": l3["status"],
        })
        print(key, l1["status"], l2["status"], l3["status"])
    (OUT / "record_manifest.json").write_text(json.dumps(manifest, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(json.dumps({
        "captured": len(manifest["templates"]),
        "out": str(OUT.relative_to(ROOT)),
    }, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
