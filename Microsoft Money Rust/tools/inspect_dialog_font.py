#!/usr/bin/env python3
"""Legge il LOGFONT reale dei controlli del dialogo Nuovo conto (originale).

Apre Money con l'archivio certificato, invia WM_COMMAND 30, enumera i figli
del dialogo e interroga WM_GETFONT. Non porta finestre in primo piano.
"""
from __future__ import annotations

import ctypes
import ctypes.wintypes as wt
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tools"))
import golden  # noqa: E402

u = ctypes.windll.user32
g = ctypes.windll.gdi32
WM_GETFONT = 0x0031
WM_CLOSE = 0x0010


class LOGFONTW(ctypes.Structure):
    _fields_ = [
        ("lfHeight", wt.LONG), ("lfWidth", wt.LONG), ("lfEscapement", wt.LONG),
        ("lfOrientation", wt.LONG), ("lfWeight", wt.LONG),
        ("lfItalic", wt.BYTE), ("lfUnderline", wt.BYTE), ("lfStrikeOut", wt.BYTE),
        ("lfCharSet", wt.BYTE), ("lfOutPrecision", wt.BYTE), ("lfClipPrecision", wt.BYTE),
        ("lfQuality", wt.BYTE), ("lfPitchAndFamily", wt.BYTE),
        ("lfFaceName", wt.WCHAR * 32),
    ]


def text(h):
    n = u.GetWindowTextLengthW(h) + 1
    b = ctypes.create_unicode_buffer(n)
    u.GetWindowTextW(h, b, n)
    return b.value


def cls(h):
    b = ctypes.create_unicode_buffer(128)
    u.GetClassNameW(h, b, 128)
    return b.value


def find_dialog(title):
    found = []
    @ctypes.WINFUNCTYPE(wt.BOOL, wt.HWND, wt.LPARAM)
    def cb(h, _):
        if u.IsWindowVisible(h) and text(h) == title:
            found.append(h)
        return True
    u.EnumWindows(cb, 0)
    return found[0] if found else 0


def logfont(h):
    font = u.SendMessageW(h, WM_GETFONT, 0, 0)
    if not font:
        return None
    lf = LOGFONTW()
    if g.GetObjectW(font, ctypes.sizeof(lf), ctypes.byref(lf)) <= 0:
        return None
    return {
        "face": lf.lfFaceName, "height": lf.lfHeight, "width": lf.lfWidth,
        "weight": lf.lfWeight, "charset": lf.lfCharSet,
        "quality": lf.lfQuality, "pitch": lf.lfPitchAndFamily,
        "italic": lf.lfItalic, "underline": lf.lfUnderline,
    }


def main():
    archive = ROOT / ".parity/reference_aggiornato.mny"
    if not archive.is_file():
        print("ARCHIVIO MANCANTE", archive)
        return 2
    proc, hwnd = golden.open_money(archive)
    try:
        golden.command(hwnd, 30)
        dlg = 0
        for _ in range(30):
            dlg = find_dialog("Nuovo conto")
            if dlg:
                break
            ctypes.windll.kernel32.Sleep(200)
        if not dlg:
            print("DIALOGO NON TROVATO")
            return 3
        print("DIALOG", hex(dlg), "class", cls(dlg), "title", text(dlg))
        rows = []
        @ctypes.WINFUNCTYPE(wt.BOOL, wt.HWND, wt.LPARAM)
        def child(h, _):
            label = text(h)
            if label:
                r = wt.RECT()
                u.GetWindowRect(h, ctypes.byref(r))
                rows.append((label, cls(h), logfont(h), [r.left, r.top, r.right - r.left, r.bottom - r.top]))
            return True
        u.EnumChildWindows(dlg, child, 0)
        for label, klass, lf, rect in rows:
            if "Conto" in label or "servizi" in label or "Nota" in label or lf:
                print(repr(label[:90]), klass, rect, lf)
        return 0
    finally:
        golden.cleanup(proc, hwnd or 0)


if __name__ == "__main__":
    raise SystemExit(main())
