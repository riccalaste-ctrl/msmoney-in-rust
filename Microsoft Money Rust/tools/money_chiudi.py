"""Chiude un Money rimasto aperto, senza tastiera e senza portarlo in primo piano.

Serve dopo una prova fallita: il dialogo d'errore tiene vivo il processo e la
prova successiva troverebbe Money gia' aperto.

Uso: python tools/money_chiudi.py
"""

import sys
import time

import win32con
import win32gui

sys.path.insert(0, "tools")
import money_prova  # noqa: E402


def main() -> int:
    for _ in range(20):
        finestre = money_prova.finestre_money()
        avvisi = money_prova.range_avvisi()
        if not finestre and not avvisi:
            time.sleep(1)
            if not money_prova.finestre_money() and not money_prova.range_avvisi():
                print("chiuso")
                return 0
        if avvisi:
            money_prova.chiudi_avvisi()
        for finestra in finestre:
            win32gui.PostMessage(finestra, win32con.WM_CLOSE, 0, 0)
        time.sleep(1.5)
    print("ancora aperto")
    return 1


if __name__ == "__main__":
    sys.exit(main())
