#!/usr/bin/env python3
"""Audit del run massivo P-Code -> Rust.

Confronta, senza modificare nulla:
  * functions_index.csv (solo le funzioni "da tradurre");
  * i Raw esportati in massive/raw/;
  * i batch in massive/batches/;
  * stato, report e artifact del runner in massive/run/.

Produce un report JSON e un riepilogo Markdown. Con --fail-if-incomplete
termina con codice 1 se il run non e' completo o se c'e' una discontinuita'
strutturale. Senza quel flag produce solo il report e termina 0, utile per
controllare un run ancora in corso.
"""
from __future__ import annotations

import argparse
import csv
import hashlib
import json
import re
import sys
import time
from collections import Counter, defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT_MASSIVE = ROOT / "corpus" / "pcode_bench" / "massive"
DEFAULT_INDEX = ROOT / "corpus" / "functions_index.csv"
BATCH_RE = re.compile(r"^batch_(?P<module>.+)_(?P<part>\d{4})\.raw\.jsonl$")


def addr_key(value: str) -> int:
    return int(str(value), 16)


def addr_text(value: int) -> str:
    return f"{value:08x}"


def read_index(path: Path) -> tuple[dict[str, set[int]], dict[str, int], list[str]]:
    targets: dict[str, set[int]] = defaultdict(set)
    all_rows: dict[str, int] = defaultdict(int)
    errors: list[str] = []
    with path.open(encoding="utf-8", errors="replace", newline="") as handle:
        for line_no, row in enumerate(csv.DictReader(handle), 2):
            module = (row.get("module") or "").strip()
            address = (row.get("address") or "").strip()
            status = (row.get("status") or "").strip()
            if not module or not address:
                errors.append(f"indice riga {line_no}: module/address vuoto")
                continue
            all_rows[module] += 1
            if status != "da tradurre":
                continue
            try:
                key = addr_key(address)
            except ValueError:
                errors.append(f"indice riga {line_no}: indirizzo non valido {address!r}")
                continue
            if key in targets[module]:
                errors.append(f"indice riga {line_no}: duplicato {module}@{address}")
            targets[module].add(key)
    return dict(targets), dict(all_rows), errors


def scan_raw(raw_dir: Path, wanted: set[str] | None) -> tuple[dict[str, set[int]], dict[str, dict], list[str]]:
    entries: dict[str, set[int]] = defaultdict(set)
    stats: dict[str, dict] = {}
    errors: list[str] = []
    for path in sorted(raw_dir.glob("*.raw.jsonl")):
        module = path.name.removesuffix(".raw.jsonl")
        if wanted is not None and module not in wanted:
            continue
        count = 0
        unsupported_ops = 0
        duplicates = 0
        try:
            with path.open(encoding="utf-8", errors="replace") as handle:
                for line_no, line in enumerate(handle, 1):
                    if not line.strip():
                        continue
                    try:
                        record = json.loads(line)
                    except json.JSONDecodeError as exc:
                        errors.append(f"{path.name}:{line_no}: JSON non valido ({exc})")
                        continue
                    if record.get("type") != "function":
                        continue
                    try:
                        key = addr_key(record["entry"])
                    except (KeyError, ValueError):
                        errors.append(f"{path.name}:{line_no}: entry non valido")
                        continue
                    count += 1
                    if key in entries[module]:
                        duplicates += 1
                    entries[module].add(key)
                    try:
                        unsupported_ops += int(record.get("stats", {}).get("unsupported", 0))
                    except (TypeError, ValueError):
                        pass
        except OSError as exc:
            errors.append(f"{path.name}: {exc}")
        stats[module] = {
            "functions": count,
            "unique_entries": len(entries[module]),
            "duplicates": duplicates,
            "unsupported_ops": unsupported_ops,
            "bytes": path.stat().st_size,
        }
    return dict(entries), stats, errors


def scan_batches(batch_dir: Path, wanted: set[str] | None) -> tuple[dict[str, set[int]], dict[str, dict], list[str]]:
    entries: dict[str, set[int]] = defaultdict(set)
    stats: dict[str, dict] = {}
    errors: list[str] = []
    for path in sorted(batch_dir.glob("batch_*.raw.jsonl")):
        match = BATCH_RE.match(path.name)
        if not match:
            errors.append(f"batch con nome inatteso: {path.name}")
            continue
        module = match.group("module")
        if wanted is not None and module not in wanted:
            continue
        count = 0
        duplicates = 0
        try:
            with path.open(encoding="utf-8", errors="replace") as handle:
                for line_no, line in enumerate(handle, 1):
                    if not line.strip():
                        continue
                    try:
                        record = json.loads(line)
                    except json.JSONDecodeError as exc:
                        errors.append(f"{path.name}:{line_no}: JSON non valido ({exc})")
                        continue
                    if record.get("type") != "function":
                        continue
                    try:
                        key = addr_key(record["entry"])
                    except (KeyError, ValueError):
                        errors.append(f"{path.name}:{line_no}: entry non valido")
                        continue
                    count += 1
                    if key in entries[module]:
                        duplicates += 1
                    entries[module].add(key)
        except OSError as exc:
            errors.append(f"{path.name}: {exc}")
        stats[path.stem] = {
            "file": path.name,
            "module": module,
            "functions": count,
            "unique_entries": len(entries[module]),
            "duplicates": duplicates,
            "bytes": path.stat().st_size,
        }
    return dict(entries), stats, errors


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1 << 20), b""):
            digest.update(chunk)
    return digest.hexdigest()


