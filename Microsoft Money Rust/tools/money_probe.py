# -*- coding: utf-8 -*-
"""money_probe.py — avvia Money 2000 da una cartella e riferisce cosa succede.

Serve a trovare l'installazione che *apre davvero* un archivio, invece di
indovinare: per ogni candidato si avvia il processo, si aspettano N secondi e si
elencano le finestre del suo PID (titolo e classe). Se compare un dialogo, se ne
leggono i testi, così si sa se Money chiede qualcosa o rifiuta il file.

Uso:
    python tools/money_probe.py ARCHIVIO.mny [cartella1 cartella2 ...]
"""
from __future__ import annotations

import subprocess
import sys
import time
from pathlib import Path

import win32gui
import win32process

CANDIDATI = [
    r"C:\Money2000\System",
    r"C:\Program Files (x86)\Microsoft Money 2000\System",
]


def finestre_di(pid: int) -> list[tuple[int, str, str]]:
    trovate: list[tuple[int, str, str]] = []

    def cb(hwnd, _):
        _, p = win32process.GetWindowThreadProcessId(hwnd)
        if p == pid and win32gui.IsWindowVisible(hwnd):
            trovate.append((hwnd, win32gui.GetClassName(hwnd), win32gui.GetWindowText(hwnd)))
        return True

    win32gui.EnumWindows(cb, None)
    return trovate


def testi_del_dialogo(hwnd: int) -> list[str]:
    testi: list[str] = []

    def cb(k, _):
        t = win32gui.GetWindowText(k)
        if t.strip():
            testi.append(f"{win32gui.GetClassName(k)}: {t}")
        return True

    win32gui.EnumChildWindows(hwnd, cb, None)
    return testi


def prova(cartella: str, archivio: Path, attesa: float) -> bool:
    exe = Path(cartella) / "msmoney.exe"
    if not exe.is_file():
        print(f"  {exe}: assente")
        return False
    print(f"== {exe}")
    proc = subprocess.Popen(
        [str(exe), str(archivio)],
        cwd=str(exe.parent),
        creationflags=subprocess.DETACHED_PROCESS | subprocess.CREATE_NEW_PROCESS_GROUP,
    )
    time.sleep(attesa)
    codice = proc.poll()
    print(f"  pid {proc.pid}: {'uscito, codice ' + str(codice) if codice is not None else 'vivo'}")
    for hwnd, classe, titolo in finestre_di(proc.pid):
        print(f"  finestra {hwnd} [{classe}] {titolo!r}")
        for testo in testi_del_dialogo(hwnd)[:6]:
            print(f"     {testo}")
    if codice is None:
        print("  -> APERTO")
        return True
    return False


def main() -> int:
    if len(sys.argv) < 2:
        print(__doc__)
        return 2
    archivio = Path(sys.argv[1]).resolve()
    cartelle = sys.argv[2:] or CANDIDATI
    for cartella in cartelle:
        if prova(cartella, archivio, 12):
            return 0
    return 1


if __name__ == "__main__":
    raise SystemExit(main())
