"""apri_mny.py - apre un .mny con Money 2000 partendo sempre da processo pulito.

Uso:
    python tools/apri_mny.py <file.mny>

Fa, in ordine:
  1. termina ogni msmoney.exe rimasto (per PID, mai per nome di comando);
  2. apre il file con tools/money_prova.py;
  3. legge i dialoghi #32770 ancora aperti e ne stampa il testo;
  4. termina di nuovo quello che resta.

Stampa una riga JSON con l'esito della prova e i dialoghi trovati, cosi' una
bisezione sui campi si legge a colpo d'occhio.
"""

import json
import subprocess
import sys
import time

import win32gui


def pids_money():
    out = subprocess.run(
        ["tasklist", "/FI", "IMAGENAME eq msmoney.exe", "/FO", "CSV", "/NH"],
        capture_output=True,
        text=True,
    ).stdout
    pids = []
    for riga in out.splitlines():
        parti = [p.strip('"') for p in riga.split('","')]
        if len(parti) > 1 and parti[0].lower() == "msmoney.exe":
            try:
                pids.append(int(parti[1]))
            except ValueError:
                pass
    return pids


def chiudi_tutto(attesa=3.0):
    for _ in range(6):
        pids = pids_money()
        if not pids:
            return True
        for pid in pids:
            subprocess.run(["taskkill", "/PID", str(pid), "/F"], capture_output=True)
        time.sleep(attesa)
    return not pids_money()


def dialoghi():
    trovati = []

    def testo(h):
        parti = []

        def cb(c, _):
            t = win32gui.GetWindowText(c)
            if t:
                parti.append(t)
            return True

        try:
            win32gui.EnumChildWindows(h, cb, None)
        except Exception:
            pass
        return [p for p in parti if len(p) > 3][:3]

    def cb(h, _):
        if win32gui.IsWindowVisible(h) and win32gui.GetClassName(h) == "#32770":
            trovati.append(testo(h))
        return True

    win32gui.EnumWindows(cb, None)
    return trovati


def main():
    if len(sys.argv) < 2:
        print("uso: apri_mny.py <file.mny>")
        return 2
    chiudi_tutto()
    # Un Money terminato mentre teneva il file lascia un file di lock `.lrd`: le
    # aperture successive falliscono con «Impossibile aprire il file». Il lock
    # si toglie solo a processo chiuso, che è la condizione in cui siamo qui.
    import os

    percorso = os.path.abspath(sys.argv[1])
    for lock in (percorso[:-4] + ".lrd", percorso + ".lrd"):
        if os.path.exists(lock):
            os.remove(lock)
    prova = subprocess.run(
        [sys.executable, "tools/money_prova.py", sys.argv[1]],
        capture_output=True,
        text=True,
    )
    esito = {}
    for riga in prova.stdout.splitlines():
        riga = riga.strip()
        if riga.startswith("{"):
            try:
                esito = json.loads(riga)
            except json.JSONDecodeError:
                pass
    time.sleep(1.5)
    esito["dialoghi"] = dialoghi()
    chiudi_tutto()
    print(json.dumps(esito, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    sys.exit(main())
