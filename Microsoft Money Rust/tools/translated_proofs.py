#!/usr/bin/env python3
"""Contratto delle prove di equivalenza per le funzioni tradotte.

La prova non è un `cargo check`: ogni voce ha input, output letto dal binario
originale a 32 bit e output della replica Rust. I file sono in
`proofs/translated/` e vengono rigenerati da
`tools/prove_translated_functions.py`.
"""
from __future__ import annotations

import hashlib
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PROOF_DIR = ROOT / "proofs" / "translated"
ORACLE = ROOT / "target" / "oracle" / "inv7_oracle.exe"
ORACLE_SOURCE = ROOT / "tools" / "inv7_oracle.c"
PROBE = ROOT / "target" / "debug" / "translated_probe.exe"
DLL = ROOT.parent / "Money2000_Aggiornato" / "System" / "inv7.ocx"

# Il nome della funzione nel prodotto, l'indirizzo Ghidra, la firma per
# l'oracolo e i casi. `also_calls` copre i wrapper che il prodotto usa
# attraverso un helper pubblico della stessa facade.
FUNCTIONS: list[dict] = [
    {
        "function": "calculate_roi",
        "address": "6003f44d",
        "signature": "d2",
        "cases": [
            {"initial": 100.0, "final": 110.0},
            {"initial": 100.0, "final": 90.0},
            {"initial": 0.0, "final": 10.0},
            {"initial": -100.0, "final": -50.0},
            {"initial": 1.0, "final": 2.0},
            {"initial": 3.0, "final": 4.0},
            {"initial": 200.0, "final": 100.0},
            {"initial": 100.0, "final": 100.0},
        ],
    },
    {
        "function": "make_four_digit_year",
        "address": "600bd92d",
        "signature": "i1",
        "cases": [
            {"year": -1}, {"year": 0}, {"year": 1}, {"year": 30},
            {"year": 31}, {"year": 32}, {"year": 50}, {"year": 68},
            {"year": 69}, {"year": 70}, {"year": 99}, {"year": 100},
            {"year": 1931}, {"year": 1999}, {"year": 2026},
        ],
    },
    {
        "function": "between",
        "address": "6006985a",
        "signature": "i3",
        "cases": [
            {"value": 0, "min": 1, "max": 12},
            {"value": 1, "min": 1, "max": 12},
            {"value": 12, "min": 1, "max": 12},
            {"value": 13, "min": 1, "max": 12},
            {"value": 5, "min": 10, "max": 3},
            {"value": 15, "min": 10, "max": 20},
            {"value": -5, "min": 0, "max": 10},
            {"value": 10, "min": 0, "max": 10},
            {"value": 100, "min": 1, "max": 44},
            {"value": -2147483648, "min": 1, "max": 12},
        ],
    },
    {
        "function": "is_space",
        "address": "600be231",
        "signature": "ch",
        "cases": [
            {"char": 0}, {"char": 9}, {"char": 10}, {"char": 13},
            {"char": 32}, {"char": 65}, {"char": 97}, {"char": 160},
        ],
    },
    {
        "function": "is_alpha",
        "address": "600be24c",
        "signature": "ch",
        "cases": [
            {"char": 65}, {"char": 90}, {"char": 97}, {"char": 122},
            {"char": 64}, {"char": 91}, {"char": 48}, {"char": 0},
            {"char": 127},
        ],
    },
    {
        "function": "upper_ascii",
        "address": "600bfb55",
        "signature": "ch",
        "also_calls": ["upper_ascii_str"],
        "cases": [
            {"char": 97}, {"char": 122}, {"char": 96}, {"char": 123},
            {"char": 65}, {"char": 90}, {"char": 48}, {"char": 0},
        ],
    },
    {
        "function": "is_valid_currency_id",
        "address": "6009877b",
        "signature": "i1",
        "cases": [
            {"id": -1}, {"id": 0}, {"id": 1}, {"id": 44},
            {"id": 45}, {"id": 100}, {"id": 2147483647},
        ],
    },
    {
        "function": "is_digit",
        "address": "600be267",
        "signature": "ch",
        "cases": [
            {"char": 0}, {"char": 47}, {"char": 48}, {"char": 57},
            {"char": 58}, {"char": 65}, {"char": 127}, {"char": 255},
        ],
    },
    {
        "function": "is_leap_year",
        "address": "600bdcad",
        "signature": "i1",
        "cases": [
            {"year": 0}, {"year": 1}, {"year": 4}, {"year": 100},
            {"year": 400}, {"year": 1899}, {"year": 1900}, {"year": 1904},
            {"year": 1999}, {"year": 2000}, {"year": 2023}, {"year": 2024},
        ],
    },
    {
        "function": "days_in_month_original",
        "address": "600bd0ac",
        "signature": "i3",
        "cases": [
            {"month": 0, "year": 2024}, {"month": 1, "year": 2024},
            {"month": 2, "year": 1900}, {"month": 2, "year": 2000},
            {"month": 2, "year": 2023}, {"month": 2, "year": 2024},
            {"month": 3, "year": 2024}, {"month": 4, "year": 2024},
            {"month": 5, "year": 2024}, {"month": 6, "year": 2024},
            {"month": 7, "year": 2024}, {"month": 8, "year": 2024},
            {"month": 9, "year": 2024}, {"month": 10, "year": 2024},
            {"month": 11, "year": 2024}, {"month": 12, "year": 2024},
        ],
    },
    {
        "function": "valid_date_params",
        "address": "600bd7d9",
        "signature": "i3",
        "cases": [
            {"year": 1899, "month": 12, "day": 31},
            {"year": 1900, "month": 1, "day": 1},
            {"year": 1900, "month": 2, "day": 29},
            {"year": 2000, "month": 2, "day": 29},
            {"year": 2023, "month": 2, "day": 28},
            {"year": 2023, "month": 2, "day": 29},
            {"year": 2024, "month": 2, "day": 29},
            {"year": 2024, "month": 4, "day": 30},
            {"year": 2024, "month": 4, "day": 31},
            {"year": 2024, "month": 0, "day": 1},
            {"year": 2024, "month": 13, "day": 1},
            {"year": 2024, "month": 12, "day": 31},
        ],
    },
    {
        "function": "is_valid_date_char",
        "address": "6006faed",
        "signature": "ch",
        "cases": [
            {"char": 0}, {"char": 3}, {"char": 8}, {"char": 22},
            {"char": 24}, {"char": 32}, {"char": 44}, {"char": 45},
            {"char": 46}, {"char": 47}, {"char": 48}, {"char": 57},
            {"char": 58}, {"char": 65}, {"char": 120},
        ],
    },
]

