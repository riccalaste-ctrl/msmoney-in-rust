# -*- coding: utf-8 -*-
"""money_ok.py — chiude i messaggi di Money e riferisce cosa resta a video.

Money 2000, avviato fuori dalla cartella registrata, mostra una finestra
d'avviso (#32770) con un solo pulsante OK. Il pulsante va premuto con
`BM_CLICK` *dopo* aver portato la finestra in primo piano: `PostMessage` da
solo non basta perché il messaggio è gestito da un altro thread.

Uso: python tools/money_ok.py [secondi_di_attesa]
"""
from __future__ import annotations

import sys
import time

import win32con
import win32gui
import win32process


def chiudi_avvisi(pid: int | None) -> int:
    chiusi = 0
    trovate: list[int] = []

    def cb(hwnd, _):
        _, p = win32process.GetWindowThreadProcessId(hwnd)
        if pid is None or p == pid:
            trovate.append(hwnd)
        return True

    win32gui.EnumWindows(cb, None)
    for hwnd in trovate:
        if win32gui.GetClassName(hwnd) != "#32770" or not win32gui.IsWindowVisible(hwnd):
            continue
        bottone = win32gui.FindWindowEx(hwnd, 0, "Button", "OK")
        win32gui.SetForegroundWindow(hwnd)
        time.sleep(0.3)
        if bottone:
            win32gui.SendMessage(bottone, win32con.BM_CLICK, 0, 0)
        else:
            win32gui.SendMessage(hwnd, win32con.WM_COMMAND, 1, 0)
        chiusi += 1
        time.sleep(0.6)
    return chiusi


def main() -> int:
    attesa = float(sys.argv[1]) if len(sys.argv) > 1 else 15.0
    print("avvisi chiusi:", chiudi_avvisi(None))
    time.sleep(attesa)
    vive: dict[int, list[tuple[str, str]]] = {}

    def cb(hwnd, _):
        _, p = win32process.GetWindowThreadProcessId(hwnd)
        if win32gui.IsWindowVisible(hwnd):
            t = win32gui.GetWindowText(hwnd)
            if t:
                vive.setdefault(p, []).append((win32gui.GetClassName(hwnd), t))
        return True

    win32gui.EnumWindows(cb, None)
    for pid, finestre in vive.items():
        for classe, titolo in finestre:
            if "Money" in classe or "Cifra" in titolo or "Money" in titolo:
                print(pid, classe, "|", titolo)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
