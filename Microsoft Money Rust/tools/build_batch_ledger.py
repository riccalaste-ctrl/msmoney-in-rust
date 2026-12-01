#!/usr/bin/env python3
"""Costruisce il ledger dei 314 batch e il registro Rust del prodotto.

Fonti, tutte reali:
  - corpus/pcode_bench/massive/batches/manifest.json
  - corpus/functions/<modulo>.jsonl
  - corpus/pcode_bench/massive/run/artifacts/<batch>/gen_report.json
  - tools/functions_overrides.json

Uso:
    python tools/build_batch_ledger.py
    python tools/build_batch_ledger.py --hash-batches
    python tools/build_batch_ledger.py --check

Il ledger JSON contiene gli indirizzi di ogni batch. Il registro Rust contiene
una riga per batch, non 130.000 righe: gli indirizzi restano nel ledger, il
codice di prodotto usa i moduli per binario.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import re
import sys
from collections import Counter, defaultdict
from datetime import date
from pathlib import Path

from translated_proofs import summary as translated_proof_summary

ROOT = Path(__file__).resolve().parent.parent
MANIFEST = ROOT / "corpus" / "pcode_bench" / "massive" / "batches" / "manifest.json"
BATCH_DIR = ROOT / "corpus" / "pcode_bench" / "massive" / "batches"
ARTIFACTS = ROOT / "corpus" / "pcode_bench" / "massive" / "run" / "artifacts"
CORPUS = ROOT / "corpus" / "functions"
OVERRIDES = ROOT / "tools" / "functions_overrides.json"
SRC = ROOT / "src" / "translated"
LEDGER_JSON = ROOT / "BATCH_LEDGER.json"
LEDGER_MD = ROOT / "BATCH_LEDGER.md"
REGISTRY = SRC / "registry.rs"
ACCEPTED = frozenset({"compila", "tradotta", "equivalenza provata"})

UI_COM = re.compile(
    r"\b(?:HWND|HANDLE|HRESULT|IDispatch|IUnknown|QueryInterface|DialogBox|"
    r"SendMessage|GetDlgItem|IsDlgButtonChecked|CoCreateInstance|"
    r"CreateWindow|DispatchMessage|MessageBox|VARIANT|BSTR|SAFEARRAY)\b",
    re.IGNORECASE,
)


def load_json(path: Path) -> dict:
    return json.loads(path.read_text(encoding="utf-8"))


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1 << 20), b""):
            digest.update(chunk)
    return digest.hexdigest()


def load_module_rows(module: str) -> list[dict]:
    path = CORPUS / f"{module}.jsonl"
    if not path.exists():
        raise SystemExit(f"corpus assente: {path}")
    rows: list[dict] = []
    with path.open(encoding="utf-8") as handle:
        for line in handle:
            if line.strip():
                rows.append(json.loads(line))
    return rows


def semantic_status(function_count: int, accepted: int) -> str:
    if function_count == 0:
        return "grezzo"
    if accepted == function_count:
        return "compila"
    if accepted:
        return "in_lavorazione"
    return "grezzo"


def batch_record(
    item: dict,
    rows: list[dict],
    overrides: dict,
    hash_batches: bool,
) -> dict:
    module = item["module"]
    batch_file = BATCH_DIR / item["batch"]
    batch_id = item["batch"].removesuffix(".jsonl")
    artifact = ARTIFACTS / batch_id
    report_path = artifact / "gen_report.json"
    status_path = ROOT / "corpus" / "pcode_bench" / "massive" / "run" / "status" / f"{batch_id}.json"
    if not report_path.exists():
        raise SystemExit(f"report assente: {report_path}")
    report = load_json(report_path)
    status = load_json(status_path) if status_path.exists() else {}
    addresses = [str(row["address"]).lower() for row in rows]
    accepted_rows = [
        row for row in rows
        if overrides.get(f"{module}:{row['address']}", {}).get("stato") in ACCEPTED
    ]
    proofs: list[str] = []
    for row in accepted_rows:
        proof = overrides.get(f"{module}:{row['address']}", {}).get("prova", "")
        if proof and proof not in proofs:
            proofs.append(proof)

    direct = indirect = internal = external = globals_count = ui_com = large = 0
    for row in rows:
        code = row.get("decompiled") or ""
        signature = row.get("signature") or ""
        callees = row.get("callees") or []
        if callees:
            direct += 1
        if any(not str(c).startswith("EXTERNAL:") for c in callees):
            internal += 1
        if any(str(c).startswith("EXTERNAL:") for c in callees):
            external += 1
        if "(*" in code or "code *" in code:
            indirect += 1
        if re.search(r"\bDAT_[0-9a-fA-F]+\b", code):
            globals_count += 1
        if UI_COM.search(code) or UI_COM.search(signature):
            ui_com += 1
        if int(row.get("size") or 0) >= 1000:
            large += 1

    accepted = len(accepted_rows)
    unsupported = int(report.get("unsupported_functions", 0))
    result = {
        "batch": batch_id,
        "module": module,
        "functions": len(rows),
        "addresses": addresses,
        "pcode_status": "compiled" if status.get("status") == "compiled" or report else "missing",
        "pcode_ops": int(report.get("ops", 0)),
        "unsupported_functions": unsupported,
        "unsupported_by_opcode": report.get("unsupported_by_opcode", {}),
        "accepted": accepted,
        "accepted_percent": round((accepted * 100.0 / len(rows)), 3) if rows else 0.0,
        "semantic_status": semantic_status(len(rows), accepted),
        "module_target": f"translated::{module}",
        "prerequisites": {
            "direct_calls": direct,
            "internal_calls": internal,
            "external_calls": external,
            "indirect_calls": indirect,
            "globals": globals_count,
            "ui_com": ui_com,
            "large": large,
        },
        "proof_count": len(proofs),
        "proofs": proofs[:5],
        "notes": (
            "P-Code compilato; lavoro semantico non iniziato"
            if accepted == 0
            else f"P-Code compilato; {accepted}/{len(rows)} accettate nella matrice"
        ),
    }
    if hash_batches:
        result["batch_sha256"] = sha256(batch_file)
    return result


def validate(manifest: dict, ledger: dict) -> list[str]:
    errors: list[str] = []
    items = manifest["items"]
    batches = ledger["batches"]
    if len(items) != 314:
        errors.append(f"manifest: {len(items)} batch, attesi 314")
    if len(batches) != 314:
        errors.append(f"ledger: {len(batches)} batch, attesi 314")
    manifest_ids = {x["batch"].removesuffix(".jsonl") for x in items}
    ledger_ids = {x["batch"] for x in batches}
    if manifest_ids != ledger_ids:
        errors.append("gli id dei batch non coincidono")
    total = sum(x["functions"] for x in batches)
    if total != 130_629:
        errors.append(f"funzioni: {total}, attese 130.629")
    addresses = [(x["module"], a) for x in batches for a in x["addresses"]]
    if len(addresses) != len(set(addresses)):
        errors.append("coppie modulo:indirizzo duplicate nel ledger")
    for item, batch in zip(items, batches):
        if item["module"] != batch["module"]:
            errors.append(f"{item['batch']}: modulo diverso")
        if item["functions"] != batch["functions"]:
            errors.append(f"{item['batch']}: conteggio diverso dal manifest")
        if item["functions"] != len(batch["addresses"]):
            errors.append(f"{item['batch']}: indirizzi diversi dal conteggio")
    return errors


def rust_string(value: str) -> str:
    return json.dumps(value, ensure_ascii=False)


def write_registry(ledger: dict) -> None:
    batches = ledger["batches"]
    total_functions = sum(x["functions"] for x in batches)
    accepted = sum(x["accepted"] for x in batches)
    unsupported = sum(x["unsupported_functions"] for x in batches)
    inv7_0002 = next(x for x in batches if x["batch"] == "batch_inv7_0002.raw")
    lines: list[str] = [
        "//! Registro generato dei 314 batch P-Code.",
        "//!",
        "//! Non contiene i 130.000 corpi: quelli restano nel corpus e nei moduli",
        "//! semantici. Questo file è il contratto stabile tra batch, stato e prodotto.",
        "//!",
        "//! Generato da `tools/build_batch_ledger.py`; non modificare a mano.",
        "",
        "/// Stato semantico di un batch nella matrice.",
        "#[derive(Debug, Clone, Copy, PartialEq, Eq)]",
        "pub enum SemanticStatus {",
        "    Grezzo,",
        "    InLavorazione,",
        "    Compila,",
        "}",
        "",
        "/// Una riga del ledger: il batch è l'unità di lavoro, il modulo è il prodotto.",
        "#[derive(Debug, Clone, Copy)]",
        "pub struct BatchRecord {",
        "    pub batch: &'static str,",
        "    pub module: &'static str,",
        "    pub functions: usize,",
        "    pub compiled: bool,",
        "    pub unsupported: usize,",
        "    pub accepted: usize,",
        "    pub semantic: SemanticStatus,",
        "    pub module_target: &'static str,",
        "    pub proof_count: usize,",
        "}",
        "",
        f"pub const TOTAL_BATCHES: usize = {len(batches)};",
        f"pub const TOTAL_FUNCTIONS: usize = {total_functions};",
        f"pub const ACCEPTED_FUNCTIONS: usize = {accepted};",
        f"pub const UNSUPPORTED_FUNCTIONS: usize = {unsupported};",
        "",
        "pub const BATCHES: &[BatchRecord] = &[",
    ]
    enum_name = {
        "grezzo": "Grezzo",
        "in_lavorazione": "InLavorazione",
        "compila": "Compila",
    }
    for batch in batches:
        lines.append(
            "    BatchRecord { "
            f"batch: {rust_string(batch['batch'])}, "
            f"module: {rust_string(batch['module'])}, "
            f"functions: {batch['functions']}, "
            f"compiled: {'true' if batch['pcode_status'] == 'compiled' else 'false'}, "
            f"unsupported: {batch['unsupported_functions']}, "
            f"accepted: {batch['accepted']}, "
            f"semantic: SemanticStatus::{enum_name[batch['semantic_status']]}, "
            f"module_target: {rust_string(batch['module_target'])}, "
            f"proof_count: {batch['proof_count']} "
            "},"
        )
    lines.extend([
        "];",
        "",
        "/// Cerca un batch accettando anche il nome con `.jsonl`.",
        "pub fn find_batch(id: &str) -> Option<&'static BatchRecord> {",
        "    let id = id.strip_suffix(\".jsonl\").unwrap_or(id);",
        "    BATCHES.iter().find(|batch| batch.batch == id)",
        "}",
        "",
        "#[cfg(test)]",
        "mod tests {",
        "    use super::*;",
        "",
        "    #[test]",
        "    fn registro_completo() {",
        "        assert_eq!(BATCHES.len(), TOTAL_BATCHES);",
        "        assert_eq!(TOTAL_BATCHES, 314);",
        "        assert_eq!(TOTAL_FUNCTIONS, 130_629);",
        f"        assert_eq!(ACCEPTED_FUNCTIONS, {accepted});",
        f"        assert_eq!(UNSUPPORTED_FUNCTIONS, {unsupported});",
        "        assert!(BATCHES.iter().all(|batch| batch.compiled));",
        "        assert!(BATCHES.iter().all(|batch| batch.functions > 0));",
        "    }",
        "",
        "    #[test]",
        "    fn ricerca_batch() {",
        "        let batch = find_batch(\"batch_inv7_0002.raw.jsonl\").expect(\"batch presente\");",
        "        assert_eq!(batch.module, \"inv7\");",
        "        assert_eq!(batch.functions, 500);",
        f"        assert_eq!(batch.accepted, {inv7_0002['accepted']});",
        "    }",
        "}",
        "",
    ])
    REGISTRY.write_text("\n".join(lines), encoding="utf-8")


def write_markdown(ledger: dict) -> None:
    batches = ledger["batches"]
    lines = [
        "# Batch ledger — 314 batch P-Code",
        "",
        f"> Generato da `tools/build_batch_ledger.py` il {ledger['generated']}.",
        "> Gli indirizzi completi e gli eventuali hash sono in `BATCH_LEDGER.json`.",
        "",
        "## Totali",
        "",
        "| Voce | Valore |",
        "|---|---:|",
        f"| Batch | **{len(batches)}** |",
        f"| Funzioni | **{ledger['totals']['functions']}** |",
        f"| Accettate nella matrice | **{ledger['totals']['accepted']}** |",
        f"| Non supportate dal runtime | **{ledger['totals']['unsupported_functions']}** |",
        f"| Batch compilati | **{ledger['totals']['compiled_batches']}/{len(batches)}** |",
        f"| Equivalenza provata (originale↔replica) | **{ledger['equivalence']['proven']}** |",
        f"| Provate e collegate al prodotto | **{ledger['equivalence']['proven_and_linked']}** |",
        f"| Accettate senza prova di equivalenza | **{ledger['equivalence']['accepted_without_equivalence']}** |",
        "",
        "## Per stato semantico",
        "",
    ]
    for state, count in sorted(ledger["totals"]["semantic"].items()):
        lines.append(f"- `{state}`: {count}")
    lines.extend([
        "",
        "## Per modulo",
        "",
        "| Modulo | Batch | Funzioni | Accettate | Non supportate |",
        "|---|---:|---:|---:|---:|",
    ])
    for module, values in sorted(ledger["totals"]["modules"].items()):
        lines.append(
            f"| `{module}` | {values['batches']} | {values['functions']} | "
            f"{values['accepted']} | {values['unsupported']} |"
        )
    lines.extend([
        "",
        "## Batch",
        "",
        "| Batch | Modulo | Funzioni | P-Code | Unsupported | Accettate | Prove eq. | Collegate | Semantico | Target | Prerequisiti |",
        "|---|---|---:|---|---:|---:|---:|---:|---|---|---|",
    ])
    for batch in batches:
        p = batch["prerequisites"]
        prereq = (
            f"C={p['direct_calls']} I={p['indirect_calls']} "
            f"G={p['globals']} UI={p['ui_com']} L={p['large']}"
        )
        lines.append(
            f"| `{batch['batch']}` | `{batch['module']}` | {batch['functions']} | "
            f"{batch['pcode_status']} | {batch['unsupported_functions']} | "
            f"{batch['accepted']} | {batch.get('equivalence_proofs', 0)} | "
            f"{batch.get('equivalence_linked', 0)} | `{batch['semantic_status']}` | "
            f"`{batch['module_target']}` | {prereq} |"
        )
    lines.append("")
    LEDGER_MD.write_text("\n".join(lines), encoding="utf-8")


def write_stubs(modules: list[str]) -> None:
    for module in modules:
        path = SRC / f"{module}.rs"
        if path.exists():
            continue
        path.write_text(
            f"//! Modulo di prodotto per il binario `{module}`.\n"
            "//!\n"
            "//! Stub creato dal piano dei 314 batch. Le funzioni tradotte e\n"
            "//! verificate verranno aggiunte qui; il registro `translated::registry`\n"
            "//! conserva lo stato del batch che le contiene.\n"
            "#![allow(dead_code)]\n\n"
            f"/// Nome del modulo originale nel corpus.\n"
            f"pub const ORIGINAL_MODULE: &str = \"{module}\";\n",
            encoding="utf-8",
        )


def write_mod(modules: list[str]) -> None:
    path = SRC / "mod.rs"
    old = path.read_text(encoding="utf-8")
    header = old.split("pub mod ", 1)[0].rstrip() + "\n\n"
    all_modules = set(modules)
    all_modules.update(re.findall(r"^pub mod ([A-Za-z0-9_]+);$", old, re.MULTILINE))
    all_modules.update(p.stem for p in SRC.glob("*.rs") if p.stem != "mod")
    all_modules.update({"api", "domain", "registry"})
    body = "\n".join(f"pub mod {name};" for name in sorted(all_modules))
    path.write_text(header + body + "\n", encoding="utf-8")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--hash-batches", action="store_true")
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()

    manifest = load_json(MANIFEST)
    overrides = load_json(OVERRIDES)
    grouped: dict[str, list[dict]] = defaultdict(list)
    for item in manifest["items"]:
        grouped[item["module"]].append(item)

    batches: list[dict] = []
    modules: list[str] = sorted(grouped)
    for module in modules:
        rows = [row for row in load_module_rows(module) if not row.get("thunk")]
        items = grouped[module]
        expected = sum(int(item["functions"]) for item in items)
        if len(rows) != expected:
            raise SystemExit(
                f"{module}: corpus {len(rows)} righe, manifest {expected}; "
                "impossibile ricostruire i confini dei batch"
            )
        rows.sort(key=lambda row: int(str(row["address"]), 16))
        cursor = 0
        for item in items:
            count = int(item["functions"])
            part = rows[cursor : cursor + count]
            cursor += count
            batches.append(batch_record(item, part, overrides, args.hash_batches))
        if cursor != len(rows):
            raise SystemExit(f"{module}: avanzamento {cursor}, righe {len(rows)}")

    semantic = Counter(batch["semantic_status"] for batch in batches)
    modules_summary: dict[str, dict] = {}
    for batch in batches:
        entry = modules_summary.setdefault(
            batch["module"],
            {"batches": 0, "functions": 0, "accepted": 0, "unsupported": 0},
        )
        entry["batches"] += 1
        entry["functions"] += batch["functions"]
        entry["accepted"] += batch["accepted"]
        entry["unsupported"] += batch["unsupported_functions"]

    ledger = {
        "generated": date.today().isoformat(),
        "manifest": str(MANIFEST.relative_to(ROOT)),
        "manifest_sha256": sha256(MANIFEST),
        "overrides": str(OVERRIDES.relative_to(ROOT)),
        "overrides_sha256": sha256(OVERRIDES),
        "batch_dir": str(BATCH_DIR.relative_to(ROOT)),
        "artifacts_dir": str(ARTIFACTS.relative_to(ROOT)),
        "totals": {
            "batches": len(batches),
            "functions": sum(batch["functions"] for batch in batches),
            "accepted": sum(batch["accepted"] for batch in batches),
            "unsupported_functions": sum(batch["unsupported_functions"] for batch in batches),
            "compiled_batches": sum(1 for batch in batches if batch["pcode_status"] == "compiled"),
            "semantic": dict(semantic),
            "modules": modules_summary,
        },
        "batches": batches,
    }
    proofs = translated_proof_summary()
    proof_by_address = {
        str(row.get("address", "")).lower(): row for row in proofs["rows"]
    }
    for batch in batches:
        matched = [
            proof_by_address[address]
            for address in batch["addresses"]
            if address in proof_by_address
        ]
        batch["equivalence_proofs"] = len(matched)
        batch["equivalence_linked"] = sum(1 for row in matched if row["linked"])
        batch["equivalence_cases"] = sum(row["cases"] for row in matched)
    ledger["equivalence"] = {
        "functions": proofs["total"],
        "proven": proofs["proven"],
        "linked": proofs["linked"],
        "proven_and_linked": proofs["proven_and_linked"],
        "accepted_without_equivalence": sum(batch["accepted"] for batch in batches)
        - proofs["proven"],
        "rows": proofs["rows"],
    }
    ledger["totals"]["equivalence_proven"] = proofs["proven"]
    ledger["totals"]["equivalence_linked"] = proofs["linked"]
    errors = validate(manifest, ledger)
    if errors:
        for error in errors:
            print("ERRORE", error, file=sys.stderr)
        return 1
    if args.check:
        print(json.dumps(ledger["totals"], indent=2, ensure_ascii=False))
        return 0

    LEDGER_JSON.write_text(
        json.dumps(ledger, indent=2, ensure_ascii=False) + "\n",
        encoding="utf-8",
    )
    write_markdown(ledger)
    write_stubs(modules)
    write_registry(ledger)
    write_mod(modules)
    print(json.dumps({
        "batches": len(batches),
        "functions": ledger["totals"]["functions"],
        "accepted": ledger["totals"]["accepted"],
        "unsupported": ledger["totals"]["unsupported_functions"],
        "modules": len(modules),
        "module_files": len([p for p in SRC.glob("*.rs") if p.stem != "mod"]),
        "hash_batches": args.hash_batches,
    }, indent=2, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
