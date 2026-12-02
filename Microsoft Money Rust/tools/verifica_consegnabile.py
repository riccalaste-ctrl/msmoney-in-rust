# -*- coding: utf-8 -*-
"""verifica_consegnabile.py — un comando solo per ricontrollare il consegnabile.

Fa, in ordine, quello che finora si rifaceva a mano dopo ogni modifica:

1. copia il consegnabile in una cartella temporanea (mai toccare l'originale);
2. apre Money sulla copia e aspetta la finestra giusta;
3. legge i sette saldi dall'albero di accessibilita' con
   `tools/leggi_area.py --saldi` (il vecchio `leggi_saldi.py` e' fuso li');
4. verifica che nessun conto mostri «Operazioni da leggere: N»;
5. apre le aree principali (Conti banca, Conti carta/prestito, Portafoglio)
   e controlla un marcatore per pagina;
6. chiude Money con la chiusura normale (backup rifiutato) e poi riapre la
   copia con `tools/avviso_apertura.py`: se risponde PULITO la chiusura e'
   stata pulita;
7. lancia la suite su `dataset/mny/dataset_nostro.mny`: `verifica_campi`,
   `coerenza.py`, `confronto_mny`, `mny_copertura` (>= 93%);
8. stampa un riepilogo ed esce con 1 se un controllo essenziale fallisce.

Uso:
    python tools/verifica_consegnabile.py [--file FILE] [--senza-suite]
                                          [--tieni-copia] [--attesa SECONDI]

`--file` sceglie un altro archivio (predefinito `dataset/mny/dataset_conto.mny`).
`--senza-suite` salta il passo 7; `--tieni-copia` non cancella la copia di prova
(utile per guardarla). Money non deve essere gia' aperto.
"""

from __future__ import annotations

import argparse
import ctypes
import json
import re
import shutil
import subprocess
import sys
import tempfile
import time
from ctypes import wintypes as wt
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8", errors="replace")
sys.stderr.reconfigure(encoding="utf-8", errors="replace")

RADICE = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(RADICE / "tools"))

import leggi_area  # noqa: E402  (eseguibile/finestra/scatta/testi, una sola scelta)
import nav  # noqa: E402

CONSEGNABILE = RADICE / "dataset" / "mny" / "dataset_conto.mny"
NOSTRO = RADICE / "dataset" / "mny" / "dataset_nostro.mny"
CAMPI = RADICE / "dataset" / "mny" / "campi_attesi.json"
BINARI = ("verifica_campi", "confronto_mny", "mny_copertura")

SALDI = {
    "Conto corrente": 2500,
    "Risparmio": 12000,
    "Carta di credito": 0,
    "Contanti": 300,
    "Prestito auto": -12000,
    "Portafoglio titoli": 59550,
    "Fondo pensione": 19000,
}

# Le aree che abbiamo misurato navigabili, con i passi e il testo che le
# riconosce: se il marcatore non compare, la pagina non si e' disegnata.
# Il Portafoglio vuole la ricetta registrata: comando di menu 157 (Investimenti)
# seguito dall'indirizzo, altrimenti Money resta sulla pagina di benvenuto.
AREE = (
    ("Conti banca", ("money://navigate/AcctManager/AST/0",), "saldo conti totale"),
    ("Conti carta/prestito", ("money://navigate/AcctManager/AST/1",), "prestito auto"),
    ("Portafoglio", ("157", "money://navigate/Portfolio/"), "valore di mercato"),
)

U = ctypes.windll.user32
U.FindWindowW.argtypes = [ctypes.c_wchar_p, ctypes.c_wchar_p]
U.FindWindowW.restype = wt.HWND
U.PostMessageW.argtypes = [wt.HWND, wt.UINT, wt.WPARAM, wt.LPARAM]
U.PostMessageW.restype = wt.BOOL


def esito(nome: str, ok: bool, dettaglio: str) -> tuple[str, bool, str]:
    print(f"[{'ok' if ok else 'KO'}] {nome}: {dettaglio}")
    return nome, ok, dettaglio


def esegui(comando: list[str], timeout: int = 180) -> tuple[int, str]:
    esito_run = subprocess.run(
        comando,
        cwd=str(RADICE),
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
        timeout=timeout,
    )
    return esito_run.returncode, (esito_run.stdout or "") + (esito_run.stderr or "")


def binario(nome: str) -> Path | None:
    for suffisso in (".exe", ""):
        percorso = RADICE / "target" / "debug" / (nome + suffisso)
        if percorso.exists():
            return percorso
    return None


def titolo_finestra(h: int) -> str:
    n = U.GetWindowTextLengthW(h)
    fuori = ctypes.create_unicode_buffer(n + 1)
    U.GetWindowTextW(h, fuori, n + 1)
    return fuori.value


