#!/usr/bin/env python3
"""Pipeline massiva per le traduzioni P-Code e la coda semantica.

Il progetto ha già 314 artefatti compilati (`corpus/pcode_bench/massive/run/
artifacts/<batch>/`) con una funzione Rust per funzione del corpus. Questo
strumento non li considera equivalenti al prodotto: li cataloga come
`COMPILES`/`UNSUPPORTED`, conserva l'hash delle prove e costruisce la coda
delle funzioni che richiedono ancora una traduzione semantica.

Uso:
    python tools/mass_translation_pipeline.py catalog
    python tools/mass_translation_pipeline.py catalog --no-hashes
    python tools/mass_translation_pipeline.py queue
    python tools/mass_translation_pipeline.py status
    python tools/mass_translation_pipeline.py verify

Regole:
  - una funzione è `COMPILES` solo se il batch ha `generated.rs`, `lib.rs`,
    `runtime.rs`, `gen_report.json` e `libpcode_bench.rlib`, e il corpo non
    contiene `PcodeError::Unsupported`;
  - una funzione `UNSUPPORTED` resta in coda e non viene contata come tradotta;
  - `COMPILES` non significa `EQUIVALENT` né `INTEGRATED`: il catalogo espone
    esplicitamente `integration: "not_in_product"`;
  - nessun file del crate, del ledger o della copertura viene modificato da
    questo strumento.

Il catalogo è scritto in `audit/translation/` per non alterare gli snapshot
immutabili della Fase 0 in `audit/phase0/`.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import re
import sys
from collections import Counter, defaultdict
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MASSIVE = ROOT / "corpus" / "pcode_bench" / "massive"
ARTIFACTS = MASSIVE / "run" / "artifacts"
LEDGER = ROOT / "BATCH_LEDGER.json"
MANIFEST = MASSIVE / "batches" / "manifest.json"
OVERRIDES = ROOT / "tools" / "functions_overrides.json"
PHASE0_CALLGRAPH = ROOT / "audit" / "phase0" / "v1" / "callgraph.json"
OUT = ROOT / "audit" / "translation"
CATALOG = OUT / "PCODE_CATALOG.json"
CATALOG_MD = OUT / "PCODE_CATALOG.md"
QUEUE = OUT / "QUEUE.json"
QUEUE_MD = OUT / "QUEUE.md"
PLAN = OUT / "WAVE_PLAN.json"
PLAN_MD = OUT / "WAVE_PLAN.md"
COMPLETED = OUT / "COMPLETED.json"
WAVES = OUT / "waves"
HASH_CACHE = OUT / "HASH_CACHE.json"
SCHEMA = "money-mass-translation-catalog/v1"
QUEUE_SCHEMA = "money-mass-translation-queue/v1"
PLAN_SCHEMA = "money-mass-translation-plan/v1"
FUNCTION_RE = re.compile(rb"^pub fn (fn_[0-9a-f]{8})\(", re.MULTILINE)
ADDRESS_RE = re.compile(r"^[0-9a-fA-F]{8}$")


def now() -> str:
    return datetime.now(timezone.utc).isoformat(timespec="seconds")


def read_json(path: Path, default=None):
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return {} if default is None else default


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for block in iter(lambda: handle.read(1 << 20), b""):
            digest.update(block)
    return digest.hexdigest()


def rel(path: Path) -> str:
    return path.relative_to(ROOT).as_posix()


def sha256_cached(path: Path, cache: dict) -> str:
    """Hash verificato tramite cache path+size+mtime; se cambia, ricalcola."""
    stat = path.stat()
    key = f"{rel(path)}|{stat.st_size}|{stat.st_mtime_ns}"
    if key in cache:
        return cache[key]
    value = sha256(path)
    cache[key] = value
    return value


def normalize(address: str) -> str:
    value = str(address).lower()
    return value.zfill(8) if re.fullmatch(r"[0-9a-f]{1,8}", value) else value


def batch_stem(name: str) -> str:
    return Path(name).stem


def batch_addresses(ledger: dict) -> dict[str, list[str]]:
    result: dict[str, list[str]] = {}
    for batch in ledger.get("batches", []):
        result[batch["batch"]] = [normalize(a) for a in batch.get("addresses", [])]
    return result


def scan_generated(path: Path) -> tuple[list[str], set[str]]:
    """Restituisce (funzioni, funzioni con Unsupported) senza caricare 1,4 GB."""
    names: list[str] = []
    unsupported: set[str] = set()
    current: str | None = None
    with path.open("rb") as handle:
        for line in handle:
            match = FUNCTION_RE.match(line)
            if match:
                current = match.group(1).decode("ascii")
                names.append(current)
                continue
            if current and b"PcodeError::Unsupported" in line:
                unsupported.add(current)
    return names, unsupported


def function_sha256(path: Path, name: str) -> str | None:
    lines = path.read_bytes().splitlines(keepends=True)
    prefix = f"pub fn {name}(".encode("ascii")
    index = 0
    while index < len(lines):
        if lines[index].startswith(prefix):
            start = index
            index += 1
            while index < len(lines) and lines[index].rstrip(b"\r\n") != b"}":
                index += 1
            if index >= len(lines):
                return None
            return hashlib.sha256(b"".join(lines[start:index + 1])).hexdigest()
        index += 1
    return None


def function_hashes(path: Path) -> dict[str, str]:
    """Hash di tutti i corpi di un file, con una sola scansione del file."""
    lines = path.read_bytes().splitlines(keepends=True)
    result: dict[str, str] = {}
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
            return result
        result[name] = hashlib.sha256(b"".join(lines[start:index + 1])).hexdigest()
        index += 1
    return result


def artifact_record(batch: str, module: str, addresses: list[str], hashes: bool) -> dict:
    folder = ARTIFACTS / batch
    generated = folder / "generated.rs"
    report_path = folder / "gen_report.json"
    rlib = folder / "libpcode_bench.rlib"
    runtime = folder / "runtime.rs"
    lib = folder / "lib.rs"
    errors: list[str] = []
    for path in (generated, report_path, rlib, runtime, lib):
        if not path.is_file():
            errors.append(f"assente: {rel(path)}")
    report = read_json(report_path, {})
    names: list[str] = []
    unsupported: set[str] = set()
    if generated.is_file():
        names, unsupported = scan_generated(generated)
    generated_addresses = [name.removeprefix("fn_") for name in names]
    expected = set(addresses)
    found = set(generated_addresses)
    missing = sorted(expected - found)
    extra = sorted(found - expected)
    if missing:
        errors.append(f"{len(missing)} indirizzi senza funzione generata")
    if extra:
        errors.append(f"{len(extra)} funzioni generate fuori dal ledger")
    if len(names) != len(expected):
        errors.append(f"funzioni generate {len(names)}, attese {len(expected)}")
    if int(report.get("functions", -1)) != len(expected):
        errors.append(f"report functions {report.get('functions')}, attese {len(expected)}")
    if int(report.get("unsupported_functions", -1)) != len(unsupported):
        errors.append(
            f"report unsupported {report.get('unsupported_functions')}, "
            f"scansione {len(unsupported)}"
        )
    proof = {
        "generated": rel(generated),
        "lib": rel(lib),
        "runtime": rel(runtime),
        "rlib": rel(rlib),
        "report": rel(report_path),
        "generated_bytes": generated.stat().st_size if generated.is_file() else None,
        "rlib_bytes": rlib.stat().st_size if rlib.is_file() else None,
    }
    if hashes:
        for key, path in (
            ("generated_sha256", generated),
            ("rlib_sha256", rlib),
            ("report_sha256", report_path),
        ):
            proof[key] = sha256(path) if path.is_file() else None
    return {
        "batch": batch,
        "module": module,
        "functions": len(expected),
        "compiles": len(expected) - len(unsupported),
        "unsupported": len(unsupported),
        "unsupported_functions": sorted(unsupported),
        "generated_functions": names,
        "proof": proof,
        "errors": errors,
    }


def catalog(hashes: bool = True) -> dict:
    ledger = read_json(LEDGER)
    manifest = read_json(MANIFEST)
    batches = ledger.get("batches", [])
    expected_batches = {batch_stem(item["batch"]) for item in manifest.get("items", [])}
    actual_batches = {batch.get("batch") for batch in batches}
    entries: list[dict] = []
    errors: list[str] = []
    if len(batches) != 314:
        errors.append(f"ledger: {len(batches)} batch, attesi 314")
    if len(expected_batches) != 314:
        errors.append(f"manifest: {len(expected_batches)} batch, attesi 314")
    if expected_batches != actual_batches:
        errors.append("manifest e ledger hanno batch diversi")
    for batch in sorted(batches, key=lambda item: item["batch"]):
        record = artifact_record(
            batch["batch"],
            batch["module"],
            [normalize(a) for a in batch.get("addresses", [])],
            hashes,
        )
        entries.append(record)
        errors.extend(f"{batch['batch']}: {message}" for message in record["errors"])

    completed = read_json(COMPLETED)
    linked = {
        key: record for key, record in completed.get("functions", {}).items()
        if record.get("integration") == "linked_in_crate"
    }
    functions = []
    seen: set[str] = set()
    by_module: dict[str, dict[str, int]] = defaultdict(lambda: {"functions": 0, "compiles": 0, "unsupported": 0, "linked": 0})
    for entry in entries:
        module = entry["module"]
        by_module[module]["functions"] += entry["functions"]
        by_module[module]["compiles"] += entry["compiles"]
        by_module[module]["unsupported"] += entry["unsupported"]
        unsupported = set(entry["unsupported_functions"])
        for name in entry["generated_functions"]:
            address = name.removeprefix("fn_")
            key = f"{module}:{address}"
            if key in seen:
                errors.append(f"chiave duplicata: {key}")
                continue
            seen.add(key)
            function_unsupported = name in unsupported
            linked_record = linked.get(key)
            if linked_record:
                by_module[module]["linked"] += 1
            functions.append({
                "key": key,
                "module": module,
                "address": address,
                "batch": entry["batch"],
                "status": "UNSUPPORTED" if function_unsupported else "COMPILES",
                "proof": entry["proof"]["generated"],
                "integration": "linked_in_crate" if linked_record else "not_in_product",
                "product_module": linked_record.get("product_module") if linked_record else None,
            })

    total = len(functions)
    compiles = sum(1 for item in functions if item["status"] == "COMPILES")
    unsupported = total - compiles
    report_supported = sum(
        int(read_json(ARTIFACTS / entry["batch"] / "gen_report.json", {}).get("fully_supported_functions", 0))
        for entry in entries
    )
    report_unsupported = sum(
        int(read_json(ARTIFACTS / entry["batch"] / "gen_report.json", {}).get("unsupported_functions", 0))
        for entry in entries
    )
    if compiles != report_supported:
        errors.append(f"compiles {compiles} != report fully_supported {report_supported}")
    if unsupported != report_unsupported:
        errors.append(f"unsupported {unsupported} != report unsupported {report_unsupported}")
    data = {
        "schema": SCHEMA,
        "generated": now(),
        "source": {
            "ledger": rel(LEDGER),
            "ledger_sha256": sha256(LEDGER) if hashes else None,
            "manifest": rel(MANIFEST),
            "manifest_sha256": sha256(MANIFEST) if hashes else None,
            "hashes": hashes,
        },
        "totals": {
            "batches": len(entries),
            "functions": total,
            "compiles": compiles,
            "unsupported": unsupported,
            "linked_in_crate": len(linked),
            "integration_not_in_product": total - len(linked),
        },
        "modules": dict(sorted(by_module.items())),
        "batches": entries,
        "functions": functions,
        "errors": errors,
        "status": "VERIFIED" if not errors else "BLOCKED",
    }
    return data


def write_catalog(data: dict) -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    CATALOG.write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    lines = [
        "# Catalogo massivo P-Code",
        "",
        f"Generato: `{data['generated']}` · stato: **{data['status']}**",
        "",
        "| Voce | Valore |",
        "|---|---:|",
        f"| Batch | {data['totals']['batches']} |",
        f"| Funzioni | {data['totals']['functions']} |",
        f"| `COMPILES` | {data['totals']['compiles']} |",
        f"| `UNSUPPORTED` | {data['totals']['unsupported']} |",
        f"| `linked_in_crate` | {data['totals'].get('linked_in_crate', 0)} |",
        f"| Non nel prodotto | {data['totals'].get('integration_not_in_product', 0)} |",
        "",
        "`COMPILES` significa che la funzione P-Code è stata generata e il batch",
        "ha un `libpcode_bench.rlib`; `linked_in_crate` significa che è servita dal",
        "registry dinamico `translated::pcode_dynamic` tramite la DLL del batch.",
        "Non significa equivalenza runtime né integrazione semantica. Le 78",
        "funzioni con opcode non supportati restano fuori dal prodotto: 75 sono",
        "in coda, 3 sono override accettati fuori coda.",
        "",
        "## Errori",
        "",
        "- nessuno" if not data["errors"] else "\n".join(f"- {error}" for error in data["errors"][:100]),
        "",
        "## Moduli",
        "",
        "| Modulo | Funzioni | Compiles | Unsupported |",
        "|---|---:|---:|---:|",
    ]
    for module, info in data["modules"].items():
        lines.append(
            f"| `{module}` | {info['functions']} | {info['compiles']} | {info['unsupported']} |"
        )
    CATALOG_MD.write_text("\n".join(lines) + "\n", encoding="utf-8")


def build_queue() -> dict:
    catalog_data = read_json(CATALOG)
    if catalog_data.get("schema") != SCHEMA:
        raise SystemExit("catalogo assente o schema errato: eseguire `catalog`")
    overrides = read_json(OVERRIDES)
    completed = read_json(COMPLETED)
    done = set(completed.get("functions", {}))
    graph = read_json(PHASE0_CALLGRAPH)
    reachability = graph.get("counts", {})
    roots = set(graph.get("roots", []))
    edges = graph.get("edges", {})
    known = set(roots)
    stack = list(roots)
    while stack:
        node = stack.pop()
        for target in edges.get(node, []):
            if target not in known:
                known.add(target)
                stack.append(target)
    rows = []
    by_module: dict[str, list[dict]] = defaultdict(list)
    for item in catalog_data.get("functions", []):
        if item["key"] in overrides or item["key"] in done:
            continue
        module = item["module"]
        by_module[module].append(item)
    for module, items in sorted(by_module.items()):
        for item in items:
            rows.append({
                "key": item["key"],
                "module": module,
                "address": item["address"],
                "pcode": item["status"],
                "batch": item["batch"],
                "proof": item["proof"],
                "priority": (
                    0 if item["status"] == "UNSUPPORTED"
                    else 1 if item["key"] in known
                    else 2
                ),
                "reachability": "REACHABLE_STATIC" if item["key"] in known else "REACHABILITY_UNKNOWN",
                "status": "queued",
            })
    rows.sort(key=lambda item: (item["priority"], item["module"], item["address"]))
    data = {
        "schema": QUEUE_SCHEMA,
        "generated": now(),
        "source": {"catalog": rel(CATALOG), "overrides": rel(OVERRIDES)},
        "catalog_reachability_counts": reachability,
        "totals": {
            "queued": len(rows),
            "completed": len(done),
            "unsupported_first": sum(1 for item in rows if item["pcode"] == "UNSUPPORTED"),
            "semantic_after_pcode": sum(1 for item in rows if item["pcode"] == "COMPILES"),
            "reachable_static": sum(1 for item in rows if item["reachability"] == "REACHABLE_STATIC"),
            "unsupported_reachable": sum(
                1 for item in rows
                if item["pcode"] == "UNSUPPORTED" and item["reachability"] == "REACHABLE_STATIC"
            ),
        },
        "rows": rows,
    }
    OUT.mkdir(parents=True, exist_ok=True)
    QUEUE.write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    lines = [
        "# Coda traduzione massiva",
        "",
        f"Generata: `{data['generated']}`",
        "",
        f"- funzioni in coda: **{len(rows)}**",
        f"- funzioni già completate: **{data['totals']['completed']}**",
        f"- prima le `UNSUPPORTED` P-Code: **{data['totals']['unsupported_first']}** "
        f"({data['totals']['unsupported_reachable']} raggiungibili staticamente)",
        f"- poi le funzioni P-Code compilate ma non ancora integrate: **{data['totals']['semantic_after_pcode']}** "
        f"({data['totals']['reachable_static']} raggiungibili staticamente)",
        "",
        "La coda non dichiara tradotta una funzione: assegna solo l'ordine di",
        "lavoro. La promozione richiede una traduzione semantica e una prova.",
        "",
        "## Primi 100",
        "",
        "| # | Chiave | P-Code | Batch |",
        "|---:|---|---|---|",
    ]
    for index, item in enumerate(rows[:100], 1):
        lines.append(f"| {index} | `{item['key']}` | {item['pcode']} | `{item['batch']}` |")
    QUEUE_MD.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return data


def wave_hash(wave: int, keys: list[str]) -> str:
    payload = json.dumps({"wave": wave, "keys": keys}, separators=(",", ":"), ensure_ascii=True)
    return hashlib.sha256(payload.encode("ascii")).hexdigest()


def build_plan(wave_size: int = 500) -> dict:
    if wave_size < 1:
        raise SystemExit("wave-size deve essere >= 1")
    queue = read_json(QUEUE)
    if queue.get("schema") != QUEUE_SCHEMA:
        raise SystemExit("coda assente o schema errato: eseguire `queue`")
    rows = queue.get("rows", [])
    waves = []
    for index, start in enumerate(range(0, len(rows), wave_size), 1):
        chunk = rows[start:start + wave_size]
        keys = [row["key"] for row in chunk]
        waves.append({
            "wave": index,
            "size": len(chunk),
            "sha256": wave_hash(index, keys),
            "status": "planned",
            "unsupported": sum(1 for row in chunk if row["pcode"] == "UNSUPPORTED"),
            "reachable_static": sum(1 for row in chunk if row["reachability"] == "REACHABLE_STATIC"),
            "keys": keys,
            "proof_required": [
                "corpo Rust 1:1 dal decompilato",
                "cargo check --all-targets",
                "test di layout/contratto",
            ],
            "integration": "not_in_product",
        })
    data = {
        "schema": PLAN_SCHEMA,
        "generated": now(),
        "source": {
            "queue": rel(QUEUE),
            "queue_generated": queue.get("generated"),
            "queue_sha256": sha256(QUEUE),
        },
        "wave_size": wave_size,
        "totals": {
            "waves": len(waves),
            "functions": len(rows),
            "completed": queue.get("totals", {}).get("completed", 0),
            "unsupported": sum(1 for row in rows if row["pcode"] == "UNSUPPORTED"),
            "reachable_static": sum(1 for row in rows if row["reachability"] == "REACHABLE_STATIC"),
        },
        "waves": waves,
    }
    OUT.mkdir(parents=True, exist_ok=True)
    PLAN.write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    lines = [
        "# Piano ondate traduzione massiva",
        "",
        f"Generato: `{data['generated']}` · ondate: **{len(waves)}** · "
        f"funzioni: **{len(rows)}** · completate: **{queue.get('totals', {}).get('completed', 0)}** · "
        f"dimensione: **{wave_size}**",
        "",
        "Ogni ondata è un lotto di lavoro, non una dichiarazione di completamento.",
        "Una funzione passa a `INTEGRATED` solo con corpo tradotto, compilazione,",
        "test e prova di equivalenza; il piano non lo dichiara in anticipo.",
        "",
        "| Ondata | Funzioni | Unsupported | Reachable |",
        "|---:|---:|---:|---:|",
    ]
    for wave in waves:
        lines.append(
            f"| {wave['wave']} | {wave['size']} | {wave['unsupported']} | {wave['reachable_static']} |"
        )
    PLAN_MD.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return data


def verify_catalog(data: dict | None = None) -> list[str]:
    data = data or read_json(CATALOG)
    errors: list[str] = []
    hash_cache = read_json(HASH_CACHE)
    if data.get("schema") != SCHEMA:
        return ["catalogo: schema assente o errato"]
    ledger = read_json(LEDGER)
    expected = {
        f"{batch['module']}:{normalize(address)}"
        for batch in ledger.get("batches", [])
        for address in batch.get("addresses", [])
    }
    rows = data.get("functions", [])
    keys = [row.get("key") for row in rows]
    if len(rows) != 130_629:
        errors.append(f"catalogo: {len(rows)} funzioni, attese 130.629")
    if len(set(keys)) != len(keys):
        errors.append("catalogo: chiavi duplicate")
    if set(keys) != expected:
        errors.append("catalogo: chiavi diverse dal ledger")
    totals = data.get("totals", {})
    if totals.get("functions") != len(rows):
        errors.append("catalogo: totale funzioni non coerente")
    if totals.get("compiles", 0) + totals.get("unsupported", 0) != len(rows):
        errors.append("catalogo: compiles+unsupported non coerente")
    if totals.get("unsupported") != 78:
        errors.append(f"catalogo: unsupported {totals.get('unsupported')}, attesi 78")
    if totals.get("compiles") != 130_551:
        errors.append(f"catalogo: compiles {totals.get('compiles')}, attesi 130.551")
    completed_for_catalog = read_json(COMPLETED)
    linked_keys = {
        key for key, record in completed_for_catalog.get("functions", {}).items()
        if record.get("integration") == "linked_in_crate"
    }
    for row in rows:
        integration = row.get("integration")
        if integration not in ("not_in_product", "linked_in_crate"):
            errors.append(f"catalogo: integrazione non ammessa per {row.get('key')}")
            break
        if integration == "linked_in_crate":
            if row.get("key") not in linked_keys:
                errors.append(f"catalogo: {row.get('key')} linked senza prova completata")
                break
            module = row.get("product_module") or ""
            source = ROOT / "src" / "translated" / f"{module.removeprefix('translated::')}.rs"
            if not module.startswith("translated::") or not source.is_file():
                errors.append(f"catalogo: sorgente di prodotto assente per {row.get('key')}")
                break
    if totals.get("linked_in_crate") != len(linked_keys):
        errors.append("catalogo: linked_in_crate diverso dalle prove completate")
    if data.get("errors"):
        errors.extend(f"catalogo: {error}" for error in data["errors"])
    if totals.get("batches") != len(data.get("batches", [])):
        errors.append("catalogo: totale batch non coerente")
    if len(data.get("batches", [])) != 314:
        errors.append(f"catalogo: {len(data.get('batches', []))} batch, attesi 314")
    for batch in data.get("batches", []):
        for key in ("generated", "rlib", "report"):
            path = ROOT / batch.get("proof", {}).get(key, "")
            if not path.is_file():
                errors.append(f"{batch.get('batch')}: prova assente {key}")
        if batch.get("errors"):
            errors.extend(f"{batch['batch']}: {error}" for error in batch["errors"])
        proof = batch.get("proof", {})
        for hash_key, path_key in (
            ("generated_sha256", "generated"),
            ("rlib_sha256", "rlib"),
            ("report_sha256", "report"),
        ):
            expected_hash = proof.get(hash_key)
            if not expected_hash:
                errors.append(f"{batch.get('batch')}: hash {hash_key} assente")
                continue
            path = ROOT / proof.get(path_key, "")
            if path.is_file() and sha256_cached(path, hash_cache) != expected_hash:
                errors.append(f"{batch.get('batch')}: hash {hash_key} non corrispondente")
        unsupported_names = set(batch.get("unsupported_functions", []))
        generated_names = set(batch.get("generated_functions", []))
        if not unsupported_names <= generated_names:
            errors.append(f"{batch.get('batch')}: unsupported non presenti tra le funzioni")
        if batch.get("compiles") + batch.get("unsupported") != batch.get("functions"):
            errors.append(f"{batch.get('batch')}: compiles+unsupported diverso da functions")
    function_by_key = {row.get("key"): row for row in rows}
    for batch in data.get("batches", []):
        for name in batch.get("unsupported_functions", []):
            row = function_by_key.get(f"{batch.get('module')}:{name.removeprefix('fn_')}")
            if not row or row.get("status") != "UNSUPPORTED":
                errors.append(f"{batch.get('batch')}: stato unsupported non propagato")
    queue = read_json(QUEUE)
    if queue:
        if queue.get("schema") != QUEUE_SCHEMA:
            errors.append("coda: schema errato")
        queue_rows = queue.get("rows", [])
        if queue.get("totals", {}).get("queued") != len(queue_rows):
            errors.append("coda: totale non coerente")
        if len({row.get('key') for row in queue_rows}) != len(queue_rows):
            errors.append("coda: chiavi duplicate")
        accepted = read_json(OVERRIDES)
        completed = read_json(COMPLETED)
        done = completed.get("functions", {}) if completed else {}
        if completed:
            if completed.get("schema") != "money-mass-completed/v1":
                errors.append("completate: schema errato")
            if completed.get("totals", {}).get("completed") != len(done):
                errors.append("completate: totale non coerente")
            if queue.get("totals", {}).get("completed") != len(done):
                errors.append("coda: completate non coerenti")
            accepted_keys = set(accepted)
            covered = {row.get('key') for row in queue_rows} | set(done) | (accepted_keys - set(done))
            if len(queue_rows) + len(done) + len(accepted_keys - set(done)) != 130_629:
                errors.append("coda+completate: totale residuo non coerente")
            if covered != set(function_by_key):
                errors.append("coda+completate: copertura diversa dal catalogo")
            queue_key_set = {row.get('key') for row in queue_rows}
            proof_cache: dict[str, dict] = {}
            source_hash_cache: dict[str, str] = {}
            body_file_cache: dict[str, dict[str, str]] = {}
            for key, record in done.items():
                if key not in function_by_key:
                    errors.append(f"completate: {key} assente dal catalogo")
                    break
                if key in queue_key_set:
                    errors.append(f"completate: {key} è ancora in coda")
                    break
                if record.get("lifecycle") != "COMPILES":
                    errors.append(f"completate: {key} non è COMPILES")
                    break
                if record.get("integration") not in ("not_in_product", "linked_in_crate"):
                    errors.append(f"completate: {key} dichiara integrazione non ammessa")
                    break
                if record.get("integration") == "linked_in_crate":
                    module = record.get("product_module", "")
                    if not module.startswith("translated::") or not (ROOT / "src" / "translated" / f"{module.removeprefix('translated::')}.rs").is_file():
                        errors.append(f"completate: modulo di prodotto assente per {key}")
                        break
                proof_path = ROOT / record.get("proof", "")
                if not proof_path.is_file():
                    errors.append(f"completate: prova assente per {key}")
                    break
                proofs = proof_cache.get(str(proof_path))
                if proofs is None:
                    proofs = read_json(proof_path)
                    proof_cache[str(proof_path)] = proofs
                proof = next((item for item in proofs.get("functions", []) if item.get("key") == key), None)
                if not proof:
                    errors.append(f"completate: record di prova assente per {key}")
                    break
                if proof.get("lifecycle") != "COMPILES":
                    errors.append(f"completate: prova {key} non COMPILES")
                    break
                if proof.get("integration") not in ("not_in_product", "linked_in_crate"):
                    errors.append(f"completate: prova {key} dichiara integrazione non ammessa")
                    break
                if proof.get("equivalence") != "not_claimed" or proof.get("oracle") != "not_run":
                    errors.append(f"completate: prova {key} dichiara equivalenza/oracolo")
                    break
                source_path = ROOT / proof.get("source_path", "")
                if not source_path.is_file():
                    errors.append(f"completate: sorgente assente per {key}")
                    break
                source_hash = source_hash_cache.get(str(source_path))
                if source_hash is None:
                    source_hash = sha256(source_path)
                    source_hash_cache[str(source_path)] = source_hash
                if source_hash != proof.get("source_file_sha256"):
                    errors.append(f"completate: hash file sorgente errato per {key}")
                    break
                symbol = proof.get("symbol", "").removeprefix("generated::")
                body_key = str(source_path)
                if body_key not in body_file_cache:
                    body_file_cache[body_key] = function_hashes(source_path)
                if body_file_cache[body_key].get(symbol) != proof.get("source_sha256"):
                    errors.append(f"completate: hash corpo sorgente errato per {key}")
                    break
            completed_waves = completed.get("waves", [])
            if completed.get("totals", {}).get("waves") != len(completed_waves):
                errors.append("completate: totale ondate non coerente")
            if not completed_waves:
                errors.append("completate: nessuna ondata registrata")
            for record in completed_waves:
                proof_path = ROOT / record.get("proofs", "")
                if not proof_path.is_file():
                    errors.append(f"completate: prove ondata {record.get('wave')} assenti")
                    break
                if sha256_cached(proof_path, hash_cache) != record.get("proofs_sha256"):
                    errors.append(f"completate: hash prove ondata {record.get('wave')} errato")
                    break
        for row in queue_rows[:]:
            if row.get("key") in accepted:
                errors.append(f"coda: {row.get('key')} è già accettata")
                break
            if row.get("key") not in function_by_key:
                errors.append(f"coda: {row.get('key')} assente dal catalogo")
                break
            if row.get("status") != "queued":
                errors.append(f"coda: stato non queued per {row.get('key')}")
                break
    plan = read_json(PLAN)
    if plan:
        if plan.get("schema") != PLAN_SCHEMA:
            errors.append("piano: schema errato")
        if plan.get("wave_size", 0) < 1:
            errors.append("piano: wave_size non valido")
        planned = [key for wave in plan.get("waves", []) for key in wave.get("keys", [])]
        queue_keys = [row.get("key") for row in queue_rows]
        if len(planned) != len(queue_keys):
            errors.append(f"piano: {len(planned)} funzioni, coda {len(queue_keys)}")
        if len(set(planned)) != len(planned):
            errors.append("piano: funzioni duplicate")
        if set(planned) != set(queue_keys):
            errors.append("piano: funzioni diverse dalla coda")
        if plan.get("totals", {}).get("waves") != len(plan.get("waves", [])):
            errors.append("piano: totale ondate non coerente")
        if plan.get("totals", {}).get("completed") != len(done):
            errors.append("piano: completate non coerenti")
        for wave in plan.get("waves", []):
            if wave.get("size") != len(wave.get("keys", [])):
                errors.append(f"piano: ondata {wave.get('wave')} size non coerente")
            if wave.get("sha256") != wave_hash(wave.get("wave"), wave.get("keys", [])):
                errors.append(f"piano: hash ondata {wave.get('wave')} non coerente")
            if wave.get("integration") != "not_in_product":
                errors.append(f"piano: ondata {wave.get('wave')} dichiara integrazione")
            if wave.get("status") != "planned":
                errors.append(f"piano: ondata {wave.get('wave')} stato non planned")
    link_path = OUT / "link" / "LINK_PROOFS.json"
    if link_path.is_file():
        link = read_json(link_path)
        if link.get("schema") != "money-pcode-link-proofs/v1":
            errors.append("link: schema errato")
        before = link.get("before", {})
        if before.get("exit_code") == 0 or "StableCrateId" not in before.get("error", ""):
            errors.append("link: la collisione iniziale non è documentata")
        after = link.get("after", {})
        if after.get("status") != "LINKED":
            errors.append("link: stato diverso da LINKED")
        for batch, record in after.get("batches", {}).items():
            rlib = ROOT / record.get("rlib", "")
            if not rlib.is_file():
                errors.append(f"link: rlib assente per {batch}")
                continue
            if sha256_cached(rlib, hash_cache) != record.get("rlib_sha256"):
                errors.append(f"link: hash rlib errato per {batch}")
        dispatcher = link.get("dispatcher", {})
        binary = ROOT / dispatcher.get("binary", "")
        if not binary.is_file():
            errors.append("link: dispatcher assente")
        elif sha256_cached(binary, hash_cache) != dispatcher.get("binary_sha256"):
            errors.append("link: hash dispatcher errato")
        if dispatcher.get("link_exit_code") != 0 or dispatcher.get("run_exit_code") != 0:
            errors.append("link: build o run del dispatcher falliti")
    if hash_cache:
        HASH_CACHE.write_text(json.dumps(hash_cache, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    return errors


def status() -> int:
    data = read_json(CATALOG)
    queue = read_json(QUEUE)
    if not data:
        print("catalogo assente: eseguire `python tools/mass_translation_pipeline.py catalog`")
        return 2
    print(json.dumps({
        "catalog_status": data.get("status"),
        "batches": data.get("totals", {}).get("batches"),
        "functions": data.get("totals", {}).get("functions"),
        "compiles": data.get("totals", {}).get("compiles"),
        "unsupported": data.get("totals", {}).get("unsupported"),
        "linked_in_crate": data.get("totals", {}).get("linked_in_crate"),
        "integration_not_in_product": data.get("totals", {}).get("integration_not_in_product"),
        "queued": queue.get("totals", {}).get("queued"),
        "completed": queue.get("totals", {}).get("completed"),
    }, ensure_ascii=False, indent=2))
    return 0 if not data.get("errors") else 1


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    sub = parser.add_subparsers(dest="command", required=True)
    cat = sub.add_parser("catalog", help="scansiona e cataloga i 314 artefatti P-Code")
    cat.add_argument("--no-hashes", action="store_true")
    sub.add_parser("queue", help="costruisce la coda delle funzioni non accettate")
    plan = sub.add_parser("plan", help="divide la coda in ondate grandi")
    plan.add_argument("--size", type=int, default=500, help="funzioni per ondata (default 500)")
    sub.add_parser("status", help="riepilogo del catalogo e della coda")
    sub.add_parser("verify", help="verifica catalogo, hashes e coda")
    args = parser.parse_args()

    if args.command == "catalog":
        data = catalog(hashes=not args.no_hashes)
        write_catalog(data)
        print(json.dumps({"status": data["status"], **data["totals"], "errors": len(data["errors"])}, ensure_ascii=False))
        return 0 if not data["errors"] else 1
    if args.command == "queue":
        data = build_queue()
        print(json.dumps(data["totals"], ensure_ascii=False))
        return 0
    if args.command == "plan":
        data = build_plan(args.size)
        print(json.dumps(data["totals"], ensure_ascii=False))
        return 0
    if args.command == "status":
        return status()
    if args.command == "verify":
        errors = verify_catalog()
        if errors:
            print("CATALOGO INCOERENTE:")
            for error in errors[:100]:
                print(f"- {error}")
            return 1
        completed = read_json(COMPLETED)
        print(json.dumps({
            "status": "OK",
            "functions": 130_629,
            "compiles": 130_551,
            "unsupported": 78,
            "wave_completed": len(completed.get("functions", {})),
        }, ensure_ascii=False))
        return 0
    return 2


if __name__ == "__main__":
    raise SystemExit(main())
