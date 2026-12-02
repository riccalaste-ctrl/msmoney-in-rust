# -*- coding: utf-8 -*-
"""leggi_saldi.py — i saldi dell'area Conti, letti dall'albero di accessibilità.

Money disegna le pagine in un controllo HTML: l'albero di accessibilità porta
il testo delle righe (nome del conto e importo) nel `Name` di un gruppo. Il
lettore `tools/leggi_area.py` cattura la finestra e la passa all'OCR; questo
legge direttamente quel testo, senza screenshot e senza OCR.

Uso:
    python tools/leggi_saldi.py [--finestra TITOLO] [--atteso NOME=IMPORTO ...]

Money deve essere già aperto sul file da leggere: lo si apre con
`agent-desktop launch 'C:\\Money2000\\System\\msmoney.exe' --arg FILE`.
Con più finestre di Money aperte, `--finestra` sceglie quella col titolo
indicato (il titolo è «NOME - Microsoft Money»). Gli importi attesi si
scrivono in unità minime (`Conto corrente=2500`); il confronto avviene sul
numero intero, quindi 2.500,00 Lit vale 2500.

Stampa una riga per conto e, se ci sono attesi, il confronto. Esce con 1 se un
conto atteso manca o se un importo non corrisponde.
"""
from __future__ import annotations

import json
import re
import subprocess
import sys
import time
from pathlib import Path

import nav

# Il launcher npm non esegue `postinstall`: in Git Bash lo shim `node` è un
# segnaposto, quindi si chiama il `.cmd` generato da npm (che punta al binario
# nativo) e, se non c'è, il binario accanto al pacchetto.
NOMI = ("agent-desktop.cmd", "agent-desktop")


def eseguibile() -> str:
    for nome in NOMI:
        try:
            esito = subprocess.run(["where", nome], capture_output=True, text=True)
        except OSError:
            continue
        if esito.returncode == 0 and esito.stdout.strip():
            return esito.stdout.splitlines()[0].strip()
    raise SystemExit("agent-desktop non è installato: npm install -g agent-desktop")


def finestra(exe: str, titolo: str = "") -> str:
    """`--window-id` della finestra di Money da leggere."""
    esito = subprocess.run(
        [exe, "list-windows"], capture_output=True, text=True, timeout=60
    )
    dati = json.loads(esito.stdout or "{}").get("data") or []
    candidate = [
        w for w in dati
        if w.get("app_name") == "msmoney.exe" and w.get("visible") and not w.get("minimized")
    ]
    if titolo:
        candidate = [w for w in candidate if titolo.lower() in (w.get("title") or "").lower()]
    if len(candidate) == 1:
        return candidate[0]["id"]
    if not candidate:
        raise SystemExit("nessuna finestra di Money: aprire prima il file")
    titoli = ", ".join(f"{w['id']} «{w.get('title')}»" for w in candidate)
    raise SystemExit(f"più finestre di Money: {titoli}")


def scatta(exe: str, window_id: str) -> dict:
    esito = subprocess.run(
        [exe, "snapshot", "--window-id", window_id, "--compact"],
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
        timeout=120,
    )
    if not esito.stdout.strip():
        raise SystemExit(f"snapshot senza risposta: {esito.stderr.strip()[:200]}")
    return json.loads(esito.stdout)


def testi(nodo: dict, dentro: list[str] | None = None) -> list[str]:
    """Tutti i `Name`/`Value` dell'albero, nell'ordine in cui compaiono."""
    dentro = [] if dentro is None else dentro
    if not nodo:
        return dentro
    for campo in ("name", "value"):
        testo = nodo.get(campo)
        if isinstance(testo, str) and testo.strip():
            dentro.append(testo)
    for figlio in nodo.get("children") or []:
        testi(figlio, dentro)
    return dentro


def pulisci(testo: str) -> str:
    testo = re.sub(r"<[^>]*>", " ", testo)
    testo = testo.replace("&nbsp;", " ").replace("&amp;", "&")
    # Il distintivo delle operazioni non lette sta fra il nome e l'importo.
    testo = re.sub(r"Operazioni da leggere:\s*\d+", " ", testo)
    return re.sub(r"\s+", " ", testo).strip()


