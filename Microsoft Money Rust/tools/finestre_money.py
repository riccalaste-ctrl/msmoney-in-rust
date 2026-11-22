# -*- coding: utf-8 -*-
"""finestre_money.py — apre un file .mny in secondo piano e stampa le finestre.

Serve a capire *cosa* mostra Money quando `fattura_stato.py` risponde «Money non
ha aperto la finestra»: elenca ogni finestra di primo livello del processo con
titolo, classe, visibilità e testo dei figli immediati.

Uso:
    python tools/finestre_money.py <file.mny> [attesa_secondi]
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
import golden  # noqa: E402  (trova la cartella dell'eseguibile come gli altri strumenti)

MONEY = golden.EXE_DIR / "msmoney.exe"


def main() -> None:
    if len(sys.argv) < 2:
        print("uso: finestre_money.py <file.mny> [attesa]")
        return
    file = sys.argv[1]
    attesa = int(sys.argv[2]) if len(sys.argv) > 2 else 30
    processo = subprocess.Popen(
        [str(MONEY), file],
        cwd=str(MONEY.parent),
        creationflags=0x08000000 | 0x00000008,  # CREATE_NO_WINDOW | DETACHED_PROCESS
        close_fds=True,
    )
    print(f"avviato pid {processo.pid}, attendo {attesa} s")
    time.sleep(attesa)
    finestre: list[tuple[int, str, str, bool]] = []

    def raccogli(hwnd: int, _) -> None:
        _, pid = win32process.GetWindowThreadProcessId(hwnd)
        if pid != processo.pid:
            return
        titolo = win32gui.GetWindowText(hwnd)
        classe = win32gui.GetClassName(hwnd)
        visibile = bool(win32gui.IsWindowVisible(hwnd))
        finestre.append((hwnd, titolo, classe, visibile))

    win32gui.EnumWindows(raccogli, None)
    for hwnd, titolo, classe, visibile in finestre:
        figli: list[str] = []

        def sotto(h: int, _) -> None:
            testo = win32gui.GetWindowText(h)
            if testo:
                figli.append(f"{win32gui.GetClassName(h)}:{testo}")

        win32gui.EnumChildWindows(hwnd, sotto, None)
        print(f"hwnd {hwnd} visibile={visibile} classe={classe!r} titolo={titolo!r}")
        for figlio in figli[:12]:
            print(f"   {figlio}")
    if not finestre:
        print("nessuna finestra del processo")
    for hwnd, _, _, _ in finestre:
        try:
            win32api.PostMessage(hwnd, win32con.WM_CLOSE, 0, 0)
        except Exception:
            pass
    time.sleep(2)
    processo.kill()


if __name__ == "__main__":
    main()
