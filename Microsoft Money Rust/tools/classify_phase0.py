#!/usr/bin/env python3
"""classify_phase0.py — P0.5: area, percorso ed evidenza delle firme.

La classificazione non si inventa dal titolo: per ogni firma il record cita
la risorsa RT_DIALOG, il costruttore/DoModal trovato nel corpus (quando c'è),
la cattura originale (quando esiste) o il percorso 1A.7 già verificato. Le
firme di cui si conosce solo il template restano `solo_template`: sono
classificate per area, ma non sono dichiarate verificate contro l'originale.

Uso:
    python tools/classify_phase0.py
    python tools/classify_phase0.py --check
"""
from __future__ import annotations

import argparse
import json
import re
import sys
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PIANO = ROOT / "PIANO_1_1.md"
DIALOGS = ROOT / "assets" / "dialogs.json"
EVIDENCE = ROOT / "tools" / "dialog_evidence.json"
OVERRIDES = ROOT / "tools" / "matrix_overrides.json"
OUT = ROOT / "audit" / "phase0" / "p05"
SCHEMA = "money-phase0-p05/v1"
FASE17 = ROOT / "src" / "ui" / "shell" / "fase1a7.rs"
FASE17_TEST = "ui::shell::fase1a7::tests::ogni_firma_del_lotto_si_apre"
# Le cinque firme dell'area erano gia' cablate prima di 1A.8: non hanno il
# test fase1a8 e vanno riconosciute dal loro identificativo, non dal totale.
P05_ALREADY_WIRED = {12000, 12092, 12395, 12413, 12414, 12417}