def alleva(h: int) -> None:
    """Ripristina senza prendere il fuoco (SC_RESTORE in messaggio)."""
    U.PostMessageW(h, 0x0112, 0xF120, 0)


def attendi_finestra(exe: str, titolo: str, secondi: int = 90) -> tuple[str, int, str]:
    fine = time.time() + secondi
    viste: list[str] = []
    while time.time() < fine:
        h = U.FindWindowW("MSMoney Frame", None)
        if h:
            alleva(h)
            try:
                return leggi_area.finestra(exe, titolo)
            except SystemExit as errore:
                viste.append(str(errore))
        time.sleep(2)
    dettaglio = viste[-1] if viste else "nessuna finestra di Money"
    raise SystemExit(f"Money non ha aperto «{titolo}» in {secondi} secondi ({dettaglio})")


def snapshot_testo(exe: str, finestra_id: str) -> str:
    dati = leggi_area.scatta(exe, finestra_id)
    if not dati.get("ok"):
        return ""
    return " | ".join(leggi_area.testi(dati.get("data", {}).get("tree")))


def naviga_e_leggi(exe: str, finestra_id: str, indirizzo: str, attesa: int = 4) -> str:
    if not nav.dde(indirizzo):
        return ""
    time.sleep(attesa)
    return snapshot_testo(exe, finestra_id)


def attendi_marcatore(exe: str, finestra_id: str, marcatore: str, secondi: int = 20) -> tuple[bool, str]:
    """La pagina puo' finire di disegnarsi dopo il DDE: si rilegge finche'
    il marcatore non compare (o scade il tempo)."""
    fine = time.time() + secondi
    testo = ""
    while True:
        testo = snapshot_testo(exe, finestra_id)
        if marcatore in testo.lower():
            return True, testo
        if time.time() >= fine:
            return False, testo
        time.sleep(2)


def chiudi_money(h: int) -> tuple[bool, str]:
    """Chiusura normale: WM_CLOSE e, se compare, backup rifiutato."""
    U.PostMessageW(h, 0x0010, 0, 0)
    for _ in range(45):
        time.sleep(1)
        dlg = U.FindWindowW(None, "Esegui backup")
        if dlg:
            pulsante = nav.find_child(dlg, "", "Non eseguire")
            if pulsante:
                nav.press(pulsante, 1.0)
            continue
        if not U.FindWindowW("MSMoney Frame", None):
            return True, "processo chiuso"
    return False, "Money ancora aperto dopo 45 secondi"


def suite() -> list[tuple[str, bool, str]]:
    risultati: list[tuple[str, bool, str]] = []
    mancanti = [b for b in BINARI if binario(b) is None]
    if mancanti:
        return [esito("suite", False, "mancano i binari: " + ", ".join(mancanti) + " (cargo build)")]

    codice, uscita = esegui([str(binario("verifica_campi")), str(NOSTRO), str(CAMPI)])
    m = re.search(r"scarti:\s*(\d+)", uscita)
    risultati.append(esito("verifica_campi", bool(m) and int(m.group(1)) == 0, m.group(0) if m else uscita[-200:]))

    codice, uscita = esegui([sys.executable, "tools/coerenza.py", str(NOSTRO)])
    m = re.search(r"falliti:\s*(\d+)", uscita)
    risultati.append(esito("coerenza", bool(m) and int(m.group(1)) == 0, m.group(0) if m else uscita[-200:]))

    codice, uscita = esegui([str(binario("confronto_mny")), "--mny", str(NOSTRO)])
    m = re.search(r"scostamenti totali:\s*(\d+)", uscita)
    risultati.append(esito("confronto_mny", bool(m) and int(m.group(1)) == 0, m.group(0) if m else uscita[-200:]))

    codice, uscita = esegui([str(binario("mny_copertura")), str(NOSTRO)])
    m = re.search(r"reali nel file \d+ \(([\d.]+)%\)", uscita)
    quota = float(m.group(1)) if m else -1
    risultati.append(esito("mny_copertura", quota >= 93.0, f"{quota:.1f}% (soglia 93%)" if m else uscita[-200:]))
    return risultati


