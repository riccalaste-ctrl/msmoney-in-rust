"""Bisézione dei soli campi arricchiti di `hacct`, con le altre tabelle spente.

Solo `hacct` acceso è già sufficiente a far fallire il salvataggio di Money
(provato: `solo hpay` e `solo hlot` chiudono puliti, `solo hacct` no). Qui si
cerca il singolo campo.
"""

import json
import os
import subprocess
import sys

RADICE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ESEGUIBILE = os.path.join(RADICE, "target", "debug", "mny_dataset.exe")
FILE_MNY = os.path.join(RADICE, "dataset", "mny", "dataset_nostro.mny")
PROVA = os.path.join(RADICE, "tools", "money_prova.py")
ALTRE = "hsec,htrn,hpay,hcat,hlot,budget,hsoq,hsp"


def chiudi():
    subprocess.run(
        [sys.executable, os.path.join(RADICE, "tools", "money_chiudi.py")],
        capture_output=True,
    )


def prova(spenti, tentativi=3):
    for tentativo in range(1, tentativi + 1):
        chiudi()
        ambiente = dict(os.environ, MNY_ESTESO="1")
        ambiente["MNY_SALTA"] = ",".join([ALTRE] + spenti)
        subprocess.run([ESEGUIBILE, FILE_MNY], capture_output=True, env=ambiente)
        esito = subprocess.run([sys.executable, PROVA, FILE_MNY], capture_output=True, text=True)
        try:
            dati = json.loads(esito.stdout.strip().splitlines()[-1])
        except Exception:
            print(f"  giro illeggibile: {esito.stdout.strip()[:120]}", flush=True)
            continue
        if dati.get("errore") or "dataset_nostro" not in (dati.get("aperto") or "").lower():
            print(f"  giro non valido, ripeto: {dati}", flush=True)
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
    with open(os.path.join(RADICE, "dataset", "mny", "campi_scritti.json"), encoding="utf-8") as f:
        campi = sorted(json.load(f)["hacct"])
    print(f"campi hacct: {len(campi)}", flush=True)
    pulito, dati = prova([])
    print("solo hacct acceso:", "pulito" if pulito else dati.get("avvisi_chiusura"), flush=True)
    if pulito:
        print("hacct non è il colpevole da solo: ripetere la bisezione a due tabelle")
        return
    restringi = list(campi)
    passo = 0
    while len(restringi) > 1:
        passo += 1
        meta = len(restringi) // 2
        primo = restringi[:meta]
        pulito, dati = prova(primo)
        if pulito is None:
            print("nessun giro valido: interrompo", flush=True)
            return
        print(
            f"passo {passo}: spengo {len(primo)} campi ({primo[0]} .. {primo[-1]}) -> "
            f"{'pulito' if pulito else 'ancora rotto'}",
            flush=True,
        )
        restringi = primo if pulito else restringi[meta:]
    print("CAMPO SOSPETTO:", restringi[0], flush=True)
    pulito, dati = prova([restringi[0]])
    print(f"con {restringi[0]} spento:", "pulito" if pulito else dati.get("avvisi_chiusura"))


if __name__ == "__main__":
    main()
