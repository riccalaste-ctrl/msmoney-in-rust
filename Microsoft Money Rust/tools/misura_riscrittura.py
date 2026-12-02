# -*- coding: utf-8 -*-
"""misura_riscrittura.py — cosa Money riscrive in un archivio, misurato.

Apre una copia del consegnabile, la chiude con il backup rifiutato e confronta
**tutte** le tabelle prima/dopo per chiave. Per ogni tabella elenca i campi
cambiati, quante righe toccano e un esempio prima -> dopo. Scrive il risultato
in `MISURA_RISCRITTURA.md`.

Uso:
    python tools/misura_riscrittura.py [--file FILE] [--report FILE]
                                       [--tieni-copia]

Il file originale non viene mai toccato: si lavora su una copia temporanea.
Money non deve essere gia' aperto.
"""

from __future__ import annotations

import argparse
import ctypes
import hashlib
import json
import re
import shutil
import subprocess
import sys
import tempfile
import time
from collections import defaultdict
from ctypes import wintypes as wt
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8", errors="replace")
sys.stderr.reconfigure(encoding="utf-8", errors="replace")

RADICE = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(RADICE / "tools"))

import leggi_area  # noqa: E402
import nav  # noqa: E402

CONSEGNABILE = RADICE / "dataset" / "mny" / "dataset_conto.mny"
REPORT = RADICE / "MISURA_RISCRITTURA.md"

U = ctypes.windll.user32
U.FindWindowW.argtypes = [ctypes.c_wchar_p, ctypes.c_wchar_p]
U.FindWindowW.restype = wt.HWND
U.PostMessageW.argtypes = [wt.HWND, wt.UINT, wt.WPARAM, wt.LPARAM]
U.PostMessageW.restype = wt.BOOL


def binario(nome: str) -> Path:
    for suffisso in (".exe", ""):
        percorso = RADICE / "target" / "debug" / (nome + suffisso)
        if percorso.exists():
            return percorso
    raise SystemExit(f"manca target/debug/{nome}: cargo build --bin {nome}")


def esegui(comando: list[str], timeout: int = 300) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        comando,
        cwd=str(RADICE),
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
        timeout=timeout,
    )


def sha256(percorso: Path) -> str:
    return hashlib.sha256(percorso.read_bytes()).hexdigest()


def dump(percorso: Path) -> dict[str, list[dict[str, str]]]:
    """Tutte le tabelle del file, con i valori come li stampa il lettore."""
    esito = esegui([str(binario("mny_dump")), str(percorso), "--tutte"], timeout=180)
    if esito.returncode != 0 or not esito.stdout.strip():
        raise SystemExit(f"mny_dump --tutte ha fallito: {esito.stderr.strip()[:300]}")
    return json.loads(esito.stdout)


def apri(copia: Path) -> tuple[str, int]:
    exe = leggi_area.eseguibile()
    avvio = esegui(
        [
            exe,
            "launch",
            str(leggi_area.golden.EXE_DIR / "msmoney.exe"),
            "--arg",
            str(copia),
            "--no-attach",
            "--timeout",
            "90000",
        ],
        timeout=120,
    )
    try:
        lancio = json.loads(avvio.stdout or "{}")
    except ValueError:
        lancio = {}
    if not lancio.get("ok"):
        errore = (lancio.get("error") or {}).get("message") or avvio.stdout[-300:] or avvio.stderr[-300:]
        raise SystemExit(f"lancio fallito: {errore}")

    fine = time.time() + 90
    while time.time() < fine:
        h = U.FindWindowW("MSMoney Frame", None)
        if h:
            U.PostMessageW(h, 0x0112, 0xF120, 0)  # SC_RESTORE, senza prendere il fuoco
            try:
                finestra_id, _, _ = leggi_area.finestra(exe, copia.stem)
                return finestra_id, h
            except SystemExit:
                pass
        time.sleep(2)
    raise SystemExit("Money non ha aperto la copia in 90 secondi")


def chiudi(h: int) -> bool:
    """Chiusura normale: WM_CLOSE e backup rifiutato."""
    U.PostMessageW(h, 0x0010, 0, 0)
    fine = time.time() + 60
    while time.time() < fine:
        dlg = U.FindWindowW(None, "Esegui backup")
        if dlg:
            pulsante = nav.find_child(dlg, "", "Non eseguire")
            if pulsante:
                nav.press(pulsante, 1.0)
        if not U.FindWindowW("MSMoney Frame", None):
            return True
        time.sleep(1)
    return False


