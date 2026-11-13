#!/usr/bin/env python3
"""Verifica il report di `--canon-diff` per la CI.

Il confronto sample -> SQLite ha due eccezioni note e documentate:
  * `splits`: l'archivio sample non contiene `htrn_5` (GAP-004);
  * `raw_tables`: la replica non conserva le tabelle Jet non modellate.

Tutto il resto deve essere `same`, `normalized` o `partial` senza campi
mancanti, extra o cambiati. Il codice di uscita del comando e' 2 quando ci sono
entita' bloccate/non coperte: e' ammesso solo se nome, stato e conteggi sono
esattamente quelli delle eccezioni sopra. Un'eccezione con `missing`, `extra`
o `changed` non e' piu' l'eccezione nota e fa fallire il gate: non puo'
assorbire nuove regressioni. Anche l'exit code deve essere coerente: 2 solo con
almeno un'eccezione ammessa, 0 solo senza.
"""

from __future__ import annotations

import json
import sys
from pathlib import Path

ACCEPTED = {
    "splits": {"blocked"},
    "raw_tables": {"not_covered"},
}
OK_STATUSES = {"same", "normalized", "partial"}


def main() -> int:
    if len(sys.argv) != 3:
        print("uso: canon_gate.py <canon-diff.json> <exit-code>", file=sys.stderr)
        return 2

    report_path = Path(sys.argv[1])
    try:
        exit_code = int(sys.argv[2])
    except ValueError:
        print(f"exit code non numerico: {sys.argv[2]!r}", file=sys.stderr)
        return 2

    try:
        report = json.loads(report_path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        print(f"report illeggibile: {exc}", file=sys.stderr)
        return 2

    if exit_code not in (0, 2):
        print(f"canon-diff terminato con exit code {exit_code}", file=sys.stderr)
        return 1

    entities = report.get("entities")
    if not isinstance(entities, dict) or not entities:
        print("report senza entita'", file=sys.stderr)
        return 1

    errors: list[str] = []
    accepted_exception = False
    for name, entity in sorted(entities.items()):
        if not isinstance(entity, dict):
            errors.append(f"{name}: voce non valida")
            continue

        missing = int(entity.get("missing", 0))
        extra = int(entity.get("extra", 0))
        changed = int(entity.get("changed", 0))
        status = str(entity.get("status", ""))
        gaps = entity.get("gaps", {})

        if status in ACCEPTED.get(name, set()):
            # L'eccezione copre solo lo stato noto con zero divergenze. Se una
            # regressione produce righe mancanti/extra/cambiate, il gate deve
            # fallire anche per `splits` e `raw_tables`.
            if missing or extra or changed:
                errors.append(
                    f"{name}: eccezione {status!r} con missing={missing} "
                    f"extra={extra} changed={changed} (gaps={gaps})"
                )
            else:
                accepted_exception = True
            continue
        if status not in OK_STATUSES:
            errors.append(f"{name}: stato {status!r} non accettato")
        elif missing or extra or changed:
            errors.append(
                f"{name}: missing={missing} extra={extra} changed={changed} (gaps={gaps})"
            )

    if exit_code == 2 and not accepted_exception:
        errors.append("exit 2 senza eccezioni ammesse")
    if exit_code == 0 and accepted_exception:
        errors.append("exit 0 con eccezioni ammesse")

    if errors:
        print("canon-diff: divergenze non accettate", file=sys.stderr)
        for error in errors:
            print(f"  - {error}", file=sys.stderr)
        return 1

    print(
        "canon-diff: OK; eccezioni ammesse: "
        + ", ".join(f"{name} ({next(iter(statuses))})" for name, statuses in ACCEPTED.items())
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
