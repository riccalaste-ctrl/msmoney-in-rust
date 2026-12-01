#!/usr/bin/env python3
"""parity_current.py — baseline riproducibile delle 22 pagine del guscio.

Questo strumento non riusa le catture storiche: importa l'archivio congelato
in una home isolata, cattura tutte le pagine dalla stessa sessione del guscio
corrente, registra hash di archivio/binario e confronta ogni pagina con il
riferimento certificato. Non c'e' una soglia: il report dice sempre il numero
esatto di pixel diversi.

Uso:
    python tools/parity_current.py
    python tools/parity_current.py --keep-home
    python tools/parity_current.py --pages home,conti,investimenti_portafoglio
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
import shutil
import subprocess
import sys
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TOOLS = ROOT / "tools"
ARCHIVE = ROOT / ".parity" / "reference_aggiornato.mny"
HOME = ROOT / "target-gnu" / "parity_current_home"
OUT = ROOT / "screenshots" / "shell" / "current"
REPORT = ROOT / "screenshots" / "runs" / "current"
SHELL = ROOT / "tools" / "shell_pages.py"
# I riferimenti certificati sono stati catturati il 14/11/2026: la sessione di
# parità usa lo stesso giorno, altrimenti finestre mobili, date e grafici si
# spostano con il calendario e il confronto non è più riproducibile.
REFERENCE_TODAY = "2026-11-14"

sys.path.insert(0, str(TOOLS))
import pixel_diff  # noqa: E402


# Le stesse 22 chiavi di tools/parity.py. I passi usano i comandi WM_COMMAND
# del guscio (CMD_BASE + id di pagina) e i clic certificati nelle catture.
# Coordinate del selettore Rendiconti sulla cattura certificata: le categorie
# stanno a x=70 e y=74+21*n; le righe dei rendiconti a x=300, la prima a y=94
# e le successive a passi di 42.
REPORT_GROUPS = {
    "spese": 74,
    "disponibilita": 95,
    "impegni": 116,
    "investimenti": 137,
    "imposte": 158,
    "mensili": 179,
    "preferiti": 200,
}

PAGE_STEPS: dict[str, list[str]] = {
    "home": ["cmd:4200", "key:27", "click:30,235", "cap:p_home"],
    "conti": ["cmd:4200", "key:27", "cmd:4201", "cap:p_conti"],
    "registro": ["cmd:4200", "key:27", "cmd:4201", "click:250,100", "wait:1", "cap:p_registro"],
    "pagamenti": ["cmd:4200", "key:27", "cmd:4203", "cap:p_pagamenti"],
    "investimenti": ["cmd:4200", "key:27", "cmd:4208", "cap:p_investimenti"],
    "investimenti_portafoglio": ["cmd:4200", "key:27", "cmd:4207", "cap:p_investimenti_portafoglio"],
    "investimenti_conti": ["cmd:4200", "key:27", "cmd:4208", "itab:conti", "cap:p_investimenti_conti"],
    "rendiconti": ["cmd:4200", "key:27", "cmd:4211", "cmd:4211", "click:70,93", "cap:p_rendiconti"],
    "rendiconti_disponibilita": ["cmd:4200", "key:27", "cmd:4211", "click:70,95", "cap:p_rendiconti_disponibilita"],
    "rendiconti_impegni": ["cmd:4200", "key:27", "cmd:4211", "click:70,116", "cap:p_rendiconti_impegni"],
    "rendiconti_investimenti": ["cmd:4200", "key:27", "cmd:4211", "click:70,137", "cap:p_rendiconti_investimenti"],
    "rendiconti_imposte": ["cmd:4200", "key:27", "cmd:4211", "click:70,158", "cap:p_rendiconti_imposte"],
    "rendiconti_mensili": ["cmd:4200", "key:27", "cmd:4211", "click:70,179", "cap:p_rendiconti_mensili"],
    "rendiconti_preferiti": ["cmd:4200", "key:27", "cmd:4211", "click:70,200", "cap:p_rendiconti_preferiti"],
    "rendiconto_destinazioni": [
        "cmd:4200", "key:27", "cmd:4211", "cmd:4211", "click:70,74", "click:300,94", "key:13",
        "click:1000,708", "click:1000,708", "click:1000,708", "click:1000,708", "wait:1",
        "cap:p_rendiconto_destinazioni",
    ],
    "rendiconto_categorie": [
        # La cattura apre il rendiconto con «Anno data odierna» (01/01/2026):
        # i clic sul selettore dell'intervallo in fondo facevano scorrere la
        # casella fino a «Ultimi 12 mesi», cambiando il periodo rispetto al
        # riferimento. Il corpo si clicca sopra la tabella, non sul footer.
        "cmd:4200", "key:27", "cmd:4211", "cmd:4211", "click:70,74", "click:300,220", "key:13",
        "cap:p_rendiconto_categorie",
    ],
    "rendiconto_patrimonio": [
        "cmd:4200", "key:27", "cmd:4211", "cmd:4211", "click:70,95", "click:300,94", "key:13", "wait:1",
        "cap:p_rendiconto_patrimonio",
    ],
    "rendiconto_saldo": [
        "cmd:4200", "key:27", "cmd:4211", "cmd:4211", "click:70,95", "click:300,178", "key:13", "wait:1",
        "cap:p_rendiconto_saldo",
    ],
    "rendiconto_scadenzario": [
        "cmd:4200", "key:27", "cmd:4211", "cmd:4211", "click:70,116", "click:300,94", "key:13", "wait:1",
        "cap:p_rendiconto_scadenzario",
    ],
    "rendiconto_investimenti": [
        "cmd:4200", "key:27", "cmd:4211", "cmd:4211", "click:70,137", "click:300,94", "key:13", "wait:1",
        "cap:p_rendiconto_investimenti",
    ],
    "fatturazione": ["cmd:4200", "key:27", "cmd:4210", "cap:p_fatturazione"],
    "pianificazione": ["cmd:4200", "key:27", "cmd:4206", "cap:p_pianificazione"],
}

REFERENCE_NAMES = {
    "rendiconto_patrimonio": "orig_r_patrimonio-20261231-conti-frozen_07_personalizzato",
    "rendiconto_saldo": "orig_r_saldo-2026_07_personalizzato",
    "rendiconto_scadenzario": "orig_r_scadenzario-2026_07_personalizzato",
    "rendiconto_investimenti": "orig_r_valore_conto-2026_07_personalizzato",
}


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for block in iter(lambda: handle.read(1 << 20), b""):
            digest.update(block)
    return digest.hexdigest()


def reference(name: str) -> Path | None:
    # I rendiconti dei gruppi hanno il nome del catalogo, non quello della
    # pagina parity: la mappa evita di dichiararli "assenti".
    file_name = REFERENCE_NAMES.get(name, name)
    group = ROOT / "screenshots" / "orig_money_aggiornato" / "report_groups" / "830117f9f1ac4626a5b0097306eb4b3b"
    if name in REFERENCE_NAMES and (group / f"{file_name}.png").is_file():
        return group / f"{file_name}.png"
    for base in (ROOT / "screenshots" / "orig_money_aggiornato",
                 ROOT / "screenshots" / "orig"):
        candidate = base / f"{file_name}.png"
        if candidate.is_file():
            return candidate
    return None


def choose_exe() -> Path:
    candidates = [
        ROOT / "target" / "debug" / "shell_native.exe",
        ROOT / "target-gnu" / "debug" / "shell_native.exe",
    ]
    existing = [p for p in candidates if p.is_file()]
    if not existing:
        raise SystemExit("shell_native.exe non trovato: eseguire cargo build --bin shell_native")
    return max(existing, key=lambda p: p.stat().st_mtime)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--pages", default="")
    parser.add_argument("--keep-home", action="store_true")
    args = parser.parse_args()

    wanted = {p.strip() for p in args.pages.split(",") if p.strip()}
    pages = [p for p in PAGE_STEPS if not wanted or p in wanted]
    missing = wanted - set(PAGE_STEPS)
    if missing:
        print("pagine sconosciute:", ", ".join(sorted(missing)), file=sys.stderr)
        return 2
    if not ARCHIVE.is_file():
        print(f"archivio congelato assente: {ARCHIVE}", file=sys.stderr)
        return 2
    if not SHELL.is_file():
        print(f"driver di cattura assente: {SHELL}", file=sys.stderr)
        return 2

    exe = choose_exe()
    OUT.mkdir(parents=True, exist_ok=True)
    REPORT.mkdir(parents=True, exist_ok=True)
    if not args.keep_home and HOME.exists():
        shutil.rmtree(HOME)
    HOME.mkdir(parents=True, exist_ok=True)

    steps: list[str] = []
    for page in pages:
        steps.extend(PAGE_STEPS[page])

    command = [
        sys.executable,
        str(SHELL),
        f"--exe={exe}",
        f"--home={HOME}",
        f"--archive={ARCHIVE}",
        f"--out={OUT}",
        *steps,
    ]
    print("cattura:", " ".join(command[2:6]), f"{len(pages)} pagine")
    env = dict(os.environ, MONEY_TODAY=REFERENCE_TODAY)
    result = subprocess.run(command, cwd=str(ROOT), env=env)
    if result.returncode != 0:
        print(f"cattura fallita con exit {result.returncode}", file=sys.stderr)
        return result.returncode

    manifest_path = OUT / "capture_manifest.json"
    manifest = json.loads(manifest_path.read_text(encoding="utf-8")) if manifest_path.is_file() else {}
    captures = {item["name"]: item for item in manifest.get("captures", [])}
    rows = []
    failures = 0
    for page in pages:
        shot_name = PAGE_STEPS[page][-1].removeprefix("cap:")
        shot = OUT / f"{shot_name}.png"
        ref = reference(page)
        if ref is None or not shot.is_file():
            why = "riferimento assente" if ref is None else "cattura assente"
            rows.append({"page": page, "status": "missing", "reason": why})
            failures += 1
            continue
        diff_path = REPORT / f"{page}-diff.png"
        diff = pixel_diff.diff(ref, shot, diff_path)
        row = {
            "page": page,
            "status": "exact" if diff["differing"] == 0 and not diff["note"] else "different",
            "reference": str(ref.relative_to(ROOT)),
            "replica": str(shot.relative_to(ROOT)),
            "diff_map": str(diff_path.relative_to(ROOT)),
            "sha256": captures.get(shot_name, {}).get("sha256", sha256(shot)),
            "size": list(diff["size"]),
            "total": diff["total"],
            "differing": diff["differing"],
            "percent": diff["percent"],
            "bbox": list(diff["bbox"]) if diff.get("bbox") else None,
            "note": diff["note"],
        }
        rows.append(row)
        if row["status"] != "exact":
            failures += 1

    report = {
        "schema": "money-parity-current/v1",
        "generated": datetime.now(timezone.utc).isoformat(timespec="seconds"),
        "exe": str(exe),
        "exe_sha256": sha256(exe),
        "archive": str(ARCHIVE),
        "archive_sha256": sha256(ARCHIVE),
        "home": str(HOME),
        "capture_manifest": str(manifest_path.relative_to(ROOT)),
        "pages": len(rows),
        "exact": sum(1 for row in rows if row["status"] == "exact"),
        "failures": failures,
        "rows": rows,
    }
    (REPORT / "parity.json").write_text(
        json.dumps(report, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
    )

    lines = [
        "# Parità corrente (zero tolleranza)",
        "",
        f"Generato da `tools/parity_current.py` il {datetime.now().strftime('%d/%m/%Y')}.",
        f"Binario: `{exe.name}` · sha256 `{report['exe_sha256'][:16]}…`",
        f"Archivio: `{ARCHIVE.name}` · sha256 `{report['archive_sha256'][:16]}…`",
        "",
        f"**Pagine esatte: {report['exact']}/{report['pages']}** · "
        f"differenze: {report['failures']}.",
        "",
        "| Pagina | Pixel diversi | Su | % | Riquadro | Esito |",
        "|---|---:|---:|---:|---|---|",
    ]
    for row in rows:
        if row["status"] == "missing":
            lines.append(f"| {row['page']} | — | — | — | — | {row['reason']} |")
        else:
            bbox = row.get("bbox") or []
            box = f"{bbox[0]},{bbox[1]}–{bbox[2]},{bbox[3]}" if len(bbox) == 4 else "—"
            lines.append(
                f"| {row['page']} | {row['differing']} | {row['total']} | "
                f"{row['percent']:.2f}% | {box} | "
                f"{'esatta' if row['status'] == 'exact' else 'diversa'} |"
            )
    lines += [
        "",
        "Le catture sono in `screenshots/shell/current/`; le mappe di diff in "
        "`screenshots/runs/current/`. Il numero comprende i dati oltre al disegno: "
        "la mappa va letta insieme al confronto Canon.",
        "",
    ]
    (ROOT / "PARITA_MISURATA.md").write_text("\n".join(lines), encoding="utf-8", newline="\n")
    print(json.dumps({
        "pages": report["pages"],
        "exact": report["exact"],
        "failures": report["failures"],
        "report": str((REPORT / "parity.json").relative_to(ROOT)),
    }, ensure_ascii=False))
    return 1 if failures else 0


if __name__ == "__main__":
    raise SystemExit(main())
