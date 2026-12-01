# -*- coding: utf-8 -*-
"""calculation_ledger.py — ledger dei calcoli: chi è provato e chi no.

Perché esiste: la matrice delle funzioni (`FUNZIONI_1_1.md`) conta le funzioni
pcode accettate, non i numeri che l'utente vede. Questo ledger misura l'altra
cosa: per ogni calcolo del prodotto dichiara

- se esiste una **prova** in `proofs/calcoli/` con `equal: true`,
- se la funzione ha un **call site** reale in `src/` fuori da `src/translated`,
- e quindi se la voce è `provata+collegata`, `provata solo funzione` o
  `non_dimostrata`.

Nessun numero è scritto a mano: tutto viene letto dal registro
`tools/calcoli_registry.json`, dalle prove e dal codice.

Uso:
    python tools/calculation_ledger.py           scrive CALCOLI_1_1.md e .json
    python tools/calculation_ledger.py --check   esce 1 se una voce dichiarata
                                                 provata non lo è
"""
from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
REGISTRY = ROOT / "tools" / "calcoli_registry.json"
PROOFS = ROOT / "proofs" / "calcoli"
SRC = ROOT / "src"
REPORT_MD = ROOT / "CALCOLI_1_1.md"
REPORT_JSON = ROOT / "CALCOLI_1_1.json"

PROVEN = "provata+collegata"
FUNCTION_ONLY = "provata solo funzione"
UNDEMONSTRATED = "non_dimostrata"

# Il generatore delle prove chiama le funzioni per produrle: non è un call site
# del prodotto.
PROBE_FILES = {"src/bin/calcoli_prove.rs"}


def call_sites(symbol: str) -> list[str]:
    """Righe di `src/` che chiamano `symbol`, fuori da `src/translated/`.

    La definizione (`fn nome(`) non conta: un calcolo collegato è un calcolo
    che qualcuno usa, non uno che esiste soltanto.
    """
    name = symbol.split("::")[-1]
    call = re.compile(rf"\b{re.escape(name)}\s*\(")
    definition = re.compile(rf"\bfn\s+{re.escape(name)}\b")
    found: list[str] = []
    for path in sorted(SRC.rglob("*.rs")):
        rel = path.relative_to(ROOT).as_posix()
        if rel.startswith("src/translated/") or rel in PROBE_FILES:
            continue
        try:
            lines = path.read_text(encoding="utf-8", errors="replace").splitlines()
        except OSError:
            continue
        for number, line in enumerate(lines, 1):
            if call.search(line) and not definition.search(line):
                found.append(f"{rel}:{number}")
    return found


def load_proof(relative: str | None) -> dict | None:
    if not relative:
        return None
    path = ROOT / relative
    if not path.is_file():
        return None
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return None


def evaluate(entry: dict) -> dict:
    """Stato misurato di una voce: prova, call site, esito."""
    proof = load_proof(entry.get("prova"))
    sites = call_sites(entry["simbolo"])
    if proof is None:
        status = UNDEMONSTRATED
        reason = "prova assente" if entry.get("prova") else "nessuna prova registrata"
    elif not proof.get("equal"):
        status = UNDEMONSTRATED
        reason = (
            "la prova discorda: atteso {a}, ottenuto {o}".format(
                a=proof.get("atteso"), o=proof.get("ottenuto")
            )
        )
    elif sites:
        status = PROVEN
        reason = "prova coerente e call site in " + ", ".join(sites[:3])
    else:
        status = FUNCTION_ONLY
        reason = "prova coerente ma nessun call site fuori da src/translated"
    return {
        "id": entry["id"],
        "area": entry["area"],
        "simbolo": entry["simbolo"],
        "stato": status,
        "stato_atteso": entry.get("stato_atteso", UNDEMONSTRATED),
        "motivo": reason,
        "prova": entry.get("prova"),
        "fonte": (proof or {}).get("fonte", ""),
        "atteso": (proof or {}).get("atteso"),
        "ottenuto": (proof or {}).get("ottenuto"),
        "call_sites": sites[:5],
        "nota": entry.get("nota", ""),
    }


