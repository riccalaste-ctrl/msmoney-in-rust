# -*- coding: utf-8 -*-
"""shell_pages.py — apre il guscio nativo e cattura le pagine.

Uso:
    python tools/shell_pages.py home click:170,8 cap:accounts ...

Opzioni (prima delle tappe, tutte facoltative):
    --exe=<percorso>   altro eseguibile, per esempio il programma installato
    --cwd=<cartella>   cartella di lavoro del processo
    --arg=<argomento>  argomento da passare all'eseguibile (ripetibile)
    --home=<cartella>  MONEY2000RUST_HOME, per non toccare l'archivio personale
    --out=<cartella>   dove salvare le catture (default screenshots/shell)

Le tappe `cap:nome` salvano `<out>/<nome>.png`; `click:x,y` clicca nelle
coordinate cliente; `clickid:<template>:<controllo>` clicca al centro del
rettangolo che l'app ha davvero dipinto (`MONEY_HIT_LOG`), senza coordinate a
mano; `tab:nome` sceglie una linguetta d'area; `msg:nome` legge
il testo della finestra di messaggio aperta dal comando precedente, la salva
come immagine e la chiude con OK. I comandi dei menu sono `WM_COMMAND`
`4000 + id` (`cmd:8998` apre la procedura guidata del prestito, `cmd:9000+i`
la i-esima finestra del catalogo). `hoverall:<id>:<nome>` è il banco di prova
del puntatore: con `--env=MONEY_TIP_LOG=<file>` l'app annota ogni etichetta
accorciata (`TIP`) e ogni tooltip disegnato (`DRAW`); la tappa manda due veri
WM_MOUSEMOVE al centro di ogni etichetta e fallisce se il testo intero non è
stato mostrato.
"""
from __future__ import annotations

import ctypes
import ctypes.wintypes as wt
import hashlib
import json
import os
import subprocess
import sys
import time
from datetime import datetime, timezone
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent


def _exe() -> Path:
    # Il linker MSVC non è disponibile su questa macchina: la build si fa con
    # la toolchain GNU e finisce in `target-gnu/`. Si prende il binario più
    # recente, così una build vecchia nella cartella MSVC non lo nasconde.
    candidati = [
        ROOT / cartella / "shell_native.exe"
        for cartella in ("target-gnu/debug", "target/debug", "target/x86_64-pc-windows-gnu/debug")
    ]
    esistenti = [p for p in candidati if p.is_file()]
    if esistenti:
        return max(esistenti, key=lambda p: p.stat().st_mtime)
    return candidati[0]


EXE = _exe()
OUT = ROOT / "screenshots" / "shell"
CWD = ROOT
ARGS: list[str] = []
ENV = os.environ.copy()
ARCHIVE: Path | None = None
# Dimensione del cliente, in pixel, di ogni cattura. È quella del PC: se la
# finestra si adattasse allo schermo, sul runner del cloud (1024 px) uscirebbe
# 1028×725 invece di 1360×725 e le due immagini non sarebbero confrontabili.
SIZE = (1360, 725)
MANIFEST: list[dict] = []
STARTED_AT = datetime.now(timezone.utc).isoformat(timespec="seconds")

u = ctypes.windll.user32
u.SetProcessDPIAware()

# Centri delle sette linguette. Le coordinate storiche (158, 194, 255, 327,
# 397, 472, 538) non stanno più con il carattere di sistema: il guscio
# distribuisce le etichette in base alla loro larghezza.
TABS = {
    "conti": 171,
    "pagamenti": 236,
    "fatturazione": 323,
    "investimenti": 415,
    "pianificazione": 513,
    "rendiconti": 608,
    "altro": 675,
}

# Sotto-linguette dell'area Investimenti: centro dello slot, y della striscia.
INVEST_TABS = {"portafoglio": 198, "conti": 282, "ricerca": 354}


