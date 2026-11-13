#!/usr/bin/env python3
"""Supervisore del run massivo P-Code -> Rust.

Il runner e' riprendibile, ma se il processo che lo ha avviato viene chiuso
(per esempio chiudendo Freebuff) il run si ferma. Questo supervisore resta
fuori da quel processo, acquisisce un lock esclusivo e rilancia il runner
finche' tutti i batch del manifest non hanno un artifact compilato valido.

Va avviato detached con CREATE_BREAKAWAY_FROM_JOB; il launcher e' separato.
"""
from __future__ import annotations

import datetime as dt
import json
import os
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
MASSIVE = ROOT / "corpus" / "pcode_bench" / "massive"
RUN = MASSIVE / "run"
MANIFEST = MASSIVE / "batches" / "manifest.json"
LOG = RUN / "supervisor.log"
LOCK = RUN / "supervisor.lock"
PID = RUN / "supervisor.pid"
DONE = RUN / "supervisor_done.txt"
RETRY_SECONDS = 30


def log(message: str) -> None:
    RUN.mkdir(parents=True, exist_ok=True)
    stamp = dt.datetime.now().strftime("%Y-%m-%d %H:%M:%S")
    with LOG.open("a", encoding="utf-8") as out:
        out.write(f"[{stamp}] {message}\n")


def acquire_lock():
    RUN.mkdir(parents=True, exist_ok=True)
    handle = LOCK.open("a+", encoding="utf-8")
    handle.seek(0)
    handle.write("0")
    handle.flush()
    handle.seek(0)
    try:
        import msvcrt

        msvcrt.locking(handle.fileno(), msvcrt.LK_NBLCK, 1)
    except OSError:
        handle.close()
        return None
    return handle


def batch_stem(batch: str) -> str:
    """`batch_x.raw.jsonl` nel manifest -> `batch_x.raw` negli status."""
    return Path(batch).stem


def run_complete() -> bool:
    if not MANIFEST.is_file():
        return False
    manifest = json.loads(MANIFEST.read_text(encoding="utf-8"))
    items = manifest.get("items", [])
    if int(manifest.get("batches", 0)) != len(items) or not items:
        return False
    for item in items:
        stem = batch_stem(item["batch"])
        status_path = RUN / "status" / f"{stem}.json"
        artifact = RUN / "artifacts" / stem / "libpcode_bench.rlib"
        if not status_path.is_file() or not artifact.is_file():
            return False
        try:
            status = json.loads(status_path.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError):
            return False
        if status.get("status") != "compiled":
            return False
    return True


def run_once(attempt: int) -> int:
    cmd = [
        sys.executable,
        str(ROOT / "tools" / "pcode_massive.py"),
        "run",
        "--build-jobs",
        "2",
    ]
    log(f"avvio tentativo {attempt}: {' '.join(cmd)}")
    with LOG.open("a", encoding="utf-8") as out:
        proc = subprocess.Popen(
            cmd,
            cwd=str(ROOT),
            stdin=subprocess.DEVNULL,
            stdout=out,
            stderr=subprocess.STDOUT,
            close_fds=True,
        )
        log(f"runner pid {proc.pid}")
        return proc.wait()


def main() -> int:
    lock = acquire_lock()
    if lock is None:
        print("supervisore gia' attivo (lock occupato)", flush=True)
        return 1
    RUN.mkdir(parents=True, exist_ok=True)
    PID.write_text(str(os.getpid()), encoding="utf-8")
    log(f"supervisore avviato pid {os.getpid()}")
    try:
        attempt = 0
        while True:
            attempt += 1
            rc = run_once(attempt)
            if rc == 0 and run_complete():
                message = f"run completato: {attempt} tentativi, tutti i batch compilati"
                log(message)
                DONE.write_text(message + "\n", encoding="utf-8")
                return 0
            log(
                f"runner uscito con rc={rc}; manifest non ancora completo, "
                f"nuovo tentativo tra {RETRY_SECONDS}s"
            )
            time.sleep(RETRY_SECONDS)
    finally:
        try:
            PID.unlink(missing_ok=True)
        except OSError:
            pass
        lock.close()


if __name__ == "__main__":
    raise SystemExit(main())