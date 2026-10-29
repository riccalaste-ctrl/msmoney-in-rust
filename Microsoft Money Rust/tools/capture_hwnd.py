# -*- coding: utf-8 -*-
"""Cattura una finestra col suo contenuto, anche se coperta.

Uso: python tools/capture_hwnd.py output.png "titolo" [classe]

ImageGrab legge i pixel dello schermo: se un'altra finestra copre il dialogo
si cattura quella. PrintWindow chiede invece alla finestra di disegnarsi su un
bitmap, quindi il risultato non dipende da cosa sta davanti.
"""
import ctypes
import sys
from ctypes import wintypes

from PIL import Image

user32 = ctypes.windll.user32
gdi32 = ctypes.windll.gdi32

OUT = sys.argv[1] if len(sys.argv) > 1 else "screenshots/hwnd.png"
TITLE = sys.argv[2] if len(sys.argv) > 2 else ""
CLS = sys.argv[3] if len(sys.argv) > 3 else ""

PW_RENDERFULLCONTENT = 0x00000002
DIB_RGB_COLORS = 0


class BITMAPINFOHEADER(ctypes.Structure):
    _fields_ = [
        ("biSize", wintypes.DWORD),
        ("biWidth", wintypes.LONG),
        ("biHeight", wintypes.LONG),
        ("biPlanes", wintypes.WORD),
        ("biBitCount", wintypes.WORD),
        ("biCompression", wintypes.DWORD),
        ("biSizeImage", wintypes.DWORD),
        ("biXPelsPerMeter", wintypes.LONG),
        ("biYPelsPerMeter", wintypes.LONG),
        ("biClrUsed", wintypes.DWORD),
        ("biClrImportant", wintypes.DWORD),
    ]


class BITMAPINFO(ctypes.Structure):
    _fields_ = [("bmiHeader", BITMAPINFOHEADER), ("bmiColors", wintypes.DWORD * 3)]


def find(title, cls):
    found = []

    @ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
    def cb(hwnd, _):
        if not user32.IsWindowVisible(hwnd):
            return True
        n = user32.GetWindowTextLengthW(hwnd)
        if not n:
            return True
        buf = ctypes.create_unicode_buffer(n + 1)
        user32.GetWindowTextW(hwnd, buf, n + 1)
        if title.lower() not in buf.value.lower():
            return True
        if cls:
            cbuf = ctypes.create_unicode_buffer(256)
            user32.GetClassNameW(hwnd, cbuf, 256)
            if cbuf.value != cls:
                return True
        found.append(hwnd)
        return True

    user32.EnumWindows(cb, 0)
    if not found:
        # Le finestre del catalogo possono nascere come figlie dell'app
        # (template di pagina scheda): EnumWindows non le vede.
        user32.EnumChildWindows(user32.GetDesktopWindow(), cb, 0)
    return found[0] if found else 0


hwnd = find(TITLE, CLS)
if not hwnd:
    print("finestra non trovata")
    sys.exit(1)

rect = wintypes.RECT()
user32.GetWindowRect(hwnd, ctypes.byref(rect))
w, h = rect.right - rect.left, rect.bottom - rect.top

hdc = user32.GetWindowDC(hwnd)
mem = gdi32.CreateCompatibleDC(hdc)
bmp = gdi32.CreateCompatibleBitmap(hdc, w, h)
gdi32.SelectObject(mem, bmp)
if not user32.PrintWindow(hwnd, mem, PW_RENDERFULLCONTENT):
    print("PrintWindow ha fallito")

info = BITMAPINFO()
info.bmiHeader.biSize = ctypes.sizeof(BITMAPINFOHEADER)
info.bmiHeader.biWidth = w
info.bmiHeader.biHeight = -h
info.bmiHeader.biPlanes = 1
info.bmiHeader.biBitCount = 32
buf = ctypes.create_string_buffer(w * h * 4)
gdi32.GetDIBits(mem, bmp, 0, h, buf, ctypes.byref(info), DIB_RGB_COLORS)

img = Image.frombuffer("RGB", (w, h), buf, "raw", "BGRX", 0, 1)
img.save(OUT)
gdi32.DeleteObject(bmp)
gdi32.DeleteDC(mem)
user32.ReleaseDC(hwnd, hdc)
print(f"catturata {w}x{h} -> {OUT}")
