# -*- coding: utf-8 -*-
"""ripara_money.py — fa fare a Money la verifica di un archivio e lo salva.

Quando un `.mny` porta il segno «il file non è stato chiuso prima di uscire dal
programma», Money apre un dialogo con Sì/No prima di mostrare qualunque pagina:
finché non si risponde Sì nessuna area si apre, e `fattura_stato.py` finisce con
«Money non ha aperto la finestra». Questo strumento risponde Sì con
`WM_COMMAND IDYES` (senza mouse, senza portare Money in primo piano), aspetta la
verifica, legge i testi della finestra e chiude con `WM_CLOSE`.

Uso:
    python tools/ripara_money.py <file.mny> [attesa_dialogo] [attesa_verifica]
"""

from __future__ import annotations

import subprocess
import sys
import time
from pathlib import Path

import win32api
import win32con
import win32gui
import win32process

sys.path.insert(0, str(Path(__file__).resolve().parent))
import golden  # noqa: E402

MONEY = golden.EXE_DIR / "msmoney.exe"
IDYES = 6

def testo_finestra(hwnd: int) -> list[str]:
    """Tutti i testi dei figli (anche annidati) di una finestra."""
    testi: list[str] = []

    def scorri(h: int, _) -> None:
        try:
            testo = win32gui.GetWindowText(h)
        except Exception:
            testo = ""
        if testo:
            testi.append(testo)

    win32gui.EnumChildWindows(hwnd, scorri, None)
    return testi


def main() -> None:
    if len(sys.argv) < 2:
        print("uso: ripara_money.py <file.mny> [attesa_dialogo] [attesa_verifica]")
        return
    file = sys.argv[1]
    attesa_dialogo = int(sys.argv[2]) if len(sys.argv) > 2 else 20
    attesa_verifica = int(sys.argv[3]) if len(sys.argv) > 3 else 60
    processo = subprocess.Popen(
        [str(MONEY), file],
        cwd=str(MONEY.parent),
        creationflags=0x08000000 | 0x00000008,
        close_fds=True,
    )
    print(f"avviato pid {processo.pid}")
    time.sleep(attesa_dialogo)

    finestre: list[tuple[int, str, str, bool]] = []

    def raccogli(hwnd: int, _) -> None:
        _, pid = win32process.GetWindowThreadProcessId(hwnd)
        if pid != processo.pid:
            return
        finestre.append(
            (
                hwnd,
                win32gui.GetWindowText(hwnd),
                win32gui.GetClassName(hwnd),
                bool(win32gui.IsWindowVisible(hwnd)),
            )
        )

    win32gui.EnumWindows(raccogli, None)
    principale = None
    for hwnd, titolo, classe, visibile in finestre:
        if classe == "#32770" and visibile:
            testi = testo_finestra(hwnd)
            print(f"dialogo {hwnd}: {' | '.join(t[:90] for t in testi[:3])}")
            win32api.PostMessage(hwnd, win32con.WM_COMMAND, IDYES, 0)
            print("risposto Sì")
        elif classe == "MSMoney Frame":
            principale = hwnd
    if principale is None:
        print("nessuna finestra principale")
    time.sleep(attesa_verifica)

    for hwnd, titolo, classe, visibile in finestre:
        if classe == "MSMoney Frame":
            print(f"finestra principale visibile={visibile}")
            testi = testo_finestra(hwnd)
            print("TESTI:", " | ".join(t[:160] for t in testi[:40]))
    for hwnd, _, _, _ in finestre:
        try:
            win32api.PostMessage(hwnd, win32con.WM_CLOSE, 0, 0)
        except Exception:
            pass
    time.sleep(6)
    processo.kill()


if __name__ == "__main__":
    main()