# Aree assegnate con una regola esplicita, non con un totale o un titolo
# generico. Le chiavi sono `modulo:id`; un gruppo condivide la stessa area.
EXPLICIT = {
    # Money Express / servizi
    "mnyagent:130": "Money Express",
    # Impostazioni, file, font, stato, informazioni
    "mnyob99:6004": "File e strumenti",
    "mnyob99:6006": "Conti e registro",
    "mnyob99:6007": "File e strumenti",
    "mnyob99:6008": "Guida",
    "mnyob99:6014": "File e strumenti",
    "mnyob99:12000": "Guida",
    "mnyob99:12039": "File e strumenti",
    "mnyob99:12043": "File e strumenti",
    "mnyob99:12078": "File e strumenti",
    "mnyob99:12125": "Guida",
    "mnyob99:12126": "File e strumenti",
    "mnyob99:12128": "Guida",
    "mnyob99:12182": "File e strumenti",
    "mnyob99:12249": "File e strumenti",
    "mnyob99:12369": "File e strumenti",
    "mnyob99:12370": "File e strumenti",
    "mnyob99:12372": "File e strumenti",
    "mnyob99:12379": "File e strumenti",
    "mnyob99:12420": "File e strumenti",
    "mnyob99:12467": "File e strumenti",
    "mnyob99:12469": "File e strumenti",
    "mnyob99:12491": "File e strumenti",
    "mnyob99:12493": "File e strumenti",
    # Investimenti, titoli, opzioni, lotti
    "mnyob99:12153": "Investimenti",
    "mnyob99:12164": "Investimenti",
    "mnyob99:12166": "Investimenti",
    "mnyob99:12236": "Investimenti",
    "mnyob99:12257": "Investimenti",
    "mnyob99:12396": "Investimenti",
    "mnyob99:12397": "Investimenti",
    "mnyob99:12460": "Investimenti",
    "mnyob99:12462": "Investimenti",
    "mnyob99:12463": "Investimenti",
    "mnyob99:12464": "Investimenti",
    "mnyob99:12465": "Investimenti",
    "mnyob99:12466": "Investimenti",
    "mnyob99:12468": "Investimenti",
    "mnyob99:12472": "Investimenti",
    "mnyob99:12475": "Investimenti",
    "mnyob99:12487": "Investimenti",
    "mnyob99:12499": "Investimenti",
    "mnyob99:12500": "Investimenti",
    # Prestiti
    "mnyob99:12092": "Prestiti",
    "mnyob99:12290": "Prestiti",
    "mnyob99:12322": "Prestiti",
    # Report, dettagli, colonne
    "mnyob99:8007": "Rendiconti e stampa",
    "mnyob99:12308": "Rendiconti e stampa",
    "mnyob99:12309": "Rendiconti e stampa",
    "mnyob99:12395": "Rendiconti e stampa",
    "mnyob99:12413": "Pianificazione",
    "mnyob99:12414": "Pianificazione",
    "mnyob99:12417": "Rendiconti e stampa",
    "mnyob99:29707": "Rendiconti e stampa",
    "mnyob99:29710": "Rendiconti e stampa",
    "mnyob99:29711": "Rendiconti e stampa",
    "mnyob99:29713": "Rendiconti e stampa",
    "mnyob99:29714": "Rendiconti e stampa",
    "mnyob99:29715": "Rendiconti e stampa",
    # Fatturazione, IVA, inventario
    "mnyob99:12259": "Fatturazione",
    "mnyob99:12269": "Fatturazione",
    "mnyob99:12270": "Fatturazione",
    "mnyob99:12271": "Fatturazione",
    "mnyob99:12272": "Fatturazione",
    "mnyob99:23070": "Fatturazione",
    "mnyob99:28003": "Fatturazione",
    # Scadenze, budget, date, eventi
    "mnyob99:12457": "Scadenze e budget",
    "mnyob99:12459": "Scadenze e budget",
    "mnyob99:12455": "Conti e registro",
    "mnyob99:12456": "Scadenze e budget",
    "mnyob99:28013": "Scadenze e budget",
    "mnyob99:28014": "Scadenze e budget",
    "mnyob99:28015": "Scadenze e budget",
    "mnyob99:28016": "Scadenze e budget",
    "mnyob99:28018": "Scadenze e budget",
    # Pianificazione
    "mnyob99:32695": "Pianificazione",
    "mnyob99:32696": "Pianificazione",
    # Conti, registro, transazioni, valute
    "mnyob99:157": "Conti e registro",
    "mnyob99:12037": "Conti e registro",
    "mnyob99:12051": "Conti e registro",
    "mnyob99:12077": "Conti e registro",
    "mnyob99:12081": "Conti e registro",
    "mnyob99:12083": "Conti e registro",
    "mnyob99:12103": "Conti e registro",
    "mnyob99:12104": "Conti e registro",
    "mnyob99:12109": "Conti e registro",
    "mnyob99:12143": "Conti e registro",
    "mnyob99:12234": "Conti e registro",
    "mnyob99:12235": "Conti e registro",
    "mnyob99:12251": "Conti e registro",
    "mnyob99:12288": "Conti e registro",
    "mnyob99:12293": "Conti e registro",
    "mnyob99:12305": "Conti e registro",
    "mnyob99:12310": "Conti e registro",
    "mnyob99:12311": "Conti e registro",
    "mnyob99:12318": "Conti e registro",
    "mnyob99:12321": "File e strumenti",
    "mnyob99:12378": "Conti e registro",
    "mnyob99:12474": "Conti e registro",
    "mnyob99:21108": "Conti e registro",
    "mnyob99:21110": "Conti e registro",
    "mnyob99:21111": "Conti e registro",
    "mnyob99:21112": "Conti e registro",
    "mnyob99:21504": "Conti e registro",
    "mnyob99:21505": "Conti e registro",
    "mnyob99:21506": "Conti e registro",
    "mnyob99:16172": "Conti e registro",
    "mnyob99:24002": "Conti e registro",
    "mnyob99:24004": "Conti e registro",
    "mnyob99:24006": "Conti e registro",
    "mnyob99:24007": "Conti e registro",
    "mnyob99:24008": "Conti e registro",
    "mnyob99:24009": "Conti e registro",
    "mnyob99:24010": "Conti e registro",
    "mnyob99:24011": "Conti e registro",
    "mnyob99:24016": "Conti e registro",
    "mnyob99:24017": "Conti e registro",
    "mnyob99:24018": "Conti e registro",
    "mnyob99:24019": "Conti e registro",
    "mnyob99:24020": "Conti e registro",
    "mnyob99:24021": "Conti e registro",
    "mnyob99:24023": "Conti e registro",
    "mnyob99:24024": "Conti e registro",
    "mnyob99:24025": "Conti e registro",
    "mnyob99:24576": "Conti e registro",
    "mnyob99:24577": "Conti e registro",
    "mnyob99:29405": "Conti e registro",
}

