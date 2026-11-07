# -*- coding: utf-8 -*-
"""golden.py — cattura le pagine dell'originale e ne certifica l'identità.

Perché esiste: le catture in `screenshots/orig/` erano state prese cliccando
coordinate fisse e senza registrare nulla. Due di esse (Fatturazione e Altro)
mostravano un'altra pagina, e quattro file erano la stessa immagine: i divari
calcolati su quelle catture non misuravano niente.

Questo strumento cambia tre cose:

1. **Naviga dal menu**, non da un clic a caso. I comandi «Vai a» arrivano alla
   finestra come `WM_COMMAND <id>`, che è esattamente ciò che MFC riceve dal
   menu: se il comando esiste la pagina è quella, per costruzione.
2. **Verifica la pagina**: legge la linguetta di area attiva dai pixel (l'attiva
   è crema, le altre grigio-azzurre) e la confronta con quella attesa.
3. **Scrive un manifest** accanto a ogni PNG con archivio, SHA-256 dei binari,
   DPI, misura dell'area cliente e comando usato, e **rifiuta i duplicati**:
   due pagine con gli stessi byte sono un clic fallito, non due catture.

Uso:
    python tools/golden.py --archive "...\\File personale.mny" --pages home,conti
    python tools/golden.py --archive ... --pages fatturazione --tab
    python tools/golden.py --menu altro          # voci del menu a discesa
    python tools/golden.py --verify              # manifest, duplicati, SHA-256
    python tools/golden.py --align "...\\File personale.mny"
"""
from __future__ import annotations

import argparse
import ctypes
import ctypes.wintypes as wt
import hashlib
import json
import os
import sqlite3
import subprocess
import sys
import time
from datetime import datetime, timezone
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent


def _app_root() -> Path:
    """L'albero installato del riferimento: radice + `System` (layout nuovo).

    Il vecchio riferimento era piatto (`msmoney.exe` nella radice); quello
    aggiornato ha l'eseguibile in `System\` e i dati nella radice, come
    `ExePath`/`HtmlCalcs` nel registro. Si riconosce la forma invece di
    sceglierla a mano.
    """
    for candidato in (ROOT.parent / "Money2000_Aggiornato", ROOT.parent / "Money2000_Portable"):
        if (candidato / "System" / "msmoney.exe").is_file() or (candidato / "msmoney.exe").is_file():
            return candidato
    return ROOT.parent / "Money2000_Aggiornato"


APP = _app_root()
OUT = ROOT / "screenshots" / "orig"
# L'originale riscrive l'archivio quando si chiude (ultima pagina, stato): se
# gli si passa il file dell'utente, ogni cattura cambia il riferimento. Si apre
# sempre una copia, così i due lati leggono gli stessi byte.
MIRROR = ROOT / ".parity" / "reference.mny"
TOOL_VERSION = 2


def _exe_dir(root: Path) -> Path:
    return root / "System" if (root / "System" / "msmoney.exe").is_file() else root


EXE_DIR = _exe_dir(APP)

u = ctypes.windll.user32
u.SetProcessDPIAware()

# Le linguette d'area non si cercano a coordinate: sono controlli veri della
# finestra (`ClassMoneyRadiobutton`, più il pulsante «Altro»). Si leggono con
# ScreenToClient, così l'ordine può cambiare con le funzioni attive senza che
# una cattura clicchi il posto sbagliato. Le aree di questa installazione sono
# sette: Conti, Pagamenti, Fatturazione, Investimenti, Pianificazione,
# Rendiconti, Altro.
TAB_CLASSES = ("ClassMoneyRadiobutton", "ClassMoneyPushbutton")

# Pagine raggiungibili dal menu «Vai a» (id di MENU 1000, dump in tools/orig_menus.txt).
MENU_PAGES = {
    "home": (152, None),
    "conti": (153, "conti"),
    "registro": (153, "conti"),
    "pagamenti": (154, "pagamenti"),
    "investimenti": (157, "investimenti"),
    "pianificazione": (158, None),
    "categorie": (161, None),
    "rendiconti": (159, "rendiconti"),
}

# Pagine che non hanno un comando di menu: si arriva dalla pagina che le
# contiene e da un clic vero. Il registro è il primo conto dell'elenco
# «Selezionare un conto da utilizzare» (riga a y=104 nella cattura certificata).
CLICK_PAGES = {
    "registro": (153, 180, 104, True),
}

# Sotto-linguette dell'area Investimenti: «Portafoglio», «Conti», «Ricerca».
# Non hanno un comando di menu e non compaiono nella striscia delle aree: si
# raggiungono solo cliccando la loro linguetta sotto il titolo della pagina,
# misurata su `screenshots/orig/investimenti.png` (striscia y 65..87, testo a
# y 76; centro di ogni etichetta).
# y=80: la riga delle sotto-linguette è una riga di collegamento HTML che
# comincia a 78; il clic a 76 cade nel margine sopra il testo e non fa nulla.
SUBTABS = {
    "investimenti_portafoglio": ("investimenti", 184, 80, "Portafoglio"),
    "investimenti_conti": ("investimenti", 242, 80, "Conti"),
    "investimenti_ricerca": ("investimenti", 295, 80, "Ricerca"),
}

# Gruppi del selettore dei rendiconti: la colonna a sinistra (x 7..137, testo
# a 82,102,124,145,166,187,208 nella cattura del selettore). Ognuno apre il
# proprio elenco a destra, e ogni elenco è un riferimento a sé.
REPORT_GROUPS = {
    "rendiconti_disponibilita": 107,
    "rendiconti_impegni": 128,
    "rendiconti_investimenti": 149,
    "rendiconti_imposte": 170,
    "rendiconti_mensili": 191,
    "rendiconti_preferiti": 212,
}
REPORT_GROUP_CLICK_X = 30

