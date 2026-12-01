#!/usr/bin/env python3
"""Rigenera la contabilità delle funzioni tradotte.

Un solo comando produce:
  * `TRANSLATED_ACCOUNTING.md` — totali e tabella per funzione;
  * `COPERTURA_100.json` / `.md` — inventario con prove e call site;
  * `BATCH_LEDGER.json` / `.md` — ledger con conteggio delle prove.

La distinzione è esplicita: una funzione è `provata_collegata` solo se esiste
un caso originale↔replica in `proofs/translated/` e almeno un call site in
`src/` fuori dalla facade. `cargo check` o un commento nel decompilato non
contano come prova di equivalenza.

Uso:
    python tools/translated_accounting.py
    python tools/translated_accounting.py --skip-proofs   # usa le prove esistenti
"""
from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
from datetime import datetime, timezone
from pathlib import Path

from translated_proofs import ROOT, load_proofs, summary

OVERRIDES = ROOT / "tools" / "functions_overrides.json"
SRC = ROOT / "src" / "translated"
OUT = ROOT / "TRANSLATED_ACCOUNTING.md"


def run(script: str, *args: str) -> None:
    print(f"eseguo {script} {' '.join(args)}".rstrip())
    subprocess.run([sys.executable, str(ROOT / "tools" / script), *args], cwd=ROOT, check=True)


