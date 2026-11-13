#!/usr/bin/env python3
"""Controlla il ledger dei 314 batch e le funzioni accettate.

Uso:
    python tools/check_translated.py
    python tools/check_translated.py --require-hashes

Il controllo è volutamente severo: un batch mancante, un indirizzo fuori dal
ledger, una funzione `compila` senza annotazione o un modulo non registrato
fanno uscire con codice 1.
"""
from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MANIFEST = ROOT / "corpus" / "pcode_bench" / "massive" / "batches" / "manifest.json"
LEDGER = ROOT / "BATCH_LEDGER.json"
OVERRIDES = ROOT / "tools" / "functions_overrides.json"
REGISTRY = ROOT / "src" / "translated" / "registry.rs"
MOD = ROOT / "src" / "translated" / "mod.rs"
SRC = ROOT / "src" / "translated"
ACCEPTED = frozenset({"compila", "tradotta", "equivalenza provata"})


def load(path: Path) -> dict:
    return json.loads(path.read_text(encoding="utf-8"))


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--require-hashes", action="store_true")
    args = parser.parse_args()
    errors: list[str] = []
    warnings: list[str] = []

    manifest = load(MANIFEST)
    ledger = load(LEDGER)
    overrides = load(OVERRIDES)
    batches = ledger["batches"]
    items = manifest["items"]

    manifest_ids = {item["batch"].removesuffix(".jsonl") for item in items}
    ledger_ids = {batch["batch"] for batch in batches}
    if len(batches) != 314:
        errors.append(f"ledger: {len(batches)} batch, attesi 314")
    if len(items) != 314:
        errors.append(f"manifest: {len(items)} batch, attesi 314")
    if manifest_ids != ledger_ids:
        errors.append("id dei batch diversi tra manifest e ledger")

    all_functions: set[tuple[str, str]] = set()
    for batch in batches:
        key = batch["batch"]
        if not batch.get("addresses"):
            errors.append(f"{key}: nessun indirizzo")
        if len(batch["addresses"]) != batch["functions"]:
            errors.append(f"{key}: indirizzi {len(batch['addresses'])}, funzioni {batch['functions']}")
        for address in batch["addresses"]:
            pair = (batch["module"], address)
            if pair in all_functions:
                errors.append(f"{key}: duplicato {batch['module']}:{address}")
            all_functions.add(pair)
        if batch.get("pcode_status") != "compiled":
            errors.append(f"{key}: P-Code non compilato")
        if args.require_hashes and not batch.get("batch_sha256"):
            errors.append(f"{key}: hash del batch assente")

    total_functions = sum(batch["functions"] for batch in batches)
    if total_functions != 130_629:
        errors.append(f"funzioni totali {total_functions}, attese 130.629")
    if len(all_functions) != total_functions:
        errors.append(f"coppie modulo:indirizzo {len(all_functions)}, attese {total_functions}")

    accepted = {
        key: value for key, value in overrides.items()
        if value.get("stato") in ACCEPTED
    }
    ledger_accepted = sum(batch["accepted"] for batch in batches)
    if ledger_accepted != len(accepted):
        errors.append(f"accettate ledger {ledger_accepted}, override {len(accepted)}")
    if ledger_accepted < 2_258:
        errors.append(f"accettate {ledger_accepted}, sotto la baseline 2.258")

    for key, value in accepted.items():
        module, address = key.split(":", 1)
        pair = (module, address)
        if pair not in all_functions:
            errors.append(f"{key}: funzione accettata fuori dal ledger")
            continue
        rust = value.get("rust") or ""
        if not rust.startswith("translated::"):
            errors.append(f"{key}: percorso Rust assente o non valido: {rust!r}")
            continue
        parts = rust.split("::")
        if len(parts) < 3:
            errors.append(f"{key}: percorso Rust troppo corto: {rust}")
            continue
        source_module = parts[1]
        source_path = SRC / f"{source_module}.rs"
        if not source_path.exists():
            errors.append(f"{key}: sorgente assente {source_path.relative_to(ROOT)}")
            continue
        source = source_path.read_text(encoding="utf-8", errors="replace")
        if f"{module}:{address}" not in source:
            errors.append(f"{key}: annotazione assente in {source_path.relative_to(ROOT)}")
        symbol = parts[-1]
        if not re.search(rf"\bfn\s+{re.escape(symbol)}\b", source):
            errors.append(f"{key}: simbolo `fn {symbol}` assente in {source_path.relative_to(ROOT)}")
        if not value.get("prova"):
            errors.append(f"{key}: prova assente")

    registry = REGISTRY.read_text(encoding="utf-8") if REGISTRY.exists() else ""
    registry_rows = len(re.findall(r"^    BatchRecord \{", registry, re.MULTILINE))
    if registry_rows != 314:
        errors.append(f"registry: {registry_rows} righe, attese 314")
    for constant, expected in (
        ("TOTAL_BATCHES", 314),
        ("TOTAL_FUNCTIONS", 130_629),
        ("UNSUPPORTED_FUNCTIONS", 78),
    ):
        match = re.search(rf"pub const {constant}: usize = ([0-9_]+);", registry)
        if not match or int(match.group(1).replace("_", "")) != expected:
            errors.append(f"registry: costante {constant} errata")
    accepted_match = re.search(r"pub const ACCEPTED_FUNCTIONS: usize = ([0-9_]+);", registry)
    if not accepted_match or int(accepted_match.group(1).replace("_", "")) != ledger_accepted:
        errors.append("registry: ACCEPTED_FUNCTIONS diversa dal ledger")

    matrix_path = ROOT / "FUNZIONI_1_1.md"
    matrix = matrix_path.read_text(encoding="utf-8") if matrix_path.exists() else ""
    matrix_compila = re.search(r"^\| compila \| ([0-9,]+) \|$", matrix, re.MULTILINE)
    matrix_tradurre = re.search(r"^\| da tradurre \| ([0-9,]+) \|$", matrix, re.MULTILINE)
    if not matrix_compila or int(matrix_compila.group(1).replace(",", "")) != ledger_accepted:
        errors.append("FUNZIONI_1_1.md: conteggio compila diverso dal ledger")
    expected_tradurre = 130_627 - ledger_accepted
    if not matrix_tradurre or int(matrix_tradurre.group(1).replace(",", "")) != expected_tradurre:
        errors.append("FUNZIONI_1_1.md: conteggio da tradurre diverso dal ledger")

    mod_text = MOD.read_text(encoding="utf-8") if MOD.exists() else ""
    modules = sorted({batch["module"] for batch in batches})
    for module in modules:
        path = SRC / f"{module}.rs"
        if not path.exists():
            errors.append(f"modulo assente: {path.relative_to(ROOT)}")
        if f"pub mod {module};" not in mod_text:
            errors.append(f"modulo non registrato in mod.rs: {module}")

    if not args.require_hashes:
        missing = sum(1 for batch in batches if not batch.get("batch_sha256"))
        if missing:
            warnings.append(f"{missing}/314 batch senza sha256 (usa --hash-batches)")

    for warning in warnings:
        print("AVVISO", warning)
    if errors:
        for error in errors:
            print("ERRORE", error)
        print(f"FALLITO: {len(errors)} errori")
        return 1

    print(json.dumps({
        "ok": True,
        "batches": len(batches),
        "functions": total_functions,
        "accepted": len(accepted),
        "unsupported": sum(batch["unsupported_functions"] for batch in batches),
        "modules": len(modules),
        "hashed_batches": sum(1 for batch in batches if batch.get("batch_sha256")),
        "warnings": len(warnings),
    }, indent=2, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
