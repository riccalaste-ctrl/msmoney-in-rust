# -*- coding: utf-8 -*-
"""nav.py — driver dell'originale senza input fisico.

Money si muove in tre modi, nessuno dei quali tocca cursore, fuoco o schermo:

* **DDE**: il server che Money registra per il protocollo `money://`
  (servizio «MoneyApp», topic «OpenURL»). Raggiunge aree, pagine e conti.
* **`WM_COMMAND <id>`**: le voci del menu «Vai a» (dump in
  `tools/orig_menus.txt`).
* **clic postato** (`WM_*` al controllo sotto il punto): i controlli nativi.

La finestra si tiene fuori schermo e con `WS_EX_TOOLWINDOW`, quindi non copre
niente e non compare nella barra delle applicazioni. `PrintWindow` la disegna
lo stesso: misurato, fuori schermo e a schermo danno la stessa immagine, zero
pixel di differenza.
"""
from __future__ import annotations

import ctypes
import subprocess
import time
from ctypes import wintypes as wt
from pathlib import Path

DESCRIPTION = ("nav v2: DDE MoneyApp/OpenURL + WM_COMMAND + LB_SETCURSEL/BM_CLICK "
               "+ clic postato, finestra fuori schermo")

u = ctypes.windll.user32

SWP_NOSIZE = 0x0001
SWP_NOZORDER = 0x0004
SWP_NOACTIVATE = 0x0010
SWP_FRAMECHANGED = 0x0020
GWL_EXSTYLE = -20
WS_EX_TOOLWINDOW = 0x00000080
WM_COMMAND = 0x0111
WM_MOUSEMOVE = 0x0200
WM_LBUTTONDOWN = 0x0201
WM_LBUTTONUP = 0x0202
WM_LBUTTONDBLCLK = 0x0203
CWP_SKIPINVISIBLE = 0x0001

# Fuori dai 1360x768 di questo schermo: la finestra resta disegnata ma
# invisibile, e nessuna app aperta viene coperta.
OFFSCREEN = (2000, 0)

# --- firme delle API -------------------------------------------------------
# Servono davvero: senza argtypes ctypes passa gli handle come interi a 32 bit
# e su x64 i puntatori vengono troncati (PostMessage a un HWND troncato non
# arriva a nessuno, DdeClientTransaction fallisce).
u.PostMessageW.argtypes = [wt.HWND, wt.UINT, wt.WPARAM, wt.LPARAM]
u.PostMessageW.restype = wt.BOOL
u.ChildWindowFromPointEx.argtypes = [wt.HWND, wt.POINT, ctypes.c_uint]
u.ChildWindowFromPointEx.restype = wt.HWND
u.GetWindowLongW.argtypes = [wt.HWND, ctypes.c_int]
u.GetWindowLongW.restype = ctypes.c_long
u.SetWindowLongW.argtypes = [wt.HWND, ctypes.c_int, ctypes.c_long]
u.SetWindowLongW.restype = ctypes.c_long
u.SetWindowPos.argtypes = [wt.HWND, wt.HWND, ctypes.c_int, ctypes.c_int,
                           ctypes.c_int, ctypes.c_int, ctypes.c_uint]
u.SetWindowPos.restype = wt.BOOL
u.GetWindowRect.argtypes = [wt.HWND, ctypes.POINTER(wt.RECT)]
u.GetWindowRect.restype = wt.BOOL
u.GetClientRect.argtypes = [wt.HWND, ctypes.POINTER(wt.RECT)]
u.GetClientRect.restype = wt.BOOL
u.ClientToScreen.argtypes = [wt.HWND, ctypes.POINTER(wt.POINT)]
u.ClientToScreen.restype = wt.BOOL
u.ScreenToClient.argtypes = [wt.HWND, ctypes.POINTER(wt.POINT)]
u.ScreenToClient.restype = wt.BOOL
u.GetWindow.argtypes = [wt.HWND, ctypes.c_uint]
u.GetWindow.restype = wt.HWND
u.IsWindowVisible.argtypes = [wt.HWND]
u.IsWindowVisible.restype = wt.BOOL

