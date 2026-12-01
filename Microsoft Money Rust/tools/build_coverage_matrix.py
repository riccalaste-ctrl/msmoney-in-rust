# -*- coding: utf-8 -*-
"""build_coverage_matrix.py — matrice di copertura della replica.

Risponde a una domanda sola, con numeri presi dai file e non da stime:

    quante finestre/dialoghi e quanti calcoli ha l'originale secondo il
    manifest, e quanti sono coperti dalla replica.

Fonti (nessuna inventata qui dentro):

* ``assets/windows.json``   — 238 finestre ricavate dai RT_DIALOG dei binari
  (``tools/build_window_manifest.py``), con le loro varianti per modulo/id;
* ``assets/dialogs.json``   — i 676 template RT_DIALOG da cui le finestre
  nascono;
* ``tools/calcoli_registry.json`` — i calcoli tracciati e il loro stato;
* ``src/ui/shell/**/*.rs``  — quali id di finestra la replica **tratta**
  davvero, cioe' quali compaiono in un elenco ``*_IDS`` o in una chiamata
  ``TemplateOpen(<id>)``.

Criterio di copertura (uno solo, dichiarato anche nel JSON):

* **cablata**   — tutti gli id della finestra compaiono nel codice: la
  finestra ha una strada di apertura/handling propria;
* **parziale**  — solo una parte degli id compare;
* **solo disegno** — nessun id compare: la finestra si puo' aprire col motore
  a template (i RT_DIALOG sono in ``assets/``) ma non ha logica dedicata.

I calcoli si contano sul registro: ``provata+collegata`` e' coperto,
``non_dimostrata`` no. Il totale e' quello dichiarato dal registro stesso.

Uso:
    python tools/build_coverage_matrix.py            # stampa e scrive il JSON
    python tools/build_coverage_matrix.py --check    # esce 1 se il JSON e' vecchio
"""
from __future__ import annotations

import json
import re
import sys
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
WINDOWS = ROOT / "assets" / "windows.json"
DIALOGS = ROOT / "assets" / "dialogs.json"
CALCOLI = ROOT / "tools" / "calcoli_registry.json"
SHELL = ROOT / "src" / "ui" / "shell"
OUT = ROOT / "MATRICE_COPERTURA.json"

# Un id di finestra e' un numero fra 100 e 99999: sotto i 100 sono i comandi
# dei menu (101, 102, ...), sopra sono indirizzi e costanti.
ID_MIN, ID_MAX = 100, 99999

# L'array puo' essere dichiarato `const X_IDS: [i64; 57] = [...]`: si prende
# il contenuto **dopo** l'uguale, non il tipo fra parentesi quadre.
ARRAY_IDS = re.compile(r"[A-Z0-9_]+_IDS\s*:\s*\[[^\]]*\]\s*=\s*\[([^\]]*)\]", re.S)
TEMPLATE_OPEN = re.compile(r"TemplateOpen\(\s*(\d+)\s*\)")
MATCHES_ID = re.compile(r"matches!\(\s*(?:id|self\.id)\s*,\s*([0-9][0-9\s|]*)\)")
# La shell tratta gli id anche con `if id == 12376 {` e con i rami di un
# `match id { 12376 => ... }`: senza queste due forme la matrice conterebbe
# solo le finestre aperte da un TemplateOpen esplicito.
UGUAGLIANZA = re.compile(r"id\s*==\s*(\d+)")
RAMO_MATCH = re.compile(r"^\s*(\d{2,5})\s*(?:\|\s*\d+\s*)*=>", re.M)
COSTANTE_ID = re.compile(r"const\s+[A-Z0-9_]+_ID\s*:\s*i(?:32|64)\s*=\s*(\d+)")


