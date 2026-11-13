#!/usr/bin/env python3
"""record_signatures.py — registrazioni P0.3 delle 527 firme.

Per ogni riga di `PIANO_1_1.md` crea una cartella sotto `screenshots/ref/`:

    <modulo>__<id>/
        state.json     metadati, stato matrice, motivo, prova
        steps.json     passi riproducibili (o motivo di non raggiungibilità)
        tree.json      albero UIA/Win32 della finestra, oppure motivo
        shot.png       solo se la finestra originale è stata catturata

Le firme `non disponibile` non vengono inventate: il record contiene il motivo
del fuori scope già presente nella matrice. Per le firme attive si tenta prima
il comando di menu originale verificato; quelle che non hanno un percorso
originale automatizzabile restano `blocked` con il motivo esplicito.

Uso:
    python tools/record_signatures.py              # catalogo + catture
    python tools/record_signatures.py --no-capture # solo catalogo, nessun avvio
"""
from __future__ import annotations

import argparse
import ctypes
import hashlib
import json
import re
import shutil
import subprocess
import sys
import time
from collections import Counter
from ctypes import wintypes
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PIANO = ROOT / "PIANO_1_1.md"
REF = ROOT / "screenshots" / "ref"
FIXTURE = ROOT / "assets" / "sample.mny"
INDEX = REF / "recordings_index.json"
SCHEMA = "money-p0.3/v1"

# Comandi di menu dell'originale verificati con golden.py. Gli id delle risorse
# (es. 130) non sono id di comando: il probe sul binario ha mostrato che
# WM_COMMAND 130 non apre nulla, mentre WM_COMMAND 30 apre «Nuovo conto».
MENU_COMMANDS = {
    "mnyob99:130": (30, "Nuovo conto"),
    "mnyob99:12042": (36, "Nuova password"),
    "mnyob99:12072": (33, "Importa"),
    "mnyob99:12454": (89, "Opzioni Consigli di Money"),
    "mnyob99:12000": (127, "Informazioni su Microsoft Money"),
    "mnyob99:12233": (40074, "Imposta grafici e rendiconti"),
}


def now() -> str:
    return datetime.now(timezone.utc).isoformat(timespec="seconds")


