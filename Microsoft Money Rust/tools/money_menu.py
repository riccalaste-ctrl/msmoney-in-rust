# -*- coding: utf-8 -*-
"""money_menu.py — legge il menu di Money e invoca un comando per ID.

I menu di Money 2000 sono risorse Win32: `GetMenu` restituisce l'albero e ogni
voce ha un ID di comando. Inviando `WM_COMMAND` alla finestra principale si
esegue la voce **senza** portare la finestra in primo piano: nessun tasto
finito in altre applicazioni, nessun furto di focus.

Uso:
    python tools/money_menu.py                 # stampa l'albero dei menu
    python tools/money_menu.py --tree File     # solo un menu
    python tools/money_menu.py --cmd 57607     # esegue il comando
    python tools/money_menu.py --find Importa  # cerca negli ID
"""
from __future__ import annotations

import sys

import win32api
import win32con
import win32gui


def finestra() -> int:
    for hwnd in win32gui.EnumWindows(lambda h, _: True, None) or []:
        pass

    trovata = []

    def cb(h, _):
        if win32gui.GetClassName(h) == "MSMoney Frame":
            trovata.append(h)
        return True

    win32gui.EnumWindows(cb, None)
    return trovata[0] if trovata else 0


def testo_menu(hwnd: int) -> str:
    buf = win32gui.GetMenuString(hwnd, "%s", 0) if False else ""
    return buf


def nome_voce(hwnd: int, hmenu: int, pos: int) -> str:
    try:
        info = win32gui.GetMenuItemInfo(hmenu, pos) if hasattr(win32gui, "GetMenuItemInfo") else None
    except Exception:
        info = None
    # pywin32 non espone sempre GetMenuItemInfo: si usa l'API diretta.
    import ctypes
    from ctypes import wintypes

    class MENUITEMINFO(ctypes.Structure):
        _fields_ = [
            ("cbSize", wintypes.UINT), ("fMask", wintypes.UINT), ("fType", wintypes.UINT),
            ("fState", wintypes.UINT), ("wID", wintypes.UINT), ("hSubMenu", wintypes.HANDLE),
            ("hbmpChecked", wintypes.HANDLE), ("hbmpUnchecked", wintypes.HANDLE),
            ("dwItemData", wintypes.WPARAM), ("dwTypeData", wintypes.LPWSTR),
            ("cch", wintypes.UINT), ("hbmpItem", wintypes.HANDLE),
        ]

    MIIM_STRING = 0x40
    MIIM_ID = 0x20
    MIIM_SUBMENU = 0x04
    buf = ctypes.create_unicode_buffer(256)
    info = MENUITEMINFO()
    info.cbSize = ctypes.sizeof(MENUITEMINFO)
    info.fMask = MIIM_STRING | MIIM_ID | MIIM_SUBMENU
    info.dwTypeData = ctypes.cast(buf, wintypes.LPWSTR)
    info.cch = 255
    ctypes.windll.user32.GetMenuItemInfoW(hmenu, pos, True, ctypes.byref(info))
    return buf.value or "", info.wID, info.hSubMenu


def albero(hwnd: int) -> list[tuple[int, str, int]]:
    voci: list[tuple[int, str, int]] = []
    menu = win32gui.GetMenu(hwnd)
    if not menu:
        return voci
    for i in range(win32gui.GetMenuItemCount(menu)):
        nome, ident, sotto = nome_voce(hwnd, menu, i)
        if sotto:
            for j in range(win32gui.GetMenuItemCount(sotto)):
                etichetta, _, _ = nome_voce(hwnd, sotto, j)
                try:
                    sid = win32gui.GetMenuItemID(sotto, j)
                except Exception:
                    sid = 0
                if etichetta.strip():
                    voci.append((sid, etichetta.strip(), i))
    return voci


def main() -> int:
    hwnd = finestra()
    if not hwnd:
        print("Money non è in esecuzione")
        return 1
    print("finestra", hwnd, win32gui.GetWindowText(hwnd))
    voci = albero(hwnd)
    if "--tree" in sys.argv:
        filtro = sys.argv[sys.argv.index("--tree") + 1].lower()
        voci = [v for v in voci if filtro in v[1].lower()]
    if "--find" in sys.argv:
        filtro = sys.argv[sys.argv.index("--find") + 1].lower()
        voci = [v for v in voci if filtro in v[1].lower()]
    if "--cmd" in sys.argv:
        ident = int(sys.argv[sys.argv.index("--cmd") + 1])
        win32gui.PostMessage(hwnd, win32con.WM_COMMAND, ident, 0)
        print("inviato WM_COMMAND", ident)
        return 0
    for ident, etichetta, indice in voci:
        print(f"{ident:>7}  [{indice}] {etichetta}")
    print(f"{len(voci)} voci")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
