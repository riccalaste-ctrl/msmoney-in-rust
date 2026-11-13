# -*- coding: utf-8 -*-
"""orig_menus.py — elenca i menu dell'originale leggendoli da Windows.

Non serve OCR: `GetMenuStringW` restituisce le voci esatte, con l'identificativo
e i separatori. L'uscita va in `tools/orig_menus.txt` e si confronta con
`MENU` in `src/ui/shell.rs`.

Uso: python tools/orig_menus.py [percorso.msi]
"""
from __future__ import annotations

import ctypes
import ctypes.wintypes as wt
import shutil
import sys
import tempfile
import time
from pathlib import Path

import golden

ROOT = Path(__file__).resolve().parent.parent


def _app_root() -> Path:
    for candidato in (ROOT.parent / "Money2000_Aggiornato", ROOT.parent / "Money2000_Portable"):
        if (candidato / "System" / "msmoney.exe").is_file() or (candidato / "msmoney.exe").is_file():
            return candidato
    return ROOT.parent / "Money2000_Aggiornato"


APP = _app_root()
EXE = APP / "System" / "msmoney.exe" if (APP / "System" / "msmoney.exe").is_file() else APP / "msmoney.exe"
DATA = ROOT / ".parity" / "reference.mny"
OUT = ROOT / "tools" / "orig_menus.txt"

u = ctypes.windll.user32
u.GetMenuStringW.argtypes = [wt.HMENU, wt.UINT, ctypes.c_wchar_p, ctypes.c_int, wt.UINT]
u.GetMenuStringW.restype = ctypes.c_int


def cls(h):
    b = ctypes.create_unicode_buffer(256)
    u.GetClassNameW(h, b, 256)
    return b.value


def frame_of(pid):
    found = []

    @ctypes.WINFUNCTYPE(wt.BOOL, wt.HWND, wt.LPARAM)
    def cb(h, _l):
        p = wt.DWORD()
        u.GetWindowThreadProcessId(h, ctypes.byref(p))
        if p.value == pid and u.IsWindowVisible(h) and cls(h) == "MSMoney Frame":
            found.append(h)
        return True

    u.EnumWindows(cb, 0)
    return found[0] if found else 0


def dump(menu, lines, depth=0):
    for i in range(u.GetMenuItemCount(menu)):
        b = ctypes.create_unicode_buffer(256)
        u.GetMenuStringW(menu, i, b, 256, 0x400)
        ident = u.GetMenuItemID(menu, i)
        sub = u.GetSubMenu(menu, i)
        label = b.value
        if ident == 0xFFFFFFFF:
            label = label or "---"
        lines.append("  " * depth + f"{ident}\t{label}")
        if sub:
            dump(sub, lines, depth + 1)


def main():
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    global APP, EXE
    args = [a for a in sys.argv[1:]]
    if "--app" in args:
        APP = Path(args[args.index("--app") + 1])
        EXE = APP / "System" / "msmoney.exe" if (APP / "System" / "msmoney.exe").is_file() else APP / "msmoney.exe"
        del args[args.index("--app") : args.index("--app") + 2]
    archive = (Path(args[0]) if args else DATA).resolve()
    golden.ensure_no_money()
    golden.APP, golden.EXE_DIR = APP, EXE.parent
    DATA.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="money_menus_", dir=DATA.parent) as directory:
        copy = Path(directory) / "menu.mny"
        shutil.copy2(archive, copy)
        proc, frame = golden.open_money(copy)
        try:
            # Il menu è completo solo dopo il caricamento dell'archivio.
            menu = 0
            for _ in range(60):
                menu = u.GetMenu(frame)
                if menu and u.GetMenuItemCount(menu) > 1:
                    break
                time.sleep(1)
            if not menu:
                print("menu assente")
                return 1
            print(f"voci di primo livello: {u.GetMenuItemCount(menu)}")
            lines: list[str] = []
            dump(menu, lines)
            OUT.write_text("\n".join(lines) + "\n", encoding="utf-8")
            print("\n".join(lines))
            print(f"\nscritto {OUT} ({len(lines)} voci)")
            return 0
        finally:
            golden.cleanup(proc, frame)


if __name__ == "__main__":
    raise SystemExit(main())
