# -*- coding: utf-8 -*-
"""money_registry_scan.py — cerca nei valori di registro i segnaposto di Money.

Money 2000 costruisce alcuni percorsi da stringhe che contengono `@@ROOT@@`
(per esempio `@@ROOT@@\\mpcont.dll`). Se una di quelle stringhe resta nel
registro, all'avvio compare un errore di DLL mancante. Questo strumento
percorre ricorsivamente le chiavi di Money e stampa ogni valore che contiene
`ROOT`, `mpcont` o `MoneySystem`, così si vede subito cosa non è stato
sostituito.

Uso: python tools/money_registry_scan.py [parola ...]
"""
from __future__ import annotations

import sys
import winreg

RADICI = [
    (winreg.HKEY_LOCAL_MACHINE, r"SOFTWARE\WOW6432Node\Microsoft\Money"),
    (winreg.HKEY_LOCAL_MACHINE, r"SOFTWARE\Microsoft\Money"),
    (winreg.HKEY_CURRENT_USER, r"Software\Microsoft\Money"),
]
PAROLE = tuple(sys.argv[1:]) or ("ROOT", "MPCONT", "MONEYSYSTEM", "MONEYPATH")


def percorre(radice: int, percorso: str, chiavi: int = 0) -> int:
    try:
        chiave = winreg.OpenKey(radice, percorso, 0, winreg.KEY_READ)
    except OSError:
        return chiavi
    chiavi += 1
    prefisso = "HKLM" if radice == winreg.HKEY_LOCAL_MACHINE else "HKCU"
    try:
        for i in range(winreg.QueryInfoKey(chiave)[1]):
            nome, valore, _ = winreg.EnumValue(chiave, i)
            if isinstance(valore, str) and any(p in valore.upper() for p in PAROLE):
                print(f"{prefisso}\\{percorso}\\{nome} = {valore}")
    except OSError:
        pass
    try:
        for i in range(winreg.QueryInfoKey(chiave)[0]):
            chiavi = percorre(radice, f"{percorso}\\{winreg.EnumKey(chiave, i)}", chiavi)
    except OSError:
        pass
    return chiavi


def main() -> int:
    totale = 0
    for radice, percorso in RADICI:
        prima = totale
        totale = percorre(radice, percorso, totale)
        print(f"{percorso}: {totale - prima} chiavi lette")
    print(f"chiavi totali: {totale}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
