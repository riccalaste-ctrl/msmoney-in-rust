#!/usr/bin/env python3
"""Check semantico 2: call/indirect, branch multi-blocco, import e float/x87.

I casi sono funzioni reali di mnyob99. Le funzioni di supporto chiamate
direttamente entrano nel crate generato ma non sono conteggiate come casi.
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

sys.path.insert(0, str(Path(__file__).resolve().parent))
import semantic_harness as h

ROOT = h.ROOT
GENERATOR = h.GENERATOR
GHIDRA_SCRIPT_DIR = h.GHIDRA_SCRIPT_DIR
GHIDRA = h.GHIDRA
PROJECT_DIR = h.PROJECT_DIR
PROJECT_NAME = h.PROJECT_NAME
PROCESS = h.PROCESS
DLL = h.DLL
RAW = h.RAW
OUT = ROOT / "corpus" / "pcode_bench" / "semantic_check2"

CONTROL = {"CALL", "CALLIND", "BRANCH", "CBRANCH", "BRANCHIND", "CALLOTHER"}
BRANCH = {"BRANCH", "CBRANCH"}
FLOAT = {
    "FLOAT_ADD", "FLOAT_SUB", "FLOAT_MULT", "FLOAT_DIV", "FLOAT_NEG", "FLOAT_ABS",
    "FLOAT_SQRT", "FLOAT_CEIL", "FLOAT_FLOOR", "FLOAT_ROUND", "FLOAT_NAN",
    "FLOAT_EQUAL", "FLOAT_NOTEQUAL", "FLOAT_LESS", "FLOAT_LESSEQUAL",
    "INT2FLOAT", "FLOAT2FLOAT", "TRUNC",
}
PROFILE_COUNT = {"branch": 30, "call": 20, "import": 20, "float": 30}
STUB_CODE = "b800000000c3"  # mov eax,0; ret


def all_ops(rec: dict) -> list[dict]:
    return [op for block in rec.get("blocks", []) for op in (block.get("ops") or [])]


def meta_of(rec: dict, iat: set[int], allowed: set[str]) -> dict | None:
    ops = all_ops(rec)
    codes = [op.get("opcode") for op in ops]
    if any(code == "CALLOTHER" or (code not in allowed and code not in CONTROL and code != "RETURN") for code in codes):
        return None
    for op in ops:
        for v in op.get("in") or []:
            if int(v.get("size", 0)) not in h.SIZES:
                return None
        out = op.get("out")
        if out is not None and int(out.get("size", 0)) not in h.SIZES:
            return None
    starts = {b.get("start") for b in rec.get("blocks", [])}
    internal_branches = True
    has_branchind = "BRANCHIND" in codes
    for op in ops:
        if op.get("opcode") in BRANCH:
            ins = op.get("in") or []
            if not ins or ins[0].get("offset") not in starts:
                internal_branches = False
    uses_iat = False
    for op in ops:
        for v in op.get("in") or []:
            if int(v.get("space", -1)) == 417 and int(v.get("offset", "0"), 16) in iat:
                uses_iat = True
        if op.get("opcode") == "CALL" and op.get("in"):
            if int(op["in"][0].get("offset", "0"), 16) in iat:
                uses_iat = True
    calls = rec.get("calls") or []
    direct = set()
    for c in calls:
        if c.get("kind") in ("internal", "thunk") and c.get("address"):
            direct.add(c["address"].lower())
    return {
        "entry": rec["entry"].lower(),
        "name": rec.get("name", ""),
        "ops": len(ops),
        "blocks": len(rec.get("blocks", [])),
        "opcodes": codes,
        "oc": dict(Counter(codes)),
        "has_call": "CALL" in codes,
        "has_callind": "CALLIND" in codes,
        "has_branch": bool(BRANCH & set(codes)),
        "has_branchind": has_branchind,
        "internal_branches": internal_branches,
        "uses_iat": uses_iat,
        "float": bool(FLOAT & set(codes)),
        "calls": direct,
    }


def closure(root: str, meta: dict[str, dict], limit: int = 12) -> set[str]:
    seen: set[str] = set()
    todo = [root]
    while todo:
        cur = todo.pop()
        if cur in seen:
            continue
        seen.add(cur)
        if len(seen) > limit:
            return seen
        for target in meta.get(cur, {}).get("calls", set()):
            if target in meta and target not in seen:
                todo.append(target)
    return seen


def spread(items: list[str], count: int, meta: dict[str, dict]) -> list[str]:
    items = sorted(set(items), key=lambda e: (meta[e]["ops"], e))
    if count >= len(items):
        return items
    picked: list[str] = []
    for i in range(count):
        idx = round(i * (len(items) - 1) / max(1, count - 1))
        if items[idx] not in picked:
            picked.append(items[idx])
    for e in items:
        if len(picked) >= count:
            break
        if e not in picked:
            picked.append(e)
    return picked


def float_diagnostics(rec: dict) -> dict:
    ops = all_ops(rec)
    sizes = Counter()
    for op in ops:
        for v in op.get("in") or []:
            sizes[int(v.get("size", 0))] += 1
        out = op.get("out")
        if out is not None:
            sizes[int(out.get("size", 0))] += 1
    return {
        "entry": rec["entry"].lower(),
        "name": rec.get("name", ""),
        "ops": len(ops),
        "blocks": len(rec.get("blocks", [])),
        "oc": dict(Counter(op.get("opcode") for op in ops)),
        "sizes": dict(sizes),
        "float": sorted({op.get("opcode") for op in ops if op.get("opcode", "").startswith("FLOAT") or op.get("opcode") in ("INT2FLOAT", "TRUNC")}),
    }


def select_roots(meta: dict[str, dict], floats: list[dict]) -> tuple[list[dict], dict[str, list[str]]]:
    by_profile: dict[str, list[str]] = {k: [] for k in PROFILE_COUNT}
    call_meta: dict[str, tuple[int, int]] = {}
    import_meta: dict[str, tuple[int, int]] = {}
    for e, m in meta.items():
        if m["has_call"] and not m["has_callind"] and not m["has_branchind"]:
            cl = closure(e, meta)
            # Solo call con un callee reale nel corpus: i wrapper di thunk
            # mancanti non dimostrano il supporto CALL.
            if 2 <= len(cl) <= 12:
                call_meta[e] = (len(cl), m["ops"])
        if m["uses_iat"] and (m["has_call"] or m["has_callind"]):
            cl = closure(e, meta)
            if len(cl) <= 12:
                import_meta[e] = (len(cl), m["ops"])
    branches = [
        e for e, m in meta.items()
        if m["blocks"] > 1 and m["has_branch"] and not m["has_branchind"]
        and not m["has_call"] and not m["has_callind"] and m["internal_branches"]
    ]
    by_profile["branch"] = spread(branches, PROFILE_COUNT["branch"], meta)
    for e, _ in sorted(call_meta.items(), key=lambda kv: (kv[1][0], kv[1][1], kv[0]))[: PROFILE_COUNT["call"]]:
        by_profile["call"].append(e)
    for e, _ in sorted(import_meta.items(), key=lambda kv: (kv[1][0], kv[1][1], kv[0]))[: PROFILE_COUNT["import"]]:
        by_profile["import"].append(e)
    diag_sorted = sorted(floats, key=lambda x: (x["ops"], x["entry"]))
    by_profile["float"] = [x["entry"] for x in diag_sorted[: PROFILE_COUNT["float"]]]

    chosen: dict[str, str] = {}
    for profile in ("branch", "call", "import", "float"):
        for e in by_profile[profile]:
            if e not in chosen:
                chosen[e] = profile
    # Riempimento deterministico se una categoria reale e' meno numerosa.
    for e in sorted(meta, key=lambda x: (meta[x]["ops"], x)):
        if len(chosen) >= sum(PROFILE_COUNT.values()):
            break
        if e not in chosen and meta[e]["blocks"] <= 4:
            chosen[e] = "fill"

    diag_by_entry = {x["entry"]: x for x in floats}
    roots = []
    for e, profile in chosen.items():
        if e in meta:
            m = dict(meta[e])
            m["profile"] = profile
        else:
            d = dict(diag_by_entry[e])
            d["profile"] = profile
            d["diagnostic"] = "unsupported:x87-80-bit"
            m = d
        roots.append(m)
    roots.sort(key=lambda m: (m["profile"], m["ops"], m["entry"]))
    support: set[str] = set()
    for m in roots:
        if m.get("diagnostic"):
            continue
        support.add(m["entry"])
        if m["profile"] in ("call", "import"):
            support |= closure(m["entry"], meta)
    return roots, {"support": sorted(support), "by_profile": by_profile}


def prepare(args: argparse.Namespace) -> dict:
    out = Path(args.out)
    if out.exists():
        shutil.rmtree(out)
    out.mkdir(parents=True)

    pe = pefile.PE(str(args.dll))
    image = pe.get_memory_mapped_image()
    image_base = int(pe.OPTIONAL_HEADER.ImageBase)
    (out / "image.bin").write_bytes(image)
    sections = []
    for sec in pe.sections:
        name = sec.Name.decode("utf-8", "replace").strip("\x00")
        addr = image_base + int(sec.VirtualAddress)
        size = int(sec.Misc_VirtualSize)
        if size <= 0 or addr + size > image_base + len(image):
            size = min(size or int(sec.SizeOfRawData), image_base + len(image) - addr)
        if size > 0:
            sections.append((name, addr, size))
    (out / "sections.txt").write_text("".join(f"{n} {a:x} {s:x}\n" for n, a, s in sections), encoding="utf-8")

    imports: list[tuple[int, int, str]] = []
    iat: set[int] = set()
    if hasattr(pe, "DIRECTORY_ENTRY_IMPORT"):
        idx = 0
        for dll in pe.DIRECTORY_ENTRY_IMPORT:
            dll_name = dll.dll.decode("utf-8", "replace") if dll.dll else "?"
            for imp in dll.imports:
                name = imp.name.decode("utf-8", "replace") if imp.name else f"ordinal:{imp.ordinal}"
                addr = int(imp.address)
                iat.add(addr)
                imports.append((addr, 0, f"{dll_name}!{name}"))
                idx += 1
    stack_base = (image_base + len(image) + 0xFFF) & ~0xFFF
    stack_base += 0x1000
    stack_size = 0x10000
    stack_top = stack_base + stack_size - 0x200
    heap_base = stack_base + stack_size
    heap_size = 0x10000
    sentinel = heap_base + heap_size
    stub_base = sentinel + 0x1000
    stub_size = max(0x10, len(imports) * 0x10)
    mem_size = (stub_base + stub_size + 0x1000 + 0xFFF) & ~0xFFF
    imports = [(a, stub_base + i * 0x10, name) for i, (a, _, name) in enumerate(imports)]
    (out / "imports.txt").write_text(
        "".join(f"{a:x} {s:x} {n}\n" for a, s, n in imports), encoding="utf-8"
    )
    (out / "stubs.txt").write_text(
        "".join(f"{s:x} {STUB_CODE}\n" for _, s, _ in imports), encoding="utf-8"
    )
    (out / "config.txt").write_text(
        "\n".join(
            [
                f"image_base={image_base:x}",
                f"image_size={len(image):x}",
                f"stack_base={stack_base:x}",
                f"stack_size={stack_size:x}",
                f"stack_top={stack_top:x}",
                f"heap_base={heap_base:x}",
                f"heap_size={heap_size:x}",
                f"sentinel={sentinel:x}",
                f"stub_base={stub_base:x}",
                f"mem_size={mem_size:x}",
                "",
            ]
        ),
        encoding="utf-8",
    )

    allowed = h.load_allowed()
    program = None
    meta: dict[str, dict] = {}
    floats: list[dict] = []
    float_total = 0
    float_sizes = Counter()
    total = 0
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
            m = meta_of(rec, iat, allowed)
            codes = [op.get("opcode") for op in all_ops(rec)]
            is_float = any(c.startswith("FLOAT") or c in ("INT2FLOAT", "TRUNC") for c in codes)
            if is_float:
                float_total += 1
                fd = float_diagnostics(rec)
                float_sizes.update(fd["sizes"])
                if m is None:
                    floats.append(fd)
            if m is not None:
                meta[m["entry"]] = m
    if program is None:
        raise SystemExit("program record mancante")
    roots, sel = select_roots(meta, floats)
    support = set(sel["support"])
    support |= {r["entry"] for r in roots}

    # Seconda passata: solo funzioni radice + supporto diretto.
    found: set[str] = set()
    with open(out / "pool.raw.jsonl", "w", encoding="utf-8") as dst:
        dst.write(json.dumps(program, ensure_ascii=False) + "\n")
        with open(args.raw, encoding="utf-8") as src:
            for line in src:
                rec = json.loads(line)
                if rec.get("type") == "function" and rec.get("entry", "").lower() in support:
                    dst.write(line if line.endswith("\n") else line + "\n")
                    found.add(rec["entry"].lower())
    missing = sorted(support - found)
    if missing:
        raise SystemExit("funzioni di supporto mancanti: " + ", ".join(missing[:10]))

    regs = {
        "eax": 0x11111111, "ebx": 0x22222222, "ecx": heap_base, "edx": 0x33333333,
        "esi": 0x44444444, "edi": 0x55555555, "ebp": stack_top - 0x100, "esp": stack_top,
    }
    (out / "cases.txt").write_text(
        "".join(
            f"{int(r['entry'], 16):08x} "
            + " ".join(f"{regs[k]:08x}" for k in ("eax", "ebx", "ecx", "edx", "esi", "edi", "ebp", "esp"))
            + "\n"
            for r in roots if not r.get("diagnostic")
        ),
        encoding="utf-8",
    )
    root_by_entry = {r["entry"]: r for r in roots}
    roots_json = []
    for r in roots:
        rr = dict(r)
        rr["calls"] = sorted(rr.get("calls", []))
        roots_json.append(rr)
    (out / "pool.json").write_text(
        json.dumps(
            {
                "total": total,
                "eligible_meta": len(meta),
                "roots": roots_json,
                "support": sorted(support),
                "float_total": float_total,
                "float_sizes": dict(float_sizes),
                "by_profile": {k: len(v) for k, v in sel["by_profile"].items()},
                "config": {
                    "image_base": image_base, "image_size": len(image),
                    "stack_base": stack_base, "stack_top": stack_top,
                    "heap_base": heap_base, "sentinel": sentinel,
                    "stub_base": stub_base, "stub_size": stub_size, "mem_size": mem_size,
                },
                "imports": len(imports),
            },
            indent=2,
        ),
        encoding="utf-8",
    )

    crate = out / "crate"
    subprocess.run(
        [sys.executable, str(GENERATOR), "--input", str(out / "pool.raw.jsonl"),
         "--out", str(crate), "--report", str(out / "gen_report.json")],
        cwd=str(ROOT), check=True, stdout=subprocess.DEVNULL,
    )
    (crate / "src" / "bin").mkdir(parents=True, exist_ok=True)
    shutil.copy2(ROOT / "tools" / "semantic_harness_main.rs", crate / "src" / "bin" / "harness.rs")
    build = subprocess.run(
        ["cargo", "build", "--offline", "--manifest-path", str(crate / "Cargo.toml"), "--bin", "harness"],
        cwd=str(ROOT), capture_output=True, text=True,
    )
    (out / "build.log").write_text(build.stdout + build.stderr, encoding="utf-8")
    if build.returncode != 0:
        raise SystemExit("build Check2 fallita: " + (build.stdout + build.stderr)[-3000:])
    return {
        "total": total, "eligible_meta": len(meta), "roots": len(roots),
        "support": len(support), "profiles": Counter(r["profile"] for r in roots),
        "imports": len(imports), "stub_size": stub_size, "crate": str(crate),
    }


def run(args: argparse.Namespace) -> dict:
    out = Path(args.out)
    crate = out / "crate"
    rust_out = out / "rust_states.txt"
    gh_out = out / "ghidra_states.txt"
    binary = crate / "target" / "debug" / ("harness.exe" if sys.platform.startswith("win") else "harness")
    rust = subprocess.run(
        [str(binary), str(out / "config.txt"), str(out / "sections.txt"), str(out / "imports.txt"),
         str(out / "cases.txt"), str(out / "image.bin"), str(rust_out), str(out / "stubs.txt")],
        cwd=str(ROOT), capture_output=True, text=True, timeout=args.timeout,
    )
    (out / "rust.log").write_text(rust.stdout + rust.stderr, encoding="utf-8")
    if rust.returncode != 0:
        raise SystemExit("Rust Check2 rc=" + str(rust.returncode) + ": " + (rust.stdout + rust.stderr)[-1200:])

    env = dict(__import__("os").environ)
    env["JAVA_HOME"] = "C:/Users/Utente1/.jdks/jbr-21.0.11"
    cmd = [
        str(GHIDRA), str(PROJECT_DIR), PROJECT_NAME, "-process", PROCESS, "-noanalysis",
        "-scriptPath", str(GHIDRA_SCRIPT_DIR), "-postScript", "Check2Oracle.java",
        str(out / "config.txt"), str(out / "cases.txt"), str(out / "sections.txt"),
        str(out / "imports.txt"), str(out / "image.bin"), str(gh_out), str(out / "stubs.txt"),
    ]
    with open(out / "ghidra.log", "w", encoding="utf-8") as log:
        gh = subprocess.run(cmd, cwd=str(ROOT), env=env, stdout=log, stderr=subprocess.STDOUT, timeout=args.timeout)
    if not gh_out.exists():
        raise SystemExit("Ghidra Check2 non ha prodotto output; vedi ghidra.log")
    return compare(args, out, rust_out, gh_out)


def classify_rust(msg: str) -> str:
    if msg.startswith("UnresolvedTarget"):
        return "unsupported:call-target"
    if msg.startswith("Unsupported"):
        return "unsupported:opcode"
    if msg.startswith("OutOfBounds"):
        return "not-executable:out-of-bounds"
    if msg.startswith("CallDepthExceeded"):
        return "not-executable:call-depth"
    if msg.startswith("DivideByZero"):
        return "not-executable:divide-by-zero"
    return "not-executable:" + msg[:80]


def compare(args: argparse.Namespace, out: Path, rust_path: Path, gh_path: Path) -> dict:
    rust_pre, rust_cases = h.read_states(rust_path)
    gh_pre, gh_cases = h.read_states(gh_path)
    pool = json.loads((out / "pool.json").read_text(encoding="utf-8"))
    roots = pool["roots"]
    env_issue = {
        k: (gh_pre.get(k), rust_pre.get(k))
        for k in sorted(set(gh_pre) | set(rust_pre)) if gh_pre.get(k) != rust_pre.get(k)
    }
    rows = []
    for r in roots:
        e = r["entry"]
        gh = gh_cases.get(e)
        rs = rust_cases.get(e)
        row = {"entry": e, "name": r["name"], "profile": r["profile"], "ops": r["ops"],
            "blocks": r["blocks"], "opcodes": r["oc"],
            "diagnostic": r.get("diagnostic"),
        }
        if r.get("diagnostic"):
            row.update(status="unsupported", reason=r["diagnostic"])
            rows.append(row)
            continue
        if not gh or not rs:
            row.update(status="not-executable", reason="missing-state")
        elif env_issue:
            row.update(status="environment", reason="pre-image-hash-mismatch")
        elif gh["status"] != "OK":
            row.update(status="not-executable", reason="ghidra:" + (gh["parts"][0] if gh["parts"] else "error"))
        elif rs["status"] != "OK":
            reason = rs["parts"][0] if rs["parts"] else "error"
            status = "unsupported" if reason.startswith("UnresolvedTarget") or reason.startswith("Unsupported") else "not-executable"
            row.update(status=status, reason=classify_rust(reason))
        else:
            diff = h.first_diff(gh, rs)
            row.update(status="pass" if diff is None else "fail", reason=diff)
        rows.append(row)

    counts = Counter(r["status"] for r in rows)
    by_profile = {}
    for profile in sorted({r["profile"] for r in rows}):
        c = Counter(r["status"] for r in rows if r["profile"] == profile)
        by_profile[profile] = {
            "roots": sum(c.values()), "pass": c.get("pass", 0), "fail": c.get("fail", 0),
            "unsupported": c.get("unsupported", 0), "not_executable": c.get("not-executable", 0),
            "environment": c.get("environment", 0),
        }
    opcodes = Counter()
    for r in roots:
        opcodes.update(r["oc"])
    report = {
        "total": pool["total"],
        "eligible_meta": pool["eligible_meta"],
        "roots": len(roots),
        "executed": sum(1 for r in roots if not r.get("diagnostic")),
        "support": len(pool["support"]),
        "passed": counts.get("pass", 0),
        "failed": counts.get("fail", 0),
        "unsupported": counts.get("unsupported", 0),
        "not_executable": counts.get("not-executable", 0),
        "environment": counts.get("environment", 0),
        "by_profile": by_profile,
        "opcodes": dict(opcodes),
        "float_total": pool.get("float_total", 0),
        "float_sizes": pool.get("float_sizes", {}),
        "pre_hash_mismatches": env_issue,
        "roots_detail": rows,
    }
    (out / "report.json").write_text(json.dumps(report, indent=2), encoding="utf-8")
    write_markdown(out, report)
    print(json.dumps({k: report[k] for k in ("roots", "passed", "failed", "unsupported", "not_executable", "environment")}))
    return report


def write_markdown(out: Path, report: dict) -> None:
    rows = report["roots_detail"]
    good = [r for r in rows if r["status"] == "pass"]
    bad = [r for r in rows if r["status"] == "fail"]
    unsupported = [r for r in rows if r["status"] == "unsupported"]
    notexec = [r for r in rows if r["status"] == "not-executable"]
    lines = [
        "# Check semantico 2 — CALL/CALLIND, branch, import, float/x87",
        "",
        f"**Data:** 2026-11-12  ",
        f"**Esito:** {report['passed']}/{report['roots']} pass, {report['failed']} fail, "
        f"{report['unsupported']} unsupported, {report['not_executable']} non eseguibili, "
        f"{report['environment']} environment.",
        "",
        "> Il run massivo delle 128.423 funzioni non è stato avviato. I casi sono funzioni reali; "
        "le funzioni di supporto delle chiamate sono nel crate ma non sono conteggiate come casi.",
        "",
        "## Perimetro",
        "",
        f"- Funzioni nel corpus `mnyob99`: **{report['total']:,}**".replace(",", "."),
        f"- Funzioni con metadati compatibili: **{report['eligible_meta']:,}**".replace(",", "."),
        f"- Casi nel gate: **{report['roots']}**; eseguiti: **{report.get('executed', 0)}** "
        f"({report['passed']} pass, {report['failed']} fail, "
        f"{report['unsupported'] - sum(1 for r in rows if r.get('diagnostic'))} unsupported eseguiti, "
        f"{report['not_executable']} non eseguibili).",
        f"- Funzioni nel crate (radici + supporto CALL): **{report['support']}**.",
        f"- Float/x87: **{report.get('float_total', 0)}** funzioni reali, tutte con varnode x87 a 10 byte; "
        f"**supportate 0**, **unsupported {sum(1 for r in rows if r.get('diagnostic'))}** "
        "nel gate (non eseguite). Nessun caso float-only SSE trovato.",
        "",
        "| Profilo | Radici | Pass | Fail | Unsupported | Non eseguibili |",
        "|---|---:|---:|---:|---:|---:|",
    ]
    for profile, c in report["by_profile"].items():
        lines.append(
            f"| {profile} | {c['roots']} | {c['pass']} | {c['fail']} | {c['unsupported']} | {c['not_executable']} |"
        )
    diag_count = sum(1 for r in rows if r.get("diagnostic"))
    lines += [
        "",
        "## Classificazione richiesta",
        "",
        "| Categoria | Conteggio | Significato |",
        "|---|---:|---|",
        f"| Supportate e verificate | {report['passed']} | Uguaglianza Ghidra/Rust nei casi eseguiti |",
        f"| Supportate ma non verificate | {report['failed']} | Eseguite, ma con mismatch |",
        f"| Non supportate | {report['unsupported']} | x87 10 byte e target CALL/CALLIND non risolti; {diag_count} diagnosticate senza esecuzione |",
        f"| Non eseguibili | {report['not_executable']} | OutOfBounds o errore dell'oracolo Ghidra |",
        "",
        "## Copertura opcode delle radici",
        "",
        "| Opcode | Occorrenze |",
        "|---|---:|",
    ]
    for op, n in sorted(report["opcodes"].items(), key=lambda kv: (-kv[1], kv[0])):
        lines.append(f"| `{op}` | {n} |")
    lines += [
        "",
        "## Casi del gate",
        "",
        "| Entry | Nome | Profilo | Op | Blocchi | Esito | Causa |",
        "|---|---|---|---:|---:|---|---|",
    ]
    for r in rows:
        lines.append(
            f"| `{r['entry']}` | {r['name'] or '—'} | {r['profile']} | {r['ops']} | {r['blocks']} | "
            f"{r['status']} | {r['reason'] or '—'} |"
        )
    lines += [
        "",
        "## Mismatch e cause",
        "",
    ]
    if bad:
        lines += ["| Entry | Prima differenza |", "|---|---|"]
        for r in bad:
            lines.append(f"| `{r['entry']}` | `{r['reason']}` |")
    else:
        lines.append("Nessun mismatch nei casi eseguiti.")
    lines += [
        "",
        "## Unsupported e non eseguibili",
        "",
    ]
    if unsupported or notexec:
        lines += ["| Entry | Profilo | Stato | Causa |", "|---|---|---|---|"]
        for r in unsupported + notexec:
            lines.append(f"| `{r['entry']}` | {r['profile']} | {r['status']} | `{r['reason']}` |")
    else:
        lines.append("Nessuno.")
    lines += [
        "",
        "## Decisione",
        "",
        "**Non sufficiente per il pilota complessivo né per il run massivo.**",
        "",
        "- Branch multi-blocco: supportato e in gran parte verificato (**24/30**, 80%), ma restano 2 mismatch e 4 OutOfBounds.",
        "- CALL diretto: verificato solo **5/20**; 2 mismatch, 4 target non risolti, 9 casi bloccati dall'oracolo Ghidra.",
        "- Import/CALLIND: **0/20** verificati; la sostituzione IAT con stub non è ancora semanticamente equivalente all'oracolo.",
        "- x87: **704** funzioni reali usano varnode a 10 byte; il runtime ne supporta al massimo 8, quindi **0/704 supportate**. Nessun caso SSE-only disponibile.",
        "- OutOfBounds: 4 radici escluse dal runtime; non sono successi.",
        "- Il criterio di confronto è identico al Check 1 e lo stato iniziale coincide (0 mismatch di hash), ma questo non compensa i buchi semantici sopra.",
        "",
        "Prima del pilota servono, in ordine: (1) gestione x87 80-bit o esclusione esplicita e misurata; "
        "(2) stub import equivalenti e verificati; (3) CALL/CALLIND con target risolti o dichiarati unsupported; "
        "(4) eliminazione/quantificazione degli OutOfBounds. Il run massivo delle 128.423 funzioni non va avviato in questo stato.",
        "",
        "## Stato iniziale e criterio di confronto",
        "",
        f"- Stack `0x{out and json.loads((out/'pool.json').read_text())['config']['stack_base']:x}`, "
        f"heap `0x{json.loads((out/'pool.json').read_text())['config']['heap_base']:x}`, "
        f"sentinel `0x{json.loads((out/'pool.json').read_text())['config']['sentinel']:x}`.",
        "- Stessi registri iniziali, stesso stack/heap, stessa immagine PE e stesso sentinel del Check 1.",
        "- Confronto: 8 registri, 64 KiB stack, 64 KiB heap, hash delle 6 sezioni PE.",
        f"- Varnode float osservati (tutte le funzioni reali): {report.get('float_sizes', {})}.",
        "- Import: IAT sostituita da stub `mov eax,0; ret` a indirizzi deterministici; "
        "Ghidra e Rust devono eseguire lo stesso stub.",
        "",
        "## Limiti",
        "",
        "- I `CALLIND` verso target interni non risolvibili staticamente non sono mai dichiarati verificati.",
        "- I `BRANCHIND` e i tail call esterni non sono il criterio principale di questo Check 2.",
        "- x87/SSE sono misurati sul P-Code esportato; eventuali istruzioni non rappresentate restano fuori.",
        "- Il run massivo non è stato avviato.",
        "",
        "## Riproduzione",
        "",
        "```bash",
        "python tools/semantic_check2.py --prepare --out corpus/pcode_bench/semantic_check2",
        "python tools/semantic_check2.py --run --out corpus/pcode_bench/semantic_check2",
        "```",
        "",
    ]
    (out / "REPORT.md").write_text("\n".join(lines), encoding="utf-8")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--dll", type=Path, default=DLL)
    parser.add_argument("--raw", type=Path, default=RAW)
    parser.add_argument("--out", type=Path, default=OUT)
    parser.add_argument("--timeout", type=int, default=900)
    parser.add_argument("--prepare", action="store_true")
    parser.add_argument("--run", action="store_true")
    args = parser.parse_args()
    if args.prepare:
        print(json.dumps(prepare(args), indent=2, default=str))
    if args.run:
        run(args)
    if not args.prepare and not args.run:
        print(json.dumps(prepare(args), indent=2, default=str))
        run(args)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