def sha256(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as handle:
        for block in iter(lambda: handle.read(1 << 20), b""):
            h.update(block)
    return h.hexdigest()


def safe_key(key: str) -> str:
    return key.replace(":", "__")


def write_json(path: Path, data: dict) -> None:
    path.write_text(
        json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
    )


def parse_matrix() -> list[dict]:
    rows: list[dict] = []
    in_matrix = False
    for line in PIANO.read_text(encoding="utf-8").splitlines():
        if line.startswith("## Matrice delle firme"):
            in_matrix = True
            continue
        if in_matrix and line.startswith("## "):
            break
        if not in_matrix or not line.startswith("| "):
            continue
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if len(cells) < 11 or not cells[0].isdigit():
            continue
        keys = [
            key.strip().strip("`")
            for key in cells[3].strip("`").split(",")
            if key.strip().strip("`")
        ]
        if not keys:
            continue
        key = keys[0]
        try:
            index = int(cells[0])
            control_count = int(cells[6])
        except ValueError:
            continue
        rows.append(
            {
                "index": index,
                "area": cells[1],
                "module": cells[2].strip("`"),
                "keys": keys,
                "key": key,
                "title": cells[4].replace("\\|", "|"),
                "dlu": cells[5],
                "controls": control_count,
                "command": cells[7],
                "status": cells[8],
                "test": cells[9].strip("`"),
                "matrix_capture": cells[10],
            }
        )
    return rows


def parse_unreachable_reasons() -> dict[str, dict]:
    """Legge il blocco «Firme non cablate» di PIANO_1_1.md."""
    reasons: dict[str, dict] = {}
    in_block = False
    for line in PIANO.read_text(encoding="utf-8").splitlines():
        if line.startswith("### Firme non cablate"):
            in_block = True
            continue
        if in_block and line.startswith("## "):
            break
        if not in_block or not line.startswith("| "):
            continue
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if len(cells) < 6 or not cells[0].isdigit():
            continue
        keys = [
            key.strip().strip("`")
            for key in cells[1].strip("`").split(",")
            if key.strip().strip("`")
        ]
        for key in keys:
            reasons[key] = {"motivo": cells[4], "prova": cells[5]}
    return reasons


def win32_tree(hwnd: int) -> dict:
    user32 = ctypes.windll.user32
    user32.SetProcessDPIAware()

    def class_of(h: int) -> str:
        buf = ctypes.create_unicode_buffer(256)
        user32.GetClassNameW(h, buf, 256)
        return buf.value

    def text_of(h: int) -> str:
        n = user32.GetWindowTextLengthW(h) + 1
        buf = ctypes.create_unicode_buffer(n)
        user32.GetWindowTextW(h, buf, n)
        return buf.value

    elements: list[dict] = []

    @ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
    def callback(child, _lparam):
        if not user32.IsWindowVisible(child):
            return True
        rect = wintypes.RECT()
        if not user32.GetWindowRect(child, ctypes.byref(rect)):
            raise ctypes.WinError()
        top_left = wintypes.POINT(rect.left, rect.top)
        bottom_right = wintypes.POINT(rect.right, rect.bottom)
        if not user32.ScreenToClient(hwnd, ctypes.byref(top_left)):
            raise ctypes.WinError()
        if not user32.ScreenToClient(hwnd, ctypes.byref(bottom_right)):
            raise ctypes.WinError()
        elements.append(
            {
                "class": class_of(child),
                "id": user32.GetDlgCtrlID(child),
                "text": text_of(child),
                "rect": [top_left.x, top_left.y, bottom_right.x, bottom_right.y],
                "enabled": bool(user32.IsWindowEnabled(child)),
            }
        )
        return True

    user32.EnumChildWindows(hwnd, callback, 0)
    return {
        "source": "win32",
        "window": text_of(hwnd),
        "class": class_of(hwnd),
        "elements": elements,
    }


def uia_tree(hwnd: int) -> dict:
    script = ROOT / "tools" / "uia_dump_hwnd.ps1"
    try:
        result = subprocess.run(
            [
                "powershell",
                "-NoProfile",
                "-ExecutionPolicy",
                "Bypass",
                "-File",
                str(script),
                "-Hwnd",
                str(hwnd),
            ],
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
            timeout=15,
        )
    except (OSError, subprocess.TimeoutExpired) as exc:
        return {"source": "uia", "error": str(exc), "elements": []}
    lines = result.stdout.splitlines()
    window = next((line[8:] for line in lines if line.startswith("WINDOW: ")), "")
    # Il dump PowerShell allinea i valori con uno spazio dopo «=»:
    # `x= 475`, non `x=475`. Il primo parser rifiutava tutte le righe e
    # lasciava solo il fallback Win32.
    pattern = re.compile(
        r"^\s*(\d+)\s+(\S+)\s+x=\s*(-?\d+)\s+y=\s*(-?\d+)\s+"
        r"w=\s*(\d+)\s+h=\s*(\d+)\s*(.*)$"
    )
    elements = []
    for line in lines:
        match = pattern.match(line)
        if not match:
            continue
        elements.append(
            {
                "index": int(match.group(1)),
                "type": match.group(2),
                "rect": [int(match.group(3)), int(match.group(4)),
                         int(match.group(5)), int(match.group(6))],
                "name": match.group(7).strip(),
            }
        )
    if not elements:
        return {
            "source": "uia",
            "error": (result.stderr or result.stdout or "nessun elemento UIA").strip(),
            "window": window,
            "elements": elements,
        }
    tree = {"source": "uia", "window": window, "elements": elements}
    if result.returncode != 0:
        tree["warning"] = (result.stderr or "PowerShell ha restituito un codice non zero").strip()
    return tree


def find_dialog(proc, frame: int) -> int:
    import golden

    for _ in range(12):
        for hwnd in golden.windows_of(proc.pid):
            if hwnd == frame:
                continue
            if golden.class_of(hwnd) == "#32770" and golden.title_of(hwnd):
                return hwnd
        time.sleep(0.25)
    return 0


def close_dialog(hwnd: int) -> None:
    user32 = ctypes.windll.user32
    user32.PostMessageW(hwnd, 0x0010, 0, 0)  # WM_CLOSE
    time.sleep(0.8)
    if user32.IsWindow(hwnd):
        user32.PostMessageW(hwnd, 0x0111, 2, 0)  # IDCANCEL
        time.sleep(0.6)
    if user32.IsWindow(hwnd):
        user32.PostMessageW(hwnd, 0x0100, 0x1B, 0)  # WM_KEYDOWN Esc
        user32.PostMessageW(hwnd, 0x0101, 0x1B, 0)
        time.sleep(0.5)


def capture_active(rows: list[dict]) -> tuple[dict[str, dict], dict[str, str]]:
    """Cattura le firme attive che hanno un comando di menu originale."""
    captures: dict[str, dict] = {}
    errors: dict[str, str] = {}
    if not FIXTURE.is_file():
        return {}, {row["key"]: "fixture assets/sample.mny assente" for row in rows}

    try:
        import golden
    except Exception as exc:  # pragma: no cover - dipende da PIL/Windows
        return {}, {row["key"]: f"golden.py non importabile: {exc}" for row in rows}

    temp_dir = ROOT / ".parity" / "money_p03"
    temp_dir.mkdir(parents=True, exist_ok=True)
    archive = temp_dir / "sample.mny"
    shutil.copy2(FIXTURE, archive)
    original = golden.EXE_DIR / "msmoney.exe"
    dll = golden.EXE_DIR / "mnyob99.dll"
    original_meta = {
        "path": str(original),
        "sha256": sha256(original),
        "mnyob99_sha256": sha256(dll),
    }
    fixture_meta = {"path": "assets/sample.mny", "sha256": sha256(FIXTURE)}

    try:
        proc, frame = golden.open_money(archive, wait=6)
    except Exception as exc:
        return {}, {row["key"]: f"originale non avviato: {exc}" for row in rows}

    try:
        for row in rows:
            key = row["key"]
            if key not in MENU_COMMANDS:
                continue
            command_id, expected_title = MENU_COMMANDS[key]
            try:
                golden.command(frame, command_id, delay=2.0)
                dialog = find_dialog(proc, frame)
                if not dialog:
                    errors[key] = (
                        f"comando di menu {command_id} eseguito ma nessun dialogo "
                        f"#32770 visibile"
                    )
                    continue
                title = golden.title_of(dialog)
                cls = golden.class_of(dialog)
                shot = REF / safe_key(key) / "shot.png"
                shot.parent.mkdir(parents=True, exist_ok=True)
                golden.capture_stable(dialog, shot, tries=4, gap=0.35)
                tree = uia_tree(dialog)
                tree["fallback"] = win32_tree(dialog)
                rect = wintypes.RECT()
                ctypes.windll.user32.GetClientRect(dialog, ctypes.byref(rect))
                steps = [
                    {
                        "action": "open",
                        "archive": "assets/sample.mny",
                        "sha256": fixture_meta["sha256"],
                    },
                    {
                        "action": "command",
                        "id": command_id,
                        "expected_title": expected_title,
                    },
                    {"action": "capture", "target": "dialog"},
                    {"action": "close", "target": "dialog"},
                ]
                captures[key] = {
                    "shot": str(shot.relative_to(ROOT)),
                    "tree": tree,
                    "steps": steps,
                    "original": original_meta,
                    "fixture": fixture_meta,
                    "window": {
                        "title": title,
                        "class": cls,
                        "client": [rect.right - rect.left, rect.bottom - rect.top],
                        "expected_title": expected_title,
                        "title_match": title.lower() == expected_title.lower(),
                    },
                }
                close_dialog(dialog)
            except Exception as exc:  # la sessione continua sulle altre firme
                errors[key] = f"cattura fallita: {exc}"
                try:
                    for hwnd in golden.windows_of(proc.pid):
                        if hwnd != frame and golden.class_of(hwnd) == "#32770":
                            close_dialog(hwnd)
                except Exception:
                    pass
    finally:
        golden.cleanup(proc, frame)
    return captures, errors


def active_block_reason(row: dict, error: str | None = None) -> str:
    if error:
        return error
    command = row["command"]
    if "modulo nativo" in command.lower():
        return (
            "Percorso originale non automatizzato: il comando della matrice è "
            "un modulo nativo della replica, non un dialogo originale."
        )
    if "Finestre originali" in command:
        return (
            "Solo catalogo replica: il percorso «Strumenti > Finestre originali» "
            "non esiste nell'originale; la firma resta da provare dagli handler."
        )
    return (
        "Percorso originale non automatizzato in questa passata: dialogo "
        "contestuale da pagina/menu con sequenza di clic non ancora documentata."
    )


def write_record(
    row: dict,
    outcome: str,
    reason: str,
    capture: dict | None,
    unreachable_reason: dict | None,
) -> dict:
    folder = REF / safe_key(row["key"])
    folder.mkdir(parents=True, exist_ok=True)
    state = {
        "schema": SCHEMA,
        "key": row["key"],
        "keys": row["keys"],
        "index": row["index"],
        "area": row["area"],
        "module": row["module"],
        "title": row["title"],
        "dlu": row["dlu"],
        "controls": row["controls"],
        "matrix_status": row["status"],
        "command": row["command"],
        "test": row["test"],
        "matrix_capture": row["matrix_capture"],
        "recorded_at": now(),
        "source": "matrix",
        "reachable": False,
        "capture_status": outcome,
        "reason": reason,
        "fixture": {"path": "assets/sample.mny", "sha256": sha256(FIXTURE)}
        if FIXTURE.is_file()
        else None,
        "evidence": {"steps": "steps.json", "tree": "tree.json"},
    }
    if unreachable_reason:
        state["matrix_reason"] = unreachable_reason
    if capture:
        state.update(
            {
                "source": "original",
                "reachable": True,
                "capture_status": "captured",
                "reason": "",
                "original": capture["original"],
                "fixture": capture["fixture"],
                "window": capture["window"],
                "evidence": {
                    "steps": "steps.json",
                    "tree": "tree.json",
                    "shot": "shot.png",
                },
            }
        )
    write_json(folder / "state.json", state)

    steps = {
        "schema": SCHEMA,
        "key": row["key"],
        "outcome": outcome,
        "source": "original" if capture else "matrix",
        "command": row["command"],
        "steps": capture["steps"] if capture else [],
        "reason": reason,
    }
    write_json(folder / "steps.json", steps)

    tree = (
        capture["tree"]
        if capture
        else {
            "schema": SCHEMA,
            "key": row["key"],
            "reachable": False,
            "source": "none",
            "reason": reason,
        }
    )
    write_json(folder / "tree.json", tree)
    return {
        "key": row["key"],
        "safe_key": safe_key(row["key"]),
        "index": row["index"],
        "matrix_status": row["status"],
        "outcome": outcome,
        "captured": bool(capture),
        "shot": capture["shot"] if capture else None,
    }


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--no-capture", action="store_true", help="non avvia l'originale")
    args = parser.parse_args()

    if not PIANO.is_file():
        raise SystemExit("PIANO_1_1.md assente")
    REF.mkdir(parents=True, exist_ok=True)
    rows = parse_matrix()
    reasons = parse_unreachable_reasons()
    if len(rows) != 527:
        raise SystemExit(f"attese 527 firme, trovate {len(rows)}")

    active = [row for row in rows if row["status"] in ("cablate", "verificato")]
    captures: dict[str, dict] = {}
    errors: dict[str, str] = {}
    if not args.no_capture:
        captures, errors = capture_active(active)

    entries = []
    for row in rows:
        key = row["key"]
        if key in captures:
            entries.append(write_record(row, "recorded", "", captures[key], None))
            continue
        if row["status"] in ("cablate", "verificato"):
            reason = active_block_reason(row, errors.get(key))
            entries.append(write_record(row, "blocked", reason, None, None))
            continue
        reason_data = reasons.get(
            key,
            {
                "motivo": "Firma non disponibile",
                "prova": "Stato non disponibile nella matrice, senza dettaglio.",
            },
        )
        reason = f"{reason_data['motivo']}. Prova mancante: {reason_data['prova']}"
        entries.append(write_record(row, "unreachable", reason, None, reason_data))

    summary = {
        "schema": SCHEMA,
        "generated": now(),
        "total": len(entries),
        "captured": sum(1 for entry in entries if entry["outcome"] == "recorded"),
        "blocked": sum(1 for entry in entries if entry["outcome"] == "blocked"),
        "unreachable": sum(1 for entry in entries if entry["outcome"] == "unreachable"),
        "by_matrix_status": dict(Counter(entry["matrix_status"] for entry in entries)),
        "entries": entries,
    }
    write_json(INDEX, summary)
    print(
        f"registrazioni: {summary['total']} | catturate: {summary['captured']} | "
        f"bloccate: {summary['blocked']} | irraggiungibili: {summary['unreachable']}"
    )
    print(f"indice: {INDEX.relative_to(ROOT)}")
    if errors:
        print("errori di cattura:")
        for key, reason in sorted(errors.items()):
            print(f"  {key}: {reason}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
