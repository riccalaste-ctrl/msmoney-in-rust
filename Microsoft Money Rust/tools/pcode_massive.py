#!/usr/bin/env python3
"""Orchestratore riprendibile del run massivo P-Code -> Rust.

Fasi:
  export  esporta il Raw P-Code dei moduli mancanti con Ghidra headless;
  batch   divide i Raw in batch da N funzioni, mantenendo il record program;
  run     invoca pcode_batch_runner (crate -> rlib, stato per batch);
  all     esegue export + batch + run;
  status  riepiloga stato e copertura.

Il runner non dichiara tradotta una funzione con opcode non supportati:
pcode_to_rust genera `PcodeError::Unsupported` e il report del batch lo conta.
"""
from __future__ import annotations

import argparse
import json
import os
import shutil
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RAW_DIR = ROOT / "corpus" / "pcode_bench" / "massive" / "raw"
BATCH_DIR = ROOT / "corpus" / "pcode_bench" / "massive" / "batches"
RUN_DIR = ROOT / "corpus" / "pcode_bench" / "massive" / "run"
LOG_DIR = ROOT / "corpus" / "pcode_bench" / "massive" / "logs"
PROJECT_DIR = ROOT / "corpus" / "ghidra_projects" / "massive_work"
GHIDRA = ROOT / ".tools" / "ghidra_12.1.4_PUBLIC" / "support" / "analyzeHeadless.bat"
SCRIPTS = ROOT / "tools" / "ghidra_scripts"
BINARIES = ROOT / "corpus" / "binaries.json"
BATCH_RUNNER = ROOT / "tools" / "pcode_batch_runner.py"
EXISTING = {
    "mnyob99": ROOT / "corpus" / "pcode_bench" / "mnyob99.raw.jsonl",
    "mnyagent": ROOT / "corpus" / "pcode_bench" / "mnyagent.raw.jsonl",
}


def count_functions(path: Path) -> int:
    if not path.exists():
        return 0
    n = 0
    with path.open("rb") as handle:
        for line in handle:
            if b'"type": "function"' in line or b'"type":"function"' in line:
                n += 1
    return n


def load_binaries() -> list[dict]:
    data = json.loads(BINARIES.read_text(encoding="utf-8"))
    return [
        {"module": name, **item}
        for name, item in data.items()
        if isinstance(item, dict) and item.get("path")
    ]


def export_one(item: dict, overwrite: bool) -> dict:
    module = item["module"]
    raw = RAW_DIR / f"{module}.raw.jsonl"
    if raw.exists() and count_functions(raw) > 0 and not overwrite:
        return {"module": module, "status": "existing", "functions": count_functions(raw)}
    if module in EXISTING and EXISTING[module].exists() and not overwrite:
        shutil.copy2(EXISTING[module], raw)
        n = count_functions(raw)
        return {"module": module, "status": "copied", "functions": n}
    binary = Path(item["path"])
    if not binary.exists():
        return {"module": module, "status": "missing-binary", "functions": 0}
    PROJECT_DIR.mkdir(parents=True, exist_ok=True)
    RAW_DIR.mkdir(parents=True, exist_ok=True)
    LOG_DIR.mkdir(parents=True, exist_ok=True)
    log_path = LOG_DIR / f"{module}.export.log"
    project = f"massive_{module}_{os.getpid()}_{int(time.time())}"
    env = dict(os.environ)
    env["JAVA_HOME"] = env.get("JAVA_HOME") or "C:/Users/Utente1/.jdks/jbr-21.0.11"
    cmd = [
        str(GHIDRA), str(PROJECT_DIR), project, "-import", str(binary),
        "-scriptPath", str(SCRIPTS), "-postScript", "ExportPcodeRaw.java", str(raw),
        "-analysisTimeoutPerFile", "7200", "-max-cpu", "4", "-deleteProject",
    ]
    started = time.time()
    with log_path.open("w", encoding="utf-8") as log:
        log.write("CMD " + " ".join(cmd) + "\n")
        log.flush()
        try:
            proc = subprocess.run(cmd, cwd=str(ROOT), env=env, stdout=log,
                                  stderr=subprocess.STDOUT, timeout=7200)
            rc = proc.returncode
        except subprocess.TimeoutExpired:
            rc = 124
    n = count_functions(raw)
    status = "ok" if rc == 0 and n > 0 else "failed"
    return {
        "module": module, "status": status, "functions": n, "rc": rc,
        "seconds": round(time.time() - started, 1), "log": str(log_path),
    }


def export(args: argparse.Namespace) -> list[dict]:
    items = load_binaries()
    wanted = {m.strip() for m in (args.modules or "").split(",") if m.strip()}
    if wanted:
        items = [x for x in items if x["module"] in wanted]
    RAW_DIR.mkdir(parents=True, exist_ok=True)
    results = []
    with ThreadPoolExecutor(max_workers=max(1, args.export_jobs)) as pool:
        futures = [pool.submit(export_one, item, args.overwrite) for item in items]
        for future in futures:
            result = future.result()
            results.append(result)
            print(json.dumps(result, ensure_ascii=False), flush=True)
    return results


