#!/usr/bin/env python3
"""WP4 — tracing reale dell'eseguibile Money 2000.

Il processo originale e' un launcher 32-bit: `msmoney.exe` carica
`mnyob99.dll` e resta vivo. Frida server x86 e' usato via porta locale
perche' l'helper locale x64 non riesce ad iniettare nel target x86.

L'harness non inventa nulla: se il processo, l'attach, Stalker o la
raccolta falliscono, il risultato resta FAILED/NOT_EXECUTED e non
contiene target. I target osservati sono summary reali di Stalker,
mappati sugli indirizzi preferiti dei PE e quindi sugli ID canonici.
"""

from __future__ import annotations

import argparse
import ctypes
import hashlib
import json
import os
import subprocess
import sys
import time
from collections import Counter
from ctypes import wintypes
from datetime import datetime, timezone
from pathlib import Path

import frida
import pefile

ROOT = Path(__file__).resolve().parents[1]
DEFAULT_BINARY = ROOT.parent / "Money2000_Aggiornato" / "System" / "msmoney.exe"
DEFAULT_FIXTURE = ROOT / "audit" / "phase0" / "work" / "wp4" / "fixture" / "trace_fixture.mny"
DEFAULT_OUT = ROOT / "audit" / "phase0" / "work" / "wp4" / "trace_result.json"
MATRIX = ROOT / "audit" / "phase0" / "v1" / "MATRICE_INTEGRAZIONE.csv"
DEFAULT_SERVER = "127.0.0.1:27042"


def now() -> str:
    return datetime.now(timezone.utc).isoformat(timespec="seconds")


def sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1024 * 1024), b""):
            h.update(chunk)
    return h.hexdigest()


def rel(path: Path) -> str:
    try:
        return path.resolve().relative_to(ROOT.resolve()).as_posix()
    except ValueError:
        return os.path.relpath(path, ROOT).replace("\\", "/")


def find_window(pid: int, title_part: str) -> tuple[int | None, int | None, str]:
    user32 = ctypes.windll.user32
    enum_proc = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
    found: list[tuple[int, str]] = []

    def callback(hwnd, _):
        owner = wintypes.DWORD()
        user32.GetWindowThreadProcessId(hwnd, ctypes.byref(owner))
        if owner.value != pid:
            return True
        size = user32.GetWindowTextLengthW(hwnd)
        buffer = ctypes.create_unicode_buffer(size + 1)
        user32.GetWindowTextW(hwnd, buffer, size + 1)
        if buffer.value and title_part.lower() in buffer.value.lower():
            found.append((int(hwnd), buffer.value))
        return True

    user32.EnumWindows(enum_proc(callback), 0)
    if not found:
        return None, None, ""
    hwnd, title = found[0]
    tid = user32.GetWindowThreadProcessId(hwnd, None)
    return hwnd, int(tid) if tid else None, title


def send_ui_activity(pid: int, title_part: str) -> dict:
    """Manda solo input UI reale; nessuna chiamata diretta a funzioni."""
    user32 = ctypes.windll.user32
    hwnd, tid, title = find_window(pid, title_part)
    if not hwnd:
        return {"window": None, "thread": None, "title": "", "sent": []}
    user32.ShowWindow(hwnd, 9)  # SW_RESTORE
    user32.SetForegroundWindow(hwnd)
    time.sleep(0.3)

    def key(vk: int, up: bool = False) -> None:
        user32.keybd_event(vk, 0, 2 if up else 0, 0)

    sent = []
    for vk in (0x56, 0x54, 0x52, 0x41):  # Alt+V/T/R/A, poi Esc
        key(0x12)
        key(vk)
        key(vk, True)
        key(0x12, True)
        sent.append(f"alt+{chr(vk).lower()}")
        time.sleep(0.35)
        key(0x1B)
        key(0x1B, True)
        sent.append("esc")
        time.sleep(0.25)
    for _ in range(2):
        key(0x11)
        key(0x09)
        key(0x09, True)
        key(0x11, True)
        sent.append("ctrl+tab")
        time.sleep(0.3)
    for _ in range(2):
        key(0x27)
        key(0x27, True)
        sent.append("right")
        time.sleep(0.2)
    return {"window": hex(hwnd), "thread": tid, "title": title, "sent": sent}


def load_canonical() -> tuple[set[str], dict[str, dict]]:
    import csv

    keys: set[str] = set()
    modules: dict[str, dict] = {}
    with MATRIX.open(encoding="utf-8", newline="") as handle:
        for row in csv.DictReader(handle):
            keys.add(row["id"])
            info = modules.setdefault(
                row["module"].lower(),
                {"module": row["module"], "preferred_base": None, "image_size": None, "file": None},
            )
            info.setdefault("count", 0)
            info["count"] += 1
    return keys, modules


