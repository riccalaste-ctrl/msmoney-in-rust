#!/usr/bin/env python3
"""Genera l'ondata 1B-91 da `predicate_wave_candidates.json`.

Il file `src/translated/predicate_wave.rs` contiene 139 funzioni e 139 test:
predicati su campi, getter annidati e costanti a zero argomenti. Le forme sono
state selezionate dal decompilato; nessuna funzione contiene chiamate, tabelle,
vtable o COM. `compila` resta distinto da `equivalenza provata`.
"""
from __future__ import annotations

import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CANDIDATES = ROOT / "tools" / "predicate_wave_candidates.json"
OVERRIDES = ROOT / "tools" / "functions_overrides.json"
SOURCE = ROOT / "src" / "translated" / "predicate_wave.rs"

TYPE_MAP = {
    "undefined1": "u8", "byte": "u8", "uchar": "u8", "char": "u8",
    "undefined2": "u16", "ushort": "u16", "short": "i16",
    "undefined4": "u32", "undefined": "u32", "uint": "u32", "ulong": "u32",
    "CURID": "u32", "SECURITY_LEVEL": "u32",
    "int": "i32", "long": "i32",
    "undefined8": "u64", "ulonglong": "u64", "longlong": "i64",
    "float": "f32", "double": "f64", "bool": "bool",
}
SIZE = {"u8": 1, "u16": 2, "i16": 2, "u32": 4, "i32": 4, "u64": 8, "i64": 8, "f32": 4, "f64": 8, "bool": 1}
SENTINEL = {
    "u8": "0xA5u8", "u16": "0xA5A5u16", "u32": "0xA5A5_5A5Au32",
    "u64": "0xA5A5_5A5A_5A5A_5A5Au64", "i16": "-12345i16",
    "i32": "-123456789i32", "i64": "-123456789012345i64",
    "f32": "12.5f32", "f64": "-3.25f64", "bool": "true",
}


def rust_name(item: dict) -> str:
    return f"fn_{item['module']}_{item['address']}"


def literal(value: str, typ: str) -> str:
    if typ == "bool":
        return "true" if int(value, 0) != 0 else "false"
    return f"{value} as {typ}"