def text_of(h):
    n = u.GetWindowTextLengthW(h) + 1
    b = ctypes.create_unicode_buffer(n)
    u.GetWindowTextW(h, b, n)
    return b.value


def pid_of(h):
    p = wt.DWORD()
    u.GetWindowThreadProcessId(h, ctypes.byref(p))
    return p.value


def find_window(pid):
    found = []

    @ctypes.WINFUNCTYPE(wt.BOOL, wt.HWND, wt.LPARAM)
    def cb(h, _l):
        if pid_of(h) == pid and u.IsWindowVisible(h) and u.GetWindowTextLengthW(h):
            found.append(h)
        return True

    u.EnumWindows(cb, 0)
    return found[0] if found else 0


def client_origin(h):
    r = wt.RECT()
    u.GetClientRect(h, ctypes.byref(r))
    pt = wt.POINT(0, 0)
    u.ClientToScreen(h, ctypes.byref(pt))
    return pt.x, pt.y, r.right, r.bottom


class BITMAPINFOHEADER(ctypes.Structure):
    _fields_ = [
        ("biSize", wt.DWORD),
        ("biWidth", wt.LONG),
        ("biHeight", wt.LONG),
        ("biPlanes", wt.WORD),
        ("biBitCount", wt.WORD),
        ("biCompression", wt.DWORD),
        ("biSizeImage", wt.DWORD),
        ("biXPelsPerMeter", wt.LONG),
        ("biYPelsPerMeter", wt.LONG),
        ("biClrUsed", wt.DWORD),
        ("biClrImportant", wt.DWORD),
    ]


class BITMAPINFO(ctypes.Structure):
    _fields_ = [("bmiHeader", BITMAPINFOHEADER), ("bmiColors", wt.DWORD * 3)]


print_window = u.PrintWindow
print_window.argtypes = [wt.HWND, wt.HDC, wt.UINT]
print_window.restype = wt.BOOL


def _sha256(path: Path | None) -> str:
    if path is None or not path.is_file():
        return ""
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for block in iter(lambda: handle.read(1 << 20), b""):
            digest.update(block)
    return digest.hexdigest()


def _window_title(h) -> str:
    n = u.GetWindowTextLengthW(h) + 1
    b = ctypes.create_unicode_buffer(n)
    u.GetWindowTextW(h, b, n)
    return b.value


def _window_class(h) -> str:
    b = ctypes.create_unicode_buffer(256)
    u.GetClassNameW(h, b, 256)
    return b.value


def capture(h, name, box=None):
    """Cattura il contenuto della NOSTRA finestra anche se è coperta.

    `box` è (x, y, w, h) nel client: serve a ritagliare il rettangolo di un
    dialogo senza salvare l'intera finestra. Il manifest registra il ritaglio.
    """
    r = wt.RECT()
    u.GetClientRect(h, ctypes.byref(r))
    window_rect = wt.RECT()
    u.GetWindowRect(h, ctypes.byref(window_rect))
    width, height = r.right, r.bottom
    if width <= 0 or height <= 0:
        print("saltata", name)
        return
    src = u.GetDC(h)
    mem = ctypes.windll.gdi32.CreateCompatibleDC(src)
    bmp = ctypes.windll.gdi32.CreateCompatibleBitmap(src, width, height)
    old = ctypes.windll.gdi32.SelectObject(mem, bmp)
    ok = print_window(h, mem, 1)  # PW_CLIENTONLY
    info = BITMAPINFO()
    info.bmiHeader.biSize = ctypes.sizeof(BITMAPINFOHEADER)
    info.bmiHeader.biWidth = width
    info.bmiHeader.biHeight = -height
    info.bmiHeader.biPlanes = 1
    info.bmiHeader.biBitCount = 32
    info.bmiHeader.biCompression = 0
    buf = ctypes.create_string_buffer(width * height * 4)
    ctypes.windll.gdi32.GetDIBits(mem, bmp, 0, height, buf, ctypes.byref(info), 0)
    ctypes.windll.gdi32.SelectObject(mem, old)
    ctypes.windll.gdi32.DeleteObject(bmp)
    ctypes.windll.gdi32.DeleteDC(mem)
    u.ReleaseDC(h, src)
    if not ok:
        print("PrintWindow fallita", name)
        return
    img = Image.frombuffer("RGB", (width, height), buf, "raw", "BGRX", 0, 1)
    if box is not None:
        bx, by, bw, bh = (int(v) for v in box)
        bx = max(0, min(bx, width - 1))
        by = max(0, min(by, height - 1))
        bw = max(1, min(bw, width - bx))
        bh = max(1, min(bh, height - by))
        img = img.crop((bx, by, bx + bw, by + bh))
    OUT.mkdir(parents=True, exist_ok=True)
    img.save(OUT / f"{name}.png")
    crop = list(box) if box is not None else [0, 0, width, height]
    MANIFEST.append({
        "name": name,
        "png": str((OUT / f"{name}.png").relative_to(ROOT)),
        "sha256": _sha256(OUT / f"{name}.png"),
        "client": [width, height],
        "crop": crop,
        "png_size": [img.width, img.height],
        "window_rect": [window_rect.left, window_rect.top, window_rect.right, window_rect.bottom],
        "title": _window_title(h),
        "class": _window_class(h),
        "captured_at": datetime.now(timezone.utc).isoformat(timespec="seconds"),
    })
    write_manifest()
    print("catturata", name, img.size)