CALL_PATTERNS = {
    item["function"]: [item["function"], *item.get("also_calls", [])]
    for item in FUNCTIONS
}


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for block in iter(lambda: handle.read(1 << 20), b""):
            digest.update(block)
    return digest.hexdigest()


def call_sites(function: str) -> list[dict]:
    """Cerca i call site nel prodotto, escludendo facade, probe e test."""
    needles = [f"api::{name}(" for name in CALL_PATTERNS.get(function, [function])]
    found: list[dict] = []
    for path in sorted((ROOT / "src").rglob("*.rs")):
        relative = path.relative_to(ROOT).as_posix()
        if relative.startswith("src/translated/") or relative == "src/bin/translated_probe.rs":
            continue
        if relative.endswith("_test.rs"):
            continue
        for number, line in enumerate(path.read_text(encoding="utf-8", errors="replace").splitlines(), 1):
            if any(needle in line for needle in needles):
                found.append({"path": relative, "line": number, "text": line.strip()})
    return found


def load_proofs() -> dict[str, dict]:
    proofs: dict[str, dict] = {}
    if not PROOF_DIR.is_dir():
        return proofs
    for path in sorted(PROOF_DIR.glob("*.json")):
        if path.name == "index.json":
            continue
        try:
            data = json.loads(path.read_text(encoding="utf-8"))
        except (OSError, ValueError):
            continue
        if data.get("function"):
            data["_path"] = path.relative_to(ROOT).as_posix()
            proofs[data["function"]] = data
    return proofs


def summary() -> dict:
    proofs = load_proofs()
    rows = []
    for function, data in sorted(proofs.items()):
        cases = data.get("cases", [])
        equal = sum(1 for case in cases if case.get("equal") is True)
        sites = call_sites(function)
        linked = bool(sites)
        rows.append({
            "function": function,
            "address": data.get("original_address"),
            "file": data.get("_path"),
            "cases": len(cases),
            "equal": equal,
            "proof_ok": bool(cases) and equal == len(cases),
            "call_sites": sites,
            "linked": linked,
            "status": (
                "provata_collegata" if linked and cases and equal == len(cases)
                else "provata_scollegata" if cases and equal == len(cases)
                else "prova_incompleta"
            ),
        })
    return {
        "total": len(rows),
        "proven": sum(1 for row in rows if row["proof_ok"]),
        "linked": sum(1 for row in rows if row["linked"]),
        "proven_and_linked": sum(1 for row in rows if row["proof_ok"] and row["linked"]),
        "rows": rows,
    }


if __name__ == "__main__":
    print(json.dumps(summary(), indent=2, ensure_ascii=False))
