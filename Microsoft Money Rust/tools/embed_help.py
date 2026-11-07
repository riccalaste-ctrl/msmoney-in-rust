#!/usr/bin/env python3
"""embed_help.py — incolla la Guida in linea in coda a MSMONEY.EXE.

Il formato della coda è:

    [CHM][offset u64][lunghezza u64][firma 16 byte]

`install::embedded_help` la legge e il guscio scrive il CHM nella cartella
dati al primo F1. Così il programma è un solo EXE: `Moneyfs.chm` non serve
più accanto al file e non entra nel pacchetto.

Uso:
    python tools/embed_help.py --exe dist/MSMONEY.EXE --chm assets/Moneyfs.chm
"""

from __future__ import annotations

import argparse
import hashlib
import struct
from pathlib import Path

MAGIC = b"MSMONEYHELPv1\0\0\0"
FOOTER = 32
ROOT = Path(__file__).resolve().parent.parent


def strip_payload(data: bytes) -> bytes:
    """Toglie una coda già presente, così il comando è ripetibile."""
    if len(data) < FOOTER or data[-len(MAGIC):] != MAGIC:
        return data
    offset, length = struct.unpack("<QQ", data[-FOOTER:-len(MAGIC)])
    if offset + length == len(data) - FOOTER:
        return data[:offset]
    return data


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--exe", default=str(ROOT / "dist" / "MSMONEY.EXE"))
    parser.add_argument("--chm", default=str(ROOT / "assets" / "Moneyfs.chm"))
    args = parser.parse_args()

    exe = Path(args.exe)
    chm = Path(args.chm)
    if not exe.is_file():
        raise SystemExit(f"manca {exe}")
    if not chm.is_file():
        raise SystemExit(f"manca {chm}")

    base = strip_payload(exe.read_bytes())
    guide = chm.read_bytes()
    out = (
        base
        + guide
        + struct.pack("<QQ", len(base), len(guide))
        + MAGIC
    )
    exe.write_bytes(out)

    print(f"Guida incorporata in {exe}")
    print(f"Programma {len(base)} byte + guida {len(guide)} byte = {len(out)} byte")
    print(f"SHA256 {hashlib.sha256(out).hexdigest()}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
