"""filtri_prova.py — entra in Fatturazione, apre un elenco e legge la pagina.

Uso:
    python tools/filtri_prova.py ARCHIVIO.mny [nome-da-cliccare ...]

Apre l'archivio con Money, manda WM_COMMAND 155 (area Fatturazione), poi per
ogni nome indicato cerca l'elemento con quel testo nella pagina e gli invia un
clic (WM_* al controllo sotto il punto, nessun input fisico). Dopo ogni passo
stampa i testi della pagina con UI Automation e salva una cattura: serve a
trovare l'elenco dei filtri e a leggere le voci che Money mostra, non quelle
che immaginiamo noi.
"""

from __future__ import annotations

import sys
import time
from pathlib import Path

sys.path.insert(0, "tools")

import ctypes

import comtypes.client

import golden
import nav

comtypes.client.GetModule("UIAutomationCore.dll")
from comtypes.gen import UIAutomationClient as UIA  # noqa: E402

auto = comtypes.client.CreateObject(UIA.CUIAutomation, interface=UIA.IUIAutomation)
FINESTRA = (2000, 0)

# Senza questo Windows scala le coordinate del cursore e il clic finisce in un
# altro punto della pagina (misurato: i collegamenti non si aprivano).
try:
    ctypes.windll.user32.SetProcessDPIAware()
except Exception:
    pass


def testi(root, minimo=3):
    els = root.FindAll(UIA.TreeScope_Descendants, auto.CreateTrueCondition())
    out = []
    for i in range(els.Length):
        e = els.GetElement(i)
        try:
            nome = (e.CurrentName or "").strip()
            r = e.CurrentBoundingRectangle
        except Exception:
            continue
        if len(nome) >= minimo:
            out.append((nome, (r.left, r.top, r.right, r.bottom)))
    return out


def elementi(root, nome):
    """Elementi di automazione con questo nome, con la loro area."""
    els = root.FindAll(UIA.TreeScope_Descendants, auto.CreateTrueCondition())
    out = []
    for i in range(els.Length):
        e = els.GetElement(i)
        try:
            etichetta = (e.CurrentName or "").strip()
            r = e.CurrentBoundingRectangle
        except Exception:
            continue
        if etichetta.lower() == nome.lower():
            out.append((e, (r.left, r.top, r.right, r.bottom)))
    return out


def clicca_nome(root, hwnd, nome, occorrenza=0):
    """Attiva un elemento per nome. Prima prova il pattern Invoke di UI
    Automation (i collegamenti della pagina sono controlli Internet Explorer e
    `IInvokeProvider.Invoke` li segue davvero); solo se il pattern non c'è usa
    il clic vero col cursore."""
    import win32api
    import win32con
    import win32gui

    trovati = elementi(root, nome)
    if not trovati:
        print(f"   ! nessun elemento «{nome}»")
        return False
    elemento, (l, t, r, b) = trovati[min(occorrenza, len(trovati) - 1)]
    try:
        invocabile = elemento.GetCurrentPattern(UIA.UIA_InvokePatternId)
        invocabile.QueryInterface(UIA.IUIAutomationInvokePattern).Invoke()
        print(f"   Invoke su «{nome}»")
        return True
    except Exception as errore:
        print(f"   Invoke non disponibile ({errore}); clic col cursore")
    x = (l + r) // 2
    y = (t + b) // 2
    win32gui.SetForegroundWindow(hwnd)
    win32api.SetCursorPos((x, y))
    time.sleep(0.3)
    win32api.mouse_event(win32con.MOUSEEVENTF_LEFTDOWN, 0, 0, 0, 0)
    win32api.mouse_event(win32con.MOUSEEVENTF_LEFTUP, 0, 0, 0, 0)
    print(f"   clic su «{nome}» a ({x}, {y})")
    # Il primo clic porta il fuoco al riquadro della pagina, il secondo segue
    # il collegamento.
    time.sleep(0.6)
    win32api.mouse_event(win32con.MOUSEEVENTF_LEFTDOWN, 0, 0, 0, 0)
    win32api.mouse_event(win32con.MOUSEEVENTF_LEFTUP, 0, 0, 0, 0)
    return True


def main() -> int:
    if len(sys.argv) < 2:
        print(__doc__)
        return 2
    archivio = Path(sys.argv[1]).resolve()
    nomi = sys.argv[2:]
    golden.ensure_no_money()
    _, hwnd = golden.open_money(archivio)
    # La finestra torna sullo schermo: il clic vero ha bisogno di coordinate
    # raggiungibili dal cursore.
    nav.park(hwnd, 0, 0)
    time.sleep(1.0)
    root = auto.ElementFromHandle(hwnd)
    nav.command(hwnd, 155, pause=4.0)
    time.sleep(2)
    for indice, nome in enumerate(nomi, 1):
        clicca_nome(root, hwnd, nome)
        time.sleep(3)
        golden.capture(hwnd, Path(f"screenshots/filtri_passo_{indice}.png"))  # noqa: E501
        print(f"--- dopo «{nome}»")
        for testo, rect in testi(root):
            print(f"   {rect} | {testo[:120]}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