def senza_tipo(valore: str) -> str:
    """`Int(12)` -> `12`, `Text("x")` -> `"x"`; `Null` resta com'e'."""
    trovato = re.match(r"^(?:Int|Float|Date|Text)\((.*)\)$", valore, re.S)
    return trovato.group(1) if trovato else valore


def breve(valore: str, limite: int = 70) -> str:
    testo = senza_tipo(valore).replace("\r", " ").replace("\n", " ").strip()
    return testo if len(testo) <= limite else testo[: limite - 1] + "…"


def chiave_della_tabella(tabella: str, righe: list[dict[str, str]]) -> str | None:
    colonne: set[str] = set()
    for riga in righe:
        colonne.update(riga)
    for colonna in colonne:
        if colonna.lower() == tabella.lower():
            return colonna
    if "szId" in colonne:
        return "szId"
    return None


def identifica(righe: list[dict[str, str]], chiave: str | None) -> dict[str, dict[str, str]]:
    """Riga -> identita' stabile. Le chiavi ripetute prendono un ordinale."""
    viste: dict[str, int] = defaultdict(int)
    indice: dict[str, dict[str, str]] = {}
    for numero, riga in enumerate(righe, 1):
        if chiave and riga.get(chiave) not in (None, "Null"):
            base = breve(riga[chiave], 40)
        else:
            base = f"riga {numero}"
        volte = viste[base]
        viste[base] += 1
        indice[base if volte == 0 else f"{base} #{volte + 1}"] = riga
    return indice


def confronta(
    prima: dict[str, list[dict[str, str]]], dopo: dict[str, list[dict[str, str]]]
) -> dict[str, dict[str, object]]:
    dettagli: dict[str, dict[str, object]] = {}
    for tabella in sorted(set(prima) | set(dopo)):
        righe_prima = prima.get(tabella, [])
        righe_dopo = dopo.get(tabella, [])
        chiave = chiave_della_tabella(tabella, righe_prima + righe_dopo)
        a = identifica(righe_prima, chiave)
        b = identifica(righe_dopo, chiave)
        aggiunte = sorted(set(b) - set(a))
        rimosse = sorted(set(a) - set(b))
        campi: dict[str, dict[str, object]] = {}
        for ident in sorted(set(a) & set(b)):
            riga_a, riga_b = a[ident], b[ident]
            for campo in set(riga_a) | set(riga_b):
                prima_valore = riga_a.get(campo, "<assente>")
                dopo_valore = riga_b.get(campo, "<assente>")
                if prima_valore == dopo_valore:
                    continue
                voce = campi.setdefault(campo, {"righe": 0, "esempi": []})
                voce["righe"] += 1
                if len(voce["esempi"]) < 2:  # type: ignore[index]
                    voce["esempi"].append(f"{ident}: {breve(prima_valore)} → {breve(dopo_valore)}")  # type: ignore[index]
        if aggiunte or rimosse or campi:
            dettagli[tabella] = {
                "chiave": chiave,
                "prima": len(righe_prima),
                "dopo": len(righe_dopo),
                "aggiunte": aggiunte,
                "rimosse": rimosse,
                "campi": campi,
            }
    return dettagli


def contatore(percorso: Path) -> tuple[int, int]:
    """I due byte di pagina 0 che dicono se l'ultima sessione e' chiusa."""
    dati = percorso.read_bytes()[:3588]
    return dati[3586], dati[3587]