def write_manifest() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    data = {
        "tool": "shell_pages.py",
        "started_at": STARTED_AT,
        "exe": str(EXE),
        "exe_sha256": _sha256(EXE),
        "archive": str(ARCHIVE) if ARCHIVE else None,
        "archive_sha256": _sha256(ARCHIVE) if ARCHIVE else "",
        "home": ENV.get("MONEY2000RUST_HOME", ""),
        "db": ENV.get("MONEY2000_DB", ""),
        "args": ARGS,
        "captures": MANIFEST,
    }
    (OUT / "capture_manifest.json").write_text(
        json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
    )


def dialogs(pid):
    """Le finestre di messaggio aperte dal processo (classe #32770)."""
    found = []

    @ctypes.WINFUNCTYPE(wt.BOOL, wt.HWND, wt.LPARAM)
    def cb(h, _l):
        if pid_of(h) == pid and u.IsWindowVisible(h) and window_class(h) == "#32770":
            found.append(h)
        return True

    u.EnumWindows(cb, 0)
    return found


def window_class(h):
    b = ctypes.create_unicode_buffer(256)
    u.GetClassNameW(h, b, 256)
    return b.value


def child_texts(h):
    """Il testo delle etichette della finestra: è il messaggio mostrato."""
    out = []

    @ctypes.WINFUNCTYPE(wt.BOOL, wt.HWND, wt.LPARAM)
    def cb(c, _l):
        if window_class(c) == "Static":
            t = text_of(c)
            if t:
                out.append(t)
        return True

    u.EnumChildWindows(h, cb, 0)
    return out


def child_buttons(h):
    """Le etichette dei pulsanti: la domanda di chiusura ha «Salva» e
    «Annulla modifiche», non OK/Annulla di sistema."""
    out = []

    @ctypes.WINFUNCTYPE(wt.BOOL, wt.HWND, wt.LPARAM)
    def cb(c, _l):
        if window_class(c) == "Button":
            t = text_of(c)
            if t:
                out.append(t)
        return True

    u.EnumChildWindows(h, cb, 0)
    return out


