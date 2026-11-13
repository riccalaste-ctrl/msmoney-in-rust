# -*- coding: utf-8 -*-
"""Clic nelle coordinate client della NOSTRA finestra.

Uso: python tools/click_own.py X Y
"""
import ctypes
import sys
import time
from ctypes import wintypes

X = int(sys.argv[1]) if len(sys.argv) > 1 else 40
Y = int(sys.argv[2]) if len(sys.argv) > 2 else 75
EXE = (sys.argv[3] if len(sys.argv) > 3 else "microsoft-money-rust.exe").lower()

user32 = ctypes.windll.user32
kernel32 = ctypes.windll.kernel32
user32.SetProcessDPIAware()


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
# Windows rifiuta SetForegroundWindow se un'altra applicazione ha il fuoco:
# ci si aggancia al thread in primo piano per portare davvero la finestra
# davanti, altrimenti il clic finirebbe sull'applicazione sbagliata.
foreground = user32.GetForegroundWindow()
foreground_tid = user32.GetWindowThreadProcessId(foreground, None)
current_tid = kernel32.GetCurrentThreadId()
user32.AttachThreadInput(current_tid, foreground_tid, True)
user32.SetForegroundWindow(hwnd)
user32.BringWindowToTop(hwnd)
user32.SetFocus(hwnd)
user32.AttachThreadInput(current_tid, foreground_tid, False)
time.sleep(0.4)
point = wintypes.POINT(0, 0)
user32.ClientToScreen(hwnd, ctypes.byref(point))
sx, sy = point.x + X, point.y + Y
user32.SetCursorPos(sx, sy)
time.sleep(0.2)
user32.mouse_event(0x0002, 0, 0, 0, 0)
time.sleep(0.05)
user32.mouse_event(0x0004, 0, 0, 0, 0)
print(f"clic client ({X},{Y}) -> screen ({sx},{sy})")
