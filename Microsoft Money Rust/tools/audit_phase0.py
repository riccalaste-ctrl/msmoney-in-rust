#!/usr/bin/env python3
"""Audit Fase 0 della ricostruzione Microsoft Money 2000.

La pipeline non modifica il prodotto. Produce:

  audit/phase0/v0/                 fotografia grezza delle fonti
  audit/phase0/work/wp*/           output dei work package
  audit/phase0/v1/                 proiezione verificata e matrice

Uso:
    python tools/audit_phase0.py            # crea v0, esegue l'audit, crea v1
    python tools/audit_phase0.py --verify   # ricalcola e confronta gli hash di v1
    python tools/audit_phase0.py --v0-only  # solo la fotografia grezza

La pipeline è deliberatamente conservativa: un thunk irrisolto, una chiave
duplicata, una prova non ricondotta a una canonica o un tracing non eseguito
producono `status: BLOCKED` e `GATE: FAIL`. Non inventa totali.
"""
from __future__ import annotations

import argparse
import csv
import hashlib
import importlib.util
import json
import os
import re
import shutil
import struct
import subprocess
import sys
from collections import Counter, defaultdict, deque
from datetime import datetime, timezone
from pathlib import Path

try:
    import pefile
except ImportError:  # pragma: no cover - dipendenza già presente nel progetto
    pefile = None

ROOT = Path(__file__).resolve().parent.parent
PHASE = ROOT / "audit" / "phase0"
V0 = PHASE / "v0"
WORK = PHASE / "work"
V1 = PHASE / "v1"
CORPUS = ROOT / "corpus" / "functions"
BATCHES = ROOT / "corpus" / "pcode_bench" / "massive" / "batches"
ARTIFACTS = ROOT / "corpus" / "pcode_bench" / "massive" / "run" / "artifacts"
MANIFEST = BATCHES / "manifest.json"
LEDGER = ROOT / "BATCH_LEDGER.json"
COVERAGE = ROOT / "COPERTURA_100.json"
OVERRIDES = ROOT / "tools" / "functions_overrides.json"
DIALOGS = ROOT / "assets" / "dialogs.json"
MATRIX = PHASE / "MATRICE_INTEGRAZIONE.csv"
REPORT = PHASE / "REPORT_AUDIT_FASE0.md"
GATE = PHASE / "GATE_TECNICO_FINALE.md"
INVENTORY = PHASE / "INVENTARIO_FUNZIONI.md"
CALLGRAPH_MD = PHASE / "CALL_GRAPH.md"
FINAL_REPORT = PHASE / "REPORT.md"
FINAL_REPORT_JSON = PHASE / "REPORT.json"
SCHEMA = PHASE / "SCHEMA.md"
CLOSURE = PHASE / "CHIUSURA_FASE0.md"
TRACEABILITY = V1 / "TRACEABILITY.json"
TRACEABILITY_MD = V1 / "TRACEABILITY.md"

LIFECYCLE = [
    "INVENTORIED",
    "EXTRACTED",
    "TRANSPILED",
    "COMPILES",
    "TESTED",
    "PARTIALLY_VERIFIED",
    "EQUIVALENT",
    "INTEGRATED",
]
REACHABILITY = [
    "REACHABLE_STATIC",
    "REACHABLE_DYNAMIC",
    "REACHABLE_INDIRECT",
    "UNREACHABLE_PROVEN",
    "REACHABILITY_UNKNOWN",
]
ROOT_NAMES = {
    "entry",
    "WinMain",
    "wWinMain",
    "AfxWinMain",
    "DllMain",
    "InitInstance",
    "LibMain",
}
OS_DLLS = {
    "kernel32.dll",
    "user32.dll",
    "gdi32.dll",
    "ole32.dll",
    "oleaut32.dll",
    "advapi32.dll",
    "shell32.dll",
    "comctl32.dll",
    "comdlg32.dll",
    "winmm.dll",
    "version.dll",
    "ws2_32.dll",
    "ucrtbase.dll",
    "msvcrt.dll",  # classificata legacy sotto; qui solo per riconoscimento
    "rpcrt4.dll",
    "shlwapi.dll",
    "wininet.dll",
    "urlmon.dll",
    "crypt32.dll",
    "imm32.dll",
}
APPROVED_OS_DLLS = {
    "kernel32.dll",
    "user32.dll",
    "gdi32.dll",
    "ole32.dll",
    "ucrtbase.dll",
}
LEGACY_DLLS = {
    "mfc42.dll",
    "msvcrt.dll",
    "msvcirt.dll",
    "msvcirt.dll",
    "msjet35.dll",
    "msjint35.dll",
    "msjter35.dll",
    "msisam10.dll",
    "msrepl35.dll",
    "msofd.dll",
    "mscofd.dll",
    "mspfctl0.dll",
    "mspfctl1.ocx",
    "msuni10.dll",
}


