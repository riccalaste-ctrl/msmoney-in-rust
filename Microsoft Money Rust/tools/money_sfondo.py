"""money_sfondo.py — apre Money fuori dallo schermo, legge la pagina e chiude.

Uso:
    python tools/money_sfondo.py ARCHIVIO.mny

Apre l'archivio con Money, porta subito la finestra fuori dall'area visibile e
dietro le altre (`SWP_NOACTIVATE`, niente primo piano) così il computer resta
utilizzabile mentre il test gira, e risponde una riga sola:

    AREE      finestra principale (schermata iniziale, aree raggiungibili)
    GUIDA     Configurazione guidata (c'è il pulsante «Inizio»)
    DIALOGO   finestra di avviso di Money (es. «file non chiuso prima»)
    NESSUNA   Money non ha aperto niente

Alla fine chiude Money e risponde «Non eseguire» al backup senza toccare il
mouse: il comando va al pulsante con `WM_COMMAND`, quindi il cursore e il fuoco
delle finestre restano dove sono.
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

sys.path.insert(0, "tools")

import golden  # noqa: E402

OFF_SCREEN = (3000, 3000)


def frame_di(pid: int) -> int:
    trovati: list[int] = []

    def cb(h, _):
        if win32gui.GetClassName(h) == "MSMoney Frame" and win32gui.IsWindowVisible(h):
            if win32process.GetWindowThreadProcessId(h)[1] == pid:
                trovati.append(h)
        return True

    win32gui.EnumWindows(cb, None)
    return trovati[0] if trovati else None


def in_sfondo(h: int) -> None:
    win32gui.SetWindowPos(
        h,
        win32con.HWND_BOTTOM,
        OFF_SCREEN[0],
        OFF_SCREEN[1],
        0,
        0,
        win32con.SWP_NOSIZE | win32con.SWP_NOACTIVATE,
    )


def finestre_money() -> list[int]:
    out: list[int] = []

    def cb(h, _):
        t = win32gui.GetWindowText(h)
        if win32gui.IsWindowVisible(h) and "Money" in t:
            out.append(h)
        return True

    win32gui.EnumWindows(cb, None)
    return out


def pagina() -> str:
    frame = None

    def cb(h, _):
        nonlocal frame
        if win32gui.IsWindowVisible(h) and win32gui.GetClassName(h) == "MSMoney Frame":
            frame = h
        return True

    win32gui.EnumWindows(cb, None)
    if frame:
        in_sfondo(frame)
        stato = {"inizio": False}

        def figlio(w, _):
            if not win32gui.IsWindowVisible(w):
                return True
            if win32gui.GetClassName(w) == "ClassMoneyPushbutton":
                if "inizio" in win32gui.GetWindowText(w).replace("&", "").lower():
                    stato["inizio"] = True
            return True

        win32gui.EnumChildWindows(frame, figlio, None)
        return "GUIDA" if stato["inizio"] else "AREE"
    if finestre_money():
        return "DIALOGO"
    return "NESSUNA"


def premi_con_comando(testo: str) -> bool:
    """Risponde a un pulsante di una finestra di Money senza usare il mouse."""
    for w in finestre_money():
        trovati: list[int] = []

        def cb(h, _):
            if win32gui.IsWindowVisible(h) and win32gui.GetClassName(h) == "ClassMoneyPushbutton":
                if testo in win32gui.GetWindowText(h).replace("&", "").lower():
                    trovati.append(h)
            return True

        try:
            win32gui.EnumChildWindows(w, cb, None)
        except Exception:
            continue
        for h in trovati:
            win32gui.PostMessage(w, win32con.WM_COMMAND, win32gui.GetDlgCtrlID(h), h)
            return True
    return False


def spegni_tutto(giri: int = 3) -> None:
    """Spegne ogni istanza di Money rimasta viva.

    Un'istanza viva intercetta le conversazioni DDE e le finestre della
    misura successiva: prima di aprire si riparte sempre da zero.
    """
    for _ in range(giri):
        subprocess.run(["taskkill", "/IM", "msmoney.exe", "/F"], capture_output=True)
        time.sleep(2)


def chiudi(pid: int) -> None:
    for _ in range(20):
        frame = frame_di(pid)
        if frame:
            win32api.PostMessage(frame, win32con.WM_CLOSE, 0, 0)
        time.sleep(2)
        premi_con_comando("non eseguire")
        if not frame_di(pid):
            # Non si esce qui: il processo può restare vivo senza finestra e
            # intercettare la misura successiva. I comandi sotto lo spengono
            # comunque.
            break
    subprocess.run(["taskkill", "/PID", str(pid), "/F"], capture_output=True)
    # Un'istanza rimasta viva intercetta le conversazioni DDE e le finestre
    # della misura successiva (misurato: la pagina non si disegnava più e
    # «Money non ha aperto la finestra» su file sani).
    subprocess.run(["taskkill", "/IM", "msmoney.exe", "/F"], capture_output=True)
    time.sleep(1)


def apri(archivio: Path) -> int:
    subprocess.run([sys.executable, "tools/prova_filtri_ui.py", "chiudi"], capture_output=True)
    exe = golden.EXE_DIR / "msmoney.exe"
    proc = subprocess.Popen([str(exe), str(archivio)], cwd=str(golden.APP))
    for _ in range(60):
        time.sleep(1)
        hwnd = frame_di(proc.pid)
        if hwnd:
            in_sfondo(hwnd)
            return proc.pid
    return proc.pid


def main() -> int:
    if len(sys.argv) < 2:
        print(__doc__)
        return 2
    archivio = Path(sys.argv[1]).resolve()
    pid = apri(archivio)
    esito = "NESSUNA"
    for _ in range(10):
        time.sleep(2)
        esito = pagina()
        if esito != "NESSUNA":
            break
    print(esito)
    chiudi(pid)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
