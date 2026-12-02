# -*- coding: utf-8 -*-
"""leggi_area.py — cosa si vede in un'area di Money: prima l'albero, poi l'OCR.

Unisce il lettore dei saldi (prima `tools/leggi_saldi.py`) al lettore d'area:

- l'albero di accessibilita' si legge sempre per primo: le pagine HTML di Money
  portano il testo (e nelle pagine dei conti nome e importo) nel `Name` dei
  gruppi, senza screenshot;
- l'OCR di Windows si usa solo come ripiego, quando l'albero non porta il testo
  della pagina (Investimenti, Fatturazione: il controllo HTML non espone il
  nome), con la cattura di `golden.capture`;
- la finestra si sceglie una volta sola (`finestra`) e la navigazione DDE e'
  una sola (`naviga`), condivise dai due modi.

Uso:
    python tools/leggi_area.py ARCHIVIO INDIRIZZO|COMANDO [attesa] [png]
    python tools/leggi_area.py --saldi [--finestra TITOLO] [--atteso NOME=IMPORTO ...]

Il primo modo apre l'archivio in secondo piano e naviga l'area indicata, come
prima (`money://area/Investments`, `money://navigate/Portfolio/`, un id di menu
come `157`, passi separati da `|`). Il secondo legge il file gia' aperto in
Money, come faceva `tools/leggi_saldi.py`: `--finestra` sceglie la finestra
quando ce n'e' piu' di una e gli importi attesi si scrivono in unita' minime
(`Conto corrente=2500`); il confronto avviene sul numero intero, quindi
2.500,00 Lit vale 2500. Esce con 1 se un conto atteso manca o non corrisponde.

Money deve essere gia' aperto per `--saldi`: lo si apre con
`agent-desktop launch 'C:\\Money2000\\System\\msmoney.exe' --arg FILE`.
"""

from __future__ import annotations

import asyncio
import json
import re
import subprocess
import sys
import time
from pathlib import Path

import win32api
import winsdk.windows.graphics.imaging  # noqa: F401  (carica il runtime OCR)
from winsdk.windows.graphics.imaging import BitmapDecoder
from winsdk.windows.media.ocr import OcrEngine
from winsdk.windows.storage import FileAccessMode, StorageFile

sys.path.insert(0, "tools")

import golden
import money_sfondo
import nav

WM_COMMAND = 0x0111

# Il launcher npm non esegue `postinstall`: in Git Bash lo shim `node` e' un
# segnaposto, quindi si chiama il `.cmd` generato da npm (che punta al binario
# nativo) e, se non c'e', il binario accanto al pacchetto.
NOMI = ("agent-desktop.cmd", "agent-desktop")


# --- una finestra, una navigazione: condivise dai due modi ------------------

def eseguibile() -> str:
    for nome in NOMI:
        try:
            esito = subprocess.run(["where", nome], capture_output=True, text=True)
        except OSError:
            continue
        if esito.returncode == 0 and esito.stdout.strip():
            return esito.stdout.splitlines()[0].strip()
    raise SystemExit("agent-desktop non e' installato: npm install -g agent-desktop")


def finestra(exe: str, titolo: str = "", hwnd: int = 0) -> tuple[str, int, str]:
    """`--window-id`, hwnd e titolo della finestra di Money giusta.

    L'id di `agent-desktop` e' `w-<hwnd>`, quindi da li' si ricava anche la
    finestra nativa per la cattura OCR: la scelta si fa una volta sola. Con
    `hwnd` si passa la finestra che `money_sfondo.apri` ha appena aperto
    (parcheggiata fuori schermo); senza, si sceglie fra le finestre aperte.
    """
    if hwnd:
        return f"w-{hwnd}", hwnd, ""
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
        scelta = candidate[0]
        identificativo = scelta["id"]
        return identificativo, int(identificativo.rsplit("-", 1)[-1]), scelta.get("title") or ""
    if not candidate:
        raise SystemExit("nessuna finestra di Money: aprire prima il file")
    titoli = ", ".join(f"{w['id']} «{w.get('title')}»" for w in candidate)
    raise SystemExit(f"piu' finestre di Money: {titoli}")


