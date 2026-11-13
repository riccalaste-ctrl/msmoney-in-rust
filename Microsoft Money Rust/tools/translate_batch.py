#!/usr/bin/env python3
"""Acceleratore del processo di traduzione 1:1.

Sotto comandi:
  scan       classifica i candidati puliti per pattern e chiusura dei callee;
  emit-com   genera un modulo Rust completo per la famiglia COM QueryInterface;
  emit-array genera il modulo Rust della famiglia array_grow;
  pack       prepara un fascicolo con C, firma e firme dei callee per i corpi unici;
  overrides  aggiunge al JSON gli indirizzi generati, senza toccare gli altri;
  pilot      genera e verifica in isolamento un lotto di copie a due dword.

Pilota: python tools/translate_batch.py pilot --module pfplan
Tutti i moduli riconosciuti: python tools/translate_batch.py pilot-all
Scrive un nuovo lotto isolato sotto .parity/translation-pilot, con Rust,
report.json, compile.log e test.log; richiede rustc nel PATH. Non aggiorna la
matrice: i test sintetici non dimostrano equivalenza con l'originale.

Il principio e' uno solo: tutto cio' che e' meccanico (selezione, estrazione,
firme, marker, override, controllo) lo fa lo script; all'agente resta solo il
corpo che richiede giudizio. I pattern sono volutamente conservativi: se il
testo non combacia esattamente, la funzione non viene generata.
"""
from __future__ import annotations

import argparse
import contextlib
import io
import hashlib
import json
import os
import re
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FUNCTIONS = ROOT / "corpus" / "functions"
SRC = ROOT / "src" / "translated"
OVERRIDES = ROOT / "tools" / "functions_overrides.json"

FORBIDDEN = re.compile(r"Catch|Unwind|unaff_|ExceptionList|__SEH|SEH_|stack0x")


def load_module(module: str) -> list[dict]:
    path = FUNCTIONS / f"{module}.jsonl"
    if not path.exists():
        raise SystemExit(f"corpus assente: {path}")
    with path.open(encoding="utf-8") as handle:
        return [json.loads(line) for line in handle if line.strip()]


def translated_addresses() -> set[str]:
    found: set[str] = set()
    for path in SRC.glob("*.rs"):
        found.update(re.findall(r"fn_([0-9a-f]{8})", path.read_text(encoding="utf-8", errors="ignore")))
    return found


def is_clean(record: dict) -> bool:
    if record.get("thunk") or record.get("external"):
        return False
    if "Unwind" in record.get("name", ""):
        return False
    return not FORBIDDEN.search(record.get("decompiled") or "")


def body_text(record: dict) -> str:
    text = record.get("decompiled") or ""
    start = text.find("{")
    end = text.rfind("}")
    if start < 0 or end <= start:
        return ""
    return re.sub(r"\s+", " ", text[start + 1 : end]).strip()


COM_QI = re.compile(
    r"^int iVar1; int \*local_8; local_8 = \(int \*\)0x0; \*param_2 = 0; "
    r"iVar1 = \(\*\*\(code \*\*\)\*param_1\)\(param_1,&(DAT_[0-9a-f]+),&local_8\); "
    r"if \(-1 < iVar1\) \{ \*param_2 = \(int\)\(local_8 \+ -(0x[0-9a-f]+)\); "
    r"\(\*\*\(code \*\*\)\(\*local_8 \+ 8\)\)\(local_8\); "
    r"(?:(if \(\*\(int \*\)\(\*param_2 \+ 0x5c\) != 0\) \{ return -0x7ff5ec5b; \} ))?"
    r"\} return iVar1;$"
)


def com_qi(record: dict) -> dict | None:
    if not record.get("signature", "").startswith("int FUN_"):
        return None
    match = COM_QI.match(body_text(record))
    if not match:
        return None
    guid, offset = match.group(1), int(match.group(2), 16)
    return {
        "address": record["address"],
        "guid": guid,
        "delta_int": offset,
        "delta_byte": offset * 4,
        "check_5c": "return -0x7ff5ec5b" in match.group(0),
    }


