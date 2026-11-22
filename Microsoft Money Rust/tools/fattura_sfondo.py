"""fattura_sfondo.py — legge l'area Fatturazione di Money dalla pagina vera.

Uso:
    python tools/fattura_sfondo.py ARCHIVIO.mny [testo-da-cliccare ...]

Apre l'archivio fuori dallo schermo (secondo piano: il computer resta
utilizzabile), manda `WM_COMMAND 155` (area Fatturazione) e stampa i testi che
UI Automation legge nella pagina. Per ogni testo indicato prova ad aprire il
collegamento mandando il clic alla finestra proxy del collegamento
(`MoneyHLLinkProxy`), che è il controllo che Money usa davvero per navigare, e
poi rilegge la pagina.

Non usa il mouse: nessun input fisico, nessun primo piano.
"""

from __future__ import annotations

import sys
import time
from pathlib import Path

sys.path.insert(0, "tools")

import ctypes

import comtypes.client
import win32api
import win32con
import win32gui

import money_sfondo

comtypes.client.GetModule("UIAutomationCore.dll")
from comtypes.gen import UIAutomationClient as UIA  # noqa: E402

try:
    ctypes.windll.user32.SetProcessDPIAware()
except Exception:
    pass

auto = comtypes.client.CreateObject(UIA.CUIAutomation, interface=UIA.IUIAutomation)
WM_COMMAND = 0x0111


def frame() -> int:
    trovati: list[int] = []

    def cb(h, _):
        if win32gui.IsWindowVisible(h) and win32gui.GetClassName(h) == "MSMoney Frame":
            trovati.append(h)
        return True

    win32gui.EnumWindows(cb, None)
    return trovati[0] if trovati else 0


def testi(root, filtro=None):
    els = root.FindAll(UIA.TreeScope_Descendants, auto.CreateTrueCondition())
    out = []
    for i in range(els.Length):
        e = els.GetElement(i)
        try:
            nome = (e.CurrentName or "").strip()
            r = e.CurrentBoundingRectangle
        except Exception:
            continue
        if len(nome) < 3:
            continue
        if filtro and filtro.lower() not in nome.lower():
            continue
        voce = (nome, (r.left, r.top, r.right, r.bottom))
        if voce not in out:
            out.append(voce)
    return out


def radice():
    """L'albero di automazione della sola finestra di Money."""
    h = frame()
    return auto.ElementFromHandle(h) if h else None


def scegli(nome):
    """L'elemento di automazione con questo nome nella sola finestra di Money."""
    root = radice()
    if root is None:
        return None
    els = root.FindAll(UIA.TreeScope_Descendants, auto.CreateTrueCondition())
    for i in range(els.Length):
        e = els.GetElement(i)
        try:
            etichetta = (e.CurrentName or "").strip()
        except Exception:
            continue
        if etichetta.lower() == nome.lower():
            return e
    return None


def clic_su(nome) -> bool:
    """Apre il collegamento con l'azione predefinita di automazione.

    È l'unica via che funziona senza mouse: il pattern `Invoke` non è
    disponibile sugli elementi della pagina, mentre `LegacyIAccessible` sì, e
    `DoDefaultAction` naviga davvero (misurato: da «Fatture e moduli» si arriva
    a «Elenco moduli»).
    """
    e = scegli(nome)
    if e is None:
        return False
    try:
        q = e.GetCurrentPattern(UIA.UIA_LegacyIAccessiblePatternId).QueryInterface(
            UIA.IUIAutomationLegacyIAccessiblePattern
        )
        q.DoDefaultAction()
        return True
    except Exception:
        return False


def dump(filtro=None) -> None:
    for nome, r in testi(radice(), filtro):
        print(f"   {r} | {nome.encode('ascii', 'replace').decode()}")


def main() -> int:
    if len(sys.argv) < 2:
        print(__doc__)
        return 2
    archivio = Path(sys.argv[1]).resolve()
    nomi = sys.argv[2:]
    pid = money_sfondo.apri(archivio)
    for _ in range(10):
        time.sleep(2)
        if frame():
            break
    h = frame()
    if not h:
        print("Money non ha aperto la finestra")
        money_sfondo.chiudi(pid)
        return 1
    win32api.PostMessage(h, WM_COMMAND, 155, 0)
    time.sleep(4)
    money_sfondo.in_sfondo(frame())
    print("== pagina dopo WM_COMMAND 155")
    dump()
    for nome in nomi:
        print(f"== azione su «{nome}»:", "fatto" if clic_su(nome) else "elemento non trovato")
        time.sleep(5)
        money_sfondo.in_sfondo(frame())
        print("== pagina dopo l'azione")
        dump()
    money_sfondo.premi_con_comando("chiudi")
    money_sfondo.chiudi(pid)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