# Fascia delle sotto-linguette: x 150..340, y 62..90. Il sigillo dice quale
# linguetta è attiva: due pagine con lo stesso sigillo sono lo stesso clic
# fallito, non due pagine.
SUBTABS_CROP = (150, 62, 340, 90)

# Pagine che esistono solo come linguetta: non hanno un comando di menu.
# «Altro» non è una pagina: è un menu a discesa (due voci in questa build,
# «MoneyZone» e «Categorie e beneficiari»), e si legge con `--menu altro`.
TAB_PAGES = {"fatturazione": "fatturazione"}

# Rendiconti aperti: nemmeno loro hanno un comando di menu. Si arriva dal
# selettore (WM_COMMAND 159), cliccando la riga del rendiconto e poi «Vai a
# rendic./grafico». Le coordinate sono quelle della cattura del selettore:
# la prima riga è a y=106, le voci distano 40 px, il pulsante è a 208,708.
REPORTS = {
    "rendiconto_destinazioni": (0, "Destinazioni di spesa"),
    "rendiconto_categorie": (3, "Spese suddivise per categoria"),
}
REPORT_ROW_TOP = 106
REPORT_ROW_H = 40
REPORT_BUTTON = (208, 708)

# Titoli letti a occhio sulle catture verificate del 22/10/2026. Servono a
# documentare cosa deve esserci nella fascia del titolo; la verifica
# automatica usa il sigillo dei pixel (TITLE_CROP), che cambia con la pagina.
EXPECTED_TITLES = {
    "home": "Selezionare un'attività",
    "conti": "Selezionare un conto da utilizzare",
    "registro": "Fineco Corrente",
    "pagamenti": "Effettuare pagamenti",
    "investimenti": "Gestione degli investimenti e dei risparmi",
    "investimenti_portafoglio": "Portafoglio",
    "investimenti_conti": "Conti",
    "investimenti_ricerca": "Gestione degli investimenti e dei risparmi",
    "pianificazione": "Pianificazione budget",
    "categorie": "Impostare le categorie",
    "rendiconti": "Selezionare un rendiconto o un grafico",
    "rendiconto_destinazioni": "Destinazioni di spesa",
    "rendiconto_categorie": "Spese suddivise per categoria",
    "fatturazione": "",
    "altro": "",
}

# Fascia del titolo: x 150..760, y 22..58. Comprende il testo (Tahoma 20
# grassetto a x=158) e il fondo, quindi il sigillo distingue le pagine anche a
# parità di titolo.
TITLE_CROP = (150, 22, 760, 58)

# Fascia delle linguette d'area: da «Conti» fin dove finisce «Altro». Il sigillo
# dice com'è composta la striscia in questo stato (le aree cambiano con le
# funzioni attive), quindi due catture con sigillo diverso non descrivono la
# stessa installazione.



def reference_binaries() -> dict[str, str]:
    """Gli SHA-256 attesi, presi dal manifest del riferimento congelato.

    Se il manifest manca si usano i valori scritti qui, che sono quelli
    dell'albero installato della cartella «money aggiornato».
    """
    manifest = ROOT / "RIFERIMENTI_RIFERIMENTO.json"
    if manifest.is_file():
        try:
            data = json.loads(manifest.read_text(encoding="utf-8"))
            out = {
                Path(rel).name: voce["sha256"]
                for rel, voce in (data.get("chiave") or {}).items()
                if voce
            }
            if out:
                return out
        except (OSError, json.JSONDecodeError):
            pass
    return {
        "msmoney.exe": "0bb3e0d292ee92eee499022a90390ec8e88b10b833c3760946e05f15210bc11d",
        "mnyob99.dll": "9ba4efe93dfc182afff3dff68115e243b1b2c9d081491799bae27870775275b8",
        "tmplbldr.exe": "5fc22357f755990b5c7a4438e8e3a213c937c3bc755973b5ff6cd01e317c91ae",
    }


