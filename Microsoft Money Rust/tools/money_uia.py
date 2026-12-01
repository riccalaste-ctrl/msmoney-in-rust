# -*- coding: utf-8 -*-
"""money_uia.py — UI Automation su Money, senza tastiera e senza primo piano.

Il campo «Nome file» dei dialoghi di Money ignora `WM_SETTEXT`, `WM_CHAR`,
`WM_PASTE` e `WM_DROPFILES`. UI Automation è l'ultima via che non passa dalla
tastiera: `ValuePattern::SetValue` è una chiamata COM diretta al controllo, che
funziona anche se la finestra non è attiva.

Uso:
    python tools/money_uia.py --albero Importa
    python tools/money_uia.py --valore Importa 1152 "C:\\percorso\\file.qif"
"""
from __future__ import annotations

import sys

import comtypes.client
import win32gui

comtypes.client.GetModule("UIAutomationCore.dll")
from comtypes.gen import UIAutomationClient as UIA  # noqa: E402


def automazione():
    return comtypes.client.CreateObject(UIA.CUIAutomation, interface=UIA.IUIAutomation)


def finestra(titolo: str):
    hwnd = win32gui.FindWindow("#32770", titolo)
    if not hwnd:
        return None, 0
    return automazione().ElementFromHandle(hwnd), hwnd


def discendi(elemento, profondita: int = 0, massimo: int = 6):
    if elemento is None or profondita > massimo:
        return
    try:
        nome = elemento.CurrentName
        tipo = elemento.CurrentControlType
        auto = elemento.CurrentAutomationId
        classe = elemento.CurrentClassName
        print("  " * profondita + f"{tipo:>6} id={auto!r:8} {classe:22} | {nome[:50]!r}")
    except Exception as errore:
        print("  " * profondita + f"<errore {errore}>")
        return
    figli = elemento.FindAll(UIA.TreeScope_Children, automazione().CreateTrueCondition())
    for indice in range(figli.Length):
        discendi(figli.GetElement(indice), profondita + 1, massimo)


def trova_id(elemento, auto_id: str):
    condizione = automazione().CreatePropertyCondition(
        UIA.UIA_AutomationIdPropertyId, auto_id
    )
    trovato = elemento.FindFirst(UIA.TreeScope_Descendants, condizione)
    return trovato


def main() -> int:
    if "--albero" in sys.argv:
        titolo = sys.argv[sys.argv.index("--albero") + 1]
        radice, hwnd = finestra(titolo)
        print("finestra", hwnd)
        discendi(radice)
        return 0
    if "--valore" in sys.argv:
        indice = sys.argv.index("--valore")
        titolo, auto_id, valore = sys.argv[indice + 1], sys.argv[indice + 2], sys.argv[indice + 3]
        radice, hwnd = finestra(titolo)
        if not radice:
            print("finestra non trovata:", titolo)
            return 1
        campo = trova_id(radice, auto_id)
        if not campo:
            print("controllo non trovato:", auto_id)
            return 1
        print("controllo:", campo.CurrentControlType, campo.CurrentClassName, campo.CurrentName)
        try:
            schema = campo.GetCurrentPattern(UIA.UIA_ValuePatternId).QueryInterface(UIA.IUIAutomationValuePattern)
            schema.SetValue(valore)
            print("ValuePattern.SetValue eseguito; valore ora:", repr(schema.CurrentValue))
        except Exception as errore:
            print("ValuePattern non disponibile:", errore)
            return 1
        return 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    raise SystemExit(main())
