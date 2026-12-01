#!/usr/bin/env python3
"""Registra prove per-batch delle funzioni servite dalle DLL P-Code.

Le 13 ondate storiche hanno già `PROOFS.json` con il corpo Rust copiato e
compilato. Le altre funzioni compilate sono servite dal registry dinamico del
prodotto tramite le DLL in `pcode_waves/`; per esse la prova è:
  - hash del `generated.rs` originale del batch;
  - hash del corpo della funzione originale;
  - hash della DLL che la collega e la registra;
  - `COMPILES` + `linked_in_crate`, `equivalence: not_claimed`, `oracle: not_run`.

Non copia nessun `generated.rs` dentro `src/translated`.
"""
from __future__ import annotations

import hashlib
import json
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "audit" / "translation"
CATALOG = OUT / "PCODE_CATALOG.json"
COMPLETED = OUT / "COMPLETED.json"
WAVE_MANIFEST = ROOT / "pcode_waves" / "PCODE_WAVES.json"
PROOFS = OUT / "pcode_registry_proofs"
ARTIFACTS = ROOT / "corpus" / "pcode_bench" / "massive" / "run" / "artifacts"
LOADER = ROOT / "src" / "translated" / "pcode_dynamic.rs"
PROOF_SCHEMA = "money-pcode-registry-proofs/v1"
COMPLETED_SCHEMA = "money-mass-completed/v1"


def now() -> str:
    return datetime.now(timezone.utc).isoformat(timespec="seconds")


def sha_bytes(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def sha_file(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for block in iter(lambda: handle.read(1 << 20), b""):
            digest.update(block)
    return digest.hexdigest()


def rel(path: Path) -> str:
    return path.relative_to(ROOT).as_posix()


def bodies(path: Path) -> dict[str, bytes]:
    lines = path.read_bytes().splitlines(keepends=True)
    result: dict[str, bytes] = {}
    index = 0
    while index < len(lines):
        line = lines[index]
        if not line.startswith(b"pub fn "):
            index += 1
            continue
        end = line.find(b"(", 7)
        if end < 0:
            index += 1
            continue
        name = line[7:end].decode("ascii")
        start = index
        index += 1
        while index < len(lines) and lines[index].rstrip(b"\r\n") != b"}":
            index += 1
        if index >= len(lines):
            raise SystemExit(f"funzione senza chiusura: {name}")
        result[name] = b"".join(lines[start:index + 1])
        index += 1
    return result


def main() -> int:
    catalog = json.loads(CATALOG.read_text(encoding="utf-8"))
    completed = json.loads(COMPLETED.read_text(encoding="utf-8"))
    if completed.get("schema") != COMPLETED_SCHEMA:
        raise SystemExit("COMPLETED.json schema errato")
    wave_manifest = json.loads(WAVE_MANIFEST.read_text(encoding="utf-8"))
    by_batch: dict[str, list[dict]] = {}
    for row in catalog.get("functions", []):
        if row.get("status") == "COMPILES":
            by_batch.setdefault(row["batch"], []).append(row)
    dlls = {record["batch"]: record for record in wave_manifest.get("records", [])}
    done = completed.setdefault("functions", {})
    waves = completed.setdefault("waves", [])
    existing_batches = {wave["batch"] for wave in waves}
    loader_sha = sha_file(LOADER)
    next_wave = max((int(wave.get("wave", 0)) for wave in waves), default=0) + 1
    new_keys = 0
    new_batches = 0
    for batch in sorted(by_batch):
        rows = [row for row in by_batch[batch] if row["key"] not in done]
        if not rows:
            continue
        if batch in existing_batches:
            # Un'ondata storica può avere più di 500 funzioni: completa il batch
            # con una prova dinamica separata, senza toccare la prova esistente.
            pass
        dll = dlls.get(batch)
        if not dll or dll.get("status") not in ("BUILT", "EXISTS"):
            raise SystemExit(f"{batch}: DLL assente dal manifest")
        generated = ARTIFACTS / batch / "generated.rs"
        body_map = bodies(generated)
        source_sha = sha_file(generated)
        proof_records = []
        wave_number = next_wave + new_batches
        proof_path = PROOFS / f"{batch}.PROOFS.json"
        for row in sorted(rows, key=lambda item: item["address"]):
            symbol = f"fn_{row['address']}"
            body = body_map.get(symbol)
            if body is None:
                raise SystemExit(f"{batch}: corpo assente per {symbol}")
            proof = {
                "key": row["key"],
                "module": row["module"],
                "address": row["address"],
                "batch": batch,
                "symbol": f"generated::{symbol}",
                "source_path": rel(generated),
                "source_sha256": sha_bytes(body),
                "source_file_sha256": source_sha,
                "source_lifecycle": "TRANSPILED",
                "lifecycle": "COMPILES",
                "proof_level": "compile-only+registry-linked",
                "equivalence": "not_claimed",
                "integration": "linked_in_crate",
                "oracle": "not_run",
                "wave": wave_number,
                "product_module": "translated::pcode_dynamic",
                "product_source": rel(LOADER),
                "product_source_sha256": loader_sha,
                "product_artifact": dll["dll"],
                "product_artifact_sha256": dll["dll_sha256"],
            }
            proof_records.append(proof)
            done[row["key"]] = {
                "batch": batch,
                "address": row["address"],
                "proof": rel(proof_path),
                "lifecycle": "COMPILES",
                "integration": "linked_in_crate",
                "equivalence": "not_claimed",
                "oracle": "not_run",
                "product_module": "translated::pcode_dynamic",
                "product_artifact": dll["dll"],
            }
            new_keys += 1
        proof_data = {
            "schema": PROOF_SCHEMA,
            "generated": now(),
            "wave": wave_number,
            "batch": batch,
            "registry": {
                "dll": dll["dll"],
                "dll_sha256": dll["dll_sha256"],
                "dll_bytes": dll["dll_bytes"],
                "loader": rel(LOADER),
                "loader_sha256": loader_sha,
            },
            "totals": {"compiled": len(proof_records), "failed": 0},
            "functions": proof_records,
        }
        PROOFS.mkdir(parents=True, exist_ok=True)
        proof_path.write_text(json.dumps(proof_data, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
        waves.append({
            "wave": wave_number,
            "batch": batch,
            "proofs": rel(proof_path),
            "proofs_sha256": sha_file(proof_path),
            "compiled": len(proof_records),
            "integration": "linked_in_crate",
        })
        new_batches += 1
    completed["generated"] = now()
    completed["totals"] = {"completed": len(done), "waves": len(waves)}
    completed["integration"] = {
        "linked_in_crate": len(done),
        "lifecycle": "COMPILES",
        "equivalence": "not_claimed",
        "oracle": "not_run",
    }
    completed["registry"] = {
        "manifest": rel(WAVE_MANIFEST),
        "libraries": len(dlls),
        "addresses_registered": sum(int(record.get("addresses", 0)) for record in dlls.values()),
        "dynamic_module": "translated::pcode_dynamic",
        "coverage_expected": 130_551,
    }
    COMPLETED.write_text(json.dumps(completed, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({
        "completed": len(done),
        "waves": len(waves),
        "new_keys": new_keys,
        "new_batches": new_batches,
    }, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
