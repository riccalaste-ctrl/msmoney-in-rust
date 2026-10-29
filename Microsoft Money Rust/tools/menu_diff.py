# -*- coding: utf-8 -*-
"""menu_diff.py — confronta i menu del nostro guscio con quelli dell'originale.

`tools/orig_menus.py` legge con `GetMenuStringW` la barra dei menu
dell'originale e scrive `tools/orig_menus.txt`; questo strumento fa lo stesso
sul guscio nativo (scrivendo `tools/our_menus.txt`) e confronta i due elenchi
riga per riga: testi, acceleratori, separatori e sottomenu.

La barra dei menu non contiene le voci del menu a discesa «Altro»: quelle
stanno in `screenshots/orig/_menu_altro.json` (id 40005 «MoneyZone», 40001
«Categorie e beneficiari») e si provano cliccandole, perché il guscio le
disegna come nella cattura invece di usarle come HMENU.

Uso:
    python tools/menu_diff.py            # scarica i nostri menu e confronta
    python tools/menu_diff.py --no-dump  # confronta i file già presenti
"""
from __future__ import annotations

import ctypes
import ctypes.wintypes as wt
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
ORIG = ROOT / "tools" / "orig_menus.txt"
OURS = ROOT / "tools" / "our_menus.txt"

u = ctypes.windll.user32
u.GetMenuStringW.argtypes = [wt.HMENU, wt.UINT, ctypes.c_wchar_p, ctypes.c_int, wt.UINT]
u.GetMenuStringW.restype = ctypes.c_int


def _exe() -> Path:
    # Il linker MSVC non c'è su questa macchina: si prende il binario più
    # recente fra le cartelle che gli strumenti usano.
    candidati = [
        ROOT / cartella / "shell_native.exe"
        for cartella in ("target-gnu/debug", "target/debug", "target/x86_64-pc-windows-gnu/debug")
    ]
    return max((p for p in candidati if p.is_file()), key=lambda p: p.stat().st_mtime)


def text_of(hmenu, index):
    buf = ctypes.create_unicode_buffer(512)
    u.GetMenuStringW(hmenu, index, buf, 512, 0x0000_0400)
    return buf.value


def dump(hmenu, depth, out):
    for i in range(u.GetMenuItemCount(hmenu)):
        label = text_of(hmenu, i)
        sub = u.GetSubMenu(hmenu, i)
        if sub:
            out.append("  " * depth + label)
            dump(sub, depth + 1, out)
        elif not label:
            out.append("  " * depth + "---")
        else:
            out.append("  " * depth + label)


def find_window(pid):
    found = []

    @ctypes.WINFUNCTYPE(wt.BOOL, wt.HWND, wt.LPARAM)
    def cb(h, _):
        p = wt.DWORD()
        u.GetWindowThreadProcessId(h, ctypes.byref(p))
        if p.value == pid and u.IsWindowVisible(h):
            b = ctypes.create_unicode_buffer(64)
            u.GetClassNameW(h, b, 64)
            if b.value == "MoneyShellNative":
                found.append(h)
        return True

    u.EnumWindows(cb, 0)
    return found[0] if found else 0


def dump_ours() -> int:
    subprocess.run(["taskkill", "/F", "/IM", "shell_native.exe"], capture_output=True)
    time.sleep(1)
    p = subprocess.Popen(
        [str(_exe())], cwd=str(ROOT), stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL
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
    out: list[str] = []
    dump(u.GetMenu(hwnd), 0, out)
    OURS.write_text("\r\n".join(out) + "\r\n", encoding="utf-8")
    u.PostMessageW(hwnd, 0x0010, 0, 0)
    time.sleep(1.5)
    if p.poll() is None:
        p.kill()
        p.wait(timeout=10)
    print(f"scritto {OURS.name}: {len(out)} voci")
    return 0


def entries(lines: list[str], with_id: bool) -> list[tuple[int, str]]:
    """Riduce ogni riga a (livello, testo).

    `orig_menus.txt` porta l'id davanti all'etichetta (`30\t&Nuovo conto...`);
    il nostro dump no. L'acceleratore è anch'esso dopo una tabulazione
    (`&Apri...\tCtrl+F12`): si toglie solo il primo campo, e solo quando è un
    numero o -1.
    """
    out = []
    for line in lines:
        line = line.rstrip("\r\n")
        if not line.strip():
            continue
        depth = (len(line) - len(line.lstrip())) // 2
        # Solo l'indentazione va tolta prima di dividere: il separatore è
        # `0\t` e con uno strip morirebbe la tabulazione che lo distingue.
        text = line.lstrip()
        if with_id and "\t" in text:
            ident, rest = text.split("\t", 1)
            text = (rest if ident.lstrip("-").isdigit() else text).rstrip()
        out.append((depth, text.strip() or "---"))
    return out


def main() -> int:
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    if "--no-dump" not in sys.argv:
        if dump_ours():
            return 1
    orig = entries(ORIG.read_text(encoding="utf-8").splitlines(), with_id=True)
    ours = entries(OURS.read_text(encoding="utf-8").splitlines(), with_id=False)
    differ = [(i, a, b) for i, (a, b) in enumerate(zip(orig, ours)) if a != b]
    print(f"originale {len(orig)} voci · guscio {len(ours)} voci · {len(differ)} differenze")
    if len(orig) != len(ours):
        print("Il numero di voci non coincide: si confrontano le prime", min(len(orig), len(ours)))
    for index, a, b in differ[:40]:
        print(f"  riga {index + 1}: originale {a!r} ≠ guscio {b!r}")
    if differ or len(orig) != len(ours):
        print("I menu non coincidono: si allinea la voce, non il confronto.")
        return 1
    print("Menu identici per testi, acceleratori, separatori e sottomenu.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
