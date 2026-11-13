#!/usr/bin/env python3
"""Genera la matrice delle funzioni 1:1 dal corpus Ghidra.

Uso:
    python tools/functions_matrix.py

Legge corpus/binaries.json e corpus/functions/*.jsonl, applica gli stati di
tools/functions_overrides.json e scrive:
  - FUNZIONI_1_1.md            (dashboard, non si modifica a mano)
  - corpus/functions_index.csv (una riga per unita')
  - corpus/functions_index.json (riepilogo per gli altri strumenti)

Obiettivo dichiarato in COVERAGE.md: 111.343 funzioni su 92 binari.
La matrice misura solo i binari presenti nel corpus: la copertura e' sempre
esplicita, mai dedotta.
"""
from __future__ import annotations

import csv
import json
import sys
from datetime import date
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CORPUS = ROOT / "corpus"
FUNCTIONS = CORPUS / "functions"
OVERRIDES = ROOT / "tools" / "functions_overrides.json"
TARGET_FUNCTIONS = 111_343
TARGET_BINARIES = 92
NON_FUNCTION_STATUSES = frozenset({"blocco interno", "label di switch"})


def load_overrides() -> dict:
    if OVERRIDES.exists():
        return json.loads(OVERRIDES.read_text(encoding="utf-8"))
    return {}


def load_rows() -> tuple[list[dict], list[dict]]:
    meta_path = CORPUS / "binaries.json"
    if not meta_path.exists():
        raise SystemExit("corpus/binaries.json assente: esegui prima build_corpus.py")
    meta = json.loads(meta_path.read_text(encoding="utf-8"))
    rows: list[dict] = []
    modules: list[dict] = []
    for module, info in sorted(meta.items()):
        source = FUNCTIONS / f"{module}.jsonl"
        if not source.exists():
            continue
        stats = {"module": module, **{k: info.get(k, 0) for k in
                 ("functions", "with_body", "thunks", "external", "decompiled", "bytes")}}
        for line in source.open(encoding="utf-8"):
            if not line.strip():
                continue
            row = json.loads(line)
            row.setdefault("module", module)
            rows.append(row)
        modules.append(stats)
    return rows, modules


def state_for(row: dict, overrides: dict) -> tuple[str, str, str]:
    key = f"{row['module']}:{row['address']}"
    override = overrides.get(key, {})
    if override.get("stato"):
        return (override["stato"], override.get("rust", ""), override.get("prova", ""))
    if row.get("external"):
        return ("esterno", "", "import: nessun corpo da tradurre")
    if row.get("thunk"):
        return ("thunk", "", "rimbalzo: si traduce la destinazione")
    return ("da tradurre", "", "")


def write_csv(rows: list[dict], overrides: dict) -> dict:
    out = CORPUS / "functions_index.csv"
    out.parent.mkdir(parents=True, exist_ok=True)
    counts: dict[str, int] = {}
    with out.open("w", encoding="utf-8", newline="") as handle:
        writer = csv.writer(handle)
        writer.writerow([
            "module", "address", "name", "size", "params", "thunk", "external",
            "xrefs", "callees", "decompiled_bytes", "status", "rust", "prova",
        ])
        for row in rows:
            status, rust, proof = state_for(row, overrides)
            counts[status] = counts.get(status, 0) + 1
            code = row.get("decompiled") or ""
            writer.writerow([
                row["module"], row["address"], row.get("name", ""),
                row.get("size", 0), row.get("params", 0),
                int(bool(row.get("thunk"))), int(bool(row.get("external"))),
                row.get("xrefs", 0), ";".join(row.get("callees") or []),
                len(code), status, rust, proof,
            ])
    return counts


