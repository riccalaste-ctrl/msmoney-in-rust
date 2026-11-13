#!/usr/bin/env python3
"""Scopre i candidati dell'ondata predicati (lotto 1B-91).

Le forme ammesse sono ricavate dal decompilato e non contengono chiamate,
tabelle globali, vtable o COM. Il risultato viene scritto in
`tools/predicate_wave_candidates.json`; il generatore successivo non riscansiona
il corpus.
"""
from __future__ import annotations

import glob
import json
import os
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LEDGER = ROOT / "BATCH_LEDGER.json"
OVERRIDES = ROOT / "tools" / "functions_overrides.json"
OUT = ROOT / "tools" / "predicate_wave_candidates.json"

BASE = r"(?:this|\(int\)this|param_1|\(int\)param_1)"
TYPE_MAP = {
    "undefined1": "u8", "byte": "u8", "uchar": "u8", "char": "u8",
    "undefined2": "u16", "ushort": "u16", "short": "i16",
    "undefined4": "u32", "undefined": "u32", "uint": "u32", "ulong": "u32",
    "CURID": "u32", "SECURITY_LEVEL": "u32",
    "int": "i32", "long": "i32",
    "undefined8": "u64", "ulonglong": "u64", "longlong": "i64",
    "float": "f32", "double": "f64", "bool": "bool",
}

PATTERNS = {
    "nested": re.compile(
        rf"^return \*\((?P<t>[^*]+?)\s*\*\)\(\*\(int \*\)\((?P<base>{BASE}) \+ (?P<off>0x[0-9a-fA-F]+|\d+)\) \+ (?P<off2>0x[0-9a-fA-F]+|\d+)\);$"
    ),
    "cmp0": re.compile(
        rf"^return \*\((?P<t>[^*]+?)\s*\*\)\((?P<base>{BASE}) \+ (?P<off>0x[0-9a-fA-F]+|\d+)\) (?P<op>==|!=) 0;$"
    ),
    "cmpconst": re.compile(
        rf"^return \*\((?P<t>[^*]+?)\s*\*\)\((?P<base>{BASE}) \+ (?P<off>0x[0-9a-fA-F]+|\d+)\) (?P<op>==|!=|<|>|<=|>=) (?P<val>0x[0-9a-fA-F]+|\d+);$"
    ),
    "mask": re.compile(
        rf"^return \(\*\((?P<t>[^*]+?)\s*\*\)\((?P<base>{BASE}) \+ (?P<off>0x[0-9a-fA-F]+|\d+)\) & (?P<val>0x[0-9a-fA-F]+|\d+)\) != 0;$"
    ),
    "add": re.compile(
        rf"^return \*\((?P<t>[^*]+?)\s*\*\)\((?P<base>{BASE}) \+ (?P<off>0x[0-9a-fA-F]+|\d+)\) \+ (?P<val>0x[0-9a-fA-F]+|\d+);$"
    ),
    "const": re.compile(r"^return (?P<val>0x[0-9a-fA-F]+|\d+);$"),
}


def main() -> int:
    ledger = json.loads(LEDGER.read_text(encoding="utf-8"))
    overrides = json.loads(OVERRIDES.read_text(encoding="utf-8"))
    accepted = set(overrides)
    addr2batch = {a: b["batch"] for b in ledger["batches"] for a in b["addresses"]}
    found: list[dict] = []

    for path in glob.glob(str(ROOT / "corpus" / "functions" / "*.jsonl")):
        mod = os.path.basename(path).removesuffix(".jsonl")
        if "retry" in mod:
            continue
        for line in open(path, encoding="utf-8"):
            try:
                item = json.loads(line)
            except json.JSONDecodeError:
                continue
            address = item["address"]
            module = item.get("module", mod)
            key = f"{module}:{address}"
            if key in accepted or address not in addr2batch:
                continue
            if item.get("thunk") or item.get("external"):
                continue
            name = str(item.get("name", ""))
            if name.startswith(("Catch@", "Unwind@")):
                continue
            body = item.get("decompiled", "")
            if not body:
                continue
            brace = body[body.find("{") + 1:body.rfind("}")].strip().replace("\r", "")
            lines = [x.strip() for x in brace.splitlines() if x.strip() and not x.strip().startswith("//")]
            if lines and lines[-1] == "return;":
                lines.pop()
            if len(lines) != 1:
                continue
            statement = lines[0]
            signature = item.get("signature", "")
            params = signature[signature.find("(") + 1:signature.rfind(")")].strip()

            kind = ""
            match = None
            for candidate_kind, regex in PATTERNS.items():
                match = regex.match(statement)
                if match:
                    kind = candidate_kind
                    break
            if not match:
                continue
            if kind == "const":
                if params not in ("", "void"):
                    continue
                return_type = signature.split("(", 1)[0].strip().split()[0]
                if return_type not in TYPE_MAP:
                    continue
                found.append({
                    "key": key, "module": module, "address": address,
                    "batch": addr2batch[address], "name": name,
                    "signature": signature, "kind": kind,
                    "type": return_type, "value": match.group("val"),
                    "body": statement,
                })
                continue

            if kind == "nested":
                field_type = match.group("t").strip()
            else:
                field_type = match.group("t").strip()
            if field_type not in TYPE_MAP:
                continue
            if kind in ("cmp0", "cmpconst", "mask", "add") and params not in ("", "void"):
                # One pointer parameter is the base; extra parameters are not
                # represented by these bodies.
                if len([p for p in params.split(",") if p.strip()]) != 1:
                    continue
            if kind == "nested" and len([p for p in params.split(",") if p.strip()]) != 1:
                continue
            found.append({
                "key": key, "module": module, "address": address,
                "batch": addr2batch[address], "name": name,
                "signature": signature, "kind": kind,
                "type": field_type,
                "off": match.group("off"),
                "off2": match.groupdict().get("off2"),
                "op": match.groupdict().get("op"),
                "value": match.groupdict().get("val"),
                "body": statement,
            })

    from collections import Counter
    print(json.dumps({
        "candidates": len(found),
        "by_kind": Counter(x["kind"] for x in found),
        "by_module": Counter(x["module"] for x in found).most_common(),
    }, ensure_ascii=False, indent=2))
    OUT.write_text(json.dumps(found, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
