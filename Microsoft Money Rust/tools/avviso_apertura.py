# -*- coding: utf-8 -*-
"""avviso_apertura.py — dice se Money apre un archivio **senza avvisi**.

`money_sfondo.py` risponde «AREE» appena vede la finestra principale: l'avviso
«Il file ... non è stato chiuso prima di uscire dal programma» è una finestra
figlia e non lo vede. Questo strumento legge i testi della finestra con UI
Automation e cerca la frase, poi chiude Money.

Uso:
    python tools/avviso_apertura.py ARCHIVIO.mny [secondi]

Risponde una riga sola:

    PULITO     nessun avviso: la finestra principale è quella delle aree
    AVVISO     Money ha chiesto la verifica del file
    GUIDA      si è aperta la Configurazione guidata
    NESSUNA    Money non ha aperto niente
"""

from __future__ import annotations

import sys
import time
from pathlib import Path

sys.path.insert(0, "tools")

import comtypes.client
import win32gui

import golden
import money_sfondo

comtypes.client.GetModule("UIAutomationCore.dll")
from comtypes.gen import UIAutomationClient as UIA  # noqa: E402

auto = comtypes.client.CreateObject(UIA.CUIAutomation, interface=UIA.IUIAutomation)


def frame() -> int:
    trovati: list[int] = []

    def cb(h, _):
        if win32gui.IsWindowVisible(h) and win32gui.GetClassName(h) == "MSMoney Frame":
            trovati.append(h)
        return True

    win32gui.EnumWindows(cb, None)
    return trovati[0] if trovati else 0


def testi(h: int, profondita: int = 12) -> list[str]:
    raccolti: list[str] = []

    def cammina(e, prof: int) -> None:
        if prof > profondita:
            return
        try:
            nome = e.CurrentName
        except Exception:
            return
        if nome:
            raccolti.append(nome)
        try:
            figli = e.FindAll(UIA.TreeScope_Children, auto.CreateTrueCondition())
        except Exception:
            return
        for i in range(figli.Length):
            cammina(figli.GetElement(i), prof + 1)

    try:
        cammina(auto.ElementFromHandle(h), 0)
    except Exception:
        pass
    return raccolti


def main() -> int:
    if len(sys.argv) < 2:
        print(__doc__)
        return 2
    archivio = Path(sys.argv[1]).resolve()
    attesa = int(sys.argv[2]) if len(sys.argv) > 2 else 30
    money_sfondo.spegni_tutto()
    pid = money_sfondo.apri(archivio)
    h = 0
    for _ in range(20):
        time.sleep(2)
        h = frame()
        if h:
            break
    if not h:
        print("NESSUNA")
        money_sfondo.chiudi(pid)
        return 1
    time.sleep(attesa)
    voci = testi(h)
    esito = "PULITO"
    for voce in voci:
        minuscolo = voce.lower()
        if "non è stato chiuso" in minuscolo or "non e' stato chiuso" in minuscolo:
            esito = "AVVISO"
            break
    if esito == "PULITO" and any("inizio" == v.strip().lower() for v in voci):
        esito = "GUIDA"
    print(esito)
    for voce in voci:
        if esito == "AVVISO" and "chiuso" in voce.lower():
            print(f"  {voce[:200]}")
    money_sfondo.premi_con_comando("no")
    money_sfondo.chiudi(pid)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
