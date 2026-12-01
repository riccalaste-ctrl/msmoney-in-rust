# -*- coding: utf-8 -*-
"""money_filedlg.py — scrive un percorso nel dialogo file di Money.

Il dialogo «Importa» di Money non accetta `WM_SETTEXT` sul campo «Nome file»:
il controllo gestisce il testo solo quando ha il focus, e il focus non si può
dare a una finestra di un altro processo senza agganciarsi alla sua coda di
input. `AttachThreadInput` fa esattamente questo: si unisce la coda del nostro
thread a quella di Money, si dà il focus al campo, si scrivono i caratteri e ci
si stacca. La finestra **non** viene portata in primo piano, quindi la tastiera
dell'utente resta dov'è.

Uso:
    python tools/money_filedlg.py "C:\\percorso\\file.qif" [--premi Importa]
"""
from __future__ import annotations

import ctypes
import sys
import time

import win32api
import win32con
import win32gui
import win32process

user32 = ctypes.windll.user32
kernel32 = ctypes.windll.kernel32


def aggancia(pid: int):
    """Aggancia la coda di input del nostro thread a quella di Money."""
    nostro = kernel32.GetCurrentThreadId()
    loro = None
    def cb(hwnd, _):
        nonlocal loro
        _, p = win32process.GetWindowThreadProcessId(hwnd)
        if p == pid:
            loro = win32process.GetWindowThreadProcessId(hwnd)[0]
        return True
    win32gui.EnumWindows(cb, None)
    if loro is None:
        return nostro, None
    user32.AttachThreadInput(nostro, loro, True)
    return nostro, loro


def scrivi(edit: int, testo: str) -> None:
    win32gui.SetFocus(edit)
    time.sleep(0.1)
    win32gui.SendMessage(edit, win32con.WM_SETTEXT, 0, "")
    for ch in testo:
        win32gui.SendMessage(edit, win32con.WM_CHAR, ord(ch), 1)
    time.sleep(0.2)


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
    pid = win32process.GetWindowThreadProcessId(dlg)[1]
    campi = []
    def cb(hwnd, _):
        if win32gui.GetClassName(hwnd) == "Edit":
            campi.append(hwnd)
        return True
    win32gui.EnumChildWindows(dlg, cb, None)
    if not campi:
        print("nessun campo di testo nel dialogo")
        return 1
    edit = campi[0]
    nostro, loro = aggancia(pid)
    try:
        scrivi(edit, percorso)
        print("testo nel campo:", repr(win32gui.GetWindowText(edit)))
    finally:
        if loro:
            user32.AttachThreadInput(nostro, loro, False)
    if "--premi" in sys.argv:
        etichetta = sys.argv[sys.argv.index("--premi") + 1]
        bottone = 0
        def kc(hwnd, _):
            nonlocal bottone
            if win32gui.GetClassName(hwnd) == "ClassMoneyPushbutton" and etichetta.lower() in win32gui.GetWindowText(hwnd).lower():
                bottone = hwnd
            return True
        win32gui.EnumChildWindows(dlg, kc, None)
        if bottone:
            win32gui.SendMessage(bottone, win32con.BM_CLICK, 0, 0)
            print("premuto", win32gui.GetWindowText(bottone))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