def load_json(path: Path) -> dict | None:
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError):
        return None


def audit(args: argparse.Namespace) -> dict:
    massive = Path(args.massive_dir)
    wanted = {m.strip() for m in (args.modules or "").split(",") if m.strip()} or None
    index, index_rows, errors = read_index(Path(args.index))
    raw_entries, raw_stats, raw_errors = scan_raw(massive / "raw", wanted)
    errors.extend(raw_errors)
    batch_entries, batch_stats, batch_errors = scan_batches(massive / "batches", wanted)
    errors.extend(batch_errors)

    target_modules = set(index)
    raw_modules = set(raw_entries)
    modules = sorted(target_modules | raw_modules)
    if wanted is not None:
        modules = [m for m in modules if m in wanted]

    status_dir = massive / "run" / "status"
    artifact_dir = massive / "run" / "artifacts"
    per_module: dict[str, dict] = {}
    opcode_counts: Counter[str] = Counter()
    statuses: dict[str, dict] = {}

    for module in modules:
        targets = index.get(module, set())
        raw = raw_entries.get(module, set())
        batched = batch_entries.get(module, set())
        info = {
            "target_functions": len(targets),
            "index_rows": index_rows.get(module, 0),
            "raw_functions": raw_stats.get(module, {}).get("functions", 0),
            "raw_unique": len(raw),
            "raw_target_functions": len(targets & raw),
            "missing_raw": [addr_text(x) for x in sorted(targets - raw)],
            "extra_raw": [addr_text(x) for x in sorted(raw - targets)],
            "batch_files": 0,
            "batch_functions": 0,
            "batch_target_functions": len(targets & batched),
            "missing_batch": [addr_text(x) for x in sorted(targets - batched)],
            "compiled": 0,
            "failed": 0,
            "pending": 0,
            "reported_functions": 0,
            "fully_supported": 0,
            "unsupported_functions": 0,
            "issues": [],
        }
        for batch_id, batch in batch_stats.items():
            if batch["module"] != module:
                continue
            info["batch_files"] += 1
            info["batch_functions"] += batch["functions"]
            status_path = status_dir / f"{batch_id}.json"
            status = load_json(status_path)
            if not status:
                info["pending"] += 1
                info["issues"].append(f"{batch_id}: stato assente")
                continue
            state = status.get("status")
            statuses[batch_id] = {
                "module": module,
                "status": state,
                "attempts": status.get("attempts"),
                "stage": status.get("stage"),
                "rc": status.get("rc"),
            }
            artifact = artifact_dir / batch_id
            report = load_json(artifact / "gen_report.json")
            if state == "failed":
                info["failed"] += 1
                info["issues"].append(
                    f"{batch_id}: failed stage={status.get('stage')} rc={status.get('rc')}"
                )
                continue
            if state not in ("compiled", "skipped"):
                info["pending"] += 1
                info["issues"].append(f"{batch_id}: {state or 'stato sconosciuto'}")
                continue
            if not artifact.exists() or not (artifact / "libpcode_bench.rlib").exists():
                info["failed"] += 1
                info["issues"].append(f"{batch_id}: artifact mancante")
                continue
            info["compiled"] += 1
            if args.verify_hashes:
                expected = status.get("rlib_sha256")
                actual = sha256(artifact / "libpcode_bench.rlib")
                if expected and actual != expected:
                    info["issues"].append(f"{batch_id}: hash rlib diverso")
            if not report:
                info["issues"].append(f"{batch_id}: gen_report.json mancante")
                continue
            info["reported_functions"] += int(report.get("functions", 0))
            info["fully_supported"] += int(report.get("fully_supported_functions", 0))
            info["unsupported_functions"] += int(report.get("unsupported_functions", 0))
            opcode_counts.update(report.get("unsupported_by_opcode", {}))
            if int(report.get("functions", 0)) != batch["functions"]:
                info["issues"].append(
                    f"{batch_id}: report {report.get('functions')} funzioni, batch {batch['functions']}"
                )
        per_module[module] = info

    total_target = sum(x["target_functions"] for x in per_module.values())
    total_raw_target = sum(x["raw_target_functions"] for x in per_module.values())
    total_missing_raw = sum(len(x["missing_raw"]) for x in per_module.values())
    total_missing_batch = sum(len(x["missing_batch"]) for x in per_module.values())
    total_batches = sum(x["batch_files"] for x in per_module.values())
    compiled = sum(x["compiled"] for x in per_module.values())
    failed = sum(x["failed"] for x in per_module.values())
    pending = sum(x["pending"] for x in per_module.values())
    reported = sum(x["reported_functions"] for x in per_module.values())
    supported = sum(x["fully_supported"] for x in per_module.values())
    unsupported = sum(x["unsupported_functions"] for x in per_module.values())

    incomplete = bool(total_missing_raw or total_missing_batch or failed or pending)
    structural = bool(errors)
    result = {
        "generated_at": time.strftime("%Y-%m-%dT%H:%M:%S"),
        "massive_dir": str(massive),
        "index": str(Path(args.index)),
        "modules": len(per_module),
        "target_functions": total_target,
        "raw_target_functions": total_raw_target,
        "missing_raw": total_missing_raw,
        "missing_batch": total_missing_batch,
        "batches": total_batches,
        "compiled": compiled,
        "failed": failed,
        "pending": pending,
        "reported_functions": reported,
        "fully_supported": supported,
        "unsupported_functions": unsupported,
        "unsupported_by_opcode": dict(opcode_counts.most_common()),
        "incomplete": incomplete,
        "structural_errors": structural,
        "errors": errors,
        "modules_detail": per_module,
        "batch_status": statuses,
    }
    return result