def ids_trattati() -> tuple[dict[int, list[str]], dict[int, list[str]]]:
    """Gli id che la shell tratta, in due insiemi.

    **certi** — compaiono in un elenco ``*_IDS`` (che la shell interroga con
    ``contains(&id)``), in un ``TemplateOpen(<id>)`` o in un ``matches!(id, ...)``:
    sono costruzioni che non possono riferirsi a un altro numero.

    **possibili** — in piu', compaiono in un confronto ``id == N`` o in un ramo
    numerico di un ``match``: quasi sempre sono id di finestra, ma la stessa
    forma si usa anche per altri codici, quindi allargano il conto senza
    dimostrarlo.
    """
    certi: dict[int, list[str]] = {}
    possibili: dict[int, list[str]] = {}

    def annota(valore: int, dove: str, certo: bool) -> None:
        if not (ID_MIN <= valore <= ID_MAX):
            return
        if certo:
            certi.setdefault(valore, []).append(dove)
        else:
            possibili.setdefault(valore, []).append(dove)

    for path in sorted(SHELL.rglob("*.rs")):
        testo = path.read_text(encoding="utf-8", errors="replace")
        rel = path.relative_to(ROOT).as_posix()
        for blocco in ARRAY_IDS.findall(testo):
            for numero in re.findall(r"\b(\d+)\b", blocco):
                annota(int(numero), rel, True)
        for blocco in re.findall(r"[A-Z0-9_]+_IDS\s*=\s*&?\[([^\]]*)\]", testo, re.S):
            for numero in re.findall(r"\b(\d+)\b", blocco):
                annota(int(numero), rel, True)
        for numero in TEMPLATE_OPEN.findall(testo):
            annota(int(numero), rel, True)
        for lista in MATCHES_ID.findall(testo):
            for numero in re.findall(r"\d+", lista):
                annota(int(numero), rel, True)
        for numero in COSTANTE_ID.findall(testo):
            annota(int(numero), rel, True)
        for numero in UGUAGLIANZA.findall(testo):
            annota(int(numero), rel, False)
        for numero in RAMO_MATCH.findall(testo):
            annota(int(numero), rel, False)
    return certi, possibili


def finestre() -> dict:
    dati = json.loads(WINDOWS.read_text(encoding="utf-8"))
    certi, possibili = ids_trattati()

    voci = []
    for finestra in dati["windows"]:
        varianti = [v["id"] for v in finestra["variants"]]
        coperte = [i for i in varianti if i in certi or i in possibili]
        certe = [i for i in varianti if i in certi]
        # Una finestra e' coperta quando la shell ne tratta almeno una
        # variante: le varianti sono la stessa finestra in moduli diversi
        # (mnyob99, planui, mnyui...), non finestre distinte. «certa» quando
        # l'id viene da un elenco o da un'apertura esplicita, «possibile»
        # quando solo da un confronto o da un ramo di match.
        if certe:
            stato = "certa"
        elif coperte:
            stato = "possibile"
        else:
            stato = "assente"
        voci.append(
            {
                "titolo": finestra["title"],
                "chiave": finestra["key"],
                "ruolo": finestra["role"],
                "priorita": finestra["priority"],
                "varianti": varianti,
                "varianti_coperte": coperte,
                "varianti_certe": certe,
                "controlli": finestra["controls"],
                "stato": stato,
            }
        )

    def conta(stato: str) -> int:
        return sum(1 for v in voci if v["stato"] == stato)

    per_ruolo = {}
    for ruolo in ("dialog", "wizard"):
        gruppo = [v for v in voci if v["ruolo"] == ruolo]
        per_ruolo[ruolo] = {
            "totale": len(gruppo),
            "certa": sum(1 for v in gruppo if v["stato"] == "certa"),
            "possibile": sum(1 for v in gruppo if v["stato"] == "possibile"),
            "assente": sum(1 for v in gruppo if v["stato"] == "assente"),
            "varianti": sum(len(v["varianti"]) for v in gruppo),
            "varianti_certe": sum(len(v["varianti_certe"]) for v in gruppo),
        }

    totale = len(voci)
    certe = conta("certa")
    possibili = conta("possibile")
    varianti = sum(len(v["varianti"]) for v in voci)
    varianti_certe = sum(len(v["varianti_certe"]) for v in voci)
    return {
        "totale": totale,
        "titoli": dati.get("title_count"),
        "dialoghi": per_ruolo["dialog"],
        "wizard": per_ruolo["wizard"],
        "certa": certe,
        "possibile": possibili,
        "assente": conta("assente"),
        "varianti": varianti,
        "varianti_certe": varianti_certe,
        "percentuale_certa": round(100.0 * certe / totale, 1) if totale else 0.0,
        "percentuale_massima": round(100.0 * (certe + possibili) / totale, 1) if totale else 0.0,
        "percentuale_varianti_certe": round(100.0 * varianti_certe / varianti, 1) if varianti else 0.0,
        "voci": voci,
    }


