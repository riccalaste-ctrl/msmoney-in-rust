#!/usr/bin/env python3
"""Seleziona 100 funzioni eseguibili in isolamento e genera i casi di confronto.

Criteri: un solo blocco, nessuna CALL/CALLIND/BRANCH/CBRANCH/BRANCHIND,
nessuna LOAD/STORE, solo opcode supportati dal generatore, RETURN finale.
Gli input sono i varnode letti prima di essere scritti; gli output sono tutti
i varnode scritti. I valori sono piccoli e non nulli, per evitare divisioni
per zero e shift estremi.
"""
from __future__ import annotations

import argparse
import json
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from pcode_to_rust import BINARY, FLOAT_BINARY, FLOAT_UNARY, UNARY  # noqa: E402

ALLOWED = set(BINARY) | set(UNARY) | set(FLOAT_BINARY) | set(FLOAT_UNARY)
ALLOWED |= {"PIECE", "SUBPIECE", "POPCOUNT"}
FORBIDDEN = {"LOAD", "STORE", "CALL", "CALLIND", "BRANCH", "CBRANCH", "BRANCHIND", "CALLOTHER"}
SIZES = {1, 2, 4, 8}


def vn_key(v: dict) -> tuple[int, int, int]:
    return (int(v["space"]), int(v["offset"], 16), int(v["size"]))


def value_for(size: int, index: int) -> int:
    if size == 1:
        return (3 + index) & 0xFF
    if size == 2:
        return (0x1234 + index) & 0xFFFF
    if size == 4:
        return (3 + index) & 0xFFFFFFFF
    return (3 + index) & 0xFFFFFFFFFFFFFFFF


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--input", required=True)
    parser.add_argument("--out-jsonl", required=True)
    parser.add_argument("--out-cases", required=True)
    parser.add_argument("--out-rust", required=True)
    parser.add_argument("--out-report", required=True)
    parser.add_argument("--n", type=int, default=100)
    parser.add_argument("--seed", type=int, default=42)
    args = parser.parse_args()

    rng = random.Random(args.seed)
    program = None
    sample: list[dict] = []
    eligible = 0
    with open(args.input, encoding="utf-8") as handle:
        for line in handle:
            if not line.strip():
                continue
            record = json.loads(line)
            if record.get("type") == "program":
                program = record
                continue
            if record.get("type") != "function":
                continue
            blocks = record["blocks"]
            if len(blocks) != 1:
                continue
            ops = blocks[0].get("ops", [])
            if len(ops) < 2 or ops[-1]["opcode"] != "RETURN":
                continue
            body = ops[:-1]
            if any(op["opcode"] not in ALLOWED or op["opcode"] in FORBIDDEN for op in body):
                continue
            if not any(op.get("out") for op in body):
                continue
            ok = True
            for op in body:
                for v in (op.get("in") or []):
                    if int(v["size"]) not in SIZES:
                        ok = False
                if op.get("out") and int(op["out"]["size"]) not in SIZES:
                    ok = False
            if not ok:
                continue
            eligible += 1
            if len(sample) < args.n:
                sample.append(record)
            else:
                j = rng.randrange(eligible)
                if j < args.n:
                    sample[j] = record

    if program is None:
        raise SystemExit("manca il record program")
    if len(sample) < args.n:
        raise SystemExit(f"trovate solo {len(sample)} funzioni eleggibili, richieste {args.n}")

    sample.sort(key=lambda f: int(f["entry"], 16))
    with open(args.out_jsonl, "w", encoding="utf-8") as handle:
        handle.write(json.dumps(program, ensure_ascii=False) + "\n")
        for func in sample:
            handle.write(json.dumps(func, ensure_ascii=False) + "\n")

    case_lines: list[str] = []
    rust_cases: list[str] = []
    details = []
    for func in sample:
        entry = int(func["entry"], 16)
        ops = func["blocks"][0]["ops"][:-1]
        defined: set[tuple[int, int, int]] = set()
        inputs: list[tuple[int, int, int]] = []
        outputs: list[tuple[int, int, int]] = []
        seen_inputs: set[tuple[int, int, int]] = set()
        seen_outputs: set[tuple[int, int, int]] = set()
        for op in ops:
            for v in (op.get("in") or []):
                key = vn_key(v)
                if key[0] != 48 and key not in defined and key not in seen_inputs:
                    inputs.append(key)
                    seen_inputs.add(key)
            out = op.get("out")
            if out:
                key = vn_key(out)
                defined.add(key)
                if key[0] != 48 and key not in seen_outputs:
                    outputs.append(key)
                    seen_outputs.add(key)
        input_values = [(space, offset, size, value_for(size, i)) for i, (space, offset, size) in enumerate(inputs)]
        input_text = ",".join(f"{s}:{o:x}:{z}={v:x}" for s, o, z, v in input_values)
        output_text = ",".join(f"{s}:{o:x}:{z}" for s, o, z in outputs)
        case_lines.append(f"{entry:08x}|{input_text}|{output_text}")
        in_rust = ", ".join(f"({s}, 0x{o:x}u64, {z}, 0x{v:x}u64)" for s, o, z, v in input_values)
        out_rust = ", ".join(f"({s}, 0x{o:x}u64, {z})" for s, o, z in outputs)
        rust_cases.append(f"    (0x{entry:08x}u64, &[{in_rust}], &[{out_rust}]),")
        details.append({"entry": f"{entry:08x}", "ops": len(ops), "inputs": len(inputs), "outputs": len(outputs)})

    Path(args.out_cases).write_text("\n".join(case_lines) + "\n", encoding="utf-8")
    rust = [
        "use pcode_bench::generated::lookup;",
        "use pcode_bench::runtime::{vn, State};",
        "use pcode_bench::CONST_SPACE;",
        "",
        "#[allow(clippy::type_complexity)]",
        "const CASES: &[(u64, &[(u32, u64, u8, u64)], &[(u32, u64, u8)])] = &[",
        *rust_cases,
        "];",
        "",
        "#[test]",
        "fn semantic_cases() {",
        "    for (entry, inputs, outputs) in CASES {",
        "        let mut st = State::new(CONST_SPACE, 16);",
        "        for (space, offset, size, value) in *inputs {",
        "            st.set(vn(*space, *offset, *size), *value).unwrap();",
        "        }",
        "        let f = lookup(*entry).expect(\"entry mancante\");",
        "        match f(&mut st) {",
        "            Ok(()) => {",
        "                let mut parts = Vec::new();",
        "                for (space, offset, size) in *outputs {",
        "                    let value = st.get(vn(*space, *offset, *size)).unwrap();",
        "                    parts.push(format!(\"{}:{}:{}={:x}\", space, offset, size, value));",
        "                }",
        "                println!(\"RUST|{:08x}|{}\", entry, parts.join(\",\"));",
        "            }",
        "            Err(e) => println!(\"RUST_ERR|{:08x}|{:?}\", entry, e),",
        "        }",
        "    }",
        "}",
        "",
    ]
    Path(args.out_rust).write_text("\n".join(rust), encoding="utf-8")

    report = {
        "eligible": eligible,
        "selected": len(sample),
        "seed": args.seed,
        "cases": details,
    }
    Path(args.out_report).write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({k: v for k, v in report.items() if k != "cases"}))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
