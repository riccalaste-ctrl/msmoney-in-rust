#!/usr/bin/env python3
"""parity_audit.py — audit ripetibile delle 527 registrazioni P0.3.

Non modifica `screenshots/ref`: legge i record e produce un report Markdown o
JSON con:

- conteggi di `capture_status` e `matrix_status`;
- elenco delle firme bloccate, con motivo e comando;
- firme catturate senza prova L1/L2/L3 completa;
- irraggiungibili raggruppate per motivo.

Uso:
    python tools/parity_audit.py
    python tools/parity_audit.py --write PARITA_AUDIT.md
    python tools/parity_audit.py --json
    python tools/parity_audit.py --strict

`--strict` esce 1 se ci sono firme bloccate o catturate senza prova completa.
Le 487 irraggiungibili sono un'informazione separata: `--strict-all` le include.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import sys
from collections import Counter, defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
REF = ROOT / "screenshots" / "ref"
RUNS = ROOT / "screenshots" / "runs"
SCHEMA = "money-p0.3/parity-v1"


def read_json(path: Path) -> dict:
    return json.loads(path.read_text(encoding="utf-8"))


def safe_key(key: str) -> str:
    return key.replace(":", "__")


def file_hash(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for block in iter(lambda: handle.read(1024 * 1024), b""):
            digest.update(block)
    return digest.hexdigest()


def parity_status(key: str, folder: Path) -> str:
    """Ripete il controllo di `parity_runner.complete_report` per l'audit."""
    path = RUNS / f"{safe_key(key)}-parity.json"
    if not path.is_file():
        return "assente"
    try:
        report = read_json(path)
    except (OSError, ValueError):
        return "illeggibile"
    if report.get("schema") != SCHEMA or report.get("key") != key:
        return "non valido"
    if report.get("pass") is not True:
        return "fallito"
    layers = report.get("layers", {})
    missing = [
        layer
        for layer in ("L1", "L2", "L3")
        if layers.get(layer, {}).get("pass") is not True
    ]
    if missing:
        return "mancante " + ",".join(missing)
    evidence = report.get("evidence", {})
    expected_names = {
        "original_shot": "shot.png",
        "original_tree": "tree.json",
        "original_state": "state.json",
    }
    for name in (
        "original_shot",
        "original_tree",
        "original_state",
        "replica_shot",
        "replica_tree",
        "replica_state",
    ):
        item = evidence.get(name)
        if not isinstance(item, dict) or "path" not in item or "sha256" not in item:
            return f"prova {name} assente"
        path = Path(item["path"])
        if not path.is_absolute():
            path = ROOT / path
        if not path.is_file():
            return f"file {name} assente"
        if file_hash(path) != item["sha256"]:
            return f"hash {name} diverso"
        if name in expected_names:
            expected = folder / expected_names[name]
            if path.resolve() != expected.resolve():
                return f"percorso {name} diverso"
    return "completa"


def record_rows() -> list[dict]:
    rows = []
    for folder in sorted(REF.glob("*/state.json")):
        folder = folder.parent
        state = read_json(folder / "state.json")
        key = state.get("key", folder.name.replace("__", ":"))
        steps_path = folder / "steps.json"
        tree_path = folder / "tree.json"
        steps = read_json(steps_path) if steps_path.is_file() else {}
        tree = read_json(tree_path) if tree_path.is_file() else {}
        row = {
            "folder": folder.name,
            "key": key,
            "module": state.get("module", ""),
            "title": state.get("title", ""),
            "area": state.get("area", ""),
            "capture_status": state.get("capture_status", "?"),
            "matrix_status": state.get("matrix_status", "?"),
            "reachable": bool(state.get("reachable")),
            "reason": state.get("reason", ""),
            "command": state.get("command", ""),
            "shot": (folder / "shot.png").is_file(),
            "steps": bool(steps.get("steps")),
            "steps_outcome": steps.get("outcome", ""),
            "tree": bool(tree.get("elements") or tree.get("fallback")),
            "parity": parity_status(key, folder),
            "matrix_reason": state.get("matrix_reason", {}),
        }
        rows.append(row)
    return rows


def reason_text(row: dict) -> str:
    value = row.get("reason") or ""
    if not value and isinstance(row.get("matrix_reason"), dict):
        value = row["matrix_reason"].get("motivo", "")
    return " ".join(str(value).split())


