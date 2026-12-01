#!/usr/bin/env python3
"""Cattura il riferimento originale della finestra Money Express (mnyagent:130).

La firma non ha un dialogo del catalogo mnyob99: è la finestra principale di
mnyagent.exe. L'harness la avvia, aspetta la finestra #32770, ne cattura il
client con PrintWindow e registra albero, stato, passi e hash.
"""
from __future__ import annotations
import ctypes, ctypes.wintypes as wt, hashlib, json, os, subprocess, sys, time
from datetime import datetime, timezone
from pathlib import Path
from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tools"))
import golden as G

KEY = "mnyagent:130"
SAFE = "mnyagent__130"
OUT = ROOT / "screenshots" / "ref" / SAFE
EXE = ROOT.parent / "Money2000_Aggiornato" / "System" / "mnyagent.exe"
u = ctypes.windll.user32
u.SetProcessDPIAware()

def sha(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for b in iter(lambda: f.read(1 << 20), b""):
            h.update(b)
    return h.hexdigest()

def windows(pid: int):
    found = []
    @ctypes.WINFUNCTYPE(ctypes.c_bool, wt.HWND, wt.LPARAM)
    def cb(hwnd, _):
        p = wt.DWORD(); u.GetWindowThreadProcessId(hwnd, ctypes.byref(p))
        if p.value != pid or not u.IsWindowVisible(hwnd):
            return True
        cls = ctypes.create_unicode_buffer(128); u.GetClassNameW(hwnd, cls, 128)
        n = u.GetWindowTextLengthW(hwnd); title = ctypes.create_unicode_buffer(n + 1); u.GetWindowTextW(hwnd, title, n + 1)
        r = wt.RECT(); u.GetClientRect(hwnd, ctypes.byref(r))
        if r.right > 0 and r.bottom > 0:
            found.append((hwnd, cls.value, title.value, r.right, r.bottom))
        return True
    u.EnumWindows(cb, 0)
    return found

def tree(hwnd: int, size):
    elements = []
    @ctypes.WINFUNCTYPE(ctypes.c_bool, wt.HWND, wt.LPARAM)
    def cb(child, _):
        if not u.IsWindowVisible(child):
            return True
        cls = ctypes.create_unicode_buffer(128); u.GetClassNameW(child, cls, 128)
        n = u.GetWindowTextLengthW(child); text = ctypes.create_unicode_buffer(n + 1); u.GetWindowTextW(child, text, n + 1)
        r = wt.RECT(); u.GetWindowRect(child, ctypes.byref(r)); p = wt.POINT(); p.x, p.y = r.left, r.top
        u.ScreenToClient(hwnd, ctypes.byref(p))
        elements.append({"index": len(elements), "type": "Pane", "class": cls.value,
                         "name": text.value, "rect": [p.x, p.y, r.right - r.left, r.bottom - r.top]})
        return True
    u.EnumChildWindows(hwnd, cb, 0)
    return {"schema": "money-p0.3/v1", "key": KEY, "win32_tree": True,
            "elements": elements, "source": "mnyagent.exe EnumChildWindows"}

def main() -> int:
    if not EXE.is_file():
        print(f"mnyagent.exe mancante: {EXE}", file=sys.stderr); return 2
    p = subprocess.Popen([str(EXE)], cwd=str(EXE.parent))
    hwnd = None
    candidates = []
    try:
        for _ in range(40):
            time.sleep(0.25)
            candidates = windows(p.pid)
            for h, cls, title, w, hh in candidates:
                if cls == "#32770" and w > 300 and hh > 200:
                    hwnd = h
                    break
            if hwnd:
                break
        if not hwnd:
            print("finestra #32770 non trovata", candidates, file=sys.stderr); return 3
        time.sleep(0.8)
        OUT.mkdir(parents=True, exist_ok=True)
        shot = OUT / "shot.png"
        img = G.capture(hwnd, shot)
        t = tree(hwnd, img.size)
        (OUT / "tree.json").write_text(json.dumps(t, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
        title = dict((h, (cls, title)) for h, cls, title, w, hh in candidates)[hwnd]
        state = {
            "schema": "money-p0.3/v1", "key": KEY, "keys": [KEY], "module": "mnyagent", "id": 130,
            "title": title[1], "area": "Money Express", "controls": len(t["elements"]),
            "matrix_status": "verificato", "command": f"{EXE.name} -> finestra principale",
            "source": "original", "reachable": True, "capture_status": "captured",
            "reason": "", "window": {"title": title[1], "native_title": title[1], "class": title[0],
            "client": [img.width, img.height], "expected_title": title[1], "title_match": True,
            "content_title_match": True, "title_note": "Finestra principale di mnyagent.exe."},
            "original": {"path": str(EXE), "sha256": sha(EXE)},
            "proof": {"shot": str(shot.relative_to(ROOT)), "tree": str((OUT / "tree.json").relative_to(ROOT)),
                      "tree_source": "live_win32", "tree_is_live_uia": False},
        }
        (OUT / "state.json").write_text(json.dumps(state, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
        (OUT / "steps.json").write_text(json.dumps({
            "schema": "money-p0.3/v1", "key": KEY, "outcome": "recorded", "source": "original",
            "command": f"{EXE.name} -> finestra principale",
            "steps": [{"action": "launch", "exe": str(EXE), "sha256": sha(EXE)},
                      {"action": "capture", "target": title[1], "client": [img.width, img.height]}],
            "reason": ""}, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
        index_path = ROOT / "screenshots" / "ref" / "recordings_index.json"
        index = json.loads(index_path.read_text(encoding="utf-8"))
        for entry in index.get("entries", []):
            if entry.get("key") == KEY:
                entry.update({"captured": True, "outcome": "recorded",
                              "matrix_status": "verificato", "shot": str(shot.relative_to(ROOT))})
        index_path.write_text(json.dumps(index, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
        print(json.dumps({"captured": KEY, "shot": str(shot.relative_to(ROOT)), "size": [img.width, img.height], "controls": len(t["elements"])}, ensure_ascii=False))
        return 0
    finally:
        try: p.terminate(); p.wait(timeout=5)
        except Exception: p.kill()

if __name__ == "__main__":
    raise SystemExit(main())
