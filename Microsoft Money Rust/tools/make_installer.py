#!/usr/bin/env python3
"""make_installer.py — unisce Setup.exe e gli asset in un solo EXE.

La coda del file è:

    [payload][offset u64][lunghezza u64][firma 16 byte]

dove il payload è una sequenza di `[nome u32][nome][dati u64][dati]`.
`install::embedded_payload` legge la coda, quindi il file da distribuire non
ha bisogno di altri file accanto: si apre, estrae in una cartella temporanea
e installa con lo stesso Setup.exe di sempre.

La Guida in linea non si passa più qui: viaggia in coda a `MSMONEY.EXE`
(`tools/embed_help.py`) e il programma la estrae da solo al primo F1.

Il pacchetto contiene solo il programma: nessun archivio di esempio e nessun
`.mny`. Chi installa ha già i propri archivi, e l'installer deve restare una
sola cosa da distribuire.

Uso:
    python tools/make_installer.py --file "MSMONEY.EXE=dist/MSMONEY.EXE"
"""

from __future__ import annotations

import argparse
import hashlib
import re
import struct
from pathlib import Path

MAGIC = b"MSMONEYSETUPv1\x00\x00"
EMBEDDED_HELP_MAGIC = b"MSMONEYHELPv1\x00\x00\x00"
ROOT = Path(__file__).resolve().parent.parent


def cargo_version() -> str:
    text = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    match = re.search(r'^version\s*=\s*"([^"]+)"', text, re.MULTILINE)
    if not match:
        raise SystemExit("versione non trovata in Cargo.toml")
    return match.group(1)


def file_spec(value: str) -> tuple[str, Path]:
    name, separator, path = value.partition("=")
    if not separator or not name or not path:
        raise argparse.ArgumentTypeError(f"atteso NOME=percorso, ricevuto {value!r}")
    source = Path(path)
    if not source.is_file():
        raise argparse.ArgumentTypeError(f"file inesistente: {source}")
    return name, source


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--setup", default=str(ROOT / "dist" / "Setup.exe"))
    parser.add_argument("--out", default=None)
    parser.add_argument("--version", default=None)
    parser.add_argument(
        "--file",
        action="append",
        type=file_spec,
        required=True,
        metavar="NOME=PERCORSO",
        help="un file da incorporare; ripetibile",
    )
    args = parser.parse_args()

    setup = Path(args.setup)
    if not setup.is_file():
        raise SystemExit(f"manca {setup}")
    names = {name for name, _ in args.file}
    if "MSMONEY.EXE" not in names:
        raise SystemExit("manca MSMONEY.EXE fra i file da incorporare")
    if "Moneyfs.chm" in names:
        print("Nota: Moneyfs.chm non serve più, la guida è in coda a MSMONEY.EXE.")
    for name in sorted(names):
        if name.lower().endswith(".mny"):
            raise SystemExit(
                f"{name}: l'installer non deve contenere archivi .mny di esempio"
            )
    app = next(source for name, source in args.file if name == "MSMONEY.EXE")
    if not app.read_bytes().endswith(EMBEDDED_HELP_MAGIC):
        raise SystemExit(
            f"{app} non contiene la guida in linea: eseguire prima "
            "tools/embed_help.py"
        )

    payload = bytearray()
    for name, source in args.file:
        data = source.read_bytes()
        encoded = name.encode("utf-8")
        payload += struct.pack("<I", len(encoded))
        payload += encoded
        payload += struct.pack("<Q", len(data))
        payload += data

    version = args.version or cargo_version()
    out = Path(args.out) if args.out else ROOT / "dist" / f"Money2000-Setup-{version}.exe"
    out.parent.mkdir(parents=True, exist_ok=True)
    base = setup.read_bytes()
    out.write_bytes(
        base + payload + struct.pack("<QQ", len(base), len(payload)) + MAGIC
    )

    size = out.stat().st_size
    digest = hashlib.sha256(out.read_bytes()).hexdigest()
    print(f"Creato {out}")
    print(f"Versione {version}; {len(args.file)} file; {size} byte ({size / 1024 / 1024:.1f} MB)")
    print(f"SHA256 {digest}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
