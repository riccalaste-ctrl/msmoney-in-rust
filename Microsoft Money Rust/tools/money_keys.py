# -*- coding: utf-8 -*-
"""money_keys.py — manda tasti a Microsoft Money e fotografa lo schermo.

Money 2000 è un'applicazione MFC: i menu si aprono con Alt+lettera e si
percorrono con le frecce. Per pilotarla serve portarla in primo piano e usare
`SendInput` (non `PostMessage`, che i menu non lo accettano).

Uso:
    python tools/money_keys.py "ALT+F"            # apre il menu File
    python tools/money_keys.py "DOWN DOWN ENTER"  # naviga e conferma
    python tools/money_keys.py --screen out.png   # fotografa lo schermo
    python tools/money_keys.py --windows          # elenca le finestre di Money

Le stringhe di tasto sono separate da spazi; "ALT+F" = Alt insieme a F.
"""
from __future__ import annotations

import ctypes
import sys
import time
from ctypes import wintypes

import win32gui
import win32process

user32 = ctypes.windll.user32
VK = {
    "ALT": 0x12, "CTRL": 0x11, "SHIFT": 0x10, "ENTER": 0x0D, "TAB": 0x09,
    "ESC": 0x1B, "DOWN": 0x28, "UP": 0x26, "LEFT": 0x25, "RIGHT": 0x27,
    "SPACE": 0x20, "BACK": 0x08, "DEL": 0x2E, "F4": 0x73, "F12": 0x7B,
}
for c in "ABCDEFGHIJKLMNOPQRSTUVWXYZ":
    VK[c] = ord(c)
for n in "0123456789":
    VK[n] = ord(n)

INPUT_KEYBOARD = 1
KEYEVENTF_KEYUP = 0x0002
KEYEVENTF_UNICODE = 0x0004


class KEYBDINPUT(ctypes.Structure):
    _fields_ = [("wVk", wintypes.WORD), ("wScan", wintypes.WORD),
                ("dwFlags", wintypes.DWORD), ("time", wintypes.DWORD),
                ("dwExtraInfo", ctypes.POINTER(ctypes.c_ulong))]


class INPUT(ctypes.Structure):
    class _U(ctypes.Union):
        _fields_ = [("ki", KEYBDINPUT)]
    _anonymous_ = ("u",)
    _fields_ = [("type", wintypes.DWORD), ("u", _U)]


def premi(codici: list[int]) -> None:
    for codice in codici:
        for flags in (0, KEYEVENTF_KEYUP):
            inp = INPUT(type=INPUT_KEYBOARD)
            inp.ki = KEYBDINPUT(codice, 0, flags, 0, None)
            user32.SendInput(1, ctypes.byref(inp), ctypes.sizeof(INPUT))
            time.sleep(0.02)


def finestra_money() -> int:
    """La finestra principale di Money (anche se è dietro)."""
    trovata: list[int] = []

    def cb(hwnd, _):
        classe = win32gui.GetClassName(hwnd)
        titolo = win32gui.GetWindowText(hwnd)
        if classe == "MSMoney Frame" or "Microsoft Money" in titolo:
            trovata.append(hwnd)
        return True

    win32gui.EnumWindows(cb, None)
    for hwnd in trovata:
        if win32gui.GetClassName(hwnd) == "MSMoney Frame":
            return hwnd
    return trovata[0] if trovata else 0


def elenca() -> None:
    def cb(hwnd, _):
        if win32gui.IsWindowVisible(hwnd):
            classe = win32gui.GetClassName(hwnd)
            titolo = win32gui.GetWindowText(hwnd)
            if "Money" in classe or "Money" in titolo:
                _, pid = win32process.GetWindowThreadProcessId(hwnd)
                print(hwnd, pid, classe, "|", titolo)
        return True

    win32gui.EnumWindows(cb, None)


def sequenza(testo: str) -> None:
    hwnd = finestra_money()
    if not hwnd:
        print("finestra di Money non trovata")
        return
    try:
        win32gui.ShowWindow(hwnd, 9)  # SW_RESTORE
        win32gui.SetForegroundWindow(hwnd)
    except Exception as e:
        print("primo piano negato:", e)
    time.sleep(0.4)
    for passo in testo.split():
        parti = [VK[p] for p in passo.split("+")]
        mods, tasto = parti[:-1], parti[-1]
        premi(mods + [tasto] + mods)
        time.sleep(0.35)
        print("inviato", passo)


def schermo(percorso: str) -> None:
    from PIL import ImageGrab

    ImageGrab.grab().save(percorso)
    print("schermo ->", percorso)


def main() -> int:
    if "--windows" in sys.argv:
        elenca()
        return 0
    if "--screen" in sys.argv:
        schermo(sys.argv[sys.argv.index("--screen") + 1])
        return 0
    if len(sys.argv) < 2:
        print(__doc__)
        return 2
    sequenza(" ".join(sys.argv[1:]))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
