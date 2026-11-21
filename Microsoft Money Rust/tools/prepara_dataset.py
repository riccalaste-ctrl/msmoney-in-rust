# -*- coding: utf-8 -*-
"""prepara_dataset.py — ricostruisce gli ingressi del dataset dal solo contenuto
tracciato in git.

Cosa serve al builder (`mny_dataset`) e cosa produce questo script:

* `dataset/mny/archivio_completo.mny` — lo scheletro scritto da Money, da cui il
  builder copia pagine e definizioni di tabella. Non è sintetizzabile: si
  conserva compresso in `dataset/seed/scheletro_money.mny.gz` (267 KB) e qui si
  decomprime verificandone l'impronta.
* `dataset/archivio_completo.db` — il database del motore, che il builder legge
  per i conti, le categorie e le operazioni di investimento. È un artefatto:
  si ricrea da `dataset/seed/schema.sql` più il blocco `motore` del seed JSON.

Il seed dei dati (`dataset/archivio_completo.json`) è testo e sta in git: porta
le 738 operazioni, le 39 fatture con le loro righe, gli 8 clienti, i 9 acquisti
di titoli, le 30 scadenze e i termini del prestito.

Uso:
    python tools/prepara_dataset.py [--forza]

Senza `--forza` non tocca gli ingressi già presenti e coerenti.
"""

from __future__ import annotations

import gzip
import hashlib
import json
import sqlite3
import sys
from pathlib import Path

RADICE = Path(__file__).resolve().parents[1]
SCHELETRO_GZ = RADICE / "dataset" / "seed" / "scheletro_money.mny.gz"
SCHELETRO = RADICE / "dataset" / "mny" / "archivio_completo.mny"
SCHELETRO_SHA256 = "cef2402b5ab91009d2644b743aad39ac017ce1d71efa6e80a52153e34b935f3b"
SEED = RADICE / "dataset" / "archivio_completo.json"
SCHEMA = RADICE / "dataset" / "seed" / "schema.sql"
DB = RADICE / "dataset" / "archivio_completo.db"


def impronta(percorso: Path) -> str:
    return hashlib.sha256(percorso.read_bytes()).hexdigest()


def scheletro(forza: bool) -> None:
    """Decomprime lo scheletro di Money e ne verifica l'impronta."""
    if SCHELETRO.exists() and not forza and impronta(SCHELETRO) == SCHELETRO_SHA256:
        print(f"scheletro: già presente e coerente ({SCHELETRO.stat().st_size} byte)")
        return
    SCHELETRO.parent.mkdir(parents=True, exist_ok=True)
    dati = gzip.decompress(SCHELETRO_GZ.read_bytes())
    SCHELETRO.write_bytes(dati)
    if hashlib.sha256(dati).hexdigest() != SCHELETRO_SHA256:
        raise SystemExit("scheletro decompresso diverso da quello atteso: seed corrotto")
    print(f"scheletro: ricostruito da {SCHELETRO_GZ.name} ({len(dati)} byte)")


def database(forza: bool) -> None:
    """Ricrea il database del motore dal seed JSON e dallo schema testuale."""
    seed = json.loads(SEED.read_text(encoding="utf-8"))
    motore = seed.get("motore")
    if not motore:
        raise SystemExit("il seed non porta il blocco `motore`: impossibile ricreare il database")

    if DB.exists():
        if not forza:
            connessione = sqlite3.connect(DB)
            attese = {t: len(r) for t, r in motore.items()}
            presenti = {
                t: connessione.execute(f"SELECT COUNT(*) FROM {t}").fetchone()[0]
                for t in attese
            }
            connessione.close()
            if presenti == attese:
                print("database: già presente e coerente")
                return
        DB.unlink()
    for suffisso in ("-wal", "-shm"):
        residuo = DB.with_name(DB.name + suffisso)
        if residuo.exists():
            residuo.unlink()

    connessione = sqlite3.connect(DB)
    connessione.execute("PRAGMA journal_mode = DELETE")
    connessione.execute("PRAGMA foreign_keys = OFF")
    connessione.executescript(SCHEMA.read_text(encoding="utf-8"))
    for tabella, righe in motore.items():
        if not righe:
            continue
        colonne = [r[1] for r in connessione.execute(f"PRAGMA table_info('{tabella}')")]
        if not colonne:
            raise SystemExit(f"tabella {tabella} assente dallo schema")
        nomi = [c for c in colonne if c in righe[0]]
        segnaposto = ",".join("?" for _ in nomi)
        connessione.executemany(
            f"INSERT INTO {tabella} ({','.join(nomi)}) VALUES ({segnaposto})",
            [tuple(riga.get(c) for c in nomi) for riga in righe],
        )
    connessione.commit()
    riepilogo = {t: connessione.execute(f"SELECT COUNT(*) FROM {t}").fetchone()[0] for t in motore}
    connessione.close()
    print("database: ricreato con " + ", ".join(f"{t} {n}" for t, n in sorted(riepilogo.items())))


def main() -> int:
    forza = "--forza" in sys.argv[1:]
    scheletro(forza)
    database(forza)
    print(
        "\nora si può rigenerare l'archivio:\n"
        "  cargo run --bin mny_dataset -- dataset/mny/dataset_nostro.mny\n"
        "e verificarlo:\n"
        "  cargo run --bin verifica_campi -- dataset/mny/dataset_nostro.mny dataset/mny/campi_attesi.json\n"
        "  python tools/coerenza.py dataset/mny/dataset_nostro.mny\n"
        "  cargo run --bin confronto_mny -- --mny dataset/mny/dataset_nostro.mny\n"
        "  cargo run --bin mny_copertura -- dataset/mny/dataset_nostro.mny\n"
        "  python tools/money_prova.py <copia del file>"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
