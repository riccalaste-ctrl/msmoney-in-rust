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
import csv
import hashlib
import json
import os
import shutil
import sqlite3
import subprocess
import sys
import tempfile
import time
from datetime import datetime, timezone
from pathlib import Path

from PIL import Image, ImageChops

import nav

ROOT = Path(__file__).resolve().parent.parent


def _app_root() -> Path:
    """L'albero installato del riferimento: radice + `System` (layout nuovo).

    Il vecchio riferimento era piatto (`msmoney.exe` nella radice); quello
    aggiornato ha l'eseguibile in `System\` e i dati nella radice, come
    `ExePath`/`HtmlCalcs` nel registro. Si riconosce la forma invece di
    sceglierla a mano.
    """
    # Il riferimento vivo è il payload del progetto originale, non la vecchia
    # copia `Money2000_Aggiornato` (che oggi non esiste più).
    for candidato in (
        ROOT.parent / "money aggiornato" / "work" / "payload",
        ROOT.parent / "Money2000_Aggiornato",
        ROOT.parent / "Money2000_Portable",
    ):
        if (candidato / "System" / "msmoney.exe").is_file() or (candidato / "msmoney.exe").is_file():
            return candidato
    return ROOT.parent / "money aggiornato" / "work" / "payload"


APP = _app_root()
OUT = ROOT / "screenshots" / "orig"
# L'originale riscrive l'archivio quando si chiude (ultima pagina, stato): se
# gli si passa il file dell'utente, ogni cattura cambia il riferimento. Si apre
# sempre una copia, così i due lati leggono gli stessi byte.
MIRROR = ROOT / ".parity" / "reference.mny"
PRISTINE = ROOT / ".parity" / "reference_aggiornato.mny"
REFERENCE_SHA = "370e22840704db6d8d56039ac2384d4844e168ede5124f279503338f19487155"
AA_MAX_PCT = 0.05
TOOL_VERSION = 3
FROZEN_STATUSES = {"date-frozen", "state-frozen", "input-exception"}
FINAL_STATUSES = {"exact", "aa-tolerated", "state-frozen", "date-frozen", "input-exception"}
CANDIDATE_STATUSES = {"aa-candidate", "state-candidate"}
REQUIRED_STATUSES = {
    "investimenti_ricerca": "input-exception",
    "rendiconto_destinazioni": "date-frozen",
    "rendiconti_mensili": "date-frozen",
}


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
    # «Fatturazione» ha un comando nel menu «Vai a» (id 155 nel dump): non
    # serve cliccare la linguetta.
    "fatturazione": (155, None),
}

# Pagine che non hanno un comando di menu: si arriva dalla pagina che le
# contiene e da un clic vero. Il registro è il primo conto dell'elenco
# «Selezionare un conto da utilizzare» (riga a y=104 nella cattura certificata).
CLICK_PAGES: dict[str, tuple[int, int, int, bool]] = {}

# Il registro è il registro di un conto: l'elenco dei conti espone
# `money://account/N` (N = id del conto; nei dump di UI Automation si vedono
# account/1..12). Si apre con DDE e si tiene il primo N il cui sigillo del
# titolo torna quello certificato — l'id dipende dall'archivio, quindi non si
# scrive nel codice.
ACCOUNT_PAGES = {"registro": 153}
ACCOUNT_URL = "money://account/{}"
ACCOUNT_RANGE = range(1, 13)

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

