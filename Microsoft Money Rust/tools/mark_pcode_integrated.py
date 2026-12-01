#!/usr/bin/env python3
"""Marca come `linked_in_crate` le funzioni P-Code copiate nel prodotto.

La vita resta `COMPILES`: l'integrazione è di link, non equivalenza semantica.
Aggiorna PROOFS.json, i manifest delle ondate e COMPLETED.json; il catalogo
viene rigenerato dal pipeline, che legge COMPLETED.json.
"""
from __future__ import annotations

import hashlib
import json
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "audit" / "translation"
COMPLETED = OUT / "COMPLETED.json"
WAVES = OUT / "waves"
SRC = ROOT / "src" / "translated"
MAPPING = {
    "batch_mnyutil_0002.raw": "pcode_mnyutil_0002",
    "batch_ocvt_0002.raw": "pcode_ocvt_0002",
    "batch_msofd_0026.raw": "pcode_msofd_0026",
    "batch_msofd_0022.raw": "pcode_msofd_0022",
    "batch_msofd_0023.raw": "pcode_msofd_0023",
    "batch_msofd_0016.raw": "pcode_msofd_0016",
    "batch_msofd_0020.raw": "pcode_msofd_0020",
    "batch_msofd_0017.raw": "pcode_msofd_0017",
    "batch_msofd_0018.raw": "pcode_msofd_0018",
    "batch_msofd_0019.raw": "pcode_msofd_0019",
    "batch_msofd_0021.raw": "pcode_msofd_0021",
    "batch_msofd_0024.raw": "pcode_msofd_0024",
    "batch_msofd_0025.raw": "pcode_msofd_0025",
}


def now() -> str:
    return datetime.now(timezone.utc).isoformat(timespec="seconds")


def sha(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main() -> int:
    completed = json.loads(COMPLETED.read_text(encoding="utf-8"))
    by_wave: dict[int, list[dict]] = {}
    marked = 0
    for key, record in completed.get("functions", {}).items():
        module = MAPPING.get(record.get("batch"))
        if not module:
            continue
        path = SRC / f"{module}.rs"
        if not path.is_file():
            raise SystemExit(f"modulo di prodotto assente: {path}")
        record["integration"] = "linked_in_crate"
        record["product_module"] = f"translated::{module}"
        record["product_source_sha256"] = sha(path)
        by_wave.setdefault(record["wave"], []).append({"key": key, **record})
        marked += 1
    for wave, records in sorted(by_wave.items()):
        wave_dir = WAVES / f"wave_{wave:04d}"
        proofs_path = wave_dir / "PROOFS.json"
        proofs = json.loads(proofs_path.read_text(encoding="utf-8"))
        keys = {record["key"] for record in records}
        for proof in proofs.get("functions", []):
            if proof.get("key") not in keys:
                continue
            module = MAPPING[proof["batch"]]
            proof["integration"] = "linked_in_crate"
            proof["product_module"] = f"translated::{module}"
            proof["product_source"] = f"src/translated/{module}.rs"
            proof["product_source_sha256"] = sha(SRC / f"{module}.rs")
        proofs["generated"] = now()
        proofs_path.write_text(
            json.dumps(proofs, ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
        )
        manifest_path = wave_dir / "MANIFEST.json"
        manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
        manifest["integration"] = "linked_in_crate"
        manifest["product_modules"] = sorted({MAPPING[record["batch"]] for record in records})
        manifest["proofs_sha256"] = sha(proofs_path)
        manifest_path.write_text(
            json.dumps(manifest, ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
        )
        for wave_record in completed.get("waves", []):
            if wave_record.get("wave") == wave:
                wave_record["proofs_sha256"] = sha(proofs_path)
                wave_record["integration"] = "linked_in_crate"
    completed["generated"] = now()
    completed["integration"] = {
        "linked_in_crate": marked,
        "lifecycle": "COMPILES",
        "equivalence": "not_claimed",
        "oracle": "not_run",
    }
    COMPLETED.write_text(json.dumps(completed, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({
        "status": "OK",
        "marked": marked,
        "waves": sorted(by_wave),
        "lifecycle": "COMPILES",
        "integration": "linked_in_crate",
    }, ensure_ascii=False, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
