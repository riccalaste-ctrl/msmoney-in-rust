"""fattura_vista.py — apre un archivio, entra in Fatturazione e legge la pagina.

Uso:
    python tools/fattura_vista.py ARCHIVIO.mny [indirizzo ...]

Apre l'archivio con Money, manda WM_COMMAND 155 (area Fatturazione), poi prova
in ordine gli indirizzi DDE indicati (`money://UKBusiness/`, …) e per ognuno
stampa i testi della pagina e salva una cattura. Serve a trovare la pagina
«Elenco moduli», quella che legge le fatture dal file.
"""

from __future__ import annotations

import ctypes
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


def main() -> int:
    if len(sys.argv) < 2:
        print(__doc__)
        return 2
    archive = Path(sys.argv[1]).resolve()
    indirizzi = sys.argv[2:] or ["money://UKBusiness/"]
    golden.ensure_no_money()
    proc, hwnd = golden.open_money(archive)
    root = auto.ElementFromHandle(hwnd)
    nav.command(hwnd, 155, pause=4.0)
    time.sleep(2)
    golden.capture(hwnd, Path("screenshots/fatturazione_area.png"))
    print("--- area Fatturazione")
    for nome, rect in testi(root):
        print(f"   {rect} | {nome[:110]}")
    for indice, indirizzo in enumerate(indirizzi, 1):
        ok = nav.dde(indirizzo)
        time.sleep(4)
        golden.capture(hwnd, Path(f"screenshots/fatturazione_dde_{indice}.png"))
        print(f"--- {indirizzo} (DDE {'ok' if ok else 'fallito'})")
        for nome, rect in testi(root):
            print(f"   {rect} | {nome[:110]}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
