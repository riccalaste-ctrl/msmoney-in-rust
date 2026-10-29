# -*- coding: utf-8 -*-
"""ref_manifest.py — congela il riferimento e dimostra che non lo si è toccato.

Il riferimento della replica è l'albero installato che sta in
`C:\\Users\\Utente1\\Desktop\\money aggiornato\\work\\payload`. Di quella
cartella non si scrive niente: si copia in `Money2000_Aggiornato/` e da lì si
legge e si cattura. Questo strumento fa i due controlli che rendono la regola
verificabile invece che promessa:

1. **manifest** (`RIFERIMENTI_RIFERIMENTO.json`): SHA-256 e byte di ogni file
   dell'albero, più i binari che contano davvero (eseguibile, `mnyob99.dll`
   che decide le 87 voci di menu, launcher, `tmplbldr.exe` sostituito dal
   modulo fatture, tray, guida, archivio).
2. **verify**: rilegge l'albero e dice se qualcosa è cambiato rispetto al
   manifest. Con `--source` controlla la cartella dell'utente: se il suo
   SHA-256 coincide con quello della copia, la cartella è rimasta intatta
   mentre lavoravamo.

Uso:
    python tools/ref_manifest.py                      # scrive il manifest
    python tools/ref_manifest.py --verify             # controlla la copia
    python tools/ref_manifest.py --verify --source "C:\\...\\money aggiornato\\work\\payload"
"""
from __future__ import annotations

import argparse
import hashlib
import json
import sys
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
COPY = ROOT.parent / "Money2000_Aggiornato"
MANIFEST = ROOT / "RIFERIMENTI_RIFERIMENTO.json"

# I file da cui dipendono le misure: se cambia uno di questi, le catture
# certificate non valgono più.
CHIAVE = [
    "System/msmoney.exe",
    "System/mnyob99.dll",
    "System/mnyolinv.dll",
    "System/MoneyLaunch.exe",
    "System/tmplbldr.exe",
    "System/Moneyfs.chm",
    "Yahoo/MoneyYahooTray.exe",
    "Yahoo/quotesync/YahooSync.class",
    "Disinstalla.exe",
]


def sha256(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for blocco in iter(lambda: f.read(1 << 20), b""):
            h.update(blocco)
    return h.hexdigest()


def albero(radice: Path) -> dict:
    """Elenca ogni file con byte e SHA-256, in ordine di percorso."""
    voci = []
    for p in sorted(radice.rglob("*")):
        if not p.is_file():
            continue
        voci.append(
            {
                "path": p.relative_to(radice).as_posix(),
                "bytes": p.stat().st_size,
                "sha256": sha256(p),
            }
        )
    return {
        "radice": str(radice),
        "generato": datetime.now(timezone.utc).isoformat(timespec="seconds"),
        "file": len(voci),
        "byte": sum(v["bytes"] for v in voci),
        "voci": voci,
    }


def scrivi(radice: Path) -> None:
    dati = albero(radice)
    chiave = {}
    for rel in CHIAVE:
        p = radice / rel
        if p.is_file():
            chiave[rel] = {"sha256": sha256(p), "bytes": p.stat().st_size}
        else:
            chiave[rel] = None
    dati["chiave"] = chiave
    dati["archivio"] = archivio()
    MANIFEST.write_text(json.dumps(dati, indent=1, ensure_ascii=False), encoding="utf-8")
    print(f"manifest: {MANIFEST.name} - {dati['file']} file, {dati['byte']} byte")
    for rel, v in chiave.items():
        print(f"  {rel:34s} {v['sha256'][:16] + '…' if v else 'ASSENTE'}")


def archivio() -> dict | None:
    """L'archivio su cui si misurano le pagine: deve essere una copia."""
    for nome in ("reference_aggiornato.mny",):
        p = ROOT / ".parity" / nome
        if p.is_file():
            return {"path": f".parity/{nome}", "bytes": p.stat().st_size, "sha256": sha256(p)}
    return None


def verifica(radice: Path) -> int:
    if not MANIFEST.is_file():
        print(f"manca {MANIFEST.name}: esegui prima senza --verify")
        return 1
    atteso = json.loads(MANIFEST.read_text(encoding="utf-8"))
    attese = {v["path"]: v for v in atteso["voci"]}
    presente = {v["path"]: v for v in albero(radice)["voci"]}

    mancanti = sorted(set(attese) - set(presente))
    aggiunti = sorted(set(presente) - set(attese))
    diversi = sorted(
        p for p in set(attese) & set(presente) if attese[p]["sha256"] != presente[p]["sha256"]
    )
    for p in mancanti:
        print(f"MANCANTE  {p}")
    for p in aggiunti:
        print(f"AGGIUNTO  {p}")
    for p in diversi:
        print(f"DIVERSO   {p}")
    if mancanti or aggiunti or diversi:
        print(f"{len(mancanti)} mancanti, {len(aggiunti)} aggiunti, {len(diversi)} diversi in {radice}")
        return 1
    print(f"identico al manifest: {len(attese)} file in {radice}")
    return 0


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--verify", action="store_true", help="confronta con il manifest invece di scriverlo")
    ap.add_argument("--source", help="albero da controllare (default: la copia nel progetto)")
    a = ap.parse_args()
    radice = Path(a.source) if a.source else COPY
    if not radice.is_dir():
        print(f"cartella assente: {radice}")
        sys.exit(1)
    if a.verify:
        sys.exit(verifica(radice))
    scrivi(radice)


if __name__ == "__main__":
    main()