# Indirizzi delle sotto-linguette: sono i collegamenti che la striscia espone
# (letti da UI Automation nel rendiconto del 29/10). Il driver li manda al
# server DDE di Money, quindi la linguetta non va cliccata. «Ricerca» non ha
# un indirizzo noto: resta al clic postato, che su questa build non segue il
# collegamento, e la cattura lo dichiara rifiutandosi.
SUBTAB_URLS = {
    "investimenti_portafoglio": "money://navigate/Portfolio/",
    "investimenti_conti": "money://navigate/AcctManager/AST/1",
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
# Nome dei gruppi nel selettore: sono `ClassMoneyRadiobutton`, quindi si
# premono con `BM_CLICK` (il «&» della lettera di accesso non conta).
REPORT_GROUP_TITLES = {
    "rendiconti_disponibilita": "Disponibilità",
    "rendiconti_impegni": "Impegni di spesa",
    "rendiconti_investimenti": "Investimenti",
    "rendiconti_imposte": "Imposte",
    "rendiconti_mensili": "Rendiconti mensili",
    "rendiconti_preferiti": "Preferiti",
}

# Fascia delle sotto-linguette: x 150..340, y 62..90. Il sigillo dice quale
# linguetta è attiva: due pagine con lo stesso sigillo sono lo stesso clic
# fallito, non due pagine.
SUBTABS_CROP = (150, 62, 340, 90)

# Pagine che esistono solo come linguetta: non hanno un comando di menu.
# «Altro» non è una pagina: è un menu a discesa (due voci in questa build,
# «MoneyZone» e «Categorie e beneficiari»), e si legge con `--menu altro`.
TAB_PAGES: dict[str, str] = {}

# Rendiconti aperti: nemmeno loro hanno un comando di menu. Si arriva dal
# selettore (WM_COMMAND 159): la riga è una voce della `ListBox` che il
# selettore mostra (indice 0 = prima voce), il pulsante è «Vai a
# rendic./grafico». Entrambi si comandano con messaggi, non con clic.
REPORTS = {
    "rendiconto_destinazioni": (0, "Destinazioni di spesa"),
    "rendiconto_categorie": (3, "Spese suddivise per categoria"),
}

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
    if rect.right <= 0 or rect.bottom <= 0:
        # Finestra ridotta a icona (o appena creata): la si ripristina e si
        # rilegge il rettangolo, invece di dichiarare vuota la cattura.
        ctypes.windll.user32.ShowWindow(hwnd, 9)  # SW_RESTORE
        time.sleep(0.6)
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


def image_diff_stats(path_a: Path, path_b: Path):
    """Differenza pixel fra due PNG della stessa dimensione."""
    a = Image.open(path_a).convert("RGB")
    b = Image.open(path_b).convert("RGB")
    if a.size != b.size:
        return None, None, None
    diff = ImageChops.difference(a, b)
    r, g, b = diff.split()
    mask = ImageChops.lighter(ImageChops.lighter(r, g), b).point(
        lambda value: 255 if value else 0
    )
    count = mask.histogram()[255]
    pct = count / (a.width * a.height) * 100
    return count, pct, mask.getbbox()


def active_pipeline_problems() -> list[str]:
    """Cerca input fisico nei soli file della pipeline attiva."""
    parts = (
        ("SetCursor", "Pos"),
        ("mouse_", "event"),
        ("Send", "Input"),
        ("SetForeground", "Window"),
        ("AttachThread", "Input"),
    )
    problems: list[str] = []
    for path in (
        ROOT / "tools" / "nav.py",
        ROOT / "tools" / "golden.py",
        ROOT / "tools" / "dde_send.cs",
    ):
        if not path.exists():
            continue
        text = path.read_text(encoding="utf-8", errors="replace")
        for first, second in parts:
            token = first + second
            if token in text:
                problems.append(f"{path.name}: {token}")
    return problems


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
    """Tiene la finestra fuori schermo e fuori dalla barra delle applicazioni.

    Il nome resta per non toccare i punti di chiamata, ma non porta più nulla
    in primo piano: il driver lavora per messaggi, il fuoco non serve e la
    finestra non deve coprire quello che sta facendo l'utente.
    """
    nav.park(hwnd)


def click_client(hwnd: int, x: int, y: int, delay: float = 1.2) -> None:
    """Clic nelle coordinate cliente, come messaggio: il cursore non si muove.

    Arriva al controllo sotto il punto con i messaggi del mouse, che è quanto
    serve ai controlli nativi. Sul riquadro HTML delle sotto-linguette non
    segue il collegamento: lì la strada è DDE.
    """
    nav.post_click(hwnd, x, y)
    time.sleep(delay)


def double_click_client(hwnd: int, x: int, y: int, delay: float = 1.5) -> None:
    """Doppio clic come messaggio: il registro si apre dalla riga del conto."""
    nav.post_click(hwnd, x, y, double=True)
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


def prepare_archive(path: Path, workdir: Path) -> tuple[Path, str]:
    """Usa soltanto una copia temporanea: il riferimento non viene mai aperto."""
    if not PRISTINE.exists() or sha256_file(PRISTINE) != REFERENCE_SHA:
        raise SystemExit("archivio congelato assente o non certificato")
    source_hash = sha256_file(path)
    if path.resolve() == MIRROR.resolve() and source_hash != REFERENCE_SHA:
        raise SystemExit("archivio di riferimento modificato: nessuna cattura avviata")
    copy = workdir / "session.mny"
    shutil.copy2(path, copy)
    if sha256_file(copy) != source_hash:
        raise RuntimeError("copia dell'archivio non corrispondente alla sorgente")
    return copy, source_hash


def ensure_no_money() -> None:
    """Non interferire con sessioni Money esistenti o ambigue per DDE."""
    result = subprocess.run(
        ["tasklist", "/FI", "IMAGENAME eq msmoney.exe", "/FO", "CSV", "/NH"],
        capture_output=True, text=True, errors="replace", check=True,
    )
    output = result.stdout.strip()
    if not output:
        raise RuntimeError("impossibile verificare i processi Money: output vuoto")
    if output.startswith('"'):
        rows = list(csv.reader(output.splitlines()))
        if any(row and row[0].casefold() == "msmoney.exe" for row in rows):
            raise RuntimeError("Microsoft Money è già aperto: chiuderlo prima di avviare una cattura")
        raise RuntimeError("impossibile interpretare l'elenco dei processi Money")
    if not output.casefold().startswith(("informazioni:", "info:")):
        raise RuntimeError("impossibile interpretare l'elenco dei processi Money")


def cleanup(proc, hwnd: int = 0) -> None:
    """Chiude soltanto il processo avviato da questo runner."""
    if proc.poll() is not None:
        proc.wait()
        return
    if hwnd:
        u.PostMessageW(hwnd, WM_CLOSE, 0, 0)
        try:
            proc.wait(timeout=5)
            return
        except subprocess.TimeoutExpired:
            pass
    proc.kill()
    proc.wait(timeout=10)


def open_money(archive: Path, wait: float = 6.0):
    ensure_no_money()
    exe = EXE_DIR / "msmoney.exe"
    proc = subprocess.Popen([str(exe), str(archive)], cwd=str(APP))
    try:
        hwnd = 0
        for _ in range(90):
            if proc.poll() is not None:
                raise RuntimeError("Microsoft Money si è chiuso durante l'avvio")
            hwnd = frame_of(proc.pid)
            if hwnd:
                break
            time.sleep(1)
        if not hwnd:
            raise RuntimeError("finestra «MSMoney Frame» non trovata")
        time.sleep(wait)
        client = nav.resize_client(hwnd, 1360, 725)
        if client != (1360, 725):
            raise RuntimeError(f"area cliente {client[0]}×{client[1]}, attesa 1360×725")
        nav.park(hwnd)
        time.sleep(1)
        return proc, hwnd
    except BaseException:
        cleanup(proc)
        raise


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
    ensure_no_money()
    MIRROR.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="money_capture_", dir=MIRROR.parent) as directory:
        return _capture_pages(archive, pages, force, Path(directory))