def grab_dialog(h, name, command=1):
    """Cattura la finestra di messaggio, ne stampa testo e pulsanti, poi
    preme il pulsante indicato (1 = Salva/OK, 2 = Annulla modifiche)."""
    texts = child_texts(h)
    buttons = child_buttons(h)
    capture(h, name)
    print("messaggio", name, texts, "pulsanti", buttons)
    # Un MessageBox non sempre onora WM_COMMAND: il clic va al pulsante.
    if command:
        wanted = {1: "OK", 2: "Annulla modifiche"}.get(command, "Salva")
        if wanted not in buttons and command == 1:
            wanted = "Salva"

        @ctypes.WINFUNCTYPE(wt.BOOL, wt.HWND, wt.LPARAM)
        def press(c, _l):
            if window_class(c) == "Button" and text_of(c) == wanted:
                u.PostMessageW(c, 0x00F5, 0, 0)  # BM_CLICK
                return False
            return True

        u.EnumChildWindows(h, press, 0)
    time.sleep(0.6)


def click(hwnd, x, y, delay=0.9):
    """Clic nel client: il messaggio arriva alla nostra finestra anche se coperta."""
    lp = (y << 16) | (x & 0xFFFF)
    u.PostMessageW(hwnd, 0x0201, 1, lp)
    time.sleep(0.05)
    u.PostMessageW(hwnd, 0x0202, 0, lp)
    time.sleep(delay)


def foreground(h):
    """Tiene la finestra fuori schermo: il nome resta per i punti di chiamata.

    Non porta nulla in primo piano e non ruba il fuoco: i clic sono messaggi
    (`PostMessage`) e le catture usano `PrintWindow`, quindi non serve.
    """
    SWP_NOSIZE = 0x0001
    SWP_NOZORDER = 0x0004
    SWP_NOACTIVATE = 0x0010
    SWP_NOMOVE = 0x0002
    u.SetWindowPos(h, 0, 2000, 0, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE)
    time.sleep(0.6)
    # La finestra nasce massimizzata: una finestra massimizzata ignora qualsiasi
    # misura che non sia quella dell'area di lavoro, e sul runner da 1024 px la
    # cattura uscirebbe larga 1028. Si ripristina prima di imporre la misura.
    SW_RESTORE = 9
    u.ShowWindow(h, SW_RESTORE)
    time.sleep(0.3)
    # Cliente della stessa misura su ogni macchina. Il margine della cornice si
    # ricava dal confronto fra rettangolo esterno e cliente attuali: così vale
    # sia per la finestra MSVC del PC sia per quella del runner.
    win = wt.RECT()
    cli = wt.RECT()
    u.GetWindowRect(h, ctypes.byref(win))
    u.GetClientRect(h, ctypes.byref(cli))
    cornice_w = (win.right - win.left) - cli.right
    cornice_h = (win.bottom - win.top) - cli.bottom
    larghezza, altezza = SIZE
    u.SetWindowPos(
        h,
        0,
        0,
        0,
        larghezza + cornice_w,
        altezza + cornice_h,
        SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
    )
    time.sleep(0.6)


def read_options(argv: list[str]) -> list[str]:
    """Stacca dalle tappe le opzioni `--nome=valore` e prepara il processo."""
    global EXE, OUT, CWD, ARCHIVE, SIZE
    rest = []
    for arg in argv:
        if arg.startswith("--steps-file="):
            path = Path(arg[13:]).resolve()
            rest.extend(line.strip() for line in path.read_text(encoding="utf-8").splitlines() if line.strip())
        elif arg.startswith("--exe="):
            EXE = Path(arg[6:]).resolve()
        elif arg.startswith("--cwd="):
            CWD = Path(arg[6:]).resolve()
        elif arg.startswith("--arg="):
            ARGS.append(arg[6:])
        elif arg.startswith("--archive="):
            ARCHIVE = Path(arg[10:]).resolve()
        elif arg.startswith("--db="):
            ENV["MONEY2000_DB"] = str(Path(arg[5:]).resolve())
        elif arg.startswith("--home="):
            ENV["MONEY2000RUST_HOME"] = str(Path(arg[7:]).resolve())
        elif arg.startswith("--env="):
            key, _, value = arg[6:].partition("=")
            ENV[key] = value
        elif arg.startswith("--size="):
            larghezza, _, altezza = arg[7:].partition("x")
            SIZE = (int(larghezza), int(altezza))
        elif arg.startswith("--out="):
            OUT = Path(arg[6:]).resolve()
        else:
            rest.append(arg)
    return rest