def markdown(
    file_scelto: Path,
    copia: Path,
    sha_prima: str,
    sha_dopo: str,
    byte_prima: int,
    byte_dopo: int,
    contatore_prima: tuple[int, int],
    contatore_dopo: tuple[int, int],
    prima: dict[str, list[dict[str, str]]],
    dettagli: dict[str, dict[str, object]],
    tabelle: int,
) -> str:
    celle = sum(
        int(voce["righe"])  # type: ignore[arg-type]
        for dettaglio in dettagli.values()
        for voce in dettaglio["campi"].values()  # type: ignore[union-attr]
    )
    aggiunte = sum(len(d["aggiunte"]) for d in dettagli.values())  # type: ignore[arg-type]
    rimosse = sum(len(d["rimosse"]) for d in dettagli.values())  # type: ignore[arg-type]

    righe = [
        "# Cosa riscrive Money",
        "",
        f"Misura su `{file_scelto.name}`: copia aperta e chiusa con il backup rifiutato.",
        "",
        f"- prima: `{sha_prima}` ({byte_prima} byte)",
        f"- dopo: `{sha_dopo}` ({byte_dopo} byte)",
        f"- tabelle: {tabelle} · con differenze: {len(dettagli)}",
        f"- righe aggiunte: {aggiunte} · rimosse: {rimosse}",
        f"- celle cambiate: {celle}",
        f"- dimensione: {byte_prima} → {byte_dopo} byte",
        f"- contatore di sessione (3586-3587): "
        f"0x{contatore_prima[0]:02X}{contatore_prima[1]:02X} → "
        f"0x{contatore_dopo[0]:02X}{contatore_dopo[1]:02X}",
        "",
        "## I campi che interessano",
        "",
        "| tabella | righe | celle cambiate |",
        "|---|---:|---:|",
    ]
    for tabella, campo in (("hstep", None), ("hpmt", None), ("hacct_2", "cstmt")):
        righe_tabella = prima.get(tabella, [])
        if campo:
            righe_tabella = [r for r in righe_tabella if campo in r]
        campi = dettagli.get(tabella, {}).get("campi", {})  # type: ignore[union-attr]
        cambiate = (
            int(campi.get(campo, {}).get("righe", 0))  # type: ignore[union-attr]
            if campo
            else sum(int(v["righe"]) for v in campi.values())  # type: ignore[union-attr]
        )
        nota = " (tabella vuota)" if not righe_tabella else ""
        righe.append(
            f"| {tabella}{'.' + campo if campo else ''} | {len(righe_tabella)}{nota} | {cambiate} |"
        )
    righe_fupdated = sum(
        1
        for righe_t in prima.values()
        for r in righe_t
        if r.get("fUpdated") not in (None, "Null")
    )
    cambiate_fupdated = sum(
        int(d["campi"]["fUpdated"]["righe"])  # type: ignore[index]
        for d in dettagli.values()
        if "fUpdated" in d["campi"]  # type: ignore[operator]
    )
    righe.append(f"| fUpdated (tutte) | {righe_fupdated} | {cambiate_fupdated} |")
    righe += [
        "",
        "## Sintesi per tabella",
        "",
        "| tabella | righe prima | righe dopo | + | − | campi cambiati |",
        "|---|---:|---:|---:|---:|---:|",
    ]
    for tabella, dettaglio in sorted(
        dettagli.items(),
        key=lambda voce: (
            -sum(int(v["righe"]) for v in voce[1]["campi"].values()),  # type: ignore[union-attr]
            voce[0],
        ),
    ):
        righe.append(
            f"| {tabella} | {dettaglio['prima']} | {dettaglio['dopo']} | "
            f"{len(dettaglio['aggiunte'])} | {len(dettaglio['rimosse'])} | {len(dettaglio['campi'])} |"
        )

    righe += ["", "## Campi cambiati", ""]
    for tabella, dettaglio in dettagli.items():
        righe.append(
            f"### {tabella} — {dettaglio['prima']} → {dettaglio['dopo']} righe"
            f" (+{len(dettaglio['aggiunte'])} / −{len(dettaglio['rimosse'])})"
        )
        righe.append("")
        if dettaglio["aggiunte"]:
            righe.append(
                "Righe aggiunte: "
                + ", ".join(str(x) for x in dettaglio["aggiunte"][:8])
                + (" …" if len(dettaglio["aggiunte"]) > 8 else "")
            )
        if dettaglio["rimosse"]:
            righe.append(
                "Righe rimosse: "
                + ", ".join(str(x) for x in dettaglio["rimosse"][:8])
                + (" …" if len(dettaglio["rimosse"]) > 8 else "")
            )
        campi = dettaglio["campi"]
        if campi:
            righe += ["", "| campo | righe cambiate | esempio |", "|---|---:|---|"]
            for campo, voce in sorted(
                campi.items(), key=lambda v: (-int(v[1]["righe"]), v[0])  # type: ignore[index]
            ):
                esempio = str(voce["esempi"][0]) if voce["esempi"] else ""  # type: ignore[index]
                righe.append(f"| `{campo}` | {voce['righe']} | {esempio} |")
        righe.append("")

    righe += [
        "## Come leggerlo",
        "",
        "Le righe sono accoppiate per la colonna chiave della tabella (il nome della",
        "tabella stessa, altrimenti `szId`); senza chiave si usa il numero di riga.",
        "I valori sono quelli decodificati dal nostro lettore, non i byte grezzi.",
        "",
    ]
    return "\n".join(righe)