def definitions() -> tuple[int, int, int]:
    files = list(SRC.rglob("*.rs"))
    total = public = 0
    for path in files:
        for line in path.read_text(encoding="utf-8", errors="replace").splitlines():
            stripped = line.strip()
            if re.match(r"^(pub(\([^)]*\))?\s+)?(unsafe\s+)?fn\s+", stripped):
                total += 1
            if re.match(r"^pub(\([^)]*\))?\s+(unsafe\s+)?fn\s+", stripped):
                public += 1
    return len(files), total, public


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--skip-proofs", action="store_true", help="non ricompila la sonda né rigenera le prove")
    args = parser.parse_args()

    if not args.skip_proofs:
        run("prove_translated_functions.py")
    proof_report = summary()
    if proof_report["proven"] == 0:
        print("nessuna prova di equivalenza: eseguire tools/prove_translated_functions.py", file=sys.stderr)
        return 1

    overrides = json.loads(OVERRIDES.read_text(encoding="utf-8"))
    accepted = {key: value for key, value in overrides.items() if value.get("stato") == "compila"}
    by_address = {
        match.group(1).lower(): (key, value)
        for key, value in accepted.items()
        if (match := re.search(r"fn_([0-9a-fA-F]{8})", str(value.get("rust") or "")))
    }
    by_name: dict[str, list[str]] = {}
    for key, value in accepted.items():
        name = str(value.get("rust") or "").rsplit("::", 1)[-1]
        by_name.setdefault(name, []).append(key)

    def keys_for(row: dict) -> set[str]:
        address = str(row.get("address") or "").lower()
        if address in by_address:
            return {by_address[address][0]}
        return set(by_name.get(row["function"], []))

    proven_keys = {
        key
        for row in proof_report["rows"]
        if row["proof_ok"]
        for key in keys_for(row)
    }
    proven_and_linked = {
        key
        for row in proof_report["rows"]
        if row["proof_ok"] and row["linked"]
        for key in keys_for(row)
    }
    files, total_defs, public_defs = definitions()
    without_equivalence = len(accepted) - len(proven_keys)

    rows = []
    for row in proof_report["rows"]:
        key = ", ".join(sorted(keys_for(row)))
        sites = row["call_sites"]
        rows.append(
            "| `{function}` | `{address}` | `{key}` | {cases}/{equal} | {sites} | `{file}` | {status} |".format(
                function=row["function"],
                address=row["address"],
                key=key,
                cases=row["cases"],
                equal=row["equal"],
                sites=", ".join(f"`{site['path']}:{site['line']}`" for site in sites) or "—",
                file=row["file"],
                status="provata + collegata" if row["linked"] and row["proof_ok"] else "da completare",
            )
        )

    generated = datetime.now(timezone.utc).isoformat(timespec="seconds")
    lines = [
        "# Riconciliazione funzioni tradotte",
        "",
        f"Generato da `tools/translated_accounting.py` il {generated}. "
        "I numeri vengono dal codice, da `tools/functions_overrides.json` e dai file "
        "di prova in `proofs/translated/`; nessun valore è scritto a mano.",
        "",
        "## Totali",
        "",
        "| Misura | Valore | Fonte |",
        "|---|---:|---|",
        f"| File Rust tradotti | {files} | `src/translated/**/*.rs` |",
        f"| Definizioni `fn` | {total_defs} | scansione delle righe `fn` |",
        f"| Definizioni `pub fn` | {public_defs} | scansione delle righe `pub fn` |",
        f"| Voci in matrice | {len(overrides)} | `functions_overrides.json` |",
        f"| Accettate (`compila`) | {len(accepted)} | stato della matrice |",
        f"| **Con prova di equivalenza** | **{len(proven_keys)}** | `proofs/translated/*.json` |",
        f"| **Provate e collegate** | **{len(proven_and_linked)}** | prova + call site nel prodotto |",
        f"| Collegate con prova | {len(proven_and_linked)} | prove + call site |",
        f"| **Accettate senza prova** | **{without_equivalence}** | differenza misurata |",
        "",
        "## Funzioni con prova originale↔replica",
        "",
        "| Funzione | Indirizzo | Voce matrice | Casi | Call site | File di prova | Stato |",
        "|---|---|---|---:|---|---|---|",
        *rows,
        "",
        "## Come si legge la tabella",
        "",
        "- `casi` è il numero di input confrontati; `equal` è il numero di output identici.",
        "- L'output originale è letto da `inv7.ocx` con `tools/inv7_oracle.exe`, non dal decompilato.",
        "- L'output replica è letto da `translated_probe`, che chiama i wrapper di `src/translated/api.rs`.",
        "- Un call site è tale solo se la chiamata parte da `src/` fuori da `src/translated/` e da `src/bin/translated_probe.rs`.",
        "",
        "## Funzioni accettate senza prova",
        "",
        f"Le altre **{without_equivalence}** voci `compila` non hanno ancora un file con "
        "input, output originale, output replica ed esito. Non vengono conteggiate come "
        "implementate: la matrice le accetta perché il corpo Rust compila, non perché "
        "sia stata dimostrata l'equivalenza. Il ledger dei batch riporta per ogni batch "
        "quante prove esistono e quante sono collegate.",
        "",
        "## Perché “130 mila” non compare",
        "",
        "Il corpus P-Code contiene 130.629 righe in 314 batch, ma nel repository non ci "
        "sono 130.000 corpi Rust. Le definizioni misurabili sono quelle della tabella; "
        "il numero del corpus non viene usato come copertura del prodotto.",
        "",
        "## Limiti tecnici registrati",
        "",
        "- Le funzioni con stato `compila` ma senza file in `proofs/translated/` restano "
        "senza prova di equivalenza; non basta un `cargo check`.",
        "- L'oracolo copre le funzioni leaf pure richiamabili senza stato globale. "
        "Funzioni che richiedono inizializzazione COM o oggetti `State` non sono "
        "state dichiarate provate.",
        "- Le voci di dialogo senza cattura originale restano `non_catturata`; il loro "
        "legame è registrato come `risolto_handler` o `risolto_risorsa` con "
        "l'evidenza PE/xref, e non viene inventata una funzione di apertura.",
        "",
    ]
    OUT.write_text("\n".join(lines), encoding="utf-8", newline="\n")

    # L'evidenza PE/xref è la fonte del legame template → handler; va
    # rigenerata prima degli inventari che la consumano.
    run("extract_dialog_evidence.py")
    run("build_batch_ledger.py")
    run("build_coverage_100.py")
    # Arricchisce l'inventario con il dettaglio delle 14 firme catturate,
    # lasciando intatte le 527 voci e le prove già scritte.
    if (ROOT / "screenshots" / "replica" / "record_manifest.json").is_file():
        run("dialog_reports.py")
    run("build_ui_crosswalk.py")

    print(json.dumps({
        "accepted": len(accepted),
        "proven": len(proven_keys),
        "proven_and_linked": len(proven_and_linked),
        "without_equivalence": without_equivalence,
        "accounting": str(OUT.relative_to(ROOT)),
    }, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