def _capture_pages(archive: Path, pages: list[str], force: bool, workdir: Path) -> int:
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
    ensure_no_money()
    source = archive.resolve()
    archive, archive_hash = prepare_archive(source, workdir)
    # L'originale riscrive l'archivio quando si chiude (ultima pagina, stato):
    # se lo lasciamo fare, i byte del riferimento cambiano dopo la cattura e il
    # manifest non descrive più il file. Si tiene una copia e si rimette a posto.
    reference_bytes = archive.read_bytes()
    base = {
        "tool": f"golden.py v{TOOL_VERSION}",
        "archive": {"path": str(source), "sha256": archive_hash},
        "binaries": {
            "msmoney.exe": sha256_file(exe),
            "mnyob99.dll": sha256_file(dll),
        },
        "features": features(),
        "money_system": money_system(),
        "dpi": u.GetDpiForSystem() if hasattr(u, "GetDpiForSystem") else 96,
        "screen": [u.GetSystemMetrics(0), u.GetSystemMetrics(1)],
        "driver": nav.DESCRIPTION,
        "offscreen": True,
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
        old = load_manifests().get(name, {})
        if old.get("status") in FROZEN_STATUSES:
            print(f"  RIFIUTATA {name}: {old.get('status')} (congelata)")
            problems += 1
            continue
        proc, hwnd = open_money(archive)
        try:
            # Nessun cursore da spostare: la finestra sta fuori schermo e i
            # clic sono messaggi, quindi non c'è nessuna evidenziazione da
            # pulire prima della cattura.
            foreground(hwnd)
            time.sleep(0.2)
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
                time.sleep(1.5)  # il selettore disegna l'elenco prima della scelta
                # Il selettore ricorda l'ultimo gruppo: all'apertura può essere
                # «Preferiti», che ha la lista vuota. I due rendiconti
                # certificati stanno in «Spese personali»; il gruppo va scelto
                # prima della riga, altrimenti LB_SETCURSEL non ha voci.
                gruppo = nav.find_child(hwnd, "ClassMoneyRadiobutton", "Spese personali")
                if not nav.press(gruppo, pause=1.0):
                    raise SystemExit(f"gruppo «Spese personali» non trovato per «{label}»")
                time.sleep(1.0)  # il gruppo popola la ListBox
                lista = nav.find_child(hwnd, "ListBox")
                bottone = nav.find_child(hwnd, "ClassMoneyPushbutton", "Vai a rendic./grafico")
                if not nav.select_item(lista, row) or not nav.press(bottone, pause=5.0):
                    raise SystemExit(f"selettore dei rendiconti non usabile per «{label}»")
                method = (
                    f"WM_COMMAND {cmd} + BM_CLICK sul gruppo «Spese personali» "
                    f"+ LB_SETCURSEL {row} («{label}») "
                    f"+ BM_CLICK su «Vai a rendic./grafico»"
                )
            elif name in SUBTABS:
                parent, x, y, label = SUBTABS[name]
                cmd, _ = MENU_PAGES[parent]
                command(hwnd, cmd)
                time.sleep(1.0)  # l'area disegna la pagina prima delle linguette
                prima = capture(hwnd, prova)
                corpo = body_seal(prima)
                # La sotto-vista giusta si chiede al server DDE di Money, con
                # l'indirizzo che la linguetta espone. La navigazione può
                # cadere sulla vista sbagliata della stessa pagina (il
                # Portafoglio apre «Allocazione attività» al primo colpo), per
                # questo si insiste finché il sigillo del titolo non torna
                # quello certificato. Solo se DDE non riesce si ripiega sul
                # clic postato, che su questa build non segue il collegamento.
                atteso = load_manifests().get(name, {}).get("title_seal")
                usato = ""
                url = SUBTAB_URLS.get(name)
                if url:
                    for _ in range(3):
                        if not nav.dde(url):
                            break
                        for _ in range(10):
                            time.sleep(0.6)
                            dopo = capture(hwnd, prova)
                            if body_seal(dopo) != corpo:
                                break
                        if body_seal(dopo) == corpo:
                            continue
                        if not atteso or title_seal(dopo) == atteso:
                            usato = f"DDE {url}"
                            break
                    if usato == f"DDE {url}":
                        usato = f"DDE {url}" + (" (ripetuto)" if _ else "")
                if not usato:
                    click_client(hwnd, x, y)
                    for _ in range(10):
                        time.sleep(0.6)
                        dopo = capture(hwnd, prova)
                        if body_seal(dopo) != corpo:
                            usato = f"clic postato sulla linguetta «{label}» ({x},{y})"
                            break
                if not usato:
                    print(f"  RIFIUTATA {name}: il corpo non è cambiato (la linguetta non apre la pagina)")
                    prova.unlink(missing_ok=True)
                    problems += 1
                    continue
                method = f"WM_COMMAND {cmd} + {usato}"
            elif name in REPORT_GROUPS:
                cmd, _ = MENU_PAGES["rendiconti"]
                command(hwnd, cmd)
                time.sleep(1.2)
                prima = capture(hwnd, prova)
                corpo = body_seal(prima)
                radio = nav.find_child(hwnd, "ClassMoneyRadiobutton", REPORT_GROUP_TITLES[name])
                if not nav.press(radio):
                    print(f"  RIFIUTATA {name}: gruppo «{REPORT_GROUP_TITLES[name]}» non trovato")
                    prova.unlink(missing_ok=True)
                    problems += 1
                    continue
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
                    f"WM_COMMAND {cmd} + BM_CLICK sul gruppo "
                    f"«{REPORT_GROUP_TITLES[name]}»"
                )
            elif name in ACCOUNT_PAGES:
                cmd = ACCOUNT_PAGES[name]
                command(hwnd, cmd)
                time.sleep(1.2)
                atteso = load_manifests().get(name, {}).get("title_seal")
                usato = ""
                for n in ACCOUNT_RANGE:
                    if not nav.dde(ACCOUNT_URL.format(n)):
                        break
                    for _ in range(8):
                        time.sleep(0.5)
                        img_test = capture(hwnd, prova)
                        if atteso and title_seal(img_test) == atteso:
                            usato = f"DDE {ACCOUNT_URL.format(n)}"
                            break
                    if usato:
                        break
                if not usato:
                    print(f"  RIFIUTATA {name}: nessun conto apre il registro certificato")
                    prova.unlink(missing_ok=True)
                    problems += 1
                    continue
                method = f"WM_COMMAND {cmd} + {usato}"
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
            old_seal = old.get("title_seal")
            diff_count = diff_pct = diff_bbox = None
            extra: dict = {}
            new_status = old.get("status") or "exact"
            if path.exists():
                diff_count, diff_pct, diff_bbox = image_diff_stats(path, prova)
                if diff_count is None:
                    print(f"  RIFIUTATA {name}: dimensioni diverse dal certificato")
                    prova.unlink(missing_ok=True)
                    problems += 1
                    continue
                if new_status in ("aa-candidate", "aa-tolerated"):
                    if diff_count == 0:
                        new_status = "exact"
                    else:
                        # Una percentuale bassa non dimostra che siano bordi di testo.
                        print(f"  RIFIUTATA {name}: diff {diff_pct:.3f}%; antialiasing non dimostrato")
                        prova.unlink(missing_ok=True)
                        problems += 1
                        continue
                elif new_status == "state-candidate":
                    if diff_count != 0:
                        print(f"  RIFIUTATA {name}: stato diverso dal certificato ({diff_pct:.3f}%)")
                        prova.unlink(missing_ok=True)
                        problems += 1
                        continue
                    new_status = "exact"
                else:
                    if diff_count != 0:
                        print(f"  RIFIUTATA {name}: diff {diff_pct:.3f}% dal certificato")
                        prova.unlink(missing_ok=True)
                        problems += 1
                        continue
                    new_status = "exact"
            duplicate_of = seen.get(digest)
            if duplicate_of and not force:
                print(f"  RIFIUTATA {name}: identica a {duplicate_of} (comando fallito?)")
                prova.unlink(missing_ok=True)
                problems += 1
                continue
            if old_seal and seal != old_seal:
                # Scrivere qui vorrebbe dire sostituire una pagina certificata
                # con un'altra: è successo il 9/11 con i rendiconti, quando il
                # clic postato aprì un rendiconto diverso da quello atteso. La
                # cattura si scarta e la pagina resta quella di prima.
                print(f"  RIFIUTATA {name}: la fascia del titolo è cambiata (pagina diversa)")
                prova.unlink(missing_ok=True)
                problems += 1
                continue
            seen[digest] = name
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
            extra["status"] = new_status
            extra["frozen"] = new_status in FROZEN_STATUSES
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
            cleanup(proc, hwnd)
            if sha256_file(archive) != archive_hash:
                archive.write_bytes(reference_bytes)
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
    ensure_no_money()
    MIRROR.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="money_menu_", dir=MIRROR.parent) as directory:
        copy, _ = prepare_archive(archive, Path(directory))
        return _dump_menu(copy, tab)


