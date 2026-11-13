# -*- coding: utf-8 -*-
"""Diagnostica: finestra, foreground, punto sotto il cursore."""
import ctypes
from ctypes import wintypes

EXE = "microsoft-money-rust.exe"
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
        target.append((hwnd, pid.value))
    return True


user32.EnumWindows(callback, 0)
print("finestre:", len(target))
for hwnd, pid in target:
    length = user32.GetWindowTextLengthW(hwnd)
    buf = ctypes.create_unicode_buffer(length + 1)
    user32.GetWindowTextW(hwnd, buf, length + 1)
    rect = wintypes.RECT()
    user32.GetWindowRect(hwnd, ctypes.byref(rect))
    client = wintypes.RECT()
    user32.GetClientRect(hwnd, ctypes.byref(client))
    org = wintypes.POINT(0, 0)
    user32.ClientToScreen(hwnd, ctypes.byref(org))
    print(
        "hwnd=%s pid=%s title=%r rect=%s client=%s org=(%d,%d) enabled=%s"
        % (
            hwnd,
            pid,
            buf.value,
            (rect.left, rect.top, rect.right, rect.bottom),
            (client.right, client.bottom),
            org.x,
            org.y,
            bool(user32.IsWindowEnabled(hwnd)),
        )
    )

fg = user32.GetForegroundWindow()
length = user32.GetWindowTextLengthW(fg)
buf = ctypes.create_unicode_buffer(length + 1)
user32.GetWindowTextW(fg, buf, length + 1)
print("foreground:", fg, repr(buf.value))

if target:
    hwnd = target[0][0]
    org = wintypes.POINT(0, 0)
    user32.ClientToScreen(hwnd, ctypes.byref(org))
    px, py = org.x + 210, org.y + 251
    user32.SetCursorPos(px, py)
    point = wintypes.POINT(px, py)
    under = user32.WindowFromPoint(point)
    print("punto", (px, py), "window under:", under, "atteso:", hwnd, "uguale:", under == hwnd)
    root = user32.GetAncestor(under, 2)  # GA_ROOT
    print("root di sotto:", root, "uguale:", root == hwnd)
