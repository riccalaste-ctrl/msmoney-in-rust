# -*- coding: utf-8 -*-
"""Cattura la finestra dell'applicazione per la verifica visiva.

Uso: python tools/capture_window.py output.png [titolo]
"""
import ctypes
import sys
import time
from ctypes import wintypes

from PIL import ImageGrab

TITLE = sys.argv[2] if len(sys.argv) > 2 else "Microsoft Money 2000"
OUT = sys.argv[1] if len(sys.argv) > 1 else "screenshots/window.png"

user32 = ctypes.windll.user32


def find_window(title):
    result = []

    @ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
    def callback(hwnd, _lparam):
        if not user32.IsWindowVisible(hwnd):
            return True
        length = user32.GetWindowTextLengthW(hwnd)
        if length:
            buf = ctypes.create_unicode_buffer(length + 1)
            user32.GetWindowTextW(hwnd, buf, length + 1)
            if title.lower() in buf.value.lower():
                result.append((hwnd, buf.value))
        return True

    user32.EnumWindows(callback, 0)
    return result


for _ in range(40):
    wins = find_window(TITLE)
    if wins:
        break
    time.sleep(0.25)
if not wins:
    print("finestra non trovata")
    sys.exit(1)

hwnd, name = wins[0]
user32.SetForegroundWindow(hwnd)
time.sleep(0.8)
rect = wintypes.RECT()
user32.GetWindowRect(hwnd, ctypes.byref(rect))
bbox = (rect.left, rect.top, rect.right, rect.bottom)
img = ImageGrab.grab(bbox=bbox, all_screens=True)
img.save(OUT)
print(f"catturata '{name}' {img.size} -> {OUT}")