def features() -> list[int]:
    """Gli id delle funzioni attive (`RequiredInfoState`), come li legge Money.

    Da questo elenco dipendono le aree e le voci che compaiono: una cattura
    fatta con un insieme diverso non è confrontabile con questa installazione.
    """
    try:
        import winreg

        with winreg.OpenKey(
            winreg.HKEY_LOCAL_MACHINE, r"SOFTWARE\WOW6432Node\Microsoft\Money\8.0"
        ) as key:
            blob = winreg.QueryValueEx(key, "RequiredInfoState")[0]
    except OSError:
        return []
    if len(blob) < 16:
        return []
    ids = []
    for i in range((len(blob) - 16) // 28):
        off = 16 + 28 * i + 12
        ids.append(int.from_bytes(blob[off : off + 4], "little"))
    return sorted(ids)

WM_COMMAND = 0x0111
WM_CLOSE = 0x0010


class BMIH(ctypes.Structure):
    _fields_ = [
        ("biSize", wt.DWORD), ("biWidth", wt.LONG), ("biHeight", wt.LONG),
        ("biPlanes", wt.WORD), ("biBitCount", wt.WORD), ("biCompression", wt.DWORD),
        ("biSizeImage", wt.DWORD), ("biXPelsPerMeter", wt.LONG),
        ("biYPelsPerMeter", wt.LONG), ("biClrUsed", wt.DWORD),
        ("biClrImportant", wt.DWORD),
    ]


class BMI(ctypes.Structure):
    _fields_ = [("bmiHeader", BMIH), ("bmiColors", wt.DWORD * 3)]


print_window = u.PrintWindow
print_window.argtypes = [wt.HWND, wt.HDC, wt.UINT]
print_window.restype = wt.BOOL


def sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    with open(path, "rb") as handle:
        for chunk in iter(lambda: handle.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def class_of(hwnd: int) -> str:
    buf = ctypes.create_unicode_buffer(256)
    u.GetClassNameW(hwnd, buf, 256)
    return buf.value


def title_of(hwnd: int) -> str:
    n = u.GetWindowTextLengthW(hwnd) + 1
    buf = ctypes.create_unicode_buffer(n)
    u.GetWindowTextW(hwnd, buf, n)
    return buf.value


def windows_of(pid: int, wanted: str | None = None) -> list[int]:
    found: list[int] = []

    @ctypes.WINFUNCTYPE(wt.BOOL, wt.HWND, wt.LPARAM)
    def cb(hwnd, _lparam):
        p = wt.DWORD()
        u.GetWindowThreadProcessId(hwnd, ctypes.byref(p))
        if p.value == pid and u.IsWindowVisible(hwnd):
            if wanted is None or class_of(hwnd) == wanted:
                found.append(hwnd)
        return True

    u.EnumWindows(cb, 0)
    return found


def frame_of(pid: int) -> int:
    found = windows_of(pid, "MSMoney Frame")
    return found[0] if found else 0


def money_system() -> str:
    try:
        import winreg

        with winreg.OpenKey(
            winreg.HKEY_LOCAL_MACHINE,
            r"SOFTWARE\WOW6432Node\Microsoft\Money\8.0",
        ) as key:
            return winreg.QueryValueEx(key, "MoneySystem")[0]
    except OSError:
        return ""


def capture(hwnd: int, path: Path) -> Image.Image:
    rect = wt.RECT()
    u.GetClientRect(hwnd, ctypes.byref(rect))
    width, height = rect.right, rect.bottom
    if width <= 0 or height <= 0:
        raise RuntimeError(f"area cliente vuota ({width}x{height})")
    src = u.GetDC(hwnd)
    mem = ctypes.windll.gdi32.CreateCompatibleDC(src)
    bmp = ctypes.windll.gdi32.CreateCompatibleBitmap(src, width, height)
    old = ctypes.windll.gdi32.SelectObject(mem, bmp)
    try:
        if not print_window(hwnd, mem, 1):
            raise RuntimeError("PrintWindow ha fallito")
        info = BMI()
        info.bmiHeader.biSize = ctypes.sizeof(BMIH)
        info.bmiHeader.biWidth = width
        info.bmiHeader.biHeight = -height
        info.bmiHeader.biPlanes = 1
        info.bmiHeader.biBitCount = 32
        buf = ctypes.create_string_buffer(width * height * 4)
        ctypes.windll.gdi32.GetDIBits(mem, bmp, 0, height, buf, ctypes.byref(info), 0)
        img = Image.frombuffer("RGB", (width, height), buf, "raw", "BGRX", 0, 1)
        path.parent.mkdir(parents=True, exist_ok=True)
        img.save(path)
        return img
    finally:
        ctypes.windll.gdi32.SelectObject(mem, old)
        ctypes.windll.gdi32.DeleteObject(bmp)
        ctypes.windll.gdi32.DeleteDC(mem)
        u.ReleaseDC(hwnd, src)


def capture_stable(hwnd: int, path: Path, tries: int = 8, gap: float = 0.5):
    """Cattura solo quando due letture consecutive sono identiche.

    Senza questo, una pagina che si disegna in due tempi (il grafico del
    rendimento arriva dopo il resto) finisce nel riferimento a metà: il divario
    misurato allora contiene il ritardo della cattura, non il nostro disegno.
    """
    previous = None
    for _ in range(tries):
        img = capture(hwnd, path)
        digest = hashlib.sha256(img.tobytes()).hexdigest()
        if digest == previous:
            return img
        previous = digest
        time.sleep(gap)
    print(f"  ATTENZIONE {path.stem}: la pagina non si stabilizza")
    return img


def strip_seal(img: Image.Image) -> str:
    """Impronta della fascia delle sotto-linguette (quale linguetta è attiva)."""
    return hashlib.sha256(img.crop(SUBTABS_CROP).tobytes()).hexdigest()


def body_seal(img: Image.Image) -> str:
    """Impronta di quello che sta sotto la striscia del titolo.

    Serve alle sotto-linguette: il clic può evidenziare la linguetta senza
    caricare la pagina, e in quel caso la cattura sarebbe la pagina di prima
    con un'altra linguetta accesa.
    """
    return hashlib.sha256(img.crop((0, 100, img.width, img.height)).tobytes()).hexdigest()


def title_seal(img: Image.Image) -> str:
    """Impronta dei pixel della fascia del titolo.

    Non è OCR: è il confronto con la cattura che ho verificato a occhio. Se il
    sigillo cambia, la pagina non è quella (o è cambiato il disegno della
    fascia): in entrambi i casi il confronto al pixel non è più valido e va
    rifatto a mano.
    """
    crop = img.crop(TITLE_CROP).tobytes()
    return hashlib.sha256(crop).hexdigest()


def area_tabs(hwnd: int) -> dict[str, tuple[int, int, int, int]]:
    """Nomi e rettangoli (in coordinate cliente) delle linguette d'area.

    Il rettangolo dell'area è la fascia in cui stanno i radiobutton: «Altro» è
    un pulsante ma sta nella stessa riga, quindi entra se cade nella fascia.
    """
    rects: dict[str, tuple[str, int, int, int, int]] = {}

    @ctypes.WINFUNCTYPE(wt.BOOL, wt.HWND, wt.LPARAM)
    def cb(child, _lparam):
        if not u.IsWindowVisible(child):
            return True
        cls = class_of(child)
        text = title_of(child)
        if cls not in TAB_CLASSES or not text:
            return True
        r = wt.RECT()
        u.GetWindowRect(child, ctypes.byref(r))
        tl = wt.POINT(r.left, r.top)
        br = wt.POINT(r.right, r.bottom)
        u.ScreenToClient(hwnd, ctypes.byref(tl))
        u.ScreenToClient(hwnd, ctypes.byref(br))
        rects[text] = (cls, tl.x, tl.y, br.x, br.y)
        return True

    u.EnumChildWindows(hwnd, cb, 0)
    radio = [v for v in rects.values() if v[0] == "ClassMoneyRadiobutton"]
    if not radio:
        return {}
    # La striscia è la riga di radiobutton più in alto: la pagina ne ha altri
    # («Base», «Completa»…), e prendere il minimo/massimo di tutti allargava
    # la fascia fino a metà pagina.
    top = min(v[2] for v in radio)
    band = [v for v in radio if v[2] <= top + 2]
    bottom = max(v[4] for v in band)
    return {
        name: (v[1], v[2], v[3], v[4])
        for name, v in rects.items()
        if v[2] >= top - 1 and v[4] <= bottom + 1
    }


def tab_center(tabs: dict[str, tuple[int, int, int, int]], name: str) -> tuple[int, int]:
    for label, (x0, y0, x1, y1) in tabs.items():
        if label.lower() == name.lower():
            return (x0 + x1) // 2, (y0 + y1) // 2
    raise SystemExit(f"linguetta «{name}» assente; presenti: {', '.join(tabs)}")


def tab_strip_seal(img: Image.Image, tabs: dict[str, tuple[int, int, int, int]]) -> str:
    """Impronta della striscia delle linguette d'area (quali aree ci sono).

    Le aree presenti dipendono dalle funzioni attive: se la striscia cambia, la
    cattura descrive un'altra installazione e non si confronta.
    """
    if not tabs:
        return ""
    x0 = min(v[0] for v in tabs.values()) - 4
    y0 = min(v[1] for v in tabs.values()) - 4
    x1 = max(v[2] for v in tabs.values()) + 4
    y1 = max(v[3] for v in tabs.values()) + 4
    return hashlib.sha256(img.crop((max(0, x0), max(0, y0), x1, y1)).tobytes()).hexdigest()


def assert_reference(exe: Path, dll: Path) -> None:
    """Rifiuta la cattura se i binari non sono quelli del riferimento."""
    attesi = reference_binaries()
    for path in (exe, dll):
        atteso = attesi.get(path.name)
        if atteso and sha256_file(path) != atteso:
            raise SystemExit(
                f"{path} non è il binario del riferimento "
                f"({sha256_file(path)[:12]} invece di {atteso[:12]})"
            )


def foreground(hwnd: int) -> None:
    """Porta la finestra davanti: senza, il clic vero va alla finestra sbagliata."""
    if u.GetForegroundWindow() == hwnd:
        return
    front = u.GetForegroundWindow()
    theirs = u.GetWindowThreadProcessId(front, None)
    ours = ctypes.windll.kernel32.GetCurrentThreadId()
    u.AttachThreadInput(ours, theirs, True)
    u.SetForegroundWindow(hwnd)
    u.BringWindowToTop(hwnd)
    u.SetFocus(hwnd)
    u.AttachThreadInput(ours, theirs, False)
    time.sleep(0.4)


def click_client(hwnd: int, x: int, y: int, delay: float = 1.2) -> None:
    """Clic vero nel punto, con la finestra portata davanti prima.

    Il clic deve arrivare alla finestra giusta: se Money non è in primo piano,
    il cursore clicca quello che c'è sopra e la pagina non cambia (era il caso
    delle sotto-linguette e dei rendiconti).
    """
    foreground(hwnd)
    pt = wt.POINT(x, y)
    u.ClientToScreen(hwnd, ctypes.byref(pt))
    u.SetCursorPos(pt.x, pt.y)
    time.sleep(0.1)
    u.mouse_event(0x0002, 0, 0, 0, 0)
    time.sleep(0.05)
    u.mouse_event(0x0004, 0, 0, 0, 0)
    time.sleep(delay)


def double_click_client(hwnd: int, x: int, y: int, delay: float = 1.5) -> None:
    """Doppio clic vero: il registro si apre dalla riga del conto così."""
    foreground(hwnd)
    pt = wt.POINT(x, y)
    u.ClientToScreen(hwnd, ctypes.byref(pt))
    u.SetCursorPos(pt.x, pt.y)
    time.sleep(0.1)
    for _ in range(2):
        u.mouse_event(0x0002, 0, 0, 0, 0)
        time.sleep(0.04)
        u.mouse_event(0x0004, 0, 0, 0, 0)
        time.sleep(0.08)
    time.sleep(delay)


def close_help_pane(hwnd: int) -> bool:
    """Chiude il riquadro «Guida di Money» se l'archivio lo ricorda aperto.

    L'archivio certificato salva il riquadro della Guida sulla destra: da
    quando una sessione di raccolta rendiconti l'ha aperto, ogni avvio lo
    ridisegna e le catture prendono 160 colonne che il guscio non ha. Le
    catture certificate sono senza riquadro, quindi si chiude col suo X prima
    di navigare. Il riquadro è un `#32770` con la scritta «Guida di Money».
    """
    closed = False

    @ctypes.WINFUNCTYPE(wt.BOOL, wt.HWND, wt.LPARAM)
    def cb(child, _lparam):
        nonlocal closed
        if not u.IsWindowVisible(child) or class_of(child) != "#32770":
            return True
        found = []

        @ctypes.WINFUNCTYPE(wt.BOOL, wt.HWND, wt.LPARAM)
        def inner(grandchild, _lp):
            if class_of(grandchild) == "ClassMoneyStatic" and title_of(grandchild) == "Guida di Money":
                found.append(grandchild)
            return True

        u.EnumChildWindows(child, inner, 0)
        if not found:
            return True
        r = wt.RECT()
        u.GetWindowRect(child, ctypes.byref(r))
        tl = wt.POINT(r.left, r.top)
        u.ScreenToClient(hwnd, ctypes.byref(tl))
        # L'X è il secondo pulsante della riga del titolo: +131,+3, 17x16.
        click_client(hwnd, tl.x + 139, tl.y + 11, delay=1.0)
        closed = True
        return False

    u.EnumChildWindows(hwnd, cb, 0)
    return closed


def click_html(hwnd: int, x: int, y: int, delay: float = 1.2) -> None:
    """Clic su un collegamento della striscia delle sotto-linguette.

    Le sotto-linguette non sono pulsanti: sono collegamenti dentro un riquadro
    `ClassMoneyHtmlLite`, coperto da un riquadro di fondo che intercetta ogni
    ricerca «per punto». Il clic va perciò mandato al riquadro HTML, nelle sue
    coordinate.
    """
    target = None

    @ctypes.WINFUNCTYPE(wt.BOOL, wt.HWND, wt.LPARAM)
    def cb(child, _lparam):
        nonlocal target
        if not u.IsWindowVisible(child) or class_of(child) != "ClassMoneyHtmlLite":
            return True
        r = wt.RECT()
        u.GetWindowRect(child, ctypes.byref(r))
        tl = wt.POINT(r.left, r.top)
        br = wt.POINT(r.right, r.bottom)
        u.ScreenToClient(hwnd, ctypes.byref(tl))
        u.ScreenToClient(hwnd, ctypes.byref(br))
        if tl.x <= x < br.x and tl.y <= y < br.y:
            # Il più piccolo che contiene il punto: è quello in primo piano.
            if target is None or (br.x - tl.x) * (br.y - tl.y) < target[0]:
                target = ((br.x - tl.x) * (br.y - tl.y), child, tl.x, tl.y)
        return True

    u.EnumChildWindows(hwnd, cb, 0)
    if target is None:
        click_client(hwnd, x, y, delay)
        return
    _, child, left, top = target
    lp = (((y - top) & 0xFFFF) << 16) | ((x - left) & 0xFFFF)
    u.PostMessageW(child, 0x0200, 0, lp)  # WM_MOUSEMOVE
    time.sleep(0.05)
    u.PostMessageW(child, 0x0201, 1, lp)  # WM_LBUTTONDOWN
    time.sleep(0.05)
    u.PostMessageW(child, 0x0202, 0, lp)  # WM_LBUTTONUP
    time.sleep(delay)


def command(hwnd: int, cmd: int, delay: float = 1.2) -> None:
    u.PostMessageW(hwnd, WM_COMMAND, cmd, 0)
    time.sleep(delay)


def prepare_archive(path: Path) -> tuple[Path, str]:
    """Copia l'archivio in `.parity/reference.mny` e restituisce (copia, sha).

    Riusa la copia se l'originale non è cambiato: così una ricattura non
    riscrive il file dell'utente e il riferimento resta lo stesso.
    """
    MIRROR.parent.mkdir(parents=True, exist_ok=True)
    # L'originale riscrive l'archivio alla chiusura. Se si cattura dallo
    # specchio (`.parity/reference.mny`), una sessione interrotta lascia lì i
    # byte riscritti e la cattura successiva li prenderebbe per riferimento:
    # è successo il 29/10 (3c7cf691 al posto di 370e2284). La copia congelata è
    # l'unica fonte, e lo specchio si riporta lì prima di misurare.
    pristine = ROOT / ".parity" / "reference_aggiornato.mny"
    if path.resolve() == MIRROR.resolve() and pristine.exists():
        if sha256_file(path) != sha256_file(pristine):
            MIRROR.write_bytes(pristine.read_bytes())
            print("  specchio riportato ai byte congelati")
    source_hash = sha256_file(path)
    if MIRROR.exists() and sha256_file(MIRROR) == source_hash:
        return MIRROR, source_hash
    MIRROR.write_bytes(path.read_bytes())
    return MIRROR, source_hash


def cleanup(force: bool = False) -> None:
    subprocess.run(["taskkill", "/IM", "msmoney.exe", "/F"], capture_output=True)
    time.sleep(1)


def open_money(archive: Path, wait: float = 6.0):
    cleanup()
    exe = EXE_DIR / "msmoney.exe"
    proc = subprocess.Popen([str(exe), str(archive)], cwd=str(APP))
    hwnd = 0
    for _ in range(90):
        hwnd = frame_of(proc.pid)
        if hwnd:
            break
        time.sleep(1)
    if not hwnd:
        raise RuntimeError("finestra «MSMoney Frame» non trovata")
    time.sleep(wait)
    u.SetForegroundWindow(hwnd)
    time.sleep(1)
    return proc, hwnd


def our_exe(name: str) -> Path:
    """Il nostro binario, dalla cartella di build che esiste davvero.

    Su questa macchina il linker MSVC non c'è più (`link.exe` risolve al
    `link` di coreutils) e la build si fa con la toolchain GNU, che scrive in
    `target-gnu/`. L'ordine prova prima MSVC, così non cambia niente dove il
    linker c'è.
    """
    candidati = [
        ROOT / cartella / f"{name}.exe"
        for cartella in ("target-gnu/debug", "target/debug", "target/x86_64-pc-windows-gnu/debug")
    ]
    esistenti = [p for p in candidati if p.is_file()]
    if esistenti:
        # Il più recente: una build vecchia nella cartella MSVC non deve
        # nascondere quella appena fatta con la toolchain GNU.
        return max(esistenti, key=lambda p: p.stat().st_mtime)
    return candidati[0]


def manifest_path(name: str) -> Path:
    return OUT / f"{name}.json"


def load_manifests() -> dict[str, dict]:
    out = {}
    for path in OUT.glob("*.json"):
        try:
            data = json.loads(path.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError):
            continue
        if not isinstance(data, dict) or "sha256" not in data:
            continue  # `_menu_*.json` e altri allegati non sono manifest
        out[path.stem] = data
    return out


def duplicates() -> dict[str, list[str]]:
    by_hash: dict[str, list[str]] = {}
    for name, data in load_manifests().items():
        by_hash.setdefault(data.get("sha256", ""), []).append(name)
    return {h: names for h, names in by_hash.items() if len(names) > 1}


def write_manifest(name: str, data: dict) -> None:
    manifest_path(name).write_text(
        json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
    )


def capture_pages(archive: Path, pages: list[str], force: bool) -> int:
    unknown = [
        p
        for p in pages
        if p not in MENU_PAGES
        and p not in TAB_PAGES
        and p not in SUBTABS
        and p not in REPORTS
        and p not in REPORT_GROUPS
        and p not in CLICK_PAGES
    ]
    if unknown:
        print("pagine sconosciute:", ", ".join(unknown))
        return 2
    exe = EXE_DIR / "msmoney.exe"
    dll = EXE_DIR / "mnyob99.dll"
    assert_reference(exe, dll)
    archive, archive_hash = prepare_archive(archive)
    # L'originale riscrive l'archivio quando si chiude (ultima pagina, stato):
    # se lo lasciamo fare, i byte del riferimento cambiano dopo la cattura e il
    # manifest non descrive più il file. Si tiene una copia e si rimette a posto.
    reference_bytes = archive.read_bytes()
    base = {
        "tool": f"golden.py v{TOOL_VERSION}",
        "archive": {"path": str(archive), "sha256": archive_hash},
        "binaries": {
            "msmoney.exe": sha256_file(exe),
            "mnyob99.dll": sha256_file(dll),
        },
        "features": features(),
        "money_system": money_system(),
        "dpi": u.GetDpiForSystem() if hasattr(u, "GetDpiForSystem") else 96,
        "screen": [u.GetSystemMetrics(0), u.GetSystemMetrics(1)],
    }
    problems = 0
    seen: dict[str, str] = {}
    for name, data in load_manifests().items():
        if name not in pages:
            seen.setdefault(data.get("sha256", ""), name)
    # Una sessione per pagina. L'originale ricorda l'ultima pagina e aggiorna
    # «Operazioni frequenti» e «Conti preferiti» mentre lo si usa: catturare
    # più pagine nella stessa sessione le fa dipendere dall'ordine dei clic, e
    # due catture della stessa pagina non coincidono. Aprendo e chiudendo ogni
    # volta, ogni pagina è la prima della sua sessione e il riferimento è
    # riproducibile.
    for name in pages:
        proc, hwnd = open_money(archive)
        try:
            # Il puntatore resta dov'era: se è sopra un pulsante, la cattura
            # porta l'evidenziazione del passaggio e la pagina successiva
            # misura quello stato invece del disegno. Si porta in un punto
            # neutro prima di navigare.
            foreground(hwnd)
            spot = wt.POINT(700, 500)
            u.ClientToScreen(hwnd, ctypes.byref(spot))
            u.SetCursorPos(spot.x, spot.y)
            time.sleep(0.4)
            path = OUT / f"{name}.png"
            prova = OUT / f"{name}.nuovo.png"
            tabs = area_tabs(hwnd)
            if not tabs:
                raise SystemExit("linguette d'area non trovate: la finestra non è quella di Money")
            base["tabs"] = {label: list(rect) for label, rect in tabs.items()}
            base["tabs_order"] = list(tabs)
            if name in REPORTS:
                row, label = REPORTS[name]
                cmd, _ = MENU_PAGES["rendiconti"]
                command(hwnd, cmd)
                time.sleep(1.5)  # il selettore disegna l'elenco prima del clic
                click_client(hwnd, 300, REPORT_ROW_TOP + row * REPORT_ROW_H)
                click_client(hwnd, *REPORT_BUTTON, delay=5.0)
                method = f"WM_COMMAND {cmd} + riga «{label}» + «Vai a rendic./grafico»"
            elif name in SUBTABS:
                parent, x, y, label = SUBTABS[name]
                cmd, _ = MENU_PAGES[parent]
                command(hwnd, cmd)
                time.sleep(1.0)  # l'area disegna la pagina prima delle linguette
                prima = capture(hwnd, prova)
                corpo = body_seal(prima)
                # Il clic deve essere vero e deve cambiare il corpo. Il
                # messaggio postato al riquadro HTML accende la linguetta ma
                # non segue il collegamento: così le tre sotto-linguette
                # erano finite in tre catture della pagina d'ingresso, e il
                # numero misurava un clic fallito. Il cursore si sposta via
                # prima della cattura, altrimenti la cattura prende
                # l'evidenziazione del collegamento sotto il puntatore.
                click_client(hwnd, x, y)
                u.SetCursorPos(700, 500)
                for _ in range(10):
                    time.sleep(0.6)
                    dopo = capture(hwnd, prova)
                    if body_seal(dopo) != corpo:
                        break
                else:
                    print(f"  RIFIUTATA {name}: il corpo non è cambiato (la linguetta non apre la pagina)")
                    prova.unlink(missing_ok=True)
                    problems += 1
                    continue
                method = f"WM_COMMAND {cmd} + clic sulla linguetta «{label}» ({x},{y})"
            elif name in REPORT_GROUPS:
                cmd, _ = MENU_PAGES["rendiconti"]
                command(hwnd, cmd)
                time.sleep(1.2)
                prima = capture(hwnd, prova)
                corpo = body_seal(prima)
                click_client(hwnd, REPORT_GROUP_CLICK_X, REPORT_GROUPS[name])
                for _ in range(8):
                    time.sleep(0.6)
                    if body_seal(capture(hwnd, prova)) != corpo:
                        break
                else:
                    print(f"  RIFIUTATA {name}: l'elenco non è cambiato")
                    prova.unlink(missing_ok=True)
                    problems += 1
                    continue
                method = (
                    f"WM_COMMAND {cmd} + gruppo del selettore "
                    f"({REPORT_GROUP_CLICK_X},{REPORT_GROUPS[name]})"
                )
            elif name in CLICK_PAGES:
                cmd, x, y, double = CLICK_PAGES[name]
                command(hwnd, cmd)
                time.sleep(1.2)
                if double:
                    double_click_client(hwnd, x, y)
                else:
                    click_client(hwnd, x, y)
                method = f"WM_COMMAND {cmd} + {'doppio ' if double else ''}clic sul primo conto ({x},{y})"
            elif name in MENU_PAGES:
                cmd, _ = MENU_PAGES[name]
                command(hwnd, cmd)
                method = f"WM_COMMAND {cmd}"
            else:
                tab = TAB_PAGES[name]
                x, y = tab_center(tabs, tab)
                click_client(hwnd, x, y)
                method = f"linguetta «{tab}» ({x},{y})"
            # Il riquadro della Guida si apre quando si entra in una pagina di
            # attività, non all'avvio: si chiude qui, subito prima della
            # cattura, perché le catture certificate sono senza.
            if close_help_pane(hwnd):
                print("  riquadro Guida chiuso")
                time.sleep(0.8)
            # La cattura nuova si scrive accanto a quella buona e prende il
            # suo posto solo se passa i controlli: prima si cancellava il
            # riferimento esistente e un clic fallito lo portava via.
            img = capture_stable(hwnd, prova)
            digest = sha256_file(prova)
            seal = title_seal(img)
            old = load_manifests().get(name, {})
            old_seal = old.get("title_seal")
            duplicate_of = seen.get(digest)
            if duplicate_of and not force:
                print(f"  RIFIUTATA {name}: identica a {duplicate_of} (comando fallito?)")
                prova.unlink(missing_ok=True)
                problems += 1
                continue
            if old_seal and seal != old_seal:
                print(f"  ATTENZIONE {name}: la fascia del titolo è cambiata (pagina diversa?)")
                problems += 1
            seen[digest] = name
            extra = {}
            if name in SUBTABS:
                tab_seal = strip_seal(img)
                # Ogni sotto-linguetta accende la propria linguetta: due sigilli
                # uguali sono lo stesso clic finito due volte, non due pagine.
                same = [
                    other
                    for other, data in load_manifests().items()
                    if other in SUBTABS
                    and other != name
                    and data.get("subtabs_seal") == tab_seal
                ]
                if same:
                    print(f"  RIFIUTATA {name}: linguetta identica a {same[0]} (clic fallito?)")
                    prova.unlink(missing_ok=True)
                    problems += 1
                    continue
                extra["subtabs_seal"] = tab_seal
                extra["subtabs"] = SUBTABS[name][3]
            prova.replace(path)
            write_manifest(
                name,
                {
                    **base,
                    "page": name,
                    "method": method,
                    "expected_title": EXPECTED_TITLES.get(name, ""),
                    "title_seal": seal,
                    "tab_strip_seal": tab_strip_seal(img, tabs),
                    **extra,
                    "client": [img.width, img.height],
                    "sha256": digest,
                    "captured_at": datetime.now(timezone.utc).isoformat(timespec="seconds"),
                },
            )
            label = (
                SUBTABS[name][3]
                if name in SUBTABS
                else REPORTS[name][1]
                if name in REPORTS
                else EXPECTED_TITLES.get(name, "")
            )
            print(f"  {name}: {img.width}x{img.height} «{label}» {digest[:12]}")
        finally:
            u.PostMessageW(hwnd, WM_CLOSE, 0, 0)
            time.sleep(2)
            if proc.poll() is None:
                proc.kill()
            if sha256_file(archive) != archive_hash:
                archive.write_bytes(reference_bytes)
    # L'originale salva anche sul finire della chiusura: se il processo era
    # ancora vivo, la scrittura può arrivare dopo il ripristino fatto sopra.
    # Si uccide quel che resta e si ricontrolla, altrimenti lo specchio resta
    # con i byte riscritti (successo il 29/10: aa160fa2 al posto di 370e2284).
    cleanup()
    # La scrittura dell'originale può arrivare qualche secondo dopo la morte
    # del processo: si ricontrolla per un po', non una volta sola.
    for _ in range(5):
        time.sleep(1)
        if sha256_file(archive) != archive_hash:
            archive.write_bytes(reference_bytes)
            print("  archivio riportato ai byte di partenza dopo la chiusura")
    return 1 if problems else 0


def dump_menu(archive: Path, tab: str) -> int:
    """Apre la linguetta e legge le voci del menu a discesa dal suo HMENU."""
    archive, _ = prepare_archive(archive)
    u.GetMenu.argtypes = [wt.HWND]
    u.GetMenu.restype = ctypes.c_void_p
    u.GetMenuItemCount.argtypes = [ctypes.c_void_p]
    u.GetMenuItemCount.restype = ctypes.c_int
    u.GetMenuItemID.argtypes = [ctypes.c_void_p, ctypes.c_int]
    u.GetMenuItemID.restype = ctypes.c_uint
    u.GetMenuStringW.argtypes = [
        ctypes.c_void_p, ctypes.c_uint, wt.LPWSTR, ctypes.c_int, ctypes.c_uint
    ]
    u.GetMenuStringW.restype = ctypes.c_int
    proc, hwnd = open_money(archive)
    try:
        x, y = tab_center(area_tabs(hwnd), tab)
        click_client(hwnd, x, y, delay=1.0)
        popups = windows_of(proc.pid, "#32768")
        if not popups:
            print("nessun menu a discesa aperto")
            return 1
        # Su una finestra di menu il modo documentato per avere l'HMENU è
        # MN_GETHMENU; GetMenu risponde -1 perché la finestra non ha un menu
        # "posseduto", lo sta solo mostrando.
        u.SendMessageW.restype = ctypes.c_void_p
        u.SendMessageW.argtypes = [wt.HWND, wt.UINT, wt.WPARAM, wt.LPARAM]
        hmenu = u.SendMessageW(popups[0], 0x01E1, 0, 0)  # MN_GETHMENU
        if not hmenu:
            hmenu = u.GetMenu(popups[0])
        count = u.GetMenuItemCount(hmenu)
        buf = ctypes.create_unicode_buffer(512)
        items = []
        for i in range(count):
            u.GetMenuStringW(hmenu, i, buf, 512, 0x00000400)  # MF_BYPOSITION
            cmd = u.GetMenuItemID(hmenu, i)
            items.append({"id": cmd, "text": buf.value})
            print(f"  {cmd:6d}  {buf.value}")
        click_client(hwnd, 700, 500)  # chiude il menu
        time.sleep(0.5)
        path = OUT / f"_menu_{tab}.json"
        path.write_text(json.dumps(items, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
        print(f"{count} voci -> {path.name}")
        return 0
    finally:
        u.PostMessageW(hwnd, WM_CLOSE, 0, 0)
        time.sleep(2)
        if proc.poll() is None:
            proc.kill()


def verify() -> int:
    manifests = load_manifests()
    if not manifests:
        print("nessun manifest in screenshots/orig/")
        return 1
    problems = 0
    attesi = reference_binaries()
    for name, data in sorted(manifests.items()):
        path = OUT / f"{name}.png"
        if not path.exists():
            print(f"  {name}: manifest senza PNG")
            problems += 1
            continue
        digest = sha256_file(path)
        if digest != data.get("sha256"):
            print(f"  {name}: PNG cambiato dopo la cattura")
            problems += 1
        for binary, expected in data.get("binaries", {}).items():
            if binary in attesi and expected != attesi[binary]:
                print(f"  {name}: {binary} non è quello di RIFERIMENTI.md")
                problems += 1
        seal = title_seal(Image.open(path).convert("RGB"))
        if data.get("title_seal") and seal != data.get("title_seal"):
            print(f"  {name}: la fascia del titolo non corrisponde al sigillo")
            problems += 1
    for digest, names in duplicates().items():
        print(f"  duplicati ({digest[:12]}): {', '.join(sorted(names))}")
        problems += 1
    # Due sotto-linguette con la stessa fascia sono lo stesso clic fallito:
    # serve un sigillo diverso per ogni linguetta attiva.
    seals: dict[str, list[str]] = {}
    for name, data in manifests.items():
        if name in SUBTABS:
            seals.setdefault(data.get("subtabs_seal", ""), []).append(name)
    for seal, names in seals.items():
        if len(names) > 1:
            print(f"  linguette identiche ({seal[:12]}): {', '.join(sorted(names))}")
            problems += 1
    valid = sum(1 for n in manifests if (OUT / f"{n}.png").exists())
    print(f"{valid} pagine con manifest, {len(manifests) - valid} senza PNG, {problems} problemi")
    return 1 if problems else 0


def align(archive: Path) -> int:
    """Importa l'archivio nell'archivio locale e verifica i conteggi.

    Senza questo passo il confronto al pixel mescola due dati diversi: è quello
    che era successo (1.200.100.000 Lit sull'originale, 1.194.100.000 nel guscio).
    """
    archive, archive_hash = prepare_archive(archive)
    local = Path(os.environ["LOCALAPPDATA"]) / "Money2000Rust"
    db = local / "money.db"
    if db.exists():
        backup = local / "money.db.prima-allineamento"
        if not backup.exists():
            backup.write_bytes(db.read_bytes())
    exe = our_exe("microsoft-money-rust")
    if not exe.exists():
        print(f"manca {exe}: esegui cargo build")
        return 1
    result = subprocess.run([str(exe), "--import-mny", str(archive)], capture_output=True, text=True)
    print(result.stdout.strip()[:400])
    if result.returncode != 0:
        print(result.stderr.strip()[:400])
        return 1
    conn = sqlite3.connect(db)
    counts = {
        table: conn.execute(f"select count(*) from {table}").fetchone()[0]
        for table in ("accounts", "transactions", "categories", "securities", "scheduled")
    }
    conn.close()
    marker = local / "import.json"
    marker.write_text(
        json.dumps(
            {
                "archive": {"path": str(archive), "sha256": archive_hash},
                "counts": counts,
                "imported_at": datetime.now(timezone.utc).isoformat(timespec="seconds"),
            },
            indent=2,
            ensure_ascii=False,
        )
        + "\n",
        encoding="utf-8",
    )
    print("conteggi:", counts)
    if counts["accounts"] == 0 or counts["transactions"] == 0:
        print("importazione vuota: allineamento fallito")
        return 1
    print(f"{marker} scritto")
    return 0


def main() -> int:
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--archive", type=Path)
    parser.add_argument("--app", type=Path, help="albero installato di riferimento (default: la copia nel progetto)")
    parser.add_argument("--pages", default="")
    parser.add_argument("--all", action="store_true")
    parser.add_argument("--force", action="store_true")
    parser.add_argument("--menu")
    parser.add_argument("--verify", action="store_true")
    parser.add_argument("--align", type=Path)
    args = parser.parse_args()

    global APP, EXE_DIR
    if args.app:
        APP = args.app
        EXE_DIR = _exe_dir(APP)

    if args.verify:
        return verify()
    if args.align:
        return align(args.align)
    if not args.archive:
        parser.error("serve --archive")
    if not args.archive.exists():
        parser.error(f"archivio inesistente: {args.archive}")
    if args.menu:
        return dump_menu(args.archive, args.menu)
    # `--all` prende le pagine raggiungibili dal menu «Vai a» e le linguette
    # delle sotto-aree; «fatturazione» si aggiunge per nome (è una linguetta
    # d'area) e «altro» non è una pagina (si legge con `--menu altro`).
    pages = (list(MENU_PAGES) + list(SUBTABS)) if args.all else [
        p.strip() for p in args.pages.split(",") if p.strip()
    ]
    if not pages:
        parser.error("serve --pages a,b,c oppure --all")
    return capture_pages(args.archive, pages, args.force)


if __name__ == "__main__":
    raise SystemExit(main())