# Le righe «Righe e colonne» sono tutte varianti dello stesso selettore di
# colonne del rendiconto; le chiavi sono elencate dal piano, non da un totale.
RIGHE_COLONNE = {
    12422, 12423, 12424, 12425, 12426, 12427, 12428, 12429, 12430, 12431,
    12432, 12433, 12434, 12435, 12436, 12437, 12438, 12439, 12440, 12441,
    12442, 12443, 12444, 12445, 12446,
}


def load(path: Path, default):
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return default


def safe_key(key: str) -> str:
    return key.replace(":", "__")


def parse_rows() -> tuple[list[dict], list[dict]]:
    rows: list[dict] = []
    in_matrix = False
    for line in PIANO.read_text(encoding="utf-8").splitlines():
        if line.startswith("## Matrice delle firme"):
            in_matrix = True
            continue
        if in_matrix and line.startswith("## "):
            break
        if not in_matrix or not line.startswith("| "):
            continue
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if len(cells) < 11 or not cells[0].isdigit():
            continue
        keys = [k.strip().strip("`") for k in cells[3].split(",") if k.strip().strip("`")]
        if not keys:
            continue
        rows.append(
            {
                "index": int(cells[0]),
                "area": cells[1],
                "module": cells[2].strip("`"),
                "keys": keys,
                "title": cells[4].replace("\\|", "|"),
                "status": cells[8],
                "command": cells[7],
                "test": cells[9].strip("`"),
            }
        )
    def p05_row(r: dict) -> bool:
        if r["area"] == "Da classificare" or "fase1a8" in r["test"]:
            return True
        return any(
            key.startswith("mnyob99:") and int(key.split(":")[1]) in P05_ALREADY_WIRED
            for key in r["keys"]
        )

    return (
        [r for r in rows if p05_row(r)],
        [r for r in rows if r["area"] == "Procedure guidate"],
    )


def keyed_by_id(templates: list[dict]) -> dict[str, dict]:
    return {f"{t['module']}:{t['id']}": t for t in templates}


def has_original_capture(key: str) -> dict | None:
    path = ROOT / "screenshots" / "ref" / safe_key(key) / "state.json"
    if not path.is_file():
        return None
    state = load(path, {})
    if state.get("source") == "original" and state.get("capture_status") == "captured":
        return {
            "path": str(path.relative_to(ROOT)).replace("\\", "/"),
            "command": state.get("command", ""),
            "title": state.get("title", ""),
        }
    return None


def evidence_for(key: str, ev: dict) -> dict:
    entry = ev.get(key, {})
    status = entry.get("link_status", "senza_evidenza")
    orig = entry.get("original") or {}
    return {
        "link_status": status,
        "resource": entry.get("resource"),
        "original": orig,
        "proof": entry.get("proof"),
        "reason": entry.get("reason", ""),
    }