def pe_info(path: Path) -> tuple[int | None, int | None]:
    try:
        pe = pefile.PE(str(path), fast_load=True)
        return int(pe.OPTIONAL_HEADER.ImageBase), int(pe.OPTIONAL_HEADER.SizeOfImage)
    except Exception:
        return None, None


def module_mapping(modules: list[dict], canonical_modules: dict[str, dict]) -> list[dict]:
    result = []
    cache: dict[str, tuple[int | None, int | None]] = {}
    for item in modules:
        name = str(item.get("name") or "")
        stem = Path(name).stem.lower()
        info = canonical_modules.get(stem)
        path = Path(str(item.get("path") or ""))
        if not path.is_file():
            path = Path("")
        key = str(path) if path else name
        if key not in cache:
            cache[key] = pe_info(path) if path else (None, None)
        preferred, image_size = cache[key]
        result.append(
            {
                "name": name,
                "module": stem,
                "canonical_module": info["module"] if info else None,
                "runtime_base": int(str(item.get("base")), 16),
                "runtime_size": int(item.get("size") or 0),
                "preferred_base": preferred,
                "image_size": image_size,
                "path": str(path) if path else "",
            }
        )
    return result


def map_targets(
    counts: dict[str, int],
    modules: list[dict],
    canonical_modules: dict[str, dict],
    canonical_keys: set[str],
) -> tuple[list[dict], list[dict], list[dict]]:
    targets = []
    unmatched = []
    raw = []
    for address_text, count in sorted(counts.items(), key=lambda item: int(item[0], 16)):
        runtime = int(address_text, 16)
        owner = next(
            (
                module
                for module in modules
                if module["runtime_base"] <= runtime < module["runtime_base"] + module["runtime_size"]
            ),
            None,
        )
        if owner is None or owner["canonical_module"] is None or owner["preferred_base"] is None:
            unmatched.append({"runtime_address": f"0x{runtime:08x}", "count": count, "reason": "modulo non mappato"})
            raw.append({"runtime_address": f"0x{runtime:08x}", "count": count, "mapped": False})
            continue
        offset = runtime - owner["runtime_base"]
        static = owner["preferred_base"] + offset
        key = f"{owner['canonical_module'].lower()}:{static:08x}"
        entry = {
            "runtime_address": f"0x{runtime:08x}",
            "module": owner["canonical_module"].lower(),
            "static_address": f"{static:08x}",
            "id": key,
            "count": count,
            "mapped": key in canonical_keys,
            "module_runtime_base": f"0x{owner['runtime_base']:08x}",
            "image_base": f"0x{owner['preferred_base']:08x}",
            "evidence": "frida-stalker:onCallSummary",
        }
        raw.append(entry)
        if key in canonical_keys:
            targets.append(entry)
        else:
            unmatched.append(entry)
    return targets, unmatched, raw


def build_script(duration_ms: int) -> str:
    return f"""
const SELF = Process.getCurrentThreadId();
const counts = Object.create(null);
const followed = [];
const errors = [];
for (const t of Process.enumerateThreads()) {{
  if (t.id === SELF) continue;
  try {{
    Stalker.follow(t.id, {{
      events: {{ call: true, ret: false, exec: false, block: false, compile: false }},
      onCallSummary: function (summary) {{
        for (const k in summary) counts[k] = (counts[k] || 0) + summary[k];
      }}
    }});
    followed.push(t.id);
  }} catch (e) {{
    errors.push(t.id + ': ' + e);
  }}
}}
setTimeout(function () {{
  for (const id of followed) {{ try {{ Stalker.unfollow(id); }} catch (e) {{}} }}
  try {{ Stalker.flush(); }} catch (e) {{}}
  send({{
    kind: 'trace-result',
    counts: counts,
    followed: followed,
    errors: errors,
    threads: Process.enumerateThreads().map(function (t) {{ return t.id; }}),
    modules: Process.enumerateModules().map(function (m) {{
      return {{ name: m.name, base: m.base.toString(), size: m.size, path: m.path }};
    }})
  }});
}}, {duration_ms});
"""