def naviga(azione: str, hwnd: int) -> bool:
    """Un passo della ricetta: indirizzo DDE (con ritentativo) o id di menu."""
    if azione.startswith("money://"):
        for _ in range(2):
            if nav.dde(azione):
                return True
            time.sleep(4)
        return False
    if azione.isdigit():
        win32api.PostMessage(hwnd, WM_COMMAND, int(azione), 0)
        return True
    return False


# --- l'albero di accessibilita' --------------------------------------------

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


def righe_albero(dati: dict) -> list[str]:
    """Le righe leggibili dell'albero, una per nodo, senza doppioni."""
    righe: list[str] = []
    for grezzo in testi(dati.get("data", {}).get("tree")):
        riga = pulisci(grezzo)
        if len(riga) > 2 and riga not in righe:
            righe.append(riga)
    return righe


# --- lettore dei saldi -----------------------------------------------------

def centesimi(testo: str) -> int:
    """`192.004.664,00` -> 19200466400 (centesimi, segno compreso)."""
    segno = -1 if testo.strip().startswith("-") else 1
    cifre = re.sub(r"[^\d]", "", testo)
    return segno * int(cifre)


def saldi(righe: list[str]) -> dict[str, int]:
    """Nome del conto -> importo in centesimi (2.500,00 Lit -> 250000).

    Ogni riga del pannello e' `<A HREF="money://account/N">Nome</A>` seguita
    dall'importo nel paragrafo dopo (a volte in mezzo c'e' il collegamento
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


def saldi_da_ocr(righe: list[str]) -> dict[str, int]:
    """Ripiego: `123  Conto corrente  2.500,00` letto dallo schermo."""
    trovati: dict[str, int] = {}
    for riga in righe:
        riga = re.sub(r"Operazioni da leggere:\s*\d+", " ", riga)
        pezzo = re.match(r"\s*\d+\s+(.+?)\s+(-?\d{1,3}(?:\.\d{3})*,\d{2})\s*$", riga)
        if pezzo:
            trovati[pezzo.group(1).strip()] = centesimi(pezzo.group(2))
    return trovati


# --- OCR, solo come ripiego ------------------------------------------------

async def ocr(percorso: Path) -> list[str]:
    file = await StorageFile.get_file_from_path_async(str(percorso))
    stream = await file.open_async(FileAccessMode.READ)
    decoder = await BitmapDecoder.create_async(stream)
    bitmap = await decoder.get_software_bitmap_async()
    engine = OcrEngine.try_create_from_user_profile_languages()
    if engine is None:
        return ["motore OCR non disponibile"]
    result = await engine.recognize_async(bitmap)
    return [f"{int(line.words[0].bounding_rect.y):4d}  {line.text}" for line in result.lines]


def cattura_ocr(hwnd: int, png: Path) -> list[str]:
    money_sfondo.in_sfondo(hwnd)
    golden.capture(hwnd, png)
    return asyncio.run(ocr(png))


# --- i due modi ------------------------------------------------------------

def attesa_ok(righe: list[str], area: str) -> bool:
    """Vero se la pagina attesa si e' davvero disegnata."""
    if area in ("-", ""):
        return len(righe) >= 6
    testo = " ".join(righe).lower()
    if "portfolio" in area.lower():
        # «Portafoglio» compare anche nella barra delle schede dell'area; la
        # pagina vera si riconosce dal pie' di pagina col valore di mercato.
        return "valore di mercato" in testo
    if "accounts" in area.lower() or "conti" in area.lower():
        return "conto" in testo or "saldo" in testo
    return len(righe) >= 8


