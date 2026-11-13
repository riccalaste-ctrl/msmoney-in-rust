#!/usr/bin/env python3
"""Genera l'ondata di accessor/setter scalari da `field_wave_candidates.json`.

Le funzioni sono ricavate dal decompilato, non inventate: ogni corpo deve essere
un singolo load/store su `this`/`param_1` con un offset esplicito. Il file
`src/translated/field_wave.rs` contiene una funzione Rust per indirizzo e un test
di layout per funzione. Gli override vengono aggiornati con stato `compila`.
"""
from __future__ import annotations

import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CANDIDATES = ROOT / "tools" / "field_wave_candidates.json"
OVERRIDES = ROOT / "tools" / "functions_overrides.json"
SOURCE = ROOT / "src" / "translated" / "field_wave.rs"

TYPE_MAP = {
    "undefined1": "u8",
    "byte": "u8",
    "uchar": "u8",
    "char": "u8",
    "undefined2": "u16",
    "ushort": "u16",
    "short": "i16",
    "undefined4": "u32",
    "uint": "u32",
    "ulong": "u32",
    "CURID": "u32",
    "SECURITY_LEVEL": "u32",
    "int": "i32",
    "long": "i32",
    "undefined8": "u64",
    "ulonglong": "u64",
    "longlong": "i64",
    "float": "f32",
    "double": "f64",
}

SENTINEL = {
    "u8": "0xA5u8",
    "u16": "0xA5A5u16",
    "u32": "0xA5A5_5A5Au32",
    "u64": "0xA5A5_5A5A_5A5A_5A5Au64",
    "i16": "-12345i16",
    "i32": "-123456789i32",
    "i64": "-123456789012345i64",
    "f32": "12.5f32",
    "f64": "-3.25f64",
}

SIZE = {"u8": 1, "u16": 2, "i16": 2, "u32": 4, "i32": 4, "u64": 8, "i64": 8, "f32": 4, "f64": 8}


def rust_name(item: dict) -> str:
    return f"fn_{item['module']}_{item['address']}"


def main() -> int:
    items = json.loads(CANDIDATES.read_text(encoding="utf-8"))
    overrides = json.loads(OVERRIDES.read_text(encoding="utf-8"))

    lines = [
        "//! Ondata di accessor/setter scalari generata da `tools/generate_field_wave.py`.",
        "//!",
        "//! Ogni funzione conserva l'offset del decompilato e legge/scrive un tipo",
        "//! scalare. Non contiene chiamate, tabelle o vtable. `compila` non significa",
        "//! equivalenza runtime: i test verificano solo il layout e il valore.",
        "",
        "#![allow(dead_code)]",
        "",
        "unsafe fn read_at<T: Copy>(base: *const u8, offset: usize) -> T {",
        "    (base.add(offset) as *const T).read_unaligned()",
        "}",
        "",
        "unsafe fn write_at<T: Copy>(base: *mut u8, offset: usize, value: T) {",
        "    (base.add(offset) as *mut T).write_unaligned(value);",
        "}",
        "",
    ]

    for item in items:
        typ = TYPE_MAP[item["type"]]
        off = int(item["offset"], 0)
        name = rust_name(item)
        kind = item["kind"]
        lines.append(f"/// `{item['module']}:{item['address']}` — {item['name']}: {item['body']}")
        if kind == "get":
            lines.append(f"pub unsafe fn {name}(this: *const u8) -> {typ} {{")
            lines.append(f"    read_at(this, {off})")
            lines.append("}")
        elif kind == "set":
            lines.append(f"pub unsafe fn {name}(this: *mut u8, value: {typ}) {{")
            lines.append(f"    write_at(this, {off}, value);")
            lines.append("}")
        elif kind == "bool":
            lines.append(f"pub unsafe fn {name}(this: *const u8) -> bool {{")
            lines.append(f"    read_at::<{typ}>(this, {off}) != 0")
            lines.append("}")
        else:
            raise ValueError(kind)
        lines.append("")

    lines.extend(["#[cfg(test)]", "mod tests {", "    use super::*;", ""])

    for item in items:
        typ = TYPE_MAP[item["type"]]
        off = int(item["offset"], 0)
        size = max(off + SIZE[typ] + 16, 32)
        name = rust_name(item)
        tname = f"test_{item['module']}_{item['address']}"
        lines.append("    #[test]")
        lines.append(f"    fn {tname}() {{")
        lines.append(f"        let mut b = vec![0u8; 0x{size:x}];")
        lines.append("        unsafe {")
        if item["kind"] == "get":
            lines.append(f"            write_at(b.as_mut_ptr(), {off}, {SENTINEL[typ]});")
            lines.append(f"            assert_eq!({name}(b.as_ptr()), {SENTINEL[typ]});")
        elif item["kind"] == "set":
            lines.append(f"            {name}(b.as_mut_ptr(), {SENTINEL[typ]});")
            lines.append(f"            assert_eq!(read_at::<{typ}>(b.as_ptr(), {off}), {SENTINEL[typ]});")
        elif item["kind"] == "bool":
            lines.append(f"            write_at(b.as_mut_ptr(), {off}, 0 as {typ});")
            lines.append(f"            assert!(!{name}(b.as_ptr()));")
            lines.append(f"            write_at(b.as_mut_ptr(), {off}, 1 as {typ});")
            lines.append(f"            assert!({name}(b.as_ptr()));")
        lines.append("        }")
        lines.append("    }")
        lines.append("")

    lines.append("}")
    SOURCE.write_text("\n".join(lines) + "\n", encoding="utf-8")

    for item in items:
        overrides[item["key"]] = {
            "stato": "compila",
            "rust": f"translated::field_wave::{rust_name(item)}",
            "prova": "test field_wave; cargo test --lib translated::field_wave",
            "lotto": "1B-90",
        }
    OVERRIDES.write_text(json.dumps(overrides, ensure_ascii=False, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    print(json.dumps({"functions": len(items), "overrides": len(overrides), "source": str(SOURCE)}, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