def render(rows: list[dict], totals: dict) -> str:
    def cell(value) -> str:
        return "—" if value is None else str(value)

    out = [
        "# Calcoli 1:1 — ledger delle prove",
        "",
        "> Generato da `tools/calculation_ledger.py`. Non si modifica a mano:",
        "> lo stato viene dalle prove in `proofs/calcoli/`, dai call site in `src/`",
        "> e dal registro `tools/calcoli_registry.json`.",
        "",
        "## Sintesi",
        "",
        "| Misura | Valore |",
        "|---|---:|",
        f"| Calcoli registrati | {totals['totale']} |",
        f"| **Provati e collegati** | **{totals[PROVEN]}** |",
        f"| Provati ma senza call site | {totals[FUNCTION_ONLY]} |",
        f"| Non dimostrati | {totals[UNDEMONSTRATED]} |",
        f"| Prove discordanti | {totals['discordanti']} |",
        "",
        "Un calcolo conta come fatto solo se la prova esiste, è coerente e la",
        "funzione è chiamata dal prodotto. Tutto il resto è cantiere dichiarato.",
        "",
        "## Per area",
        "",
        "| Area | Provati | Non dimostrati |",
        "|---|---:|---:|",
    ]
    for area in sorted({row["area"] for row in rows}):
        proven = sum(1 for r in rows if r["area"] == area and r["stato"] == PROVEN)
        missing = sum(1 for r in rows if r["area"] == area and r["stato"] != PROVEN)
        out.append(f"| {area} | {proven} | {missing} |")
    out += [
        "",
        "## Calcoli",
        "",
        "| Calcolo | Area | Simbolo | Prova | Atteso | Ottenuto | Stato |",
        "|---|---|---|---|---:|---:|---|",
    ]
    for row in rows:
        out.append(
            "| `{id}` | {area} | `{simbolo}` | {prova} | {atteso} | {ottenuto} | {stato} |".format(
                id=row["id"],
                area=row["area"],
                simbolo=row["simbolo"],
                prova="sì" if row["prova"] and row["atteso"] is not None else "—",
                atteso=cell(row["atteso"]),
                ottenuto=cell(row["ottenuto"]),
                stato=row["stato"],
            )
        )
    out += ["", "## Dettaglio e motivi", ""]
    for row in rows:
        out.append(f"### `{row['id']}` — {row['stato']}")
        out.append("")
        out.append(f"- Simbolo: `{row['simbolo']}`")
        out.append(f"- Esito: {row['motivo']}")
        if row["fonte"]:
            out.append(f"- Fonte originale: {row['fonte']}")
        if row["call_sites"]:
            out.append("- Call site: " + ", ".join(f"`{s}`" for s in row["call_sites"]))
        if row["nota"]:
            out.append(f"- Nota: {row['nota']}")
        out.append("")
    return "\n".join(out) + "\n"


def main() -> int:
    parser = argparse.ArgumentParser(description="Ledger dei calcoli provati")
    parser.add_argument(
        "--check",
        action="store_true",
        help="esce 1 se una voce dichiarata provata non ha prova coerente o call site",
    )
    args = parser.parse_args()

    if not REGISTRY.is_file():
        print(f"registro assente: {REGISTRY}", file=sys.stderr)
        return 2
    registry = json.loads(REGISTRY.read_text(encoding="utf-8"))
    rows = [evaluate(entry) for entry in registry["calcoli"]]
    totals = {
        "totale": len(rows),
        PROVEN: sum(1 for r in rows if r["stato"] == PROVEN),
        FUNCTION_ONLY: sum(1 for r in rows if r["stato"] == FUNCTION_ONLY),
        UNDEMONSTRATED: sum(1 for r in rows if r["stato"] == UNDEMONSTRATED),
        "discordanti": sum(1 for r in rows if r["stato"] == UNDEMONSTRATED and r["prova"]),
    }

    REPORT_MD.write_text(render(rows, totals), encoding="utf-8")
    REPORT_JSON.write_text(
        json.dumps(
            {
                "regola_prova": registry.get("regola_prova", ""),
                "totali": totals,
                "calcoli": rows,
            },
            indent=2,
            ensure_ascii=False,
        )
        + "\n",
        encoding="utf-8",
    )

    print(
        "calcoli: {t} · provati+collegati {p} · solo funzione {f} · non dimostrati {u}".format(
            t=totals["totale"],
            p=totals[PROVEN],
            f=totals[FUNCTION_ONLY],
            u=totals[UNDEMONSTRATED],
        )
    )

    if not args.check:
        return 0

    problems: list[str] = []
    for row in rows:
        expected = row["stato_atteso"]
        if expected == PROVEN and row["stato"] != PROVEN:
            problems.append(f"{row['id']}: dichiarato provato, misurato {row['stato']} ({row['motivo']})")
        if expected == UNDEMONSTRATED and row["stato"] == PROVEN:
            # Non è un errore bloccante, ma il registro va allineato.
            print(f"nota: {row['id']} è provato ma il registro lo dava per non dimostrato")
        if row["prova"] and row["atteso"] is None:
            problems.append(f"{row['id']}: prova dichiarata ma il file non esiste o non si legge")
        if row["prova"] and row["atteso"] == row["ottenuto"] and row["stato"] == UNDEMONSTRATED:
            problems.append(f"{row['id']}: prova coerente ma stato non dimostrato")
    if problems:
        print("\nproblemi:", file=sys.stderr)
        for problem in problems:
            print(f"  - {problem}", file=sys.stderr)
        return 1
    print("cancello calcoli: verde")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
