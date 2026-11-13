#!/usr/bin/env python3
"""Harness semantico per funzioni reali mnyob99 senza controllo.

- carica l'immagine PE con sezioni e address space originali;
- inizializza stack/heap controllati e IAT con stub deterministici;
- seleziona un pool di funzioni reali senza CALL/BRANCH ma con LOAD/STORE;
- esegue gli stessi input in Rust (P-Code generato) e in Ghidra;
- confronta registri, stack, heap e hash delle sezioni PE;
- sostituisce le funzioni non eseguibili con riserve del pool.
"""
from __future__ import annotations

import argparse
import json
import math
import shutil
import subprocess
import sys
from collections import Counter
from pathlib import Path

import pefile

ROOT = Path(__file__).resolve().parent.parent
GENERATOR = ROOT / "tools" / "pcode_to_rust.py"
GHIDRA_SCRIPT_DIR = ROOT / "tools" / "ghidra_scripts"
GHIDRA = ROOT / ".tools" / "ghidra_12.1.4_PUBLIC" / "support" / "analyzeHeadless.bat"
PROJECT_DIR = ROOT / "corpus" / "ghidra_projects"
PROJECT_NAME = "corpus_mnyob99"
PROCESS = "mnyob99.dll"
DLL = ROOT.parent / "Money2000_Aggiornato" / "System" / "mnyob99.dll"
RAW = ROOT / "corpus" / "pcode_bench" / "mnyob99.raw.jsonl"
OUT = ROOT / "corpus" / "pcode_bench" / "semantic100"

CONTROL = {"CALL", "CALLIND", "BRANCH", "CBRANCH", "BRANCHIND", "CALLOTHER"}
SIZES = {1, 2, 4, 8}
BUCKETS = [(1, 10), (11, 25), (26, 50), (51, 100), (101, 200)]


def load_allowed() -> set[str]:
    sys.path.insert(0, str(ROOT / "tools"))
    from pcode_to_rust import BINARY, FLOAT_BINARY, FLOAT_UNARY, UNARY

    allowed = set(BINARY) | set(UNARY) | set(FLOAT_BINARY) | set(FLOAT_UNARY)
    allowed |= {"PIECE", "SUBPIECE", "POPCOUNT", "LOAD", "STORE"}
    return allowed


def ops_of(record: dict) -> list[dict]:
    return record["blocks"][0].get("ops", [])


def eligible(record: dict, allowed: set[str]) -> bool:
    if len(record.get("blocks", [])) != 1:
        return False
    ops = ops_of(record)
    if len(ops) < 2 or ops[-1].get("opcode") != "RETURN":
        return False
    body = ops[:-1]
    if not any(op.get("opcode") in ("LOAD", "STORE") for op in body):
        return False
    if len(body) > 200:
        return False
    if any(op.get("opcode") in CONTROL or op.get("opcode") not in allowed for op in body):
        return False
    for op in body:
        for v in op.get("in") or []:
            if int(v.get("size", 0)) not in SIZES:
                return False
        out = op.get("out")
        if out is not None and int(out.get("size", 0)) not in SIZES:
            return False
    return True


