"""Bisezione dei campi arricchiti contro Money 2000.

Spegne metà dei campi per volta con `MNY_SALTA` e chiama `money_prova.py`:
se il file si apre e si chiude senza avvisi, il campo che disturba sta nella
metà spenta; altrimenti nell'altra. Alla fine stampa il campo colpevole.
"""

import json
import os
import subprocess
import sys

RADICE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ESEGUIBILE = os.path.join(RADICE, "target", "debug", "mny_dataset.exe")
FILE_MNY = os.path.join(RADICE, "dataset", "mny", "dataset_nostro.mny")
PROVA = os.path.join(RADICE, "tools", "money_prova.py")


def chiudi():
    subprocess.run(
        [sys.executable, os.path.join(RADICE, "tools", "money_chiudi.py")],
        capture_output=True,
    )


def campi_arricchiti():
    """I campi che l'arricchimento scrive davvero, dal manifest del generatore."""
    chiudi()
    ambiente = dict(os.environ, MNY_ESTESO="1")
    subprocess.run([ESEGUIBILE, FILE_MNY], capture_output=True, env=ambiente)
    percorso = os.path.join(RADICE, "dataset", "mny", "campi_scritti.json")
    with open(percorso, encoding="utf-8") as manico:
        scritti = json.load(manico)
    elenco = []
    for tabella, campi in scritti.items():
        for campo in campi:
            elenco.append(f"{tabella}.{campo}")
    return sorted(elenco)


def prova(spenti, tentativi=3):
    """Un giro è valido solo se Money si è aperto davvero sul nostro file.

    Se il probe risponde `{"errore": ...}` (per esempio «Money era già aperto»)
    il giro non dice niente sul file: si chiude Money e si ripete, invece di
    contarlo come pulito.
    """
    for tentativo in range(1, tentativi + 1):
        chiudi()
        ambiente = dict(os.environ, MNY_ESTESO="1")
        if spenti:
            ambiente["MNY_SALTA"] = ",".join(spenti)
        subprocess.run([ESEGUIBILE, FILE_MNY], capture_output=True, env=ambiente)
        esito = subprocess.run([sys.executable, PROVA, FILE_MNY], capture_output=True, text=True)
        try:
            dati = json.loads(esito.stdout.strip().splitlines()[-1])
        except Exception:
            print(f"  giro non valido (output illeggibile): {esito.stdout.strip()[:120]}", flush=True)
            continue
        aperto = (dati.get("aperto") or "").lower()
        if dati.get("errore") or "dataset_nostro" not in aperto:
            print(
                f"  giro non valido, ripeto (tentativo {tentativo}): {dati.get('errore') or dati}",
                flush=True,
            )
            continue
        pulito = (
            not dati.get("avvisi_apertura")
            and not dati.get("avvisi_chiusura")
            and not dati.get("finestre_residue")
            and not dati.get("processo_residuo")
            and not dati.get("orfani")
        )
        return pulito, dati
    return None, {"errore": "nessun giro valido"}


def main():
    tutti = campi_arricchiti()
    print(f"campi arricchiti: {len(tutti)}", flush=True)
    pulito, dati = prova([])
    print("con tutti attivi:", "pulito" if pulito else dati, flush=True)
    if pulito is None:
        print("bisèzione interrotta: nessun giro valido", flush=True)
        return
    if pulito:
        print("nessun campo colpevole: il file passa già")
        return
    restringi = list(tutti)
    passo = 0
    while len(restringi) > 1:
        passo += 1
        meta = len(restringi) // 2
        primo = restringi[:meta]
        pulito, dati = prova(primo)
        if pulito is None:
            print("bisèzione interrotta: nessun giro valido", flush=True)
            return
        print(
            f"passo {passo}: spengo {len(primo)} campi ({primo[0]} .. {primo[-1]}) -> "
            f"{'pulito' if pulito else 'ancora rotto'}",
            flush=True,
        )
        restringi = primo if pulito else restringi[meta:]
    print("CAMPO SOSPETTO:", restringi[0], flush=True)
    pulito, dati = prova([])
    print("verifica finale con tutti attivi:", "pulito" if pulito else dati)


if __name__ == "__main__":
    main()