def escape(value: object) -> str:
    return str(value).replace("|", "\\|").replace("\n", " ").strip()


def markdown(rows: list[dict]) -> str:
    capture = Counter(row["capture_status"] for row in rows)
    matrix = Counter(row["matrix_status"] for row in rows)
    blocked = [row for row in rows if row["capture_status"] == "blocked"]
    captured = [row for row in rows if row["reachable"]]
    unreachable = [
        row for row in rows if row["capture_status"] == "unreachable"
    ]
    incomplete = [row for row in captured if row["parity"] != "completa"]
    lines = [
        "# Audit parità — registrazioni P0.3",
        "",
        f"Record: **{len(rows)}** · catturate: **{len(captured)}** · "
        f"bloccate: **{len(blocked)}** · irraggiungibili: **{len(unreachable)}**.",
        "",
        "## Sintesi",
        "",
        "| `capture_status` | Conteggio |",
        "|---|---:|",
    ]
    for name, count in sorted(capture.items()):
        lines.append(f"| `{escape(name)}` | {count} |")
    lines += ["", "| `matrix_status` | Conteggio |", "|---|---:|"]
    for name, count in sorted(matrix.items()):
        lines.append(f"| `{escape(name)}` | {count} |")

    lines += [
        "",
        f"## Firme bloccate ({len(blocked)})",
        "",
        "| Chiave | Modulo | Titolo | Motivo | Comando |",
        "|---|---|---|---|---|",
    ]
    for row in blocked:
        lines.append(
            f"| `{escape(row['key'])}` | `{escape(row['module'])}` | "
            f"{escape(row['title'])} | {escape(reason_text(row))} | "
            f"{escape(row['command'])} |"
        )

    lines += [
        "",
        f"## Firme catturate senza prova completa ({len(incomplete)}/{len(captured)})",
        "",
        "| Chiave | Prova L1/L2/L3 | Shot | Passi | Albero |",
        "|---|---|---|---|---|",
    ]
    for row in captured:
        lines.append(
            f"| `{escape(row['key'])}` | {escape(row['parity'])} | "
            f"{'sì' if row['shot'] else 'no'} | "
            f"{'sì' if row['steps'] else 'no'} | "
            f"{'sì' if row['tree'] else 'no'} |"
        )

    groups: dict[str, int] = defaultdict(int)
    for row in unreachable:
        text = reason_text(row)
        groups[text[:180] or "(motivo assente)"] += 1
    lines += [
        "",
        f"## Irraggiungibili ({len(unreachable)}) — motivi raggruppati",
        "",
        "| Motivo | Conteggio |",
        "|---|---:|",
    ]
    for text, count in sorted(groups.items(), key=lambda item: (-item[1], item[0])):
        lines.append(f"| {escape(text)} | {count} |")
    lines.append("")
    return "\n".join(lines)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", type=Path, help="scrive il report Markdown")
    parser.add_argument("--json", action="store_true", help="stampa JSON")
    parser.add_argument("--strict", action="store_true",
                        help="esce 1 con bloccate o prove incomplete")
    parser.add_argument("--strict-all", action="store_true",
                        help="come --strict, ma fallisce anche con irraggiungibili")
    args = parser.parse_args(argv)

    rows = record_rows()
    blocked = [row for row in rows if row["capture_status"] == "blocked"]
    captured = [row for row in rows if row["reachable"]]
    incomplete = [row for row in captured if row["parity"] != "completa"]
    unreachable = [row for row in rows if row["capture_status"] == "unreachable"]

    if args.json:
        print(json.dumps({
            "total": len(rows),
            "captured": len(captured),
            "blocked": len(blocked),
            "unreachable": len(unreachable),
            "incomplete": len(incomplete),
            "blocked_rows": blocked,
            "incomplete_rows": incomplete,
        }, ensure_ascii=False, indent=2))
    else:
        report = markdown(rows)
        if args.write:
            args.write.write_text(report, encoding="utf-8", newline="\n")
            print(f"scritto {args.write} ({len(rows)} record)")
        else:
            print(report)

    if args.strict_all and unreachable:
        print(f"STRICT-ALL: {len(unreachable)} irraggiungibili", file=sys.stderr)
        return 1
    if (args.strict or args.strict_all) and (blocked or incomplete):
        print(
            f"STRICT: {len(blocked)} bloccate, {len(incomplete)} catturate "
            "senza prova completa",
            file=sys.stderr,
        )
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