# Etichette accorciate per cui il passaggio di puntatore non ha prodotto il
# tooltip: `hoverall` le accumula e lo script esce con 1.
HOVER_MISSING: list[str] = []


def hit_rect(template: int, control: int):
    """Ultimo rettangolo dipinto per quel controllo (`MONEY_HIT_LOG`)."""
    path = ENV.get("MONEY_HIT_LOG")
    if not path or not os.path.exists(path):
        return None
    found = None
    with open(path, encoding="utf-8", errors="replace") as fh:
        for line in fh:
            parts = line.rstrip("\n").split("\t")
            if len(parts) != 6:
                continue
            try:
                if int(parts[0]) == template and int(parts[1]) == control:
                    found = tuple(int(v) for v in parts[2:6])
            except ValueError:
                continue
    return found


def read_tip_log():
    """Righe `TIP`/`DRAW` annotate dall'app quando MONEY_TIP_LOG è attivo."""
    tips: list[tuple[int, tuple[int, int, int, int], str]] = []
    draws: set[str] = set()
    path = ENV.get("MONEY_TIP_LOG")
    if not path or not os.path.exists(path):
        return tips, draws
    with open(path, encoding="utf-8", errors="replace") as fh:
        for line in fh:
            parts = line.rstrip("\n").split("\t")
            try:
                if parts[0] == "TIP" and len(parts) == 7:
                    tips.append(
                        (
                            int(parts[1]),
                            tuple(int(v) for v in parts[2:6]),
                            parts[6],
                        )
                    )
                elif parts[0] == "DRAW" and len(parts) == 6:
                    draws.add(parts[5])
            except ValueError:
                continue
    return tips, draws


