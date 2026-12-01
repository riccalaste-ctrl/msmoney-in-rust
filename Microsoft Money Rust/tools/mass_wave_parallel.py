#!/usr/bin/env python3
"""Esegue più ondate P-Code in parallelo e aggrega le prove.

Ogni processo costruisce un crate autonomo (runtime + generated.rs del batch),
compila un dispatcher con tutti i 500 entry point e produce PROOFS.json.
Il coordinatore aggiorna COMPLETED.json una sola volta, evitando race tra i
processi. Le ondate fallite non vengono registrate come completate.
"""
from __future__ import annotations

import argparse
import json
import subprocess
import sys
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "audit" / "translation"
QUEUE = OUT / "QUEUE.json"
COMPLETED = OUT / "COMPLETED.json"
WAVES = OUT / "waves"
EXECUTOR = ROOT / "tools" / "mass_wave_executor.py"
SCHEMA = "money-mass-parallel-manifest/v1"
DEFAULT_BATCHES = [
    "batch_ocvt_0002.raw",
    "batch_msofd_0026.raw",
    "batch_msofd_0022.raw",
    "batch_msofd_0023.raw",
    "batch_msofd_0016.raw",
    "batch_msofd_0020.raw",
]


def now() -> str:
    return datetime.now(timezone.utc).isoformat(timespec="seconds")


def load(path: Path, default=None):
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return {} if default is None else default


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--start-wave", type=int, default=2)
    parser.add_argument("--workers", type=int, default=6)
    parser.add_argument("--batches", nargs="*", default=DEFAULT_BATCHES)
    args = parser.parse_args()

    queue = load(QUEUE)
    if queue.get("schema") != "money-mass-translation-queue/v1":
        raise SystemExit("coda assente: eseguire `queue`")
    completed = load(COMPLETED)
    done = set(completed.get("functions", {}))
    queue_rows = [row for row in queue.get("rows", []) if row.get("key") not in done]
    by_batch = {}
    for row in queue_rows:
        by_batch.setdefault(row["batch"], []).append(row)
    selected = []
    wave = args.start_wave
    for batch in args.batches:
        rows = by_batch.get(batch, [])
        if len(rows) != 500:
            raise SystemExit(f"{batch}: {len(rows)} funzioni in coda, attese 500")
        if any(row.get("pcode") != "COMPILES" for row in rows):
            raise SystemExit(f"{batch}: contiene funzioni non compilabili")
        selected.append((wave, batch, rows))
        wave += 1
    if len(selected) > args.workers:
        selected = selected[:args.workers]
    WAVES.mkdir(parents=True, exist_ok=True)
    processes = []
    for wave_number, batch, _rows in selected:
        log_path = WAVES / f"wave_{wave_number:04d}.parallel.log"
        command = [
            sys.executable, str(EXECUTOR),
            "--wave", str(wave_number),
            "--batch", batch,
            "--no-completed",
        ]
        log = log_path.open("wb")
        process = subprocess.Popen(
            command,
            cwd=ROOT,
            stdout=log,
            stderr=subprocess.STDOUT,
        )
        processes.append((wave_number, batch, process, log, log_path, command))
    results = []
    for wave_number, batch, process, log, log_path, command in processes:
        exit_code = process.wait()
        log.close()
        results.append({
            "wave": wave_number,
            "batch": batch,
            "exit_code": exit_code,
            "log": str(log_path.relative_to(ROOT).as_posix()),
            "command": command,
        })
    successful = []
    for result in results:
        wave_number = result["wave"]
        wave_dir = WAVES / f"wave_{wave_number:04d}"
        proofs_path = wave_dir / "PROOFS.json"
        manifest_path = wave_dir / "MANIFEST.json"
        if result["exit_code"] != 0 or not proofs_path.is_file():
            result["status"] = "FAILED"
            continue
        proofs = load(proofs_path)
        functions = proofs.get("functions", [])
        if proofs.get("schema") != "money-mass-wave-proofs/v1" or len(functions) != 500:
            result["status"] = "INVALID"
            result["reason"] = f"proofs schema/function count: {proofs.get('schema')} {len(functions)}"
            continue
        if any(item.get("lifecycle") != "COMPILES" for item in functions):
            result["status"] = "INVALID"
            result["reason"] = "lifecycle diverso da COMPILES"
            continue
        if any(item.get("integration") != "not_in_product" for item in functions):
            result["status"] = "INVALID"
            result["reason"] = "integrazione dichiarata senza bridge"
            continue
        result["status"] = "COMPILES"
        result["proofs"] = str(proofs_path.relative_to(ROOT).as_posix())
        result["manifest"] = str(manifest_path.relative_to(ROOT).as_posix())
        result["functions"] = functions
        successful.append(result)
    completed = load(COMPLETED)
    known_waves = {item.get("wave") for item in completed.get("waves", [])}
    completed_functions = completed.setdefault("functions", {})
    for result in successful:
        if result["wave"] in known_waves:
            continue
        completed.setdefault("waves", []).append({
            "wave": result["wave"],
            "batch": result["batch"],
            "proofs": result["proofs"],
            "proofs_sha256": __import__("hashlib").sha256((ROOT / result["proofs"]).read_bytes()).hexdigest(),
            "compiled": len(result["functions"]),
            "parallel": True,
        })
        for proof in result["functions"]:
            completed_functions.setdefault(proof["key"], {
                "wave": result["wave"],
                "batch": result["batch"],
                "lifecycle": "COMPILES",
                "proof": result["proofs"],
                "source_sha256": proof["source_sha256"],
                "integration": "not_in_product",
            })
    completed["generated"] = now()
    completed["totals"] = {
        "completed": len(completed_functions),
        "waves": len(completed.get("waves", [])),
    }
    completed["parallel_runs"] = completed.get("parallel_runs", []) + [{
        "generated": now(),
        "start_wave": args.start_wave,
        "workers": args.workers,
        "results": [
            {key: value for key, value in result.items() if key != "functions"}
            for result in results
        ],
    }]
    COMPLETED.write_text(json.dumps(completed, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    before = len(queue_rows)
    accepted = sum(len(result.get("functions", [])) for result in successful)
    manifest = {
        "schema": SCHEMA,
        "generated": now(),
        "queue_before": before,
        "queue_after": before - accepted,
        "selected": accepted,
        "waves": len(successful),
        "failed": sum(1 for result in results if result["status"] != "COMPILES"),
        "results": [
            {key: value for key, value in result.items() if key != "functions"}
            for result in results
        ],
    }
    path = WAVES / "PARALLEL_MANIFEST.json"
    path.write_text(json.dumps(manifest, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({
        "status": "COMPILES" if not manifest["failed"] else "PARTIAL",
        **{key: manifest[key] for key in ("queue_before", "queue_after", "selected", "waves", "failed")},
        "parallel_manifest": str(path.relative_to(ROOT).as_posix()),
    }, ensure_ascii=False, indent=2))
    return 0 if not manifest["failed"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
