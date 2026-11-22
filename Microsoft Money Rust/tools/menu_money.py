"""menu_money.py — elenca le voci di menu di Money con il loro ID di comando.

Uso:
    python tools/menu_money.py ARCHIVIO.mny [testo]

Apre l'archivio fuori schermo (secondo piano), legge la barra dei menu della
finestra principale (`MSMoney Frame`) e stampa una riga per voce:

    File > Compatta file…   ID 32771

Con `testo` stampa soltanto le voci che lo contengono (senza distinzione fra
maiuscole e minuscole). Chiude Money come gli altri strumenti: `WM_CLOSE` e
«Non eseguire» al backup, senza mouse e senza primo piano.
"""

from __future__ import annotations

import sys
from pathlib import Path

import win32gui

sys.path.insert(0, "tools")

import money_sfondo  # noqa: E402

MF_BYPOSITION = 0x400
MF_POPUP = 0x10
MF_SEPARATOR = 0x800


def voci(h: int, menu: int, prefisso: str, out: list[tuple[str, int]]) -> None:
    n = win32gui.GetMenuItemCount(menu)
    for i in range(n):
        flags, idd = win32gui.GetMenuState(menu, i, MF_BYPOSITION) if False else (0, 0)
        try:
            testo = win32gui.GetMenuString(menu, i, MF_BYPOSITION)
        except Exception:
            testo = ""
        try:
            stato = win32gui.GetMenuItemInfo(menu, i, True) if False else None
        except Exception:
            stato = None
        sotto = win32gui.GetSubMenu(menu, i)
        if sotto:
            voci(h, sotto, f"{prefisso}{testo} > ", out)
            continue
        ident = win32gui.GetMenuItemID(menu, i)
        if testo and ident:
            out.append((f"{prefisso}{testo}", ident))


def main() -> int:
    if len(sys.argv) < 2:
        print(__doc__)
        return 2
    archivio = Path(sys.argv[1]).resolve()
    filtro = sys.argv[2].lower() if len(sys.argv) > 2 else ""
    pid = money_sfondo.apri(archivio)
    frame = money_sfondo.frame_di(pid)
    if not frame:
        print("Money non ha aperto la finestra")
        money_sfondo.chiudi(pid)
        return 1
    barra = win32gui.GetMenu(frame)
    out: list[tuple[str, int]] = []
    if barra:
        voci(frame, barra, "", out)
    for testo, ident in out:
        if filtro and filtro not in testo.lower():
            continue
        print(f"{testo}   ID {ident}")
    print(f"voci: {len(out)}")
    money_sfondo.chiudi(pid)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