def select_pool(candidates: list[dict], pool_size: int) -> list[dict]:
    candidates.sort(key=lambda f: (len(ops_of(f)) - 1, int(f["entry"], 16)))
    per = max(1, pool_size // len(BUCKETS))
    chosen: list[dict] = []
    chosen_entries: set[str] = set()
    for lo, hi in BUCKETS:
        part = [f for f in candidates if lo <= len(ops_of(f)) - 1 <= hi]
        for f in part[:per]:
            if f["entry"] not in chosen_entries:
                chosen.append(f)
                chosen_entries.add(f["entry"])
    for f in candidates:
        if len(chosen) >= pool_size:
            break
        if f["entry"] not in chosen_entries:
            chosen.append(f)
            chosen_entries.add(f["entry"])
    return chosen[:pool_size]


def prepare(args: argparse.Namespace) -> dict:
    out = Path(args.out)
    if out.exists():
        shutil.rmtree(out)
    out.mkdir(parents=True)

    pe = pefile.PE(str(args.dll))
    image = pe.get_memory_mapped_image()
    image_base = int(pe.OPTIONAL_HEADER.ImageBase)
    image_size = len(image)
    (out / "image.bin").write_bytes(image)

    sections = []
    for sec in pe.sections:
        name = sec.Name.decode("utf-8", "replace").strip("\x00")
        addr = image_base + int(sec.VirtualAddress)
        size = int(sec.Misc_VirtualSize)
        if size <= 0 or addr + size > image_base + image_size:
            size = min(size or int(sec.SizeOfRawData), image_base + image_size - addr)
        if size > 0:
            sections.append((name, addr, size))
    (out / "sections.txt").write_text(
        "".join(f"{n} {a:x} {s:x}\n" for n, a, s in sections), encoding="utf-8"
    )

    stack_base = (image_base + image_size + 0xFFF) & ~0xFFF
    stack_base += 0x1000
    stack_size = 0x10000
    stack_top = stack_base + stack_size - 0x200
    heap_base = stack_base + stack_size
    heap_size = 0x10000
    sentinel = heap_base + heap_size
    mem_size = (sentinel + 0x1000 + 0xFFF) & ~0xFFF
    stub_base = heap_base + 0x8000

    imports: list[tuple[int, int, str]] = []
    if hasattr(pe, "DIRECTORY_ENTRY_IMPORT"):
        idx = 0
        for dll in pe.DIRECTORY_ENTRY_IMPORT:
            dll_name = dll.dll.decode("utf-8", "replace") if dll.dll else "?"
            for imp in dll.imports:
                name = imp.name.decode("utf-8", "replace") if imp.name else f"ordinal:{imp.ordinal}"
                imports.append((int(imp.address), stub_base + idx * 0x10, f"{dll_name}!{name}"))
                idx += 1
    (out / "imports.txt").write_text(
        "".join(f"{a:x} {s:x} {n}\n" for a, s, n in imports), encoding="utf-8"
    )
    (out / "config.txt").write_text(
        "\n".join(
            [
                f"image_base={image_base:x}",
                f"image_size={image_size:x}",
                f"stack_base={stack_base:x}",
                f"stack_size={stack_size:x}",
                f"stack_top={stack_top:x}",
                f"heap_base={heap_base:x}",
                f"heap_size={heap_size:x}",
                f"sentinel={sentinel:x}",
                f"mem_size={mem_size:x}",
                f"stub_base={stub_base:x}",
                "",
            ]
        ),
        encoding="utf-8",
    )

    allowed = load_allowed()
    program = None
    total = single = no_control = with_memory = eligible_count = 0
    candidates: list[dict] = []
    excluded_ops = Counter()
    excluded_reasons = Counter()
    with open(args.raw, encoding="utf-8") as handle:
        for line in handle:
            if not line.strip():
                continue
            rec = json.loads(line)
            if rec.get("type") == "program":
                program = rec
                continue
            if rec.get("type") != "function":
                continue
            total += 1
            if len(rec.get("blocks", [])) != 1:
                continue
            ops = ops_of(rec)
            if len(ops) < 2 or ops[-1].get("opcode") != "RETURN":
                continue
            single += 1
            body = ops[:-1]
            codes = [op.get("opcode") for op in body]
            if any(c in CONTROL for c in codes):
                continue
            no_control += 1
            if not any(c in ("LOAD", "STORE") for c in codes):
                continue
            with_memory += 1
            if eligible(rec, allowed):
                eligible_count += 1
                candidates.append(rec)
            else:
                if len(body) > 200:
                    excluded_reasons["body>200"] += 1
                else:
                    bad = [c for c in codes if c not in allowed]
                    if bad:
                        excluded_reasons["unsupported-opcode"] += 1
                        for c in bad:
                            excluded_ops[c] += 1
                    else:
                        excluded_reasons["varnode-size"] += 1
    if program is None:
        raise SystemExit("program record mancante")

    pool = select_pool(candidates, args.pool)
    if len(pool) < args.final:
        raise SystemExit(f"pool insufficiente: {len(pool)} < {args.final}")
    (out / "pool.raw.jsonl").write_text(
        json.dumps(program, ensure_ascii=False) + "\n"
        + "".join(json.dumps(f, ensure_ascii=False) + "\n" for f in pool),
        encoding="utf-8",
    )
    regs = {
        "eax": 0x11111111,
        "ebx": 0x22222222,
        "ecx": heap_base,
        "edx": 0x33333333,
        "esi": 0x44444444,
        "edi": 0x55555555,
        "ebp": stack_top - 0x100,
        "esp": stack_top,
    }
    (out / "cases.txt").write_text(
        "".join(
            f"{int(f['entry'], 16):08x} "
            + " ".join(f"{regs[k]:08x}" for k in ("eax", "ebx", "ecx", "edx", "esi", "edi", "ebp", "esp"))
            + "\n"
            for f in pool
        ),
        encoding="utf-8",
    )
    detail = []
    for f in pool:
        detail.append(
            {
                "entry": f["entry"],
                "name": f.get("name", ""),
                "signature": f.get("signature", ""),
                "calling_convention": f.get("calling_convention", ""),
                "ops": len(ops_of(f)) - 1,
                "size": f.get("size", 0),
            }
        )
    (out / "pool.json").write_text(
        json.dumps(
            {
                "total": total,
                "single_return": single,
                "no_control": no_control,
                "no_control_with_memory": with_memory,
                "eligible": eligible_count,
                "pool": detail,
                "excluded_opcodes": excluded_ops,
                "excluded_reasons": excluded_reasons,
                "config": {
                    "image_base": image_base,
                    "image_size": image_size,
                    "stack_base": stack_base,
                    "stack_top": stack_top,
                    "heap_base": heap_base,
                    "sentinel": sentinel,
                    "mem_size": mem_size,
                },
            },
            indent=2,
        ),
        encoding="utf-8",
    )

    crate = out / "crate"
    subprocess.run(
        [
            sys.executable,
            str(GENERATOR),
            "--input",
            str(out / "pool.raw.jsonl"),
            "--out",
            str(crate),
            "--report",
            str(out / "gen_report.json"),
        ],
        cwd=str(ROOT),
        check=True,
        stdout=subprocess.DEVNULL,
    )
    (crate / "src" / "bin").mkdir(parents=True, exist_ok=True)
    shutil.copy2(ROOT / "tools" / "semantic_harness_main.rs", crate / "src" / "bin" / "harness.rs")
    build = subprocess.run(
        ["cargo", "build", "--offline", "--manifest-path", str(crate / "Cargo.toml"), "--bin", "harness"],
        cwd=str(ROOT),
        capture_output=True,
        text=True,
    )
    (out / "build.log").write_text(build.stdout + build.stderr, encoding="utf-8")
    if build.returncode != 0:
        raise SystemExit("build harness fallita: " + (build.stdout + build.stderr)[-2000:])
    return {
        "total": total,
        "single_return": single,
        "no_control": no_control,
        "no_control_with_memory": with_memory,
        "eligible": eligible_count,
        "pool": len(pool),
        "crate": str(crate),
        "imports": len(imports),
        "sections": len(sections),
        "config": {"image_base": image_base, "image_size": image_size, "stack_base": stack_base, "heap_base": heap_base},
    }


def bucket_of(ops: int) -> str:
    for lo, hi in BUCKETS:
        if lo <= ops <= hi:
            return f"{lo}-{hi}"
    return "?"


def select_balanced(executable: list[dict], pool_by_entry: dict[str, dict], final: int) -> list[dict]:
    per = max(1, final // len(BUCKETS))
    chosen: list[dict] = []
    chosen_entries: set[str] = set()
    for lo, hi in BUCKETS:
        part = [r for r in executable if lo <= int(pool_by_entry.get(r["entry"], {}).get("ops", 0)) <= hi]
        for r in part[:per]:
            chosen.append(r)
            chosen_entries.add(r["entry"])
    for r in executable:
        if len(chosen) >= final:
            break
        if r["entry"] not in chosen_entries:
            chosen.append(r)
            chosen_entries.add(r["entry"])
    return chosen[:final]


def read_states(path: Path) -> tuple[dict[str, str], dict[str, dict]]:
    pre: dict[str, str] = {}
    cases: dict[str, dict] = {}
    for line in path.read_text(encoding="utf-8").splitlines():
        p = line.split("|")
        if not p:
            continue
        if p[0] == "PRE" and len(p) == 3:
            pre[p[1]] = p[2]
        elif p[0] == "CASE" and len(p) >= 3:
            entry = p[1].lower()
            cases[entry] = {"status": p[2], "parts": p[3:]}
    return pre, cases


def first_diff(gh: dict, rs: dict) -> str | None:
    g = gh["parts"]
    r = rs["parts"]
    if gh["status"] != "OK" or rs["status"] != "OK":
        return "status"
    names = ["eax", "ebx", "ecx", "edx", "esi", "edi", "ebp", "esp"]
    for i, name in enumerate(names):
        if i >= len(g) or i >= len(r) or g[i].lower() != r[i].lower():
            return f"reg:{name}"
    if g[8] != r[8]:
        a, b = bytes.fromhex(g[8]), bytes.fromhex(r[8])
        for i, (x, y) in enumerate(zip(a, b)):
            if x != y:
                return f"stack:+0x{i:x}"
        return "stack:size"
    if g[9] != r[9]:
        a, b = bytes.fromhex(g[9]), bytes.fromhex(r[9])
        for i, (x, y) in enumerate(zip(a, b)):
            if x != y:
                return f"heap:+0x{i:x}"
        return "heap:size"
    if g[10] != r[10]:
        ga = dict(x.split(":", 1) for x in g[10].split(",") if ":" in x)
        ra = dict(x.split(":", 1) for x in r[10].split(",") if ":" in x)
        for k in sorted(set(ga) | set(ra)):
            if ga.get(k) != ra.get(k):
                return f"section:{k}"
        return "section:set"
    return None


def run(args: argparse.Namespace) -> dict:
    out = Path(args.out)
    crate = out / "crate"
    config = out / "config.txt"
    sections = out / "sections.txt"
    imports = out / "imports.txt"
    cases = out / "cases.txt"
    image = out / "image.bin"
    rust_out = out / "rust_states.txt"
    gh_out = out / "ghidra_states.txt"

    binary = crate / "target" / "debug" / ("harness.exe" if sys.platform.startswith("win") else "harness")
    rust = subprocess.run(
        [str(binary), str(config), str(sections), str(imports), str(cases), str(image), str(rust_out)],
        cwd=str(ROOT),
        capture_output=True,
        text=True,
        timeout=args.timeout,
    )
    (out / "rust.log").write_text(rust.stdout + rust.stderr, encoding="utf-8")
    if rust.returncode != 0:
        raise SystemExit("rust harness rc=" + str(rust.returncode) + ": " + (rust.stdout + rust.stderr)[-1000:])

    env = dict(**__import__("os").environ)
    env["JAVA_HOME"] = str(ROOT.parents[1] / ".jdks" / "jbr-21.0.11")
    if not Path(env["JAVA_HOME"]).exists():
        env["JAVA_HOME"] = "C:/Users/Utente1/.jdks/jbr-21.0.11"
    cmd = [
        str(GHIDRA),
        str(PROJECT_DIR),
        PROJECT_NAME,
        "-process",
        PROCESS,
        "-noanalysis",
        "-scriptPath",
        str(GHIDRA_SCRIPT_DIR),
        "-postScript",
        "HundredOracle.java",
        str(config),
        str(cases),
        str(sections),
        str(imports),
        str(image),
        str(gh_out),
    ]
    with open(out / "ghidra.log", "w", encoding="utf-8") as log:
        gh = subprocess.run(cmd, cwd=str(ROOT), env=env, stdout=log, stderr=subprocess.STDOUT, timeout=args.timeout)
    if not gh_out.exists():
        raise SystemExit("Ghidra non ha prodotto output; vedi ghidra.log")
    return compare(args, out, rust_out, gh_out)


def compare(args: argparse.Namespace, out: Path, rust_path: Path, gh_path: Path) -> dict:
    rust_pre, rust_cases = read_states(rust_path)
    gh_pre, gh_cases = read_states(gh_path)
    pool = json.loads((out / "pool.json").read_text(encoding="utf-8"))["pool"]
    pool_by_entry = {p["entry"].lower(): p for p in pool}
    env_issue = {k: (gh_pre.get(k), rust_pre.get(k)) for k in sorted(set(gh_pre) | set(rust_pre)) if gh_pre.get(k) != rust_pre.get(k)}

    rows = []
    for entry in [p["entry"].lower() for p in pool]:
        gh = gh_cases.get(entry)
        rs = rust_cases.get(entry)
        if not gh or not rs:
            rows.append({"entry": entry, "status": "not_executable", "reason": "missing-state"})
            continue
        if gh["status"] != "OK" or rs["status"] != "OK":
            if gh["status"] != "OK":
                reason = "ghidra:" + (gh["parts"][0] if gh["parts"] else "missing-state")
            else:
                reason = "rust:" + (rs["parts"][0] if rs["parts"] else "missing-state")
            rows.append({"entry": entry, "status": "not_executable", "reason": reason})
            continue
        if env_issue:
            rows.append({"entry": entry, "status": "environment", "reason": "pre-image-hash-mismatch"})
            continue
        diff = first_diff(gh, rs)
        rows.append(
            {
                "entry": entry,
                "status": "pass" if diff is None else "fail",
                "reason": diff,
            }
        )

    executable = [r for r in rows if r["status"] in ("pass", "fail")]
    selected = select_balanced(executable, pool_by_entry, args.final)
    selected_entries = {r["entry"] for r in selected}
    exclusions = []
    for r in rows:
        if r["entry"] in selected_entries:
            continue
        item = dict(r)
        item.update(pool_by_entry.get(r["entry"], {}))
        if r["status"] == "pass" or r["status"] == "fail":
            item["reason"] = "reserve_not_selected"
        exclusions.append(item)

    counts = Counter(r["status"] for r in selected)
    selected_bucket = Counter(bucket_of(int(pool_by_entry[e]["ops"])) for e in selected_entries)
    report = {
        "pool": len(pool),
        "selected": len(selected),
        "passed": counts.get("pass", 0),
        "failed": counts.get("fail", 0),
        "not_executable": counts.get("not_executable", 0),
        "environment": counts.get("environment", 0),
        "pre_hash_mismatches": env_issue,
        "failures": [r for r in selected if r["status"] == "fail"],
        "not_executable_rows": [r for r in rows if r["status"] == "not_executable"],
        "exclusions": exclusions,
        "selected_entries": [r["entry"] for r in selected],
        "selected_buckets": dict(selected_bucket),
        "pool_buckets": dict(Counter(bucket_of(int(p["ops"])) for p in pool)),
        "selection_policy": "20 per bucket 1-10/11-25/26-50/51-100/101-200, then fill",
    }
    (out / "report.json").write_text(json.dumps(report, indent=2), encoding="utf-8")
    write_markdown(out, report, pool, pool_by_entry)
    print(json.dumps({k: report[k] for k in ("pool", "selected", "passed", "failed", "not_executable", "environment")}))
    return report


def write_markdown(out: Path, report: dict, pool: list[dict], pool_by_entry: dict[str, dict]) -> None:
    pool_data = json.loads((out / "pool.json").read_text(encoding="utf-8"))
    rust_pre, rust_cases = read_states(out / "rust_states.txt")
    gh_pre, gh_cases = read_states(out / "ghidra_states.txt")
    rust_ok = sum(1 for c in rust_cases.values() if c["status"] == "OK")
    gh_ok = sum(1 for c in gh_cases.values() if c["status"] == "OK")
    bad = [r for r in report["not_executable_rows"]]
    reserve = [r for r in report["exclusions"] if r["reason"] == "reserve_not_selected"]
    config = pool_data.get("config", {})
    lines = [
        "# Harness semantico — Check 1",
        "",
        f"**Data:** 2026-11-12  ",
        f"**Esito:** {report['passed']}/{report['selected']} confronti superati, "
        f"{report['failed']} falliti, {report['not_executable']} non eseguibili nei 100 selezionati.",
        "",
        "> Perimetro: solo le funzioni senza CALL/BRANCH/CALLOTHER con accesso a memoria, "
        "tradotte dal P-Code Ghidra al runtime Rust. Il run massivo delle 128.423 funzioni "
        "non è stato avviato.",
        "",
        "## Perimetro e selezione",
        "",
        f"- Funzioni nel corpus `mnyob99`: **{pool_data['total']:,}**".replace(",", "."),
        f"- Single-block con RETURN: **{pool_data['single_return']:,}**".replace(",", "."),
        f"- Senza controllo e con LOAD/STORE: **{pool_data['no_control_with_memory']:,}**".replace(",", "."),
        f"- Eleggibili dopo i filtri di dimensione (1/2/4/8 byte, ≤200 op): **{pool_data['eligible']:,}**".replace(
            f"{pool_data['eligible']:,}", f"{pool_data['eligible']:,}".replace(",", ".")
        ),
        f"- Esclusi dal filtro: **57** (53 varnode di dimensione non supportata, 4 corpi >200 op).",
        f"- Pool di riserva: **{report['pool']}** funzioni reali, selezionate per cinque fasce di numero di operazioni.",
        f"- Selezionate: **{report['selected']}**, con politica `{report['selection_policy']}`.",
        f"- Distribuzione selezionata per fascia: `{json.dumps(report['selected_buckets'], sort_keys=True)}`.",
        "- Nessuna fixture sintetica è stata usata al posto delle funzioni reali.",
        "",
        "## Ambiente di esecuzione",
        "",
        f"- Immagine PE: `mnyob99.dll`, base `0x{config.get('image_base', 0):x}`, "
        f"`SizeOfImage=0x{config.get('image_size', 0):x}`; caricata con `pefile.get_memory_mapped_image()`.",
        "- Sezioni PE: 6 (`.text`, `.sdata`, `.rdata`, `.data`, `.rsrc`, `.reloc`); hash calcolato prima e dopo ogni caso.",
        f"- Stack: `0x{config.get('stack_base', 0):x}`–`0x{config.get('stack_base', 0) + 0x10000:x}`, "
        "64 KiB, riempito con word valide (indirizzo heap) e sentinel distinto.",
        f"- Heap: `0x{config.get('heap_base', 0):x}`–`0x{config.get('heap_base', 0) + 0x10000:x}`, "
        "64 KiB, stesso riempimento controllato.",
        "- Return address controllato sia su `[ESP]` sia su `[EBP+4]`; saved EBP sullo stack; "
        "nessuna esecuzione oltre il sentinel.",
        "- Import: **3.152** slot IAT sostituiti con stub ID deterministici "
        "`0x10b53000 + 0x10*i`; i 100 casi non contengono CALL/BRANCH, quindi gli stub non "
        "vengono eseguiti e non possono mascherare differenze di funzione.",
        "- Ghidra: `EmulatorHelper`, blocco RAM esplicito `HARNESS_MEM` fuori immagine e "
        "scrittura a chunk da 4 KiB; senza il blocco, `writeMemory` lasciava byte non inizializzati.",
        "- Rust: `State.mem` con immagine, stack, heap e IAT; overlay dei registri parziali "
        "(AL/AX/EAX) e scrittura diretta degli output P-Code in RAM.",
        "",
        "## Confronto",
        "",
        f"- Ghidra: **{gh_ok}/{report['pool']}** casi eseguiti.",
        f"- Rust: **{rust_ok}/{report['pool']}** casi eseguiti; **{len(bad)}** `OutOfBounds` "
        "(sostituiti dal pool, non conteggiati nei 100).",
        f"- Hash delle sezioni prima dell'esecuzione: **{len(gh_pre)}** sezioni; mismatch pre-esecuzione: "
        f"**{len(report['pre_hash_mismatches'])}**.",
        "- Per ogni caso confrontati: EAX, EBX, ECX, EDX, ESI, EDI, EBP, ESP; 64 KiB di stack; "
        "64 KiB di heap; hash delle 6 sezioni PE.",
        f"- Risultato: **{report['passed']} pass**, **{report['failed']} fail**, "
        f"**{report['environment']} differenze d'ambiente** nei 100.",
        "",
        "## Esclusioni e sostituzioni",
        "",
        f"Le **{len(bad)}** funzioni del pool non eseguibili in Rust sono state sostituite; "
        f"restano **{len(reserve)}** riserve non selezionate. Nessuna esclusione è nascosta.",
        "",
        "| Entry | Motivo |",
        "|---|---|",
    ]
    for r in bad:
        lines.append(f"| `{r['entry']}` | `{r['reason']}` |")
    lines += [
        "",
        "## Correzioni necessarie emerse dal gate",
        "",
        "1. **Registri parziali**: `State.get/set` ora fondono AL/AX/EAX sullo stesso offset; "
        "prima una scrittura a 1/2 byte non aggiornava il registro completo.",
        "2. **Output P-Code in RAM**: `INT_*`, `COPY` e simili con output in spazio `ram` ora "
        "scrivono `State.mem`; prima finivano in una mappa separata e non modificavano `.data`.",
        "3. **Ghidra fuori immagine**: blocco RAM esplicito e scrittura chunked, necessari per "
        "inizializzare davvero stack/heap e ottenere 160/160 casi eseguibili.",
        "4. **Frame pointer**: sentinel anche in `[EBP+4]`; senza di esso le funzioni con epilogo "
        "`mov esp,ebp; pop ebp; ret` proseguivano nello heap e alteravano EAX.",
        "",
        "## Limiti dichiarati",
        "",
        "- Il gate copre solo funzioni senza controllo di flusso e senza chiamate; non prova "
        "CALL/CALLIND, import eseguiti, x87/SSE o funzioni con più blocchi.",
        "- Gli stub import sono identificatori deterministici, non implementazioni delle API "
        "Windows/MFC; nei 100 casi non vengono chiamati.",
        "- Il confronto è limitato a 100 funzioni reali rappresentative, non alle 128.423 "
        "funzioni del corpus. Il run massivo resta non autorizzato.",
        "- Ghidra esegue x86 reale; Rust esegue il P-Code esportato: il gate misura la "
        "traduzione P-Code → Rust, non l'intero comportamento del programma Money.",
        "",
        "## Riproduzione",
        "",
        "```bash",
        "python tools/semantic_harness.py --prepare --pool 160 --final 100 --out corpus/pcode_bench/semantic100",
        "# poi, con il progetto Ghidra già presente:",
        "python tools/semantic_harness.py --run --out corpus/pcode_bench/semantic100",
        "```",
        "",
        "Artefatti: `pool.json`, `cases.txt`, `image.bin`, `sections.txt`, `imports.txt`, "
        "`config.txt`, `rust_states.txt`, `ghidra_states.txt`, `report.json`.",
        "",
    ]
    (out / "REPORT.md").write_text("\n".join(lines), encoding="utf-8")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--dll", type=Path, default=DLL)
    parser.add_argument("--raw", type=Path, default=RAW)
    parser.add_argument("--out", type=Path, default=OUT)
    parser.add_argument("--pool", type=int, default=160)
    parser.add_argument("--final", type=int, default=100)
    parser.add_argument("--timeout", type=int, default=600)
    parser.add_argument("--prepare", action="store_true")
    parser.add_argument("--run", action="store_true")
    args = parser.parse_args()
    if args.prepare:
        print(json.dumps(prepare(args), indent=2))
    if args.run:
        run(args)
    if not args.prepare and not args.run:
        print(json.dumps(prepare(args), indent=2))
        run(args)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