def _dump_menu(archive: Path, tab: str) -> int:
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
        cleanup(proc, hwnd)


def verify() -> int:
    manifests = load_manifests()
    if not manifests:
        print("nessun manifest in screenshots/orig/")
        return 1
    problems = 0
    for label, path in (("operativo", MIRROR), ("congelato", PRISTINE)):
        if not path.exists():
            print(f"  archivio {label} assente: {path}")
            problems += 1
        else:
            digest = sha256_file(path)
            if digest != REFERENCE_SHA:
                print(
                    f"  archivio {label} non certificato: {digest[:12]} "
                    f"invece di {REFERENCE_SHA[:12]}"
                )
                problems += 1
    attesi = reference_binaries()
    counts: dict[str, int] = {}
    for name, data in sorted(manifests.items()):
        status = data.get("status")
        if status not in FINAL_STATUSES | CANDIDATE_STATUSES:
            print(f"  {name}: status mancante o sconosciuto ({status!r})")
            problems += 1
        else:
            counts[status] = counts.get(status, 0) + 1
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
        if data.get("archive", {}).get("sha256") != REFERENCE_SHA:
            print(f"  {name}: manifest non riferito all'archivio certificato")
            problems += 1
        if status != "input-exception":
            if not data.get("driver") or data.get("offscreen") is not True:
                print(f"  {name}: driver/offscreen non dichiarati")
                problems += 1
        if status in FROZEN_STATUSES and data.get("frozen") is not True:
            print(f"  {name}: {status} senza frozen=true")
            problems += 1
        if status == "aa-tolerated":
            pixel_diff = data.get("pixel_diff") or {}
            pct = pixel_diff.get("pct")
            if not isinstance(pct, (int, float)) or pct > AA_MAX_PCT:
                print(f"  {name}: tolleranza AA non valida o oltre {AA_MAX_PCT}%")
                problems += 1
    for name, expected in REQUIRED_STATUSES.items():
        actual = manifests.get(name, {}).get("status")
        if actual != expected:
            print(f"  {name}: status {actual!r} invece di {expected!r}")
            problems += 1
    candidates = sorted(
        n for n, d in manifests.items() if d.get("status") in CANDIDATE_STATUSES
    )
    if candidates:
        print(f"  candidati non risolti: {', '.join(candidates)}")
        problems += len(candidates)
    for violation in active_pipeline_problems():
        print(f"  input fisico nella pipeline attiva: {violation}")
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
    summary = ", ".join(
        f"{key}={counts.get(key, 0)}" for key in sorted(FINAL_STATUSES | CANDIDATE_STATUSES)
    )
    print(f"classi: {summary}")
    print(f"{valid} pagine con manifest, {len(manifests) - valid} senza PNG, {problems} problemi")
    return 1 if problems else 0


def align(archive: Path) -> int:
    """Importa l'archivio nell'archivio locale e verifica i conteggi.

    Senza questo passo il confronto al pixel mescola due dati diversi: è quello
    che era successo (1.200.100.000 Lit sull'originale, 1.194.100.000 nel guscio).
    """
    archive_hash = sha256_file(archive)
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