def area_main(argomenti: list[str]) -> int:
    if len(argomenti) < 2:
        print(__doc__)
        return 2
    archivio = Path(argomenti[0]).resolve()
    area = argomenti[1].strip()
    attesa = int(argomenti[2]) if len(argomenti) > 2 else 25
    png = Path(argomenti[3]) if len(argomenti) > 3 else Path("screenshots/area.png")
    png.parent.mkdir(parents=True, exist_ok=True)
    azioni = [a.strip() for a in area.split("|") if a.strip()]

    exe = eseguibile()
    money_sfondo.spegni_tutto()
    pid = money_sfondo.apri(archivio)
    h = 0
    for _ in range(40):
        h = money_sfondo.frame_di(pid) or 0
        if h:
            break
        time.sleep(2)
    finestra_id, h, _ = finestra(exe, hwnd=h) if h else ("", 0, "")
    if not h:
        print("Money non ha aperto la finestra")
        money_sfondo.chiudi(pid)
        return 1
    if area != "-":
        # Money accetta gli indirizzi solo a caricamento finito: su un archivio
        # grande (o appena riscritto, che apre piu' lento) il primo tentativo
        # cade nel vuoto.
        time.sleep(12)
        for azione in azioni:
            print(f"naviga: {azione} {'ok' if naviga(azione, h) else 'fallito'}")
            time.sleep(4)
    time.sleep(attesa)

    def leggi() -> list[str]:
        dati = scatta(exe, finestra_id)
        if not dati.get("ok"):
            return []
        return righe_albero(dati)

    righe = leggi()
    # La pagina HTML di Money a volte non si disegna al primo giro (finestra
    # tornata su «Principale» e area vuota): si rinaviga e si ricattura, invece
    # di riportare un falso «pagina bianca». Nel ritentativo si rimanda solo
    # l'indirizzo: il comando di menu ricarica l'area da capo e annulla la
    # navigazione appena chiesta.
    indirizzo_finale = next((a for a in reversed(azioni) if a.startswith("money://")), "")
    for _ in range(3):
        if attesa_ok(righe, area):
            break
        if indirizzo_finale:
            naviga(indirizzo_finale, h)
        time.sleep(max(10, attesa // 2))
        righe = leggi()

    usato_ocr = False
    if not attesa_ok(righe, area):
        # Ripiego: l'albero non porta il testo dell'area, si legge l'immagine.
        righe_ocr = cattura_ocr(h, png)
        usato_ocr = True
        if righe_ocr:
            righe = righe_ocr

    for riga in righe:
        print(riga)
    if usato_ocr:
        print(f"--- immagine {png}")
    money_sfondo.premi_con_comando("chiudi")
    money_sfondo.chiudi(pid)
    subprocess.run(
        ["powershell", "-NoProfile", "-Command", "Stop-Process -Name msmoney -Force"],
        capture_output=True,
    )
    return 0


def saldi_main(argomenti: list[str]) -> int:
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
    finestra_id, h, _ = finestra(exe, titolo)
    if not nav.dde("money://navigate/AcctManager/AST/0"):
        raise SystemExit("Money non risponde: aprire prima il file")

    trovati: dict[str, int] = {}
    # Le due linguette dell'AcctManager: la 0 elenca banca/contanti/investimenti,
    # la 1 la carta e il prestito. Ognuna porta il proprio sottoinsieme.
    for linguetta in ("0", "1"):
        naviga(f"money://navigate/AcctManager/AST/{linguetta}", h)
        time.sleep(3)
        dati = scatta(exe, finestra_id)
        if not dati.get("ok"):
            print(f"snapshot rifiutato: {dati.get('error')}")
            return 1
        trovati.update(saldi(testi(dati["data"]["tree"])))

    if not trovati:
        # Ripiego: l'albero non ha portato gli importi, si legge lo schermo.
        png = Path("screenshots/saldi.png")
        png.parent.mkdir(parents=True, exist_ok=True)
        trovati.update(saldi_da_ocr(cattura_ocr(h, png)))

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


def main() -> int:
    argomenti = sys.argv[1:]
    if argomenti and argomenti[0] == "--saldi":
        return saldi_main(argomenti[1:])
    return area_main(argomenti)


if __name__ == "__main__":
    raise SystemExit(main())