def write_summary(
    rows: list[dict], modules: list[dict], counts: dict, overrides: dict
) -> dict:
    without_code: list[dict] = []
    non_functions: list[dict] = []
    for row in rows:
        status, _, proof = state_for(row, overrides)
        item = {
            "module": row["module"],
            "address": row["address"],
            "name": row.get("name", ""),
            "size": row.get("size", 0),
        }
        if status in NON_FUNCTION_STATUSES:
            non_functions.append(
                {**item, "classificazione": status, "prova": proof}
            )
        elif not row.get("decompiled") and not row.get("thunk") and not row.get("external"):
            without_code.append(item)

    function_rows = len(rows) - len(non_functions)
    summary = {
        "generated": date.today().isoformat(),
        "target_functions": TARGET_FUNCTIONS,
        "target_binaries": TARGET_BINARIES,
        "measured_binaries": len(modules),
        "measured_rows": len(rows),
        "measured_functions": function_rows,
        "function_rows": function_rows,
        "non_function_rows": len(non_functions),
        "with_body": sum(1 for r in rows if r.get("size", 0) > 0),
        "thunks": sum(1 for r in rows if r.get("thunk")),
        "external": sum(1 for r in rows if r.get("external")),
        "decompiled": sum(1 for r in rows if r.get("decompiled")),
        "without_code": without_code,
        "non_functions": non_functions,
        "states": counts,
        "modules": modules,
    }
    path = CORPUS / "functions_index.json"
    path.write_text(json.dumps(summary, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    return summary


def write_markdown(summary: dict) -> None:
    lines: list[str] = []
    lines.append("# Funzioni 1:1 - matrice")
    lines.append("")
    lines.append(
        f"> Generato da `tools/functions_matrix.py` il {summary['generated']}. "
        "Non si modifica a mano: gli stati vengono da `tools/functions_overrides.json`."
    )
    lines.append("")
    lines.append("## Stato in una riga")
    lines.append("")
    stato = (
        f"Obiettivo dichiarato: **{summary['target_functions']:,} funzioni** su "
        f"{summary['target_binaries']} binari (`COVERAGE.md`). "
        f"Misurate: **{summary['function_rows']:,} funzioni** su "
        f"{summary['measured_binaries']}/{summary['target_binaries']} binari "
        f"({summary['measured_rows']:,} righe di corpus; "
        f"{summary['non_function_rows']:,} non-funzioni)."
    ).replace(",", ".")
    lines.append(stato)
    lines.append("")
    lines.append(
        "La matrice misura solo cio' che e' nel corpus: ogni riga corrisponde "
        "a una funzione esportata o a una non-funzione classificata; nessuna "
        "riga viene inventata."
    )
    lines.append("")
    delta = summary["function_rows"] - summary["target_functions"]
    if delta > 0:
        lines.append(
            f"Il corpus completo supera la stima dichiarata di **{delta:,} funzioni** "
            f"({delta / summary['target_functions']:.1%}); la stima non e' un tetto."
            .replace(",", ".")
        )
    elif delta < 0:
        lines.append(
            f"Residuo dichiarato: **{-delta:,} funzioni** su "
            f"{summary['target_binaries'] - summary['measured_binaries']} binari."
            .replace(",", ".")
        )
    lines.append("")
    lines.append("## Per modulo")
    lines.append("")
    lines.append("| Modulo | Righe | Con corpo | Thunk | Esterne | Decompilate | Byte |")
    lines.append("|---|---:|---:|---:|---:|---:|---:|")
    for info in summary["modules"]:
        lines.append(
            f"| `{info['module']}` | {info['functions']:,} | {info['with_body']:,} | "
            f"{info['thunks']:,} | {info['external']:,} | {info['decompiled']:,} | "
            f"{info['bytes']:,} |"
        )
    if summary["non_function_rows"]:
        lines.append("")
        lines.append(
            "I conteggi per modulo sono righe del corpus e includono le "
            f"{summary['non_function_rows']:,} non-funzioni elencate sotto."
        )
    lines.append("")
    lines.append("## Stati")
    lines.append("")
    lines.append("| Stato | Righe |")
    lines.append("|---|---:|")
    for status, count in sorted(summary["states"].items()):
        lines.append(f"| {status} | {count:,} |")
    lines.append("")
    lines.append("## Funzioni senza C")
    lines.append("")
    if summary.get("without_code"):
        lines.append(
            "Presenti nel corpus ma senza C prodotto dal decompilatore "
            "(timeout o errore del decompilatore):"
        )
        lines.append("")
        lines.append("| Modulo | Indirizzo | Nome | Byte |")
        lines.append("|---|---|---|---:|")
        for item in summary["without_code"]:
            lines.append(
                f"| `{item['module']}` | `{item['address']}` | "
                f"`{item['name']}` | {item['size']:,} |"
            )
    else:
        lines.append("Nessuna.")
    lines.append("")
    if summary.get("non_functions"):
        lines.append("## Non funzioni classificate")
        lines.append("")
        lines.append(
            "Righe del corpus che non sono funzioni autonome e non vanno "
            "tradotte come funzioni Rust:"
        )
        lines.append("")
        lines.append("| Modulo | Indirizzo | Nome | Classificazione | Byte | Prova |")
        lines.append("|---|---|---|---|---:|---|")
        for item in summary["non_functions"]:
            lines.append(
                f"| `{item['module']}` | `{item['address']}` | "
                f"`{item['name']}` | `{item['classificazione']}` | "
                f"{item['size']:,} | {item['prova']} |"
            )
        lines.append("")
    lines.append("## Dove stanno le righe")
    lines.append("")
    lines.append(
        "- `corpus/functions/*.jsonl`: una riga per unita' (funzione o non-funzione "
        "classificata), con il C quando disponibile."
    )
    lines.append(
        "- `corpus/functions_index.csv`: indice piatto senza il C, per filtrare e contare."
    )
    lines.append(
        "- `corpus/functions_index.json`: riepilogo macchina del corpus."
    )
    lines.append("")
    lines.append("## Come si chiude una riga")
    lines.append("")
    chiusura = (
        "`da tradurre` -> `tradotta` quando esiste la funzione Rust annotata con "
        "l'indirizzo; `compila` quando il lotto passa `cargo check`; "
        "`equivalenza provata` quando la Fase 2C porta la prova. "
        "Ogni cambio di stato si registra in `tools/functions_overrides.json`. "
        "Le righe `blocco interno` e `label di switch` non sono funzioni mancanti: "
        "non hanno ABI autonoma e non si traducono come funzioni Rust."
    ).replace("->", "→")
    lines.append(chiusura)
    lines.append("")

    (ROOT / "FUNZIONI_1_1.md").write_text("\n".join(lines), encoding="utf-8")


def main() -> int:
    rows, modules = load_rows()
    if not rows:
        raise SystemExit("nessuna funzione nel corpus")
    overrides = load_overrides()
    counts = write_csv(rows, overrides)
    summary = write_summary(rows, modules, counts, overrides)
    write_markdown(summary)
    print(
        f"funzioni misurate: {summary['measured_functions']}; "
        f"moduli: {summary['measured_binaries']}/{TARGET_BINARIES}; "
        f"decompilate: {summary['decompiled']}"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
