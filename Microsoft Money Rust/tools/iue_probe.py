"""iue_probe.py — cosa mostra Money all'apertura e come si preme «Inizio».

Uso:
    python tools/iue_probe.py ARCHIVIO.mny [--premi Nome]

Elenca gli elementi UI Automation della finestra (nome, tipo, AutomationId,
classe, rettangolo) e, con `--premi`, invoca il primo elemento il cui nome
contiene la stringa data. Non usa tastiera né cursore.
"""

from __future__ import annotations

import sys
import time

sys.path.insert(0, "tools")

import comtypes.client
import win32gui

import golden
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
            out.append(
                (
                    nome,
                    int(e.CurrentControlType),
                    e.CurrentAutomationId,
                    e.CurrentClassName,
                    (r.left, r.top, r.right, r.bottom),
                )
            )
        except Exception:
            continue
    return out


def main() -> int:
    if len(sys.argv) < 2:
        print(__doc__)
        return 2
    archive = Path(sys.argv[1]).resolve()
    premi = None
    if "--premi" in sys.argv:
        premi = sys.argv[sys.argv.index("--premi") + 1]
    golden.ensure_no_money()
    proc, hwnd = golden.open_money(archive)
    print("hwnd", hwnd, "titolo", win32gui.GetWindowText(hwnd))
    root = auto.ElementFromHandle(hwnd)
    for nome, tipo, auto_id, classe, rect in element(root):
        print(f"{tipo:>6} id={auto_id!r:40} {classe:20} {rect} | {nome[:90]!r}")
    if premi:
        for nome, tipo, auto_id, classe, rect in element(root):
            if premi.lower() in nome.lower():
                el = root.FindFirst(
                    UIA.TreeScope_Descendants,
                    auto.CreatePropertyCondition(UIA.UIA_NamePropertyId, nome),
                )
                try:
                    schema = el.GetCurrentPattern(UIA.UIA_InvokePatternId).QueryInterface(
                        UIA.IUIAutomationInvokePattern
                    )
                    schema.Invoke()
                    print("invocato:", nome)
                except Exception as errore:
                    print("InvokePattern non disponibile su", nome, ":", errore)
                time.sleep(6)
                golden.capture(hwnd, Path("screenshots/iue_dopo_premi.png"))
                for n2, t2, a2, c2, r2 in element(root):
                    print(f"    dopo {t2:>6} id={a2!r:36} {r2} | {n2[:80]!r}")
                break
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
