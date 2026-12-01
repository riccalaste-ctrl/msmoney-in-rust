"""iue_start.py — preme «Inizio» sulla pagina della Configurazione guidata.

Uso:
    python tools/iue_start.py ARCHIVIO.mny [attesa]

Apre l'archivio con Money e preme il pulsante nativo «Inizio» con BM_CLICK
(messaggio, non clic). Poi stampa gli elementi comparsi e salva una cattura in
`screenshots/iue_passo1.png`.
"""

from __future__ import annotations

import sys
import time

sys.path.insert(0, "tools")

import comtypes.client
import win32gui

import golden
import nav
from pathlib import Path

comtypes.client.GetModule("UIAutomationCore.dll")
from comtypes.gen import UIAutomationClient as UIA  # noqa: E402

auto = comtypes.client.CreateObject(UIA.CUIAutomation, interface=UIA.IUIAutomation)


def element(root):
    els = root.FindAll(UIA.TreeScope_Descendants, auto.CreateTrueCondition())
    out = []
    for i in range(els.Length):
        e = els.GetElement(i)
        try:
            nome = (e.CurrentName or "").strip()
            if not nome:
                continue
            r = e.CurrentBoundingRectangle
            out.append((nome, int(e.CurrentControlType), e.CurrentAutomationId, e.CurrentClassName, (r.left, r.top, r.right, r.bottom)))
        except Exception:
            continue
    return out


def premi(hwnd: int, testo: str) -> bool:
    """BM_CLICK al primo ClassMoneyPushbutton che contiene il testo."""
    trovati = []
    nav.find_child.__globals__  # noqa: B018  (documenta che nav è caricato)
    for classe in ("ClassMoneyPushbutton", "Button", "ClassMoneyRadiobutton"):
        h = nav.find_child(hwnd, classe, testo)
        if h:
            trovati.append(h)
    if not trovati:
        return False
    return nav.press(trovati[0], pause=2.0)


def main() -> int:
    if len(sys.argv) < 2:
        print(__doc__)
        return 2
    archive = Path(sys.argv[1]).resolve()
    attesa = float(sys.argv[2]) if len(sys.argv) > 2 else 8.0
    golden.ensure_no_money()
    proc, hwnd = golden.open_money(archive)
    print("hwnd", hwnd, "titolo", win32gui.GetWindowText(hwnd))
    ok = premi(hwnd, "Inizio")
    print("premuto Inizio:", ok)
    time.sleep(attesa)
    golden.capture(hwnd, Path("screenshots/iue_passo1.png"))
    root = auto.ElementFromHandle(hwnd)
    print("titolo dopo:", win32gui.GetWindowText(hwnd))
    for nome, tipo, auto_id, classe, rect in element(root):
        print(f"{tipo:>6} id={auto_id!r:36} {classe:20} {rect} | {nome[:80]!r}")
    print("file cambiato:", archive.stat().st_size)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
