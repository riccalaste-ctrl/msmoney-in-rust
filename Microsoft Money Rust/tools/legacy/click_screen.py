# -*- coding: utf-8 -*-
"""Clic a coordinate schermo e digitazione Unicode.

Uso: python tools/click_screen.py X Y ["testo"]
"""
import ctypes
import sys
import time
from ctypes import wintypes

X = int(sys.argv[1])
Y = int(sys.argv[2])
TEXT = sys.argv[3] if len(sys.argv) > 3 else ""

user32 = ctypes.windll.user32
user32.SetProcessDPIAware()


class KEYBDINPUT(ctypes.Structure):
    _fields_ = [
        ("wVk", wintypes.WORD),
        ("wScan", wintypes.WORD),
        ("dwFlags", wintypes.DWORD),
        ("time", wintypes.DWORD),
        ("dwExtraInfo", ctypes.POINTER(ctypes.c_ulong)),
    ]


class INPUT(ctypes.Structure):
    class _I(ctypes.Union):
        _fields_ = [("ki", KEYBDINPUT)]

    _fields_ = [("type", wintypes.DWORD), ("ii", _I)]


def send_char(ch):
    inp = INPUT()
    inp.type = 1
    inp.ii.ki.wVk = 0
    inp.ii.ki.wScan = ord(ch)
    inp.ii.ki.dwFlags = 0x0004
    inp.ii.ki.dwExtraInfo = ctypes.pointer(ctypes.c_ulong(0))
    user32.SendInput(1, ctypes.byref(inp), ctypes.sizeof(INPUT))
    time.sleep(0.015)


user32.SetCursorPos(X, Y)
time.sleep(0.2)
user32.mouse_event(0x0002, 0, 0, 0, 0)
time.sleep(0.05)
user32.mouse_event(0x0004, 0, 0, 0, 0)
time.sleep(0.3)
if TEXT:
    user32.keybd_event(0x11, 0, 0, 0)
    user32.keybd_event(0x41, 0, 0, 0)
    user32.keybd_event(0x41, 0, 2, 0)
    user32.keybd_event(0x11, 0, 2, 0)
    time.sleep(0.1)
    for ch in TEXT:
        send_char(ch)
print(f"clic ({X},{Y}) testo '{TEXT}'")