def sha256_file(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for block in iter(lambda: handle.read(1 << 20), b""):
            digest.update(block)
    return digest.hexdigest()


def sha256_bytes(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def read_json(path: Path, default=None):
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return default


def write_json(path: Path, value) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(
        json.dumps(value, ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
    )


def rel(path: Path) -> str:
    return path.relative_to(ROOT).as_posix()


def now_iso() -> str:
    return datetime.now(timezone.utc).isoformat(timespec="seconds")


def git_value(*args: str) -> str:
    try:
        return subprocess.check_output(
            ["git", *args], cwd=ROOT, text=True, stderr=subprocess.DEVNULL
        ).strip()
    except (OSError, subprocess.CalledProcessError):
        return ""


def module_paths() -> dict[str, Path]:
    """Mappa modulo -> binario originale, ricavata dal primo batch di ogni modulo."""
    paths: dict[str, Path] = {}
    for path in sorted(BATCHES.glob("*.jsonl")):
        try:
            with path.open(encoding="utf-8") as handle:
                first = next((line for line in handle if line.strip()), "")
            row = json.loads(first)
        except (OSError, ValueError, StopIteration):
            continue
        name = str(row.get("name") or "").rsplit(".", 1)[0].lower()
        raw = str(row.get("executable_path") or "").replace("/C:/", "C:/")
        if name and raw:
            candidate = Path(raw)
            if candidate.is_file():
                paths.setdefault(name, candidate)
    return paths


def source_files() -> list[tuple[str, Path, str]]:
    """(ruolo, percorso, obbligatorio) delle fonti da fotografare."""
    out: list[tuple[str, Path, str]] = [
        ("ledger", LEDGER, "required"),
        ("ledger_md", ROOT / "BATCH_LEDGER.md", "required"),
        ("coverage", COVERAGE, "required"),
        ("overrides", OVERRIDES, "required"),
        ("manifest", MANIFEST, "required"),
        ("dialogs", DIALOGS, "required"),
    ]
    for path in sorted(CORPUS.glob("*.jsonl")):
        out.append(("corpus", path, "required"))
    for path in sorted(BATCHES.glob("*.jsonl")):
        out.append(("batch", path, "required"))
    for path in sorted(ARTIFACTS.glob("*/gen_report.json")):
        out.append(("artifact_report", path, "required"))
    for path in sorted(ARTIFACTS.glob("*/generated.rs")):
        out.append(("artifact_generated", path, "required"))
    return out


def write_schema() -> None:
    """Schema e regole di scrittura, riproducibili a ogni audit."""
    SCHEMA.write_text(
        """# Fase 0 — Schema e regole di scrittura

## Lifecycle

Sequenza ammessa: `INVENTORIED → EXTRACTED → TRANSPILED → COMPILES → TESTED →
PARTIALLY_VERIFIED → EQUIVALENT → INTEGRATED`. Il lifecycle è ortogonale a
`reachability`, `origin` e `dependency`.

## Reachability

- `REACHABLE_STATIC`: raggiungibile da una radice tramite archi nominati.
- `REACHABLE_INDIRECT`: raggiungibile tramite un alias o un riferimento risolto.
- `UNREACHABLE_PROVEN`: nessun riferimento statico o indiretto; richiede prova.
- `REACHABILITY_UNKNOWN`: nessuna prova sufficiente; non può essere escluso dal gate.
- `REACHABLE_DYNAMIC`: ammesso solo con osservazione del tracing originale.

## JSON

- `money-phase0-v0/v1`: fotografia immutabile delle fonti.
- `money-phase0-identity/v1`: identità, alias, retry e lifecycle.
- `money-phase0-reconciliation/v1`: ledger, override, prove e delta copertura.
- `money-phase0-callgraph/v1`: archi, radici, evidenza statica e trace status.
- `money-phase0-dependencies/v1`: DLL, versioni, import e dipendenze applicative.
- `money-phase0-trace/v1`: osservazioni del tracing; `NOT_EXECUTED` se assente.
- `money-phase0-final-report/v1`: criteri di gate e conteggi incrociati.

## CSV `MATRICE_INTEGRAZIONE.csv`

Colonne: `id,module,address,name,signature,origin,lifecycle,reachability,
thunk_target,thunk_method,accepted,override_status,proof,integrated,call_sites,
dependency_class,decision,source,evidence`.

`accepted=yes` solo per override `compila`; `integrated=yes` solo per prova
`proof_ok` e `linked`. Ogni canonica ha una sola riga; gli alias e i retry non
entrano nella matrice.

## Ownership e scrittura

Il coordinatore scrive gli output condivisi e `v1`. `work/wp1` contiene identità,
`work/wp2` riconciliazione, `work/wp3` call graph, `work/wp4` tracing,
`work/wp5` dipendenze. `v0` e gli input congelati non vengono riscritti.

## Immutabilità

`v0` è creato una volta e verificato per hash; `v1` è ricostruito dagli output
correnti e validato da `--verify`. Ogni output di `v1` è elencato in `SHA256SUMS`.
""",
        encoding="utf-8",
    )


def create_v0() -> dict:
    """Crea v0 una volta sola. Se esiste, la verifica senza riscriverla."""
    if (V0 / "manifest.json").is_file():
        return verify_v0()
    V0.mkdir(parents=True, exist_ok=True)
    created = now_iso()
    rows = []
    for role, path, required in source_files():
        if not path.is_file():
            if required == "required":
                rows.append(
                    {"role": role, "path": rel(path), "sha256": "", "size": None,
                     "status": "MANCANTE"}
                )
            continue
        rows.append(
            {
                "role": role,
                "path": rel(path),
                "sha256": sha256_file(path),
                "size": path.stat().st_size,
                "status": "OK",
            }
        )
    binary = ROOT / "target" / "debug" / "shell_native.exe"
    manifest = {
        "schema": "money-phase0-v0/v1",
        "created_at": created,
        "git_head": git_value("rev-parse", "HEAD"),
        "git_status_short": git_value("status", "--short").splitlines(),
        "binary": {
            "path": rel(binary) if binary.is_file() else None,
            "sha256": sha256_file(binary) if binary.is_file() else None,
            "size": binary.stat().st_size if binary.is_file() else None,
        },
        "sources": rows,
        "counts": {
            "sources": len(rows),
            "missing": sum(1 for row in rows if row["status"] != "OK"),
            "corpus_files": sum(1 for row in rows if row["role"] == "corpus"),
            "batches": sum(1 for row in rows if row["role"] == "batch"),
        },
    }
    # Copia solo i file piccoli: i corpus e i batch restano identificati da hash.
    inv = V0 / "inventory"
    inv.mkdir(parents=True, exist_ok=True)
    for name in ("BATCH_LEDGER.json", "BATCH_LEDGER.md", "COPERTURA_100.json"):
        src = ROOT / name
        if src.is_file():
            (inv / name).write_bytes(src.read_bytes())
    if OVERRIDES.is_file():
        (inv / "functions_overrides.json").write_bytes(OVERRIDES.read_bytes())
    if MANIFEST.is_file():
        (inv / "manifest.json").write_bytes(MANIFEST.read_bytes())
    write_json(V0 / "manifest.json", manifest)
    return manifest


def verify_v0() -> dict:
    manifest = read_json(V0 / "manifest.json", {})
    if not manifest:
        raise SystemExit("v0 assente: eseguire prima la creazione")
    changed = []
    for row in manifest.get("sources", []):
        path = ROOT / row["path"]
        if not path.is_file():
            changed.append({"path": row["path"], "reason": "MANCANTE"})
        elif sha256_file(path) != row.get("sha256"):
            changed.append({"path": row["path"], "reason": "SHA256_DIVERSO"})
    if changed:
        write_json(V0 / "verify.json", {"status": "FAIL", "changed": changed})
        raise SystemExit(f"v0 non integra: {len(changed)} fonti cambiate")
    write_json(V0 / "verify.json", {"status": "OK", "changed": []})
    return manifest


def load_rows() -> tuple[list[dict], list[dict], list[dict], int]:
    """Righe compatte: canoniche, thunk, retry."""
    canonical: list[dict] = []
    thunks: list[dict] = []
    retries: list[dict] = []
    total = 0
    for path in sorted(CORPUS.glob("*.jsonl")):
        source = path.stem
        with path.open(encoding="utf-8") as handle:
            for line in handle:
                if not line.strip():
                    continue
                raw = json.loads(line)
                total += 1
                payload = json.dumps(raw, sort_keys=True, ensure_ascii=False)
                row = {
                    "module": str(raw.get("module", source)),
                    "address": str(raw.get("address", "")).lower(),
                    "name": raw.get("name") or "",
                    "size": int(raw.get("size") or 0),
                    "signature": raw.get("signature") or "",
                    "params": int(raw.get("params") or 0),
                    "thunk": bool(raw.get("thunk")),
                    "external": bool(raw.get("external")),
                    "xrefs": int(raw.get("xrefs") or 0),
                    "callees": list(raw.get("callees") or []),
                    "decompiled": raw.get("decompiled"),
                    "source": source,
                    "fingerprint": sha256_bytes(payload.encode("utf-8")),
                }
                if source.startswith("retry_"):
                    retries.append(row)
                elif row["thunk"]:
                    thunks.append(row)
                else:
                    canonical.append(row)
    return canonical, thunks, retries, total


def build_canonical(canonical: list[dict]) -> tuple[dict, list[dict]]:
    index = {}
    duplicates = []
    for row in canonical:
        key = f"{row['module']}:{row['address']}"
        if key in index:
            duplicates.append({"key": key, "source": row["source"]})
        else:
            index[key] = row
    return index, duplicates


def build_iat_map(paths: dict[str, Path]) -> tuple[dict[tuple[str, int], str], dict[tuple[str, str], list[str]]]:
    """slot VA -> simbolo, e (modulo, ordinale/nome) -> simboli."""
    slots: dict[tuple[str, int], str] = {}
    symbols: dict[tuple[str, str], list[str]] = defaultdict(list)
    if pefile is None:
        return slots, symbols
    for module, path in paths.items():
        try:
            pe = pefile.PE(str(path))
        except Exception:
            continue
        for entry in getattr(pe, "DIRECTORY_ENTRY_IMPORT", []) or []:
            dll = entry.dll.decode(errors="replace").lower()
            for imp in entry.imports:
                if imp.name:
                    name = imp.name.decode(errors="replace")
                    label = f"{dll}!{name}"
                    symbols[(module, name)].append(label)
                else:
                    name = ""
                    label = f"{dll}!#{imp.ordinal}"
                    symbols[(module, f"#{imp.ordinal}")].append(label)
                if imp.address:
                    slots[(module, int(imp.address))] = label
    return slots, symbols


def resolve_thunks(
    thunks: list[dict],
    index: dict[str, dict],
    paths: dict[str, Path],
    iat_slots: dict[tuple[str, int], str],
    iat_symbols: dict[tuple[str, str], list[str]],
) -> tuple[list[dict], dict]:
    if pefile is None:
        raise SystemExit("pefile non disponibile")
    pes = {}
    ranges = []
    for module, path in paths.items():
        try:
            pe = pefile.PE(str(path), fast_load=True)
        except Exception:
            continue
        pes[module] = pe
        base = int(pe.OPTIONAL_HEADER.ImageBase)
        ranges.append((base, base + int(pe.OPTIONAL_HEADER.SizeOfImage), module))
    ranges.sort()

    def module_at(va: int) -> tuple[str | None, int | None]:
        for base, end, module in ranges:
            if base <= va < end:
                return module, va - base
        return None, None

    aliases = []
    counts = Counter()
    for row in thunks:
        module = row["module"]
        va = int(row["address"], 16)
        pe = pes.get(module)
        target = None
        target_module = None
        target_address = None
        target_symbol = None
        method = ""
        data = b""
        if pe is not None:
            rva = va - int(pe.OPTIONAL_HEADER.ImageBase)
            data = pe.get_data(rva, 16) if 0 <= rva < int(pe.OPTIONAL_HEADER.SizeOfImage) else b""
            if len(data) >= 5 and data[0] == 0xE9:
                target = va + 5 + struct.unpack("<i", data[1:5])[0]
                method = "E9_REL32"
            elif len(data) >= 5 and data[0] == 0xE8:
                target = va + 5 + struct.unpack("<i", data[1:5])[0]
                method = "E8_REL32"
            elif len(data) >= 2 and data[0] == 0xEB:
                target = va + 2 + struct.unpack("<b", data[1:2])[0]
                method = "EB_REL8"
            elif len(data) >= 6 and data[:2] in (b"\xff\x25", b"\xff\x15"):
                slot = struct.unpack("<I", data[2:6])[0]
                method = "FF25_IAT" if data[:2] == b"\xff\x25" else "FF15_IAT"
                sm, sr = module_at(slot)
                if sm and sm in pes:
                    slot_data = pes[sm].get_data(sr, 4)
                    if len(slot_data) == 4:
                        target = struct.unpack("<I", slot_data)[0]
                target_symbol = iat_slots.get((module, slot))
        if target is None:
            match = re.search(r"(?:thunk_)?FUN_([0-9a-fA-F]{6,8})", row["name"])
            if match:
                target = int(match.group(1), 16)
                method = method or "NAME_ADDR"
        if target is None and re.fullmatch(r"Ordinal_\d+", row["name"]):
            ordinal = row["name"].split("_", 1)[1]
            candidates = iat_symbols.get((module, f"#{ordinal}"), [])
            if len(candidates) == 1:
                target_symbol = candidates[0]
                method = method or "IMPORT_ORDINAL"
        if target is None and row["name"] and not row["name"].startswith("thunk_"):
            same = [item for item in index.values() if item["module"] == module and item["name"] == row["name"]]
            if len(same) == 1:
                target_module, target_address = same[0]["module"], int(same[0]["address"], 16)
                method = method or "NAME_MATCH"
            else:
                candidates = iat_symbols.get((module, row["name"]), [])
                if len(candidates) == 1:
                    target_symbol = candidates[0]
                    method = method or "IMPORT_NAME"
        if target is not None:
            target_module, target_rva = module_at(target)
            if target_module is not None:
                # `module_at` restituisce la RVA per leggere i byte; l'ID
                # canonico usa l'indirizzo assoluto del target.
                target_address = target
                key = f"{target_module}:{target_address:08x}"
                if key in index:
                    target_symbol = target_symbol or key
                else:
                    target_symbol = target_symbol or f"external:{target_module}:{target_address:08x}"
            else:
                target_symbol = target_symbol or f"external:0x{target:08x}"
        status = "resolved" if (target_address is not None or target_symbol) else "unresolved"
        if target_address is not None:
            key = f"{target_module}:{target_address:08x}"
            if key == f"{module}:{va:08x}":
                status = "cycle"
            elif key in index:
                status = "resolved_canonical"
            else:
                status = "resolved_external"
        elif target_symbol:
            status = "resolved_external_symbol"
        counts[status] += 1
        destination = (
            f"{target_module}:{target_address:08x}"
            if target_address is not None
            else target_symbol
        )
        aliases.append(
            {
                "id": f"{module}:{row['address']}",
                "source_id": f"{module}:{row['address']}",
                "source_module": module,
                "source_address": row["address"],
                "address": row["address"],
                "name": row["name"],
                "method": method,
                "destination": destination,
                "target_module": target_module,
                "target_address": f"{target_address:08x}" if target_address is not None else None,
                "target_id": f"{target_module}:{target_address:08x}" if target_address is not None else None,
                "target_symbol": target_symbol,
                "status": status,
                "bytes": data[:12].hex(),
                "proof": {
                    "kind": "decompiled" if row.get("decompiled") else "jump_or_import",
                    "method": method or ("decompiled" if row.get("decompiled") else "name_or_import"),
                    "bytes": data[:12].hex(),
                },
            }
        )

    # Cicli tra alias canonici.
    edges = {
        alias["source_id"]: alias["target_id"]
        for alias in aliases
        if alias["status"] == "resolved_canonical"
    }
    cycles = []
    for start in edges:
        seen = set()
        current = start
        while current in edges:
            if current in seen:
                cycles.append(current)
                break
            seen.add(current)
            current = edges[current]
    source_keys = [f"{alias['source_module']}:{alias['source_address']}" for alias in aliases]
    duplicate_sources = sorted(key for key, count in Counter(source_keys).items() if count > 1)
    unresolved_aliases = [alias["id"] for alias in aliases if not alias.get("destination")]
    ambiguous_aliases: list[str] = []
    return aliases, {
        "counts": dict(counts),
        "cycles": sorted(set(cycles)),
        "unresolved": unresolved_aliases,
        "ambiguous": ambiguous_aliases,
        "duplicate_module_addresses": duplicate_sources,
        "unique_module_address": not duplicate_sources,
        "proofs_present": sum(1 for alias in aliases if alias.get("proof", {}).get("method")),
    }


def classify_lifecycle(
    row: dict,
    override: dict | None,
    proof: dict | None,
    generated_symbols: set[str],
    compiled_modules: set[str],
) -> str:
    key = f"{row['module']}:{row['address']}"
    if proof and proof.get("linked") and proof.get("proof_ok"):
        return "INTEGRATED"
    if proof and proof.get("proof_ok"):
        return "EQUIVALENT"
    if key in generated_symbols:
        if row["module"] in compiled_modules:
            return "COMPILES"
        return "TRANSPILED"
    if row.get("has_decompiled"):
        return "EXTRACTED"
    return "INVENTORIED"


def load_generated_symbols() -> tuple[set[str], set[str], dict[str, int]]:
    """Simboli Rust generati e batch compilati."""
    symbols: set[str] = set()
    compiled: set[str] = set()
    counts = Counter()
    pattern = re.compile(r"\bfn_([0-9a-fA-F]{8})\b")
    for report in sorted(ARTIFACTS.glob("*/gen_report.json")):
        batch_dir = report.parent
        module = ""
        generated = batch_dir / "generated.rs"
        if not generated.is_file():
            continue
        text = generated.read_text(encoding="utf-8", errors="replace")
        for address in pattern.findall(text):
            symbols.add(f"{batch_dir.name.split('_')[1]}:{address.lower()}")
        # Il nome del modulo è nel primo token del nome batch.
        parts = batch_dir.name.split("_")
        if len(parts) >= 2:
            module = parts[1]
        try:
            report_data = json.loads(report.read_text(encoding="utf-8"))
        except (OSError, ValueError):
            report_data = {}
        if report_data.get("functions", 0) == report_data.get("fully_supported_functions", -1):
            compiled.add(module)
        counts[module] += 1
    # Il modulo nel nome del batch può essere troncato; correggi con il ledger.
    ledger = read_json(LEDGER, {})
    compiled = {str(batch["module"]) for batch in ledger.get("batches", []) if batch.get("pcode_status") == "compiled"}
    # I simboli sono già nella forma modulo:indirizzo solo se il nome batch è esatto.
    # Ricostruisci la mappa modulo per ogni artifact usando il ledger.
    module_by_batch = {
        str(batch["batch"]): str(batch["module"])
        for batch in ledger.get("batches", [])
    }
    symbols = set()
    for report in sorted(ARTIFACTS.glob("*/gen_report.json")):
        batch_id = report.parent.name
        module = module_by_batch.get(batch_id, batch_id.split("_")[1] if "_" in batch_id else "")
        generated = report.parent / "generated.rs"
        if not generated.is_file():
            continue
        text = generated.read_text(encoding="utf-8", errors="replace")
        for address in pattern.findall(text):
            symbols.add(f"{module}:{address.lower()}")
    return symbols, compiled, dict(counts)


def build_reachability(
    canonical: dict[str, dict],
    aliases: list[dict],
    exports: dict[str, set[str]],
) -> tuple[dict[str, str], dict]:
    edges: dict[str, set[str]] = defaultdict(set)
    external_edges = Counter()
    xrefs_positive = 0
    indirect_sites = 0
    indirect_functions = 0
    pointer_tokens = 0
    callback_signatures = 0
    dispatch_labels = 0
    indirect_pattern = re.compile(
        r"\(\s*\*\s*(?:\(\s*code\s*\*\s*\)\s*)?[A-Za-z_][A-Za-z0-9_]*\s*\)"
    )
    pointer_pattern = re.compile(r"\bPTR_[A-Za-z0-9_]+\b")
    dispatch_pattern = re.compile(r"\bswitchD_[0-9A-Fa-f]+\b")
    for key, row in canonical.items():
        if int(row.get("xrefs") or 0) > 0:
            xrefs_positive += 1
        text = str(row.get("decompiled") or "")
        sites = len(indirect_pattern.findall(text))
        indirect_sites += sites
        if sites:
            indirect_functions += 1
        pointer_tokens += len(pointer_pattern.findall(text))
        if re.search(r"\bcode\s*\*", str(row.get("signature") or "")):
            callback_signatures += 1
        dispatch_labels += len(dispatch_pattern.findall(text))
        for callee in row.get("callees") or []:
            text = str(callee).lower()
            if text.startswith("external:"):
                external_edges[row["module"]] += 1
                continue
            target = f"{row['module']}:{text[-8:].zfill(8)}"
            if target in canonical:
                edges[key].add(target)
    roots = set()
    for key, row in canonical.items():
        if (row.get("name") or "") in ROOT_NAMES:
            roots.add(key)
        if row["address"] in exports.get(row["module"], set()):
            roots.add(key)
    # Le esportazioni sono già indirizzi; aggiungi solo quelle presenti.
    for module, addresses in exports.items():
        for address in addresses:
            key = f"{module}:{address}"
            if key in canonical:
                roots.add(key)
    reachable = set(roots)
    queue = deque(roots)
    while queue:
        current = queue.popleft()
        for nxt in edges.get(current, ()):
            if nxt not in reachable:
                reachable.add(nxt)
                queue.append(nxt)
    indirect = {
        alias["target_id"]
        for alias in aliases
        if alias.get("target_id") in canonical
    }
    status: dict[str, str] = {}
    for key in canonical:
        if key in reachable:
            status[key] = "REACHABLE_STATIC"
        elif key in indirect:
            status[key] = "REACHABLE_INDIRECT"
        else:
            status[key] = "REACHABILITY_UNKNOWN"
    graph = {
        "roots": sorted(roots),
        "edges": {key: sorted(value) for key, value in sorted(edges.items())},
        "external_edges": dict(external_edges),
        "counts": {
            name: sum(1 for value in status.values() if value == name)
            for name in REACHABILITY
        },
        "unreachable_proven": [],
        "trace_status": "NOT_EXECUTED",
        "sources": [
            "callees",
            "exports",
            "xrefs_count",
            "function_pointer_text",
            "dispatch_labels",
            "vtable_pointer_text",
            "callback_signature",
        ],
        "static_evidence": {
            "xrefs_positive": xrefs_positive,
            "indirect_call_sites": indirect_sites,
            "functions_with_indirect_calls": indirect_functions,
            "function_pointer_tokens": pointer_tokens,
            "callback_signatures": callback_signatures,
            "dispatch_labels": dispatch_labels,
        },
    }
    return status, graph


def load_exports(paths: dict[str, Path]) -> dict[str, set[str]]:
    exports: dict[str, set[str]] = {}
    if pefile is None:
        return exports
    for module, path in paths.items():
        try:
            pe = pefile.PE(str(path))
        except Exception:
            continue
        values = set()
        directory = getattr(pe, "DIRECTORY_ENTRY_EXPORT", None)
        symbols = getattr(directory, "symbols", []) if directory else []
        for symbol in symbols:
            values.add(f"{int(symbol.address):08x}")
        exports[module] = values
    return exports


def pe_version(pe) -> str:
    """Legge FileVersion/ProductVersion senza inventare versioni mancanti."""
    for fileinfo in getattr(pe, "FileInfo", []) or []:
        for entry in fileinfo:
            if getattr(entry, "Key", b"") != b"StringFileInfo":
                continue
            for table in getattr(entry, "StringTable", []) or []:
                values = getattr(table, "entries", {}) or {}
                for key in (b"FileVersion", b"ProductVersion"):
                    value = values.get(key)
                    if value:
                        return value.decode(errors="replace")
    return "unknown"


def dependency_catalog(paths: dict[str, Path]) -> dict:
    dlls: dict[str, dict] = {}
    modules: dict[str, dict] = {}
    if pefile is None:
        return {"modules": modules, "dlls": dlls}
    for module, path in paths.items():
        try:
            pe = pefile.PE(str(path))
        except Exception as exc:
            modules[module] = {"status": "PE_ERROR", "error": str(exc)}
            continue
        used = []
        for entry in getattr(pe, "DIRECTORY_ENTRY_IMPORT", []) or []:
            dll = entry.dll.decode(errors="replace").lower()
            names = []
            for imp in entry.imports:
                names.append(
                    imp.name.decode(errors="replace")
                    if imp.name
                    else f"#{imp.ordinal}"
                )
            used.append({"dll": dll, "imports": sorted(set(names))})
            entry_dll = dlls.setdefault(
                dll,
                {
                    "category": "os_api" if dll in OS_DLLS and dll not in LEGACY_DLLS else ("legacy_runtime" if dll in LEGACY_DLLS else "app_library"),
                    "allowlisted_os": dll in APPROVED_OS_DLLS or dll.startswith("api-ms-win-crt-"),
                    "used_by": [],
                    "imports": set(),
                },
            )
            entry_dll["used_by"].append(module)
            entry_dll["imports"].update(names)
        modules[module] = {
            "path": str(path),
            "version": pe_version(pe),
            "imports": used,
            "category": "app_library",
        }
    module_by_file = {
        Path(info["path"]).name.lower(): name
        for name, info in modules.items()
        if info.get("path")
    }
    app_edges = {
        name: {
            module_by_file[entry["dll"]]
            for entry in info.get("imports", [])
            if entry.get("dll") in module_by_file
            and module_by_file[entry["dll"]] != name
        }
        for name, info in modules.items()
        if info.get("path")
    }
    for name, info in modules.items():
        if not info.get("path"):
            continue
        closure = set()
        frontier = set(app_edges.get(name, set()))
        while frontier:
            current = frontier.pop()
            if current in closure:
                continue
            closure.add(current)
            frontier.update(app_edges.get(current, set()) - closure)
        info["app_dependencies"] = sorted(closure)
    for dll, info in dlls.items():
        info["used_by"] = sorted(set(info["used_by"]))
        info["imports"] = sorted(info["imports"])
        info["version"] = next(
            (
                module_info.get("version", "unknown")
                for module_info in modules.values()
                if Path(module_info.get("path", "")).name.lower() == str(dll).lower()
            ),
            "unknown",
        )
        info["decision"] = (
            "mantenere"
            if info["category"] == "os_api" and info["allowlisted_os"]
            else "verificare"
            if info["category"] == "os_api"
            else "reimplementare"
            if info["category"] == "legacy_runtime"
            else "verificare"
        )
    return {
        "modules": modules,
        "dlls": dict(sorted(dlls.items())),
        "approved_os": sorted(dll for dll, info in dlls.items() if info["category"] == "os_api" and info["allowlisted_os"]),
        "unapproved_os": sorted(dll for dll, info in dlls.items() if info["category"] == "os_api" and not info["allowlisted_os"]),
        "legacy_runtime": sorted(dll for dll, info in dlls.items() if info["category"] == "legacy_runtime"),
        "approved_os_count": sum(1 for info in dlls.values() if info["category"] == "os_api" and info["allowlisted_os"]),
        "unapproved_os_count": sum(1 for info in dlls.values() if info["category"] == "os_api" and not info["allowlisted_os"]),
        "legacy_runtime_count": sum(1 for info in dlls.values() if info["category"] == "legacy_runtime"),
        "version_status": "FileVersion/ProductVersion letti dai PE interni; unknown per DLL esterne non presenti in System",
        "transitive_status": "closure delle dipendenze tra librerie applicative interne; import delle DLL esterne non traversati",
    }


def reconcile(
    canonical: dict[str, dict],
    aliases: list[dict],
    retries: list[dict],
    total_rows: int,
    override: dict,
    ledger: dict,
    coverage: dict,
    proofs: list[dict],
) -> dict:
    override_by_key = {str(key).lower(): value for key, value in override.items()}
    status_counts = Counter(value.get("stato", "non_classificata") for value in override.values())
    coverage_rows = list(coverage.get("translated", {}).get("rows", []))
    coverage_keys = [str(row.get("key", "")).lower() for row in coverage_rows]
    coverage_key_set = set(coverage_keys)
    override_key_set = set(override_by_key)
    coverage_compila = sum(
        1 for row in coverage_rows if row.get("stato") == "compila"
    )
    coverage_delta = len(coverage_rows) - coverage_compila
    special_rows = [row for row in coverage_rows if row.get("stato") != "compila"]
    batch_accepted_sum = sum(
        int(batch.get("accepted", 0) or 0)
        for batch in ledger.get("batches", [])
    )
    special_records = []
    for row in special_rows:
        key = str(row.get("key", "")).lower()
        module, _, address = key.partition(":")
        batch = next(
            (
                item
                for item in ledger.get("batches", [])
                if str(item.get("module", "")).lower() == module
                and address in {str(value).lower() for value in item.get("addresses", [])}
            ),
            {},
        )
        canonical_row = canonical.get(key, {})
        special_records.append(
            {
                "id": key,
                "name": canonical_row.get("name"),
                "module": canonical_row.get("module", module),
                "address": canonical_row.get("address", address),
                "status": row.get("stato"),
                "reason": row.get("prova"),
                "batch": batch.get("batch"),
                "batch_module": batch.get("module"),
                "batch_functions": batch.get("functions"),
                "batch_accepted": batch.get("accepted"),
                "batch_pcode_status": batch.get("pcode_status"),
                "in_ledger_addresses": bool(batch),
                "in_canonical": key in canonical,
                "in_override": key in override_by_key,
                "coverage_key": row.get("key"),
            }
        )
    missing_overrides = sorted(set(override_by_key) - set(canonical))
    proof_addresses = Counter(str(row.get("address", "")).lower() for row in proofs)
    proof_missing = [
        row for row in proofs
        if not any(item["address"] == str(row.get("address", "")).lower() for item in canonical.values())
    ]
    canonical_by_address = defaultdict(list)
    for key, item in canonical.items():
        canonical_by_address[item["address"]].append(key)
    proof_unmapped = [
        row for row in proofs
        if str(row.get("address", "")).lower() not in canonical_by_address
    ]
    checks = {
        "rows_accounted": total_rows == len(canonical) + len(aliases) + len(retries),
        "canonical_matches_ledger": len(canonical) == int(ledger.get("totals", {}).get("functions", -1)),
        "override_accepted_matches_ledger": status_counts.get("compila", 0) == int(ledger.get("totals", {}).get("accepted", -1)),
        "coverage_accepted_matches_ledger": coverage.get("translated", {}).get("accepted") == ledger.get("totals", {}).get("accepted"),
        "coverage_rows_match_overrides": coverage_key_set == override_key_set,
        "coverage_rows_match_compila_plus_special": len(coverage_rows) == coverage_compila + len(special_rows),
        "coverage_accepted_matches_compila": coverage.get("translated", {}).get("accepted") == coverage_compila,
        "ledger_accepted_matches_batch_sum": ledger.get("totals", {}).get("accepted") == batch_accepted_sum,
        "coverage_delta_named": coverage_delta == len(special_records),
        "coverage_special_in_ledger": all(record["in_ledger_addresses"] for record in special_records),
        "coverage_special_not_accepted": all(record["status"] != "compila" for record in special_records),
        "proofs_match_ledger": len(proofs) == int(ledger.get("equivalence", {}).get("proven", -1)),
    }
    unexplained = [f"check fallito: {name}" for name, ok in checks.items() if not ok]
    return {
        "schema": "money-phase0-reconciliation/v1",
        "generated": read_json(V0 / "manifest.json", {}).get("created_at"),
        "counts": {
            "corpus_rows": total_rows,
            "canonical": len(canonical),
            "thunks": len(aliases),
            "retry_duplicates": len(retries),
            "coverage_rows": len(coverage_rows),
            "ledger_functions": ledger.get("totals", {}).get("functions"),
            "ledger_accepted": ledger.get("totals", {}).get("accepted"),
            "ledger_batch_accepted_sum": batch_accepted_sum,
            "ledger_batches": len(ledger.get("batches", [])),
            "override_total": len(override),
            "override_status": dict(status_counts),
            "coverage_accepted": coverage.get("translated", {}).get("accepted"),
            "coverage_compila": coverage_compila,
            "coverage_delta": coverage_delta,
            "coverage_integrated": coverage.get("translated", {}).get("integrated"),
            "coverage_equivalence": coverage.get("translated", {}).get("equivalence_proven"),
            "coverage_without_equivalence": coverage.get("translated", {}).get("accepted_without_equivalence"),
            "proofs": len(proofs),
        },
        "checks": checks,
        "discrepancies": unexplained,
        "coverage_delta": {
            "rows": len(coverage_rows),
            "accepted": coverage_compila,
            "delta": coverage_delta,
            "batch_accepted_sum": batch_accepted_sum,
            "records": special_records,
            "explanation": f"Le righe non compila sono presenti nel catalogo override ma sono escluse dal totale accettato; il ledger somma {coverage_compila} accettate sui batch.",
        },
        "missing_overrides": missing_overrides,
        "proof_address_duplicates": {key: count for key, count in proof_addresses.items() if count > 1},
        "proof_unmapped": proof_unmapped,
        "ledger_equivalence": ledger.get("equivalence", {}),
    }


def write_matrix(
    canonical: dict[str, dict],
    aliases: list[dict],
    overrides: dict,
    proofs_by_address: dict[str, dict],
    lifecycle: dict[str, str],
    reachability: dict[str, str],
    dependency: dict,
) -> dict:
    alias_targets = {alias["target_id"] for alias in aliases if alias.get("target_id")}
    rows = []
    for key in sorted(canonical, key=lambda value: (canonical[value]["module"], int(canonical[value]["address"], 16))):
        row = canonical[key]
        override = overrides.get(key) or overrides.get(key.lower()) or {}
        proof = proofs_by_address.get(row["address"]) or {}
        module_info = dependency.get("modules", {}).get(row["module"], {})
        lifecycle_value = lifecycle.get(key, "INVENTORIED")
        reach_value = reachability.get(key, "REACHABILITY_UNKNOWN")
        rows.append(
            {
                "id": key,
                "module": row["module"],
                "address": row["address"],
                "name": row["name"],
                "signature": row["signature"],
                "origin": "canonical",
                "lifecycle": lifecycle_value,
                "reachability": reach_value,
                "thunk_target": "",
                "thunk_method": "",
                "accepted": "yes" if override.get("stato") == "compila" else "no",
                "override_status": override.get("stato", ""),
                "proof": "yes" if proof.get("proof_ok") else "no",
                "integrated": "yes" if proof.get("linked") else "no",
                "call_sites": len(proof.get("call_sites", [])),
                "dependency_class": module_info.get("category", "app_library"),
                "decision": "verificare",
                "source": row["source"],
                "evidence": f"{row['source']}#{row['address']}",
            }
        )
    MATRIX.parent.mkdir(parents=True, exist_ok=True)
    with MATRIX.open("w", encoding="utf-8", newline="") as handle:
        writer = csv.DictWriter(handle, fieldnames=list(rows[0]) if rows else [])
        writer.writeheader()
        writer.writerows(rows)
    return {
        "rows": len(rows),
        "aliases": len(aliases),
        "alias_targets": len(alias_targets),
        "path": rel(MATRIX),
    }


def gate_reason_list(
    identity: dict,
    graph: dict,
    lifecycle_counts: Counter,
    reconciliation: dict,
    dependencies: dict,
) -> list[str]:
    reasons: list[str] = []
    if identity["unresolved"]:
        reasons.append(f"{identity['unresolved']} thunk irrisolti")
    if graph.get("trace_status") != "COMPLETE":
        reasons.append("tracing dinamico non eseguito: REACHABILITY_UNKNOWN non chiusi")
    if lifecycle_counts.get("INTEGRATED", 0) != identity["canonical"]:
        reasons.append(
            f"solo {lifecycle_counts.get('INTEGRATED', 0)}/{identity['canonical']} canoniche sono INTEGRATED"
        )
    if reconciliation["counts"]["coverage_without_equivalence"]:
        reasons.append(
            f"{reconciliation['counts']['coverage_without_equivalence']} accettate senza prova di equivalenza"
        )
    if dependencies.get("unapproved_os"):
        reasons.append(
            "DLL OS fuori allowlist: " + ", ".join(dependencies["unapproved_os"])
        )
    if dependencies.get("legacy_runtime"):
        reasons.append(
            f"{len(dependencies['legacy_runtime'])} runtime legacy da ricostruire o dichiarare non necessari"
        )
    return reasons


def write_final_report(
    identity: dict,
    reconciliation: dict,
    graph: dict,
    dependencies: dict,
    trace: dict,
    lifecycle_counts: Counter,
    reach_counts: Counter,
    gate_reasons: list[str],
    gate_status: str,
) -> None:
    v1_status = "BLOCKED" if identity["blockers"] or trace["status"] != "COMPLETE" else "VERIFIED"
    v0_manifest = read_json(V0 / "manifest.json", {})
    non_integrated = identity["canonical"] - lifecycle_counts.get("INTEGRATED", 0)
    without_equivalence = reconciliation["counts"]["coverage_without_equivalence"]
    unreachable = len(graph.get("unreachable_proven", []))
    unapproved = dependencies.get("unapproved_os", [])
    legacy = dependencies.get("legacy_runtime", [])
    checks_ok = all(reconciliation.get("checks", {}).values()) and not reconciliation.get("discrepancies")
    criteria = [
        {
            "id": "GATE_DEBT_ZERO",
            "title": "Debito zero per REACHABLE_* e REACHABILITY_UNKNOWN",
            "required": "Ogni canonica REACHABLE_STATIC, REACHABLE_INDIRECT, REACHABLE_DYNAMIC o REACHABILITY_UNKNOWN deve essere INTEGRATED",
            "status": "PASS" if non_integrated == 0 else "FAIL",
            "observed": {"canonical": identity["canonical"], "integrated": lifecycle_counts.get("INTEGRATED", 0), "non_integrated": non_integrated},
            "evidence": ["audit/phase0/v1/MATRICE_INTEGRAZIONE.csv", "audit/phase0/v1/identity.json"],
        },
        {
            "id": "GATE_UNREACHABLE_PROVEN",
            "title": "UNREACHABLE_PROVEN solo con prova",
            "required": "Nessun UNREACHABLE_PROVEN senza prova e API OS approvate",
            "status": "PASS" if unreachable == 0 else "FAIL",
            "observed": {"unreachable_proven": unreachable},
            "evidence": ["audit/phase0/v1/callgraph.json"],
        },
        {
            "id": "GATE_EQUIVALENCE",
            "title": "Equivalenza come gruppo chiuso",
            "required": "Ogni membro equivalente deve avere prova propria, rami coperti e nessuna eredità dal chiamante",
            "status": "PASS" if without_equivalence == 0 else "FAIL",
            "observed": {"proofs": reconciliation["counts"]["proofs"], "integrated": reconciliation["counts"]["coverage_integrated"], "accepted_without_equivalence": without_equivalence},
            "evidence": ["audit/phase0/v1/reconciliation.json", "audit/phase0/v1/identity.json"],
        },
        {
            "id": "GATE_LIVE_ORACLE",
            "title": "Oracolo originale live",
            "required": "Eseguibile originale live con fixture copiate; registrazioni solo regressione secondaria",
            "status": "PASS" if trace.get("status") == "COMPLETE" else "NOT_EXECUTED",
            "observed": {"trace_status": trace["status"], "fixture": trace.get("fixture"), "session": trace.get("session", {}).get("pid")},
            "evidence": ["audit/phase0/v1/trace.json", "audit/phase0/v1/trace_raw.jsonl"],
        },
        {
            "id": "TRACING_DYNAMIC",
            "title": "Tracing dinamico",
            "required": "Registrare target di call indirette, callback e dispatch con l'eseguibile originale live",
            "status": "PASS" if trace.get("status") == "COMPLETE" else "NOT_EXECUTED",
            "observed": {"trace_status": trace["status"], "targets": len(trace.get("targets", [])), "events": trace.get("session", {}).get("events")},
            "evidence": ["audit/phase0/v1/trace.json", "audit/phase0/v1/trace_raw.jsonl", "audit/phase0/v1/callgraph.json"],
        },
        {
            "id": "GATE_DLL_ALLOWLIST",
            "title": "Allowlist DLL esterne",
            "required": "Solo kernel32, user32, gdi32, ole32 e UCRT; MFC/MSVCRT/Jet/MSISAM/MSOFD ricostruiti o non necessari",
            "status": "PASS" if not unapproved and not legacy else "FAIL",
            "observed": {"unapproved_os": unapproved, "legacy_runtime": legacy},
            "evidence": ["audit/phase0/v1/dependencies.json"],
        },
        {
            "id": "SNAPSHOT_V0",
            "title": "Snapshot v0",
            "required": "Fotografia dell'albero di lavoro, immutabile, con hash, schema, timestamp e provenienza",
            "status": "PASS" if v0_manifest.get("sources") is not None else "FAIL",
            "observed": {"manifest_sha256": sha256_file(V0 / "manifest.json"), "sources": v0_manifest.get("counts", {}).get("sources"), "missing": v0_manifest.get("counts", {}).get("missing")},
            "evidence": ["audit/phase0/v0/manifest.json", "audit/phase0/v1/manifest.json"],
        },
        {
            "id": "SNAPSHOT_V1",
            "title": "Snapshot v1",
            "required": "Proiezione verificata e riproducibile degli output WP1-WP5",
            "status": v1_status,
            "observed": {"status": v1_status},
            "evidence": ["audit/phase0/v1/manifest.json", "audit/phase0/v1/SHA256SUMS"],
        },
        {
            "id": "CROSS_WP_COHERENCE",
            "title": "Coerenza incrociata WP1-WP5",
            "required": "Conteggi di identity, reconciliation, callgraph, dependencies e copertura allineati",
            "status": "PASS" if checks_ok else "FAIL",
            "observed": {"checks": reconciliation.get("checks", {}), "discrepancies": reconciliation.get("discrepancies", [])},
            "evidence": ["audit/phase0/v1/identity.json", "audit/phase0/v1/reconciliation.json", "audit/phase0/v1/callgraph.json", "audit/phase0/v1/dependencies.json"],
        },
        {
            "id": "GATE_FINAL",
            "title": "Gate tecnico finale",
            "required": "Nessun debito residuo e nessuna eccezione non provata",
            "status": gate_status,
            "observed": {"reasons": gate_reasons},
            "evidence": ["audit/phase0/v1/GATE_TECNICO_FINALE.md", "audit/phase0/REPORT_AUDIT_FASE0.md"],
        },
    ]
    data = {
        "schema": "money-phase0-final-report/v1",
        "generated": v0_manifest.get("created_at"),
        "phase": "Fase 0",
        "gate": {"status": gate_status, "reasons": gate_reasons},
        "criteria": criteria,
        "counts": {
            "corpus_rows": identity["total_rows"],
            "canonical": identity["canonical"],
            "aliases": identity["thunks"],
            "resolved_aliases": identity["resolved"],
            "unresolved_aliases": identity["unresolved"],
            "retry_duplicates": identity["retry_duplicates"],
            "coverage_rows": reconciliation["counts"]["coverage_rows"],
            "coverage_accepted": reconciliation["counts"]["coverage_accepted"],
            "coverage_delta": reconciliation["counts"]["coverage_delta"],
            "integrated": lifecycle_counts.get("INTEGRATED", 0),
            "lifecycle": dict(lifecycle_counts),
            "reachability": dict(reach_counts),
            "dependencies": {
                "total": len(dependencies.get("dlls", {})),
                "os_api": sum(1 for info in dependencies.get("dlls", {}).values() if info.get("category") == "os_api"),
                "legacy_runtime": len(legacy),
                "app_library": sum(1 for info in dependencies.get("dlls", {}).values() if info.get("category") == "app_library"),
                "unapproved_os": len(unapproved),
            },
        },
        "coverage_delta_records": reconciliation.get("coverage_delta", {}).get("records", []),
        "tracing": {
            "status": trace["status"],
            "reason": trace["reason"],
            "block": trace.get("block", {}),
            "binary": trace.get("binary", {}),
            "targets": trace.get("targets", []),
            "raw_log": trace.get("raw_log"),
            "fixture": trace.get("fixture", {}),
            "session": trace.get("session", {}),
            "installation": trace.get("installation", {}),
            "install_log": trace.get("install_log"),
            "prerequisites": [
                "eseguibile originale live in ../Money2000_Aggiornato/System",
                "fixture copiate con stato iniziale identico",
                "Frida server x86 raggiungibile su 127.0.0.1:27042",
                "harness Stalker con summary delle call reali",
            ],
            "command": "python tools/trace_phase0.py --binary ../Money2000_Aggiornato/System/msmoney.exe --out audit/phase0/work/wp4/trace.json",
            "command_available": False,
        },
        "snapshots": {
            "v0": {"status": "PASS", "manifest": "audit/phase0/v0/manifest.json", "manifest_sha256": sha256_file(V0 / "manifest.json"), "counts": v0_manifest.get("counts", {})},
            "v1": {"status": v1_status, "manifest": "audit/phase0/v1/manifest.json", "manifest_sha256_owner": "audit/phase0/v1/manifest.json"},
        },
        "work_packages": {
            "WP1": {"status": "PASS" if not identity["blockers"] else "BLOCKED", "evidence": ["audit/phase0/v1/identity.json"]},
            "WP2": {"status": "PASS" if checks_ok else "BLOCKED", "evidence": ["audit/phase0/v1/reconciliation.json"]},
            "WP3": {"status": "PASS", "evidence": ["audit/phase0/v1/callgraph.json"]},
            "WP4": {
                "status": "PASS" if trace.get("status") == "COMPLETE" else "NOT_EXECUTED",
                "evidence": ["audit/phase0/v1/trace.json"],
            },
            "WP5": {"status": "PASS", "evidence": ["audit/phase0/v1/dependencies.json"]},
            "WP6": {"status": v1_status, "evidence": ["audit/phase0/v1/manifest.json"]},
        },
    }
    write_json(FINAL_REPORT_JSON, data)
    lines = [
        "# Fase 0 — Rapporto finale",
        "",
        f"Generato: `{data['generated']}`",
        "",
        f"**Verdetto: {gate_status}** · snapshot v1: `{v1_status}`",
        "",
        "## Criteri di gate",
        "",
        "| ID | Criterio | Esito | Evidenza |",
        "|---|---|---|---|",
    ]
    for item in criteria:
        evidence = "; ".join(f"`{path}`" for path in item["evidence"])
        lines.append(f"| `{item['id']}` | {item['title']} | **{item['status']}** | {evidence} |")
    lines += [
        "",
        "## Conteggi incrociati",
        "",
        "| Voce | Valore |",
        "|---|---:|",
        f"| Righe corpus | {data['counts']['corpus_rows']} |",
        f"| Canoniche | {data['counts']['canonical']} |",
        f"| Alias | {data['counts']['aliases']} |",
        f"| Alias risolti | {data['counts']['resolved_aliases']} |",
        f"| Alias irrisolti | {data['counts']['unresolved_aliases']} |",
        f"| Duplicati retry_* | {data['counts']['retry_duplicates']} |",
        f"| Righe copertura | {data['counts']['coverage_rows']} |",
        f"| Accettate copertura | {data['counts']['coverage_accepted']} |",
        f"| Delta copertura | {data['counts']['coverage_delta']} |",
        f"| INTEGRATED | {data['counts']['integrated']} |",
        f"| DLL inventariate | {data['counts']['dependencies']['total']} |",
        f"| DLL OS fuori allowlist | {data['counts']['dependencies']['unapproved_os']} |",
        f"| Runtime legacy | {data['counts']['dependencies']['legacy_runtime']} |",
        "",
        "## Delta copertura",
        "",
    ]
    for item in data["coverage_delta_records"]:
        lines.append(f"- `{item['id']}` — `{item['status']}` — batch `{item['batch']}` — {item['reason']}")
    trace_block = data["tracing"].get("block", {})
    binary_info = data["tracing"].get("binary") or trace_block.get("binary", {})
    lines += [
        "",
        "## Tracing",
        "",
        f"- stato: `{data['tracing']['status']}`",
        f"- motivo: {data['tracing']['reason']}",
    ]
    if data["tracing"]["status"] == "COMPLETE":
        session = data["tracing"].get("session", {})
        lines += [
            f"- binario: `{binary_info.get('path')}` (exists: `{binary_info.get('exists')}`, size: `{binary_info.get('size')}`)",
            f"- fixture: `{data['tracing'].get('fixture', {}).get('path')}` (sha256 iniziale: `{data['tracing'].get('fixture', {}).get('sha256')}`; copia di lavoro, il processo può modificarla)",
            f"- tracer: {trace_block.get('tracer_requested') or 'Frida Stalker'}",
            f"- sessione: pid `{session.get('pid')}`, thread seguiti `{len(session.get('followed_threads', []))}`, eventi `{session.get('events')}`",
            f"- target mappati: `{len(data['tracing'].get('targets', []))}`; log grezzo: `{data['tracing'].get('raw_log')}`",
            f"- installazione tracer: `{data['tracing'].get('install_log')}`; Frida server x86 remoto; helper locale x64 fallito con `error 225` (non usato).",
            "- classificazione: `REACHABLE_DYNAMIC` solo per i target osservati che erano `REACHABILITY_UNKNOWN`; nessun `UNREACHABLE_PROVEN` assegnato.",
        ]
    else:
        lines += [
            f"- binario: `{binary_info.get('path')}` (exists: `{binary_info.get('exists')}`, size: `{binary_info.get('size')}`)",
            f"- tracer richiesto: {trace_block.get('tracer_requested')}",
            f"- componenti mancanti: {', '.join(trace_block.get('missing', [])) or 'nessuno'}",
            f"- comando previsto: `{data['tracing']['command']}`",
            "- disponibilità comando: `False` (harness non ancora presente)",
            "- comandi tentati:",
        ]
        for attempt in trace_block.get("attempted_commands", []):
            detail = attempt.get("stderr") or attempt.get("error") or attempt.get("stdout") or ""
            lines.append(
                f"  - `{attempt.get('command')}` → exit `{attempt.get('exit_code')}`; "
                f"output: `{detail[:500]}`"
            )
    lines += [
        "- prerequisiti: " + "; ".join(data["tracing"]["prerequisites"]),
        "",
        "## Snapshot",
        "",
        f"- v0: **{data['snapshots']['v0']['status']}**, manifest `{data['snapshots']['v0']['manifest_sha256']}`",
        f"- v1: **{data['snapshots']['v1']['status']}**, hash in `{data['snapshots']['v1']['manifest_sha256_owner']}`",
        "",
    ]
    FINAL_REPORT.write_text("\n".join(lines) + "\n", encoding="utf-8")


def write_reports(
    canonical: dict[str, dict],
    aliases: list[dict],
    retries: list[dict],
    identity: dict,
    reconciliation: dict,
    graph: dict,
    dependencies: dict,
    lifecycle: dict[str, str],
    reachability: dict[str, str],
    trace: dict,
) -> None:
    status_counts = Counter(lifecycle.values())
    reach_counts = Counter(reachability.values())
    by_module = Counter(row["module"] for row in canonical.values())
    dependency_counts = Counter(info["category"] for info in dependencies.get("dlls", {}).values())
    coverage_delta = reconciliation.get("coverage_delta", {})
    trace_block = trace.get("block", {})
    gate_reasons = gate_reason_list(identity, graph, status_counts, reconciliation, dependencies)
    gate_status = "FAIL" if gate_reasons else "PASS"
    if trace.get("status") == "COMPLETE":
        trace_md = (
            "## Tracing\n\n"
            f"- stato: `{trace['status']}`\n- motivo: {trace['reason']}\n"
            f"- sessione: pid `{trace.get('session', {}).get('pid')}`, "
            f"eventi `{trace.get('session', {}).get('events')}`, "
            f"target mappati `{len(trace.get('targets', []))}`\n"
            f"- log grezzo: `{trace.get('raw_log')}`\n"
            "- classificazione: `REACHABLE_DYNAMIC` solo per i target osservati; "
            "`UNREACHABLE_PROVEN` invariato a zero.\n\n"
        )
    else:
        trace_md = (
            "## Tracing\n\n"
            f"- stato: `{trace['status']}`\n- motivo: {trace['reason']}\n"
            f"- binario: `{trace_block.get('binary', {}).get('path')}` "
            f"(exists: `{trace_block.get('binary', {}).get('exists')}`, "
            f"size: `{trace_block.get('binary', {}).get('size')}`)\n"
            f"- componenti mancanti: {', '.join(trace_block.get('missing', [])) or 'nessuno'}\n"
            f"- comando previsto: `{trace_block.get('command')}`\n"
            "- comandi tentati: " + "; ".join(
                f"`{item.get('command')}` (exit `{item.get('exit_code')}`)"
                for item in trace_block.get("attempted_commands", [])
            ) + "\n\n"
        )

    REPORT.write_text(
        "# Report audit Fase 0\n\n"
        f"Generato: `{read_json(V0 / 'manifest.json', {}).get('created_at')}`\n\n"
        "## Totali\n\n"
        "| Voce | Valore |\n|---|---:|\n"
        f"| Righe corpus | {identity['total_rows']} |\n"
        f"| Canoniche | {identity['canonical']} |\n"
        f"| Thunk/alias | {len(aliases)} |\n"
        f"| Duplicati `retry_*` | {len(retries)} |\n"
        f"| Thunk risolti | {identity['resolved']} |\n"
        f"| Thunk irrisolti | {identity['unresolved']} |\n"
        f"| Override | {reconciliation['counts']['override_total']} |\n"
        f"| Prove di equivalenza | {reconciliation['counts']['proofs']} |\n"
        f"| Righe copertura | {coverage_delta.get('rows')} |\n"
        f"| Accettate copertura | {coverage_delta.get('accepted')} |\n"
        f"| Delta copertura | {coverage_delta.get('delta')} |\n\n"
        "## Riconciliazione\n\n"
        + "\n".join(
            f"- `{key}`: {'OK' if value else 'FAIL'}"
            for key, value in reconciliation["checks"].items()
        )
        + "\n\n"
        "## Delta copertura\n\n"
        f"Righe: **{coverage_delta.get('rows')}**; accettate: **{coverage_delta.get('accepted')}**; "
        f"delta: **{coverage_delta.get('delta')}**; somma `accepted` dei "
        f"{reconciliation['counts']['ledger_batches']} batch: "
        f"**{coverage_delta.get('batch_accepted_sum')}**.\n\n"
        + ("\n".join(
            f"- `{item.get('id')}` — `{item.get('status')}` — batch `{item.get('batch')}` "
            f"({item.get('batch_functions')} funzioni, {item.get('batch_accepted')} accettate) — "
            f"{item.get('reason')}"
            for item in coverage_delta.get("records", [])
        ) or "- nessun record: delta zero")
        + "\n\n"
        "## Discrepanze\n\n"
        + ("\n".join(
            f"- `{item['id']}`: {item['detail']}"
            for item in reconciliation.get("discrepancies", [])
        ) or "- nessuna")
        + "\n\n"
        "## Reachability\n\n"
        + "\n".join(f"- `{key}`: {value}" for key, value in sorted(reach_counts.items()))
        + "\n\n"
        "## Lifecycle\n\n"
        + "\n".join(f"- `{key}`: {value}" for key, value in sorted(status_counts.items()))
        + "\n\n"
        "## Moduli\n\n"
        + "\n".join(f"- `{key}`: {value}" for key, value in sorted(by_module.items()))
        + "\n\n"
        "## Dipendenze\n\n"
        f"- DLL inventariate: {len(dependencies.get('dlls', {}))}\n"
        f"- `os_api`: {dependency_counts.get('os_api', 0)}\n"
        f"- `legacy_runtime`: {dependency_counts.get('legacy_runtime', 0)}\n"
        f"- `app_library`: {dependency_counts.get('app_library', 0)}\n"
        f"- OS approvati: {', '.join(dependencies.get('approved_os', [])) or 'nessuno'}\n"
        f"- OS fuori allowlist: {', '.join(dependencies.get('unapproved_os', [])) or 'nessuno'}\n"
        f"- Runtime legacy: {', '.join(dependencies.get('legacy_runtime', [])) or 'nessuno'}\n\n"
        f"- Versioni note: {sum(1 for info in dependencies.get('dlls', {}).values() if info.get('version') != 'unknown')}/{len(dependencies.get('dlls', {}))}\n"
        f"- Moduli con dipendenze applicative: {sum(1 for info in dependencies.get('modules', {}).values() if info.get('app_dependencies'))}\n\n"
        + trace_md
        + "## Gate\n\n"
        f"**{gate_status}**\n\n"
        + ("\n".join(f"- {reason}" for reason in gate_reasons) or "- nessun debito residuo")
        + "\n",
        encoding="utf-8",
    )

    INVENTORY.write_text(
        "# Inventario funzioni\n\n"
        f"Canoniche: **{len(canonical)}**. Alias: **{len(aliases)}**. "
        f"Duplicati: **{len(retries)}**.\n\n"
        f"Copertura: **{coverage_delta.get('rows')}** righe, "
        f"**{coverage_delta.get('accepted')}** accettate, "
        f"delta **{coverage_delta.get('delta')}** nominato nel report.\n\n"
        "| Modulo | Funzioni |\n|---|---:|\n"
        + "\n".join(f"| `{module}` | {count} |" for module, count in sorted(by_module.items()))
        + "\n\n"
        "La matrice completa è in `audit/phase0/MATRICE_INTEGRAZIONE.csv`.\n",
        encoding="utf-8",
    )
    CALLGRAPH_MD.write_text(
        "# Call graph statico\n\n"
        f"- Radici: **{len(graph['roots'])}**\n"
        f"- Nodi raggiungibili staticamente: **{reach_counts.get('REACHABLE_STATIC', 0)}**\n"
        f"- Nodi raggiungibili indirettamente: **{reach_counts.get('REACHABLE_INDIRECT', 0)}**\n"
        f"- Nodi raggiungibili dinamicamente: **{reach_counts.get('REACHABLE_DYNAMIC', 0)}**\n"
        f"- Nodi con raggiungibilità incerta: **{reach_counts.get('REACHABILITY_UNKNOWN', 0)}**\n"
        f"- Archi interni: **{sum(len(v) for v in graph['edges'].values())}**\n"
        f"- Tracing: **{graph['trace_status']}**\n\n"
        "## Evidenza statica\n\n"
        f"- Funzioni con xref > 0: **{graph['static_evidence']['xrefs_positive']}**\n"
        f"- Siti di chiamata indiretta nel testo decompilato: **{graph['static_evidence']['indirect_call_sites']}** "
        f"su **{graph['static_evidence']['functions_with_indirect_calls']}** funzioni\n"
        f"- Token `PTR_*` (function pointer/vtable): **{graph['static_evidence']['function_pointer_tokens']}**\n"
        f"- Firme con callback `code *`: **{graph['static_evidence']['callback_signatures']}**\n"
        f"- Etichette di dispatch: **{graph['static_evidence']['dispatch_labels']}**\n"
        "- Sorgenti: `callees`, export, xrefs, function pointer, dispatch, vtable, callback\n\n"
        "Gli archi nominati derivano da `callees` ed export; xref, function pointer, "
        "dispatch, vtable e callback restano evidenza statica e non vengono promossi "
        "ad archi senza un target risolto.\n\n"
        + (
            "`UNREACHABLE_PROVEN` resta zero: il tracing ha osservato solo presenze, "
            "non l'assenza di ogni riferimento dinamico.\n"
            if trace.get("status") == "COMPLETE"
            else "`UNREACHABLE_PROVEN` non è assegnato: senza tracing non esiste prova "
            "dell'assenza di riferimenti dinamici.\n"
        ),
        encoding="utf-8",
    )
    GATE.write_text(
        "# Gate tecnico finale — Fase 0\n\n"
        f"Esito: **{gate_status}**\n\n"
        "| Requisito | Valore |\n|---|---:|\n"
        f"| Canoniche | {len(canonical)} |\n"
        f"| INTEGRATED | {status_counts.get('INTEGRATED', 0)} |\n"
        f"| UNREACHABLE_PROVEN | {reach_counts.get('UNREACHABLE_PROVEN', 0)} |\n"
        f"| REACHABILITY_UNKNOWN | {reach_counts.get('REACHABILITY_UNKNOWN', 0)} |\n"
        f"| Thunk irrisolti | {identity['unresolved']} |\n"
        f"| Accettate senza equivalenza | {reconciliation['counts']['coverage_without_equivalence']} |\n"
        f"| Righe copertura | {coverage_delta.get('rows')} |\n"
        f"| Delta copertura | {coverage_delta.get('delta')} |\n"
        f"| DLL OS fuori allowlist | {len(dependencies.get('unapproved_os', []))} |\n"
        f"| Runtime legacy | {dependency_counts.get('legacy_runtime', 0)} |\n"
        f"| Tracing | {trace['status']} |\n\n"
        "## Motivi del FAIL\n\n"
        + ("\n".join(f"- {reason}" for reason in gate_reasons) or "- nessuno")
        + "\n\n"
        "Nessuna eccezione è stata accettata per funzioni raggiungibili o con "
        "raggiungibilità incerta.\n",
        encoding="utf-8",
    )
    write_final_report(
        identity,
        reconciliation,
        graph,
        dependencies,
        trace,
        status_counts,
        reach_counts,
        gate_reasons,
        gate_status,
    )


def stable_hash(paths: list[Path]) -> str:
    digest = hashlib.sha256()
    for path in sorted(paths):
        digest.update(rel(path).encode("utf-8"))
        digest.update(b"\0")
        digest.update(sha256_file(path).encode("ascii"))
        digest.update(b"\n")
    return digest.hexdigest()


def md_table(text: str, heading: str) -> dict[str, str]:
    """Legge una tabella Markdown a due colonne sotto un titolo."""
    if heading not in text:
        return {}
    body = text.split(heading, 1)[1]
    rows: dict[str, str] = {}
    for line in body.splitlines():
        if line.startswith("|"):
            cells = [cell.strip() for cell in line.strip().strip("|").split("|")]
            if len(cells) < 2 or cells[0] in {"Voce", "Requisito"}:
                continue
            if set(cells[0]) <= {"-", ":"}:
                continue
            rows[cells[0]] = cells[1]
        elif rows:
            break
    return rows


def md_list(text: str, heading: str) -> list[str]:
    if heading not in text:
        return []
    body = text.split(heading, 1)[1]
    return [line[2:].strip() for line in body.splitlines() if line.startswith("- ")]


def validate_artifacts() -> list[str]:
    """Verifica che report, CSV e JSON siano la stessa fotografia dei dati."""
    errors: list[str] = []

    def check(condition: bool, message: str) -> None:
        if not condition:
            errors.append(message)

    matrix = list(csv.DictReader(MATRIX.open(encoding="utf-8")))
    identity = read_json(V1 / "identity.json", {})
    reconciliation = read_json(V1 / "reconciliation.json", {})
    graph = read_json(V1 / "callgraph.json", {})
    dependencies = read_json(V1 / "dependencies.json", {})
    trace = read_json(V1 / "trace.json", {})
    coverage = read_json(COVERAGE, {})
    ledger = read_json(LEDGER, {})
    overrides = read_json(OVERRIDES, {})
    manifest = read_json(V1 / "manifest.json", {})
    report = REPORT.read_text(encoding="utf-8")
    inventory = INVENTORY.read_text(encoding="utf-8")
    callgraph_md = CALLGRAPH_MD.read_text(encoding="utf-8")
    gate = GATE.read_text(encoding="utf-8")

    ids = [row["id"] for row in matrix]
    lifecycle = Counter(row["lifecycle"] for row in matrix)
    reachability = Counter(row["reachability"] for row in matrix)
    accepted = Counter(row["accepted"] for row in matrix)
    integrated = Counter(row["integrated"] for row in matrix)
    modules = Counter(row["module"] for row in matrix)
    blank = [
        (row["id"], field)
        for row in matrix
        for field in ("origin", "lifecycle", "reachability", "dependency_class")
        if not row[field]
    ]
    canonical_expected = identity.get("canonical")
    accepted_expected = ledger.get("totals", {}).get("accepted")
    integrated_expected = coverage.get("translated", {}).get("equivalence_linked")
    batch_accepted_sum = sum(int(batch.get("accepted", 0) or 0) for batch in ledger.get("batches", []))
    check(len(matrix) == canonical_expected, f"matrice: {len(matrix)} righe, attese {canonical_expected}")
    check(len(set(ids)) == len(ids), "matrice: ID duplicati")
    check(not blank, f"matrice: campi vuoti {blank[:3]}")
    check(sum(lifecycle.values()) == len(matrix), "lifecycle: totale non coincide")
    check(sum(lifecycle.values()) == lifecycle["COMPILES"] + lifecycle["INTEGRATED"], "lifecycle: stati inattesi")
    check(lifecycle["INTEGRATED"] == integrated_expected, f"lifecycle INTEGRATED={lifecycle['INTEGRATED']}")
    check(sum(reachability.values()) == len(matrix), "reachability: totale non coincide")
    check(reachability["UNREACHABLE_PROVEN"] == 0, "reachability: UNREACHABLE_PROVEN non zero")
    check(accepted["yes"] == accepted_expected, f"matrice accettate={accepted['yes']}")
    check(integrated["yes"] == integrated_expected, f"matrice integrate={integrated['yes']}")

    corpus_total = sum(
        1
        for path in sorted(CORPUS.glob("*.jsonl"))
        for line in path.read_text(encoding="utf-8").splitlines()
        if line.strip()
    )
    aliases = list(identity.get("aliases", []))
    retry_rows = list(identity.get("retry", []))
    resolved_statuses = {"resolved", "resolved_canonical", "resolved_external", "resolved_external_symbol"}
    check(identity.get("total_rows") == corpus_total, "identity: righe corpus")
    check(identity.get("canonical") == len(matrix), "identity: canoniche")
    check(identity.get("thunks") == len(aliases), "identity: alias")
    check(identity.get("retry_duplicates") == len(retry_rows), "identity: retry")
    check(identity.get("total_rows") == identity.get("canonical") + identity.get("thunks") + identity.get("retry_duplicates"), "identity: equazione totali")
    check(identity.get("resolved") == sum(1 for alias in aliases if alias.get("status") in resolved_statuses), "identity: alias risolti")
    check(identity.get("unresolved") == sum(1 for alias in aliases if alias.get("status") not in resolved_statuses), "identity: alias irrisolti")
    check(sum(identity.get("alias_status", {}).values()) == len(aliases), "identity: somma alias_status")
    check(all(item.get("fingerprint_equal") for item in retry_rows), "identity: retry non identici")
    check(identity.get("unique_module_address") is True, "identity: chiavi (modulo, indirizzo) duplicate")
    check(not identity.get("cycle_aliases"), "identity: alias ciclici")
    check(not identity.get("ambiguous_aliases"), "identity: alias ambigui")
    check(not identity.get("unresolved_aliases"), "identity: unresolved_aliases non vuoto")
    check(all(alias.get("id") and alias.get("address") and alias.get("destination") and alias.get("proof", {}).get("method") for alias in aliases), "identity: alias senza id/indirizzo/destinazione/prova")
    check(identity.get("alias_proofs", {}).get("with_id") == len(aliases), "identity: alias_proofs id")
    check(identity.get("alias_proofs", {}).get("with_address") == len(aliases), "identity: alias_proofs address")
    check(identity.get("alias_proofs", {}).get("with_destination") == len(aliases), "identity: alias_proofs destination")
    check(identity.get("alias_proofs", {}).get("with_proof") == len(aliases), "identity: alias_proofs proof")

    coverage_rows = list(coverage.get("translated", {}).get("rows", []))
    coverage_special = [
        (row.get("key"), row.get("stato"))
        for row in coverage_rows
        if row.get("stato") != "compila"
    ]
    delta = reconciliation.get("coverage_delta", {})
    named = [(item.get("id"), item.get("status")) for item in delta.get("records", [])]
    coverage_accepted = sum(1 for row in coverage_rows if row.get("stato") == "compila")
    check(len(coverage_rows) == len(overrides), "coverage: righe")
    check(coverage_accepted == accepted_expected, "coverage: accettate")
    check(ledger.get("totals", {}).get("accepted") == accepted_expected, "ledger: accettate")
    check(batch_accepted_sum == accepted_expected, "ledger: somma accepted per batch")
    check(len(named) == len(coverage_special) == delta.get("delta") == len(coverage_rows) - coverage_accepted, "coverage: delta non nominato")
    check(named == coverage_special, "coverage: record speciali diversi")
    for item in delta.get("records", []):
        check(item.get("in_canonical") is True, f"coverage: {item.get('id')} non canonica")
        check(item.get("in_override") is True, f"coverage: {item.get('id')} non in override")
        check(item.get("batch") is not None, f"coverage: {item.get('id')} senza batch")
        check(item.get("status") in {"blocco interno", "label di switch"}, f"coverage: stato inatteso {item.get('id')}")
    check(all(value is True for value in reconciliation.get("checks", {}).values()), "reconciliation: check fallito")
    check(not reconciliation.get("discrepancies"), "reconciliation: discrepanze residue")

    expected_reachability = {name: reachability.get(name, 0) for name in REACHABILITY}
    check(graph.get("counts") == expected_reachability, "callgraph: conteggi reachability diversi dalla matrice")
    check(set(graph.get("counts", {})) == set(REACHABILITY), "callgraph: chiavi reachability incomplete")
    check(graph.get("unreachable_proven") == [], "callgraph: UNREACHABLE_PROVEN non vuoto")
    trace_block = trace.get("block", {})
    if trace.get("status") == "COMPLETE":
        check(graph.get("trace_status") == "COMPLETE", "callgraph: trace status")
        check(trace.get("binary", {}).get("exists") is True, "tracing: binario non trovato")
        check("msmoney.exe" in str(trace.get("binary", {}).get("path")), "tracing: percorso binario")
        check(trace.get("fixture", {}).get("exists") is True, "tracing: fixture assente")
        check(bool(trace.get("targets")), "tracing: nessun target osservato")
        check(trace.get("session", {}).get("attached") is True, "tracing: attach non riuscito")
        check(trace.get("session", {}).get("events", 0) > 0, "tracing: nessun evento")
        check((V1 / "trace_raw.jsonl").is_file() and (V1 / "trace_raw.jsonl").stat().st_size > 0, "tracing: raw log assente")
        check((V1 / "trace_session.json").is_file(), "tracing: session log assente")
        check((V1 / "trace_install.json").is_file(), "tracing: install log assente")
        install = trace.get("installation", {})
        check(install.get("install_attempted") is True, "tracing: installazione non provata")
        check(any(item.get("exit_code") == 0 and "pip install" in item.get("command", "") for item in install.get("commands", [])), "tracing: pip install")
        check(install.get("working_path", {}).get("attach") is True, "tracing: path server non provato")
        check(trace.get("unreachable_proven") == [], "tracing: UNREACHABLE_PROVEN inventato")
    else:
        check(trace.get("status") == "NOT_EXECUTED", "trace: stato inatteso")
        check(graph.get("trace_status") == "NOT_EXECUTED", "callgraph: trace status")
        check(trace_block.get("binary", {}).get("exists") is True, "tracing: binario non trovato")
        check("msmoney.exe" in str(trace_block.get("binary", {}).get("path")), "tracing: percorso binario")
        check(trace_block.get("script_available") is False, "tracing: harness inatteso")
        check("tools/trace_phase0.py" in trace_block.get("missing", []), "tracing: harness non registrato")
        check("python:frida" in trace_block.get("missing", []), "tracing: modulo frida non registrato")
        check("frida" in trace_block.get("missing", []), "tracing: frida non registrato")
        check("frida-trace" in trace_block.get("missing", []), "tracing: frida-trace non registrato")
        attempts = trace_block.get("attempted_commands", [])
        check(len(attempts) == 3, "tracing: comandi tentati incompleti")
        check(any(item.get("exit_code") == 2 and "trace_phase0.py" in item.get("command", "") for item in attempts), "tracing: exit code harness")
        check(all(item.get("exit_code") is None and "FileNotFoundError" in item.get("error", "") for item in attempts[1:]), "tracing: exit code tracer")

    dlls = dependencies.get("dlls", {})
    dependency_classes = Counter(info.get("category") for info in dlls.values())
    check(len(dlls) == 48, f"dipendenze: {len(dlls)} DLL")
    check(dependency_classes == Counter({"os_api": 16, "legacy_runtime": 9, "app_library": 23}), "dipendenze: classi")
    check(len(dependencies.get("approved_os", [])) == 4, "dipendenze: OS approvati")
    check(len(dependencies.get("unapproved_os", [])) == 12, "dipendenze: OS fuori allowlist")
    check(len(dependencies.get("legacy_runtime", [])) == 9, "dipendenze: runtime legacy")
    known_versions = sum(1 for info in dlls.values() if info.get("version") != "unknown")
    app_modules = sum(1 for info in dependencies.get("modules", {}).values() if info.get("app_dependencies"))
    check(f"- Versioni note: {known_versions}/{len(dlls)}" in report, "report: versioni DLL")
    check(f"- Moduli con dipendenze applicative: {app_modules}" in report, "report: dipendenze transitive")

    report_rows = md_table(report, "## Totali")
    for label, value in {
        "Righe corpus": identity.get("total_rows"),
        "Canoniche": canonical_expected,
        "Thunk/alias": identity.get("thunks"),
        "Duplicati `retry_*`": identity.get("retry_duplicates"),
        "Thunk risolti": identity.get("resolved"),
        "Thunk irrisolti": identity.get("unresolved"),
        "Override": len(overrides),
        "Prove di equivalenza": coverage.get("translated", {}).get("equivalence_proven"),
        "Righe copertura": len(coverage_rows),
        "Accettate copertura": accepted_expected,
        "Delta copertura": len(coverage_rows) - coverage_accepted,
    }.items():
        check(report_rows.get(label) == str(value), f"report: {label}={report_rows.get(label)}")
    for key, value in reachability.items():
        check(f"- `{key}`: {value}" in report, f"report: reachability {key}")
    for key, value in lifecycle.items():
        check(f"- `{key}`: {value}" in report, f"report: lifecycle {key}")
    check(f"- DLL inventariate: {len(dlls)}" in report, "report: DLL totali")
    for key, value in dependency_classes.items():
        check(f"- `{key}`: {value}" in report, f"report: dipendenza {key}")
    for item in delta.get("records", []):
        check(item.get("id", "") in report, f"report: delta {item.get('id')}")
        check(item.get("batch", "") in report, f"report: batch {item.get('id')}")
    check(f"- stato: `{trace.get('status')}`" in report, "report: tracing")

    expected_reasons = []
    if identity.get("unresolved"):
        expected_reasons.append(f"{identity['unresolved']} thunk irrisolti")
    if graph.get("trace_status") != "COMPLETE":
        expected_reasons.append("tracing dinamico non eseguito: REACHABILITY_UNKNOWN non chiusi")
    if lifecycle.get("INTEGRATED", 0) != len(matrix):
        expected_reasons.append(f"solo {lifecycle.get('INTEGRATED', 0)}/{len(matrix)} canoniche sono INTEGRATED")
    if reconciliation.get("counts", {}).get("coverage_without_equivalence"):
        expected_reasons.append(f"{reconciliation['counts']['coverage_without_equivalence']} accettate senza prova di equivalenza")
    if dependencies.get("unapproved_os"):
        expected_reasons.append("DLL OS fuori allowlist: " + ", ".join(dependencies["unapproved_os"]))
    if dependencies.get("legacy_runtime"):
        expected_reasons.append(f"{len(dependencies['legacy_runtime'])} runtime legacy da ricostruire o dichiarare non necessari")
    check(md_list(report, "## Gate") == expected_reasons, "report: motivi gate diversi")
    check(md_list(gate, "## Motivi del FAIL") == expected_reasons, "gate: motivi diversi")

    gate_rows = md_table(gate, "| Requisito | Valore |")
    expected_gate = {
        "Canoniche": str(len(matrix)),
        "INTEGRATED": str(lifecycle.get("INTEGRATED", 0)),
        "UNREACHABLE_PROVEN": str(reachability.get("UNREACHABLE_PROVEN", 0)),
        "REACHABILITY_UNKNOWN": str(reachability.get("REACHABILITY_UNKNOWN", 0)),
        "Thunk irrisolti": str(identity.get("unresolved")),
        "Accettate senza equivalenza": str(reconciliation.get("counts", {}).get("coverage_without_equivalence")),
        "Righe copertura": str(len(coverage_rows)),
        "Delta copertura": str(delta.get("delta")),
        "DLL OS fuori allowlist": str(len(dependencies.get("unapproved_os", []))),
        "Runtime legacy": str(dependency_classes.get("legacy_runtime", 0)),
        "Tracing": str(trace.get("status")),
    }
    for key, value in expected_gate.items():
        check(gate_rows.get(key) == value, f"gate: {key}={gate_rows.get(key)}")
    check(f"Esito: **{'FAIL' if expected_reasons else 'PASS'}**" in gate, "gate: esito")
    report_gate = report.split("## Gate", 1)[1] if "## Gate" in report else ""
    check(f"**{'FAIL' if expected_reasons else 'PASS'}**" in report_gate, "report: esito")

    check(f"Canoniche: **{len(matrix)}**. Alias: **{len(aliases)}**. Duplicati: **{len(retry_rows)}**." in inventory, "inventory: totali")
    check(f"Copertura: **{len(coverage_rows)}** righe, **{accepted_expected}** accettate, delta **{delta.get('delta')}**" in inventory, "inventory: copertura")
    inventory_modules = dict(re.findall(r"^\| `([^`]+)` \| (\d+) \|$", inventory, re.M))
    check({key: int(value) for key, value in inventory_modules.items()} == dict(modules), "inventory: moduli")
    report_modules = dict(re.findall(r"^- `([^`]+)`: (\d+)$", report.split("## Moduli", 1)[1].split("## Dipendenze", 1)[0], re.M))
    check({key: int(value) for key, value in report_modules.items()} == dict(modules), "report: moduli")
    check(f"- Nodi raggiungibili staticamente: **{reachability.get('REACHABLE_STATIC', 0)}**" in callgraph_md, "callgraph md: static")
    check(f"- Nodi raggiungibili indirettamente: **{reachability.get('REACHABLE_INDIRECT', 0)}**" in callgraph_md, "callgraph md: indirect")
    check(f"- Nodi con raggiungibilità incerta: **{reachability.get('REACHABILITY_UNKNOWN', 0)}**" in callgraph_md, "callgraph md: unknown")
    evidence = graph.get("static_evidence", {})
    check(f"- Funzioni con xref > 0: **{evidence.get('xrefs_positive')}**" in callgraph_md, "callgraph md: xrefs")
    check(f"- Siti di chiamata indiretta nel testo decompilato: **{evidence.get('indirect_call_sites')}**" in callgraph_md, "callgraph md: call indirette")
    check(f"- Token `PTR_*` (function pointer/vtable): **{evidence.get('function_pointer_tokens')}**" in callgraph_md, "callgraph md: pointer")
    check(f"- Firme con callback `code *`: **{evidence.get('callback_signatures')}**" in callgraph_md, "callgraph md: callback")
    check(f"- Etichette di dispatch: **{evidence.get('dispatch_labels')}**" in callgraph_md, "callgraph md: dispatch")

    final_data = read_json(FINAL_REPORT_JSON, {})
    final_report = FINAL_REPORT.read_text(encoding="utf-8")
    expected_v1_status = "BLOCKED" if identity.get("blockers") or trace.get("status") != "COMPLETE" else "VERIFIED"
    expected_criteria = {
        "GATE_DEBT_ZERO": "FAIL" if lifecycle.get("INTEGRATED", 0) != len(matrix) else "PASS",
        "GATE_UNREACHABLE_PROVEN": "PASS" if not graph.get("unreachable_proven") else "FAIL",
        "GATE_EQUIVALENCE": "FAIL" if reconciliation.get("counts", {}).get("coverage_without_equivalence") else "PASS",
        "GATE_LIVE_ORACLE": "PASS" if trace.get("status") == "COMPLETE" else "NOT_EXECUTED",
        "TRACING_DYNAMIC": "PASS" if trace.get("status") == "COMPLETE" else "NOT_EXECUTED",
        "GATE_DLL_ALLOWLIST": "FAIL" if dependencies.get("unapproved_os") or dependencies.get("legacy_runtime") else "PASS",
        "SNAPSHOT_V0": "PASS",
        "SNAPSHOT_V1": expected_v1_status,
        "CROSS_WP_COHERENCE": "PASS" if all(reconciliation.get("checks", {}).values()) and not reconciliation.get("discrepancies") else "FAIL",
        "GATE_FINAL": "FAIL" if expected_reasons else "PASS",
    }
    check(final_data.get("schema") == "money-phase0-final-report/v1", "final report: schema")
    check(final_data.get("gate", {}).get("status") == expected_criteria["GATE_FINAL"], "final report: gate status")
    check(final_data.get("gate", {}).get("reasons") == expected_reasons, "final report: gate reasons")
    criteria = {item.get("id"): item for item in final_data.get("criteria", [])}
    check(set(criteria) == set(expected_criteria), "final report: criteri mancanti o inattesi")
    for identifier, status in expected_criteria.items():
        check(criteria.get(identifier, {}).get("status") == status, f"final report: {identifier} status")
        check(bool(criteria.get(identifier, {}).get("evidence")), f"final report: {identifier} evidence")
        check(identifier in final_report, f"final report md: {identifier}")
    final_counts = final_data.get("counts", {})
    check(final_counts.get("corpus_rows") == identity.get("total_rows"), "final report: corpus_rows")
    check(final_counts.get("canonical") == len(matrix), "final report: canonical")
    check(final_counts.get("aliases") == identity.get("thunks"), "final report: aliases")
    check(final_counts.get("resolved_aliases") == identity.get("resolved"), "final report: resolved")
    check(final_counts.get("unresolved_aliases") == identity.get("unresolved"), "final report: unresolved")
    check(final_counts.get("retry_duplicates") == identity.get("retry_duplicates"), "final report: retry")
    check(final_counts.get("coverage_rows") == len(coverage_rows), "final report: coverage_rows")
    check(final_counts.get("coverage_accepted") == reconciliation.get("counts", {}).get("coverage_accepted"), "final report: coverage_accepted")
    check(final_counts.get("coverage_delta") == delta.get("delta"), "final report: coverage_delta")
    check(final_counts.get("integrated") == lifecycle.get("INTEGRATED"), "final report: integrated")
    check(final_counts.get("lifecycle") == dict(lifecycle), "final report: lifecycle")
    check(final_counts.get("reachability") == dict(reachability), "final report: reachability")
    expected_deps = {
        "total": len(dlls),
        "os_api": dependency_classes.get("os_api", 0),
        "legacy_runtime": dependency_classes.get("legacy_runtime", 0),
        "app_library": dependency_classes.get("app_library", 0),
        "unapproved_os": len(dependencies.get("unapproved_os", [])),
    }
    check(final_counts.get("dependencies") == expected_deps, "final report: dependencies")
    check(final_data.get("coverage_delta_records") == delta.get("records"), "final report: delta records")
    if trace.get("status") == "COMPLETE":
        check(final_data.get("tracing", {}).get("status") == "COMPLETE", "final report: tracing status")
        check(final_data.get("tracing", {}).get("targets") == trace.get("targets"), "final report: tracing targets")
        check(bool(final_data.get("tracing", {}).get("raw_log")), "final report: tracing raw log")
    else:
        check(final_data.get("tracing", {}).get("status") == "NOT_EXECUTED", "final report: tracing status")
        check(bool(final_data.get("tracing", {}).get("prerequisites")), "final report: tracing prerequisites")
        check(bool(final_data.get("tracing", {}).get("command")), "final report: tracing command")
        check(final_data.get("tracing", {}).get("command_available") is False, "final report: tracing command availability")
        check(final_data.get("tracing", {}).get("block") == trace_block, "final report: tracing block")
    check(final_data.get("snapshots", {}).get("v0", {}).get("manifest_sha256") == sha256_file(V0 / "manifest.json"), "final report: v0 hash")
    check(final_data.get("snapshots", {}).get("v1", {}).get("status") == expected_v1_status, "final report: v1 status")
    packages = final_data.get("work_packages", {})
    for wp in ("WP1", "WP2", "WP3", "WP4", "WP5"):
        check(bool(packages.get(wp, {}).get("status")), f"final report: {wp} status")
        check(bool(packages.get(wp, {}).get("evidence")), f"final report: {wp} evidence")
    check("# Fase 0" in final_report and "Criteri di gate" in final_report, "final report md: struttura")
    check(f"Verdetto: {expected_criteria['GATE_FINAL']}" in final_report, "final report md: verdetto")
    check(trace.get("status") in final_report, "final report md: tracing")
    check("msmoney.exe" in final_report, "final report md: tracing evidence")
    if trace.get("status") == "COMPLETE":
        check("trace_raw.jsonl" in final_report, "final report md: raw log")
    else:
        check("trace_phase0.py" in final_report, "final report md: blocked evidence")
    schema_text = SCHEMA.read_text(encoding="utf-8") if SCHEMA.is_file() else ""
    check("Lifecycle" in schema_text and "Reachability" in schema_text, "schema: sezioni")
    check("MATRICE_INTEGRAZIONE.csv" in schema_text and "Ownership" in schema_text, "schema: regole CSV/ownership")
    check((V1 / "SCHEMA.md").is_file() and sha256_file(V1 / "SCHEMA.md") == sha256_file(SCHEMA), "schema: copia v1")

    sums = [line.split(None, 1) for line in (V1 / "SHA256SUMS").read_text(encoding="utf-8").splitlines() if line.strip()]
    check(len(sums) == len(manifest.get("outputs", [])), "SHA256SUMS: numero righe")
    for digest, path in sums:
        target = ROOT / path.strip()
        check(target.is_file() and sha256_file(target) == digest, f"SHA256SUMS: {path}")
    check(manifest.get("v0_manifest_sha256") == sha256_file(V0 / "manifest.json"), "v1: v0 manifest hash")
    errors.extend(validate_traceability())
    return errors


def validate_traceability() -> list[str]:
    errors: list[str] = []
    if not TRACEABILITY.is_file():
        return ["traceability: artifact assente"]
    if not TRACEABILITY_MD.is_file():
        errors.append("traceability: vista markdown assente")
    stored = read_json(TRACEABILITY, {})
    v0 = read_json(V0 / "manifest.json", {})
    identity = read_json(V1 / "identity.json", {})
    reconciliation = read_json(V1 / "reconciliation.json", {})
    graph = read_json(V1 / "callgraph.json", {})
    dependencies = read_json(V1 / "dependencies.json", {})
    trace = read_json(V1 / "trace.json", {})
    report = read_json(FINAL_REPORT_JSON, {})
    manifest = read_json(V1 / "manifest.json", {})
    matrix = list(csv.DictReader(MATRIX.open(encoding="utf-8"))) if MATRIX.is_file() else []

    def fail(message: str) -> None:
        errors.append(message)

    def role_digest(data: dict, role: str) -> tuple[int, str]:
        rows = [row for row in data.get("sources", []) if row.get("role") == role]
        return len(rows), sha256_bytes("\n".join(f"{row.get('sha256', '')}  {row.get('path', '')}" for row in rows).encode("utf-8"))

    blocks = stored.get("work_packages", {})
    required = {
        "WP0": ["audit/phase0/v0/manifest.json", "audit/phase0/v0/inventory/manifest.json", "audit/phase0/v0/inventory/BATCH_LEDGER.json", "audit/phase0/v0/inventory/COPERTURA_100.json", "audit/phase0/v0/inventory/functions_overrides.json", "assets/dialogs.json"],
        "WP1": ["audit/phase0/v1/identity.json"],
        "WP2": ["audit/phase0/v1/reconciliation.json", "COPERTURA_100.json"],
        "WP3": ["audit/phase0/v1/callgraph.json"],
        "WP4": ["audit/phase0/v1/MATRICE_INTEGRAZIONE.csv", "audit/phase0/v1/dependencies.json"],
        "WP5": ["audit/phase0/v1/trace.json", "audit/phase0/v1/trace_raw.jsonl"],
        "WP6": ["audit/phase0/v1/REPORT.json", "audit/phase0/v1/GATE_TECNICO_FINALE.md", "audit/phase0/v1/manifest.json", "audit/phase0/v1/SCHEMA.md", "audit/phase0/v1/CHIUSURA_FASE0.md"],
    }
    for package, paths in required.items():
        items = blocks.get(package, {}).get("deliverables", [])
        by_path = {item.get("path"): item for item in items}
        for path in paths:
            item = by_path.get(path)
            if item is None:
                fail(f"traceability: voce mancante {package} {path}")
                continue
            if not (ROOT / path).is_file() or item.get("exists") is not True or not item.get("fields"):
                fail(f"traceability: deliverable non verificato {path}")
    if stored.get("schema") != "money-phase0-traceability/v1" or stored.get("v0_manifest_sha256") != sha256_file(V0 / "manifest.json"):
        fail("traceability: schema/hash v0")

    wp0 = {item["path"]: item for item in blocks.get("WP0", {}).get("deliverables", [])}
    f = wp0.get("audit/phase0/v0/manifest.json", {}).get("fields", {})
    if f.get("schema") != v0.get("schema") or f.get("created_at") != v0.get("created_at") or f.get("git_head") != v0.get("git_head"):
        fail("traceability: WP0 identità manifest")
    if f.get("git_status_short") != v0.get("git_status_short") or f.get("binary") != v0.get("binary") or f.get("counts") != v0.get("counts"):
        fail("traceability: WP0 provenienza/binario/conteggi")
    for role, key in (("corpus", "corpus"), ("batch", "batches"), ("dialogs", "dialogs")):
        count, digest = role_digest(v0, role)
        if f.get(key, {}).get("count") != count or f.get(key, {}).get("sha256") != digest:
            fail(f"traceability: WP0 hash {role}")

    aliases = identity.get("aliases", [])
    wp1 = blocks.get("WP1", {}).get("deliverables", [])
    f = wp1[0].get("fields", {}) if wp1 else {}
    if f.get("total_rows") != identity.get("total_rows") or f.get("canonical") != identity.get("canonical") or f.get("thunks") != len(aliases) or f.get("retry_duplicates") != len(identity.get("retry", [])):
        fail("traceability: WP1 conteggi")
    if f.get("unique_module_address") is not True or f.get("unresolved_aliases") or f.get("cycle_aliases") or f.get("ambiguous_aliases") or f.get("alias_proofs") != identity.get("alias_proofs"):
        fail("traceability: WP1 unicità/prove")
    if not all(alias.get("id") and alias.get("address") and alias.get("destination") and alias.get("proof", {}).get("method") for alias in aliases):
        fail("traceability: WP1 alias incompleto")

    wp2 = {item["path"]: item for item in blocks.get("WP2", {}).get("deliverables", [])}
    f = wp2.get("audit/phase0/v1/reconciliation.json", {}).get("fields", {})
    if f.get("counts") != reconciliation.get("counts") or f.get("checks") != reconciliation.get("checks") or not all(reconciliation.get("checks", {}).values()) or reconciliation.get("discrepancies"):
        fail("traceability: WP2 riconciliazione")

    f = (blocks.get("WP3", {}).get("deliverables", [{}])[0]).get("fields", {})
    if f.get("counts") != graph.get("counts") or f.get("unreachable_proven") != graph.get("unreachable_proven") or set(graph.get("counts", {})) != {"REACHABLE_STATIC", "REACHABLE_INDIRECT", "REACHABLE_DYNAMIC", "UNREACHABLE_PROVEN", "REACHABILITY_UNKNOWN"}:
        fail("traceability: WP3 call graph")

    wp4 = {item["path"]: item for item in blocks.get("WP4", {}).get("deliverables", [])}
    f = wp4.get("audit/phase0/v1/MATRICE_INTEGRAZIONE.csv", {}).get("fields", {})
    if f.get("rows") != len(matrix) or f.get("ids_unique") is not True or f.get("accepted") != sum(1 for row in matrix if row.get("accepted") == "yes") or f.get("integrated") != sum(1 for row in matrix if row.get("integrated") == "yes"):
        fail("traceability: WP4 matrice")
    f = wp4.get("audit/phase0/v1/dependencies.json", {}).get("fields", {})
    if f.get("unapproved_os_count") != len(dependencies.get("unapproved_os", [])) or f.get("legacy_runtime_count") != len(dependencies.get("legacy_runtime", [])) or f.get("unapproved_os") != dependencies.get("unapproved_os") or f.get("legacy_runtime") != dependencies.get("legacy_runtime"):
        fail("traceability: WP4 DLL")

    wp5 = {item["path"]: item for item in blocks.get("WP5", {}).get("deliverables", [])}
    f = wp5.get("audit/phase0/v1/trace.json", {}).get("fields", {})
    if f.get("status") != trace.get("status") or f.get("targets") != len(trace.get("targets", [])) or not (V1 / "trace_raw.jsonl").is_file() or (V1 / "trace_raw.jsonl").stat().st_size <= 0:
        fail("traceability: WP5 tracing")

    wp6 = {item["path"]: item for item in blocks.get("WP6", {}).get("deliverables", [])}
    f = wp6.get("audit/phase0/v1/REPORT.json", {}).get("fields", {})
    gate_md = GATE.read_text(encoding="utf-8") if GATE.is_file() else ""
    if f.get("gate") != report.get("gate") or not all(reason in gate_md for reason in report.get("gate", {}).get("reasons", [])):
        fail("traceability: WP6 gate")
    if wp6.get("audit/phase0/v1/manifest.json", {}).get("fields", {}).get("status") != manifest.get("status"):
        fail("traceability: WP6 manifest")
    return errors


def build_v1(
    identity: dict,
    reconciliation: dict,
    graph: dict,
    dependencies: dict,
    trace: dict,
    matrix_info: dict,
    status: str,
) -> dict:
    def safe_sha(path: Path) -> str | None:
        return sha256_file(path) if path.is_file() else None

    def role_info(manifest: dict, role: str) -> dict:
        rows = [row for row in manifest.get("sources", []) if row.get("role") == role]
        digest = sha256_bytes(
            "\n".join(f"{row.get('sha256', '')}  {row.get('path', '')}" for row in rows).encode("utf-8")
        )
        return {
            "count": len(rows),
            "sha256": digest,
            "files": [
                {"path": row.get("path"), "sha256": row.get("sha256"), "size": row.get("size")}
                for row in rows
            ],
        }

    def entry(work_package: str, deliverable: str, path: Path, fields: dict, include_hash: bool = True) -> dict:
        return {
            "work_package": work_package,
            "deliverable": deliverable,
            "path": rel(path),
            "exists": path.is_file(),
            "sha256": safe_sha(path) if include_hash else None,
            "fields": fields,
        }

    def build_traceability_data() -> dict:
        v0_manifest = read_json(V0 / "manifest.json", {})
        final_data = read_json(V1 / "REPORT.json", {})
        v1_manifest = read_json(V1 / "manifest.json", {})
        matrix_rows = list(csv.DictReader(MATRIX.open(encoding="utf-8"))) if MATRIX.is_file() else []
        entries = {
            "WP0": [
                entry(
                    "WP0",
                    "snapshot v0",
                    V0 / "manifest.json",
                    {
                        "schema": v0_manifest.get("schema"),
                        "created_at": v0_manifest.get("created_at"),
                        "git_head": v0_manifest.get("git_head"),
                        "git_status_short": v0_manifest.get("git_status_short", []),
                        "git_status_short_count": len(v0_manifest.get("git_status_short", [])),
                        "git_status_short_sha256": sha256_bytes(
                            json.dumps(v0_manifest.get("git_status_short", []), ensure_ascii=False).encode("utf-8")
                        ),
                        "binary": v0_manifest.get("binary", {}),
                        "counts": v0_manifest.get("counts", {}),
                        "corpus": role_info(v0_manifest, "corpus"),
                        "batches": role_info(v0_manifest, "batch"),
                        "dialogs": role_info(v0_manifest, "dialogs"),
                    },
                ),
                entry(
                    "WP0",
                    "manifest 314 batch",
                    V0 / "inventory" / "manifest.json",
                    {"sha256": safe_sha(V0 / "inventory" / "manifest.json"), "size": (V0 / "inventory" / "manifest.json").stat().st_size if (V0 / "inventory" / "manifest.json").is_file() else None},
                ),
                entry("WP0", "ledger congelato", V0 / "inventory" / "BATCH_LEDGER.json", {"sha256": safe_sha(V0 / "inventory" / "BATCH_LEDGER.json")}),
                entry("WP0", "copertura congelata", V0 / "inventory" / "COPERTURA_100.json", {"sha256": safe_sha(V0 / "inventory" / "COPERTURA_100.json")}),
                entry("WP0", "override congelati", V0 / "inventory" / "functions_overrides.json", {"sha256": safe_sha(V0 / "inventory" / "functions_overrides.json")}),
                entry("WP0", "assets dialogs", DIALOGS, {"sha256": safe_sha(DIALOGS), "size": DIALOGS.stat().st_size if DIALOGS.is_file() else None}),
            ],
            "WP1": [
                entry(
                    "WP1",
                    "identità, alias, duplicati",
                    V1 / "identity.json",
                    {
                        "total_rows": identity.get("total_rows"),
                        "canonical": identity.get("canonical"),
                        "thunks": identity.get("thunks"),
                        "retry_duplicates": identity.get("retry_duplicates"),
                        "resolved": identity.get("resolved"),
                        "unresolved": identity.get("unresolved"),
                        "unique_module_address": identity.get("unique_module_address"),
                        "unresolved_aliases": identity.get("unresolved_aliases"),
                        "cycle_aliases": identity.get("cycle_aliases"),
                        "ambiguous_aliases": identity.get("ambiguous_aliases"),
                        "alias_proofs": identity.get("alias_proofs"),
                    },
                ),
            ],
            "WP2": [
                entry(
                    "WP2",
                    "riconciliazione ledger/override/copertura",
                    V1 / "reconciliation.json",
                    {
                        "counts": reconciliation.get("counts"),
                        "checks": reconciliation.get("checks"),
                        "discrepancies": reconciliation.get("discrepancies"),
                        "coverage_delta": reconciliation.get("coverage_delta"),
                    },
                ),
                entry("WP2", "copertura congelata", COVERAGE, {"sha256": safe_sha(COVERAGE), "counts": read_json(COVERAGE, {}).get("totals", {})}),
            ],
            "WP3": [
                entry(
                    "WP3",
                    "call graph e raggiungibilità",
                    V1 / "callgraph.json",
                    {
                        "counts": graph.get("counts"),
                        "unreachable_proven": graph.get("unreachable_proven", []),
                        "static_evidence": graph.get("static_evidence"),
                        "trace_evidence": graph.get("trace_evidence"),
                    },
                ),
            ],
            "WP4": [
                entry(
                    "WP4",
                    "matrice di integrazione",
                    V1 / "MATRICE_INTEGRAZIONE.csv",
                    {
                        "rows": len(matrix_rows),
                        "accepted": sum(1 for row in matrix_rows if row.get("accepted") == "yes"),
                        "integrated": sum(1 for row in matrix_rows if row.get("integrated") == "yes"),
                        "ids_unique": len({row.get("id") for row in matrix_rows}) == len(matrix_rows),
                    },
                ),
                entry(
                    "WP4",
                    "dipendenze e allowlist",
                    V1 / "dependencies.json",
                    {
                        "approved_os_count": dependencies.get("approved_os_count"),
                        "unapproved_os_count": dependencies.get("unapproved_os_count"),
                        "legacy_runtime_count": dependencies.get("legacy_runtime_count"),
                        "unapproved_os": dependencies.get("unapproved_os", []),
                        "legacy_runtime": dependencies.get("legacy_runtime", []),
                    },
                ),
            ],
            "WP5": [
                entry(
                    "WP5",
                    "oracolo live e tracing",
                    V1 / "trace.json",
                    {
                        "status": trace.get("status"),
                        "targets": len(trace.get("targets", [])),
                        "reachability_changes": len(trace.get("reachability_changes", [])),
                        "fixture": trace.get("fixture"),
                        "session": trace.get("session"),
                    },
                ),
                entry("WP5", "raw log tracing", V1 / "trace_raw.jsonl", {"size": (V1 / "trace_raw.jsonl").stat().st_size if (V1 / "trace_raw.jsonl").is_file() else None}),
            ],
            "WP6": [
                entry(
                    "WP6",
                    "report di gate",
                    V1 / "REPORT.json",
                    {
                        "gate": final_data.get("gate"),
                        "criteria": {item.get("id"): item.get("status") for item in final_data.get("criteria", [])},
                    },
                ),
                entry("WP6", "gate markdown", V1 / "GATE_TECNICO_FINALE.md", {"reasons": [line for line in (V1 / "GATE_TECNICO_FINALE.md").read_text(encoding="utf-8").splitlines() if line.startswith("- ")] if (V1 / "GATE_TECNICO_FINALE.md").is_file() else []}),
                entry("WP6", "manifest v1", V1 / "manifest.json", {"schema": v1_manifest.get("schema"), "status": v1_manifest.get("status"), "v0_manifest_sha256": v1_manifest.get("v0_manifest_sha256"), "counts": v1_manifest.get("counts")}, include_hash=False),
                entry("WP6", "schema", V1 / "SCHEMA.md", {"sha256": safe_sha(V1 / "SCHEMA.md")}),
                entry("WP6", "chiusura", V1 / "CHIUSURA_FASE0.md", {"sha256": safe_sha(V1 / "CHIUSURA_FASE0.md")}),
            ],
        }
        return {
            "schema": "money-phase0-traceability/v1",
            "generated": v0_manifest.get("created_at"),
            "v0_manifest_sha256": safe_sha(V0 / "manifest.json"),
            "work_packages": {
                work_package: {"title": title, "deliverables": items}
                for work_package, items in entries.items()
                for title in [work_package]
            },
            "counts": {
                "work_packages": len(entries),
                "deliverables": sum(len(items) for items in entries.values()),
            },
        }

    def write_traceability(data: dict) -> None:
        write_json(TRACEABILITY, data)
        lines = [
            "# Tracciabilità Fase 0 — WP0–WP6",
            "",
            f"Manifest v0: `{data.get('v0_manifest_sha256')}`.",
            "",
            "| WP | Deliverable | Percorso | Esiste | Campi chiave |",
            "|---|---|---|---|---|",
        ]
        for work_package, block in data.get("work_packages", {}).items():
            for item in block.get("deliverables", []):
                fields = item.get("fields", {})
                summary = "; ".join(
                    f"{key}={value}"
                    for key, value in fields.items()
                    if isinstance(value, (str, int, bool)) and key != "git_status_short"
                )
                lines.append(
                    f"| {work_package} | {item.get('deliverable')} | `{item.get('path')}` | {item.get('exists')} | {summary} |"
                )
        TRACEABILITY_MD.write_text("\n".join(lines) + "\n", encoding="utf-8")

    def validate_traceability() -> list[str]:
        errors: list[str] = []
        if not TRACEABILITY.is_file():
            return ["traceability: artifact assente"]
        if not TRACEABILITY_MD.is_file():
            errors.append("traceability: vista markdown assente")
        stored = read_json(TRACEABILITY, {})
        expected = build_traceability_data()
        if stored.get("schema") != expected.get("schema"):
            errors.append("traceability: schema diverso")
        for work_package, block in expected.get("work_packages", {}).items():
            stored_block = stored.get("work_packages", {}).get(work_package, {})
            if stored_block.get("title") != block.get("title"):
                errors.append(f"traceability: {work_package} titolo diverso")
            for item in block.get("deliverables", []):
                if not item.get("exists"):
                    errors.append(f"traceability: deliverable assente {item.get('path')}")
                stored_item = next(
                    (candidate for candidate in stored_block.get("deliverables", []) if candidate.get("path") == item.get("path")),
                    None,
                )
                if stored_item != item:
                    errors.append(f"traceability: campi non coerenti {item.get('path')}")
        return errors

    V1.mkdir(parents=True, exist_ok=True)
    copied = []
    for source in (
        PHASE / "work" / "wp1" / "identity.json",
        PHASE / "work" / "wp2" / "reconciliation.json",
        PHASE / "work" / "wp3" / "callgraph.json",
        PHASE / "work" / "wp4" / "trace.json",
        PHASE / "work" / "wp4" / "trace_raw.jsonl",
        PHASE / "work" / "wp4" / "trace_session.json",
        PHASE / "work" / "wp4" / "trace_install.json",
        PHASE / "work" / "wp5" / "dependencies.json",
        MATRIX,
        REPORT,
        INVENTORY,
        CALLGRAPH_MD,
        GATE,
        FINAL_REPORT,
        FINAL_REPORT_JSON,
        SCHEMA,
        CLOSURE,
    ):
        if source.is_file():
            destination = V1 / source.name
            destination.write_bytes(source.read_bytes())
            copied.append(destination)
    manifest = {
        "schema": "money-phase0-v1/v1",
        "generated": read_json(V0 / "manifest.json", {}).get("created_at"),
        "v0_manifest_sha256": sha256_file(V0 / "manifest.json"),
        "status": status,
        "counts": {
            "canonical": identity["canonical"],
            "aliases": len(identity["aliases"]),
            "retry_duplicates": len(identity["retry"]),
            "unresolved_aliases": identity["unresolved"],
            "matrix_rows": matrix_info["rows"],
            "integrated": sum(1 for value in identity["lifecycle"].values() if value == "INTEGRATED"),
            "coverage_rows": reconciliation["counts"].get("coverage_rows"),
            "coverage_accepted": reconciliation["counts"].get("coverage_accepted"),
            "coverage_delta": reconciliation["counts"].get("coverage_delta"),
        },
        "outputs": [
            {"path": rel(path), "sha256": sha256_file(path), "size": path.stat().st_size}
            for path in copied
        ],
        "content_sha256": stable_hash(copied),
        "blockers": identity.get("blockers", [])
        + ([trace["reason"]] if trace["status"] != "COMPLETE" else [])
        + (
            ["DLL OS fuori allowlist: " + ", ".join(dependencies["unapproved_os"])]
            if dependencies.get("unapproved_os")
            else []
        )
        + (
            [f"{len(dependencies['legacy_runtime'])} runtime legacy da ricostruire"]
            if dependencies.get("legacy_runtime")
            else []
        ),
    }
    write_json(V1 / "manifest.json", manifest)
    write_traceability(build_traceability_data())
    for extra in (TRACEABILITY, TRACEABILITY_MD):
        if extra.is_file() and extra not in copied:
            copied.append(extra)
    manifest["outputs"] = [
        {"path": rel(path), "sha256": sha256_file(path), "size": path.stat().st_size}
        for path in copied
    ]
    manifest["content_sha256"] = stable_hash(copied)
    write_json(V1 / "manifest.json", manifest)
    lines = [
        f"{sha256_file(path)}  {rel(path)}" for path in sorted(copied)
    ]
    (V1 / "SHA256SUMS").write_text("\n".join(lines) + "\n", encoding="utf-8")
    return manifest


def verify_v1() -> dict:
    manifest = read_json(V1 / "manifest.json", {})
    if not manifest:
        raise SystemExit("v1 assente: eseguire prima la pipeline")
    changed = []
    for output in manifest.get("outputs", []):
        path = ROOT / output["path"]
        if not path.is_file() or sha256_file(path) != output["sha256"]:
            changed.append(output["path"])
    content = stable_hash([ROOT / output["path"] for output in manifest.get("outputs", [])])
    if changed or content != manifest.get("content_sha256"):
        raise SystemExit(f"v1 non riproducibile: changed={changed}, content={content}")
    errors = validate_artifacts()
    if errors:
        raise SystemExit("v1 incoerente:\n" + "\n".join(errors))
    print(json.dumps({"status": "OK", "validation": "OK", "content_sha256": content}, ensure_ascii=False))
    return manifest


def probe_tracer() -> dict:
    """Tenta il tracer reale e registra l'esito esatto, senza simulare target."""
    binary = ROOT.parent / "Money2000_Aggiornato" / "System" / "msmoney.exe"
    binary_display = "../Money2000_Aggiornato/System/msmoney.exe"
    script = ROOT / "tools" / "trace_phase0.py"
    script_display = "tools/trace_phase0.py"
    module = importlib.util.find_spec("frida")
    commands = []

    def attempt(argv: list[str]) -> dict:
        rendered = " ".join(argv)
        try:
            result = subprocess.run(
                argv,
                cwd=ROOT,
                capture_output=True,
                text=True,
                timeout=15,
            )
            return {
                "command": rendered,
                "exit_code": result.returncode,
                "stdout": result.stdout,
                "stderr": result.stderr,
            }
        except FileNotFoundError as exc:
            return {
                "command": rendered,
                "exit_code": None,
                "error": f"FileNotFoundError: {exc}",
            }
        except subprocess.TimeoutExpired as exc:
            return {
                "command": rendered,
                "exit_code": None,
                "error": f"TimeoutExpired: {exc}",
            }

    commands.append(attempt([sys.executable, str(script), "--binary", binary_display]))
    commands.append(attempt(["frida", "--version"]))
    commands.append(attempt(["frida-trace", "--version"]))
    missing = []
    if not script.is_file():
        missing.append(script_display)
    if module is None:
        missing.append("python:frida")
    if shutil.which("frida") is None:
        missing.append("frida")
    if shutil.which("frida-trace") is None:
        missing.append("frida-trace")
    block = {
        "status": "NOT_EXECUTED",
        "reason": "Harness e tracer non disponibili: " + ", ".join(missing),
        "binary": {
            "path": binary_display,
            "absolute": str(binary.resolve()),
            "exists": binary.is_file(),
            "size": binary.stat().st_size if binary.is_file() else None,
        },
        "tracer_requested": "Frida (modulo Python + frida-trace) con harness tools/trace_phase0.py",
        "tracer": {
            "python_module": "frida",
            "python_module_available": module is not None,
            "frida_executable": shutil.which("frida"),
            "frida_trace_executable": shutil.which("frida-trace"),
        },
        "script": script_display,
        "script_available": script.is_file(),
        "attempted_commands": commands,
        "missing": missing,
        "prerequisites": [
            "eseguibile originale live in ../Money2000_Aggiornato/System",
            "fixture copiate con stato iniziale identico",
            "Frida server x86 raggiungibile su 127.0.0.1:27042",
            "harness Stalker con summary delle call reali",
        ],
        "command": "python tools/trace_phase0.py --binary ../Money2000_Aggiornato/System/msmoney.exe --out audit/phase0/work/wp4/trace.json",
        "command_available": False,
    }
    return block


def load_trace_result() -> dict | None:
    """Carica il risultato reale dell'harness WP4, se disponibile."""
    path = WORK / "wp4" / "trace_result.json"
    data = read_json(path, {})
    if data.get("status") == "COMPLETE" and isinstance(data.get("targets"), list):
        data["source"] = rel(path)
        return data
    return None


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--v0-only", action="store_true")
    parser.add_argument("--verify", action="store_true")
    args = parser.parse_args()

    if args.verify:
        verify_v0()
        verify_v1()
        return 0

    write_schema()
    v0 = create_v0()
    if args.v0_only:
        print(json.dumps({"status": "v0", "sources": v0["counts"]}, ensure_ascii=False))
        return 0

    paths = module_paths()
    canonical_rows, thunks, retries, total_rows = load_rows()
    canonical, duplicate_keys = build_canonical(canonical_rows)
    iat_slots, iat_symbols = build_iat_map(paths)
    aliases, alias_meta = resolve_thunks(thunks, canonical, paths, iat_slots, iat_symbols)

    # Duplicati retry: la chiave deve esistere tra le canoniche e il payload deve
    # essere identico alla riga canonica (fingerprint).
    by_key = canonical
    retry_details = []
    for row in retries:
        key = f"{row['module']}:{row['address']}"
        target = by_key.get(key)
        retry_details.append(
            {
                "source": row["source"],
                "key": key,
                "canonical": bool(target),
                "fingerprint_equal": bool(target and target["fingerprint"] == row["fingerprint"]),
                "name": row["name"],
            }
        )

    identity = {
        "schema": "money-phase0-identity/v1",
        "generated": v0.get("created_at"),
        "total_rows": total_rows,
        "canonical": len(canonical),
        "thunks": len(thunks),
        "retry_duplicates": len(retries),
        "resolved": sum(1 for alias in aliases if alias["status"].startswith("resolved")),
        "unresolved": sum(1 for alias in aliases if alias["status"] not in ("resolved", "resolved_canonical", "resolved_external", "resolved_external_symbol")),
        "duplicate_canonical_keys": duplicate_keys,
        "retry": retry_details,
        "aliases": aliases,
        "alias_meta": alias_meta,
        "alias_status": dict(Counter(alias["status"] for alias in aliases)),
        "unique_module_address": alias_meta["unique_module_address"],
        "unresolved_aliases": alias_meta["unresolved"],
        "cycle_aliases": alias_meta["cycles"],
        "ambiguous_aliases": alias_meta["ambiguous"],
        "alias_proofs": {
            "with_id": sum(1 for alias in aliases if alias.get("id")),
            "with_address": sum(1 for alias in aliases if alias.get("address")),
            "with_destination": sum(1 for alias in aliases if alias.get("destination")),
            "with_proof": sum(1 for alias in aliases if alias.get("proof", {}).get("method")),
        },
    }
    unresolved_aliases = [alias for alias in aliases if alias["status"] not in ("resolved", "resolved_canonical", "resolved_external", "resolved_external_symbol")]
    identity["unresolved"] = len(unresolved_aliases)
    identity["blockers"] = []
    if unresolved_aliases:
        identity["blockers"].append(f"{len(unresolved_aliases)} alias irrisolti")
    if alias_meta["cycles"]:
        identity["blockers"].append(f"{len(alias_meta['cycles'])} alias ciclici")
    if alias_meta["ambiguous"]:
        identity["blockers"].append(f"{len(alias_meta['ambiguous'])} alias ambigui")
    if not alias_meta["unique_module_address"]:
        identity["blockers"].append("chiavi (modulo, indirizzo) duplicate")
    if any(not item["fingerprint_equal"] for item in retry_details):
        identity["blockers"].append("duplicati retry non identici alla canonica")

    # WP1
    (WORK / "wp1").mkdir(parents=True, exist_ok=True)
    write_json(WORK / "wp1" / "identity.json", identity)

    ledger = read_json(LEDGER, {})
    coverage = read_json(COVERAGE, {})
    overrides = read_json(OVERRIDES, {})
    proofs = list(ledger.get("equivalence", {}).get("rows", []))
    override_by_key = {str(key).lower(): value for key, value in overrides.items()}

    # WP2
    reconciliation = reconcile(canonical, aliases, retries, total_rows, overrides, ledger, coverage, proofs)
    (WORK / "wp2").mkdir(parents=True, exist_ok=True)
    write_json(WORK / "wp2" / "reconciliation.json", reconciliation)

    # WP3
    exports = load_exports(paths)
    reachability, graph = build_reachability(canonical, aliases, exports)
    graph["schema"] = "money-phase0-callgraph/v1"
    graph["generated"] = v0.get("created_at")
    (WORK / "wp3").mkdir(parents=True, exist_ok=True)
    write_json(WORK / "wp3" / "callgraph.json", graph)

    # WP5
    dependencies = dependency_catalog(paths)
    dependencies["schema"] = "money-phase0-dependencies/v1"
    dependencies["generated"] = v0.get("created_at")
    (WORK / "wp5").mkdir(parents=True, exist_ok=True)
    write_json(WORK / "wp5" / "dependencies.json", dependencies)

    # WP4: usa il risultato reale dell'harness se presente; altrimenti
    # registra il blocco fattuale senza inventare target.
    trace = load_trace_result()
    if trace is None:
        trace_probe = probe_tracer()
        trace = {
            "schema": "money-phase0-trace/v1",
            "generated": v0.get("created_at"),
            "status": trace_probe["status"],
            "reason": trace_probe["reason"],
            "block": trace_probe,
            "targets": [],
            "flows": [],
        }
    else:
        trace["generated"] = v0.get("created_at")
        trace["raw_log"] = rel(V1 / "trace_raw.jsonl")
        trace["session_log"] = rel(V1 / "trace_session.json")
        trace["installation"] = read_json(WORK / "wp4" / "trace_install.json", {})
        trace["install_log"] = rel(V1 / "trace_install.json")
        applied = []
        for target in trace.get("targets", []):
            target.setdefault("evidence", "frida-stalker:onCallSummary")
            key = str(target.get("id") or "")
            if key in reachability and reachability[key] == "REACHABILITY_UNKNOWN":
                reachability[key] = "REACHABLE_DYNAMIC"
                target["applied"] = "REACHABLE_DYNAMIC"
                applied.append(key)
            else:
                target["applied"] = None
        graph["counts"] = {
            name: sum(1 for value in reachability.values() if value == name)
            for name in REACHABILITY
        }
        graph["trace_status"] = "COMPLETE"
        graph["trace_evidence"] = {
            "source": trace.get("source"),
            "raw_log": trace.get("raw_log"),
            "targets": len(trace.get("targets", [])),
            "applied_dynamic": len(applied),
            "method": "frida-stalker-onCallSummary",
        }
        trace["reachability_changes"] = sorted(applied)
        trace["unreachable_proven"] = []
        trace.setdefault("flows", [])
        trace["flow_note"] = "Stalker onCallSummary aggrega i target; il chiamante non è disponibile e non viene inventato."
        write_json(WORK / "wp3" / "callgraph.json", graph)
    (WORK / "wp4").mkdir(parents=True, exist_ok=True)
    write_json(WORK / "wp4" / "trace.json", trace)

    generated_symbols, compiled_modules, _ = load_generated_symbols()
    proofs_by_address = {
        str(row.get("address", "")).lower(): row for row in proofs
    }
    lifecycle = {}
    for key, row in canonical.items():
        lifecycle[key] = classify_lifecycle(
            {**row, "has_decompiled": bool(row.get("decompiled"))},
            override_by_key.get(key),
            proofs_by_address.get(row["address"]),
            generated_symbols,
            compiled_modules,
        )
    identity["lifecycle"] = dict(lifecycle)
    # La copia WP1 viene riscritta dopo il lifecycle: identity.json deve
    # contenere la stessa fotografia usata dalla matrice e dal gate.
    write_json(WORK / "wp1" / "identity.json", identity)

    matrix_info = write_matrix(
        canonical, aliases, overrides, proofs_by_address, lifecycle, reachability, dependencies
    )
    write_reports(canonical, aliases, retries, identity, reconciliation, graph, dependencies, lifecycle, reachability, trace)

    status = "BLOCKED" if identity["blockers"] or trace["status"] != "COMPLETE" else "VERIFIED"
    manifest = build_v1(
        identity, reconciliation, graph, dependencies, trace, matrix_info, status
    )
    print(
        json.dumps(
            {
                "status": status,
                "canonical": len(canonical),
                "aliases": len(aliases),
                "unresolved": identity["unresolved"],
                "matrix_rows": matrix_info["rows"],
                "v1": rel(V1 / "manifest.json"),
                "content_sha256": manifest["content_sha256"],
            },
            ensure_ascii=False,
        )
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
