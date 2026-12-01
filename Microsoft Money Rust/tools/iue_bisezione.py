"""iue_bisezione.py — quale tabella fa comparire la Configurazione guidata?

Uso:
    python tools/iue_bisezione.py [--tabella NOME ...]

Parte da `assets/sample.mny` (che apre con le sei linguette) e sostituisce,
con `mny_copia`, le righe delle tabelle indicate con quelle del nostro
`dataset/mny/dataset_nostro.mny`. Apre il risultato in Money e dice se le
linguette d'area ci sono: se spariscono, il marcatore della «Configurazione
guidata» è in una di quelle tabelle.

Senza `--tabella` fa la bisezione da sola sulle tabelle che il generatore
scrive, mezza alla volta, fino a una sola tabella. Chiude Money e toglie il
lock `.lrd` a ogni giro.
"""

from __future__ import annotations

import ctypes
import shutil
import subprocess
import sys
import time
from pathlib import Path

sys.path.insert(0, "tools")

import win32gui

import golden
import nav

ROOT = Path(".").resolve()
SAMPLE = ROOT / "assets" / "sample.mny"
NOSTRO = ROOT / "dataset" / "mny" / "dataset_nostro.mny"
COPIA = Path(r"C:\Users\Utente1\AppData\Local\Temp\iue_bisect.mny")
COPIA_LRD = Path(r"C:\Users\Utente1\AppData\Local\Temp\iue_bisect.lrd")
COPIA_MBF = Path(r"C:\Users\Utente1\AppData\Local\Temp\iue_bisect.mbf")

# Tabelle che il nostro generatore riscrive e che possono portare stato.
TABELLE = [
    "hacct", "hacct_2", "hcat", "hpay", "hpay_2", "htrn", "htrnFrom", "htrn_2",
    "htrn_3", "htrn_4", "hbgt", "hbgtitm", "hcrit", "hview", "hsp", "hitm",
    "hsec", "hsoq", "haddr", "hmail", "hstep", "hstmt", "htmi", "htrip",
    "hproduct", "hproj", "hprovfi", "hprovpayfi", "hss", "hsvc", "htaxline",
    "hxmapacct", "lAdvId", "hfi", "hlot", "hportrec", "hposstmt", "hivty",
    "hclidat", "hUKInvCustomer", "hUKInvCompany", "hUKInvVatRate", "hUKInvItem",
    "hUKInvUnitDescriptions", "hUKInvGroup", "hUKInvShipBy",
]


def chiudi_money() -> None:
    out = subprocess.run(
        ["tasklist", "/FI", "IMAGENAME eq msmoney.exe", "/FO", "CSV", "/NH"],
        capture_output=True,
        text=True,
    ).stdout
    for riga in out.splitlines():
        parti = [p.strip('"') for p in riga.split('","')]
        if len(parti) > 1 and parti[0].lower() == "msmoney.exe":
            subprocess.run(["taskkill", "/PID", parti[1], "/F"], capture_output=True)
    time.sleep(2)
    for lock in (COPIA_LRD, COPIA_MBF):
        if lock.exists():
            lock.unlink()


def finestra(titolo: str) -> int:
    trovata = []

    def cb(h, _):
        if win32gui.IsWindowVisible(h) and win32gui.GetClassName(h) == "MSMoney Frame":
            if titolo.lower() in win32gui.GetWindowText(h).lower():
                trovata.append(h)
        return True

    win32gui.EnumWindows(cb, None)
    return trovata[0] if trovata else 0


def sonda(tabelle: list[str]) -> str:
    """Copia le tabelle in una copia pulita di sample e dice com'è il file."""
    chiudi_money()
    shutil.copy(SAMPLE, COPIA)
    if tabelle:
        esito = subprocess.run(
            [str(ROOT / "target" / "debug" / "mny_copia.exe"), str(COPIA), str(NOSTRO)] + tabelle,
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
        )
        if esito.returncode != 0:
            return "copia-fallita"
    proc = subprocess.Popen([str(golden.EXE_DIR / "msmoney.exe"), str(COPIA)], cwd=str(golden.APP))
    hwnd = 0
    try:
        fine = time.time() + 60
        while time.time() < fine:
            if proc.poll() is not None:
                return "chiuso"
            hwnd = finestra(COPIA.stem)
            if hwnd:
                break
            time.sleep(1)
        if not hwnd:
            return "non-aperto"
        time.sleep(6)
        nav.resize_client(hwnd, 1360, 725)
        nav.park(hwnd)
        time.sleep(1)
        linguette = golden.area_tabs(hwnd)
        if len(linguette) >= 6:
            return "normale"
        if linguette:
            return "linguette-" + ",".join(linguette)
        return "guidata"
    finally:
        if hwnd:
            win32gui.PostMessage(hwnd, 0x0010, 0, 0)
        time.sleep(2)
        if proc.poll() is None:
            subprocess.run(["taskkill", "/PID", str(proc.pid), "/F"], capture_output=True)
        chiudi_money()


def main() -> int:
    if "--tabella" in sys.argv:
        tabelle = [sys.argv[i + 1] for i, a in enumerate(sys.argv) if a == "--tabella"]
        print(tabelle, "->", sonda(tabelle))
        return 0
    print("riferimento sample:", sonda([]))
    candidate = list(TABELLE)
    if sonda(candidate) == "normale":
        print("con tutte le tabelle il file resta normale: il marcatore non è fra queste")
        return 1
    print(f"tutte ({len(candidate)}) -> guidata; bisezione")
    while len(candidate) > 1:
        meta = len(candidate) // 2
        primo, secondo = candidate[:meta], candidate[meta:]
        esito = sonda(primo)
        print(f"  {len(primo)} tabelle {primo[:3]}… -> {esito}")
        if esito == "normale":
            candidate = secondo
        else:
            candidate = primo
    print("marcatore nella tabella:", candidate[0])
    print("conferma singola ->", sonda(candidate))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
