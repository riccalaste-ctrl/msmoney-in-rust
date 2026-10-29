# -*- coding: utf-8 -*-
"""Clic su coordinate client e digitazione Unicode nella finestra attiva.

Uso: python tools/type_window.py X Y "testo" [titolo]

Le strutture INPUT/KEYBDINPUT sono definite con la dimensione corretta per
x64: senza `ULONG_PTR` in `dwExtraInfo` e senza il padding, `SendInput`
rifiuta la chiamata e i caratteri non arrivano mai alla finestra.
"""
import ctypes
import sys
import time
from ctypes import wintypes

TITLE = sys.argv[4] if len(sys.argv) > 4 else "Microsoft Money 2000"
X = int(sys.argv[1]) if len(sys.argv) > 1 else 0
Y = int(sys.argv[2]) if len(sys.argv) > 2 else 0
TEXT = sys.argv[3] if len(sys.argv) > 3 else ""

user32 = ctypes.windll.user32
user32.SetProcessDPIAware()

ULONG_PTR = ctypes.c_ulonglong if ctypes.sizeof(ctypes.c_void_p) == 8 else ctypes.c_ulong


class KEYBDINPUT(ctypes.Structure):
    _fields_ = [
        ("wVk", wintypes.WORD),
        ("wScan", wintypes.WORD),
        ("dwFlags", wintypes.DWORD),
        ("time", wintypes.DWORD),
        ("dwExtraInfo", ULONG_PTR),
    ]


class MOUSEINPUT(ctypes.Structure):
    _fields_ = [
        ("dx", wintypes.LONG),
        ("dy", wintypes.LONG),
        ("mouseData", wintypes.DWORD),
        ("dwFlags", wintypes.DWORD),
        ("time", wintypes.DWORD),
        ("dwExtraInfo", ULONG_PTR),
    ]


class HARDWAREINPUT(ctypes.Structure):
    _fields_ = [
        ("uMsg", wintypes.DWORD),
        ("wParamL", wintypes.WORD),
        ("wParamH", wintypes.WORD),
    ]


class _INPUT_UNION(ctypes.Union):
    _fields_ = [("ki", KEYBDINPUT), ("mi", MOUSEINPUT), ("hi", HARDWAREINPUT)]


class INPUT(ctypes.Structure):
    _fields_ = [("type", wintypes.DWORD), ("union", _INPUT_UNION)]


user32.SendInput.argtypes = [wintypes.UINT, ctypes.POINTER(INPUT), ctypes.c_int]
user32.SendInput.restype = wintypes.UINT


def send_char(ch):
    inp = INPUT()
    inp.type = 1  # INPUT_KEYBOARD
    inp.union.ki.wVk = 0
    inp.union.ki.wScan = ord(ch)
    inp.union.ki.dwFlags = 0x0004  # KEYEVENTF_UNICODE
    inp.union.ki.time = 0
    inp.union.ki.dwExtraInfo = 0
    sent = user32.SendInput(1, ctypes.byref(inp), ctypes.sizeof(INPUT))
    if sent != 1:
        raise OSError(f"SendInput fallita per {ch!r}: {ctypes.get_last_error()}")


def send_key(vk, up=False):
    inp = INPUT()
    inp.type = 1
    inp.union.ki.wVk = vk
    inp.union.ki.wScan = 0
    inp.union.ki.dwFlags = 0x0002 if up else 0  # KEYEVENTF_KEYUP
    inp.union.ki.time = 0
    inp.union.ki.dwExtraInfo = 0
    user32.SendInput(1, ctypes.byref(inp), ctypes.sizeof(INPUT))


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
user32.ShowWindow(hwnd, 9)  # SW_RESTORE
user32.SetForegroundWindow(hwnd)
time.sleep(0.4)
point = wintypes.POINT(0, 0)
user32.ClientToScreen(hwnd, ctypes.byref(point))
user32.SetCursorPos(point.x + X, point.y + Y)
time.sleep(0.15)
user32.mouse_event(0x0002, 0, 0, 0, 0)
time.sleep(0.05)
user32.mouse_event(0x0004, 0, 0, 0, 0)
time.sleep(0.25)
# Seleziona tutto e sostituisce il contenuto del campo.
send_key(0x11)   # Ctrl
send_key(0x41)   # A
send_key(0x41, up=True)
send_key(0x11, up=True)
time.sleep(0.1)
for ch in TEXT:
    send_char(ch)
    time.sleep(0.015)
print(f"digitato '{TEXT}' su '{name}' client ({X},{Y})")
