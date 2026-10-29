# -*- coding: utf-8 -*-
"""Clic nelle coordinate client della finestra dell'app.

Uso: python tools/click_window.py X Y [titolo]
"""
import ctypes
import sys
import time
from ctypes import wintypes

TITLE = sys.argv[3] if len(sys.argv) > 3 else "Microsoft Money 2000"
X = int(sys.argv[1]) if len(sys.argv) > 1 else 40
Y = int(sys.argv[2]) if len(sys.argv) > 2 else 75

user32 = ctypes.windll.user32
user32.SetProcessDPIAware()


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


wins = find_window(TITLE)
if not wins:
    print("finestra non trovata")
    sys.exit(1)
hwnd, name = wins[0]
user32.SetForegroundWindow(hwnd)
time.sleep(0.4)

point = wintypes.POINT(0, 0)
user32.ClientToScreen(hwnd, ctypes.byref(point))
sx, sy = point.x + X, point.y + Y
user32.SetCursorPos(sx, sy)
time.sleep(0.15)
user32.mouse_event(0x0002, 0, 0, 0, 0)  # left down
time.sleep(0.05)
user32.mouse_event(0x0004, 0, 0, 0, 0)  # left up
print(f"clic su '{name}' client ({X},{Y}) -> screen ({sx},{sy})")