def render_markdown(result: dict) -> str:
    lines = [
        "# Audit run massivo P-Code -> Rust",
        "",
        f"Generato: `{result['generated_at']}`",
        "",
        "## Sintesi",
        "",
        "| Metrica | Valore |",
        "|---|---:|",
        f"| Moduli | {result['modules']} |",
        f"| Funzioni target (`da tradurre`) | {result['target_functions']} |",
        f"| Target presenti nei Raw | {result['raw_target_functions']} |",
        f"| Target mancanti dai Raw | {result['missing_raw']} |",
        f"| Target mancanti dai batch | {result['missing_batch']} |",
        f"| Batch | {result['batches']} |",
        f"| Batch compilati | {result['compiled']} |",
        f"| Batch falliti | {result['failed']} |",
        f"| Batch in attesa | {result['pending']} |",
        f"| Funzioni generate | {result['reported_functions']} |",
        f"| Funzioni fully supported | {result['fully_supported']} |",
        f"| Funzioni unsupported | {result['unsupported_functions']} |",
        "",
        "## Moduli con problemi",
        "",
    ]
    bad = []
    for module, info in result["modules_detail"].items():
        issues = list(info["issues"])
        if info["missing_raw"]:
            issues.append(f"{len(info['missing_raw'])} target mancanti dai Raw")
        if info["missing_batch"]:
            issues.append(f"{len(info['missing_batch'])} target mancanti dai batch")
        if issues:
            bad.append((module, info, issues))
    if not bad:
        lines.append("Nessun problema rilevato.")
    else:
        lines.extend([
            "| Modulo | Target | Raw | Batch | Compilati | Falliti | In attesa | Unsupported | Problemi |",
            "|---|---:|---:|---:|---:|---:|---:|---:|---|",
        ])
        for module, info, issues in bad:
            lines.append(
                f"| `{module}` | {info['target_functions']} | {info['raw_target_functions']} | "
                f"{info['batch_functions']} | {info['compiled']} | {info['failed']} | "
                f"{info['pending']} | {info['unsupported_functions']} | "
                + "; ".join(issues[:4])
                + ("; ..." if len(issues) > 4 else "")
                + " |"
            )
    if result["unsupported_by_opcode"]:
        lines.extend(["", "## Opcode non supportati", "", "| Opcode | Occorrenze |", "|---|---:|"])
        for opcode, count in result["unsupported_by_opcode"].items():
            lines.append(f"| `{opcode}` | {count} |")
    if result["errors"]:
        lines.extend(["", "## Errori strutturali", ""])
        lines.extend(f"- {error}" for error in result["errors"][:50])
    lines.append("")
    return "\n".join(lines)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--index", default=str(DEFAULT_INDEX))
    parser.add_argument("--massive-dir", default=str(DEFAULT_MASSIVE))
    parser.add_argument("--modules", default="", help="solo questi moduli, separati da virgola")
    parser.add_argument("--json", default="", help="path del report JSON")
    parser.add_argument("--markdown", default="", help="path del report Markdown")
    parser.add_argument("--fail-if-incomplete", action="store_true")
    parser.add_argument("--verify-hashes", action="store_true")
    args = parser.parse_args()

    result = audit(args)
    json_path = Path(args.json) if args.json else Path(args.massive_dir) / "run" / "audit.json"
    md_path = Path(args.markdown) if args.markdown else Path(args.massive_dir) / "run" / "AUDIT.md"
    json_path.parent.mkdir(parents=True, exist_ok=True)
    md_path.parent.mkdir(parents=True, exist_ok=True)
    json_path.write_text(json.dumps(result, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    md_path.write_text(render_markdown(result), encoding="utf-8")
    print(json.dumps({k: v for k, v in result.items() if k not in ("modules_detail", "batch_status")}, indent=2))
    print(f"report: {json_path}")
    print(f"report: {md_path}")
    if result["structural_errors"]:
        return 2
    if args.fail_if_incomplete and result["incomplete"]:
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
