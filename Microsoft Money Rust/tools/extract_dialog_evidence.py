#!/usr/bin/env python3
"""Estrae l'evidenza template → handler dai PE originali.

Per ogni firma di `screenshots/ref/recordings_index.json` produce:

* la risorsa `RT_DIALOG` nel PE (RVA, offset nel file, dimensione, hash,
  lingua, titolo e controlli), letta dai byte e non dal dump testuale;
* il call site che istanzia il template: costruttore MFC diretto, wrapper
  del costruttore oppure gestore che chiama `DoModal` con l'id nella stessa
  funzione;
* la traduzione nel prodotto (`dialogs_data`/motore template) e, quando
  esiste, il call site Rust che apre proprio quell'id;
* il percorso di prova su file.

L'output è `tools/dialog_evidence.json`; `build_coverage_100.py` e
`build_ui_crosswalk.py` lo consumano. Non inventa un handler: quando trova
solo la risorsa lo dichiara con `link_status = risolto_risorsa`.
"""
from __future__ import annotations

import hashlib
import json
import re
import struct
from collections import defaultdict
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SYSTEM = ROOT.parent / "Money2000_Aggiornato" / "System"
CORPUS = ROOT / "corpus" / "functions"
INDEX = ROOT / "screenshots" / "ref" / "recordings_index.json"
ASSETS = ROOT / "assets" / "dialogs.json"
OVERRIDES = ROOT / "tools" / "matrix_overrides.json"
OUT = ROOT / "tools" / "dialog_evidence.json"

MODULES = {
    "mnyob99": "mnyob99.dll",
    "mnyagent": "mnyagent.exe",
    "mnyui": "mnyui.dll",
    "mpport": "mpport.dll",
    "planui": "planui.dll",
}

CTOR_CLASSES = (
    "CMoneyDialog",
    "CWizDialog",
    "CSubDialog",
    "CMoneyPropertyPage",
    "CDialog",
    "CPropertyPage",
)

RUST_OPEN = re.compile(
    r"open_(?:wired_|data_)?template_id\s*\(\s*(?P<id>\d+)\s*\)"
    r"|template_id\(\)\s*(?:==|!=)\s*(?P<id2>\d+)"
    r"|template\.id\s*(?:==|!=)\s*(?P<id3>\d+)"
    r"|find\(\s*\"(?P<module>[a-z0-9]+)\"\s*,\s*(?P<id4>\d+)\s*\)"
)
RUST_ROOT = ROOT / "src"