def classify_area(row: dict, templates: dict[str, dict]) -> str:
    first = row["keys"][0]
    if first in EXPLICIT:
        return EXPLICIT[first]
    for key in row["keys"]:
        if key in EXPLICIT:
            return EXPLICIT[key]
    if any(int(key.split(":")[1]) in RIGHE_COLONNE for key in row["keys"] if key.startswith("mnyob99:")):
        return "Rendiconti e stampa"
    # 240xx/280xx senza titolo sono passi delle procedure guidate di
    # transazione/pagamento: il template e i controlli sono la prova, non il
    # titolo generico.
    if all(key.startswith("mnyob99:") and int(key.split(":")[1]) in (24004, 24006, 24007, 24016, 24025, 24008, 24009, 24011, 24018, 24017, 24020, 24023, 24024) for key in row["keys"]):
        return "Conti e registro"
    raise SystemExit(f"area non classificata per {first} ({row['title']!r})")


def classification_kind(ev: dict) -> str:
    status = ev["link_status"]
    if status == "risolto_handler":
        return "handler_risolto"
    if status == "candidato_handler":
        return "handler_candidato"
    if status == "risolto_risorsa":
        return "solo_template"
    return "senza_evidenza"


def build() -> dict:
    unclassified, wizards = parse_rows()
    templates = keyed_by_id(load(DIALOGS, {}).get("templates", []))
    ev = {e["key"]: e for e in load(EVIDENCE, {}).get("entries", [])}
    records = []
    for row in unclassified:
        first = row["keys"][0]
        record_ev = evidence_for(first, ev)
        capture = None
        for key in row["keys"]:
            capture = has_original_capture(key)
            if capture:
                break
        area = classify_area(row, templates)
        kind = "cattura_originale" if capture else classification_kind(record_ev)
        records.append(
            {
                "scope": "da_classificare",
                "keys": row["keys"],
                "module": row["module"],
                "title": row["title"],
                "area": area,
                "path": capture["command"] if capture else row["command"],
                "path_source": "originale" if capture else "catalogo",
                "classification": kind,
                "evidence": record_ev,
                "original_capture": capture,
                "status": "classificata_non_verificata" if not capture else "classificata_verificata",
            }
        )
    for row in wizards:
        records.append(
            {
                "scope": "procedura_guidata",
                "keys": row["keys"],
                "module": row["module"],
                "title": row["title"],
                "area": "Procedure guidate",
                "path": "1A.7: fase1a7::open_fase1a7",
                "path_source": "fase1a7",
                "classification": "wizard_1a7",
                "evidence": {
                    "source": "src/ui/shell/fase1a7.rs",
                    "test": FASE17_TEST,
                    "status": row["status"],
                },
                "original_capture": None,
                "status": "classificata_verificata" if row["status"] == "cablate" else "classificata_non_verificata",
            }
        )
    counts = {
        "da_classificare": len(unclassified),
        "procedure_guidata": len(wizards),
        "classificate": len(records),
        "con_cattura_originale": sum(1 for r in records if r["original_capture"]),
        "handler_risolto": sum(1 for r in records if r["classification"] == "handler_risolto"),
        "handler_candidato": sum(1 for r in records if r["classification"] == "handler_candidato"),
        "solo_template": sum(1 for r in records if r["classification"] == "solo_template"),
        "senza_evidenza": sum(1 for r in records if r["classification"] == "senza_evidenza"),
        "wizard_1a7": sum(1 for r in records if r["classification"] == "wizard_1a7"),
    }
    return {
        "schema": SCHEMA,
        "generated": datetime.now(timezone.utc).isoformat(timespec="seconds"),
        "sources": {
            "matrix": "PIANO_1_1.md",
            "templates": "assets/dialogs.json",
            "evidence": "tools/dialog_evidence.json",
            "fase1a7": "src/ui/shell/fase1a7.rs",
        },
        "counts": counts,
        "records": records,
    }


