#!/usr/bin/env python3
"""derive_dialog_states.py — mappa firma -> template dal testo UIA originale.

Per ogni firma con un albero UIA reale confronta i nomi visibili con i testi
dei controlli del catalogo. La firma con più testo in comune vince; a parità
resta il template con lo stesso id. Le firme senza albero non ricevono una
mappatura inventata: restano `no_evidence`, con il motivo e il percorso atteso.
"""
from __future__ import annotations

import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TEMPLATES = ROOT / "assets" / "dialogs.json"
INDEX = ROOT / "screenshots" / "ref" / "recordings_index.json"
OUT = ROOT / "tools" / "dialog_states.json"


def clean(text: str) -> str:
    text = re.sub(r"\{\{[^}]*\}\}", " ", text or "")
    text = text.replace("&", "").replace("\u2026", "...")
    return " ".join(text.split()).casefold()


def names(tree: dict) -> list[str]:
    rows = tree.get("elements") or tree.get("fallback", {}).get("elements") or []
    return [clean(row.get("name", "")) for row in rows if len(clean(row.get("name", ""))) >= 4]


def main() -> int:
    templates = json.loads(TEMPLATES.read_text(encoding="utf-8"))["templates"]
    entries = json.loads(INDEX.read_text(encoding="utf-8"))["entries"]
    by_module: dict[str, list[dict]] = {}
    for template in templates:
        by_module.setdefault(str(template.get("module")), []).append(template)

    states = []
    for entry in entries:
        key = str(entry.get("key", ""))
        module, _, ident = key.partition(":")
        safe = entry.get("safe_key") or key.replace(":", "__")
        folder = ROOT / "screenshots" / "ref" / safe
        tree_path = folder / "tree.json"
        tree = {}
        if tree_path.is_file():
            tree = json.loads(tree_path.read_text(encoding="utf-8"))
        visible = names(tree)
        candidates = by_module.get(module, [])
        if not visible:
            states.append({
                "key": key,
                "module": module,
                "source_id": int(ident) if ident.isdigit() else None,
                "target_id": int(ident) if ident.isdigit() else None,
                "status": "no_evidence",
                "method": "nessun albero UIA",
                "evidence": str(tree_path.relative_to(ROOT)),
                "reason": "La firma non è raggiungibile: manca l'albero UIA e quindi lo stato mostrato dall'originale.",
            })
            continue
        best = None
        for template in candidates:
            score = 0
            hits = []
            for control in template.get("controls", []):
                text = clean(control.get("text", ""))
                if len(text) < 4:
                    continue
                for name in visible:
                    if name == text:
                        # I titoli/etichette brevi identificano il passo; un
                        # paragrafo lungo non deve dominare solo per lunghezza.
                        score += 100 + min(len(text), 40)
                        hits.append(name)
                        break
                    if len(name) >= 8 and (name in text or text in name):
                        score += min(len(name), 40)
                        hits.append(name)
                        break
            if score and (best is None or score > best[0]):
                best = (score, template, hits)
        if best is None:
            states.append({
                "key": key,
                "module": module,
                "source_id": int(ident) if ident.isdigit() else None,
                "target_id": int(ident) if ident.isdigit() else None,
                "status": "no_match",
                "method": "testo UIA non riconosciuto",
                "evidence": str(tree_path.relative_to(ROOT)),
                "reason": "L'albero esiste ma nessun template del modulo contiene i testi visibili.",
            })
            continue
        score, template, hits = best
        states.append({
            "key": key,
            "module": module,
            "source_id": int(ident) if ident.isdigit() else None,
            "target_id": int(template.get("id")),
            "status": "mapped",
            "method": "UIA text match",
            "score": score,
            "matched": sorted(set(hits))[:8],
            "evidence": str(tree_path.relative_to(ROOT)),
            "template_title": template.get("title", ""),
        })

    OUT.write_text(json.dumps({
        "schema": "money-dialog-states/v1",
        "source": str(INDEX.relative_to(ROOT)),
        "templates": str(TEMPLATES.relative_to(ROOT)),
        "states": states,
        "counts": {
            "total": len(states),
            "mapped": sum(1 for row in states if row["status"] == "mapped"),
            "no_evidence": sum(1 for row in states if row["status"] == "no_evidence"),
            "no_match": sum(1 for row in states if row["status"] == "no_match"),
            "changed": sum(1 for row in states if row["status"] == "mapped" and row["target_id"] != row["source_id"]),
        },
    }, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(json.dumps(json.loads(OUT.read_text(encoding="utf-8")).get("counts"), ensure_ascii=False))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