def main():
    steps = read_options(sys.argv[1:]) or ["home"]
    if "MONEY_TIP_LOG" in ENV:
        Path(ENV["MONEY_TIP_LOG"]).write_text("", encoding="utf-8")
    if "MONEY_HIT_LOG" in ENV:
        Path(ENV["MONEY_HIT_LOG"]).write_text("", encoding="utf-8")
    print("eseguibile", EXE)
    if ARGS:
        print("argomenti", ARGS)
    if "MONEY2000RUST_HOME" in ENV:
        print("archivio di prova", ENV["MONEY2000RUST_HOME"])
    if ARCHIVE is not None:
        print("file importato", ARCHIVE)
    if "MONEY2000_DB" in ENV:
        print("database", ENV["MONEY2000_DB"])
    # stdout/stderr su devnull: il figlio non deve tenere aperta la pipe del
    # comando che ha lanciato lo script (altrimenti `| tail` non finisce mai).
    launch = [str(EXE)]
    if ARCHIVE is not None:
        launch.append(str(ARCHIVE))
    launch.extend(ARGS)
    p = subprocess.Popen(
        launch,
        cwd=str(CWD),
        env=ENV,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )
    hwnd = 0
    for _ in range(40):
        time.sleep(0.5)
        hwnd = find_window(p.pid)
        if hwnd:
            break
    if not hwnd:
        print("finestra non trovata")
        return 1
    foreground(hwnd)
    time.sleep(0.8)
    for step in steps:
        if step.startswith("click:"):
            x, y = (int(v) for v in step[6:].split(","))
            click(hwnd, x, y)
        elif step.startswith("tab:"):
            name = step[4:]
            click(hwnd, TABS[name], 8, 1.2)
        elif step.startswith("itab:"):
            name = step[5:]
            click(hwnd, INVEST_TABS[name], 76, 1.2)
        elif step.startswith("cap:"):
            time.sleep(0.4)
            capture(hwnd, step[4:])
        elif step.startswith("cropcap:"):
            # cropcap:x,y,w,h,nome — il ritaglio è nel client della finestra.
            parts = step[8:].split(",")
            if len(parts) != 5:
                print("tappa cropcap non valida", step)
                continue
            box = tuple(int(v) for v in parts[:4])
            time.sleep(0.4)
            capture(hwnd, parts[4], box=box)
        elif step.startswith("cropcapq:"):
            # Variante rapida per la galleria del catalogo: il comando
            # precedente è sincrono e il dialogo è già dipinto.
            parts = step[9:].split(",")
            if len(parts) != 5:
                print("tappa cropcapq non valida", step)
                continue
            box = tuple(int(v) for v in parts[:4])
            time.sleep(0.03)
            capture(hwnd, parts[4], box=box)
        elif step.startswith("move:"):
            # Passa il puntatore su un punto senza premere: serve a mostrare
            # i tooltip delle etichette accorciate nelle catture.
            x, y = (int(v) for v in step[5:].split(","))
            u.PostMessageW(hwnd, 0x0200, 0, (y << 16) | (x & 0xFFFF))
            time.sleep(0.4)
        elif step.startswith("hoverall:"):
            # hoverall:<id finestra>:<nome cattura> — banco di prova del
            # puntatore: per ogni etichetta che l'app ha accorciato in questa
            # finestra manda due WM_MOUSEMOVE veri al centro del controllo
            # (il primo arma il tip dopo la pittura, il secondo lo conferma) e
            # verifica che il tooltip con il testo intero sia stato disegnato.
            spec = step[9:].split(":", 1)
            wanted = int(spec[0])
            name = spec[1] if len(spec) > 1 else "tooltip"
            time.sleep(0.35)
            tips, _ = read_tip_log()
            labels = {(rect, text) for template, rect, text in tips if template == wanted}
            if not labels:
                print(f"hoverall {wanted}: nessuna etichetta accorciata")
            for rect, _ in sorted(labels):
                cx = (rect[0] + rect[2] - 1) // 2
                cy = (rect[1] + rect[3] - 1) // 2
                for _ in range(2):
                    u.PostMessageW(hwnd, 0x0200, 0, (cy << 16) | (cx & 0xFFFF))
                    time.sleep(0.16)
            time.sleep(0.25)
            tips, draws = read_tip_log()
            labels = {(rect, text) for template, rect, text in tips if template == wanted}
            missing = sorted(text for _, text in labels if text not in draws)
            print(
                f"hoverall {wanted}: etichette {len(labels)}, "
                f"tooltip {len(labels) - len(missing)}, mancanti {len(missing)}"
            )
            for text in missing[:10]:
                print("  manca:", text)
                HOVER_MISSING.append(f"{wanted}: {text}")
            capture(hwnd, name)
        elif step.startswith("key:"):
            u.PostMessageW(hwnd, 0x0100, int(step[4:], 0), 0)
            time.sleep(0.6)
        elif step.startswith("char:"):
            # `_` al posto dello spazio: la shell divide gli argomenti.
            for ch in step[5:].replace("_", " "):
                u.PostMessageW(hwnd, 0x0102, ord(ch), 0)
            time.sleep(0.8)
        elif step.startswith("clickid:"):
            # clickid:<template>:<controllo> — clicca al centro del rettangolo
            # che l'app ha davvero dipinto (MONEY_HIT_LOG). Le coordinate
            # vengono dal rendering, non da una tabella a mano: la finestra
            # originale cambia scala con il client.
            spec = step[8:].split(":")
            if len(spec) != 2:
                print("tappa clickid non valida", step)
                continue
            template, control = (int(v) for v in spec)
            rect = hit_rect(template, control)
            if rect is None:
                print(f"clickid {template}:{control}: controllo non dipinto")
                HOVER_MISSING.append(f"clickid {template}:{control}")
                continue
            cx = (rect[0] + rect[2] - 1) // 2
            cy = (rect[1] + rect[3] - 1) // 2
            click(hwnd, cx, cy)
        elif step.startswith("cmd:"):
            # WM_COMMAND come se arrivasse dal menu della finestra.
            u.PostMessageW(hwnd, 0x0111, int(step[4:], 0), 0)
            time.sleep(0.8)
        elif step.startswith("cmdq:"):
            # Variante rapida per il catalogo: il comando è sincrono nella
            # finestra, quindi non serve attendere quasi un secondo per voce.
            u.PostMessageW(hwnd, 0x0111, int(step[5:], 0), 0)
            time.sleep(0.12)
        elif step.startswith("eachq:"):
            # eachq:primo:ultimo — apre in fila le finestre del catalogo, una per
            # comando. Serve al giro di controllo del rapporto etichette
            # (MONEY_LABEL_LOG): la finestra si dipinge appena aperta, quindi
            # non c'è da fotografare nulla.
            primo, ultimo = (int(v) for v in step[6:].split(":"))
            for comando in range(primo, ultimo + 1):
                u.PostMessageW(hwnd, 0x0111, comando, 0)
                time.sleep(0.12)
        elif step.startswith("wheel:"):
            # Uno scatto di rotella: positivo scorre avanti (righe successive),
            # negativo torna indietro. Il guscio legge solo il delta, la
            # posizione del puntatore non conta.
            delta = int(step[6:]) * 120
            u.PostMessageW(hwnd, 0x020A, (delta & 0xFFFF) << 16, 0)
            time.sleep(0.5)
        elif step.startswith("msg:"):
            # Cattura la finestra di messaggio aperta dal comando precedente e
            # la chiude, come farebbe l'utente che preme OK.
            name = step[4:]
            for _ in range(20):
                ds = dialogs(p.pid)
                if ds:
                    grab_dialog(ds[0], name)
                    break
                time.sleep(0.25)
            else:
                print("nessun messaggio per", name)
        elif step.startswith("msgok:") or step.startswith("msgdiscard:") or step.startswith("msgstay:"):
            # Risposte alla domanda di chiusura: Salva, Annulla modifiche, o
            # la X (che lascia il programma aperto).
            kind, name = step.split(":", 1)
            command = {"msgok": 1, "msgdiscard": 2, "msgstay": None}[kind]
            for _ in range(20):
                ds = dialogs(p.pid)
                if ds:
                    if command is None:
                        grab_dialog(ds[0], name, command=0)
                        u.PostMessageW(ds[0], 0x0010, 0, 0)  # X: non chiudere
                        time.sleep(0.6)
                    else:
                        grab_dialog(ds[0], name, command=command)
                    break
                time.sleep(0.25)
            else:
                print("nessuna domanda per", name)
        elif step == "close:":
            # La X (o File > Esci): fa comparire la domanda di chiusura.
            u.PostMessageW(hwnd, 0x0010, 0, 0)
            time.sleep(0.8)
        elif step.startswith("wait:"):
            time.sleep(float(step[5:]))
        elif step == "home":
            capture(hwnd, "home")
    print("pid", p.pid)
    # Il processo va chiuso: se resta vivo tiene bloccato l'eseguibile e la
    # build successiva non riesce a sostituirlo (era già successo). Da quando
    # la chiusura chiede come l'originale, la domanda va risposta: «Salva» è
    # l'uscita che non butta niente.
    u.PostMessageW(hwnd, 0x0010, 0, 0)  # WM_CLOSE
    for _ in range(24):
        if p.poll() is not None:
            break
        ds = dialogs(p.pid)
        if ds:
            grab_dialog(ds[0], "close_save", command=1)
            break
        time.sleep(0.25)
    time.sleep(1.5)
    if p.poll() is None:
        p.kill()
        p.wait(timeout=10)
    if HOVER_MISSING:
        print(f"hover mancanti: {len(HOVER_MISSING)}")
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
