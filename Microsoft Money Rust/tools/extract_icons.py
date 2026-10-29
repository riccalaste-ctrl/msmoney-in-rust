# -*- coding: utf-8 -*-
"""Estrae le icone dalle risorse dell'eseguibile originale Microsoft Money 2000.

Usa solo API Win32 (ExtractIconExW) sul file indicato: nessuna modifica
all'installazione, sola lettura. Salva PNG con trasparenza in assets/icons.
"""
import ctypes
import ctypes.wintypes as wt
import os
import sys

from PIL import Image

shell32 = ctypes.windll.shell32
user32 = ctypes.windll.user32

LR_DEFAULTCOLOR = 0


def extract(exe, out_dir):
    count = shell32.ExtractIconExW(exe, -1, None, None, 0)
    print("icone nell'eseguibile:", count)
    if count <= 0:
        return
    large = (wt.HICON * count)()
    small = (wt.HICON * count)()
    got = shell32.ExtractIconExW(exe, 0, large, small, count)
    print("estratte:", got)
    os.makedirs(out_dir, exist_ok=True)

    class ICONINFO(ctypes.Structure):
        _fields_ = [
            ("fIcon", wt.BOOL),
            ("xHotspot", wt.DWORD),
            ("yHotspot", wt.DWORD),
            ("hbmMask", ctypes.c_void_p),
            ("hbmColor", ctypes.c_void_p),
        ]

    class BITMAP(ctypes.Structure):
        _fields_ = [
            ("bmType", wt.LONG),
            ("bmWidth", wt.LONG),
            ("bmHeight", wt.LONG),
            ("bmWidthBytes", wt.LONG),
            ("bmPlanes", wt.WORD),
            ("bmBitsPixel", wt.WORD),
            ("bmBits", ctypes.c_void_p),
        ]

    class BITMAPINFOHEADER(ctypes.Structure):
        _fields_ = [
            ("biSize", wt.DWORD),
            ("biWidth", wt.LONG),
            ("biHeight", wt.LONG),
            ("biPlanes", wt.WORD),
            ("biBitCount", wt.WORD),
            ("biCompression", wt.DWORD),
            ("biSizeImage", wt.DWORD),
            ("biXPelsPerMeter", wt.LONG),
            ("biYPelsPerMeter", wt.LONG),
            ("biClrUsed", wt.DWORD),
            ("biClrImportant", wt.DWORD),
        ]

    gdi32 = ctypes.windll.gdi32
    user32.GetIconInfo.argtypes = [ctypes.c_void_p, ctypes.POINTER(ICONINFO)]
    user32.GetIconInfo.restype = wt.BOOL
    gdi32.GetObjectW.argtypes = [ctypes.c_void_p, ctypes.c_int, ctypes.c_void_p]
    gdi32.GetObjectW.restype = ctypes.c_int
    user32.GetDC.argtypes = [ctypes.c_void_p]
    user32.GetDC.restype = ctypes.c_void_p
    user32.ReleaseDC.argtypes = [ctypes.c_void_p, ctypes.c_void_p]
    gdi32.CreateCompatibleDC.argtypes = [ctypes.c_void_p]
    gdi32.CreateCompatibleDC.restype = ctypes.c_void_p
    gdi32.DeleteDC.argtypes = [ctypes.c_void_p]
    gdi32.SelectObject.argtypes = [ctypes.c_void_p, ctypes.c_void_p]
    gdi32.SelectObject.restype = ctypes.c_void_p
    gdi32.GetDIBits.argtypes = [
        ctypes.c_void_p,
        ctypes.c_void_p,
        wt.UINT,
        wt.UINT,
        ctypes.c_void_p,
        ctypes.c_void_p,
        wt.UINT,
    ]
    gdi32.GetDIBits.restype = ctypes.c_int
    saved = 0
    for i in range(count):
        hicon = large[i]
        if not hicon:
            continue
        info = ICONINFO()
        if not user32.GetIconInfo(hicon, ctypes.byref(info)):
            continue
        bmp = BITMAP()
        gdi32.GetObjectW(info.hbmColor, ctypes.sizeof(BITMAP), ctypes.byref(bmp))
        w, h = bmp.bmWidth, bmp.bmHeight
        hdc = user32.GetDC(None)
        mem = gdi32.CreateCompatibleDC(hdc)
        header = BITMAPINFOHEADER()
        header.biSize = ctypes.sizeof(BITMAPINFOHEADER)
        header.biWidth = w
        header.biHeight = -h
        header.biPlanes = 1
        header.biBitCount = 32
        header.biCompression = 0
        buf = ctypes.create_string_buffer(w * h * 4)
        gdi32.SelectObject(mem, info.hbmColor)
        ok = gdi32.GetDIBits(mem, info.hbmColor, 0, h, buf, ctypes.byref(header), 0)
        gdi32.DeleteDC(mem)
        user32.ReleaseDC(None, hdc)
        if not ok:
            continue
        img = Image.frombuffer("RGBA", (w, h), buf, "raw", "BGRA", 0, 1)
        path = os.path.join(out_dir, "icon_%02d_%dx%d.png" % (i, w, h))
        img.save(path)
        saved += 1
    print("PNG salvati:", saved)


if __name__ == "__main__":
    exe = sys.argv[1] if len(sys.argv) > 1 else "msmoney.exe"
    out = sys.argv[2] if len(sys.argv) > 2 else "assets/icons/money"
    extract(os.path.abspath(exe), out)