ARRAY_SPECS: dict[str, dict] = {
    "29813ffd": {"elem": 4, "mode": "resize", "count_signed": False, "hint_signed": False},
    "29814295": {"elem": 4, "mode": "reset", "count_signed": False, "hint_signed": True, "cap": False},
    "29814f8f": {"elem": 16, "mode": "resize", "count_signed": False, "hint_signed": True},
    "2981470f": {"elem": 0x28, "mode": "resize", "count_signed": True, "hint_signed": True},
    "2984256b": {"elem": 0x238, "mode": "compact"},
    "29856bec": {"elem": 16, "mode": "resize", "count_signed": False, "hint_signed": True, "init": "29856d09"},
    "298df674": {"elem": 0x38, "mode": "resize", "count_signed": True, "hint_signed": True, "init": "298df7c8", "vtable": True},
    "298fa807": {"elem": 0x11c, "mode": "resize", "count_signed": True, "hint_signed": True, "init": "298faf1d"},
    "298fa925": {"elem": 0x82, "mode": "resize", "count_signed": True, "hint_signed": True, "init": "298faf64"},
    "29902e2d": {"elem": 8, "mode": "resize", "count_signed": False, "hint_signed": False, "init": "29902f53", "destroy": "29902c5b"},
    "29813fab": {"elem": 4, "mode": "reset", "count_signed": False, "hint_signed": True, "cap": True, "lotto": "1B-64"},
    "29808ecb": {"elem": 0x230, "mode": "compact", "lotto": "1B-64"},
    "29814665": {"elem": 4, "mode": "compact", "lotto": "1B-64"},
    "29814414": {"elem": 4, "mode": "reset", "count_signed": False, "hint_signed": True, "cap": True, "lotto": "1B-66"},
    "29814ddf": {"elem": 4, "mode": "reset", "count_signed": False, "hint_signed": True, "cap": True, "lotto": "1B-66"},
    "298df934": {"elem": 4, "mode": "reset", "count_signed": False, "hint_signed": True, "cap": True, "lotto": "1B-66"},
    "29902c7d": {"elem": 4, "mode": "reset", "count_signed": False, "hint_signed": True, "cap": True, "lotto": "1B-66"},
    "29922e72": {"elem": 4, "mode": "reset", "count_signed": False, "hint_signed": True, "cap": True, "lotto": "1B-66"},
    "298773ff": {"elem": 0x248, "mode": "compact", "lotto": "1B-66"},
    "298d96d2": {"elem": 0x238, "mode": "compact", "lotto": "1B-66"},
    "29814557": {"elem": 4, "mode": "resize", "count_signed": False, "hint_signed": False, "lotto": "1B-66"},
    "29814bd2": {"elem": 4, "mode": "resize", "count_signed": False, "hint_signed": False, "lotto": "1B-66"},
    "29814e81": {"elem": 4, "mode": "resize", "count_signed": False, "hint_signed": False, "lotto": "1B-66"},
    "29817cc4": {"elem": 4, "mode": "resize", "count_signed": False, "hint_signed": False, "lotto": "1B-66"},
    "29902d1f": {"elem": 4, "mode": "resize", "count_signed": False, "hint_signed": False, "lotto": "1B-66"},
    "2986bc30": {"elem": 0x10, "mode": "resize", "count_signed": False, "hint_signed": True, "lotto": "1B-66"},
    "298e2771": {"elem": 0x20, "mode": "resize", "count_signed": False, "hint_signed": True, "lotto": "1B-66"},
    "299117c3": {"elem": 0x10, "mode": "resize", "count_signed": False, "hint_signed": True, "lotto": "1B-66"},
}


def array_spec(record: dict) -> dict | None:
    spec = ARRAY_SPECS.get(record.get("address", ""))
    if spec is None:
        return None
    if "FUN_29904b1f" not in (record.get("decompiled") or ""):
        return None
    return spec


