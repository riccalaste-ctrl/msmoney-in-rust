"""moduli_apri.py — apre l'elenco moduli di Fatturazione con attese vere.

Uso:
    python tools/moduli_apri.py ARCHIVIO.mny [cattura]

Apre l'archivio con Money, va nell'area Fatturazione (WM_COMMAND 155) e preme
la voce «Moduli» della barra laterale appena compare, riprovando finché la
pagina non è quella giusta (titolo «Elenco moduli»). Salva la cattura e stampa
i testi della pagina. Nessuna tastiera: BM_CLICK.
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


def testi(root):
    els = root.FindAll(UIA.TreeScope_Descendants, auto.CreateTrueCondition())
    out = []
    for i in range(els.Length):
        e = els.GetElement(i)
        try:
            nome = (e.CurrentName or "").strip()
            classe = e.CurrentClassName
            r = e.CurrentBoundingRectangle
        except Exception:
            continue
        if nome:
            out.append((nome, classe, (r.left, r.top, r.right, r.bottom)))
    return out


def attendi(condizione, secondi=30, passo=1.0):
    fine = time.time() + secondi
    while time.time() < fine:
        if condizione():
            return True
        time.sleep(passo)
    return False


def main() -> int:
    if len(sys.argv) < 2:
        print(__doc__)
        return 2
    archive = Path(sys.argv[1]).resolve()
    cattura = sys.argv[2] if len(sys.argv) > 2 else "moduli_elenco"
    golden.ensure_no_money()
    proc, hwnd = golden.open_money(archive)
    root = auto.ElementFromHandle(hwnd)

    def titolo_elenco():
        return any(n.strip() == "Elenco moduli" for n, _, _ in testi(root))

    # La pagina di Money si disegna dopo l'apertura: prima si aspetta che
    # l'area abbia davvero del testo, poi si chiede Fatturazione.
    def pagina_pronta():
        return any("Operazioni frequenti" in n or "Conti preferiti" in n or "Fatturazione" == n for n, _, _ in testi(root))
    print("pagina pronta:", attendi(pagina_pronta, 40, 2.0))
    nav.command(hwnd, 155, pause=4.0)
    for tentativo in range(1, 16):
        voce = nav.find_child(hwnd, "ClassMoneyRadiobutton", "Moduli")
        if voce:
            nav.press(voce, pause=4.0)
        if attendi(titolo_elenco, 8):
            print("elenco moduli raggiunto al tentativo", tentativo)
            break
        time.sleep(2)
    else:
        print("elenco moduli NON raggiunto")
    golden.capture(hwnd, Path(f"screenshots/{cattura}.png"))
    print("titolo:", win32gui.GetWindowText(hwnd))
    for nome, classe, rect in testi(root):
        print(f"{classe:24} {rect} | {nome[:120]}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
