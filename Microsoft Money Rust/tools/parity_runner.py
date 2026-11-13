#!/usr/bin/env python3
"""parity_runner.py — collaudo L1/L2/L3 delle registrazioni P0.3.

Uso:
    python tools/parity_runner.py --check
    python tools/parity_runner.py --check --allow-blocked
    python tools/parity_runner.py --signature mnyob99:130 \
        --replica-shot screenshots/shell/fase1_conto.png

`--check` verifica i file obbligatori e richiede prove L1/L2/L3 aggiornate
per ogni firma catturata; `--allow-blocked` controlla solo la struttura. `--signature` confronta la registrazione
originale con la prova della replica: L3 è il pixel-diff (soglia 0,5%), L1 è
il confronto degli alberi UI e L2 richiede uno snapshot di stato/database.
Senza prova L1 o L2 il risultato è `blocked`, mai `pass`.

`--replay` riapre l'originale sull'archivio congelato, ripete i passi di
`steps.json` e confronta la nuova cattura con `shot.png`: serve a verificare
che la registrazione sia riproducibile prima di usarla come oracolo.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import math
import shutil
import sys
import time
from collections import Counter
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
REF = ROOT / "screenshots" / "ref"
RUNS = ROOT / "screenshots" / "runs"
INDEX = REF / "recordings_index.json"
SCHEMA = "money-p0.3/v1"
THRESHOLD = 0.5

sys.path.insert(0, str(ROOT / "tools"))
import pixel_diff  # noqa: E402


def now() -> str:
    return datetime.now(timezone.utc).isoformat(timespec="seconds")


def safe_key(key: str) -> str:
    return key.replace(":", "__")


def read_json(path: Path) -> dict:
    return json.loads(path.read_text(encoding="utf-8"))


def write_json(path: Path, data: dict) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(
        json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
    )


def record_dirs() -> list[Path]:
    return sorted(path.parent for path in REF.glob("*/state.json"))


def load_record(key: str) -> tuple[Path, dict, dict, dict]:
    folder = REF / safe_key(key)
    state = read_json(folder / "state.json")
    steps = read_json(folder / "steps.json")
    tree = read_json(folder / "tree.json")
    return folder, state, steps, tree


def file_hash(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for block in iter(lambda: handle.read(1024 * 1024), b""):
            digest.update(block)
    return digest.hexdigest()


def complete_report(key: str, folder: Path) -> bool:
    """Un PASS deve riferirsi alle stesse prove ancora presenti sul disco."""
    report_path = RUNS / f"{safe_key(key)}-parity.json"
    try:
        report = read_json(report_path)
        if report.get("schema") != "money-p0.3/parity-v1" or report.get("key") != key:
            return False
        if report.get("pass") is not True:
            return False
        if not all(report.get("layers", {}).get(layer, {}).get("pass") is True
                   for layer in ("L1", "L2", "L3")):
            return False
        threshold = report.get("threshold")
        percent = report["layers"]["L3"].get("percent")
        if (not isinstance(threshold, (int, float)) or isinstance(threshold, bool)
                or not math.isfinite(threshold) or not 0 <= threshold <= THRESHOLD
                or not isinstance(percent, (int, float)) or isinstance(percent, bool)
                or not math.isfinite(percent) or not 0 <= percent <= threshold):
            return False
        evidence = report["evidence"]
        for name in ("original_shot", "original_tree", "original_state",
                     "replica_shot", "replica_tree", "replica_state"):
            item = evidence[name]
            path = Path(item["path"])
            if name.startswith("original_"):
                expected = folder / {"original_shot": "shot.png", "original_tree": "tree.json",
                                     "original_state": "state.json"}[name]
                if path.resolve() != expected.resolve():
                    return False
            if not path.is_file() or file_hash(path) != item["sha256"]:
                return False
        return True
    except (OSError, ValueError, KeyError, TypeError):
        return False


def check(allow_blocked: bool = False) -> int:
    errors: list[str] = []
    counts: Counter[str] = Counter()
    keys: set[str] = set()
    dirs = record_dirs()
    if len(dirs) != 527:
        errors.append(f"attese 527 directory di registrazione, trovate {len(dirs)}")
    index = read_json(INDEX) if INDEX.is_file() else {}
    if index.get("total") != 527:
        errors.append(f"indice: totale {index.get('total')}, atteso 527")
    if len(index.get("entries", [])) != 527:
        errors.append(f"indice: {len(index.get('entries', []))} voci, attese 527")

    for folder in dirs:
        for name in ("state.json", "steps.json", "tree.json"):
            if not (folder / name).is_file():
                errors.append(f"{folder.name}: manca {name}")
        if not (folder / "state.json").is_file():
            continue
        state = read_json(folder / "state.json")
        steps = read_json(folder / "steps.json") if (folder / "steps.json").is_file() else {}
        tree = read_json(folder / "tree.json") if (folder / "tree.json").is_file() else {}
        key = state.get("key", "")
        if not key:
            errors.append(f"{folder.name}: state.key vuoto")
            continue
        if folder.name != safe_key(key):
            errors.append(f"{folder.name}: cartella diversa da safe_key({key})")
        if key in keys:
            errors.append(f"{key}: chiave duplicata")
        keys.add(key)
        if state.get("schema") != SCHEMA:
            errors.append(f"{folder.name}: schema state diverso")
        if steps.get("schema") != SCHEMA or steps.get("key") != key:
            errors.append(f"{folder.name}: steps non allineato alla chiave")
        if state.get("reachable"):
            counts["captured"] += 1
            if not (folder / "shot.png").is_file():
                errors.append(f"{folder.name}: firma raggiungibile senza shot.png")
            if steps.get("outcome") != "recorded" or not steps.get("steps"):
                errors.append(f"{folder.name}: firma raggiungibile senza passi")
            if not (tree.get("elements") or tree.get("fallback")):
                errors.append(f"{folder.name}: albero UI assente")
            if not allow_blocked and not complete_report(key, folder):
                errors.append(f"{key}: prova completa L1/L2/L3 assente, fallita o non aggiornata")
        else:
            if state.get("capture_status") == "blocked":
                counts["blocked"] += 1
            else:
                counts["unreachable"] += 1
            if not state.get("reason"):
                errors.append(f"{folder.name}: irraggiungibile senza motivo")
            if steps.get("steps"):
                errors.append(f"{folder.name}: passi presenti ma firma non raggiungibile")
        counts[str(state.get("matrix_status", "?"))] += 1

    if counts["blocked"] and not allow_blocked:
        errors.append(
            f"{counts['blocked']} firme attive sono bloccate: L1/L3 non sono "
            "pronte finché non hanno una cattura originale"
        )
    if counts["unreachable"] and not allow_blocked:
        errors.append(
            f"{counts['unreachable']} firme sono senza prova originale; "
            "fuori scope non significa parità dimostrata"
        )

    print(
        f"controllo: {len(dirs)} directory | catturate: {counts['captured']} | "
        f"bloccate: {counts['blocked']} | irraggiungibili: {counts['unreachable']}"
    )
    print("stati matrice:", dict((k, v) for k, v in counts.items()
                                 if k in ("non disponibile", "cablate", "verificato")))
    if errors:
        print(f"NON PRONTO — {len(errors)} problemi:")
        for error in errors[:80]:
            print("  -", error)
        if len(errors) > 80:
            print(f"  ... e altri {len(errors) - 80}")
        return 1
    if allow_blocked:
        print(
            f"STRUTTURA OK: 527 record presenti; {counts['blocked']} firme "
            f"bloccate e {counts['unreachable']} senza prova originale. "
            "Non è una parità completa."
        )
    else:
        print("PRONTO: prove L1/L2/L3 complete e aggiornate per tutte le firme.")
    return 0


def tree_signature(tree: dict) -> list[tuple]:
    """L1 richiede identificatori, geometria e stato, oltre ai testi."""
    elements = tree.get("fallback", {}).get("elements") or tree.get("elements") or []
    signature = []
    for element in elements:
        cls = element.get("class") or element.get("type")
        rect = element.get("rect")
        if (not cls or "id" not in element or element["id"] is None
                or not isinstance(rect, (list, tuple)) or len(rect) != 4
                or "enabled" not in element or not isinstance(element["enabled"], bool)
                or ("name" not in element and "text" not in element)):
            return []
        signature.append((str(cls), str(element["id"]),
                          str(element.get("name", element.get("text", ""))).strip(),
                          tuple(rect), element["enabled"]))
    return signature


def tree_diff(original: dict, replica: dict) -> dict:
    a = tree_signature(original)
    b = tree_signature(replica)
    missing = [item for item in a if item not in b]
    extra = [item for item in b if item not in a]
    return {
        "original_elements": len(a),
        "replica_elements": len(b),
        "same": a == b,
        "missing": missing[:80],
        "extra": extra[:80],
        "missing_count": len(missing),
        "extra_count": len(extra),
        "pass": bool(a) and a == b,
    }


def compare_state(original: dict, replica_path: Path | None) -> dict:
    """L2: confronta solo dati persistenti dichiarati, non metadati del record."""
    if not replica_path:
        return {"status": "blocked", "reason": "nessuno snapshot di stato replica"}
    replica = read_json(replica_path)
    keys = [key for key in ("database", "persisted", "ui_state") if key in original]
    if not keys or any(not isinstance(original[key], dict) or not original[key] for key in keys):
        return {
            "status": "blocked",
            "reason": "la registrazione non contiene uno snapshot L2 strutturato e non vuoto",
        }
    differences = {}
    for key in keys:
        if original.get(key) != replica.get(key):
            differences[key] = {"original": original.get(key), "replica": replica.get(key)}
    return {
        "status": "pass" if not differences else "fail",
        "keys": keys,
        "differences": differences,
        "pass": not differences,
    }


def compare(
    key: str,
    replica_shot: Path | None,
    replica_tree: Path | None,
    replica_state: Path | None,
    threshold: float,
) -> int:
    if (not isinstance(threshold, (int, float)) or isinstance(threshold, bool)
            or not math.isfinite(threshold) or not 0 <= threshold <= THRESHOLD):
        print(f"{key}: soglia non valida: deve essere tra 0 e {THRESHOLD}%")
        return 2
    folder, state, _steps, original_tree = load_record(key)
    original_shot = folder / "shot.png"
    if not state.get("reachable") or not original_shot.is_file():
        print(f"{key}: BLOCKED — la firma non ha una cattura originale")
        return 2

    if replica_shot is None:
        matrix_capture = state.get("matrix_capture") or ""
        candidate = ROOT / matrix_capture
        if matrix_capture and candidate.is_file():
            replica_shot = candidate
            print(f"{key}: prova replica da matrix_capture: {matrix_capture}")
    if not replica_shot or not replica_shot.is_file():
        print(f"{key}: BLOCKED — manca la cattura della replica")
        return 2

    RUNS.mkdir(parents=True, exist_ok=True)
    tag = safe_key(key)
    pixel = pixel_diff.diff(original_shot, replica_shot, RUNS / f"{tag}-pixel.png")
    l3_pass = not pixel["note"] and pixel["percent"] <= threshold
    l3 = {
        "status": "pass" if l3_pass else "fail",
        "percent": pixel["percent"],
        "differing": pixel["differing"],
        "total": pixel["total"],
        "size": list(pixel["size"]),
        "note": pixel["note"],
        "pass": l3_pass,
    }

    if replica_tree and replica_tree.is_file():
        replica_tree_data = read_json(replica_tree)
        # I dump dei template e gli alberi vuoti non dimostrano un'interfaccia live.
        if (original_tree.get("source") == "original-dialog-template"
                or not tree_signature(original_tree) or not tree_signature(replica_tree_data)):
            l1 = {"status": "blocked", "reason": "albero live originale o replica assente", "pass": False}
        else:
            l1 = tree_diff(original_tree, replica_tree_data)
            l1["status"] = "pass" if l1["pass"] else "fail"
    else:
        l1 = {"status": "blocked", "reason": "nessun albero UI replica", "pass": False}

    l2 = compare_state(state, replica_state)
    overall = all(layer.get("pass") for layer in (l1, l2, l3))
    report = {
        "schema": "money-p0.3/parity-v1",
        "key": key,
        "checked_at": now(),
        "threshold": threshold,
        "original": str(original_shot),
        "replica_shot": str(replica_shot),
        "layers": {"L1": l1, "L2": l2, "L3": l3},
        "pass": overall,
    }
    evidence_paths = {
        "original_shot": original_shot, "original_tree": folder / "tree.json",
        "original_state": folder / "state.json", "replica_shot": replica_shot,
        "replica_tree": replica_tree, "replica_state": replica_state,
    }
    report["evidence"] = {
        name: {"path": str(path.resolve()), "sha256": file_hash(path)}
        for name, path in evidence_paths.items() if path and path.is_file()
    }
    report_path = RUNS / f"{tag}-parity.json"
    write_json(report_path, report)
    print(
        f"{key}: L1={l1['status']} L2={l2['status']} "
        f"L3={l3['status']} ({l3['percent']:.3f}%) -> "
        f"{'PASS' if overall else 'NON PASSA'}"
    )
    print(f"  report: {report_path.relative_to(ROOT)}")
    if not overall:
        return 2 if "blocked" in {l1["status"], l2["status"], l3["status"]} else 1
    return 0


def replay(key: str) -> int:
    folder, state, steps, original_tree = load_record(key)
    if not state.get("reachable") or not steps.get("steps"):
        print(f"{key}: BLOCKED — nessuna registrazione originale riproducibile")
        return 2
    try:
        import golden
        from record_signatures import close_dialog, find_dialog, uia_tree
    except Exception as exc:
        print(f"{key}: BLOCKED — strumenti originali non disponibili: {exc}")
        return 2

    archive = ROOT / ".parity" / "money_p03" / "replay.mny"
    archive.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(ROOT / "assets" / "sample.mny", archive)
    try:
        proc, frame = golden.open_money(archive, wait=6)
    except Exception as exc:
        print(f"{key}: BLOCKED — originale non avviato: {exc}")
        return 2

    RUNS.mkdir(parents=True, exist_ok=True)
    shot = RUNS / f"{safe_key(key)}-replay.png"
    tree = None
    try:
        for step in steps["steps"]:
            action = step.get("action")
            if action == "command":
                golden.command(frame, int(step["id"]), delay=2.0)
            elif action == "capture":
                dialog = find_dialog(proc, frame)
                if not dialog:
                    print(f"{key}: BLOCKED — dialogo non ricomparso")
                    return 2
                golden.capture_stable(dialog, shot, tries=4, gap=0.35)
                tree = uia_tree(dialog)
                close_dialog(dialog)
            elif action == "close":
                for hwnd in golden.windows_of(proc.pid):
                    if hwnd != frame and golden.class_of(hwnd) == "#32770":
                        close_dialog(hwnd)
    finally:
        golden.cleanup(proc, frame)

    if not shot.is_file():
        print(f"{key}: BLOCKED — replay senza cattura")
        return 2
    recorded = folder / "shot.png"
    pixel = pixel_diff.diff(recorded, shot)
    report = {
        "schema": "money-p0.3/replay-v1",
        "key": key,
        "checked_at": now(),
        "recorded": str(recorded),
        "replay": str(shot),
        "pixel": pixel,
        "tree": tree,
    }
    write_json(RUNS / f"{safe_key(key)}-replay.json", report)
    print(
        f"{key}: replay pixel {pixel['percent']:.3f}% "
        f"({pixel['differing']}/{pixel['total']})"
    )
    return 0 if not pixel["note"] and pixel["percent"] <= THRESHOLD else 1


def list_records() -> int:
    index = read_json(INDEX) if INDEX.is_file() else {}
    print(
        f"{index.get('total', 0)} firme | catturate {index.get('captured', 0)} | "
        f"bloccate {index.get('blocked', 0)} | "
        f"irraggiungibili {index.get('unreachable', 0)}"
    )
    for entry in index.get("entries", []):
        if entry.get("captured"):
            print(f"  {entry['key']}  {entry.get('shot')}")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--check", action="store_true", help="verifica le 527 registrazioni")
    parser.add_argument("--allow-blocked", action="store_true",
                        help="accetta le firme attive bloccate nel controllo")
    parser.add_argument("--signature", help="chiave della firma, es. mnyob99:130")
    parser.add_argument("--replica-shot", type=Path)
    parser.add_argument("--replica-tree", type=Path)
    parser.add_argument("--replica-state", type=Path)
    parser.add_argument("--threshold", type=float, default=THRESHOLD)
    parser.add_argument("--replay", action="store_true",
                        help="ripete i passi sull'originale")
    parser.add_argument("--list", action="store_true")
    args = parser.parse_args()

    if args.check:
        return check(args.allow_blocked)
    if args.list:
        return list_records()
    if not args.signature:
        parser.print_help()
        return 2
    if args.replay:
        return replay(args.signature)
    return compare(
        args.signature,
        args.replica_shot,
        args.replica_tree,
        args.replica_state,
        args.threshold,
    )


if __name__ == "__main__":
    raise SystemExit(main())
