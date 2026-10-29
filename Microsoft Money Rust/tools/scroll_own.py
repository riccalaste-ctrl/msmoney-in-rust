# -*- coding: utf-8 -*-
"""Scorre la NOSTRA finestra con la rotella.

Uso: python tools/scroll_own.py X Y DELTA

DELTA positivo scorre in alto, negativo in basso (unità: 120 per scatto).
"""
import ctypes
import sys
import time
from ctypes import wintypes

X = int(sys.argv[1]) if len(sys.argv) > 1 else 640
Y = int(sys.argv[2]) if len(sys.argv) > 2 else 400
DELTA = int(sys.argv[3]) if len(sys.argv) > 3 else -600
EXE = "microsoft-money-rust.exe"

user32 = ctypes.windll.user32
kernel32 = ctypes.windll.kernel32
user32.SetProcessDPIAware()

WM_MOUSEWHEEL = 0x020A


def process_name(pid):
    handle = kernel32.OpenProcess(0x1000, False, pid)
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


target = []


@ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
def callback(hwnd, _lparam):
    if not user32.IsWindowVisible(hwnd):
        return True
    pid = wintypes.DWORD()
    user32.GetWindowThreadProcessId(hwnd, ctypes.byref(pid))
    if EXE in process_name(pid.value) and user32.GetWindowTextLengthW(hwnd):
        target.append(hwnd)
    return True


user32.EnumWindows(callback, 0)
if not target:
    print("finestra non trovata")
    sys.exit(1)
hwnd = target[0]

# La rotella vuole coordinate dello schermo nel lParam.
point = wintypes.POINT(X, Y)
user32.ClientToScreen(hwnd, ctypes.byref(point))
lparam = (point.y << 16) | (point.x & 0xFFFF)
user32.SetForegroundWindow(hwnd)
time.sleep(0.3)
for _ in range(max(1, abs(DELTA) // 120)):
    step = 120 if DELTA > 0 else -120
    wparam = ((step & 0xFFFF) << 16) | 0
    user32.PostMessageW(hwnd, WM_MOUSEWHEEL, wparam, lparam)
    time.sleep(0.06)
print(f"rotella {DELTA} su ({X},{Y})")