def main() -> int:
    argomenti = argparse.ArgumentParser(add_help=True)
    argomenti.add_argument("--file", default=str(CONSEGNABILE))
    argomenti.add_argument("--senza-suite", action="store_true")
    argomenti.add_argument("--tieni-copia", action="store_true")
    argomenti.add_argument("--attesa", type=int, default=4, help="secondi dopo ogni navigazione")
    opzioni = argomenti.parse_args()

    file_scelto = Path(opzioni.file).resolve()
    if not file_scelto.exists():
        print(f"manca {file_scelto}")
        return 2
    if U.FindWindowW("MSMoney Frame", None):
        print("Money e' gia' aperto: chiuderlo prima di verificare")
        return 2
    for nome in BINARI:
        if binario(nome) is None:
            print(f"manca target/debug/{nome}: cargo build --bin {nome}")
            return 2

    cartella = Path(tempfile.mkdtemp(prefix="money_verifica_"))
    copia = cartella / file_scelto.name
    lrd = copia.with_suffix(".lrd")
    risultati: list[tuple[str, bool, str]] = []
    exe = leggi_area.eseguibile()
    aperto = False
    try:
        shutil.copy2(file_scelto, copia)
        print(f"copia di prova: {copia}")

        avvio = subprocess.run(
            [exe, "launch", str(leggi_area.golden.EXE_DIR / "msmoney.exe"), "--arg", str(copia), "--no-attach", "--timeout", "90000"],
            capture_output=True, text=True, encoding="utf-8", errors="replace", timeout=120,
        )
        try:
            lancio = json.loads(avvio.stdout or "{}")
        except ValueError:
            lancio = {}
        if not lancio.get("ok"):
            errore = (lancio.get("error") or {}).get("message") or avvio.stdout[-300:] or avvio.stderr[-300:]
            raise SystemExit(f"lancio fallito: {errore}")
        finestra_id, h, _ = attendi_finestra(exe, copia.stem)
        aperto = True
        print(f"finestra: {finestra_id} (hwnd {h})")

        comando = [sys.executable, "tools/leggi_area.py", "--saldi", "--finestra", copia.stem]
        for nome, importo in SALDI.items():
            comando += ["--atteso", f"{nome}={importo}"]
        codice, uscita = esegui(comando, timeout=180)
        riga = next((r for r in reversed(uscita.splitlines()) if r.startswith("letti:")), uscita.strip()[-200:])
        risultati.append(esito("saldi dall'albero", codice == 0, riga))

        badge: list[str] = []
        for linguetta in ("0", "1"):
            testo = naviga_e_leggi(exe, finestra_id, f"money://navigate/AcctManager/AST/{linguetta}", opzioni.attesa)
            badge += re.findall(r"Operazioni da leggere:\s*\d+", testo)
        risultati.append(esito("nessuna operazione da leggere", not badge, "nessun badge" if not badge else f"{len(badge)} badge: {badge[0]}"))

        for nome, passi, marcatore in AREE:
            for passo in passi:
                if passo.startswith("money://"):
                    nav.dde(passo)
                else:
                    leggi_area.naviga(passo, h)
                time.sleep(opzioni.attesa)
            presente, testo = attendi_marcatore(exe, finestra_id, marcatore)
            if presente:
                dettaglio = "pagina disegnata"
            else:
                causa = " · rendiconto non generato" if "impossibile generare il rendiconto" in testo.lower() else ""
                dettaglio = f"manca «{marcatore}»{causa}"
            risultati.append(esito(f"area {nome}", presente, dettaglio))

        chiuso, dettaglio = chiudi_money(h)
        aperto = False
        risultati.append(esito("chiusura normale", chiuso, dettaglio))

        if chiuso:
            codice, uscita = esegui([sys.executable, "tools/avviso_apertura.py", str(copia), "12"], timeout=240)
            righe = [r.strip() for r in uscita.splitlines() if r.strip()]
            stato = righe[0] if righe else "NESSUNO"
            extra = f" · {righe[1][:110]}" if stato != "PULITO" and len(righe) > 1 else ""
            risultati.append(esito("riapertura pulita", stato == "PULITO", stato + extra))
    finally:
        if aperto:
            U.PostMessageW(h, 0x0010, 0, 0)
            time.sleep(3)
        if U.FindWindowW("MSMoney Frame", None):
            subprocess.run(["taskkill", "/IM", "msmoney.exe", "/F"], capture_output=True)
            time.sleep(2)
        if opzioni.tieni_copia:
            print(f"copia lasciata in {copia}")
        else:
            for percorso in (copia, lrd):
                percorso.unlink(missing_ok=True)
            try:
                cartella.rmdir()
            except OSError:
                pass

    if not opzioni.senza_suite:
        risultati += suite()

    print("\n== RIEPILOGO ==")
    for nome, ok, dettaglio in risultati:
        print(f"  {'ok' if ok else 'KO':2s}  {nome:30s} {dettaglio}")
    falliti = [r for r in risultati if not r[1]]
    print(f"\ncontrolli: {len(risultati)} · falliti: {len(falliti)}")
    return 0 if not falliti else 1


if __name__ == "__main__":
    raise SystemExit(main())
