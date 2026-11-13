#!/usr/bin/env python3
"""Esegue un retry mirato di decompilazione con Ghidra headless.

Uso:
    python tools/run_retry.py --module mnyob99 --addresses 106f07ce --timeout 600

Richiama analyzeHeadless.bat con una lista di argomenti (niente quoting shell)
e produce corpus/functions/retry_<modulo>.jsonl. Il JSONL principale non viene
toccato: il merge e' un passaggio separato.
"""
from __future__ import annotations

import argparse
import os
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import build_corpus as bc


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--module", required=True)
    parser.add_argument("--addresses", required=True, help="indirizzi separati da virgola")
    parser.add_argument("--timeout", type=int, default=600)
    parser.add_argument("--max-cpu", default="2")
    args = parser.parse_args()

    ghidra = bc.find_ghidra(None)
    bc.check_ghidra(ghidra)
    java_home = bc.find_java(None)
    root, binaries = bc.load_manifest()
    item = next((b for b in binaries if b["module"] == args.module), None)
    if item is None:
        raise SystemExit(f"modulo non nel manifest: {args.module}")
    binary = (root / item["file"]).resolve()
    if not binary.exists():
        raise SystemExit(f"binario mancante: {binary}")

    out = bc.FUNCTIONS / f"retry_{args.module}.jsonl"
    env = os.environ.copy()
    env["JAVA_HOME"] = str(java_home)
    command = [
        str(ghidra / "support" / "analyzeHeadless.bat"),
        str(bc.PROJECTS),
        f"retry_{args.module}",
        "-import", str(binary),
        "-scriptPath", str(bc.SCRIPTS),
        "-postScript", "RetryFunctions.java",
        str(out), args.module, str(args.timeout), args.addresses,
        "-deleteProject",
        "-analysisTimeoutPerFile", "7200",
        "-max-cpu", args.max_cpu,
    ]
    print(f"[retry] {args.module}: {args.addresses} timeout={args.timeout}")
    print(f"[retry] Ghidra: {ghidra}")
    print(f"[retry] Java:   {java_home}")
    process = subprocess.run(command, cwd=str(bc.ROOT), env=env)
    print(f"[retry] {args.module}: rc={process.returncode}")
    return process.returncode


if __name__ == "__main__":
    sys.exit(main())
