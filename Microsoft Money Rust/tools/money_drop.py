# -*- coding: utf-8 -*-
"""money_drop.py — rilascia un file su una finestra di Money via WM_DROPFILES.

Nessuna tastiera e nessun primo piano: si costruisce la struttura `DROPFILES`
nella memoria di Money (`VirtualAllocEx` + `WriteProcessMemory`) e si invia
`WM_DROPFILES` alla finestra. Prima si chiama `DragAcceptFiles`, altrimenti la
finestra ignora il messaggio.

Uso:
    python tools/money_drop.py "C:\\percorso\\file.qif" [--classe "MSMoney Frame"]
"""
from __future__ import annotations

import ctypes
import sys
import time
from ctypes import wintypes

import win32gui
import win32process

user32 = ctypes.windll.user32
shell32 = ctypes.windll.shell32
kernel32 = ctypes.windll.kernel32

WM_DROPFILES = 0x0233
GMEM_MOVEABLE = 0x0002
PROCESS_ALL_ACCESS = 0x1F0FFF


class DROPFILES(ctypes.Structure):
    _fields_ = [
        ("pFiles", wintypes.DWORD),
        ("pt", wintypes.POINT),
        ("fNC", wintypes.BOOL),
        ("fWide", wintypes.BOOL),
    ]


def finestra(classe: str) -> int:
    trovate = []

    def cb(hwnd, _):
        if win32gui.GetClassName(hwnd) == classe:
            trovate.append(hwnd)
        return True

    win32gui.EnumWindows(cb, None)
    return trovate[0] if trovate else 0


def rilascia(hwnd: int, percorso: str) -> bool:
    """Mette il percorso nella memoria di Money come elenco di file rilasciati."""
    _, pid = win32process.GetWindowThreadProcessId(hwnd)
    handle = kernel32.OpenProcess(PROCESS_ALL_ACCESS, False, pid)
    if not handle:
        print("OpenProcess fallito:", ctypes.get_last_error())
        return False
    testa = ctypes.sizeof(DROPFILES)
    dati = percorso.encode("utf-16-le") + b"\x00\x00\x00\x00"  # doppio NUL finale
    totale = testa + len(dati)
    remoto = kernel32.VirtualAllocEx(handle, None, totale, 0x1000, 0x04)
    if not remoto:
        print("VirtualAllocEx fallito:", ctypes.get_last_error())
        kernel32.CloseHandle(handle)
        return False
    struttura = DROPFILES(testa, wintypes.POINT(0, 0), False, True)
    scritti = ctypes.c_size_t(0)
    kernel32.WriteProcessMemory(handle, remoto, ctypes.byref(struttura), testa, ctypes.byref(scritti))
    kernel32.WriteProcessMemory(
        handle, remoto + testa, dati, len(dati), ctypes.byref(scritti)
    )
    win32gui.SendMessage(hwnd, WM_DROPFILES, remoto, 0)
    # La finestra legge la struttura durante l'elaborazione: si libera dopo.
    time.sleep(1)
    kernel32.VirtualFreeEx(handle, remoto, 0, 0x8000)
    kernel32.CloseHandle(handle)
    return True


def main() -> int:
    if len(sys.argv) < 2:
        print(__doc__)
        return 2
    percorso = sys.argv[1]
    classe = "MSMoney Frame"
    if "--classe" in sys.argv:
        classe = sys.argv[sys.argv.index("--classe") + 1]
    hwnd = finestra(classe)
    if not hwnd:
        print("finestra non trovata:", classe)
        return 1
    shell32.DragAcceptFiles(hwnd, True)
    print("finestra", hwnd, win32gui.GetWindowText(hwnd)[:50])
    if not rilascia(hwnd, percorso):
        return 1
    print("WM_DROPFILES inviato con", percorso)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
