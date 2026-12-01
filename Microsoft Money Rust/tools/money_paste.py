# -*- coding: utf-8 -*-
"""money_paste.py — mette un percorso nel dialogo file di Money senza tastiera.

Il campo «Nome file» del dialogo «Importa» ignora `WM_SETTEXT` e `WM_CHAR`, ma
il testo può arrivare per un'altra via: la clipboard. Si scrive il percorso
nella clipboard (`SetClipboardData`, nessuna pressione di tasti), si dà il focus
al campo agganciandosi alla coda di input di Money (`AttachThreadInput`) e si
invia `WM_PASTE`. Il primo piano del desktop non viene toccato.

Uso:
    python tools/money_paste.py "C:\\percorso\\file.qif" [--premi Importa]
"""
from __future__ import annotations

import ctypes
import sys
import time

import win32clipboard
import win32con
import win32gui
import win32process

user32 = ctypes.windll.user32
kernel32 = ctypes.windll.kernel32


def in_clipboard(testo: str) -> bool:
    for _ in range(10):
        try:
            win32clipboard.OpenClipboard()
            break
        except Exception:
            time.sleep(0.1)
    else:
        return False
    try:
        win32clipboard.EmptyClipboard()
        win32clipboard.SetClipboardData(win32con.CF_UNICODETEXT, testo)
    finally:
        win32clipboard.CloseClipboard()
    return True


def campo_nome_file(dlg: int) -> int:
    """Il campo accanto all'etichetta «Nome file:» (id 1152)."""
    trovati = []

    def cb(hwnd, _):
        if win32gui.GetClassName(hwnd) == "Edit":
            trovati.append(hwnd)
        return True

    win32gui.EnumChildWindows(dlg, cb, None)
    for h in trovati:
        if win32gui.GetDlgCtrlID(h) == 1152:
            return h
    return trovati[0] if trovati else 0


def incolla(edit: int, percorso: str) -> str:
    dlg = win32gui.GetParent(edit)
    tid = win32process.GetWindowThreadProcessId(dlg)[0]
    nostro = kernel32.GetCurrentThreadId()
    if not in_clipboard(percorso):
        return "clipboard non disponibile"
    user32.AttachThreadInput(nostro, tid, True)
    try:
        user32.SetFocus(edit)
        time.sleep(0.15)
        win32gui.SendMessage(edit, win32con.WM_SETTEXT, 0, "")
        win32gui.SendMessage(edit, win32con.WM_PASTE, 0, 0)
        time.sleep(0.2)
        testo = win32gui.GetWindowText(edit)
        if not testo:
            # seconda via: il dialogo inoltra WM_PASTE al controllo con il focus
            win32gui.SendMessage(dlg, win32con.WM_COMMAND, 0x302, edit)
            time.sleep(0.2)
            testo = win32gui.GetWindowText(edit)
        return testo
    finally:
        user32.AttachThreadInput(nostro, tid, False)


def main() -> int:
    if len(sys.argv) < 2:
        print(__doc__)
        return 2
    percorso = sys.argv[1]
    dlg = 0
    for titolo in ("Importa", "Apri", "Nuovo"):
        dlg = win32gui.FindWindow("#32770", titolo)
        if dlg:
            break
    if not dlg:
        print("nessun dialogo file aperto")
        return 1
    edit = campo_nome_file(dlg)
    if not edit:
        print("campo «Nome file» non trovato")
        return 1
    testo = incolla(edit, percorso)
    print("campo dopo l'incolla:", repr(testo))
    if "--premi" in sys.argv:
        etichetta = sys.argv[sys.argv.index("--premi") + 1]
        bottone = 0

        def kc(hwnd, _):
            nonlocal bottone
            if (
                win32gui.GetClassName(hwnd) == "ClassMoneyPushbutton"
                and etichetta.lower() in win32gui.GetWindowText(hwnd).lower()
            ):
                bottone = hwnd
            return True

        win32gui.EnumChildWindows(dlg, kc, None)
        if bottone:
            win32gui.SendMessage(bottone, win32con.BM_CLICK, 0, 0)
            print("premuto", win32gui.GetWindowText(bottone).replace("&", ""))
    return 0 if testo else 3


if __name__ == "__main__":
    raise SystemExit(main())