def centesimi(testo: str) -> int:
    """`192.004.664,00` -> 19200466400 (centesimi, segno compreso)."""
    segno = -1 if testo.strip().startswith("-") else 1
    cifre = re.sub(r"[^\d]", "", testo)
    return segno * int(cifre)


def saldi(righe: list[str]) -> dict[str, int]:
    """Nome del conto -> importo in centesimi (2.500,00 Lit -> 250000).

    Ogni riga del pannello è `<A HREF="money://account/N">Nome</A>` seguita
    dall'importo nel paragrafo dopo (a volte in mezzo c'è il collegamento
    «Operazioni da leggere: N», che non porta importi). Si divide l'HTML alle
    righe `<HR>` e si prende, in ogni pezzo, il collegamento al conto e
    l'ultimo importo in Lit.
    """
    html = " ".join(righe)
    trovati: dict[str, int] = {}
    for pezzo in re.split(r"<HR[^>]*>", html, flags=re.IGNORECASE):
        nome = re.search(r'HREF="money://account/\d+"[^>]*>(.*?)</A>', pezzo, re.IGNORECASE | re.DOTALL)
        importi = re.findall(r"(-?\d{1,3}(?:\.\d{3})*,\d{2})\s*Lit", pezzo, re.IGNORECASE)
        if not nome or not importi:
            continue
        pulito = re.sub(r"<[^>]*>", " ", nome.group(1))
        pulito = re.sub(r"\s+", " ", pulito.replace("&nbsp;", " ")).strip()
        if pulito:
            trovati[pulito] = centesimi(importi[-1])
    return trovati


def main() -> int:
    argomenti = sys.argv[1:]
    attesi: dict[str, int] = {}
    titolo = ""
    while argomenti:
        voce = argomenti.pop(0)
        if voce == "--atteso" and argomenti:
            nome, _, valore = argomenti.pop(0).partition("=")
            attesi[nome.strip()] = int(valore.replace(".", "").replace(",", ""))
        elif voce == "--finestra" and argomenti:
            titolo = argomenti.pop(0)
        else:
            print(__doc__)
            return 2
    attesi = {nome: importo * 100 for nome, importo in attesi.items()}

    exe = eseguibile()
    finestra_id = finestra(exe, titolo)
    if not nav.dde("money://navigate/AcctManager/AST/0"):
        raise SystemExit("Money non risponde: aprire prima il file")
    trovati: dict[str, int] = {}
    # Le due linguette dell'AcctManager: la 0 elenca banca/contanti/investimenti,
    # la 1 la carta e il prestito. Ognuna porta il proprio sottoinsieme.
    for linguetta in ("0", "1"):
        nav.dde(f"money://navigate/AcctManager/AST/{linguetta}")
        time.sleep(3)
        dati = scatta(exe, finestra_id)
        if not dati.get("ok"):
            print(f"snapshot rifiutato: {dati.get('error')}")
            return 1
        trovati.update(saldi(testi(dati["data"]["tree"])))

    for nome, importo in sorted(trovati.items()):
        euro = f"{abs(importo) // 100:,}".replace(",", ".") + f",{abs(importo) % 100:02d}"
        print(f"{nome:32s} {'-' if importo < 0 else '':>2s}{euro}")

    if not attesi:
        return 0 if trovati else 1

    mancanti = [nome for nome in attesi if nome not in trovati]
    diversi = [
        (nome, attesi[nome], trovati[nome])
        for nome in attesi
        if nome in trovati and trovati[nome] != attesi[nome]
    ]
    print(f"letti: {len(trovati)} · attesi: {len(attesi)} · mancanti: {len(mancanti)} · diversi: {len(diversi)}")
    for nome in mancanti:
        print(f"  manca: {nome}")
    for nome, atteso, letto in diversi:
        print(f"  diverso: {nome} atteso {atteso} letto {letto}")
    return 0 if not mancanti and not diversi else 1


if __name__ == "__main__":
    raise SystemExit(main())
