# -*- coding: utf-8 -*-
"""Cattura la finestra del NOSTRO processo (microsoft-money-rust.exe).

Uso: python tools/capture_own.py output.png [nome_eseguibile]

Evita di catturare la finestra dell'originale Microsoft Money, che ha lo
stesso titolo "File personale - Microsoft Money".
"""
import ctypes
import subprocess
import sys
import time
from ctypes import wintypes

from PIL import ImageGrab

OUT = sys.argv[1] if len(sys.argv) > 1 else "screenshots/window.png"
EXE = (sys.argv[2] if len(sys.argv) > 2 else "microsoft-money-rust.exe").lower()

user32 = ctypes.windll.user32
kernel32 = ctypes.windll.kernel32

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
        pid = wintypes.DWORD()
        user32.GetWindowThreadProcessId(hwnd, ctypes.byref(pid))
        if EXE in process_name(pid.value):
            target.append(hwnd)
        return True

    user32.EnumWindows(callback, 0)

    # Il processo può avere più finestre visibili con un titolo (per esempio
    # un suggerimento o una lista a discesa aperta): si cattura la più grande,
    # che è la finestra principale.
    def area(hwnd):
        rect = wintypes.RECT()
        user32.GetWindowRect(hwnd, ctypes.byref(rect))
        return (rect.right - rect.left) * (rect.bottom - rect.top)

    # Una finestra ridotta a icona riporta un rettangolo finto in (-32000):
    # meglio sceglierne una aperta, se c'è.
    return max(target, key=lambda h: (not user32.IsIconic(h), area(h))) if target else None


hwnd = find_window()
if not hwnd:
    print("finestra non trovata")
    sys.exit(1)

# Avviata da "start" la finestra può restare ridotta a icona: senza ripristino
# la cattura sarebbe un rettangolo nero.
if user32.IsIconic(hwnd):
    user32.ShowWindow(hwnd, 9)  # SW_RESTORE
    time.sleep(0.8)

# Portare in primo piano solo se non lo e' gia': SetForegroundWindow su una
# finestra che ha un menu aperto lo chiude, e la cattura perderebbe il menu.
if user32.GetForegroundWindow() != hwnd:
    user32.SetForegroundWindow(hwnd)
    time.sleep(0.4)
time.sleep(0.15)
rect = wintypes.RECT()
user32.GetClientRect(hwnd, ctypes.byref(rect))
point = wintypes.POINT(0, 0)
user32.ClientToScreen(hwnd, ctypes.byref(point))
width = rect.right - rect.left
height = rect.bottom - rect.top
image = ImageGrab.grab(
    bbox=(point.x, point.y, point.x + width, point.y + height)
)
image.save(OUT)
print(f"catturata finestra pid {EXE} ({width}, {height}) -> {OUT}")
