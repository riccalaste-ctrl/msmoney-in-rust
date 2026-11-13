#!/usr/bin/env python3
"""Esegue DiagnoseMsvcrt.java su msvcrt in un progetto Ghidra temporaneo."""
from __future__ import annotations

import os
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import build_corpus as bc


def main() -> int:
    ghidra = bc.find_ghidra(None)
    bc.check_ghidra(ghidra)
    java_home = bc.find_java(None)
    root, binaries = bc.load_manifest()
    item = next(b for b in binaries if b["module"] == "msvcrt")
    binary = (root / item["file"]).resolve()
    out = bc.CORPUS / "diagnostics" / "msvcrt_diagnose.txt"
    out.parent.mkdir(parents=True, exist_ok=True)

    env = os.environ.copy()
    env["JAVA_HOME"] = str(java_home)
    command = [
        str(ghidra / "support" / "analyzeHeadless.bat"),
        str(bc.PROJECTS),
        "diagnose_msvcrt",
        "-import", str(binary),
        "-scriptPath", str(bc.SCRIPTS),
        "-postScript", "DiagnoseMsvcrt.java", str(out),
        "-deleteProject",
        "-analysisTimeoutPerFile", "7200",
        "-max-cpu", "4",
    ]
    print(f"[diagnose] Ghidra: {ghidra}")
    print(f"[diagnose] Java:   {java_home}")
    print(f"[diagnose] out:    {out}")
    process = subprocess.run(command, cwd=str(bc.ROOT), env=env)
    print(f"[diagnose] rc={process.returncode}")
    return process.returncode


if __name__ == "__main__":
    sys.exit(main())