def rust_array_wrapper(record: dict, spec: dict) -> str:
    address = record["address"]
    elem = spec["elem"]
    mode = spec["mode"]
    doc = f"/// `msofd:{address}` — array-growth generato, elemento 0x{elem:x} byte."
    if mode == "compact":
        return (
            f"{doc}\n"
            f"pub unsafe fn fn_{address}(this: *mut u8) {{\n"
            f"    local_array_compact(this, 0x{elem:x});\n"
            f"}}\n"
        )
    count_type = "i32" if spec.get("count_signed") else "u32"
    hint_type = "i32" if spec.get("hint_signed") else "u32"
    hint = "param_2" if hint_type == "i32" else "param_2 as i32"
    if mode == "reset":
        cap = "true" if spec.get("cap") else "false"
        return (
            f"{doc}\n"
            f"pub unsafe fn fn_{address}(this: *mut u8, param_1: {count_type}, param_2: {hint_type}) {{\n"
            f"    local_array_reset(this, param_1 as u32, {hint}, 0x{elem:x}, {cap});\n"
            f"}}\n"
        )
    count = "param_1 as u32" if count_type == "i32" else "param_1"
    init = f"Some(local_init_{spec['init']})" if spec.get("init") else "None"
    destroy = f"Some(local_destroy_{spec['destroy']})" if spec.get("destroy") else "None"
    vtable = "true" if spec.get("vtable") else "false"
    return (
        f"{doc}\n"
        f"pub unsafe fn fn_{address}(this: *mut u8, param_1: {count_type}, param_2: {hint_type}) {{\n"
        f"    local_array_resize(this, {count}, {hint}, 0x{elem:x}, {init}, {destroy}, {vtable});\n"
        f"}}\n"
    )


def classify(record: dict) -> str:
    if com_qi(record):
        return "com_qi"
    return "unico"


def cmd_scan(args: argparse.Namespace) -> int:
    records = load_module(args.module)
    translated = translated_addresses()
    clean = [r for r in records if r["address"] not in translated and is_clean(r)]
    counts = {"com_qi": 0, "unico": 0}
    closed = {"com_qi": 0, "unico": 0}
    for record in clean:
        kind = classify(record)
        counts[kind] += 1
        if all(c in translated for c in record.get("callees", [])):
            closed[kind] += 1
    print(f"modulo: {args.module}")
    print(f"candidati puliti: {len(clean)}")
    for kind in counts:
        print(f"  {kind}: {counts[kind]} (chiusi: {closed[kind]})")
    print("  com_qi = wrapper COM dello slot 0 con IID e base; gli altri restano al pack manuale.")
    return 0


def rust_com_qi(item: dict) -> str:
    base = item["delta_byte"]
    check = ""
    if item["check_5c"]:
        check = (
            "        if rd32(adjusted, 0x5c) != 0 {\r\n"
            "            return -0x7ff5_ec5b;\r\n"
            "        }\r\n"
        )
    return (
        f"/// `msofd:{item['address']}` — wrapper COM, IID `{item['guid']}`, "
        f"base `-0x{item['delta_int']:x}` int.\r\n"
        f"pub unsafe fn fn_{item['address']}(param_1: *mut u8, param_2: *mut i32) -> i32 {{\r\n"
        f"    let mut local: *mut u8 = core::ptr::null_mut();\r\n"
        f"    *param_2 = 0;\r\n"
        f"    let vtable = *(param_1 as *const *const usize);\r\n"
        f"    let query: unsafe extern \"system\" fn(*mut u8, *const u8, *mut *mut u8) -> i32 =\r\n"
        f"        core::mem::transmute(*vtable);\r\n"
        f"    let result = query(param_1, {item['guid']}.as_ptr(), &mut local);\r\n"
        f"    if result >= 0 {{\r\n"
        f"        let adjusted = local.wrapping_sub(0x{base:x});\r\n"
        f"        *param_2 = adjusted as usize as i32;\r\n"
        f"        let vtable = *(local as *const *const usize);\r\n"
        f"        let release: unsafe extern \"system\" fn(*mut u8) -> u32 =\r\n"
        f"            core::mem::transmute(*vtable.add(2));\r\n"
        f"        release(local);\r\n"
        f"{check}"
        f"    }}\r\n"
        f"    result\r\n"
        f"}}\r\n"
    )


