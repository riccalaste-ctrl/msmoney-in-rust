"""prova_tabelle.py - apre in Money un file per ogni gruppo di tabelle indicato.

Uso:
    python tools/prova_tabelle.py hacct hcat:hpay htrn ...

Ogni argomento e' un gruppo: i nomi di tabella separati da `+`. Il generatore
riceve `--salta` con tutte le tabelle tranne quelle del gruppo, quindi il file
contiene solo le scritture di quel gruppo (piu' la copia del template).

Stampa una riga per gruppo:

    <gruppo> : APRE | RIFIUTA | <altro> (pagine, byte, dialoghi)

Serve alla bisezione: la copia del template si apre, e ogni gruppo che la fa
rifiutare e' un guasto da correggere. `APRE` richiede il nome del file nel
titolo della finestra, altrimenti Money non ha caricato il database.
"""

import json
import os
import subprocess
import sys

TABELLE = [
    "hacct",
    "hcat",
    "hpay",
    "budget",
    "htrn",
    "hsec",
    "hsp",
    "hlot",
    "hsoq",
    "haddr",
    "hfi",
    "hsvc",
    "hxmapacct",
    "hstmt",
    "hposstmt",
    "hportrec",
]

GENERATORE = os.path.join("target", "debug", "mny_dataset.exe")
CARTELLA = os.path.join("dataset", "mny")


def prova(gruppo):
    tabelle = [t for t in gruppo.split("+") if t]
    ignote = [t for t in tabelle if t not in TABELLE]
    if ignote:
        return {"errore": f"tabelle sconosciute: {ignote}"}
    escludi = [t for t in TABELLE if t not in tabelle]
    nome = "t_" + "_".join(tabelle)
    uscita = os.path.join(CARTELLA, nome + ".mny")
    for residuo in (uscita, os.path.join(CARTELLA, nome + ".lrd")):
        if os.path.exists(residuo):
            os.remove(residuo)
    generato = subprocess.run(
        [GENERATORE, uscita, "--salta", ",".join(escludi)],
        capture_output=True,
        text=True,
    )
    if generato.returncode != 0 or not os.path.exists(uscita):
        return {"errore": "generazione fallita", "log": generato.stderr[-400:]}
    apertura = subprocess.run(
        [sys.executable, "tools/apri_mny.py", uscita],
        capture_output=True,
        text=True,
    )
    esito = {}
    for riga in apertura.stdout.splitlines():
        if riga.strip().startswith("{"):
            try:
                esito = json.loads(riga)
            except json.JSONDecodeError:
                pass
    titolo = esito.get("aperto") or ""
    # Il titolo senza nome file significa che Money non ha caricato il
    # database: la finestra c'e', ma il file non e' stato letto.
    caricato = titolo.endswith("- Microsoft Money") and not titolo.startswith("Microsoft Money")
    esito["caricato"] = caricato
    esito["byte"] = os.path.getsize(uscita)
    return esito


def main():
    if len(sys.argv) < 2:
        print("uso: prova_tabelle.py <gruppo> [gruppo ...]   (gruppo = a+b+c)")
        return 2
    for gruppo in sys.argv[1:]:
        esito = prova(gruppo)
        if "errore" in esito:
            print(f"{gruppo} : ERRORE {esito}")
            continue
        stato = "APRE" if esito.get("caricato") else "RIFIUTA"
        chiusura = esito.get("avvisi_chiusura") or []
        pulito = stato == "APRE" and not chiusura and not esito.get("orfani")
        print(
            f"{gruppo} : {stato} ({esito.get('byte')} byte, "
            f"chiusura={'pulita' if not chiusura else chiusura}, "
            f"orfani={esito.get('orfani')})" + ("  <-- PULITO" if pulito else "")
        )
        for dialogo in esito.get("dialoghi") or []:
            print(f"    {dialogo}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
