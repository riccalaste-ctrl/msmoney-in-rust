#!/usr/bin/env python3
"""Stato reale della verifica semantica P-Code.

Non promuove nulla: separa tre livelli che il catalogo non deve confondere:
  * runtime-linked: la funzione è servita dal prodotto (130.551);
  * oracle-proven: esiste una prova originale↔replica (12 inv7);
  * differential-tested: esiste un confronto differenziale eseguito ma non
    ancora una prova di equivalenza per tutti i rami (100 mnyob99).

Il file prodotto è la base per i prossimi lotti; `INTEGRATED` resta riservato
alle funzioni con prova di equivalenza, non al solo collegamento runtime.
"""
from __future__ import annotations

import json
from collections import Counter
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CATALOG = ROOT / "audit" / "translation" / "PCODE_CATALOG.json"
COMPLETED = ROOT / "audit" / "translation" / "COMPLETED.json"
PROOFS = ROOT / "proofs" / "translated" / "index.json"
SEMANTIC = ROOT / "corpus" / "pcode_bench" / "semantic100" / "report.json"
POOL = ROOT / "corpus" / "pcode_bench" / "semantic100" / "pool.json"
OUT = ROOT / "audit" / "translation" / "PCODE_SEMANTIC_STATUS.json"
OUT_MD = ROOT / "audit" / "translation" / "PCODE_SEMANTIC_STATUS.md"


def now() -> str:
    return datetime.now(timezone.utc).isoformat(timespec="seconds")


def load(path: Path) -> dict:
    return json.loads(path.read_text(encoding="utf-8"))


def main() -> int:
    catalog = load(CATALOG)
    completed = load(COMPLETED)
    by_key = {row["key"]: row for row in catalog.get("functions", [])}
    by_addr = {row["address"].lower(): row for row in catalog.get("functions", [])}
    linked = {
        key for key, row in completed.get("functions", {}).items()
        if row.get("integration") == "linked_in_crate"
    }

    oracle_rows = []
    if PROOFS.is_file():
        proof_index = load(PROOFS)
        for row in proof_index.get("rows", []):
            if not row.get("linked") or row.get("equal") != row.get("cases"):
                continue
            catalog_row = by_addr.get(str(row.get("address", "")).lower())
            if not catalog_row:
                continue
            oracle_rows.append({
                "key": catalog_row["key"],
                "module": catalog_row["module"],
                "address": catalog_row["address"],
                "cases": row.get("cases", 0),
                "proof": row.get("file"),
            })

    differential_rows = []
    if SEMANTIC.is_file():
        report = load(SEMANTIC)
        for entry in report.get("selected_entries", []):
            catalog_row = by_addr.get(str(entry).lower())
            if not catalog_row:
                continue
            differential_rows.append({
                "key": catalog_row["key"],
                "module": catalog_row["module"],
                "address": catalog_row["address"],
            })

    pool = load(POOL) if POOL.is_file() else {}
    eligible = int(pool.get("eligible", 0))
    by_module = Counter(row["module"] for row in differential_rows)

    data = {
        "schema": "money-pcode-semantic-status/v1",
        "generated": now(),
        "lifecycle_rule": "INTEGRATED richiede prova di equivalenza; linked_in_crate non basta",
        "runtime": {
            "compiles": catalog.get("totals", {}).get("compiles"),
            "linked_in_crate": len(linked),
            "not_in_product": catalog.get("totals", {}).get("integration_not_in_product"),
        },
        "semantic": {
            "oracle_proven": len(oracle_rows),
            "differential_tested": len(differential_rows),
            "differential_candidates_simple": eligible,
            "remaining_compiled": catalog.get("totals", {}).get("compiles", 0) - len(oracle_rows),
            "unsupported": catalog.get("totals", {}).get("unsupported"),
        },
        "differential_by_module": dict(sorted(by_module.items())),
        "oracle_rows": sorted(oracle_rows, key=lambda row: row["key"]),
        "differential_rows": sorted(differential_rows, key=lambda row: row["key"]),
        "next_batches": [
            {
                "batch": 1,
                "scope": "mnyob99 simple no-control functions",
                "available": eligible,
                "tested": len(differential_rows),
                "gate": "extend semantic hundred to every eligible function; compare registers/memory/sections",
            },
            {
                "batch": 2,
                "scope": "control flow and calls",
                "available": None,
                "gate": "target resolution, import stubs, branch coverage",
            },
            {
                "batch": 3,
                "scope": "remaining 313 batches",
                "available": None,
                "gate": "per-module PE image and oracle harness",
            },
        ],
        "not_claimed": [
            "Le 130.551 funzioni non sono tutte equivalenti all'originale.",
            "Le 100 funzioni mnyob99 hanno un confronto differenziale, non una prova di tutti i rami.",
            "Le 22 pagine UI non sono state toccate in questo lotto.",
        ],
    }
    OUT.write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    lines = [
        "# Stato semantico P-Code",
        "",
        f"Generato: `{data['generated']}`",
        "",
        "| Livello | Conteggio |",
        "|---|---:|",
        f"| Compilate | {data['runtime']['compiles']} |",
        f"| Collegate al prodotto | {data['runtime']['linked_in_crate']} |",
        f"| Con prova oracle | {data['semantic']['oracle_proven']} |",
        f"| Con confronto differenziale | {data['semantic']['differential_tested']} |",
        f"| Candidati semplici mnyob99 | {data['semantic']['differential_candidates_simple']} |",
        f"| Unsupported | {data['semantic']['unsupported']} |",
        "",
        "`linked_in_crate` significa che la funzione è eseguibile dal prodotto.",
        "`INTEGRATED` resta riservato a una prova di equivalenza: il collegamento",
        "runtime da solo non viene promosso.",
        "",
        "## Prossimo lotto",
        "",
        "1. estendere il confronto differenziale mnyob99 da 100 a tutti i 2.176",
        "   candidati semplici, con registri, stack, heap e hash delle sezioni;",
        "2. aggiungere controllo di flusso e chiamate con risoluzione dei target;",
        "3. replicare il modello sui restanti 313 batch;",
        "4. solo dopo, promuovere `EQUIVALENT`/`INTEGRATED` con prove per gruppo.",
        "",
        "## Non dichiarato",
        "",
        *[f"- {item}" for item in data["not_claimed"]],
        "",
    ]
    OUT_MD.write_text("\n".join(lines), encoding="utf-8")
    print(json.dumps({
        "runtime_linked": data["runtime"]["linked_in_crate"],
        "oracle_proven": data["semantic"]["oracle_proven"],
        "differential_tested": data["semantic"]["differential_tested"],
        "candidates_simple": data["semantic"]["differential_candidates_simple"],
        "unsupported": data["semantic"]["unsupported"],
        "out": str(OUT.relative_to(ROOT)),
    }, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
