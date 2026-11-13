#!/usr/bin/env python3
"""Campiona un JSONL Raw P-Code e misura la distribuzione degli opcode.

Il campione e' deterministico: reservoir sampling con seed fisso, quindi
dipende solo dall'ordine del file di input e dal seed. Non e' un campione
stratificato: serve a stimare le percentuali reali del modulo, non a
sovracampionare i casi rari.

Uso:
    python tools/bench_pcode_sample.py \
        --input corpus/pcode_bench/mnyob99.raw.jsonl \
        --out corpus/pcode_bench/mnyob99.10k.raw.jsonl \
        --n 10000 --seed 0 \
        --report corpus/pcode_bench/mnyob99.10k.sample.json
"""
from __future__ import annotations

import argparse
import json
import random
import sys
from collections import Counter
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from pcode_to_rust import BINARY, UNARY  # noqa: E402

SUPPORTED_OPS = set(BINARY) | set(UNARY) | {
    "LOAD",
    "STORE",
    "CALL",
    "CALLIND",
    "PIECE",
    "SUBPIECE",
    "BRANCH",
    "CBRANCH",
    "RETURN",
}
FLOAT_PREFIXES = ("FLOAT", "TRUNC", "CEIL", "FLOOR", "ROUND", "INT2FLOAT")


def is_float_opcode(opcode: str) -> bool:
    return opcode.startswith(FLOAT_PREFIXES)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--input", required=True)
    parser.add_argument("--out", required=True)
    parser.add_argument("--n", type=int, default=10000)
    parser.add_argument("--seed", type=int, default=0)
    parser.add_argument("--report", default="")
    args = parser.parse_args()

    rng = random.Random(args.seed)
    program = None
    sample: list[dict] = []
    total = 0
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
            total += 1
            if len(sample) < args.n:
                sample.append(record)
            else:
                j = rng.randrange(total)
                if j < args.n:
                    sample[j] = record

    if program is None:
        raise SystemExit("manca il record program")
    if not sample:
        raise SystemExit("nessuna funzione nel campione")
    sample.sort(key=lambda f: f["entry"])
    with open(args.out, "w", encoding="utf-8") as handle:
        handle.write(json.dumps(program, ensure_ascii=False) + "\n")
        for func in sample:
            handle.write(json.dumps(func, ensure_ascii=False) + "\n")

    opcodes: Counter[str] = Counter()
    float_ops: Counter[str] = Counter()
    unsupported_ops: Counter[str] = Counter()
    branchind_blocks = 0
    branchind_internal = 0
    branchind_external = 0
    branchind_mixed = 0
    functions_with_branchind = 0
    functions_with_float = 0
    functions_with_unsupported = 0
    ops_total = 0
    for func in sample:
        func_unsupported = False
        func_branchind = False
        func_float = False
        for block in func["blocks"]:
            block_ops = block.get("ops", [])
            for op in block_ops:
                opcode = op["opcode"]
                opcodes[opcode] += 1
                ops_total += 1
                if is_float_opcode(opcode):
                    float_ops[opcode] += 1
                    func_float = True
                if opcode not in SUPPORTED_OPS:
                    unsupported_ops[opcode] += 1
                    func_unsupported = True
            if block_ops and block_ops[-1]["opcode"] == "BRANCHIND":
                branchind_blocks += 1
                func_branchind = True
                succ = block.get("successors", [])
                internal = sum(1 for s in succ if "block" in s)
                if internal == 0:
                    branchind_external += 1
                elif internal == len(succ):
                    branchind_internal += 1
                else:
                    branchind_mixed += 1
        if func_branchind:
            functions_with_branchind += 1
        if func_float:
            functions_with_float += 1
        if func_unsupported:
            functions_with_unsupported += 1

    report = {
        "input": args.input,
        "input_bytes": Path(args.input).stat().st_size,
        "functions_total": total,
        "functions_sampled": len(sample),
        "seed": args.seed,
        "ops_sampled": ops_total,
        "sample_bytes": Path(args.out).stat().st_size,
        "opcodes": dict(opcodes.most_common()),
        "float_ops": dict(float_ops.most_common()),
        "unsupported_opcodes": dict(unsupported_ops.most_common()),
        "functions_with_unsupported_opcode": functions_with_unsupported,
        "functions_with_branchind": functions_with_branchind,
        "functions_with_float": functions_with_float,
        "branchind_blocks": branchind_blocks,
        "branchind_internal": branchind_internal,
        "branchind_external": branchind_external,
        "branchind_mixed": branchind_mixed,
    }
    if args.report:
        Path(args.report).write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({k: v for k, v in report.items() if k not in ("opcodes", "float_ops", "unsupported_opcodes")}))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
