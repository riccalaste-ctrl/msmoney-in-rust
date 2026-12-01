"""iue_avanti.py — percorre la Configurazione guidata e fotografa ogni passo.

Uso:
    python tools/iue_avanti.py ARCHIVIO.mny [passi]

Apre l'archivio, preme «Inizio» e poi «Avanti» (o «Fine») fino a quando il
pulsante non c'è più, salvando `screenshots/iue_passoN.png` e stampando i testi
della pagina a ogni passo. Nessuna tastiera, nessun cursore: BM_CLICK.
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
        except Exception:
            continue
        if nome:
            out.append(nome)
    return out


def premi(hwnd: int, testo: str) -> bool:
    for classe in ("ClassMoneyPushbutton", "Button"):
        h = nav.find_child(hwnd, classe, testo)
        if h and nav.press(h, pause=2.5):
            return True
    return False


def main() -> int:
    if len(sys.argv) < 2:
        print(__doc__)
        return 2
    archive = Path(sys.argv[1]).resolve()
    passi = int(sys.argv[2]) if len(sys.argv) > 2 else 10
    golden.ensure_no_money()
    proc, hwnd = golden.open_money(archive)
    root = auto.ElementFromHandle(hwnd)
    if not premi(hwnd, "Inizio"):
        print("pulsante Inizio non trovato")
        return 1
    for n in range(passi):
        time.sleep(3)
        golden.capture(hwnd, Path(f"screenshots/iue_passo{n + 1}.png"))
        voci = testi(root)
        print(f"--- passo {n + 1}: {len(voci)} testi")
        for v in voci[:12]:
            print("   ", v[:100])
        if premi(hwnd, "Fine"):
            print("premuto Fine")
            time.sleep(6)
            golden.capture(hwnd, Path("screenshots/iue_fine.png"))
            break
        if not premi(hwnd, "Avanti"):
            print("nessun Avanti: la procedura si ferma al passo", n + 1)
            break
    print("titolo:", win32gui.GetWindowText(hwnd), "dimensione:", archive.stat().st_size)
    print("testi finali:")
    for v in testi(root)[:20]:
        print("   ", v[:100])
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