u.DdeInitializeW.argtypes = [ctypes.POINTER(ctypes.c_ulong), ctypes.c_void_p,
                             ctypes.c_uint, ctypes.c_uint]
u.DdeInitializeW.restype = ctypes.c_uint
u.DdeCreateStringHandleW.argtypes = [ctypes.c_ulong, ctypes.c_wchar_p, ctypes.c_int]
u.DdeCreateStringHandleW.restype = ctypes.c_void_p
u.DdeConnect.argtypes = [ctypes.c_ulong, ctypes.c_void_p, ctypes.c_void_p, ctypes.c_void_p]
u.DdeConnect.restype = ctypes.c_void_p
u.DdeClientTransaction.argtypes = [ctypes.c_char_p, ctypes.c_uint, ctypes.c_void_p,
                                   ctypes.c_void_p, ctypes.c_uint, ctypes.c_uint,
                                   ctypes.c_uint, ctypes.POINTER(ctypes.c_ulong)]
u.DdeClientTransaction.restype = ctypes.c_void_p
u.DdeFreeStringHandle.argtypes = [ctypes.c_ulong, ctypes.c_void_p]
u.DdeDisconnect.argtypes = [ctypes.c_void_p]
u.DdeUninitialize.argtypes = [ctypes.c_ulong]

CP_WINANSI = 1004
XTYP_EXECUTE = 0x4050
APPCLASS_STANDARD = 0


def dde_helper() -> Path | None:
    """Il client DDE a 32 bit, se c'è accanto a questo modulo.

    DDE non attraversa il confine 32/64 bit: Money è x86 e un client x64
    riceve DMLERR_NO_CONV_ESTABLISHED (0x400A). Misurato il 9/11/2026: lo
    stesso comando da un client x86 risponde «esito=ok», da Python a 64 bit
    no. Il client è quindi `dde_send.exe`, compilato a parte (vedi
    `dde_send.cs`).
    """
    exe = Path(__file__).with_name("dde_send.exe")
    return exe if exe.is_file() else None


def dde(url: str, timeout: int = 5000) -> bool:
    """Manda `url` al server DDE di Money: True se il comando è stato eseguito."""
    helper = dde_helper()
    if helper and ctypes.sizeof(ctypes.c_void_p) == 8:
        try:
            out = subprocess.run([str(helper), url], capture_output=True, text=True,
                                 timeout=timeout / 1000 + 5)
        except (OSError, subprocess.TimeoutExpired):
            return False
        return "esito=ok" in (out.stdout or "").lower()
    inst = ctypes.c_ulong(0)
    if u.DdeInitializeW(ctypes.byref(inst), None, APPCLASS_STANDARD, 0) != 0:
        return False
    svc = top = conv = 0
    try:
        svc = u.DdeCreateStringHandleW(inst, "MoneyApp", CP_WINANSI)
        top = u.DdeCreateStringHandleW(inst, "OpenURL", CP_WINANSI)
        conv = u.DdeConnect(inst, svc, top, None)
        if not conv:
            return False
        payload = url.encode("cp1252", "replace") + b"\0"
        result = ctypes.c_ulong(0)
        done = u.DdeClientTransaction(payload, len(payload), conv, None, 0,
                                      XTYP_EXECUTE, timeout, ctypes.byref(result))
        return bool(done)
    finally:
        if conv:
            u.DdeDisconnect(conv)
        if svc:
            u.DdeFreeStringHandle(inst, svc)
        if top:
            u.DdeFreeStringHandle(inst, top)
        u.DdeUninitialize(inst)


def command(hwnd: int, cmd: int, pause: float = 1.2) -> None:
    """Voce di menu come `WM_COMMAND`, ciò che MFC riceve dal menu."""
    u.PostMessageW(hwnd, WM_COMMAND, cmd, 0)
    time.sleep(pause)


