#!/usr/bin/env python3
"""Inserisce nei JSONL principali le funzioni recuperate da RetryFunctions.

Legge corpus/functions/retry_*.jsonl, ignora le righe con decompiled=null e
sostituisce il campo decompiled della riga corrispondente (modulo + indirizzo)
nei JSONL del corpus. Poi ricalcola i conteggi di tutti i moduli in
corpus/binaries.json. Non tocca le righe non recuperate.
"""
from __future__ import annotations

import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import build_corpus as bc


def merge_row(retry_row: dict) -> bool:
    code = retry_row.get("decompiled")
    if not code:
        return False
    module = retry_row.get("module")
    address = retry_row.get("address")
    if not module or not address:
        print(f"[merge] riga senza modulo/indirizzo: {retry_row!r}")
        return False
    target = bc.FUNCTIONS / f"{module}.jsonl"
    if not target.exists():
        print(f"[merge] JSONL mancante per {module}: {target}")
        return False

    lines = target.read_text(encoding="utf-8").splitlines()
    for index, line in enumerate(lines):
        if not line.strip():
            continue
        current = json.loads(line)
        if str(current.get("address", "")).lower() != str(address).lower():
            continue
        current["decompiled"] = code
        lines[index] = json.dumps(current, ensure_ascii=False)
        target.write_text("\n".join(lines) + "\n", encoding="utf-8")
        print(f"[merge] {module}:{address} ({len(code)} caratteri di C)")
        return True

    print(f"[merge] {module}:{address} non trovata nel JSONL principale")
    return False


def main() -> int:
    retry_files = sorted(bc.FUNCTIONS.glob("retry_*.jsonl"))
    if not retry_files:
        print("[merge] nessun retry_*.jsonl")
        return 2

    merged = 0
    for retry_path in retry_files:
        for line in retry_path.read_text(encoding="utf-8").splitlines():
            if not line.strip():
                continue
            if merge_row(json.loads(line)):
                merged += 1

    meta = bc.read_meta()
    for module in meta:
        source = bc.FUNCTIONS / f"{module}.jsonl"
        if source.exists():
            meta[module].update(bc.count_jsonl(source))
    bc.write_meta(meta)

    total = sum(int(info.get("decompiled", 0)) for info in meta.values())
    print(f"[merge] funzioni recuperate: {merged}; decompilate totali: {total}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
