"""moduli_vista.py — apre l'archivio, entra in Fatturazione e legge «Moduli».

Uso:
    python tools/moduli_vista.py ARCHIVIO.mny [nome-cattura]

Apre l'archivio con Money, manda WM_COMMAND 155 (area Fatturazione), preme con
BM_CLICK la voce «Moduli» della barra laterale (è un `ClassMoneyRadiobutton`,
non un collegamento HTML) e stampa i testi della pagina — l'elenco dei
documenti con numero, cliente, stato e totali.
"""

from __future__ import annotations

import sys
import time

sys.path.insert(0, "tools")

import comtypes.client

import golden
import nav
from pathlib import Path

comtypes.client.GetModule("UIAutomationCore.dll")
from comtypes.gen import UIAutomationClient as UIA  # noqa: E402

auto = comtypes.client.CreateObject(UIA.CUIAutomation, interface=UIA.IUIAutomation)


def testi(root):
    els = root.FindAll(UIA.TreeScope_Descendants, auto.CreateTrueCondition())
    out = []
    for i in range(els.Length):
        e = els.GetElement(i)
        try:
            nome = (e.CurrentName or "").strip()
            r = e.CurrentBoundingRectangle
            classe = e.CurrentClassName
            tipo = int(e.CurrentControlType)
        except Exception:
            continue
        if nome:
            out.append((nome, classe, tipo, (r.left, r.top, r.right, r.bottom)))
    return out


def main() -> int:
    if len(sys.argv) < 2:
        print(__doc__)
        return 2
    archive = Path(sys.argv[1]).resolve()
    cattura = sys.argv[2] if len(sys.argv) > 2 else "moduli_elenco"
    golden.ensure_no_money()
    proc, hwnd = golden.open_money(archive)
    root = auto.ElementFromHandle(hwnd)
    nav.command(hwnd, 155, pause=4.0)
    time.sleep(2)
    voce = nav.find_child(hwnd, "ClassMoneyRadiobutton", "Moduli")
    print("voce Moduli:", voce)
    if voce:
        print("premuta:", nav.press(voce, pause=4.0))
        time.sleep(3)
    golden.capture(hwnd, Path(f"screenshots/{cattura}.png"))
    print("titolo:", golden.win32gui.GetWindowText(hwnd) if hasattr(golden, "win32gui") else "")
    for nome, classe, tipo, rect in testi(root):
        print(f"{tipo:>6} {classe:24} {rect} | {nome[:120]}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
