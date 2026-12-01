"""iue_ripristino.py — riporta le tabelle di sample.mny dentro il nostro file.

Uso:
    python tools/iue_ripristino.py [--tabella NOME ...]

Il file nostro apre la «Configurazione guidata», quello di Money no. Questo
script sostituisce nel nostro file le righe di alcune tabelle con quelle di
`assets/sample.mny` (usando `mny_copia`) e sonda le linguette d'area: quando
compaiono, il marcatore stava in una delle tabelle appena riportate.

Senza `--tabella` fa la bisezione da sola.
"""

from __future__ import annotations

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
BASE = ROOT / "dataset" / "mny" / "archivio_completo.mny"
COPIA = Path(r"C:\Users\Utente1\AppData\Local\Temp\iue_rip.mny")
LOCK = Path(r"C:\Users\Utente1\AppData\Local\Temp\iue_rip.lrd")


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
    if LOCK.exists():
        LOCK.unlink()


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
    chiudi_money()
    shutil.copy(NOSTRO, COPIA)
    if tabelle:
        esito = subprocess.run(
            [str(ROOT / "target" / "debug" / "mny_copia.exe"), str(COPIA), str(SAMPLE)] + tabelle,
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
        )
        if esito.returncode != 0:
            print("    copia fallita:", (esito.stderr or esito.stdout).strip().splitlines()[-1:])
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


# Tabelle che possono portare lo stato del documento: anagrafiche, viste,
# impostazioni e tabelle "di servizio". Le operazioni restano fuori.
TABELLE = [
    "hcli", "hclidat", "hview", "hcrit", "hsoq", "hsp", "hstmt", "hstep", "hss",
    "htmi", "htrip", "hmail", "hprovfi", "hprovpayfi", "hsvc", "htaxline",
    "hadv", "hauto", "hfi", "hproj", "hproduct", "hivty", "hportrec",
    "hposstmt", "hxmapacct", "lAdvId", "haddr", "hbgt", "hbgtitm",
    "hcat", "hpay", "hpay_2", "hpmt", "htrn", "htrnFrom", "htrn_2", "htrn_3",
    "htrn_4", "hsec", "hitm", "hlot", "hprov", "htxsrc",
    "hUKInvForm", "hUKInvOrderLine", "hUKInvPayments", "hUKInvCustomer",
    "hUKInvCompany", "hUKInvVatRate", "hUKInvItem", "hUKInvUnitDescriptions",
    "hUKInvGroup",
]


def main() -> int:
    if "--tabella" in sys.argv:
        tabelle = [sys.argv[i + 1] for i, a in enumerate(sys.argv) if a == "--tabella"]
        print(tabelle, "->", sonda(tabelle))
        return 0
    print("nostro senza ritocchi:", sonda([]))
    candidate = list(TABELLE)
    if sonda(candidate) != "normale":
        print("riportando tutte le tabelle di stato il file resta sulla guidata")
        return 1
    print(f"tutte ({len(candidate)}) -> normale; bisezione")
    while len(candidate) > 1:
        meta = max(1, len(candidate) // 2)
        primo, secondo = candidate[:meta], candidate[meta:]
        esito = sonda(primo)
        print(f"  {len(primo)} {primo[:4]}… -> {esito}")
        if esito == "normale":
            candidate = primo
        else:
            candidate = secondo
    print("marcatore:", candidate[0], "->", sonda(candidate))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