def main() -> int:
    parser = argparse.ArgumentParser(description="Tracing Frida reale di Money 2000")
    parser.add_argument("--binary", default=str(DEFAULT_BINARY))
    parser.add_argument("--fixture", default=str(DEFAULT_FIXTURE))
    parser.add_argument("--out", default=str(DEFAULT_OUT))
    parser.add_argument("--server", default=DEFAULT_SERVER)
    parser.add_argument("--pid", type=int, default=0)
    parser.add_argument("--seconds", type=float, default=10.0)
    parser.add_argument("--title", default="Microsoft Money")
    args = parser.parse_args()

    binary = Path(args.binary).resolve()
    fixture = Path(args.fixture).resolve()
    out = Path(args.out).resolve()
    out.parent.mkdir(parents=True, exist_ok=True)
    raw_path = out.parent / "trace_raw.jsonl"
    session_path = out.parent / "trace_session.json"

    result: dict = {
        "schema": "money-phase0-trace/v1",
        "generated": now(),
        "status": "FAILED",
        "reason": "",
        "binary": {"path": rel(binary), "exists": binary.is_file(), "size": binary.stat().st_size if binary.is_file() else None},
        "fixture": {"path": rel(fixture), "exists": fixture.is_file(), "sha256": sha256_file(fixture) if fixture.is_file() else None},
        "tracer": {
            "engine": "frida",
            "python_module": frida.__version__,
            "server": args.server,
            "mode": "remote",
            "script": "tools/trace_phase0.py",
        },
        "targets": [],
        "flows": [],
        "raw_log": rel(raw_path),
        "session": {},
        "modules": [],
        "unmatched": [],
        "command": " ".join(sys.argv),
    }
    if not binary.is_file():
        result["reason"] = "binario originale assente"
        out.write_text(json.dumps(result, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
        return 2
    if not fixture.is_file():
        result["reason"] = "fixture copiata assente"
        out.write_text(json.dumps(result, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
        return 2

    process: subprocess.Popen | None = None
    pid = args.pid
    if not pid:
        process = subprocess.Popen(
            [str(binary), str(fixture)],
            cwd=str(binary.parent),
            stdin=subprocess.DEVNULL,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
            creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0),
        )
        pid = process.pid
    result["pid"] = pid
    result["session"]["pid"] = pid
    result["session"]["launched"] = process is not None
    result["session"]["started"] = now()

    try:
        time.sleep(3.0)
        if process is not None and process.poll() is not None:
            raise RuntimeError(f"processo terminato prima dell'attach, exit {process.returncode}")
        device = frida.get_device_manager().add_remote_device(args.server)
        session = device.attach(pid)
        script = session.create_script(build_script(int(args.seconds * 1000)))
        messages: list[dict] = []
        script.on("message", lambda message, data: messages.append(message))
        script.load()
        result["session"]["attached"] = True
        activity = send_ui_activity(pid, args.title)
        result["session"]["ui"] = activity
        deadline = time.time() + args.seconds + 12
        while time.time() < deadline and not messages:
            time.sleep(0.25)
        if not messages:
            raise RuntimeError("nessun risultato Stalker entro il timeout")
        message = messages[0]
        if message.get("type") != "send":
            raise RuntimeError(f"messaggio Frida non valido: {message}")
        payload = message.get("payload") or {}
        if payload.get("kind") != "trace-result":
            raise RuntimeError(f"payload inatteso: {payload.get('kind')}")
        counts = {str(k): int(v) for k, v in (payload.get("counts") or {}).items()}
        if not counts:
            raise RuntimeError("Stalker non ha osservato chiamate")
        canonical_keys, canonical_modules = load_canonical()
        modules = module_mapping(payload.get("modules") or [], canonical_modules)
        targets, unmatched, raw = map_targets(counts, modules, canonical_modules, canonical_keys)
        result.update(
            {
                "status": "COMPLETE",
                "reason": "Frida Stalker ha osservato chiamate reali del processo originale",
                "targets": targets,
                "unmatched": unmatched,
                "modules": modules,
                "session": {
                    **result["session"],
                    "attached": True,
                    "ended": now(),
                    "followed_threads": payload.get("followed", []),
                    "threads": payload.get("threads", []),
                    "stalker_errors": payload.get("errors", []),
                    "events": sum(counts.values()),
                    "targets_total": len(counts),
                    "targets_mapped": len(targets),
                    "targets_unmatched": len(unmatched),
                    "ui": activity,
                },
            }
        )
        with raw_path.open("w", encoding="utf-8") as handle:
            for item in raw:
                handle.write(json.dumps(item, ensure_ascii=False) + "\n")
        session_path.write_text(
            json.dumps({"session": result["session"], "modules": modules}, indent=2, ensure_ascii=False) + "\n",
            encoding="utf-8",
        )
        out.write_text(json.dumps(result, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
        print(json.dumps({"status": result["status"], "pid": pid, "events": result["session"]["events"], "targets": len(targets), "unmatched": len(unmatched)}, ensure_ascii=False))
        try:
            session.detach()
        except Exception:
            pass
        return 0
    except Exception as exc:
        result["reason"] = f"{type(exc).__name__}: {exc}"
        result["session"]["ended"] = now()
        out.write_text(json.dumps(result, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
        print(json.dumps({"status": result["status"], "reason": result["reason"], "pid": pid}, ensure_ascii=False))
        return 1
    finally:
        if process is not None and process.poll() is None:
            process.terminate()
            try:
                process.wait(timeout=5)
            except subprocess.TimeoutExpired:
                process.kill()


if __name__ == "__main__":
    raise SystemExit(main())