def resize_client(hwnd: int, width: int, height: int) -> tuple[int, int]:
    """Porta l'area cliente alla misura certificata, fuori schermo.

    La finestra dell'originale si apre alla dimensione predefinita, che dipende
    dallo schermo; le catture certificate sono 1360×725. Il bordo e la barra
    del titolo vanno sommati al rettangolo esterno, e la misura va ripetuta
    perché il frame può cambiare dopo il primo `SetWindowPos`.
    """
    for _ in range(4):
        wr = wt.RECT()
        cr = wt.RECT()
        if not u.GetWindowRect(hwnd, ctypes.byref(wr)) or not u.GetClientRect(hwnd, ctypes.byref(cr)):
            break
        extra_w = (wr.right - wr.left) - cr.right
        extra_h = (wr.bottom - wr.top) - cr.bottom
        if (cr.right, cr.bottom) == (width, height):
            break
        u.SetWindowPos(
            hwnd,
            0,
            OFFSCREEN[0],
            OFFSCREEN[1],
            width + extra_w,
            height + extra_h,
            SWP_NOZORDER | SWP_NOACTIVATE,
        )
        time.sleep(0.3)
    cr = wt.RECT()
    u.GetClientRect(hwnd, ctypes.byref(cr))
    return cr.right, cr.bottom


def park(hwnd: int, x: int = OFFSCREEN[0], y: int = OFFSCREEN[1]) -> None:
    """Fuori schermo e senza voce nella barra: invisibile, ma disegnata."""
    ex = u.GetWindowLongW(hwnd, GWL_EXSTYLE)
    if not ex & WS_EX_TOOLWINDOW:
        u.SetWindowLongW(hwnd, GWL_EXSTYLE, ex | WS_EX_TOOLWINDOW)
        u.SetWindowPos(hwnd, 0, x, y, 0, 0,
                       SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED)
    else:
        u.SetWindowPos(hwnd, 0, x, y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE)


def on_screen(hwnd: int) -> bool:
    """True se la finestra tocca ancora lo schermo (per il manifest)."""
    r = wt.RECT()
    u.GetWindowRect(hwnd, ctypes.byref(r))
    return (r.left < u.GetSystemMetrics(0) and r.right > 0
            and r.top < u.GetSystemMetrics(1) and r.bottom > 0)


GW_CHILD = 5
GW_HWNDNEXT = 2


def _child_at(hwnd: int, x: int, y: int) -> tuple[int, int, int]:
    """Il controllo **più piccolo** che contiene il punto, con le coordinate sue.

    Non basta il primo figlio trovato: nella finestra di Money il riquadro che
    contiene le linguette è coperto da un riquadro di fondo che intercetta ogni
    ricerca «per punto», quindi il primo figlio è quello sbagliato e il
    messaggio finisce nel vuoto. Vince il più piccolo, che è il controllo
    disegnato davanti.
    """
    best = (hwnd, x, y, 1 << 62)
    stack = [(hwnd, x, y)]
    seen = 0
    while stack and seen < 4000:
        h, px, py = stack.pop()
        child = u.GetWindow(h, GW_CHILD)
        while child:
            seen += 1
            if u.IsWindowVisible(child):
                r = wt.RECT()
                u.GetWindowRect(child, ctypes.byref(r))
                tl = wt.POINT(r.left, r.top)
                br = wt.POINT(r.right, r.bottom)
                u.ScreenToClient(h, ctypes.byref(tl))
                u.ScreenToClient(h, ctypes.byref(br))
                if tl.x <= px < br.x and tl.y <= py < br.y:
                    p = wt.POINT(px, py)
                    u.ClientToScreen(h, ctypes.byref(p))
                    u.ScreenToClient(child, ctypes.byref(p))
                    area = (br.x - tl.x) * (br.y - tl.y)
                    if area < best[3]:
                        best = (child, p.x, p.y, area)
                    stack.append((child, p.x, p.y))
            child = u.GetWindow(child, GW_HWNDNEXT)
    return best[0], best[1], best[2]


