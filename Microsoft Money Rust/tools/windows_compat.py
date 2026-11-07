# -*- coding: utf-8 -*-
"""Prova statica Windows 10/11.

Controlla che il manifest dichiari il GUID supportedOS condiviso da Windows 10
e 11 e che il binario non importi runtime WinRT/Windows App SDK/XAML/D3D12.
Non sostituisce una prova su Windows 10 reale: rende esplicito cosa è stato
verificato e cosa no.

Uso:
    python tools/windows_compat.py [target/release/shell_native.exe]
"""
from __future__ import annotations

import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MANIFEST = ROOT / "assets" / "money.manifest"
EXE = Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "target" / "release" / "shell_native.exe"
GUID = "{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"
FORBIDDEN = (
    "windowsapp",
    "winrt",
    "xaml",
    "windows.ui",
    "windows.system",
    "d3d12",
    "dcomp",
    "winui",
)


def main() -> int:
    manifest = MANIFEST.read_text(encoding="utf-8")
    if GUID not in manifest:
        print("MANIFEST: GUID supportedOS Windows 10/11 assente")
        return 1
    if 'level="asInvoker"' not in manifest:
        print("MANIFEST: requestedExecutionLevel asInvoker assente")
        return 1
    if not EXE.is_file():
        print(f"BINARIO: non trovato {EXE}")
        return 1
    # Il manifest è una risorsa RT_MANIFEST: la prova che sia davvero nel
    # binario è la presenza del GUID nei byte del file, non solo in assets/.
    if GUID.encode("ascii") not in EXE.read_bytes():
        print("BINARIO: manifest supportedOS non incorporato (GUID assente)")
        return 1
    dump = subprocess.run(
        ["objdump", "-p", str(EXE)],
        check=True,
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
    ).stdout
    dlls = sorted(set(re.findall(r"DLL Name:\s*(\S+)", dump)))
    bad = [dll for dll in dlls if any(word in dll.lower() for word in FORBIDDEN)]
    print(f"MANIFEST: supportedOS Windows 10/11 {GUID}; asInvoker")
    print(f"BINARIO: {EXE} (GUID supportedOS incorporato)")
    print("IMPORTAZIONI: " + ", ".join(dlls))
    if bad:
        print("API SOLO WINDOWS 11 / RUNTIME MODERNO: " + ", ".join(bad))
        return 1
    print("API SOLO WINDOWS 11: nessun import WinRT/Windows App SDK/XAML/D3D12")
    print(
        "LIMITE: il controllo statico non prova il comportamento su Windows 10; "
        "la prova reale resta da fare su una macchina Windows 10."
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
