# -*- coding: utf-8 -*-
"""Clic nella nostra finestra tramite messaggi WM_* (nessun requisito di focus).

Uso: python tools/click_post.py X Y [doppio]
"""
import ctypes
import sys
import time
from ctypes import wintypes

X = int(sys.argv[1]) if len(sys.argv) > 1 else 40
Y = int(sys.argv[2]) if len(sys.argv) > 2 else 75
DOUBLE = len(sys.argv) > 3 and sys.argv[3] == "doppio"
EXE = "microsoft-money-rust.exe"

user32 = ctypes.windll.user32
kernel32 = ctypes.windll.kernel32
user32.SetProcessDPIAware()
WM_MOUSEMOVE = 0x0200
WM_LBUTTONDOWN = 0x0201
WM_LBUTTONUP = 0x0202
WM_LBUTTONDBLCLK = 0x0203
MK_LBUTTON = 0x0001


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
pos = X | (Y << 16)
user32.PostMessageW(hwnd, WM_MOUSEMOVE, 0, pos)
time.sleep(0.1)
user32.PostMessageW(hwnd, WM_LBUTTONDOWN, MK_LBUTTON, pos)
time.sleep(0.08)
user32.PostMessageW(hwnd, WM_LBUTTONUP, 0, pos)
if DOUBLE:
    time.sleep(0.05)
    user32.PostMessageW(hwnd, WM_LBUTTONDBLCLK, MK_LBUTTON, pos)
    time.sleep(0.05)
    user32.PostMessageW(hwnd, WM_LBUTTONUP, 0, pos)
print("post click", X, Y, "doppio" if DOUBLE else "")
