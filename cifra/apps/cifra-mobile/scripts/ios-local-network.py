#!/usr/bin/env python3
"""Aggiunge NSLocalNetworkUsageDescription agli Info.plist generati da Tauri.

iOS 14 e successivi chiedono il permesso di rete locale prima di aprire
socket verso un altro dispositivo della stessa Wi-Fi. Senza questa chiave il
pairing QR non raggiunge il mittente e iOS non mostra nemmeno il perché.

Lo script lavora solo sotto `gen/apple` (creato da `tauri ios init`): non
tocca sorgenti versionati. Si esegue subito dopo la creazione del progetto
Xcode e prima della build.

Uso:
  python3 scripts/ios-local-network.py [src-tauri/gen/apple]
"""

from __future__ import annotations

import plistlib
import sys
from pathlib import Path

TEXT = (
    "Cifra usa la rete locale solo per trasferire l'archivio cifrato verso "
    "un altro dispositivo con il pairing QR, sulla stessa Wi-Fi."
)

CAMERA_TEXT = (
    "Cifra usa la fotocamera solo per leggere il codice QR del pairing e "
    "trasferire l'archivio sulla stessa Wi-Fi."
)

FACE_ID_TEXT = (
    "Cifra usa Face ID o Touch ID per aprire l'archivio senza digitare la "
    "password."
)


def main() -> int:
    if len(sys.argv) > 1:
        root = Path(sys.argv[1]).resolve()
    else:
        root = Path(__file__).resolve().parent.parent / "src-tauri" / "gen" / "apple"
    if not root.is_dir():
        print(f"ERRORE: cartella del progetto iOS mancante: {root}", file=sys.stderr)
        return 1
    targets = [
        path
        for path in root.rglob("Info.plist")
        if "build" not in path.parts and "Pods" not in path.parts
    ]
    if not targets:
        print(f"ERRORE: nessun Info.plist sotto {root}", file=sys.stderr)
        return 1
    changed = 0
    for path in targets:
        try:
            with path.open("rb") as handle:
                data = plistlib.load(handle)
        except Exception as error:
            print(f"ERRORE: {path} non leggibile: {error}", file=sys.stderr)
            return 1
        if not isinstance(data, dict):
            data = {}
        if (
            data.get("NSLocalNetworkUsageDescription") == TEXT
            and data.get("NSCameraUsageDescription") == CAMERA_TEXT
            and data.get("NSFaceIDUsageDescription") == FACE_ID_TEXT
        ):
            continue
        data["NSLocalNetworkUsageDescription"] = TEXT
        data["NSCameraUsageDescription"] = CAMERA_TEXT
        data["NSFaceIDUsageDescription"] = FACE_ID_TEXT
        with path.open("wb") as handle:
            plistlib.dump(data, handle)
        print(f"Permesso rete locale aggiunto a {path}")
        changed += 1
    print(f"Info.plist aggiornati: {changed} (su {len(targets)} trovati)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
