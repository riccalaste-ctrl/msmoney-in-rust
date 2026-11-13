# -*- coding: utf-8 -*-
"""orig_pages.py — DEPRECATO: usare tools/golden.py.

Questo strumento clicca le linguette a coordinate fisse e non registra nulla:
è il metodo che aveva prodotto `fatturazione.png` con la pagina Pianificazione
e quattro file identici per Portafoglio/Conti/Ricerca. Resta solo come prova
storica. golden.py naviga dal menu, verifica il titolo e scrive un manifest.

--- testo originale ---
orig_pages.py — cattura le pagine dell'originale, area per area.

Apre Money con l'archivio indicato, clicca le linguette di area nella striscia
in alto e salva `screenshots/orig/<nome>.png` con `PrintWindow`, così la
cattura è dell'area cliente anche se la finestra è coperta.

Uso: python tools/orig_pages.py [archivio.mny]
"""
from __future__ import annotations

import ctypes
import ctypes.wintypes as wt
import os
import subprocess
import sys
import time
from pathlib import Path

from PIL import Image, ImageGrab

ROOT = Path(__file__).resolve().parent.parent
APP = ROOT.parent / "Money2000_Portable"
OUT = ROOT / "screenshots" / "orig"
DEFAULT = Path(os.environ["USERPROFILE"]) / "Desktop" / "Riccardo Lastella.mny"

# Linguette di area della striscia in alto (x al centro del testo, y=8).
TABS = [
    ("conti", 170),
    ("pagamenti", 227),
    ("investimenti", 301),
    ("fatturazione", 381),
    ("rendiconti", 457),
    ("altro", 523),
]

u = ctypes.windll.user32
u.SetProcessDPIAware()


class BMIH(ctypes.Structure):
    _fields_ = [
        ("biSize", wt.DWORD), ("biWidth", wt.LONG), ("biHeight", wt.LONG),
        ("biPlanes", wt.WORD), ("biBitCount", wt.WORD), ("biCompression", wt.DWORD),
        ("biSizeImage", wt.DWORD), ("biXPelsPerMeter", wt.LONG),
        ("biYPelsPerMeter", wt.LONG), ("biClrUsed", wt.DWORD), ("biClrImportant", wt.DWORD),
    ]


class BMI(ctypes.Structure):
    _fields_ = [("bmiHeader", BMIH), ("bmiColors", wt.DWORD * 3)]


print_window = u.PrintWindow
print_window.argtypes = [wt.HWND, wt.HDC, wt.UINT]
print_window.restype = wt.BOOL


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


def capture(h, name):
    r = wt.RECT()
    u.GetClientRect(h, ctypes.byref(r))
    w, ht = r.right, r.bottom
    if w <= 0 or ht <= 0:
        print("saltata", name)
        return
    src = u.GetDC(h)
    mem = ctypes.windll.gdi32.CreateCompatibleDC(src)
    bmp = ctypes.windll.gdi32.CreateCompatibleBitmap(src, w, ht)
    old = ctypes.windll.gdi32.SelectObject(mem, bmp)
    ok = print_window(h, mem, 1)
    info = BMI()
    info.bmiHeader.biSize = ctypes.sizeof(BMIH)
    info.bmiHeader.biWidth = w
    info.bmiHeader.biHeight = -ht
    info.bmiHeader.biPlanes = 1
    info.bmiHeader.biBitCount = 32
    buf = ctypes.create_string_buffer(w * ht * 4)
    ctypes.windll.gdi32.GetDIBits(mem, bmp, 0, ht, buf, ctypes.byref(info), 0)
    for f in (bmp,):
        ctypes.windll.gdi32.SelectObject(mem, old)
        ctypes.windll.gdi32.DeleteObject(f)
    ctypes.windll.gdi32.DeleteDC(mem)
    u.ReleaseDC(h, src)
    img = Image.frombuffer("RGB", (w, ht), buf, "raw", "BGRX", 0, 1)
    OUT.mkdir(parents=True, exist_ok=True)
    img.save(OUT / f"{name}.png")
    print("catturata", name, img.size)


def click_client(h, x, y, delay=1.2):
    """Clic reale nello schermo, così passa dalla finestra e dai suoi menu."""
    pt = wt.POINT(x, y)
    u.ClientToScreen(h, ctypes.byref(pt))
    u.SetCursorPos(pt.x, pt.y)
    time.sleep(0.1)
    u.mouse_event(0x0002, 0, 0, 0, 0)  # LEFTDOWN
    time.sleep(0.05)
    u.mouse_event(0x0004, 0, 0, 0, 0)  # LEFTUP
    time.sleep(delay)


def main():
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    archive = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    subprocess.run(["taskkill", "/IM", "msmoney.exe", "/F"], capture_output=True)
    time.sleep(1)
    p = subprocess.Popen([str(APP / "msmoney.exe"), str(archive)], cwd=str(APP))
    h = 0
    for _ in range(90):
        h = frame_of(p.pid)
        if h:
            break
        time.sleep(1)
    if not h:
        print("frame non trovato")
        return 1
    time.sleep(6)
    u.SetForegroundWindow(h)
    time.sleep(1)
    capture(h, "home")
    for name, x in TABS:
        click_client(h, x, 8)
        time.sleep(1.0)
        capture(h, name)
    print("pid", p.pid)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
