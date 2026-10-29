# -*- coding: utf-8 -*-
"""Cattura la finestra dell'originale Microsoft Money 2000 (msmoney.exe).

Uso: python tools/capture_original.py output.png [--client]

Serve al confronto 1:1: cattura la finestra vera, non la reimplementazione.
"""
import ctypes
import subprocess
import sys
import time
from ctypes import wintypes

from PIL import ImageGrab

OUT = sys.argv[1] if len(sys.argv) > 1 else "screenshots/original.png"
CLIENT = "--client" in sys.argv

user32 = ctypes.windll.user32
kernel32 = ctypes.windll.kernel32
user32.SetProcessDPIAware()

PROCESS_QUERY_LIMITED_INFORMATION = 0x1000


def process_name(pid):
    handle = kernel32.OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, False, pid)
    if not handle:
        return ""
    try:
        size = wintypes.DWORD(1024)
        buf = ctypes.create_unicode_buffer(size.value)
        if kernel32.QueryFullProcessImageNameW(handle, 0, buf, ctypes.byref(size)):
            return buf.value.lower()
        return ""
    finally:
        kernel32.CloseHandle(handle)


def find_window():
    target = []

    @ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
    def callback(hwnd, _lparam):
        if not user32.IsWindowVisible(hwnd):
            return True
        length = user32.GetWindowTextLengthW(hwnd)
        if not length:
            return True
        text = ctypes.create_unicode_buffer(length + 1)
        user32.GetWindowTextW(hwnd, text, length + 1)
        if "Microsoft Money" not in text.value:
            return True
        pid = wintypes.DWORD()
        user32.GetWindowThreadProcessId(hwnd, ctypes.byref(pid))
        if "msmoney.exe" in process_name(pid.value):
            target.append((hwnd, text.value))
        return True

    user32.EnumWindows(callback, 0)
    return target[0] if target else (None, None)


hwnd, title = find_window()
if not hwnd:
    print("finestra originale non trovata")
    sys.exit(1)

if user32.GetForegroundWindow() != hwnd:
    user32.SetForegroundWindow(hwnd)
    time.sleep(0.5)

if CLIENT:
    rect = wintypes.RECT()
    user32.GetClientRect(hwnd, ctypes.byref(rect))
    point = wintypes.POINT(0, 0)
    user32.ClientToScreen(hwnd, ctypes.byref(point))
    x, y = point.x, point.y
    width, height = rect.right - rect.left, rect.bottom - rect.top
else:
    rect = wintypes.RECT()
    user32.GetWindowRect(hwnd, ctypes.byref(rect))
    x, y = rect.left, rect.top
    width, height = rect.right - rect.left, rect.bottom - rect.top

image = ImageGrab.grab(bbox=(x, y, x + width, y + height))
image.save(OUT)
print(f"catturata originale {title!r} ({width}, {height}) -> {OUT}")
