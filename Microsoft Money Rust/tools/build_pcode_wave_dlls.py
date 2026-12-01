#!/usr/bin/env python3
"""Costruisce una DLL per ogni batch P-Code usando il suo rlib precompilato.

Ogni DLL contiene un wrapper C ABI che chiama `pcode_bench::generated::lookup`
del batch e registra tutti gli indirizzi del ledger. Non ricompila i 20 milioni
di righe: collega il `libpcode_bench.rlib` già prodotto dal batch.

Uso:
    python tools/build_pcode_wave_dlls.py --workers 6
    python tools/build_pcode_wave_dlls.py --workers 6 --force
"""
from __future__ import annotations

import argparse
import hashlib
import json
import re
import subprocess
import time
from concurrent.futures import ThreadPoolExecutor, as_completed
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LEDGER = ROOT / "BATCH_LEDGER.json"
ARTIFACTS = ROOT / "corpus" / "pcode_bench" / "massive" / "run" / "artifacts"
OUT = ROOT / "pcode_waves"
SRC = OUT / "src"
LOGS = OUT / "logs"
MANIFEST = OUT / "PCODE_WAVES.json"


def now() -> str:
    return datetime.now(timezone.utc).isoformat(timespec="seconds")


def sha(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for block in iter(lambda: handle.read(1 << 20), b""):
            digest.update(block)
    return digest.hexdigest()


def safe_name(batch: str) -> str:
    return re.sub(r"[^A-Za-z0-9_]+", "_", batch.removesuffix(".raw"))


def wrapper_source(batch: str, addresses: list[str]) -> str:
    values = ", ".join(f"0x{a}u64" for a in addresses)
    return f'''//! Wrapper C ABI del batch `{batch}`.
//! Generato da tools/build_pcode_wave_dlls.py; non modificare a mano.
extern crate pcode_bench;

use pcode_bench::runtime::{{PcodeError, State}};
use std::panic::{{catch_unwind, AssertUnwindSafe}};

pub type RunFn = unsafe extern "C" fn(u64, *mut u8, usize) -> i32;
pub type RegisterFn = unsafe extern "C" fn(u64, RunFn);

fn error_code(error: PcodeError) -> i32 {{
    match error {{
        PcodeError::Unsupported(_) => 10,
        PcodeError::BadBlock(_) => 11,
        PcodeError::WriteConst => 12,
        PcodeError::OutOfBounds => 13,
        PcodeError::DivideByZero => 14,
        PcodeError::UnresolvedTarget(_) => 15,
        PcodeError::CallDepthExceeded => 16,
        PcodeError::BadFloatSize(_) => 17,
    }}
}}

#[no_mangle]
pub unsafe extern "C" fn pcode_wave_run(addr: u64, mem: *mut u8, len: usize) -> i32 {{
    let result = catch_unwind(AssertUnwindSafe(|| {{
        let Some(function) = pcode_bench::generated::lookup(addr) else {{
            return 20;
        }};
        let mut state = State::new(pcode_bench::CONST_SPACE, len);
        if len > 0 && !mem.is_null() {{
            state.mem.copy_from_slice(std::slice::from_raw_parts(mem, len));
        }}
        let result = function(&mut state);
        if len > 0 && !mem.is_null() {{
            std::slice::from_raw_parts_mut(mem, len).copy_from_slice(&state.mem);
        }}
        match result {{
            Ok(()) => 0,
            Err(error) => error_code(error),
        }}
    }}));
    result.unwrap_or(99)
}}

#[no_mangle]
pub unsafe extern "C" fn pcode_wave_register(cb: RegisterFn) {{
    const ADDRESSES: &[u64] = &[{values}];
    for address in ADDRESSES {{
        cb(*address, pcode_wave_run);
    }}
}}
'''


def build_one(batch: dict, force: bool) -> dict:
    name = safe_name(batch["batch"])
    rlib = ARTIFACTS / batch["batch"] / "libpcode_bench.rlib"
    dll = OUT / f"pcode_{name}.dll"
    source = SRC / f"pcode_{name}.rs"
    log = LOGS / f"pcode_{name}.log"
    record = {
        "batch": batch["batch"],
        "module": batch["module"],
        "addresses": len(batch["addresses"]),
        "rlib": rlib.relative_to(ROOT).as_posix(),
        "dll": dll.relative_to(ROOT).as_posix(),
        "source": source.relative_to(ROOT).as_posix(),
        "status": "PENDING",
    }
    if not rlib.is_file():
        record["status"] = "FAILED"
        record["error"] = "rlib assente"
        return record
    if dll.is_file() and not force:
        record["status"] = "EXISTS"
        record["dll_sha256"] = sha(dll)
        record["dll_bytes"] = dll.stat().st_size
        return record
    source.write_text(wrapper_source(batch["batch"], batch["addresses"]), encoding="utf-8")
    command = [
        "rustc",
        "--edition", "2021",
        "--crate-type", "cdylib",
        "--crate-name", f"pcode_{name}",
        "-A", "warnings",
        str(source),
        "--extern", f"pcode_bench={rlib}",
        "-o", str(dll),
    ]
    started = time.time()
    with log.open("wb") as handle:
        try:
            result = subprocess.run(
                command, cwd=ROOT, stdout=handle, stderr=subprocess.STDOUT, timeout=900, check=False
            )
            code = result.returncode
        except subprocess.TimeoutExpired:
            code = 124
    record["seconds"] = round(time.time() - started, 2)
    record["exit_code"] = code
    record["log"] = log.relative_to(ROOT).as_posix()
    if code == 0 and dll.is_file():
        record["status"] = "BUILT"
        record["dll_sha256"] = sha(dll)
        record["dll_bytes"] = dll.stat().st_size
    else:
        record["status"] = "FAILED"
        record["error"] = f"rustc exit {code}"
    return record


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--workers", type=int, default=6)
    parser.add_argument("--force", action="store_true")
    args = parser.parse_args()
    OUT.mkdir(parents=True, exist_ok=True)
    SRC.mkdir(parents=True, exist_ok=True)
    LOGS.mkdir(parents=True, exist_ok=True)
    ledger = json.loads(LEDGER.read_text(encoding="utf-8"))
    batches = ledger.get("batches", [])
    if len(batches) != 314:
        raise SystemExit(f"ledger: {len(batches)} batch")
    records = []
    with ThreadPoolExecutor(max_workers=args.workers) as pool:
        futures = {pool.submit(build_one, batch, args.force): batch for batch in batches}
        for index, future in enumerate(as_completed(futures), 1):
            record = future.result()
            records.append(record)
            print(
                f"[{index:03d}/314] {record['status']:7s} {record['batch']} "
                f"{record.get('dll_bytes', 0)} byte",
                flush=True,
            )
    records.sort(key=lambda item: item["batch"])
    built = [record for record in records if record["status"] in ("BUILT", "EXISTS")]
    total_bytes = sum(record.get("dll_bytes", 0) for record in built)
    data = {
        "schema": "money-pcode-wave-dlls/v1",
        "generated": now(),
        "workers": args.workers,
        "totals": {
            "batches": len(records),
            "built": len(built),
            "failed": len(records) - len(built),
            "addresses_registered": sum(record["addresses"] for record in built),
            "dll_bytes": total_bytes,
        },
        "records": records,
    }
    MANIFEST.write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(data["totals"], ensure_ascii=False, indent=2))
    return 0 if data["totals"]["failed"] == 0 else 1


if __name__ == "__main__":
    raise SystemExit(main())
