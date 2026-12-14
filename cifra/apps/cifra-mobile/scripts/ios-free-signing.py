#!/usr/bin/env python3
"""Prepara il progetto Xcode generato per la firma con un Apple ID gratuito.

`tauri ios init` crea un file `.entitlements` per l'app e lascia la chiave
`CODE_SIGN_ENTITLEMENTS` nel progetto. Un profilo gratuito non porta App
Group, push o iCloud: ogni chiave fa fallire la firma o l'installazione.

Questo script:

  * svuota i file `.entitlements` generati (plist con un dizionario vuoto);
  * toglie ogni assegnazione `CODE_SIGN_ENTITLEMENTS` dal progetto, sia a
    livello di progetto sia di target;
  * fallisce se dopo la pulizia la chiave è ancora nel progetto.

Non tocca i sorgenti versionati: lavora solo sotto `gen/apple`.

Uso:
  python3 scripts/ios-free-signing.py PATH/AL/Progetto.xcodeproj
"""

from __future__ import annotations

import plistlib
import sys
from pathlib import Path


def entitlements_files(root: Path) -> list[Path]:
    return sorted(root.rglob("*.entitlements"))


def clean_entitlements(path: Path) -> bool:
    """Rende il file un dizionario vuoto. Vero se ha rimosso delle chiavi."""
    try:
        with path.open("rb") as handle:
            data = plistlib.load(handle)
        keys = list(data.keys()) if isinstance(data, dict) else []
    except Exception:
        keys = ["file non leggibile"]
    if not keys:
        return False
    with path.open("wb") as handle:
        plistlib.dump({}, handle)
    print(f"Entitlement svuotato: {path.name} (chiavi: {', '.join(keys)})")
    return True


def clean_project(project: Path) -> int:
    pbx = project / "project.pbxproj"
    if not pbx.exists():
        print(f"ERRORE: {pbx} non esiste", file=sys.stderr)
        return 1
    lines = pbx.read_text(encoding="utf-8").splitlines(keepends=True)
    kept = [line for line in lines if "CODE_SIGN_ENTITLEMENTS" not in line]
    removed = len(lines) - len(kept)
    if removed:
        pbx.write_text("".join(kept), encoding="utf-8")
        print(f"Rimosse {removed} righe CODE_SIGN_ENTITLEMENTS dal progetto")
    return 0


def main() -> int:
    if len(sys.argv) != 2:
        print(__doc__, file=sys.stderr)
        return 2
    project = Path(sys.argv[1]).resolve()
    if not project.exists():
        print(f"ERRORE: progetto mancante: {project}", file=sys.stderr)
        return 2
    root = project.parent

    cleaned = 0
    for path in entitlements_files(root):
        cleaned += 1 if clean_entitlements(path) else 0

    status = clean_project(project)
    if status != 0:
        return status

    pbx = project / "project.pbxproj"
    if "CODE_SIGN_ENTITLEMENTS" in pbx.read_text(encoding="utf-8"):
        print(
            "ERRORE: CODE_SIGN_ENTITLEMENTS è ancora nel progetto: "
            "la firma gratuita non lo accetta",
            file=sys.stderr,
        )
        return 1

    print(
        f"Progetto pronto per la firma gratuita: {cleaned} file di entitlement "
        "svuotati, nessuna chiave di firma nel progetto"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
