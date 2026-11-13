#!/usr/bin/env python3
"""Costruisce il corpus delle funzioni con Ghidra headless.

Uso:
    python tools/build_corpus.py --only mnyui --mode full
    python tools/build_corpus.py --mode full

Per ogni modulo di tools/corpus_binaries.json:
  1. verifica SHA-256 del binario;
  2. importa il PE in un progetto Ghidra temporaneo;
  3. esegue tools/ghidra_scripts/ExportFunctions.java;
  4. scrive corpus/functions/<modulo>.jsonl e aggiorna corpus/binaries.json.

Il corpus e' generato: non si modifica a mano e non finisce in git.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
import shutil
import subprocess
import sys
from datetime import date
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CORPUS = ROOT / "corpus"
FUNCTIONS = CORPUS / "functions"
PROJECTS = CORPUS / "ghidra_projects"
LOGS = CORPUS / "logs"
SCRIPTS = ROOT / "tools" / "ghidra_scripts"


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def find_ghidra(explicit: str | None) -> Path:
    candidates: list[Path] = []
    if explicit:
        candidates.append(Path(explicit))
    if os.environ.get("GHIDRA_INSTALL_DIR"):
        candidates.append(Path(os.environ["GHIDRA_INSTALL_DIR"]))
    candidates.extend(sorted((ROOT / ".tools").glob("ghidra_*_PUBLIC")))
    candidates.extend(sorted(Path.home().glob("ghidra_*_PUBLIC")))
    for candidate in candidates:
        if (candidate / "support" / "analyzeHeadless.bat").exists():
            return candidate
    raise SystemExit(
        "Ghidra non trovato. Passa --ghidra <cartella> oppure installa il "
        "rilascio completo in .tools/ghidra_*_PUBLIC."
    )


def check_ghidra(ghidra: Path) -> None:
    base = ghidra / "Ghidra" / "Features" / "Base" / "lib" / "Base.jar"
    if not base.exists():
        raise SystemExit(
            f"Installazione Ghidra incompleta: manca {base}. "
            "Scarica il rilascio PUBLIC completo."
        )


def find_java(explicit: str | None) -> Path:
    candidates: list[Path] = []
    if explicit:
        candidates.append(Path(explicit))
    if os.environ.get("JAVA_HOME"):
        candidates.append(Path(os.environ["JAVA_HOME"]))
    home = Path.home()
    candidates.extend(sorted(home.glob(".jdks/*21*")))
    candidates.extend(sorted(home.glob(".jdks/jbr-21*")))
    candidates.extend(sorted((ROOT / ".tools").glob("jdk*21*")))
    for candidate in candidates:
        java = candidate / "bin" / "java.exe"
        modules = candidate / "lib" / "modules"
        if java.exists() and modules.exists():
            return candidate
    raise SystemExit(
        "Serve un JDK 21 completo (con lib/modules). Passa --java-home."
    )


def load_manifest() -> tuple[Path, list[dict]]:
    data = json.loads((ROOT / "tools" / "corpus_binaries.json").read_text(encoding="utf-8"))
    root = (ROOT / data["root"]).resolve()
    return root, data["binaries"]


def count_jsonl(path: Path) -> dict:
    counts = {"functions": 0, "with_body": 0, "thunks": 0, "external": 0, "decompiled": 0}
    with path.open(encoding="utf-8") as handle:
        for line in handle:
            if not line.strip():
                continue
            row = json.loads(line)
            counts["functions"] += 1
            if row.get("size", 0) > 0:
                counts["with_body"] += 1
            if row.get("thunk"):
                counts["thunks"] += 1
            if row.get("external"):
                counts["external"] += 1
            if row.get("decompiled"):
                counts["decompiled"] += 1
    return counts


def read_meta() -> dict:
    path = CORPUS / "binaries.json"
    if path.exists():
        return json.loads(path.read_text(encoding="utf-8"))
    return {}


def write_meta(meta: dict) -> None:
    path = CORPUS / "binaries.json"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(meta, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")


def run_module(ghidra: Path, java_home: Path, module: str, binary: Path,
               expected: str, mode: str, force: bool) -> bool:
    out = FUNCTIONS / f"{module}.jsonl"
    if out.exists() and not force:
        print(f"[{module}] gia presente: {out.name} (usa --force per rifarlo)")
        return True

    actual = sha256(binary)
    if actual != expected:
        print(f"[{module}] SHA-256 inatteso: {actual} != {expected}")
        return False

    LOGS.mkdir(parents=True, exist_ok=True)
    PROJECTS.mkdir(parents=True, exist_ok=True)
    FUNCTIONS.mkdir(parents=True, exist_ok=True)

    env = os.environ.copy()
    env["JAVA_HOME"] = str(java_home)
    headless = ghidra / "support" / "analyzeHeadless.bat"
    command = [
        str(headless),
        str(PROJECTS),
        f"corpus_{module}",
        "-import", str(binary),
        "-scriptPath", str(SCRIPTS),
        "-postScript", "ExportFunctions.java", str(out), module, mode,
        "-deleteProject",
        "-analysisTimeoutPerFile", "7200",
        "-max-cpu", "4",
    ]
    print(f"[{module}] Ghidra headless: {binary.name} ({binary.stat().st_size} byte)")
    process = subprocess.run(
        command,
        cwd=str(ROOT),
        env=env,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        text=True,
        errors="replace",
    )
    log = LOGS / f"{module}.log"
    log.write_text(process.stdout or "", encoding="utf-8")
    if process.returncode != 0 or not out.exists():
        tail = "\n".join((process.stdout or "").splitlines()[-25:])
        print(f"[{module}] fallito (rc={process.returncode}); log: {log}\n{tail}")
        return False

    counts = count_jsonl(out)
    meta = read_meta()
    meta[module] = {
        "module": module,
        "file": binary.name,
        "path": str(binary),
        "sha256": actual,
        "bytes": binary.stat().st_size,
        "mode": mode,
        "ghidra": ghidra.name,
        "java": str(java_home),
        "generated": date.today().isoformat(),
        **counts,
    }
    write_meta(meta)
    print(
        f"[{module}] ok: {counts['functions']} funzioni, "
        f"{counts['decompiled']} decompilate, {counts['external']} esterne"
    )
    return True


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--ghidra", help="cartella Ghidra PUBLIC")
    parser.add_argument("--java-home", help="JDK 21 completo")
    parser.add_argument("--only", help="moduli separati da virgola")
    parser.add_argument("--mode", choices=["full", "meta"], default="full")
    parser.add_argument("--force", action="store_true", help="rifai anche se esiste")
    args = parser.parse_args()

    ghidra = find_ghidra(args.ghidra)
    check_ghidra(ghidra)
    java_home = find_java(args.java_home)
    root, binaries = load_manifest()

    wanted = None
    if args.only:
        wanted = {item.strip() for item in args.only.split(",") if item.strip()}

    selected = [b for b in binaries if wanted is None or b["module"] in wanted]
    if not selected:
        print("nessun modulo selezionato")
        return 2

    print(f"Ghidra: {ghidra}")
    print(f"Java:   {java_home}")
    print(f"Radice: {root}")

    failures = []
    for item in selected:
        binary = (root / item["file"]).resolve()
        if not binary.exists():
            print(f"[{item['module']}] binario mancante: {binary}")
            failures.append(item["module"])
            continue
        if not run_module(ghidra, java_home, item["module"], binary,
                          item["sha256"], args.mode, args.force):
            failures.append(item["module"])

    if failures:
        print("moduli falliti: " + ", ".join(failures))
        return 1
    print("corpus completato")
    return 0


if __name__ == "__main__":
    sys.exit(main())
