# -*- coding: utf-8 -*-
"""Digita testo Unicode nella finestra in primo piano (senza clic).

Uso: python tools/type_keys.py "testo"

Serve a verificare il percorso di input puro: se UIA ha gia' dato il focus a
un controllo, questo helper invia solo i tasti e non sposta il cursore.
"""
import ctypes
import sys
import time
from ctypes import wintypes

ARGS = sys.argv[1:]
REPLACE = "--replace" in ARGS
TEXT = next((a for a in ARGS if a != "--replace"), "")

user32 = ctypes.windll.user32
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
    _fields_ = [("uMsg", wintypes.DWORD), ("wParamL", wintypes.WORD), ("wParamH", wintypes.WORD)]


class _U(ctypes.Union):
    _fields_ = [("ki", KEYBDINPUT), ("mi", MOUSEINPUT), ("hi", HARDWAREINPUT)]


class INPUT(ctypes.Structure):
    _fields_ = [("type", wintypes.DWORD), ("union", _U)]


user32.SendInput.argtypes = [wintypes.UINT, ctypes.POINTER(INPUT), ctypes.c_int]
user32.SendInput.restype = wintypes.UINT

print("INPUT size:", ctypes.sizeof(INPUT), "(atteso 40 su x64)")

if REPLACE:
    # Ctrl+A: seleziona il contenuto del campo attivo prima di sostituirlo.
    for vk, flags in [(0x11, 0), (0x41, 0), (0x41, 0x0002), (0x11, 0x0002)]:
        inp = INPUT()
        inp.type = 1
        inp.union.ki.wVk = vk
        inp.union.ki.dwFlags = flags
        user32.SendInput(1, ctypes.byref(inp), ctypes.sizeof(INPUT))
        time.sleep(0.03)

for ch in TEXT:
    inp = INPUT()
    inp.type = 1
    inp.union.ki.wScan = ord(ch)
    inp.union.ki.dwFlags = 0x0004
    sent = user32.SendInput(1, ctypes.byref(inp), ctypes.sizeof(INPUT))
    if sent != 1:
        print("SendInput errore", ctypes.get_last_error())
        break
    time.sleep(0.02)

hwnd = user32.GetForegroundWindow()
length = user32.GetWindowTextLengthW(hwnd)
buf = ctypes.create_unicode_buffer(length + 1)
user32.GetWindowTextW(hwnd, buf, length + 1)
print(f"primo piano: {buf.value!r}")
