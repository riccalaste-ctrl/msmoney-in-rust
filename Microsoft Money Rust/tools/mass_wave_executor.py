#!/usr/bin/env python3
"""Esegue un'ondata reale del layer P-Code e registra prove per funzione.

Una funzione viene registrata solo come `COMPILES` (prova di compilazione),
mai come equivalente o integrata. Il crate dell'ondata è autonomo e contiene
il runtime P-Code e il `generated.rs` del batch selezionato; il dispatcher
referenzia tutti gli entry point selezionati, così il linker deve risolverli.

Uso:
    python tools/mass_wave_executor.py --wave 1 --batch batch_mnyutil_0002.raw
    python tools/mass_wave_executor.py --wave 1 --batch batch_mnyutil_0002.raw --verify-only

Il comando aggiorna `audit/translation/COMPLETED.json`; dopo l'esecuzione
vanno rigenerati `queue` e `plan` con `mass_translation_pipeline.py`.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import shutil
import subprocess
import sys
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "audit" / "translation"
QUEUE = OUT / "QUEUE.json"
COMPLETED = OUT / "COMPLETED.json"
ARTIFACTS = ROOT / "corpus" / "pcode_bench" / "massive" / "run" / "artifacts"
WAVES = OUT / "waves"
PROOF_SCHEMA = "money-mass-wave-proofs/v1"
MANIFEST_SCHEMA = "money-mass-wave-manifest/v1"
COMPLETED_SCHEMA = "money-mass-completed/v1"


def now() -> str:
    return datetime.now(timezone.utc).isoformat(timespec="seconds")


def sha256_bytes(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def sha256_file(path: Path) -> str:
    return sha256_bytes(path.read_bytes())


def rel(path: Path) -> str:
    return path.relative_to(ROOT).as_posix()


def run(command: list[str], cwd: Path, stdout_path: Path, stderr_path: Path) -> int:
    with stdout_path.open("wb") as out, stderr_path.open("wb") as err:
        result = subprocess.run(command, cwd=cwd, stdout=out, stderr=err, check=False)
    return result.returncode


def function_bodies(path: Path) -> dict[str, bytes]:
    lines = path.read_bytes().splitlines(keepends=True)
    result: dict[str, bytes] = {}
    index = 0
    while index < len(lines):
        line = lines[index]
        prefix = b"pub fn "
        if not line.startswith(prefix):
            index += 1
            continue
        end = line.find(b"(", len(prefix))
        if end < 0:
            index += 1
            continue
        name = line[len(prefix):end].decode("ascii")
        start = index
        index += 1
        while index < len(lines) and lines[index].rstrip(b"\r\n") != b"}":
            index += 1
        if index >= len(lines):
            raise SystemExit(f"funzione senza chiusura: {name}")
        result[name] = b"".join(lines[start:index + 1])
        index += 1
    return result


def write_dispatcher(path: Path, rows: list[dict], package: str) -> None:
    lines = [
        f"use {package}::{{generated, runtime}};",
        "",
        "fn main() {",
        "    let entries: &[(&str, fn(&mut runtime::State) -> runtime::Result<()>)] = &[",
    ]
    for row in rows:
        lines.append(f'        ("{row["key"]}", generated::fn_{row["address"]}),')
    lines.extend([
        "    ];",
        '    println!("entries={}", entries.len());',
        f"    let mut state = runtime::State::new({package}::CONST_SPACE, 1 << 20);",
        "    let first = entries[0];",
        "    let result = (first.1)(&mut state);",
        '    println!("first={} result_ok={}", first.0, result.is_ok());',
        "}",
    ])
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")


def write_crate(wave_dir: Path, batch: str, rows: list[dict], package: str) -> None:
    source = ARTIFACTS / batch
    src = wave_dir / "src"
    bin_dir = src / "bin"
    src.mkdir(parents=True, exist_ok=True)
    bin_dir.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(source / "runtime.rs", src / "runtime.rs")
    shutil.copyfile(source / "generated.rs", src / "generated.rs")
    (wave_dir / "Cargo.toml").write_text(
        "[package]\n"
        f"name = \"{package}\"\n"
        "version = \"0.1.0\"\n"
        "edition = \"2021\"\n\n"
        "[lib]\n"
        "path = \"src/lib.rs\"\n\n"
        "[[bin]]\n"
        "name = \"dispatcher\"\n"
        "path = \"src/bin/dispatcher.rs\"\n\n"
        "[profile.dev]\n"
        "debug = false\n",
        encoding="utf-8",
    )
    (src / "lib.rs").write_text(
        "pub const CONST_SPACE: u32 = 48;\n"
        "pub const REG_SPACE: u32 = 548;\n"
        "pub const RAM_SPACE: u32 = 417;\n\n"
        "pub mod runtime;\n"
        "pub mod generated;\n",
        encoding="utf-8",
    )
    write_dispatcher(bin_dir / "dispatcher.rs", rows, package)


def build_and_run(wave_dir: Path) -> dict:
    manifest = wave_dir / "Cargo.toml"
    compile_stdout = wave_dir / "COMPILE.stdout.log"
    compile_stderr = wave_dir / "COMPILE.stderr.log"
    compile_command = [
        "cargo", "build", "--manifest-path", str(manifest), "--bin", "dispatcher", "--offline",
    ]
    compile_exit = run(compile_command, ROOT, compile_stdout, compile_stderr)
    binary = wave_dir / "target" / "debug" / "dispatcher.exe"
    if compile_exit != 0 or not binary.is_file():
        return {
            "command": compile_command,
            "exit_code": compile_exit,
            "stdout": rel(compile_stdout),
            "stderr": rel(compile_stderr),
            "stdout_sha256": sha256_file(compile_stdout),
            "stderr_sha256": sha256_file(compile_stderr),
            "binary": rel(binary) if binary.is_file() else None,
            "binary_sha256": sha256_file(binary) if binary.is_file() else None,
            "dispatcher": None,
        }
    run_stdout = wave_dir / "DISPATCHER.stdout.log"
    run_stderr = wave_dir / "DISPATCHER.stderr.log"
    run_command = [str(binary)]
    run_exit = run(run_command, ROOT, run_stdout, run_stderr)
    return {
        "command": compile_command,
        "exit_code": compile_exit,
        "stdout": rel(compile_stdout),
        "stderr": rel(compile_stderr),
        "stdout_sha256": sha256_file(compile_stdout),
        "stderr_sha256": sha256_file(compile_stderr),
        "binary": rel(binary),
        "binary_sha256": sha256_file(binary),
        "dispatcher": {
            "command": run_command,
            "exit_code": run_exit,
            "stdout": rel(run_stdout),
            "stderr": rel(run_stderr),
            "stdout_sha256": sha256_file(run_stdout),
            "stderr_sha256": sha256_file(run_stderr),
            "stdout_text": run_stdout.read_text(encoding="utf-8", errors="replace").strip(),
        },
    }


def load_completed() -> dict:
    if COMPLETED.is_file():
        data = json.loads(COMPLETED.read_text(encoding="utf-8"))
        if data.get("schema") == COMPLETED_SCHEMA:
            return data
    return {
        "schema": COMPLETED_SCHEMA,
        "generated": now(),
        "totals": {"completed": 0, "waves": 0},
        "waves": [],
        "functions": {},
    }


def execute(wave: int, batch: str, update_completed: bool = True) -> int:
    queue = json.loads(QUEUE.read_text(encoding="utf-8"))
    if queue.get("schema") != "money-mass-translation-queue/v1":
        raise SystemExit("coda assente o schema errato: eseguire `queue`")
    completed = load_completed()
    done = set(completed.get("functions", {}))
    queue_rows = [row for row in queue.get("rows", []) if row.get("key") not in done]
    batch_rows = sorted(
        [row for row in queue_rows if row.get("batch") == batch],
        key=lambda row: row["address"],
    )
    if len(batch_rows) != 500:
        raise SystemExit(f"{batch}: {len(batch_rows)} funzioni in coda, attese 500")
    if any(row.get("pcode") != "COMPILES" for row in batch_rows):
        raise SystemExit(f"{batch}: contiene funzioni non compilabili")
    source_generated = ARTIFACTS / batch / "generated.rs"
    source_runtime = ARTIFACTS / batch / "runtime.rs"
    bodies = function_bodies(source_generated)
    expected = {f"fn_{row['address']}" for row in batch_rows}
    missing = sorted(expected - set(bodies))
    if missing:
        raise SystemExit(f"{batch}: funzioni mancanti nel generated.rs: {missing[:5]}")
    wave_dir = WAVES / f"wave_{wave:04d}"
    wave_dir.mkdir(parents=True, exist_ok=True)
    package = f"mass_wave_{wave:04d}"
    write_crate(wave_dir, batch, batch_rows, package)
    evidence = build_and_run(wave_dir)
    if evidence["exit_code"] != 0 or evidence.get("dispatcher") is None:
        (wave_dir / "MANIFEST.json").write_text(
            json.dumps({
                "schema": MANIFEST_SCHEMA,
                "wave": wave,
                "batch": batch,
                "status": "FAILED",
                "compile": evidence,
                "selected": len(batch_rows),
                "compiled": 0,
            }, ensure_ascii=False, indent=2) + "\n",
            encoding="utf-8",
        )
        print(json.dumps({"status": "FAILED", "batch": batch, "exit": evidence["exit_code"]}, ensure_ascii=False))
        return 1
    if evidence["dispatcher"]["exit_code"] != 0:
        raise SystemExit(f"dispatcher non eseguito: {evidence['dispatcher']}")
    copied_generated = wave_dir / "src" / "generated.rs"
    copied_runtime = wave_dir / "src" / "runtime.rs"
    generated_sha = sha256_file(copied_generated)
    runtime_sha = sha256_file(copied_runtime)
    if generated_sha != sha256_file(source_generated):
        raise SystemExit("generated.rs copiato diverso dall'artefatto")
    if runtime_sha != sha256_file(source_runtime):
        raise SystemExit("runtime.rs copiato diverso dall'artefatto")
    source_path = rel(copied_generated)
    source_file_sha = sha256_file(copied_generated)
    proofs = []
    for row in batch_rows:
        symbol = f"fn_{row['address']}"
        body = bodies[symbol]
        proofs.append({
            "key": row["key"],
            "module": row["module"],
            "address": row["address"],
            "batch": batch,
            "symbol": f"generated::{symbol}",
            "source_path": source_path,
            "source_sha256": sha256_bytes(body),
            "source_file_sha256": source_file_sha,
            "source_lifecycle": "TRANSPILED",
            "lifecycle": "COMPILES",
            "proof_level": "compile-only",
            "equivalence": "not_claimed",
            "integration": "not_in_product",
            "oracle": "not_run",
            "compile_command": " ".join(evidence["command"]),
            "compile_exit_code": evidence["exit_code"],
            "compile_log_sha256": evidence["stderr_sha256"],
            "binary_sha256": evidence["binary_sha256"],
            "wave": wave,
        })
    skipped = [
        {
            "key": row["key"],
            "batch": row["batch"],
            "pcode": row["pcode"],
            "reason": "P-Code ha opcode non supportati: nessuna forma dimostrata",
        }
        for row in queue_rows
        if row.get("pcode") == "UNSUPPORTED"
    ]
    queue_before = len(queue_rows)
    queue_after = queue_before - len(proofs)
    proofs_path = wave_dir / "PROOFS.json"
    proofs_data = {
        "schema": PROOF_SCHEMA,
        "wave": wave,
        "batch": batch,
        "generated": now(),
        "compile": evidence,
        "totals": {
            "selected": len(proofs),
            "compiled": len(proofs),
            "failed": 0,
            "skipped": len(skipped),
        },
        "functions": proofs,
    }
    proofs_path.write_text(json.dumps(proofs_data, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    skipped_path = wave_dir / "SKIPPED.json"
    skipped_data = {
        "schema": "money-mass-wave-skipped/v1",
        "wave": wave,
        "generated": now(),
        "reason_counts": {
            "unsupported_opcode": len(skipped),
            "not_selected_this_wave": queue_before - len(proofs) - len(skipped),
        },
        "functions": skipped,
    }
    skipped_path.write_text(json.dumps(skipped_data, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    manifest = {
        "schema": MANIFEST_SCHEMA,
        "wave": wave,
        "batch": batch,
        "generated": now(),
        "status": "COMPILES",
        "queue_before": queue_before,
        "queue_after": queue_after,
        "selected": len(proofs),
        "compiled": len(proofs),
        "failed": 0,
        "skipped": len(skipped),
        "not_selected_this_wave": queue_before - len(proofs) - len(skipped),
        "source": {
            "artifact_generated": rel(source_generated),
            "artifact_runtime": rel(source_runtime),
            "generated_sha256": generated_sha,
            "runtime_sha256": runtime_sha,
        },
        "compile": evidence,
        "proofs": rel(proofs_path),
        "skipped_file": rel(skipped_path),
        "proofs_sha256": sha256_file(proofs_path),
    }
    (wave_dir / "MANIFEST.json").write_text(
        json.dumps(manifest, ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
    )
    if update_completed:
        completed.setdefault("waves", []).append({
            "wave": wave,
            "batch": batch,
            "proofs": rel(proofs_path),
            "proofs_sha256": manifest["proofs_sha256"],
            "compiled": len(proofs),
        })
        for proof in proofs:
            completed.setdefault("functions", {})[proof["key"]] = {
                "wave": wave,
                "batch": batch,
                "lifecycle": "COMPILES",
                "proof": rel(proofs_path),
                "source_sha256": proof["source_sha256"],
                "integration": "not_in_product",
            }
        completed["generated"] = now()
        completed["totals"] = {
            "completed": len(completed["functions"]),
            "waves": len(completed["waves"]),
        }
        COMPLETED.write_text(json.dumps(completed, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({
        "status": "COMPILES",
        "wave": wave,
        "batch": batch,
        "selected": len(proofs),
        "compiled": len(proofs),
        "skipped": len(skipped),
        "queue_before": queue_before,
        "queue_after": queue_after,
        "binary": evidence["binary"],
        "dispatcher_exit": evidence["dispatcher"]["exit_code"],
        "dispatcher_stdout": evidence["dispatcher"]["stdout_text"],
    }, ensure_ascii=False, indent=2))
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--wave", type=int, default=1)
    parser.add_argument("--batch", default="batch_mnyutil_0002.raw")
    parser.add_argument("--no-completed", action="store_true",
                        help="non aggiornare COMPLETED.json (per esecuzione parallela)")
    args = parser.parse_args()
    return execute(args.wave, args.batch, update_completed=not args.no_completed)


if __name__ == "__main__":
    raise SystemExit(main())
