"""guida_completa.py — completa la Configurazione guidata di Money su una copia.

Uso:
    python tools/guida_completa.py COPIA.mny

I pulsanti di Money non sono `BUTTON` di Windows ma `ClassMoneyPushbutton`:
`BM_CLICK` non li tocca (misurato: restava tutto fermo). Si manda invece
`WM_LBUTTONDOWN`/`WM_LBUTTONUP` alla finestra del pulsante, che funziona anche
quando il pulsante sta sotto il bordo dello schermo (la pagina della guida è più
alta dei 768 pixel disponibili).

Alla fine chiude Money, che salva: il delta rispetto alla copia di partenza è
lo stato «impostazione completata» che il nostro archivio non ha.
"""

from __future__ import annotations

import sys
import time
from pathlib import Path

import win32con
import win32gui

sys.path.insert(0, "tools")

import golden  # noqa: E402

WM_LBUTTONDOWN = 0x0201
WM_LBUTTONUP = 0x0202
MK_LBUTTON = 0x0001

PULSANTE = "ClassMoneyPushbutton"
AVANTI = ("avanti", "fine", "successivo")
CONFERMA = ("sì", "si", "ok")


def figli(hwnd):
    trovati = []

    def cb(h, _):
        trovati.append((h, win32gui.GetClassName(h), win32gui.GetWindowText(h)))
        return True

    win32gui.EnumChildWindows(hwnd, cb, None)
    return trovati


def pulisci(testo):
    return testo.replace("&", "").strip().lower()


def premi(hwnd, nomi):
    import win32api

    for h, classe, testo in figli(hwnd):
        if classe != PULSANTE or not win32gui.IsWindowEnabled(h):
            continue
        if pulisci(testo) not in nomi:
            continue
        sinistra, alto, destra, basso = win32gui.GetWindowRect(h)
        x = (sinistra + destra) // 2
        y = (alto + basso) // 2
        if 0 <= x < 1360 and 0 <= y < 760:
            # Pulsante sullo schermo: clic vero, l'unico che Money accetta
            # senza riserve.
            win32gui.SetForegroundWindow(hwnd)
            win32api.SetCursorPos((x, y))
            time.sleep(0.2)
            win32api.mouse_event(win32con.MOUSEEVENTF_LEFTDOWN, 0, 0, 0, 0)
            win32api.mouse_event(win32con.MOUSEEVENTF_LEFTUP, 0, 0, 0, 0)
        else:
            # Pulsante sotto il bordo: messaggio al controllo, con un
            # movimento prima, perché questi pulsanti leggono il cursore.
            punto = 10 | (10 << 16)
            win32gui.PostMessage(h, 0x0200, 0, punto)
            win32gui.PostMessage(h, WM_LBUTTONDOWN, MK_LBUTTON, punto)
            win32gui.PostMessage(h, WM_LBUTTONUP, 0, punto)
        return testo.replace("&", "").strip()
    return None


def etichette(hwnd):
    for h, c, t in figli(hwnd):
        if c == "ClassMoneyTitle" and t.strip() and win32gui.IsWindowVisible(h):
            return [t.strip()]
    return ["(nessun titolo)"]


def main() -> int:
    if len(sys.argv) < 2:
        print(__doc__)
        return 2
    copia = Path(sys.argv[1]).resolve()
    golden.ensure_no_money()
    _, hwnd = golden.open_money(copia)
    # La finestra si porta sullo schermo: i clic veri hanno bisogno di
    # coordinate raggiungibili dal cursore.
    win32gui.SetWindowPos(hwnd, win32con.HWND_TOP, 0, 0, 0, 0, win32con.SWP_NOSIZE | win32con.SWP_SHOWWINDOW)
    time.sleep(2)

    print("Inizio:", premi(hwnd, ("inizio",)))
    time.sleep(3)
    for passo in range(1, 41):
        premiuto = premi(hwnd, AVANTI)
        time.sleep(2.0)
        if premiuto is None:
            conferma = premi(hwnd, CONFERMA)
            print(f"passo {passo}: nessun Avanti, conferma {conferma} | {etichette(hwnd)}")
            if conferma is None:
                break
        else:
            print(f"passo {passo}: {premiuto} | {etichette(hwnd)}")
        if passo % 5 == 0:
            golden.capture(hwnd, Path(f"screenshots/guida_{passo:02d}.png"))

    golden.capture(hwnd, Path("screenshots/guida_fine.png"))
    win32gui.PostMessage(hwnd, win32con.WM_CLOSE, 0, 0)
    for _ in range(15):
        time.sleep(1)
        if premi(hwnd, CONFERMA):
            print("  conferma di salvataggio")
        if not win32gui.IsWindow(hwnd):
            break
    golden.ensure_no_money()
    print("chiuso")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