def iter_raw(path: Path):
    program = None
    functions = []
    with path.open(encoding="utf-8") as handle:
        for line in handle:
            if not line.strip():
                continue
            record = json.loads(line)
            if record.get("type") == "program":
                program = record
            elif record.get("type") == "function":
                functions.append(record)
    return program, functions


def batch(args: argparse.Namespace) -> dict:
    BATCH_DIR.mkdir(parents=True, exist_ok=True)
    for old in BATCH_DIR.glob("batch_*.raw.jsonl"):
        old.unlink()
    manifest = []
    total = 0
    for raw in sorted(RAW_DIR.glob("*.raw.jsonl")):
        program, functions = iter_raw(raw)
        if program is None:
            print(f"SKIP {raw.name}: manca program", flush=True)
            continue
        functions.sort(key=lambda f: int(f["entry"], 16))
        module = raw.name.removesuffix(".raw.jsonl")
        for start in range(0, len(functions), args.batch_size):
            part = functions[start : start + args.batch_size]
            name = f"batch_{module}_{start // args.batch_size:04d}.raw.jsonl"
            with (BATCH_DIR / name).open("w", encoding="utf-8") as out:
                out.write(json.dumps(program, ensure_ascii=False) + "\n")
                for record in part:
                    out.write(json.dumps(record, ensure_ascii=False) + "\n")
            manifest.append({"batch": name, "module": module, "functions": len(part)})
            total += len(part)
    (BATCH_DIR / "manifest.json").write_text(
        json.dumps({"batches": len(manifest), "functions": total, "items": manifest},
                   indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(json.dumps({"batches": len(manifest), "functions": total}), flush=True)
    return {"batches": len(manifest), "functions": total}


def run(args: argparse.Namespace) -> int:
    RUN_DIR.mkdir(parents=True, exist_ok=True)
    cmd = [
        sys.executable, str(BATCH_RUNNER), "--input-dir", str(BATCH_DIR),
        "--out", str(RUN_DIR), "--jobs", str(args.build_jobs),
    ]
    log_path = LOG_DIR / "runner.log"
    with log_path.open("w", encoding="utf-8") as log:
        log.write("CMD " + " ".join(cmd) + "\n")
        log.flush()
        proc = subprocess.run(cmd, cwd=str(ROOT), stdout=log, stderr=subprocess.STDOUT)
    return proc.returncode


def status(_: argparse.Namespace) -> dict:
    raw = []
    for path in sorted(RAW_DIR.glob("*.raw.jsonl")):
        raw.append({"module": path.stem.removesuffix(".raw"), "functions": count_functions(path),
                    "bytes": path.stat().st_size})
    compiled = failed = skipped = 0
    functions = supported = unsupported = 0
    for path in sorted((RUN_DIR / "status").glob("*.json")):
        try:
            item = json.loads(path.read_text(encoding="utf-8"))
        except Exception:
            continue
        state = item.get("status")
        if state == "compiled":
            compiled += 1
        elif state == "failed":
            failed += 1
        elif state == "skipped":
            skipped += 1
        report_path = RUN_DIR / "artifacts" / path.stem / "gen_report.json"
        if report_path.exists():
            try:
                report = json.loads(report_path.read_text(encoding="utf-8"))
                functions += int(report.get("functions", 0))
                supported += int(report.get("fully_supported_functions", 0))
                unsupported += int(report.get("unsupported_functions", 0))
            except Exception:
                pass
    result = {
        "raw_modules": len(raw), "raw_functions": sum(x["functions"] for x in raw),
        "batches_compiled": compiled, "batches_failed": failed, "batches_skipped": skipped,
        "translated_functions": functions, "fully_supported": supported,
        "unsupported_functions": unsupported,
    }
    print(json.dumps(result, indent=2), flush=True)
    return result


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)
    exp = sub.add_parser("export")
    exp.add_argument("--modules", default="")
    exp.add_argument("--export-jobs", type=int, default=2)
    exp.add_argument("--overwrite", action="store_true")
    exp.set_defaults(func=export)

    bat = sub.add_parser("batch")
    bat.add_argument("--batch-size", type=int, default=500)
    bat.set_defaults(func=batch)

    runp = sub.add_parser("run")
    runp.add_argument("--build-jobs", type=int, default=2)
    runp.set_defaults(func=run)

    allp = sub.add_parser("all")
    allp.add_argument("--modules", default="")
    allp.add_argument("--export-jobs", type=int, default=2)
    allp.add_argument("--build-jobs", type=int, default=2)
    allp.add_argument("--batch-size", type=int, default=500)
    allp.add_argument("--overwrite", action="store_true")
    allp.set_defaults(func=None)

    st = sub.add_parser("status")
    st.set_defaults(func=status)

    args = parser.parse_args()
    if args.command == "all":
        export(argparse.Namespace(modules=args.modules, export_jobs=args.export_jobs,
                                  overwrite=args.overwrite))
        batch(argparse.Namespace(batch_size=args.batch_size))
        return run(argparse.Namespace(build_jobs=args.build_jobs))
    result = args.func(args)
    if isinstance(result, list):
        return 0 if all(x.get("status") in ("ok", "existing", "copied") for x in result) else 1
    return 0 if not isinstance(result, int) else result


if __name__ == "__main__":
    raise SystemExit(main())
