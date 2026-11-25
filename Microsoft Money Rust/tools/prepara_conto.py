# -*- coding: utf-8 -*-
"""prepara_conto.py — porta i nostri conti dentro un archivio che l'area Conti
di Money sa leggere.

Il builder (`mny_dataset`) scrive un archivio completo con le sue tabelle e le
sue pagine, ma Money elenca i conti passando dall'indice `ACCT`, che vive solo
nell'archivio di partenza: le pagine accodate in fondo a un file non sono
visibili (misurato). Questo passo prende l'archivio di riferimento
(`assets/sample.mny`, che ha l'indice) e ci scrive sopra le nostre righe
`hacct`, **dentro gli slot che l'indice già conosce**, ognuna con la chiave del
proprio slot (`u32` a offset 2 della testata riga). Le righe vengono prima
compattate (`MnyWrite::compatta`: niente testi facoltativi tranne il nome, niente
celle a zero), così stanno in una pagina esistente accanto a quelle di Money:
327-429 byte contro i 395-427 di Money, mentre la riga completa ne occupa
1001-1137.

Uso:
    python tools/prepara_conto.py [uscita]

Uscita predefinita: `dataset/mny/dataset_conto.mny`.
"""

from __future__ import annotations

import subprocess
import sys
from pathlib import Path

RADICE = Path(__file__).resolve().parents[1]
BASE = RADICE / "assets" / "sample.mny"
NOSTRO = RADICE / "dataset" / "mny" / "dataset_nostro.mny"
USCITA = RADICE / "dataset" / "mny" / "dataset_conto.mny"


def main() -> int:
    uscita = Path(sys.argv[1]) if len(sys.argv) > 1 else USCITA
    for ingresso in (BASE, NOSTRO):
        if not ingresso.exists():
            print(f"manca {ingresso}: lancia prima prepara_dataset.py e mny_dataset")
            return 1
    eseguibile = RADICE / "target" / "debug" / "mny_viste_prova.exe"
    if not eseguibile.exists():
        eseguibile = RADICE / "target" / "debug" / "mny_viste_prova"
    if not eseguibile.exists():
        print("manca mny_viste_prova: cargo build --bin mny_viste_prova")
        return 1
    if uscita.exists():
        uscita.unlink()
    esito = subprocess.run(
        [str(eseguibile), "--slot", str(BASE), str(NOSTRO), str(uscita), "hacct"],
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
    )
    sys.stdout.write(esito.stdout)
    if esito.returncode != 0:
        sys.stderr.write(esito.stderr)
        return esito.returncode
    print(f"scritto {uscita}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
