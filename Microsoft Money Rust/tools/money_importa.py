# -*- coding: utf-8 -*-
"""money_importa.py — importa un QIF in Money senza tastiera.

Il dialogo «Importa» di Money non accetta testo scritto per programma
(`WM_SETTEXT`, `WM_CHAR`, `WM_PASTE` e `ValuePattern.SetValue` vengono ignorati
dal controllo «Nome file»). La via che funziona è un'altra: il file si sceglie
**dalla lista**, che UI Automation espone come `ListItem` con il nome vero, e si
preme «Importa» sul pulsante (`Pane` con AutomationId `1`).

Perché il file compaia nella lista serve che sia nella cartella mostrata dal
dialogo. Il dialogo ricorda l'ultima cartella usata: `--cartella` copia i file
in tutte le cartelle candidate (`Documenti`, `Desktop`, `dataset/mny`,
`dataset/qif`, radice di Money), così una delle cinque è quella giusta e non
serve né tastiera né primo piano.

Uso:
    python tools/money_importa.py --elenca
    python tools/money_importa.py --importa sonda_cartella.qif
    python tools/money_importa.py --importa 1.qif --cartella dataset/qif
"""
from __future__ import annotations

import os
import shutil
import sys
import time

import comtypes.client
import win32con
import win32gui

comtypes.client.GetModule("UIAutomationCore.dll")
from comtypes.gen import UIAutomationClient as UIA  # noqa: E402

RADICE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def automazione():
    return comtypes.client.CreateObject(UIA.CUIAutomation, interface=UIA.IUIAutomation)


def dialogo_importa() -> int:
    return win32gui.FindWindow("#32770", "Importa")


def voci(uia, hwnd_lista: int):
    """Le righe della lista come elementi UIA (con il nome del file)."""
    el = uia.ElementFromHandle(hwnd_lista)
    figli = el.FindAll(UIA.TreeScope_Children, uia.CreateTrueCondition())
    return [
        figli.GetElement(i)
        for i in range(figli.Length)
        if figli.GetElement(i).CurrentControlType == UIA.UIA_ListItemControlTypeId
    ]


def copia_candidati(sorgente: str) -> list[str]:
    """Copia il file nelle cartelle che il dialogo può stare mostrando."""
    destinazioni = [
        os.path.join(os.path.expanduser("~"), "Documents"),
        os.path.join(os.path.expanduser("~"), "Desktop"),
        os.path.join(RADICE, "dataset", "mny"),
        os.path.join(RADICE, "dataset", "qif"),
        r"C:\Money2000",
    ]
    copiati = []
    for cartella in destinazioni:
        if not os.path.isdir(cartella):
            continue
        try:
            destinazione = os.path.join(cartella, os.path.basename(sorgente))
            if os.path.abspath(destinazione) != os.path.abspath(sorgente):
                shutil.copy2(sorgente, destinazione)
            copiati.append(destinazione)
        except OSError as errore:
            print("copia non riuscita in", cartella, errore)
    return copiati


def apri_dialogo(finestra: int) -> int:
    dlg = dialogo_importa()
    if dlg:
        return dlg
    win32gui.PostMessage(finestra, win32con.WM_COMMAND, 33, 0)
    for _ in range(20):
        time.sleep(0.3)
        dlg = dialogo_importa()
        if dlg:
            return dlg
    return 0


def main() -> int:
    uia = automazione()
    dlg = dialogo_importa()
    if not dlg:
        print("dialogo «Importa» non aperto: aprire File → Importa prima")
        return 1
    lista = win32gui.FindWindowEx(dlg, 0, "SysListView32", "FolderView")
    if "--cartella" in sys.argv:
        cartella = sys.argv[sys.argv.index("--cartella") + 1]
        for nome in os.listdir(cartella):
            if nome.lower().endswith(".qif"):
                copia_candidati(os.path.join(cartella, nome))
        win32gui.SendMessage(lista, 0x0111, 0x71EF, 0)  # aggiorna la vista
        time.sleep(1.5)
    righe = voci(uia, lista)
    nomi = []
    for riga in righe:
        try:
            nomi.append(riga.CurrentName)
        except Exception:
            nomi.append("?")
    print("file nella lista:", nomi)
    if "--elenca" in sys.argv:
        return 0
    if "--importa" not in sys.argv:
        print(__doc__)
        return 2
    cercato = sys.argv[sys.argv.index("--importa") + 1]
    for riga in righe:
        if riga.CurrentName == cercato:
            schema = riga.GetCurrentPattern(UIA.UIA_SelectionItemPatternId).QueryInterface(
                UIA.IUIAutomationSelectionItemPattern
            )
            schema.Select()
            print("selezionato:", riga.CurrentName)
            break
    else:
        print("file non presente nella lista:", cercato)
        return 3
    bottone = win32gui.FindWindowEx(dlg, 0, "ClassMoneyPushbutton", "I&mporta")
    win32gui.PostMessage(bottone, win32con.BM_CLICK, 0, 0)
    print("«Importa» premuto")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