def cmd_emit_com(args: argparse.Namespace) -> int:
    records = load_module(args.module)
    translated = translated_addresses()
    items = []
    for record in records:
        if record["address"] in translated or not is_clean(record):
            continue
        item = com_qi(record)
        if item and all(c in translated for c in record.get("callees", [])):
            items.append(item)
    if not items:
        raise SystemExit("nessun wrapper com_qi chiuso da generare")
    guids = sorted({item["guid"] for item in items})
    lines = [
        "//! Traduzioni 1:1 generate da `tools/translate_batch.py`.",
        "//!",
        "//! Famiglia `com_qi`: wrapper COM che interrogano lo slot 0 della vtable",
        "//! con l'IID indicato, applicano lo scostamento del decompilato",
        "//! (byte = delta int * 4), rilasciano con lo slot 2 e, dove previsto,",
        "//! controllano la dword a `+0x5c`. I marker IID sono statici: il contenuto",
        "//! dei GUID non e' nel corpus e non viene inventato.",
        "//!",
        "//! Rigenerare con:",
        "//! `python tools/translate_batch.py emit-com --module "
        + args.module
        + " --out src/translated/msofd_auto.rs`",
        "",
        "#![allow(dead_code)]",
        "",
        "use super::mfc::rd32;",
        "",
    ]
    for guid in guids:
        lines.append(f"#[allow(non_upper_case_globals)]")
        lines.append(f"static {guid}: [u8; 16] = [0; 16];")
    lines.append("")
    for item in items:
        lines.append(rust_com_qi(item))
    content = "\r\n".join(lines) + "\r\n"
    out = Path(args.out)
    if not out.is_absolute():
        out = ROOT / out
    if out.exists() and "generate da `tools/translate_batch.py`" not in out.read_text(encoding="utf-8", errors="ignore"):
        raise SystemExit(f"rifiuto di sovrascrivere {out}: non sembra generato")
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_bytes(content.encode("utf-8"))
    manifest = [
        {
            "address": item["address"],
            "guid": item["guid"],
            "delta_int": item["delta_int"],
            "delta_byte": item["delta_byte"],
            "check_5c": item["check_5c"],
        }
        for item in items
    ]
    manifest_path = out.with_suffix(".json")
    manifest_path.write_text(json.dumps(manifest, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(f"generati {len(items)} wrapper in {out}")
    print(f"manifest: {manifest_path}")
    print("indirizzi:", " ".join(item["address"] for item in items))
    return 0


def ensure_module(name: str) -> None:
    path = SRC / "mod.rs"
    text = path.read_bytes().decode("utf-8")
    decl = f"pub mod {name};"
    if decl in text:
        return
    for anchor in ("pub mod msofd_auto;\r\n", "pub mod msofd;\r\n"):
        if anchor in text:
            text = text.replace(anchor, anchor + decl + "\r\n", 1)
            path.write_bytes(text.encode("utf-8"))
            return
    raise SystemExit(f"non riesco ad agganciare {decl} in {path}")


def cmd_emit_array(args: argparse.Namespace) -> int:
    records = load_module(args.module)
    translated = translated_addresses()
    pairs: list[tuple[dict, dict]] = []
    for record in records:
        spec = array_spec(record)
        if spec is None:
            continue
        missing = [c for c in record.get("callees") or [] if c not in translated and c != "29904b1f"]
        if missing:
            raise SystemExit(f"{record['address']}: callee non tradotti: {missing}")
        pairs.append((record, spec))
    if not pairs:
        raise SystemExit("nessuna funzione array_grow da generare")
    pairs.sort(key=lambda pair: pair[0]["address"])
    wrappers = [rust_array_wrapper(record, spec) for record, spec in pairs]
    template_path = ROOT / "tools" / "msofd_array_template.rs"
    template = template_path.read_text(encoding="utf-8").replace("\r\n", "\n")
    marker = "// @@WRAPPERS@@"
    if marker not in template:
        raise SystemExit(f"marker {marker} assente in {template_path}")
    content = template.replace(marker, "\n".join(wrappers)).replace("\n", "\r\n")
    out = Path(args.out)
    if not out.is_absolute():
        out = ROOT / out
    if out.exists() and "generate da `tools/translate_batch.py`" not in out.read_text(encoding="utf-8", errors="ignore"):
        raise SystemExit(f"rifiuto di sovrascrivere {out}: non sembra generato")
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_bytes(content.encode("utf-8"))
    manifest = [
        {
            "address": "29904b1f",
            "nome": "AllocatoreArray_29904b1f",
            "nota": "allocatore con hook per la famiglia array_grow; usa fn_29904b56 e fn_299245b1",
            "rust": f"translated::{args.rust_module}::fn_29904b1f",
            "lotto": "1B-64",
        }
    ]
    for record, spec in pairs:
        extra = ""
        if spec.get("init"):
            extra += f"; init fn_{spec['init']}"
        if spec.get("destroy"):
            extra += f"; distruttore fn_{spec['destroy']}"
        if spec.get("vtable"):
            extra += "; distruttore vtable slot 0"
        manifest.append(
            {
                "address": record["address"],
                "nome": f"ArrayGrow_{record['address']}",
                "nota": (
                    f"array-growth generato da tools/translate_batch.py; "
                    f"elemento 0x{spec['elem']:x} byte; modalita {spec['mode']}{extra}"
                ),
                "rust": f"translated::{args.rust_module}::fn_{record['address']}",
                "lotto": spec.get("lotto", args.lotto),
            }
        )
    manifest_path = out.with_suffix(".json")
    manifest_path.write_text(json.dumps(manifest, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    ensure_module(out.stem)
    print(f"generati {len(pairs)} wrapper array in {out}")
    print(f"manifest: {manifest_path}")
    print("indirizzi:", " ".join(record["address"] for record, _ in pairs))
    return apply_overrides(manifest, args.module, args.rust_module, args.lotto)


def cmd_pack(args: argparse.Namespace) -> int:
    records = {r["address"]: r for r in load_module(args.module)}
    wanted = [a.strip() for a in args.addresses.split(",") if a.strip()]
    missing = [a for a in wanted if a not in records]
    if missing:
        raise SystemExit(f"indirizzi assenti: {missing}")
    lines = [f"# Pack di traduzione `{args.module}`", ""]
    for address in wanted:
        record = records[address]
        lines.append(f"## `{address}`")
        lines.append("")
        lines.append(f"- firma: `{record['signature']}`")
        lines.append(f"- callee: `{', '.join(record.get('callees') or []) or '(nessuno)'}`")
        for callee in record.get("callees") or []:
            target = records.get(callee)
            if target:
                lines.append(f"  - `{callee}`: `{target['signature']}`")
        lines.append("")
        lines.append("```c")
        lines.append((record.get("decompiled") or "").replace("\r", ""))
        lines.append("```")
        lines.append("")
    out = Path(args.out)
    if not out.is_absolute():
        out = ROOT / out
    out.write_text("\n".join(lines), encoding="utf-8")
    print(f"pack di {len(wanted)} funzioni in {out}")
    return 0


def apply_overrides(manifest: list[dict], module: str, rust_module: str, default_lotto: str) -> int:
    data = json.loads(OVERRIDES.read_text(encoding="utf-8"))
    added = 0
    for item in manifest:
        key = f"{module}:{item['address']}"
        if key in data:
            continue
        address = item["address"]
        if "guid" in item:
            default_nome = f"QueryInterface_{address}"
            default_nota = (
                f"wrapper COM generato da tools/translate_batch.py; "
                f"IID {item['guid']}; base -0x{item['delta_byte']:x} byte"
                + ("; controllo +0x5c" if item["check_5c"] else "")
            )
            default_prova = (
                f"src/translated/{rust_module}.rs; generato dal decompilato; "
                f"IID {item['guid']}; cargo check --all-targets"
            )
        else:
            default_nome = f"Generato_{address}"
            default_nota = f"override generato da tools/translate_batch.py; {address}"
            default_prova = (
                f"src/translated/{rust_module}.rs; generato dal decompilato; "
                f"cargo check --all-targets"
            )
        data[key] = {
            "stato": "compila",
            "nome": item.get("nome", default_nome),
            "nota": item.get("nota", default_nota),
            "rust": item.get("rust", f"translated::{rust_module}::fn_{address}"),
            "prova": item.get("prova", default_prova),
            "lotto": item.get("lotto", default_lotto),
        }
        added += 1
    text = json.dumps(data, ensure_ascii=False, indent=2).replace("\n", "\r\n") + "\r\n"
    OVERRIDES.write_bytes(text.encode("utf-8"))
    print(f"override aggiunti: {added}; totale voci: {len(data)}")
    return 0


def cmd_overrides(args: argparse.Namespace) -> int:
    manifest = json.loads(Path(args.manifest).read_text(encoding="utf-8"))
    return apply_overrides(manifest, args.module, args.rust_module, args.lotto)


COPY_PAIR = re.compile(
    r"void __thiscall FUN_([0-9a-f]{8})\(void \*this,undefined4 \*param_1\) "
    r"\{ \*param_1 = \*\(undefined4 \*\)\(\(int\)this \+ (0x[0-9a-f]+)\); "
    r"param_1\[1\] = \*\(undefined4 \*\)\(\(int\)this \+ (0x[0-9a-f]+)\); return; \}"
)


def copy_pair_spec(record: dict) -> tuple[int, int] | None:
    """Solo ABI e corpo esatti, senza chiamate o contesto implicito."""
    if not is_clean(record) or record.get("callees"):
        return None
    text = " ".join((record.get("decompiled") or "").split())
    match = COPY_PAIR.fullmatch(text)
    if not match or match.group(1) != record.get("address") or record.get("name") != "FUN_" + match.group(1):
        return None
    offsets = tuple(int(value, 16) for value in match.groups()[1:])
    # Limite del buffer del test pilota; altri layout richiedono una prova dedicata.
    if any(offset > 0xffc for offset in offsets):
        return None
    return offsets


WRITE_PAIR = re.compile(
    r"void __thiscall FUN_([0-9a-f]{8})\(void \*this,undefined4 param_1,undefined4 param_2\) "
    r"\{ \*\(undefined4 \*\)\(\(int\)this \+ (0x[0-9a-f]+)\) = param_1; "
    r"\*\(undefined4 \*\)\(\(int\)this \+ (0x[0-9a-f]+)\) = param_2; return; \}"
)


def write_pair_spec(record: dict) -> tuple[int, int] | None:
    if not is_clean(record) or record.get("callees"):
        return None
    match = WRITE_PAIR.fullmatch(" ".join((record.get("decompiled") or "").split()))
    if not match or match.group(1) != record.get("address") or record.get("name") != "FUN_" + match.group(1):
        return None
    offsets = tuple(int(value, 16) for value in match.groups()[1:])
    return offsets if all(offset <= 0xffc for offset in offsets) else None


SCALAR_PATTERNS = {
    "getter": re.compile(r"undefined4 __fastcall FUN_([0-9a-f]{8})\(int param_1\) \{ return \*\(undefined4 \*\)\(param_1 \+ (0x[0-9a-f]+)\); \}"),
    "setter": re.compile(r"void __thiscall FUN_([0-9a-f]{8})\(void \*this,undefined4 param_1\) \{ \*\(undefined4 \*\)\(\(int\)this \+ (0x[0-9a-f]+)\) = param_1; return; \}"),
    "constant": re.compile(r"undefined4 FUN_([0-9a-f]{8})\(void\) \{ return (0x[0-9a-f]+|[01]); \}"),
}


def scalar_spec(record: dict) -> tuple[str, int] | None:
    if not is_clean(record) or record.get("callees"):
        return None
    text = " ".join((record.get("decompiled") or "").split())
    for kind, pattern in SCALAR_PATTERNS.items():
        match = pattern.fullmatch(text)
        if match and match.group(1) == record.get("address") and record.get("name") == "FUN_" + match.group(1):
            value = int(match.group(2), 0)
            if value <= (0xffffffff if kind == "constant" else 0xffc):
                return kind, value
    return None


def cmd_pilot(args: argparse.Namespace) -> int:
    if not re.fullmatch(r"[a-z0-9_]+", args.module):
        raise SystemExit("nome modulo non valido")
    base = Path(args.output).resolve()
    if not base.is_relative_to((ROOT / ".parity").resolve()):
        raise SystemExit("output consentito solo dentro .parity")
    start = time.perf_counter()
    records = load_module(args.module)
    overrides = json.loads(OVERRIDES.read_text(encoding="utf-8"))
    pending = [r for r in records if not r.get("thunk") and not r.get("external")
               and f"{args.module}:{r['address']}" not in overrides]
    selected = []
    for record in pending:
        pair = copy_pair_spec(record)
        writes = write_pair_spec(record)
        scalar = scalar_spec(record)
        if pair is not None:
            selected.append((record, "copy_pair", pair))
        elif writes is not None:
            selected.append((record, "write_pair", writes))
        elif scalar is not None:
            selected.append((record, scalar[0], scalar[1]))
    selected.sort(key=lambda item: item[0]["address"])
    base.mkdir(parents=True, exist_ok=True)
    run = Path(tempfile.mkdtemp(prefix=f"pilot-{args.module}-", dir=base))
    source = run / "pilot.rs"
    executable = run / ("pilot-test.exe" if os.name == "nt" else "pilot-test")
    lines = ["#![allow(dead_code)]", "// Pilota isolato: nessuna prova di equivalenza originale."]
    for record, kind, spec in selected:
        address = record["address"]
        if kind == "write_pair":
            first, second = spec
            lines.extend([
                f"/// `{args.module}:{address}` — scrive due dword in ordine.",
                f"pub unsafe fn fn_{address}(this: *mut u8, a: u32, b: u32) {{",
                f"    (this.add({first}) as *mut u32).write_unaligned(a);",
                f"    (this.add({second}) as *mut u32).write_unaligned(b);",
                "}", "#[test]", f"fn test_{address}() {{",
                "    let mut data = [0x77u8; 4096]; let mut expected = data;",
                f"    expected[{first}..{first + 4}].copy_from_slice(&0x11223344u32.to_le_bytes());",
                f"    expected[{second}..{second + 4}].copy_from_slice(&0xaabbccddu32.to_le_bytes());",
                f"    unsafe {{ fn_{address}(data.as_mut_ptr(), 0x11223344, 0xaabbccdd); }}",
                "    assert_eq!(data, expected);", "}",
            ])
            continue
        if kind == "constant":
            lines.extend([f"/// `{args.module}:{address}` — costante dword.",
                          f"pub fn fn_{address}() -> u32 {{ {spec}u32 }}", "#[test]",
                          f"fn test_{address}() {{ assert_eq!(fn_{address}(), {spec}u32); }}"])
            continue
        if kind in ("getter", "setter"):
            offset = spec
            lines.append(f"/// `{args.module}:{address}` — {kind} dword.")
            if kind == "getter":
                lines.append(f"pub unsafe fn fn_{address}(ptr: *const u8) -> u32 {{ (ptr.add({offset}) as *const u32).read_unaligned() }}")
                action = f"assert_eq!(unsafe {{ fn_{address}(data.as_ptr()) }}, 0xdeadbeefu32);"
            else:
                lines.append(f"pub unsafe fn fn_{address}(ptr: *mut u8, value: u32) {{ (ptr.add({offset}) as *mut u32).write_unaligned(value); }}")
                action = f"unsafe {{ fn_{address}(data.as_mut_ptr(), 0xdeadbeefu32); }} assert_eq!(&data[{offset}..{offset + 4}], &0xdeadbeefu32.to_le_bytes());"
            lines.extend(["#[test]", f"fn test_{address}() {{", "let mut data = [0u8; 4096];",
                          f"data[{offset}..{offset + 4}].copy_from_slice(&0xdeadbeefu32.to_le_bytes());" if kind == "getter" else "",
                          action, "}"])
            continue
        first, second = spec
        lines.extend([
            f"/// `{args.module}:{address}` — copia sequenziale di due dword.",
            f"pub unsafe fn fn_{address}(this: *const u8, out: *mut u32) {{",
            f"    out.write_unaligned((this.add({first}) as *const u32).read_unaligned());",
            f"    out.add(1).write_unaligned((this.add({second}) as *const u32).read_unaligned());",
            "}",
            "#[test]",
            f"fn test_{address}() {{",
            "    let mut data = [0u8; 4096];",
            "    for (i, byte) in data.iter_mut().enumerate() { *byte = ((i * 37 + 13) & 255) as u8; }",
            f"    let expected = [u32::from_le_bytes(data[{first}..{first + 4}].try_into().unwrap()),",
            f"                    u32::from_le_bytes(data[{second}..{second + 4}].try_into().unwrap())];",
            "    let mut out = [0u32; 2];",
            f"    unsafe {{ fn_{address}(data.as_ptr(), out.as_mut_ptr()); }}",
            "    assert_eq!(out, expected);",
            "}",
        ])
    source.write_text("\n".join(lines) + "\n", encoding="utf-8")
    report = {
        "module": args.module, "corpus_sha256": hashlib.sha256((FUNCTIONS / f"{args.module}.jsonl").read_bytes()).hexdigest(),
        "pending": len(pending), "generated": len(selected), "unsupported": len(pending) - len(selected),
        "compiled": 0, "tested": 0, "equivalence_proven": 0,
        "addresses": [r["address"] for r, _, _ in selected],
        "families": {kind: sum(1 for _, k, _ in selected if k == kind) for kind in ("copy_pair", "write_pair", "getter", "setter", "constant")},
    }
    status = 1
    if not selected:
        report["error"] = "nessun candidato riconosciuto"
    else:
        env = dict(os.environ, TMP=str(run), TEMP=str(run))
        try:
            compiled = subprocess.run([args.rustc, "--edition=2021", "--test", str(source), "-o", str(executable)],
                                      capture_output=True, text=True, timeout=180, env=env)
            (run / "compile.log").write_text(compiled.stdout + compiled.stderr, encoding="utf-8")
            report["compile_exit"] = compiled.returncode
            if compiled.returncode == 0:
                report["compiled"] = len(selected)
                tested = subprocess.run([str(executable), "--test-threads=1"], capture_output=True, text=True,
                                        timeout=180, env=env)
                (run / "test.log").write_text(tested.stdout + tested.stderr, encoding="utf-8")
                report["test_exit"] = tested.returncode
                if tested.returncode == 0:
                    report["tested"] = len(selected)
                    status = 0
        except (OSError, subprocess.TimeoutExpired) as exc:
            report["error"] = str(exc)
    report["elapsed_seconds"] = round(time.perf_counter() - start, 3)
    (run / "report.json").write_text(json.dumps(report, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(json.dumps({**report, "run": str(run)}, ensure_ascii=False))
    return status


def cmd_pilot_all(args: argparse.Namespace) -> int:
    start = time.perf_counter()
    overrides = json.loads(OVERRIDES.read_text(encoding="utf-8"))
    totals = {"modules": 0, "generated": 0, "compiled": 0, "tested": 0, "failed": 0}
    for path in sorted(FUNCTIONS.glob("*.jsonl")):
        module = path.stem
        if module.startswith("retry_") or not re.fullmatch(r"[a-z0-9_]+", module):
            continue
        records = load_module(module)
        if not any(f"{module}:{r['address']}" not in overrides
                   and (copy_pair_spec(r) is not None or write_pair_spec(r) is not None or scalar_spec(r) is not None) for r in records):
            continue
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            code = cmd_pilot(argparse.Namespace(module=module, output=args.output, rustc=args.rustc))
        result = json.loads(output.getvalue())
        totals["modules"] += 1
        for name in ("generated", "compiled", "tested"):
            totals[name] += result[name]
        totals["failed"] += int(code != 0)
        print(json.dumps(result, ensure_ascii=False), flush=True)
    totals["elapsed_seconds"] = round(time.perf_counter() - start, 3)
    totals["equivalence_proven"] = 0
    print("TOTAL " + json.dumps(totals), flush=True)
    return 1 if totals["failed"] else 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)

    pilot = sub.add_parser("pilot", help="genera e verifica in modo isolato il pilota copy-pair")
    pilot.add_argument("--module", required=True)
    pilot.add_argument("--output", type=Path, default=ROOT / ".parity" / "translation-pilot")
    pilot.add_argument("--rustc", default="rustc")
    pilot.set_defaults(func=cmd_pilot)

    all_pilots = sub.add_parser("pilot-all", help="esegue il pilota sui moduli con candidati riconosciuti")
    all_pilots.add_argument("--output", type=Path, default=ROOT / ".parity" / "translation-pilot")
    all_pilots.add_argument("--rustc", default="rustc")
    all_pilots.set_defaults(func=cmd_pilot_all)

    scan = sub.add_parser("scan")
    scan.add_argument("--module", default="msofd")
    scan.set_defaults(func=cmd_scan)

    emit = sub.add_parser("emit-com")
    emit.add_argument("--module", default="msofd")
    emit.add_argument("--out", required=True)
    emit.set_defaults(func=cmd_emit_com)

    pack = sub.add_parser("pack")
    pack.add_argument("--module", default="msofd")
    pack.add_argument("--addresses", required=True)
    pack.add_argument("--out", required=True)
    pack.set_defaults(func=cmd_pack)

    array = sub.add_parser("emit-array")
    array.add_argument("--module", default="msofd")
    array.add_argument("--out", required=True)
    array.add_argument("--rust-module", default="msofd_array")
    array.add_argument("--lotto", default="1B-65")
    array.set_defaults(func=cmd_emit_array)

    over = sub.add_parser("overrides")
    over.add_argument("--module", default="msofd")
    over.add_argument("--manifest", required=True)
    over.add_argument("--rust-module", default="msofd_auto")
    over.add_argument("--lotto", required=True)
    over.set_defaults(func=cmd_overrides)

    args = parser.parse_args()
    return args.func(args)


if __name__ == "__main__":
    sys.exit(main())
