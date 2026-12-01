# -*- coding: utf-8 -*-
"""money_registry.py — cosa Money 2000 si aspetta di trovare nel registro.

Money 2000 (Cifra in italiano) all'avvio confronta la cartella da cui è partito
con il percorso registrato dall'installazione: se non coincidono mostra
«Money potrebbe funzionare in modo non corretto» e, se l'utente conferma,
esce invece di aprire l'archivio.

Uso:
    python tools/money_registry.py            # elenca le chiavi
    python tools/money_registry.py --set PATH # registra PATH come installazione
"""
from __future__ import annotations

import sys
import winreg

CHIAVI = [
    (winreg.HKEY_CURRENT_USER, r"Software\Microsoft\Money\8.0"),
    (winreg.HKEY_LOCAL_MACHINE, r"SOFTWARE\WOW6432Node\Microsoft\Money\8.0"),
]


def elenca() -> None:
    for radice, percorso in CHIAVI:
        etichetta = "HKCU" if radice == winreg.HKEY_CURRENT_USER else "HKLM"
        try:
            chiave = winreg.OpenKey(radice, percorso, 0, winreg.KEY_READ)
        except OSError:
            print(f"{etichetta} {percorso}: assente")
            continue
        print(f"{etichetta} {percorso}:")
        valori = winreg.QueryInfoKey(chiave)[1]
        for i in range(valori):
            nome, valore, _ = winreg.EnumValue(chiave, i)
            print(f"  {nome} = {valore}")
        sottochiavi = winreg.QueryInfoKey(chiave)[0]
        for i in range(sottochiavi):
            print(f"  [{winreg.EnumKey(chiave, i)}]")


def registra(percorso: str) -> None:
    """Scrive il percorso in HKCU: non richiede privilegi di amministratore."""
    percorso = percorso.rstrip("\\")
    chiave = winreg.CreateKeyEx(
        winreg.HKEY_CURRENT_USER, r"Software\Microsoft\Money\8.0", 0, winreg.KEY_WRITE
    )
    for nome in ("InstallPath", "Path", "InstallDir"):
        winreg.SetValueEx(chiave, nome, 0, winreg.REG_SZ, percorso)
    winreg.SetValueEx(chiave, "PathSet", 0, winreg.REG_SZ, percorso)
    print(f"HKCU\\Software\\Microsoft\\Money\\8.0 registrato su {percorso}")


if __name__ == "__main__":
    if "--set" in sys.argv:
        registra(sys.argv[sys.argv.index("--set") + 1])
    else:
        elenca()