def post_click(hwnd: int, x: int, y: int, double: bool = False,
               pause: float = 0.05) -> None:
    """Clic come messaggi, al controllo che sta sotto il punto (x, y)."""
    h, px, py = _child_at(hwnd, x, y)
    lp = ((py & 0xFFFF) << 16) | (px & 0xFFFF)
    u.PostMessageW(h, WM_MOUSEMOVE, 0, lp)
    time.sleep(pause)
    if double:
        u.PostMessageW(h, WM_LBUTTONDOWN, 1, lp)
        u.PostMessageW(h, WM_LBUTTONUP, 0, lp)
        u.PostMessageW(h, WM_LBUTTONDBLCLK, 1, lp)
        u.PostMessageW(h, WM_LBUTTONUP, 0, lp)
    else:
        u.PostMessageW(h, WM_LBUTTONDOWN, 1, lp)
        time.sleep(pause)
        u.PostMessageW(h, WM_LBUTTONUP, 0, lp)


# --- controlli nativi: messaggi, non clic ----------------------------------
# Il selettore dei rendiconti non è HTML: le righe sono una `ListBox` vera, i
# gruppi `ClassMoneyRadiobutton`, il pulsante `ClassMoneyPushbutton`. A questi
# si manda il messaggio che il clic produrrebbe — `LB_SETCURSEL` più
# `LBN_SELCHANGE` al padre, `BM_CLICK` — e non serve né cursore né fuoco.
BM_CLICK = 0x00F5
LB_SETCURSEL = 0x0186
LB_ERR = -1
WM_COMMAND_MSG = 0x0111
LBN_SELCHANGE = 1
GW_CHILD = 5
GW_HWNDNEXT = 2

u.SendMessageW.argtypes = [wt.HWND, wt.UINT, wt.WPARAM, wt.LPARAM]
u.SendMessageW.restype = ctypes.c_ssize_t


def _testo(hwnd: int) -> str:
    n = u.GetWindowTextLengthW(hwnd) + 1
    buf = ctypes.create_unicode_buffer(n)
    u.GetWindowTextW(hwnd, buf, n)
    return buf.value


def find_child(hwnd: int, cls: str = "", text: str = "") -> int:
    """Il discendente **visibile più grande** con questa classe e/o testo.

    Il testo si confronta senza «&» (lettera di accesso) e senza differenze di
    spazi: `ClassMoneyRadiobutton` espone «Spese persona&li».
    """
    def normale(s: str) -> str:
        return " ".join(s.replace("&", "").split()).lower()

    migliore, area_max = 0, 0
    stack = [hwnd]
    while stack:
        h = stack.pop()
        c = u.GetWindow(h, GW_CHILD)
        while c:
            if u.IsWindowVisible(c):
                classe = ctypes.create_unicode_buffer(256)
                u.GetClassNameW(c, classe, 256)
                if (not cls or classe.value == cls) and (
                    not text or normale(_testo(c)) == normale(text)
                ):
                    r = wt.RECT()
                    u.GetWindowRect(c, ctypes.byref(r))
                    area = (r.right - r.left) * (r.bottom - r.top)
                    if area > area_max:
                        migliore, area_max = c, area
                stack.append(c)
            c = u.GetWindow(c, GW_HWNDNEXT)
    return migliore


def press(hwnd: int, pause: float = 0.6) -> bool:
    """`BM_CLICK`: pulsanti e radio rispondono come al clic."""
    if not hwnd:
        return False
    u.PostMessageW(hwnd, BM_CLICK, 0, 0)
    time.sleep(pause)
    return True


def select_item(listbox: int, index: int, pause: float = 0.8) -> bool:
    """Sceglie la riga `index` e avvisa il padre (`LBN_SELCHANGE`)."""
    if not listbox:
        return False
    if u.SendMessageW(listbox, LB_SETCURSEL, index, 0) == LB_ERR:
        return False
    parent = u.GetParent(listbox)
    ctrl = u.GetDlgCtrlID(listbox) & 0xFFFF
    u.PostMessageW(parent, WM_COMMAND_MSG, (LBN_SELCHANGE << 16) | ctrl, listbox)
    time.sleep(pause)
    return True
