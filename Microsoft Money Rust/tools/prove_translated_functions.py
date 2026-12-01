#!/usr/bin/env python3
"""Genera le prove originale↔replica per le funzioni tradotte osservabili.

L'originale viene letto da `inv7.ocx` con `tools/inv7_oracle.exe` a 32 bit:
non è un valore ricavato dal decompilato. La replica viene letta dal binario
Rust `translated_probe`, che chiama esattamente i wrapper di
`src/translated/api.rs` usati dal prodotto.

Uso:
    python tools/prove_translated_functions.py
    python tools/prove_translated_functions.py --check

`--check` non rigenera: verifica che ogni prova esistente sia completa e che
ogni funzione abbia almeno un call site nel prodotto.
"""
from __future__ import annotations

import argparse
import json
import subprocess
import sys
from datetime import datetime, timezone
from pathlib import Path

from translated_proofs import (
    DLL,
    FUNCTIONS,
    ORACLE,
    ORACLE_SOURCE,
    PROBE,
    PROOF_DIR,
    ROOT,
    call_sites,
    load_proofs,
    sha256,
    summary,
)

CARGO = ["cargo", "+stable-x86_64-pc-windows-gnu"]


def build_probe() -> None:
    print("compilo translated_probe…")
    subprocess.run(
        [*CARGO, "build", "--bin", "translated_probe"],
        cwd=ROOT,
        check=True,
    )


def build_oracle() -> None:
    if ORACLE.is_file() and ORACLE.stat().st_mtime >= ORACLE_SOURCE.stat().st_mtime:
        return
    batch = ROOT / "tools" / "build_inv7_oracle.bat"
    print("compilo inv7_oracle (32 bit)…")
    subprocess.run(["cmd", "/c", str(batch)], cwd=ROOT, check=True)
    if not ORACLE.is_file():
        raise SystemExit("oracolo non prodotto: verificare Visual Studio e vcvars32.bat")


def oracle_args(function: dict, case: dict) -> list[int]:
    signature = function["signature"]
    if signature == "i1":
        return [case["year"] if "year" in case else case["id"]]
    if signature == "i3":
        if "month" in case and "day" not in case:
            # `_WDaysInMonth` è una cdecl a due argomenti: il terzo è ignorato.
            return [case["month"], case["year"], 0]
        if "year" in case and "month" in case:
            return [case["year"], case["month"], case["day"]]
        return [case["value"], case["min"], case["max"]]
    if signature == "ch":
        return [case["char"]]
    if signature == "d2":
        return [case["initial"], case["final"]]
    raise SystemExit(f"firma non gestita: {signature}")


def run(command: list[str]) -> str:
    result = subprocess.run(command, cwd=ROOT, capture_output=True, text=True)
    if result.returncode != 0:
        return f"ERRORE({result.returncode}): {result.stderr.strip() or result.stdout.strip()}"
    return result.stdout.strip()


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()

    if args.check:
        report = summary()
        print(json.dumps(report, indent=2, ensure_ascii=False))
        incomplete = [row for row in report["rows"] if not row["proof_ok"]]
        unlinked = [row for row in report["rows"] if not row["linked"]]
        return 1 if incomplete or unlinked else 0

    if not DLL.is_file():
        raise SystemExit(f"originale assente: {DLL}")
    build_oracle()
    build_probe()

    PROOF_DIR.mkdir(parents=True, exist_ok=True)
    generated = datetime.now(timezone.utc).isoformat(timespec="seconds")
    dll_hash = sha256(DLL)
    oracle_hash = sha256(ORACLE)
    rows = []
    failures = []
    for function in FUNCTIONS:
        name = function["function"]
        signature = function["signature"]
        cases = []
        for index, case in enumerate(function["cases"]):
            values = oracle_args(function, case)
            original = run([str(ORACLE), str(DLL), function["address"], signature, *map(str, values)])
            replica = run([str(PROBE), name, *map(str, values)])
            equal = original == replica and not original.startswith("ERRORE")
            cases.append({
                "case": index,
                "input": case,
                "original_output": original,
                "replica_output": replica,
                "equal": equal,
            })
            if not equal:
                failures.append({"function": name, "case": index, "original": original, "replica": replica})
        sites = call_sites(name)
        proof = {
            "schema": "money/translated-equivalence/v1",
            "generated": generated,
            "module": "inv7",
            "original_address": function["address"],
            "function": name,
            "signature": signature,
            "original_dll": str(DLL),
            "original_dll_sha256": dll_hash,
            "oracle": str(ORACLE.relative_to(ROOT)),
            "oracle_sha256": oracle_hash,
            "replica_source": "src/translated/api.rs",
            "replica_probe": str(PROBE.relative_to(ROOT)),
            "call_sites": sites,
            "linked": bool(sites),
            "cases": cases,
            "summary": {
                "cases": len(cases),
                "equal": sum(1 for case in cases if case["equal"]),
                "all_equal": all(case["equal"] for case in cases),
                "has_call_site": bool(sites),
            },
        }
        path = PROOF_DIR / f"inv7__{function['address']}__{name}.json"
        path.write_text(json.dumps(proof, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
        rows.append({
            "function": name,
            "address": function["address"],
            "file": path.relative_to(ROOT).as_posix(),
            "cases": len(cases),
            "equal": proof["summary"]["equal"],
            "linked": proof["linked"],
            "call_sites": sites,
        })
        print(f"{name:28} {proof['summary']['equal']}/{len(cases)} casi, {len(sites)} call site")

    index = {
        "schema": "money/translated-equivalence-index/v1",
        "generated": generated,
        "original_dll": str(DLL),
        "original_dll_sha256": dll_hash,
        "oracle": str(ORACLE.relative_to(ROOT)),
        "oracle_sha256": oracle_hash,
        "rows": rows,
        "totals": {
            "functions": len(rows),
            "cases": sum(row["cases"] for row in rows),
            "equal": sum(row["equal"] for row in rows),
            "linked": sum(1 for row in rows if row["linked"]),
        },
    }
    (PROOF_DIR / "index.json").write_text(
        json.dumps(index, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
    )
    print(json.dumps(index["totals"], ensure_ascii=False))
    if failures:
        print("Differenze originale/replica:", json.dumps(failures, indent=2, ensure_ascii=False), file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