def calcoli() -> dict:
    dati = json.loads(CALCOLI.read_text(encoding="utf-8"))
    voci = dati["calcoli"]
    provate = [v for v in voci if v.get("stato_atteso") == "provata+collegata"]
    non = [v for v in voci if v.get("stato_atteso") != "provata+collegata"]
    return {
        "totale": len(voci),
        "provate": len(provate),
        "non_dimostrate": len(non),
        "percentuale_provate": round(100.0 * len(provate) / len(voci), 1) if voci else 0.0,
        "elenco_provate": [v["id"] for v in provate],
        "elenco_non_dimostrate": [v["id"] for v in non],
    }


def template() -> dict:
    dati = json.loads(DIALOGS.read_text(encoding="utf-8"))
    voci = dati["templates"]
    moduli: dict[str, int] = {}
    for v in voci:
        moduli[v["module"]] = moduli.get(v["module"], 0) + 1
    return {"totale": len(voci), "per_modulo": dict(sorted(moduli.items()))}


def matrice() -> dict:
    f = finestre()
    c = calcoli()
    t = template()
    return {
        "generato": datetime.now(timezone.utc).isoformat(timespec="seconds"),
        "criterio": (
            "Una finestra e' «certa» quando almeno uno degli id delle sue varianti compare in "
            "un elenco *_IDS interrogato con contains(&id), in un TemplateOpen(<id>) o in un "
            "matches!(id, ...): costruzioni che non possono riferirsi a un altro numero. "
            "E' «possibile» quando compare solo in un confronto id == N o in un ramo numerico "
            "di un match: quasi sempre sono id di finestra, ma la forma si usa anche per altri "
            "codici, quindi non dimostra nulla. E' «assente» quando nessun id compare: il "
            "RT_DIALOG e' in assets/, quindi la finestra si puo' mostrare col motore a "
            "template, ma senza logica dedicata. Le varianti sono la stessa finestra in "
            "moduli diversi (mnyob99, planui, mnyui...). "
            "Un calcolo e' coperto quando il registro lo dichiara «provata+collegata»."
        ),
        "finestre": {k: v for k, v in f.items() if k != "voci"},
        "dialoghi_template": t,
        "calcoli": c,
        "finestre_elenco": f["voci"],
    }


def riassunto(m: dict) -> str:
    f, c, t = m["finestre"], m["calcoli"], m["dialoghi_template"]
    righe = [
        f"finestre originali: {f['totale']} ({f['dialoghi']['totale']} dialoghi, {f['wizard']['totale']} wizard), "
        f"da {t['totale']} template RT_DIALOG",
        f"  certe:          {f['certa']:3d}  ({f['percentuale_certa']}%)",
        f"  possibili:      {f['possibile']:3d}",
        f"  assenti:        {f['assente']:3d}  (massimo teorico {f['percentuale_massima']}%)",
        f"  varianti con id certo: {f['varianti_certe']}/{f['varianti']} ({f['percentuale_varianti_certe']}%)",
        f"calcoli tracciati: {c['totale']} — provati {c['provate']} ({c['percentuale_provate']}%), "
        f"non dimostrati {c['non_dimostrate']}",
    ]
    return "\n".join(righe)


def main() -> int:
    m = matrice()
    testo = json.dumps(m, ensure_ascii=False, indent=1)
    if "--check" in sys.argv:
        if not OUT.is_file():
            print(f"manca {OUT.name}: esegui senza --check")
            return 1
        # Il campo `generato` cambia a ogni esecuzione: non dice se la
        # matrice e' vecchia, quindi non entra nel confronto.
        def senza_data(blob: str) -> dict:
            dati = json.loads(blob)
            dati.pop("generato", None)
            return dati

        if senza_data(OUT.read_text(encoding="utf-8")) != senza_data(testo):
            print(f"{OUT.name} non aggiornato: riesegui senza --check")
            return 1
        print(f"{OUT.name} coerente con le fonti")
        return 0
    OUT.write_text(testo, encoding="utf-8")
    print(riassunto(m))
    print(f"-> {OUT.name}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