def update_overrides(data: dict) -> int:
    overrides = load(OVERRIDES, {})
    changed = 0
    for record in data["records"]:
        for key in record["keys"]:
            if not key.startswith(("mnyob99:", "mnyagent:")):
                continue
            old = overrides.get(key, {})
            # 1A.7 è già chiuso: la classificazione delle sue 74 pagine vive
            # nell'artefatto P0.5 e non aggiunge metadati agli override del
            # lotto validato.
            if record["scope"] == "procedura_guidata":
                continue
            new = dict(old)
            new["area"] = record["area"]
            new["classificazione"] = {
                "tipo": record["classification"],
                "esito": record["status"],
                "prova": record["evidence"].get("proof") or record["path"],
            }
            new.setdefault("comando", record["path"])
            if new != old:
                overrides[key] = new
                changed += 1
    OVERRIDES.write_text(json.dumps(overrides, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    return changed


def render_markdown(data: dict) -> str:
    c = data["counts"]
    lines = [
        "# P0.5 — Classificazione delle firme",
        "",
        "Generato da `tools/classify_phase0.py` dai template RT_DIALOG, dal corpus",
        "dei costruttori/DoModal, dalle catture originali e dal percorso 1A.7.",
        "Le firme `solo_template` sono classificate per area ma **non** sono",
        "dichiarate verificate contro l'originale.",
        "",
        "| Esito | Firme |",
        "|---|---:|",
        f"| Da classificare | {c['da_classificare']} |",
        f"| Procedure guidate | {c['procedure_guidata']} |",
        f"| Classificate totali | {c['classificate']} |",
        f"| Con cattura originale | {c['con_cattura_originale']} |",
        f"| Handler risolto | {c['handler_risolto']} |",
        f"| Handler candidato | {c['handler_candidato']} |",
        f"| Solo template (non verificato) | {c['solo_template']} |",
        f"| Senza evidenza | {c['senza_evidenza']} |",
        f"| Wizard 1A.7 | {c['wizard_1a7']} |",
        "",
        "## Firme «Da classificare»",
        "",
        "| # | Chiavi | Area | Classificazione | Percorso |",
        "|---:|---|---|---|---|",
    ]
    n = 0
    for r in data["records"]:
        if r["scope"] != "da_classificare":
            continue
        n += 1
        keys = ", ".join(f"`{k}`" for k in r["keys"])
        path = r["path"].replace("|", "\\|")
        lines.append(
            f"| {n} | {keys} | {r['area']} | {r['classification']} | {path} |"
        )
    lines += [
        "",
        "## Pagine di procedura guidata",
        "",
        f"Le {c['procedure_guidata']} pagine sono classificate `Procedure guidate`;",
        f"la prova è `src/ui/shell/fase1a7.rs` e il test `{FASE17_TEST}`.",
        "",
    ]
    return "\n".join(lines)


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--check", action="store_true", help="non riscrive, confronta gli artefatti")
    args = ap.parse_args()
    data = build()
    json_text = json.dumps(data, indent=2, ensure_ascii=False) + "\n"
    md_text = render_markdown(data)
    json_path = OUT / "classificazione.json"
    md_path = OUT / "CLASSIFICAZIONE.md"
    if args.check:
        current_md = md_path.read_text(encoding="utf-8") if md_path.is_file() else ""
        current = load(json_path, {}) if json_path.is_file() else {}
        expected = dict(data)
        current.pop("generated", None)
        expected.pop("generated", None)
        if current != expected or current_md != md_text:
            print("P0.5 non aggiornato: eseguire tools/classify_phase0.py", file=sys.stderr)
            return 1
        print(f"P0.5 aggiornato: {data['counts']['classificate']} firme")
        return 0
    OUT.mkdir(parents=True, exist_ok=True)
    json_path.write_text(json_text, encoding="utf-8", newline="\n")
    md_path.write_text(md_text, encoding="utf-8", newline="\n")
    changed = update_overrides(data)
    print(f"scritto {json_path.relative_to(ROOT)}")
    print(f"scritto {md_path.relative_to(ROOT)}")
    print("override aggiornati:", changed)
    print("conteggi:", data["counts"])
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