def sha256(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


# ---------------------------------------------------------------- PE/rsrc ---


def _u16z(data: bytes, off: int) -> tuple[str, int]:
    end = off
    while end + 1 < len(data) and not (data[end] == 0 and data[end + 1] == 0):
        end += 2
    return data[off:end].decode("utf-16-le", errors="replace"), end + 2


def _sections(data: bytes):
    e_lfanew = struct.unpack_from("<I", data, 0x3C)[0]
    n_sec = struct.unpack_from("<H", data, e_lfanew + 6)[0]
    opt_size = struct.unpack_from("<H", data, e_lfanew + 20)[0]
    image_base = struct.unpack_from("<I", data, e_lfanew + 24 + 28)[0]
    sec_off = e_lfanew + 24 + opt_size
    sections = []
    rsrc_va = None
    for i in range(n_sec):
        name, vsz, vaddr, rawsz, rawptr = struct.unpack_from(
            "<8s4I", data, sec_off + i * 40
        )[:5]
        sections.append((vaddr, vsz, rawptr, rawsz))
        if name.rstrip(b"\x00") == b".rsrc":
            rsrc_va = vaddr
    return sections, rsrc_va, image_base


def _entries(data: bytes, off: int, n: int):
    return [struct.unpack_from("<2I", data, off + 16 + i * 8) for i in range(n)]


def _dirs(data: bytes, off: int) -> int:
    n_named, n_id = struct.unpack_from("<2H", data, off + 12)
    return n_named + n_id


def pe_resources(path: Path, rtype: int = 5):
    data = path.read_bytes()
    sections, rsrc_va, image_base = _sections(data)
    if rsrc_va is None:
        return [], image_base

    def raw(rva: int):
        for vaddr, vsz, rawptr, rawsz in sections:
            if vaddr <= rva < vaddr + max(vsz, rawsz):
                return rawptr + (rva - vaddr)
        return None

    base = raw(rsrc_va)
    out = []
    for name, val in _entries(data, base, _dirs(data, base)):
        if (name & 0x7FFFFFFF) != rtype or (name & 0x80000000) or not (val & 0x80000000):
            continue
        d2 = base + (val & 0x7FFFFFFF)
        for iname, ival in _entries(data, d2, _dirs(data, d2)):
            if not (ival & 0x80000000):
                continue
            d3 = base + (ival & 0x7FFFFFFF)
            for liname, lval in _entries(data, d3, _dirs(data, d3)):
                if lval & 0x80000000:
                    continue
                rva, size = struct.unpack_from("<2I", data, base + (lval & 0x7FFFFFFF))
                off = raw(rva)
                if off is None:
                    continue
                blob = data[off:off + size]
                out.append({
                    "id": iname & 0xFFFF,
                    "lang": liname & 0xFFFF,
                    "rva": rva,
                    "file_offset": off,
                    "size": size,
                    "sha256": sha256(blob),
                })
    return out, image_base


# -------------------------------------------------------------- corpus scan ---


def load_functions(module: str):
    path = CORPUS / f"{module}.jsonl"
    if not path.is_file():
        return []
    rows = []
    for line in path.open(encoding="utf-8"):
        row = json.loads(line)
        row.setdefault("module", module)
        rows.append(row)
    return rows


def numeric_literals(text: str) -> set[int]:
    out = set()
    for token in re.findall(r"(?<![\w])(0x[0-9a-fA-F]+|\d+)(?![\w])", text):
        try:
            out.add(int(token, 0))
        except ValueError:
            pass
    return out


def scan_handlers(module: str, ids: set[int], rows: list[dict]):
    direct = defaultdict(list)
    wrapper_ctor = {}
    modal = defaultdict(list)

    for row in rows:
        code = row.get("decompiled") or ""
        address = row["address"]
        name = row.get("name") or f"FUN_{address}"
        literals = numeric_literals(code)
        relevant = literals & ids

        # Costruttore MFC con id costante.
        for match in re.finditer(r"\b([A-Za-z_]\w*)::\1\s*\(([^;{}]{0,240})\)", code, re.S):
            cls = match.group(1)
            if cls not in CTOR_CLASSES:
                continue
            args = [part.strip() for part in match.group(2).split(",")]
            for position, arg in enumerate(args):
                if re.fullmatch(r"param_\d+", arg):
                    wrapper_ctor.setdefault(address, []).append((cls, position, arg))
                try:
                    value = int(arg, 0)
                except ValueError:
                    continue
                if value in ids:
                    direct[value].append({
                        "kind": "costruttore",
                        "module": module,
                        "address": address,
                        "name": name,
                        "class": cls,
                        "call": match.group(0).replace("\n", " ").strip(),
                    })

        # Gestore che chiama DoModal e nomina l'id nella stessa funzione.
        if "DoModal" in code:
            for value in relevant:
                call = next(
                    (line.strip() for line in code.splitlines() if "DoModal" in line),
                    "DoModal",
                )
                modal[value].append({
                    "kind": "gestore_modal",
                    "module": module,
                    "address": address,
                    "name": name,
                    "call": call,
                })

    # Wrapper: una funzione che passa un proprio parametro al costruttore e
    # viene chiamata con una costante. Copre per esempio mnyob99:130
    # (`FUN_1051c6f2` → `FUN_1051bdf1(...,0x82,...)` → `CWizDialog`).
    wrapped = defaultdict(list)
    for row in rows:
        code = row.get("decompiled") or ""
        address = row["address"]
        name = row.get("name") or f"FUN_{address}"
        for match in re.finditer(r"\b([A-Za-z_]\w*)\s*\(([^;{}]{0,240})\)", code, re.S):
            target = match.group(1)
            key = target[4:] if target.startswith("FUN_") else target
            ctor = wrapper_ctor.get(key)
            if not ctor:
                continue
            args = [part.strip() for part in match.group(2).split(",")]
            for cls, position, parameter in ctor:
                if position >= len(args):
                    continue
                try:
                    value = int(args[position], 0)
                except ValueError:
                    continue
                if value in ids:
                    wrapped[value].append({
                        "kind": "wrapper_costruttore",
                        "module": module,
                        "address": address,
                        "name": name,
                        "class": cls,
                        "call": match.group(0).replace("\n", " ").strip(),
                        "constructor": f"{module}:{key}",
                    })

    return direct, wrapped, modal


# --------------------------------------------------------------- Rust scan ---


def scan_rust(ids_by_module: dict[str, set[int]]):
    found = defaultdict(list)
    for path in sorted(RUST_ROOT.rglob("*.rs")):
        relative = path.relative_to(ROOT).as_posix()
        if relative.startswith("src/translated/") or relative.startswith("src/bin/"):
            continue
        for number, line in enumerate(path.read_text(encoding="utf-8", errors="replace").splitlines(), 1):
            for match in RUST_OPEN.finditer(line):
                value = match.group("id") or match.group("id2")
                module = None
                if match.group("id3"):
                    value = match.group("id3")
                    # `template.id == 130` vale per il modulo nominato nella
                    # stessa riga (`template.module == "mnyagent"`).
                    module_match = re.search(r'"([a-z0-9]+)"', line)
                    module = module_match.group(1) if module_match else None
                elif match.group("id4"):
                    value = match.group("id4")
                    module = match.group("module")
                if value is None:
                    continue
                value = int(value)
                candidates = [module] if module else sorted(ids_by_module)
                for candidate in candidates:
                    if candidate not in ids_by_module or value not in ids_by_module[candidate]:
                        continue
                    found[(candidate, value)].append({
                        "path": relative,
                        "line": number,
                        "text": line.strip(),
                    })
    return found


# --------------------------------------------------------------------- main ---


def main() -> int:
    index = json.loads(INDEX.read_text(encoding="utf-8"))
    templates = json.loads(ASSETS.read_text(encoding="utf-8")).get("templates", [])
    template_by = {(row["module"], row["id"]): row for row in templates}
    overrides = json.loads(OVERRIDES.read_text(encoding="utf-8")) if OVERRIDES.is_file() else {}

    entries = {}
    by_module = defaultdict(set)
    for entry in index.get("entries", []):
        module, raw_id = entry["key"].split(":", 1)
        value = int(raw_id)
        by_module[module].add(value)
        entries[entry["key"]] = entry

    resources = {}
    bases = {}
    for module in sorted(by_module):
        path = SYSTEM / MODULES[module]
        rows, base = pe_resources(path)
        bases[module] = base
        for row in rows:
            # Preferisce l'italiano, come il dump dei template.
            current = resources.get((module, row["id"]))
            if current is None or row["lang"] == 1040:
                resources[(module, row["id"])] = row
        print(f"{module}: {len({r['id'] for r in rows})} risorse RT_DIALOG, base 0x{base:08x}")

    all_ids = {module: ids for module, ids in by_module.items()}
    rust = scan_rust(all_ids)

    handlers = {}
    for module, ids in all_ids.items():
        rows = load_functions(module)
        direct, wrapped, modal = scan_handlers(module, ids, rows)
        for value in ids:
            candidates = direct.get(value) or wrapped.get(value) or modal.get(value) or []
            if candidates:
                # Ordine di forza: costruttore, wrapper, gestore modal.
                candidates.sort(key=lambda c: {"costruttore": 0, "wrapper_costruttore": 1, "gestore_modal": 2}[c["kind"]])
                handlers[(module, value)] = candidates
        print(
            f"{module}: {len(direct)} id con costruttore, {len(wrapped)} con wrapper, "
            f"{len(modal)} con DoModal"
        )

    out_entries = []
    counts = defaultdict(int)
    for key, entry in sorted(entries.items(), key=lambda item: (item[1].get("index", 0), item[0])):
        module, raw_id = key.split(":", 1)
        value = int(raw_id)
        template = template_by.get((module, value), {})
        resource = resources.get((module, value))
        candidates = handlers.get((module, value), [])
        rust_sites = rust.get((module, value), [])
        override = overrides.get(key, {})

        if resource:
            resource_entry = {
                **resource,
                "module": module,
                "title": template.get("title", ""),
                "controls": len(template.get("controls", [])),
                "image_base": f"0x{bases[module]:08x}",
            }
        else:
            resource_entry = None

        # `DoModal` + id nella stessa funzione è un candidato, non la prova
        # di un costruttore con id costante. La funzione `DoModal` stessa non
        # è un handler: viene scartata.
        candidates = [c for c in candidates if c["name"] != "DoModal"]
        if candidates:
            best = candidates[0]
            confidence = "alta" if best["kind"] != "gestore_modal" else "media"
            original = {
                "kind": best["kind"],
                "confidence": confidence,
                "function": f"{module}:{best['address']}",
                "name": best["name"],
                "module": module,
                "rva": f"0x{int(best['address'], 16) - bases[module]:x}",
                "call": best["call"],
                "class": best.get("class"),
                "candidates": candidates[:8],
            }
            link_status = "risolto_handler" if confidence == "alta" else "candidato_handler"
        else:
            original = {
                "kind": "risorsa_dialogo",
                "function": f"RT_DIALOG:{module}:{value}",
                "name": template.get("title", ""),
                "module": module,
                "rva": f"0x{resource['rva']:x}" if resource else None,
                "file_offset": resource["file_offset"] if resource else None,
                "sha256": resource["sha256"] if resource else None,
                "reason": (
                    "Il template esiste nel PE ma nessun costruttore, wrapper o "
                    "gestore DoModal del corpus nomina questo id: la funzione di "
                    "apertura non è dimostrabile dal corpus disponibile."
                ),
            }
            link_status = "risolto_risorsa" if resource else "firma_senza_risorsa"

        translation = {
            "engine": "src/ui/dialogs_data.rs::template",
            "engine_line": 76,
            "data": "assets/dialogs.json",
            "template": f"{module}:{value}",
            "call_sites": rust_sites,
        }
        if override:
            translation["matrix_override"] = {
                "stato": override.get("stato"),
                "comando": override.get("comando"),
                "test": override.get("test"),
                "cattura": override.get("cattura"),
            }

        proof = None
        safe_key = entry.get("safe_key", key.replace(":", "__"))
        state = ROOT / "screenshots" / "ref" / safe_key / "state.json"
        if state.is_file():
            proof = state.relative_to(ROOT).as_posix()
        else:
            proof = "tools/dialog_evidence.json"

        out_entries.append({
            "key": key,
            "module": module,
            "id": value,
            "title": template.get("title", ""),
            "controls": len(template.get("controls", [])),
            "resource": resource_entry,
            "original": original,
            "translation": translation,
            "link_status": link_status,
            "link_evidence": (
                f"tools/dialog_evidence.json#{key}"
                if resource else f"tools/dialog_evidence.json#{key}"
            ),
            "proof": proof,
            "reason": "" if candidates else original.get("reason", ""),
        })
        counts[link_status] += 1

    output = {
        "schema": "money-dialog-evidence/v1",
        "generated": datetime.now(timezone.utc).isoformat(timespec="seconds"),
        "sources": {
            "index": INDEX.relative_to(ROOT).as_posix(),
            "templates": ASSETS.relative_to(ROOT).as_posix(),
            "corpus": "corpus/functions/*.jsonl",
            "binaries": {
                module: {
                    "path": str(SYSTEM / MODULES[module]),
                    "sha256": hashlib.sha256((SYSTEM / MODULES[module]).read_bytes()).hexdigest(),
                    "image_base": f"0x{bases[module]:08x}",
                }
                for module in sorted(by_module)
            },
        },
        "totals": {
            "signatures": len(out_entries),
            "resources": sum(1 for row in out_entries if row["resource"]),
            "handlers": sum(1 for row in out_entries if row["link_status"] == "risolto_handler"),
            "candidates": sum(1 for row in out_entries if row["link_status"] == "candidato_handler"),
            "resource_only": sum(1 for row in out_entries if row["link_status"] == "risolto_risorsa"),
            "no_resource": sum(1 for row in out_entries if row["link_status"] == "firma_senza_risorsa"),
            "rust_call_sites": sum(1 for row in out_entries if row["translation"]["call_sites"]),
        },
        "entries": out_entries,
    }
    OUT.write_text(json.dumps(output, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(json.dumps(output["totals"], ensure_ascii=False))
    print(f"scritto {OUT.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
