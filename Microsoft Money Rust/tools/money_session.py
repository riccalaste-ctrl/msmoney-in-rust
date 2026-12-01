# -*- coding: utf-8 -*-
"""money_session.py — apre un archivio nell'originale e riferisce cosa succede.

Fa la sequenza che serve per pilotare Money 2000 senza interfaccia:

1. salva i valori di registro che Money usa all'avvio (``CurrentFile`` e
   ``MruFile*``) così la macchina torna com'era;
2. punta ``CurrentFile`` all'archivio richiesto — Money, se il file manca,
   apre un avviso di percorso sbagliato e poi esce;
3. avvia ``msmoney.exe`` dalla cartella indicata, con l'archivio come argomento;
4. chiude gli avvisi ``#32770`` con ``BM_CLICK`` (dopo il primo piano) e
   riferisce finestre e testi rimasti.

Uso:
    python tools/money_session.py ARCHIVIO.mny --exe "C:\\Money2000\\System\\msmoney.exe" [--attesa 20]
    python tools/money_session.py --ripristina
"""
from __future__ import annotations

import argparse
import json
import subprocess
import sys
import time
from pathlib import Path

import win32con
import win32gui
import win32process
import winreg

ROOT = Path(__file__).resolve().parent.parent
BACKUP = ROOT / "dataset" / "mny" / "registro_prima.json"
CHIAVE = (winreg.HKEY_CURRENT_USER, r"Software\Microsoft\Money\8.0")
VALORI = ("CurrentFile", "MruFile0", "MruFile1", "MruFile2", "MruFile3")


def leggi() -> dict:
    dati = {}
    with winreg.OpenKey(*CHIAVE, 0, winreg.KEY_READ) as k:
        for nome in VALORI:
            try:
                dati[nome] = winreg.QueryValueEx(k, nome)[0]
            except OSError:
                pass
    return dati


def scrivi(valori: dict) -> None:
    with winreg.OpenKey(*CHIAVE, 0, winreg.KEY_WRITE) as k:
        for nome, valore in valori.items():
            winreg.SetValueEx(k, nome, 0, winreg.REG_SZ, valore)


def salva_backup() -> dict:
    dati = leggi()
    BACKUP.parent.mkdir(parents=True, exist_ok=True)
    BACKUP.write_text(json.dumps(dati, ensure_ascii=False, indent=1), encoding="utf-8")
    return dati


def chiudi_avvisi(pid: int) -> list[str]:
    """Chiude i #32770 del processo e torna i testi che aveva."""
    testi: list[str] = []
    finestre: list[int] = []

    def cb(hwnd, _):
        _, p = win32process.GetWindowThreadProcessId(hwnd)
        if p == pid:
            finestre.append(hwnd)
        return True

    win32gui.EnumWindows(cb, None)
    for hwnd in finestre:
        if win32gui.GetClassName(hwnd) != "#32770" or not win32gui.IsWindowVisible(hwnd):
            continue
        letto = []

        def kc(k, _):
            t = win32gui.GetWindowText(k)
            if t.strip():
                letto.append(t)
            return True

        win32gui.EnumChildWindows(hwnd, kc, None)
        testi.extend(letto)
        bottone = win32gui.FindWindowEx(hwnd, 0, "Button", "OK")
        try:
            win32gui.SetForegroundWindow(hwnd)
        except Exception:
            pass
        time.sleep(0.3)
        if bottone:
            win32gui.SendMessage(bottone, win32con.BM_CLICK, 0, 0)
        else:
            win32gui.SendMessage(hwnd, win32con.WM_COMMAND, 1, 0)
        time.sleep(0.5)
    return testi


def stato(pid: int) -> list[tuple[str, str]]:
    trovate: list[tuple[str, str]] = []

    def cb(hwnd, _):
        _, p = win32process.GetWindowThreadProcessId(hwnd)
        if p == pid and win32gui.IsWindowVisible(hwnd):
            t = win32gui.GetWindowText(hwnd)
            if t:
                trovate.append((win32gui.GetClassName(hwnd), t))
        return True

    win32gui.EnumWindows(cb, None)
    return trovate


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("archivio", nargs="?")
    ap.add_argument("--exe", default=r"C:\Money2000\System\msmoney.exe")
    ap.add_argument("--attesa", type=float, default=20.0)
    ap.add_argument("--ripristina", action="store_true")
    a = ap.parse_args()

    if a.ripristina:
        if BACKUP.is_file():
            scrivi(json.loads(BACKUP.read_text(encoding="utf-8")))
            print("registro ripristinato")
        return 0

    if not a.archivio:
        print(__doc__)
        return 2
    archivio = Path(a.archivio).resolve()
    prima = salva_backup()
    print(f"registro salvato in {BACKUP.name}: {list(prima)}")
    scrivi({"CurrentFile": str(archivio), "MruFile0": str(archivio)})

    exe = Path(a.exe)
    proc = subprocess.Popen(
        [str(exe), str(archivio)],
        cwd=str(exe.parent),
        creationflags=subprocess.DETACHED_PROCESS | subprocess.CREATE_NEW_PROCESS_GROUP,
    )
    print(f"avviato pid {proc.pid} da {exe.parent}")
    time.sleep(6)
    for testo in chiudi_avvisi(proc.pid):
        print("  avviso:", testo[:120])
    time.sleep(a.attesa)
    for testo in chiudi_avvisi(proc.pid):
        print("  avviso:", testo[:120])

    codice = proc.poll()
    print("processo:", "uscito" if codice is not None else "vivo", codice if codice is not None else "")
    for classe, titolo in stato(proc.pid):
        print(f"  finestra [{classe}] {titolo!r}")
    (ROOT / "dataset" / "mny" / "pid.txt").write_text(str(proc.pid), encoding="utf-8")
    return 0 if codice is None else 1


if __name__ == "__main__":
    raise SystemExit(main())