def main() -> int:
    argomenti = argparse.ArgumentParser()
    argomenti.add_argument("--file", default=str(CONSEGNABILE))
    argomenti.add_argument("--report", default=str(REPORT))
    argomenti.add_argument("--tieni-copia", action="store_true")
    opzioni = argomenti.parse_args()

    file_scelto = Path(opzioni.file).resolve()
    if not file_scelto.is_file():
        print(f"manca {file_scelto}")
        return 2
    if U.FindWindowW("MSMoney Frame", None):
        print("Money e' gia' aperto: chiuderlo prima di misurare")
        return 2

    cartella = Path(tempfile.mkdtemp(prefix="money_misura_"))
    copia = cartella / file_scelto.name
    shutil.copy2(file_scelto, copia)
    try:
        print(f"copia: {copia}")
        sha_prima = sha256(copia)
        byte_prima = copia.stat().st_size
        contatore_prima = contatore(copia)
        prima = dump(copia)

        print("apertura e chiusura con backup rifiutato…")
        _, h = apri(copia)
        time.sleep(10)  # lascia finire il caricamento della pagina iniziale
        if not chiudi(h):
            raise SystemExit("Money non si e' chiuso in 60 secondi")
        time.sleep(4)

        sha_dopo = sha256(copia)
        byte_dopo = copia.stat().st_size
        contatore_dopo = contatore(copia)
        dopo = dump(copia)
        dettagli = confronta(prima, dopo)

        testo = markdown(
            file_scelto,
            copia,
            sha_prima,
            sha_dopo,
            byte_prima,
            byte_dopo,
            contatore_prima,
            contatore_dopo,
            prima,
            dettagli,
            len(set(prima) | set(dopo)),
        )
        report = Path(opzioni.report).resolve()
        report.write_text(testo, encoding="utf-8")

        celle = sum(
            int(voce["righe"])
            for dettaglio in dettagli.values()
            for voce in dettaglio["campi"].values()  # type: ignore[union-attr]
        )
        print(
            f"tabelle: {len(set(prima) | set(dopo))} · con differenze: {len(dettagli)}"
            f" · celle cambiate: {celle}"
            f" · righe +{sum(len(d['aggiunte']) for d in dettagli.values())}"
            f"/−{sum(len(d['rimosse']) for d in dettagli.values())}"
        )
        for tabella, dettaglio in sorted(
            dettagli.items(),
            key=lambda voce: -sum(int(v["righe"]) for v in voce[1]["campi"].values()),  # type: ignore[union-attr]
        ):
            campi = ", ".join(
                f"{campo} {voce['righe']}"  # type: ignore[index]
                for campo, voce in sorted(
                    dettaglio["campi"].items(),  # type: ignore[union-attr]
                    key=lambda v: (-int(v[1]["righe"]), v[0]),  # type: ignore[index]
                )[:4]
            )
            print(
                f"  {tabella}: {dettaglio['prima']}→{dettaglio['dopo']} righe"
                f" · {len(dettaglio['campi'])} campi"
                + (f" ({campi})" if campi else "")
            )
        print(f"report: {report}")
        return 0
    finally:
        if U.FindWindowW("MSMoney Frame", None):
            U.PostMessageW(U.FindWindowW("MSMoney Frame", None), 0x0010, 0, 0)
            time.sleep(3)
        if U.FindWindowW("MSMoney Frame", None):
            subprocess.run(["taskkill", "/IM", "msmoney.exe", "/F"], capture_output=True)
            time.sleep(2)
        if opzioni.tieni_copia:
            print(f"copia lasciata in {copia}")
        else:
            for percorso in (copia, copia.with_suffix(".lrd")):
                percorso.unlink(missing_ok=True)
            try:
                cartella.rmdir()
            except OSError:
                pass


if __name__ == "__main__":
    raise SystemExit(main())
