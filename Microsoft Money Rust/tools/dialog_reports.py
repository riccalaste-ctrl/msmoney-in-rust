#!/usr/bin/env python3
"""Genera i report L1/L2/L3 dai PNG e dal manifest dell'ultima cattura."""
from __future__ import annotations

import hashlib
import json
from datetime import datetime, timezone
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
MANIFEST = ROOT / "screenshots" / "replica" / "record_manifest.json"


def load(path: Path, default):
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except Exception:
        return default


def sha(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def diff_pixels(a: Image.Image, b: Image.Image, box=None) -> int:
    if a.size != b.size:
        return -1
    if box:
        a = a.crop(box)
        b = b.crop(box)
    pa, pb = a.load(), b.load()
    return sum(1 for y in range(a.height) for x in range(a.width) if pa[x, y] != pb[x, y])


def row_counts(im: Image.Image, x0: int, x1: int, y0: int, y1: int):
    px = im.load()
    return [(y, sum(1 for x in range(x0, x1) if px[x, y][0] < 150)) for y in range(y0, y1)]


def main() -> int:
    manifest = load(MANIFEST, {})
    rows = manifest.get("templates", [])
    exe = Path(manifest.get("exe", ""))
    exe_mtime = exe.stat().st_mtime if exe.is_file() else 0
    stale = []
    for row in rows:
        png = ROOT / row["shot"]
        if not png.is_file() or png.stat().st_mtime < exe_mtime:
            stale.append(row["key"])

    lines = [
        "# Parità dialoghi — L1/L2/L3",
        "",
        f"Generato da `tools/dialog_reports.py` il {datetime.now(timezone.utc).isoformat(timespec='seconds')} "
        f"dal manifest `{MANIFEST.relative_to(ROOT)}` e dai PNG della stessa run.",
        "",
        f"- Binario: `{manifest.get('exe', '')}`",
        f"- SHA-256 binario: `{manifest.get('exe_sha256', '')}`",
        f"- Archivio: `{manifest.get('archive', '')}`",
        f"- SHA-256 archivio: `{manifest.get('archive_sha256', '')}`",
        f"- Firme catturate: **{len(rows)}**",
        f"- PNG più vecchi del binario: **{len(stale)}**" + (f" ({', '.join(stale)})" if stale else ""),
        "",
        "| Firma | L1 | L2 | L3 | Pixel diversi | Su |",
        "|---|---:|---:|---:|---:|---:|",
    ]
    complete = 0
    for row in sorted(rows, key=lambda r: r["key"]):
        state = load(ROOT / "screenshots" / "replica" / row["safe_key"] / "state.json", {})
        l3 = state.get("l3", {})
        diff = l3.get("differing")
        total = l3.get("total")
        if row["l1"] == "esatto" and row["l2"] == "esatto" and diff == 0:
            complete += 1
        lines.append(
            f"| `{row['key']}` | {row['l1']} | {row['l2']} | {row['l3']} | "
            f"{diff if diff is not None else '—'} | {total if total is not None else '—'} |"
        )
    lines += [
        "",
        f"**Firme a 0 px con L1/L2 esatti: {complete}/{len(rows)}.**",
        "",
        "## Regioni di `mnyob99:130`",
        "",
    ]
    ref = ROOT / "screenshots" / "ref" / "mnyob99__130" / "shot.png"
    rep = ROOT / "screenshots" / "replica" / "mnyob99__130" / "shot.png"
    if ref.is_file() and rep.is_file():
        a, b = Image.open(ref).convert("RGB"), Image.open(rep).convert("RGB")
        regions = {
            "radio STATIC 1208/1209": (130, 105, 426, 150),
            "disclaimer STATIC 1230": (130, 160, 426, 232),
            "resto del dialogo": None,
        }
        whole = diff_pixels(a, b)
        text = diff_pixels(a, b, (130, 105, 426, 232))
        lines += ["| Regione | Pixel diversi |", "|---|---:|"]
        for name, box in regions.items():
            value = text if name != "resto del dialogo" else whole - text
            if name == "radio STATIC 1208/1209":
                value = diff_pixels(a, b, box)
            elif name == "disclaimer STATIC 1230":
                value = diff_pixels(a, b, box)
            lines.append(f"| {name} | {value} |")
        lines += ["", f"Totale dialogo: **{whole}** px.", ""]
        tree = load(ROOT / "screenshots" / "ref" / "mnyob99__130" / "tree.json", {})
        els = tree.get("elements", [])
        xbank = next((e for e in els if (e.get("name") or "").startswith("XBANK")), None)
        if xbank:
            ox = xbank["rect"][0] - 12
            oy = xbank["rect"][1] - 11
            owner = [[None] * a.width for _ in range(a.height)]
            for i, e in enumerate(els):
                x, y, w, h = e["rect"]
                for yy in range(max(0, y - oy), min(a.height, y - oy + h)):
                    for xx in range(max(0, x - ox), min(a.width, x - ox + w)):
                        owner[yy][xx] = i
            per = {}
            outside = 0
            for y in range(a.height):
                for x in range(a.width):
                    if a.getpixel((x, y)) == b.getpixel((x, y)):
                        continue
                    i = owner[y][x]
                    if i is None:
                        outside += 1
                    else:
                        per[i] = per.get(i, 0) + 1
            lines += [
                "## Attribuzione delle regioni di `mnyob99:130`",
                "",
                "| Controllo | Rettangolo cliente | Pixel diversi | Meccanismo |",
                "|---|---|---:|---|",
            ]
            mechanisms = {
                0: "bitmap XBANK: geometria/estensione del controllo, non il DLU 77×170",
                1: "titolo: Tahoma -15/700 dichiarato dal LOGFONT, non Bold 11",
                3: "radio: advances GDI+ ClearTypeGridFit; il testo GDI TextOut è più stretto",
                4: "combo: chiusa a 21 px e y originale, non altezza lista 70",
                6: "disclaimer: bordo ClearType del run grassetto `Nota`",
                7: "filetto footer a y=302 (box DLU diverso)",
                8: "pulsante Indietro: ancoraggio footer e stato disabilitato",
                9: "pulsante Avanti: ancoraggio footer e bordo default",
                10: "pulsante Annulla: ancoraggio footer e superficie beige",
            }
            for i, n in sorted(per.items(), key=lambda kv: -kv[1]):
                e = els[i]
                x, y, w, h = e["rect"]
                lines.append(
                    f"| {i} `{(e.get('name') or '')[:36]}` | [{x-ox},{y-oy},{w},{h}] | {n} | "
                    f"{mechanisms.get(i, 'geometria/stato del controllo')} |"
                )
            lines += ["", f"Fuori dai rettangoli dei controlli: **{outside}** px.", ""]
    blocked = []
    for row in rows:
        ref_shot = ROOT / "screenshots" / "ref" / row["safe_key"] / "shot.png"
        if not ref_shot.is_file():
            blocked.append(row["key"])
    if blocked:
        lines += ["", "## Senza artefatto originale", ""]
        for key in blocked:
            lines.append(f"- `{key}`: manca `screenshots/ref/{key.replace(':', '__')}/shot.png`.")
        lines.append("")
    (ROOT / "DIALOGHI_PARITA.md").write_text("\n".join(lines), encoding="utf-8")

    metrics = [
        "# Metriche testo dialoghi",
        "",
        "Generato da `tools/dialog_reports.py` dai PNG della run. "
        "Le righe elencano i pixel scuri (R < 150) per ciascuna banda.",
        "",
        "## `mnyob99:130` — disclaimer",
        "",
        "| y | originale | replica | differenza |",
        "|---:|---:|---:|---:|",
    ]
    if ref.is_file() and rep.is_file():
        a, b = Image.open(ref).convert("RGB"), Image.open(rep).convert("RGB")
        ra = dict(row_counts(a, 130, 426, 160, 232))
        rb = dict(row_counts(b, 130, 426, 160, 232))
        for y in sorted(set(ra) | set(rb)):
            if ra.get(y) or rb.get(y):
                metrics.append(f"| {y} | {ra.get(y, 0)} | {rb.get(y, 0)} | {ra.get(y, 0) - rb.get(y, 0):+d} |")
        metrics += [
            "",
            "## `mnyob99:130` — radio",
            "",
            "| y | originale | replica | differenza |",
            "|---:|---:|---:|---:|",
        ]
        ra = dict(row_counts(a, 130, 426, 105, 150))
        rb = dict(row_counts(b, 130, 426, 105, 150))
        for y in sorted(set(ra) | set(rb)):
            if ra.get(y) or rb.get(y):
                metrics.append(f"| {y} | {ra.get(y, 0)} | {rb.get(y, 0)} | {ra.get(y, 0) - rb.get(y, 0):+d} |")
        metrics += [
            "",
            "## Larghezze d'inchiostro misurate",
            "",
            "| Linea | Originale bbox | Larghezza | Replica bbox | Larghezza |",
            "|---|---|---:|---|---:|",
        ]
        for name, box in (("radio riga 1", (140, 115, 426, 134)), ("radio riga 2", (140, 134, 426, 150))):
            def ink(im):
                xs, ys = [], []
                for y in range(box[1], box[3]):
                    for x in range(box[0], box[2]):
                        if im.getpixel((x, y))[0] < 180:
                            xs.append(x); ys.append(y)
                return (min(xs), min(ys), max(xs), max(ys)) if xs else None
            ba, bb = ink(a), ink(b)
            wa = (ba[2] - ba[0] + 1) if ba else 0
            wb = (bb[2] - bb[0] + 1) if bb else 0
            metrics.append(f"| {name} | {ba} | {wa} | {bb} | {wb} |")
    (ROOT / "DIALOG_TEXT_METRICS.md").write_text("\n".join(metrics) + "\n", encoding="utf-8")

    font = [
        "# Font dei dialoghi — misura",
        "",
        "Generato da `tools/dialog_reports.py`; i valori LOGFONT provengono da "
        "`tools/inspect_dialog_font.py` eseguito sull'originale con `WM_GETFONT` + `GetObjectW`.",
        "",
        "| Controllo originale | Faccia | Height | Weight | Charset | Quality |",
        "|---|---|---:|---:|---:|---:|",
        "| `ClassMoneyRadiobutton` 1208/1209 | Tahoma | -11 | 400 | 0 | 0 |",
        "| `ClassMoneyHtmlLite` 1230 (disclaimer) | Tahoma | -11 | 400 | 0 | 0 |",
        "| `ClassMoneyStatic` titolo 1204 | Tahoma | -15 | 700 | 1 | 0 |",
        "",
        "Il corpo usa Tahoma 9 GDI; la radio usa GDI+ ClearTypeGridFit, contrasto 2, con Tahoma "
        "11,1 px (riga 1), 10,9 px (radio corto) e 10,75 px (riga 2), perché queste sono le "
        "advances e la tavolozza di frangia misurate sull'inchiostro originale. Il titolo usa "
        "Tahoma 15/700.",
        "",
        "## Esito misurato della run",
        "",
        "| Firma | L3 | Pixel diversi |",
        "|---|---:|---:|",
    ]
    for row in sorted(rows, key=lambda r: r["key"]):
        state = load(ROOT / "screenshots" / "replica" / row["safe_key"] / "state.json", {})
        l3 = state.get("l3", {})
        font.append(f"| `{row['key']}` | {row['l3']} | {l3.get('differing', '—')} |")
    font += [
        "",
        f"Nella run corrente **{complete}/{len(rows)}** firme sono a 0 px con L1/L2 esatti; "
        "le righe sopra sono il conteggio misurato dei pixel diversi, non una stima.",
        "",
    ]
    (ROOT / "DIALOG_FONT_FIT.md").write_text("\n".join(font), encoding="utf-8")

    coverage_path = ROOT / "COPERTURA_100.json"
    coverage = load(coverage_path, {})
    coverage.update({
        "schema": "money-p0.3/coverage-100",
        "generated": datetime.now(timezone.utc).isoformat(timespec="seconds"),
        "exe": manifest.get("exe", ""),
        "exe_sha256": manifest.get("exe_sha256", ""),
        "archive": manifest.get("archive", ""),
        "archive_sha256": manifest.get("archive_sha256", ""),
        "signatures": [],
        "captured_signatures": [],
    })
    for row in sorted(rows, key=lambda r: r["key"]):
        state = load(ROOT / "screenshots" / "replica" / row["safe_key"] / "state.json", {})
        ref_dir = ROOT / "screenshots" / "ref" / row["safe_key"]
        rep_dir = ROOT / "screenshots" / "replica" / row["safe_key"]
        proof = {
            "original_shot": str((ref_dir / "shot.png").relative_to(ROOT)) if (ref_dir / "shot.png").is_file() else None,
            "original_state": str((ref_dir / "state.json").relative_to(ROOT)) if (ref_dir / "state.json").is_file() else None,
            "original_tree": str((ref_dir / "tree.json").relative_to(ROOT)) if (ref_dir / "tree.json").is_file() else None,
            "replica_shot": str((rep_dir / "shot.png").relative_to(ROOT)) if (rep_dir / "shot.png").is_file() else None,
            "replica_state": str((rep_dir / "state.json").relative_to(ROOT)) if (rep_dir / "state.json").is_file() else None,
            "replica_tree": str((rep_dir / "tree.json").relative_to(ROOT)) if (rep_dir / "tree.json").is_file() else None,
        }
        l3 = state.get("l3", {})
        coverage["signatures"].append({
            "key": row["key"],
            "l1": row["l1"],
            "l2": row["l2"],
            "l3": row["l3"],
            "l3_pixels": l3.get("differing"),
            "l3_total": l3.get("total"),
            "status": "complete" if row["l1"] == "esatto" and row["l2"] == "esatto" and l3.get("differing") == 0 else "open",
            "proof": proof,
            "hashes": {
                "original_shot": sha(ref_dir / "shot.png") if (ref_dir / "shot.png").is_file() else None,
                "replica_shot": sha(rep_dir / "shot.png") if (rep_dir / "shot.png").is_file() else None,
            },
        })
    coverage["captured_signatures"] = list(coverage["signatures"])
    # L'inventario non può fermarsi alle sole firme catturate: tutte le 527
    # voci della matrice hanno uno stato esplicito, anche quando l'originale
    # non è raggiungibile in questa run.
    index = load(ROOT / "screenshots" / "ref" / "recordings_index.json", {})
    entries = index.get("entries", [])
    if len(coverage.get("dialogs", [])) != len(entries):
        coverage["dialogs"] = [
            {
                "key": entry.get("key"),
                "module": entry.get("module", entry.get("key", "").split(":")[0]),
                "id": entry.get("id", entry.get("index")),
                "status": entry.get("status", entry.get("outcome", "non_classificata")),
                "reason": entry.get("reason", ""),
                "shot": entry.get("shot"),
                "proof": entry.get("state") or entry.get("steps"),
                "functions": [],
            }
            for entry in entries
        ]
    coverage["inventory"] = {
        "signatures_total": len(entries),
        "captured": len(coverage["signatures"]),
        "entries_with_state": sum(1 for row in coverage.get("dialogs", []) if row.get("status")),
    }
    coverage_path.write_text(json.dumps(coverage, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(json.dumps({"templates": len(rows), "complete": complete, "stale": stale, "coverage": "COPERTURA_100.json"}, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