def main() -> int:
    items = json.loads(CANDIDATES.read_text(encoding="utf-8"))
    overrides = json.loads(OVERRIDES.read_text(encoding="utf-8"))
    lines = [
        "//! Ondata `1B-91`: predicati, getter annidati e costanti.",
        "//!",
        "//! Ogni funzione conserva l'offset del decompilato. I getter annidati",
        "//! leggono il primo puntatore con la larghezza del target e poi il campo",
        "//! scalare. `compila` non significa equivalenza runtime.",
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
        "unsafe fn read_ptr(base: *const u8, offset: usize) -> *const u8 {",
        "    (base.add(offset) as *const *const u8).read_unaligned()",
        "}",
        "",
        "unsafe fn write_ptr(base: *mut u8, offset: usize, value: *mut u8) {",
        "    (base.add(offset) as *mut *mut u8).write_unaligned(value);",
        "}",
        "",
    ]

    for item in items:
        typ = TYPE_MAP[item["type"]]
        name = rust_name(item)
        kind = item["kind"]
        lines.append(f"/// `{item['module']}:{item['address']}` — {item['name']}: {item['body']}")
        if kind == "nested":
            lines.append(f"pub unsafe fn {name}(this: *const u8) -> {typ} {{")
            lines.append(f"    let inner = read_ptr(this, {int(item['off'], 0)});")
            lines.append(f"    read_at(inner, {int(item['off2'], 0)})")
            lines.append("}")
        elif kind == "cmp0":
            lines.append(f"pub unsafe fn {name}(this: *const u8) -> bool {{")
            op = item["op"]
            lines.append(f"    read_at::<{typ}>(this, {int(item['off'], 0)}) {op} 0")
            lines.append("}")
        elif kind == "cmpconst":
            lines.append(f"pub unsafe fn {name}(this: *const u8) -> bool {{")
            op = item["op"]
            lines.append(
                f"    read_at::<{typ}>(this, {int(item['off'], 0)}) {op} {literal(item['value'], typ)}"
            )
            lines.append("}")
        elif kind == "mask":
            lines.append(f"pub unsafe fn {name}(this: *const u8) -> bool {{")
            lines.append(
                f"    (read_at::<{typ}>(this, {int(item['off'], 0)}) & {literal(item['value'], typ)}) != 0"
            )
            lines.append("}")
        elif kind == "add":
            lines.append(f"pub unsafe fn {name}(this: *const u8) -> {typ} {{")
            lines.append(
                f"    read_at::<{typ}>(this, {int(item['off'], 0)}).wrapping_add({literal(item['value'], typ)})"
            )
            lines.append("}")
        elif kind == "const":
            lines.append(f"pub fn {name}() -> {typ} {{")
            lines.append(f"    {literal(item['value'], typ)}")
            lines.append("}")
        else:
            raise ValueError(kind)
        lines.append("")

    lines.extend(["#[cfg(test)]", "mod tests {", "    use super::*;", ""])

    for item in items:
        typ = TYPE_MAP[item["type"]]
        name = rust_name(item)
        kind = item["kind"]
        tname = f"test_{item['module']}_{item['address']}"
        lines.append("    #[test]")
        lines.append(f"    fn {tname}() {{")
        if kind == "const":
            lines.append(f"        assert_eq!({name}(), {literal(item['value'], typ)});")
            lines.append("    }")
            lines.append("")
            continue
        off = int(item["off"], 0)
        if kind == "nested":
            off2 = int(item["off2"], 0)
            outer_size = max(off + 24, 32)
            inner_size = max(off2 + SIZE[typ] + 16, 32)
            lines.append(f"        let mut outer = vec![0u8; 0x{outer_size:x}];")
            lines.append(f"        let mut inner = vec![0u8; 0x{inner_size:x}];")
            lines.append("        unsafe {")
            lines.append("            write_ptr(outer.as_mut_ptr(),")
            lines.append(f"                {off}, inner.as_mut_ptr());")
            lines.append(f"            write_at(inner.as_mut_ptr(), {off2}, {SENTINEL[typ]});")
            lines.append(f"            assert_eq!({name}(outer.as_ptr()), {SENTINEL[typ]});")
            lines.append("        }")
        else:
            size = max(off + SIZE[typ] + 16, 32)
            lines.append(f"        let mut b = vec![0u8; 0x{size:x}];")
            lines.append("        unsafe {")
            if kind == "cmp0":
                lines.append(f"            write_at(b.as_mut_ptr(), {off}, 0 as {typ});")
                expected_zero = "true" if item["op"] == "==" else "false"
                expected_one = "false" if item["op"] == "==" else "true"
                lines.append(f"            assert!({expected_zero} == {name}(b.as_ptr()));")
                lines.append(f"            write_at(b.as_mut_ptr(), {off}, 1 as {typ});")
                lines.append(f"            assert!({expected_one} == {name}(b.as_ptr()));")
            elif kind == "cmpconst":
                val = literal(item["value"], typ)
                op = item["op"]
                lines.append(f"            write_at(b.as_mut_ptr(), {off}, {val});")
                expected_equal = "true" if op in ("==", "<=", ">=") else "false"
                lines.append(f"            assert!({expected_equal} == {name}(b.as_ptr()));")
                if op in ("==", "!="):
                    lines.append(f"            write_at(b.as_mut_ptr(), {off}, ({val}).wrapping_add(1));")
                    expected_diff = "false" if op == "==" else "true"
                    lines.append(f"            assert!({expected_diff} == {name}(b.as_ptr()));")
            elif kind == "mask":
                val = literal(item["value"], typ)
                lines.append(f"            write_at(b.as_mut_ptr(), {off}, 0 as {typ});")
                lines.append(f"            assert!(!{name}(b.as_ptr()));")
                lines.append(f"            write_at(b.as_mut_ptr(), {off}, {val});")
                lines.append(f"            assert!({name}(b.as_ptr()));")
            elif kind == "add":
                val = literal(item["value"], typ)
                lines.append(f"            write_at(b.as_mut_ptr(), {off}, 5 as {typ});")
                lines.append(f"            assert_eq!({name}(b.as_ptr()), (5 as {typ}).wrapping_add({val}));")
            lines.append("        }")
        lines.append("    }")
        lines.append("")

    lines.append("}")
    SOURCE.write_text("\n".join(lines) + "\n", encoding="utf-8")

    for item in items:
        overrides[item["key"]] = {
            "stato": "compila",
            "rust": f"translated::predicate_wave::{rust_name(item)}",
            "prova": "test predicate_wave; cargo test --lib translated::predicate_wave",
            "lotto": "1B-91",
        }
    OVERRIDES.write_text(json.dumps(overrides, ensure_ascii=False, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    print(json.dumps({"functions": len(items), "overrides": len(overrides), "source": str(SOURCE)}, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
