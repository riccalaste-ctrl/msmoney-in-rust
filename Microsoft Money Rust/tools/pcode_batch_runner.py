#!/usr/bin/env python3
"""Runner minimo e riprendibile per batch P-Code -> crate Rust -> rlib.

Stato per batch in out/status/<id>.json, scritto atomicamente.
Un batch 'compiled' con artifact e hash corretto viene saltato.
Un batch 'generating'/'building' rimasto da un run morto viene ripulito e
ricostruito; se il PID registrato è ancora vivo viene terminato.
Dopo la compilazione l'rlib e il report vengono copiati in artifacts/<id>/,
il target/ viene cancellato e lo stato diventa 'compiled'.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
import shutil
import signal
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
GENERATOR = ROOT / "tools" / "pcode_to_rust.py"


def sha256(path: Path) -> str:
    h = hashlib.sha256()
    with open(path, "rb") as handle:
        for chunk in iter(lambda: handle.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def atomic_json(path: Path, data: dict) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    tmp = path.with_suffix(path.suffix + ".tmp")
    tmp.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")
    os.replace(tmp, path)


def read_status(path: Path) -> dict:
    if not path.exists():
        return {}
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except json.JSONDecodeError:
        return {}


def kill_pid(pid: int) -> None:
    if pid <= 0:
        return
    try:
        if os.name == "nt":
            subprocess.run(["taskkill", "/PID", str(pid), "/T", "/F"], capture_output=True)
        else:
            os.kill(pid, signal.SIGTERM)
    except OSError:
        pass


def run_batch(batch: Path, out: Path, attempts: int, previous: dict) -> dict:
    batch_id = batch.stem
    status_path = out / "status" / f"{batch_id}.json"
    artifact_dir = out / "artifacts" / batch_id
    artifact = artifact_dir / "libpcode_bench.rlib"
    work = out / "work" / batch_id
    crate = work / "crate"

    if previous.get("status") == "compiled" and artifact.exists():
        if previous.get("rlib_sha256") == sha256(artifact):
            return {"batch": batch_id, "status": "skipped", "attempts": previous.get("attempts", attempts)}

    old_pid = int(previous.get("pid") or 0)
    if old_pid:
        kill_pid(old_pid)
    if crate.exists():
        shutil.rmtree(crate, ignore_errors=True)
    if artifact_dir.exists():
        shutil.rmtree(artifact_dir, ignore_errors=True)

    base = {
        "batch": batch_id,
        "input": str(batch),
        "attempts": attempts + 1,
        "started_at": time.time(),
    }
    atomic_json(status_path, {**base, "status": "generating"})
    work.mkdir(parents=True, exist_ok=True)
    gen_report = work / "gen_report.json"
    with open(work / "generate.log", "w", encoding="utf-8") as log:
        proc = subprocess.run(
            [sys.executable, str(GENERATOR), "--input", str(batch), "--out", str(crate), "--report", str(gen_report)],
            cwd=str(ROOT), stdout=log, stderr=subprocess.STDOUT,
        )
    if proc.returncode != 0:
        atomic_json(status_path, {**base, "status": "failed", "stage": "generate", "rc": proc.returncode})
        return {"batch": batch_id, "status": "failed", "stage": "generate", "rc": proc.returncode}

    atomic_json(status_path, {**base, "status": "building"})
    with open(work / "build.log", "w", encoding="utf-8") as log:
        proc = subprocess.Popen(
            ["cargo", "build", "--offline", "--manifest-path", str(crate / "Cargo.toml")],
            cwd=str(ROOT), stdout=log, stderr=subprocess.STDOUT,
        )
        atomic_json(status_path, {**base, "status": "building", "pid": proc.pid})
        rc = proc.wait()
    if rc != 0:
        atomic_json(status_path, {**base, "status": "failed", "stage": "build", "rc": rc, "pid": 0})
        return {"batch": batch_id, "status": "failed", "stage": "build", "rc": rc}

    rlib = crate / "target" / "debug" / "libpcode_bench.rlib"
    if not rlib.exists():
        atomic_json(status_path, {**base, "status": "failed", "stage": "artifact", "rc": rc, "pid": 0})
        return {"batch": batch_id, "status": "failed", "stage": "artifact", "rc": rc}

    artifact_dir.mkdir(parents=True, exist_ok=True)
    shutil.copy2(rlib, artifact)
    if gen_report.exists():
        shutil.copy2(gen_report, artifact_dir / "gen_report.json")
    source = crate / "src" / "generated.rs"
    if source.exists():
        shutil.copy2(source, artifact_dir / "generated.rs")
    for extra in ("Cargo.toml", "src/lib.rs", "src/runtime.rs"):
        path = crate / extra
        if path.exists():
            shutil.copy2(path, artifact_dir / path.name)
    digest = sha256(artifact)
    size = artifact.stat().st_size
    shutil.rmtree(crate / "target", ignore_errors=True)
    atomic_json(status_path, {
        **base,
        "status": "compiled",
        "pid": 0,
        "finished_at": time.time(),
        "rlib_sha256": digest,
        "rlib_bytes": size,
    })
    return {"batch": batch_id, "status": "compiled", "rlib_sha256": digest, "rlib_bytes": size, "attempts": attempts + 1}


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--input-dir", required=True)
    parser.add_argument("--out", required=True)
    parser.add_argument("--jobs", type=int, default=1)
    parser.add_argument("--limit", type=int, default=0)
    args = parser.parse_args()

    batches = sorted(Path(args.input_dir).glob("batch_*.raw.jsonl"))
    if args.limit:
        batches = batches[: args.limit]
    out = Path(args.out)
    (out / "status").mkdir(parents=True, exist_ok=True)
    (out / "artifacts").mkdir(parents=True, exist_ok=True)

    def task(batch: Path) -> dict:
        status = read_status(out / "status" / f"{batch.stem}.json")
        attempts = int(status.get("attempts", 0))
        return run_batch(batch, out, attempts, status)

    with ThreadPoolExecutor(max_workers=args.jobs) as pool:
        results = list(pool.map(task, batches))
    summary = {
        "batches": len(batches),
        "compiled": sum(1 for r in results if r["status"] == "compiled"),
        "skipped": sum(1 for r in results if r["status"] == "skipped"),
        "failed": sum(1 for r in results if r["status"] == "failed"),
        "results": results,
    }
    atomic_json(out / "summary.json", summary)
    print(json.dumps({k: v for k, v in summary.items() if k != "results"}))
    return 0 if summary["failed"] == 0 else 1


if __name__ == "__main__":
    raise SystemExit(main())
