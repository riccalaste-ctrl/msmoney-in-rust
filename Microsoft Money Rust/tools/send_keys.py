# -*- coding: utf-8 -*-
"""Invia una combinazione di tasti alla finestra in primo piano.

Uso: python tools/send_keys.py ctrl+shift+t

Serve a verificare le scorciatoie di MENU 1000 senza spostare il mouse: la
finestra di Money deve essere già in primo piano (tools/click_own.py la porta
davanti con un clic).
"""
import ctypes
import sys
import time
from ctypes import wintypes

COMBO = (sys.argv[1] if len(sys.argv) > 1 else "escape").lower().split("+")

VK = {
    "ctrl": 0x11,
    "shift": 0x10,
    "alt": 0x12,
    "esc": 0x1B,
    "escape": 0x1B,
    "enter": 0x0D,
    "tab": 0x09,
    "space": 0x20,
    "left": 0x25,
    "up": 0x26,
    "right": 0x27,
    "down": 0x28,
    "home": 0x24,
    "end": 0x23,
    "f1": 0x70,
    "f12": 0x7B,
}
for ch in "abcdefghijklmnopqrstuvwxyz":
    VK[ch] = ord(ch.upper())
for digit in "0123456789":
    VK[digit] = ord(digit)

user32 = ctypes.windll.user32
KEYEVENTF_KEYUP = 0x0002


def press(vk, up=False):
    user32.keybd_event(vk, 0, KEYEVENTF_KEYUP if up else 0, 0)


codes = [VK.get(part, None) for part in COMBO]
if any(code is None for code in codes):
    print("tasto sconosciuto in", COMBO)
    sys.exit(1)

for code in codes:
    press(code)
    time.sleep(0.03)
for code in reversed(codes):
    press(code, up=True)
    time.sleep(0.03)

hwnd = user32.GetForegroundWindow()
length = user32.GetWindowTextLengthW(hwnd)
buf = ctypes.create_unicode_buffer(length + 1)
user32.GetWindowTextW(hwnd, buf, length + 1)
print(f"inviato {'+'.join(COMBO)} a {buf.value!r}")
