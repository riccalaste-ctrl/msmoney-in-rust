"""prova_apertura.py — dice che pagina mostra Money aprendo un archivio, e chiude pulito.

Uso:
    python tools/prova_apertura.py ARCHIVIO.mny

Apre l'archivio, aspetta la finestra principale e risponde una riga sola:

    AREE      la finestra principale (schermata iniziale, aree raggiungibili)
    GUIDA     la Configurazione guidata (c'è il pulsante «Inizio»)
    DIALOGO   una finestra di avviso di Money (es. «file non chiuso prima»)
    NESSUNA   Money non ha aperto niente

Poi chiude Money con `WM_CLOSE` e risponde «Non eseguire» al backup, così
l'apertura successiva non trova il dialogo del file rimasto aperto.
"""

from __future__ import annotations

import subprocess
import sys
import time

import win32api
import win32con
import win32gui


def finestre(titolo: str, classe: str | None = None) -> list[int]:
    out: list[int] = []

    def cb(h, _):
        t = win32gui.GetWindowText(h)
        if win32gui.IsWindowVisible(h) and titolo in t:
            if classe is None or win32gui.GetClassName(h) == classe:
                out.append(h)
        return True

    win32gui.EnumWindows(cb, None)
    return out


def clicca(h: int) -> None:
    l, t, r, b = win32gui.GetWindowRect(h)
    win32api.SetCursorPos(((l + r) // 2, (t + b) // 2))
    time.sleep(0.2)
    win32api.mouse_event(win32con.MOUSEEVENTF_LEFTDOWN, 0, 0, 0, 0)
    win32api.mouse_event(win32con.MOUSEEVENTF_LEFTUP, 0, 0, 0, 0)


def premi(testo: str) -> bool:
    trovati: list[int] = []

    def cb(h, _):
        if win32gui.IsWindowVisible(h) and win32gui.GetClassName(h) == "ClassMoneyPushbutton":
            if testo in win32gui.GetWindowText(h).replace("&", "").lower():
                trovati.append(h)
        return True

    for w in finestre("Microsoft Money"):
        win32gui.EnumChildWindows(w, cb, None)
    for h in trovati:
        clicca(h)
        return True
    return False


def pagina() -> str:
    frame = finestre("Microsoft Money", "MSMoney Frame")
    if frame:
        stato = {"inizio": False}
        h = frame[0]

        def cb(w, _):
            if not win32gui.IsWindowVisible(w):
                return True
            if win32gui.GetClassName(w) == "ClassMoneyPushbutton":
                if "inizio" in win32gui.GetWindowText(w).replace("&", "").lower():
                    stato["inizio"] = True
            return True

        win32gui.EnumChildWindows(h, cb, None)
        return "GUIDA" if stato["inizio"] else "AREE"
    if finestre("Money"):
        return "DIALOGO"
    return "NESSUNA"


def chiudi() -> None:
    for _ in range(20):
        frame = finestre("Microsoft Money", "MSMoney Frame")
        if frame:
            win32api.PostMessage(frame[0], win32con.WM_CLOSE, 0, 0)
        time.sleep(2)
        premi("non eseguire")
        if not finestre("Microsoft Money"):
            return


def main() -> int:
    if len(sys.argv) < 2:
        print(__doc__)
        return 2
    # Money non deve essere già aperto: chiude quello che c'è.
    subprocess.run([sys.executable, "tools/prova_filtri_ui.py", "chiudi"], capture_output=True)
    subprocess.run([sys.executable, "tools/prova_filtri_ui.py", "apri", sys.argv[1]], capture_output=True)
    esito = "NESSUNA"
    for _ in range(8):
        time.sleep(3)
        esito = pagina()
        if esito != "NESSUNA":
            break
    print(esito)
    chiudi()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
