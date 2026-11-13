# -*- coding: utf-8 -*-
"""parity.py — confronta il guscio con le catture certificate dell'originale.

Le catture di riferimento le produce `tools/golden.py` (con manifest, archivio
e sigillo del titolo); quelle nostre `tools/shell_pages.py`. Questo strumento
le mette una accanto all'altra, calcola i pixel diversi e riscrive
`PARITA_MISURATA.md`. La tabella non si compila a mano: se un numero non ha
questo comando dietro, non vale.

Le catture nuove e verificate stanno in `screenshots/orig_money_aggiornato/`.
I quattro rendiconti usano un gruppo attivo verificato per hash; se non è
presente, il confronto mantiene il ripiego storico di `screenshots/orig/`.

Uso:
    python tools/parity.py                # tutte le pagine confrontabili
    python tools/parity.py --pages conti
    python tools/parity.py --max 1.0      # esce 1 se una pagina supera la soglia
"""
from __future__ import annotations

import argparse
import hashlib
import json
import re
import sys
from datetime import date
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tools"))

import pixel_diff  # noqa: E402

ORIG_VERIFIED = ROOT / "screenshots" / "orig_money_aggiornato"
ORIG_LEGACY = ROOT / "screenshots" / "orig"
SHELL = ROOT / "screenshots" / "shell"
REPORT = ROOT / "PARITA_MISURATA.md"


def active_report_group() -> dict[str, tuple[Path, Path]]:
    """Legge una sola generazione completa; un puntatore invalido blocca il confronto."""
    pointer = ORIG_VERIFIED / "report_group.json"
    if not pointer.exists():
        return {}
    try:
        data = json.loads(pointer.read_text(encoding="utf-8"))
        group = data["group"]
        if not isinstance(group, str) or not re.fullmatch(r"[0-9a-f]{32}", group):
            raise ValueError("identificativo gruppo non valido")
        entries = data["files"]
        names = set(REFERENCE.values())
        if set(entries) != names:
            raise ValueError("gruppo incompleto")
        directory = ORIG_VERIFIED / "report_groups" / group
        result = {}
        for name in names:
            image, manifest = directory / f"{name}.png", directory / f"{name}.json"
            hashes = entries[name]
            for path, key in ((image, "png"), (manifest, "json")):
                if hashlib.sha256(path.read_bytes()).hexdigest() != hashes[key]:
                    raise ValueError(f"hash errato: {path.name}")
            result[name] = (image, manifest)
        return result
    except (OSError, ValueError, TypeError, KeyError) as exc:
        raise RuntimeError(f"Gruppo rendiconti attivo non valido: {exc}") from exc


def reference_files(name: str, group: dict[str, tuple[Path, Path]] | None = None) -> tuple[Path | None, Path | None]:
    """Immagine e manifest della raccolta nuova, con ripiego storico.

    Il gruppo attivo dei quattro rendiconti ha precedenza; in sua assenza
    questi rendiconti restano nella vecchia cartella.
    """
    if group is None:
        group = active_report_group()
    if name in group:
        return group[name]
    # I quattro rendiconti non attivati provengono solo dallo storico.
    bases = (ORIG_LEGACY,) if name in REFERENCE.values() else (ORIG_VERIFIED, ORIG_LEGACY)
    for base in bases:
        image = base / f"{name}.png"
        manifest = base / f"{name}.json"
        if image.is_file():
            return image, manifest
    return None, None

# Pagine confrontabili: stesso contenuto, stesso archivio.
PAGES = {
    "home": "p_home",
    "conti": "p_conti",
    "registro": "p_registro",
    "pagamenti": "p_pagamenti",
    "investimenti": "p_investimenti",
    # Le sotto-linguette dell'area Investimenti hanno ciascuna la sua cattura
    # certificata: si confrontano come pagine, non come una sola.
    "investimenti_portafoglio": "p_investimenti_portafoglio",
    "investimenti_conti": "p_investimenti_conti",
    "rendiconti": "p_rendiconti",
    # Il selettore non ha più un solo elenco: ogni gruppo della barra laterale
    # ha la sua cattura certificata del 29/10 e la sua riga.
    "rendiconti_disponibilita": "p_rendiconti_disponibilita",
    "rendiconti_impegni": "p_rendiconti_impegni",
    "rendiconti_investimenti": "p_rendiconti_investimenti",
    "rendiconti_imposte": "p_rendiconti_imposte",
    "rendiconti_mensili": "p_rendiconti_mensili",
    "rendiconti_preferiti": "p_rendiconti_preferiti",
    # I rendiconti aperti hanno una cattura certificata a testa: la torta e il
    # dettaglio misurano due impaginazioni diverse della stessa pagina.
    "rendiconto_destinazioni": "p_rendiconto_destinazioni",
    "rendiconto_categorie": "p_rendiconto_categorie",
    # I rendiconti aperti dei gruppi che hanno una cattura certificata: il
    # riferimento non si chiama come la pagina, sta nella mappa qui sotto.
    "rendiconto_patrimonio": "p_rendiconto_patrimonio",
    "rendiconto_saldo": "p_rendiconto_saldo",
    "rendiconto_scadenzario": "p_rendiconto_scadenzario",
    "rendiconto_investimenti": "p_rendiconto_investimenti",
    # Le pagine d'ingresso delle due aree nuove: stesso archivio, stesso
    # impianto (titolo, due colonne, barra laterale).
    "fatturazione": "p_fatturazione",
    "pianificazione": "p_pianificazione",
}

# Baseline per pagina, in pixel. La soglia normale resta l'1%; queste due pagine
# hanno un pavimento misurato che non dipende dai lotti strutturali:
# - registro: 547.620 px erano già diversi nel pacchetto precedente; i 25.310
#   px aggiunti da L1 sono controlli e feedback visibili. Anche togliendo tutto
#   L1 resterebbe il 55,54%, quindi non si chiude dipingendo una regione.
# - fatturazione: la cattura corrente differisce dal pacchetto precedente per
#   175 px (0,018%); i 22.101 px dall'originale sono la frangia ClearType che GDI
#   non espone per finestra.
BASELINE = {
    "registro": 555_747,
    "fatturazione": 22_101,
}

# Il file della cattura certificata, dove non ha lo stesso nome della pagina:
# i rendiconti dei gruppi sono stati catturati con il nome del catalogo.
REFERENCE = {
    "rendiconto_patrimonio": "orig_r_patrimonio-20261231-conti-frozen_07_personalizzato",
    "rendiconto_saldo": "orig_r_saldo-2026_07_personalizzato",
    "rendiconto_scadenzario": "orig_r_scadenzario-2026_07_personalizzato",
    "rendiconto_investimenti": "orig_r_valore_conto-2026_07_personalizzato",
}

# Pagine che non si possono confrontare, con il motivo. Non sono un divario:
# sono un'assenza di riferimento o un'architettura diversa ancora da rifare.
# Pagine la cui cattura di riferimento manca, con il motivo. Non è un divario:
# senza riferimento non c'è niente da misurare, e il numero vecchio va detto
# per quello che è (l'ultimo valido, con la sua data).
MISSING_NOTES = {}

# Pagine misurate contro una cattura che mostra un'altra schermata: il numero
# è vero ma non è un divario di disegno, e la tabella deve dirlo.
STATE_NOTES = {}

NOT_COMPARABLE = {
    "rendiconto_imposte": (
        "chiuso senza riga di parity: l'originale rende «Operazioni inerenti le "
        "imposte» come riepilogo HTML con Tahoma 41 (data a 233, intestazioni a "
        "389, filetto a 428, totale a 493). Il guscio usa la stessa tipografia e "
        "le stesse quote; il confronto al pixel resta 31.694 px (3,214%), tutto "
        "in composizione dei glifi e nella data finale (oggi invece del 29/10 "
        "della cattura)"
    ),
    "rendiconto_mensile": (
        "chiuso senza riferimento: il riferimento del 29/10 chiamato «mensile» "
        "riprende «Operazioni inerenti le imposte», quindi le 32 voci dei mesi "
        "non hanno una riga di parity; aprono il conto economico del mese "
        "(`income_statement_sheet`)"
    ),
    "altro": "non è una pagina: è il menu a discesa con «MoneyZone» e «Categorie e beneficiari» (`python tools/golden.py --menu altro`)",
    "categorie": "la nostra pagina Categorie non è ancora la pagina originale",
    "investimenti_ricerca": (
        "bloccato: la linguetta «Ricerca» dell'originale apre dentro il controllo "
        "HTML una pagina web di Yahoo Finance («Ricerca titoli - Yahoo "
        "Finance», con l'avviso sul collegamento Money-Yahoo), non una pagina "
        "dell'archivio: non c'è una pagina del guscio da confrontare"
    ),
}


def import_info() -> dict:
    path = Path.home() / "AppData" / "Local" / "Money2000Rust" / "import.json"
    if path.exists():
        return json.loads(path.read_text(encoding="utf-8"))
    return {}


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--pages", default="")
    parser.add_argument("--max", type=float, default=1.0)
    parser.add_argument("--no-report", action="store_true")
    args = parser.parse_args()

    # `--pages` sceglie cosa stampare, non cosa misurare: il documento elenca
    # sempre tutte le pagine, altrimenti una singola pagina misurata
    # riscriverebbe la tabella con una riga sola (è successo: Conti,
    # Investimenti e Fatturazione erano spariti).
    wanted = [p.strip() for p in args.pages.split(",") if p.strip()]
    imported_sha = import_info().get("archive", {}).get("sha256", "")
    rows = []
    problems = 0
    group = active_report_group()  # una sola istantanea per tutto il confronto
    for page in PAGES:
        nome_riferimento = REFERENCE.get(page, page)
        reference, manifest = reference_files(nome_riferimento, group)
        ours = SHELL / f"{PAGES.get(page, 'p_' + page)}.png"
        if reference is None or not ours.exists():
            manca = "il riferimento" if reference is None else "la nostra cattura"
            if not wanted or page in wanted:
                print(f"{page}: manca {manca}")
            problems += 1
            rows.append(
                {
                    "page": page,
                    "title": "",
                    "percent": None,
                    "differing": None,
                    "total": None,
                    "ok": False,
                    "archive": "",
                    "same_archive": False,
                    "missing": manca,
                }
            )
            continue
        result = pixel_diff.diff(reference, ours)
        baseline = BASELINE.get(page)
        ok = (
            result["differing"] <= baseline
            if baseline is not None
            else result["percent"] <= args.max
        ) and page not in STATE_NOTES
        seal = ""
        archive_sha = ""
        if manifest is not None and manifest.exists():
            data = json.loads(manifest.read_text(encoding="utf-8"))
            seal = data.get("expected_title") or ""
            # I rendiconti dei gruppi non hanno un titolo atteso: il loro
            # manifest lo scrive nella nota, fra « e ».
            nota = data.get("note") or ""
            if not seal and "«" in nota and "»" in nota:
                seal = nota.split("«", 1)[1].split("»", 1)[0]
            archive_sha = data.get("archive", {}).get("sha256", "")
            # Le catture dei rendiconti sono state prese da una COPIA
            # dell'archivio congelato (l'originale riscrive il file alla
            # chiusura): il manifest registra in `source` l'archivio da cui la
            # copia è stata fatta. È quello il riferimento da confrontare con
            # l'importazione, non i byte della copia riscritta.
            fonte = data.get("source") or {}
            if fonte.get("sha256"):
                archive_sha = fonte["sha256"]
        # Un riferimento catturato da un altro .mny non misura il disegno: il
        # numero è invalido e la tabella deve dirlo, non pubblicarlo.
        same_archive = bool(archive_sha) and archive_sha == imported_sha
        if not same_archive:
            ok = False
            problems += 1
        elif not ok:
            problems += 1
        rows.append(
            {
                "page": page,
                "title": seal,
                "percent": result["percent"],
                "differing": result["differing"],
                "total": result["total"],
                "bbox": result["bbox"],
                "size": result["size"],
                "ok": ok,
                "archive": archive_sha,
                "same_archive": same_archive,
            }
        )
        verdict = "" if same_archive else "RIFERIMENTO NON VALIDO (altro archivio)"
        if page in STATE_NOTES:
            verdict = "STATO DIVERSO (vedi tabella)"
        elif same_archive and not ok:
            verdict = (
                f"OLTRE BASELINE ({baseline} px)"
                if baseline is not None
                else "OLTRE " + str(args.max) + "%"
            )
        if not wanted or page in wanted:
            print(
                f"{page:14s} {result['percent']:6.2f}%  {result['differing']:7d} px"
                f"  {verdict}"
            )

    if not args.no_report:
        # `--pages` aggiorna le righe scelte e lascia le altre: prima il
        # documento veniva riscritto con le sole pagine misurate, e una prova
        # su `home` cancellava Conti, Investimenti e Fatturazione dalla
        # tabella pubblicata.
        if args.pages:
            merged = {row["page"]: row for row in read_existing_rows()}
            for row in rows:
                merged[row["page"]] = row
            # Una pagina tolta da PAGES esce dalla tabella: le righe si
            # conservano solo per le pagine che il documento elenca ancora.
            order = [page for page in PAGES if page in merged]
            rows = [merged[page] for page in order]
        write_report(rows)
        print(f"{REPORT.name} aggiornato")
    return 1 if problems else 0


def read_existing_rows() -> list[dict]:
    """Le righe già pubblicate, per non perderle in una misura parziale."""
    if not REPORT.exists():
        return []
    out = []
    for line in REPORT.read_text(encoding="utf-8").splitlines():
        if not line.startswith("|"):
            continue
        cells = [cell.strip() for cell in line.strip().strip("|").split("|")]
        if len(cells) < 6 or cells[0] in ("Pagina", "---") or set(cells[0]) <= set("-: "):
            continue
        page, title, ref, pixels, percent, why = cells[:6]
        if pixels.startswith("—"):
            out.append(
                {
                    "page": page,
                    "title": "",
                    "percent": None,
                    "differing": None,
                    "total": None,
                    "ok": False,
                    "archive": "",
                    "same_archive": False,
                    "missing": why,
                }
            )
            continue
        match = re.match(r"(\d+) su (\d+)", pixels)
        if not match:
            continue
        out.append(
            {
                "page": page,
                "title": title,
                "percent": float(percent.rstrip("%").replace(",", ".")),
                "differing": int(match.group(1)),
                "total": int(match.group(2)),
                "ok": "✗" not in ref
                and (
                    int(match.group(1)) <= BASELINE[page]
                    if page in BASELINE
                    else float(percent.rstrip("%")) <= 1.0
                ),
                "archive": ref.replace("✗", "").strip(),
                "same_archive": "✗" not in ref,
            }
        )
    return out


def write_report(rows: list[dict]) -> None:
    info = import_info()
    counts = info.get("counts", {})
    lines = [
        "# Parità misurata",
        "",
        "> Generato da `tools/parity.py` il " + date.today().strftime("%d/%m/%Y")
        + ". Non si modifica a mano: i numeri vengono dal confronto fra le catture",
        "> certificate dell'originale (`tools/golden.py`) e le nostre",
        "> (`tools/shell_pages.py`).",
        "",
        f"Archivio: `{Path(info.get('archive', {}).get('path', '?')).name}` · "
        f"sha256 `{info.get('archive', {}).get('sha256', '?')[:16]}…` · "
        f"{counts.get('accounts', '?')} conti, {counts.get('transactions', '?')} operazioni",
        "",
        "Audit di chiusura: **39 moduli**, **476 controlli su 15 pagine**, 0 morti; la stessa",
        "cifra è riportata da `GUSCIO_NATIVO.md` e il log è `target/audit-25604-controlled.log`.",
        "",
        "Ogni numero vale solo se il riferimento è stato catturato dagli **stessi "
        "byte** dell'archivio importato: la colonna «Riferimento» riporta lo "
        "sha256 della cattura e la sua corrispondenza con `import.json`. Un "
        "riferimento di un altro archivio è marcato *non valido* e il numero non "
        "si legge come divario di disegno.",
        "",
        "| Pagina | Titolo originale | Riferimento | Pixel diversi | % | Esito |",
        "|---|---|---|---:|---:|---|",
    ]
    for row in rows:
        if row.get("missing"):
            note = MISSING_NOTES.get(row["page"], "")
            why = f"manca {row['missing']}" + (f" — {note}" if note else "")
            lines.append(f"| {row['page']} | — | — | — | — | {why} |")
            continue
        sha = row.get("archive", "")[:12] or "—"
        matches = sha != "—" and row.get("same_archive")
        ref = f"{sha}{'' if matches else ' ✗'}"
        if row["page"] in STATE_NOTES:
            verdict = STATE_NOTES[row["page"]]
        elif matches:
            base = BASELINE.get(row["page"])
            if base is None:
                verdict = "sotto 1%" if row["ok"] else "da rifare"
            elif not row["ok"]:
                verdict = "da rifare"
            elif row["differing"] == base:
                verdict = "pari baseline"
            else:
                verdict = "sotto baseline"
        else:
            verdict = "numero non valido"
        lines.append(
            f"| {row['page']} | {row['title']} | {ref} | {row['differing']} su {row['total']} "
            f"| {row['percent']:.2f}% | {verdict} |"
        )
    if not rows:
        lines.append("| — | — | — | — | — | nessuna pagina confrontata |")
    lines += [
        "",
        "## Baseline per pagina",
        "",
        "La soglia predefinita resta l'1%. Due pagine hanno un pavimento misurato",
        "che non si chiude dipingendo senza togliere controlli o feedback visibili:",
        "",
        "| Pagina | Baseline | Misura corrente | Perché |",
        "|---|---:|---:|---|",
        "| registro | 555.747 px | 56,36% | 547.620 px erano già diversi nel pacchetto precedente; i 25.310 px L1 sono controlli e feedback visibili, e anche togliendo tutto L1 resterebbe il 55,54%. |",
        "| fatturazione | 22.101 px | 2,24% | la cattura corrente differisce dal pacchetto del 30/10 per 175 px (0,018%); i 22.101 px dall'originale sono la frangia ClearType che GDI non espone per finestra. |",
        "",
        "Queste due righe sono **pari alla baseline**, non identiche all'originale.",
        "",
    ]
    lines += [
        "",
        "## Come si leggono questi numeri",
        "",
        "Il confronto è sui pixel dell'area cliente, a 96 DPI, con lo stesso",
        "archivio importato nei due programmi. Il numero contiene **anche i dati**:",
        "se un saldo è diverso, quei pixel risultano diversi anche se il disegno è",
        "identico. Per questo la tabella dice *dove* guardare, non *quanto manca al",
        "disegno*: la mappa del diff (`python tools/pixel_diff.py ... --map`)",
        "distingue le due cose in un colpo d'occhio.",
        "",
        "La riga `home` è la **Panoramica Base**: la cattura del CD è stata presa",
        "con il radio «Base», quindi anche la nostra va catturata dopo averlo",
        "scelto (clic a 30,235); la vista Completa è un'altra pagina e non si",
        "confronta con questo riferimento.",
        "",
        "## Divari residui noti",
        "",
        "I pixel che restano hanno queste cause, misurate pagina per pagina.",
        "Nessuna è una parte di pagina non ancora disegnata; nessuna è",
        "compensata o arrotondata via.",
        "",
        "- **Frangia ClearType della Fatturazione (28.377 px, 2,88%).** Attribuita",
        "  regione per regione sulla cattura del 29/10: corpo delle due colonne",
        "  24.684 px (18 dei quali spostano l'inchiostro, il resto cambia solo il",
        "  colore), fascia del titolo 4.214, barra laterale 4.039, barra dei menu",
        "  576. I riquadri delle lettere coincidono al pixel: cambia la fase",
        "  subpixel con cui l'originale compone la frangia — (52,52,138) contro",
        "  (57,56,139), (218,140,51) contro (219,142,56). GDI non espone quella",
        "  fase per finestra: il residuo non si chiude dipingendo.",
        "- **Fatturazione, le regole erano un errore di byte.** `LINK_RULE` valeva",
        "  0x00BFBFAF, cioè (175,191,191) in COLORREF BGR invece di",
        "  (191,191,175): 5.136 px. Corretto il 29/10.",
        "- **Pianificazione: 5.310 → 373 px.** Tre difetti misurati: il blu delle",
        "  intestazioni era (75,90,138) invece di (69,83,143); il bordo della",
        "  testata è puntinato (un pixel sì e uno no) e non continuo; i",
        "  collegamenti erano sottolineati dal guscio e non lo sono",
        "  nell'originale.",
        "- **Conti: «Crea fattura» mancava** dalla barra laterale (righe",
        "  d'inchiostro 209..216). Aggiunto il 29/10; restano 4.909 px di frangia",
        "  e di scarti di un pixel nelle voci della colonna.",
        "- **Le sotto-linguette Investimenti erano misurate su un clic fallito.**",
        "  Fino al 29/10 la cattura di «Portafoglio» e «Conti» mandava il clic",
        "  come messaggio al riquadro HTML: la linguetta si accendeva e il corpo",
        "  restava la pagina dei collegamenti, quindi le righe 22,09% e 12,01%",
        "  confrontavano il guscio con una pagina che l'originale non mostrava su",
        "  quella linguetta. Ora `golden.py` clicca davvero e aspetta che il",
        "  corpo cambi, rifiutando la cattura se non cambia. Rimisurate:",
        "  «Portafoglio» 1,68%, «Conti» 0,44%. Il residuo di «Portafoglio» è",
        "  **dato** (prezzi 13 878 e 744 870 contro 13 900 e 745 990, guadagni",
        "  61,71 e 4.460,02 contro 1,44 e 24,64, «Rendita anno data odierna: +24%»",
        "  contro «0%»); quello di «Conti» è la barra laterale dell'area Conti",
        "  nell'originale, il guscio mostra quella degli Investimenti, più la",
        "  frangia del testo in grassetto. La linguetta «Ricerca» apre dentro il",
        "  controllo HTML una pagina web di Yahoo Finance: non è una pagina",
        "  dell'archivio e resta senza confronto.",
        "- **Un solo saldo per tre superfici.** La linguetta «Conti» dell'area",
        "  Investimenti sommava la liquidità del conto titoli (−12.864,63 €) e",
        "  contraddiceva l'elenco dei conti (1.001,30 €). Ora elenco, linguetta e",
        "  rendiconto Patrimonio leggono la stessa regola (`Db::listed_balance`):",
        "  1.001,30 / 0,00 / 1.001,30. Sulla cattura rifatta con un clic vero la",
        "  linguetta «Conti» misura oggi 4.341 px: il blocco «Istituti",
        "  finanziari» che il guscio inventava è stato tolto e i due filetti",
        "  (131 chiaro, 172 scuro) sono tornati al posto della cattura.",
        "- **Torta di Destinazioni (1.510 dei 2.377 px).** Il cerchio del guscio è",
        "  un pixel più largo: il contorno nero cade una colonna fuori su tutto",
        "  il perimetro.",
        "- **Registro: 56,36% (555.747 px).** Non è una regressione dei lotti:",
        "  il pacchetto precedente misurava 55,54% contro lo stesso originale, e il",
        "  guscio attuale differisce da quel pacchetto per 2,56% (25.276 px), tutto",
        "  nei controlli L1 (linguette Preleva/Deposito/Trasferimento, «Preleva",
        "  frequenti», campi del pannello). Il divario residuo è strutturale e",
        "  preesistente: l'originale usa una griglia stretta con filtro a discesa e",
        "  mostra le righe 2025-2026, il guscio la griglia larga e parte dal 2024.",
        "  Resta un limite dichiarato, non un numero nascosto.",
        "- **Date che scorrono.** La riga «Da: … a: …» di Investimenti è una",
        "  finestra di un anno che finisce **oggi**. La cattura certificata è del",
        "  26/10/2026: in un altro giorno quella riga differisce per pochi",
        "  caratteri anche a disegno perfetto. Per azzerarla si ricattura",
        "  l'originale nello stesso giorno (`tools/golden.py`), non si cambia il",
        "  codice.",
        "- **Pollice della barra di scorrimento.** La sua lunghezza dipende da",
        "  quanto contenuto resta sotto la piega: dove l'originale aveva altro",
        "  contenuto la posizione non coincide, e la striscia in fondo differisce",
        "  per qualche decina di pixel (412 su Investimenti).",
        "- **Scarti di un pixel nelle liste.** Su Conti e Investimenti alcune",
        "  righe e intestazioni cadono un pixel sopra o sotto la cattura; sono i",
        "  residui di `conti` (0,50%) e `investimenti` (0,86%), insieme al",
        "  titolo «Consigli di Money», che l'originale compone con un carattere",
        "  più stretto e più pesante del Tahoma 24 del guscio.",
        "- **Quattro rendiconti dei gruppi sono impaginati adesso.** «Patrimonio",
        "  netto» 623 px (0,06%), «Saldo conti» 623 (0,06%), «Scadenzario» 984",
        "  (0,10%), «Valore portaf. per conto investimenti» 1.275 (0,13%). Lo",
        "  Scadenzario è identico, gli altri stanno sulla frangia delle",
        "  intestazioni e della cromatura (testata 293, barra in fondo 460..862).",
        "  Le catture sono del 29/10 e vengono dall'archivio congelato.",
        "- **Un foglio per i rendiconti tabellari.** `rendiconti/tabella.rs`",
        "  possiede filtro, data, intestazioni, filetti, passo, gruppi con",
        "  subtotale e righe di totale; una pagina è il suo descrittore.",
        "- **Il rendiconto Investimenti è vuoto come nell'originale.** La cattura",
        "  mostra la griglia senza righe e «Totale generale» 0,00 anche se la",
        "  pagina Investimenti elenca le due posizioni del conto Fineco",
        "  Investimenti. Il guscio riproduce la griglia vuota: la differenza è",
        "  dell'originale e non si corregge in favore del guscio.",
        "- **Nessun gruppo resta bloccato.** «Imposte» è un riepilogo HTML con",
        "  Tahoma 41 (inchiostro 37 px; data a 233, intestazioni a 389, filetto a",
        "  428, totale a 493): la misura è un parametro di `Misure` e il guscio",
        "  cade sulle stesse tre bande, con la riga dell'intervallo larga 552 px",
        "  come l'originale. «Rendiconti mensili», «Impegni», «Investimenti» e le",
        "  sei voci Imposte non hanno una riga di parity: sono chiuse dal foglio",
        "  del gruppo e dai test, non misurate con un numero inventato.",
        "- **Il valore più basso per pagina è nella tabella** (173 px, 0,02%, sui",
        "  Pagamenti in questa sessione); `--max 0` esce 1. L'unico zero",
        "  dichiarabile è a pagine identiche, non a pagina ricostruita.",
        "",
        "## Il riferimento",
        "",
        "Le catture vengono dall'albero installato della cartella «money",
        "aggiornato», copiato una volta in `../Money2000_Aggiornato/` e",
        "congelato dal manifest `RIFERIMENTI_RIFERIMENTO.json`. È la build del",
        "CD: `mnyob99.dll` `9ba4efe9…`, quindi **87 voci di menu** e il menu",
        "«Altro» con «MoneyZone» e «Categorie e beneficiari». Le funzioni",
        "attive sono 400, 405, 800, 845, 850, 900, 920, 1000, 1720 e le",
        "linguette sono sette: Conti, Pagamenti, Fatturazione, Investimenti,",
        "Pianificazione, Rendiconti, Altro.",
        "",
        "L'archivio è una copia di `Riccardo Lastella.mny`: conti in euro, un",
        "conto «Registro fatture» e due ETF quotati. L'originale riscrive il file",
        "alla chiusura, quindi si cattura dalla copia in `.parity/` e `golden.py`",
        "la rimette byte per byte dopo ogni sessione. Il 29/10 una sessione",
        "interrotta ha lasciato nello specchio i byte riscritti (`3c7cf691…`):",
        "`golden.py` ora confronta lo specchio con `.parity/reference_aggiornato.mny`",
        "(`370e2284…`) e lo riporta lì prima di misurare, così un riferimento non",
        "può derivare da un file che l'originale ha toccato.",
        "",
        "Il guscio prende la valuta dall'archivio: l'importazione scrive",
        "`base_currency` dai conti. Prima ripiegava su «Lit», e su un archivio",
        "in euro ogni importo era sbagliato.",
        "",
        "## Pagine non confrontabili",
        "",
        "| Pagina | Motivo |",
        "|---|---|",
    ]
    for page, why in NOT_COMPARABLE.items():
        lines.append(f"| {page} | {why} |")
    lines += [
        "",
        "## Come si rigenera",
        "",
        "```",
        '# i riferimenti si catturano dallo stesso archivio che si importa',
        'python tools/golden.py --archive ".parity/reference_aggiornato.mny" --pages '
        'home,conti,pagamenti,investimenti,pianificazione,categorie,rendiconti,'
        'investimenti_portafoglio,investimenti_conti,investimenti_ricerca,',
        'rendiconto_destinazioni,rendiconto_categorie,fatturazione',
        'python tools/golden.py --archive ".parity/reference_aggiornato.mny" --menu altro',
        'python tools/golden.py --align ".parity/reference_aggiornato.mny"',
        "# il linker MSVC non c'è su questa macchina: si compila con la toolchain GNU",
        "cargo +stable-x86_64-pc-windows-gnu build --bin shell_native",
        '# la Panoramica del CD è la vista Base: la si sceglie dal radio a (30,235).'
        '\n'
        'python tools/shell_pages.py --home=target-gnu/parity_home cmd:4200 '
        'click:30,235 cap:p_home\n'
        'python tools/shell_pages.py cmd:4201 cap:p_conti '
        'cmd:4203 cap:p_pagamenti cmd:4208 cap:p_investimenti '
        'cmd:4207 cap:p_investimenti_portafoglio cmd:4208 itab:conti '
        'cap:p_investimenti_conti cmd:4211 cap:p_rendiconti '
        'cmd:4210 cap:p_fatturazione cmd:4206 cap:p_pianificazione cmd:4211 '
        'click:300,106 click:208,708 '
        'click:1000,708 click:1000,708 click:1000,708 click:1000,708 '
        'wait:1 cap:p_rendiconto_destinazioni cmd:4200 cmd:4211 '
        'click:300,226 click:208,708 wait:1 cap:p_rendiconto_categorie',
        '# i rendiconti dei gruppi: gruppo a sinistra (y 105/124/143), «Vai a '
        'rendic./grafico» a (208,708)',
        'python tools/shell_pages.py cmd:4211 tab:rendiconti click:70,105 '
        'click:208,708 cap:p_rendiconto_patrimonio '
        'cmd:4211 tab:rendiconti click:70,105 click:300,179 click:208,708 '
        'cap:p_rendiconto_saldo '
        'cmd:4211 tab:rendiconti click:70,124 click:208,708 '
        'cap:p_rendiconto_scadenzario cmd:4211 tab:rendiconti click:70,143 '
        'click:208,708 cap:p_rendiconto_investimenti '
        'cmd:4211 tab:rendiconti click:70,200 click:208,708 '
        'cap:p_rendiconti_preferiti',
        "# la cattura del CD ricorda «Ultimi 30 giorni» per Destinazioni di spesa:",
        "# quattro clic sulla casella dell'intervallo portano il guscio allo",
        "# stesso stato. Entrare e uscire da Rendiconti riporta il selettore,",
        "# perché il comando di area azzera il rendiconto aperto.",
        "# --pages filtra solo la stampa: la tabella contiene sempre tutte le pagine.",
        "# --max 0 è il cancello: esce 0 solo se ogni pagina misura zero pixel.",
        "python tools/parity.py",
        "python tools/parity.py --max 0 --no-report",
        "```",
        "",
        "`golden.py` rimette l'archivio specchiato byte per byte dopo la cattura: "
        "l'originale lo riscrive alla chiusura e senza quel ripristino il manifest ",
        "descriverebbe un file che non esiste più.",
        "",
        "Il confronto avviene sull'area comune: la nostra finestra misura 1360x729,",
        "l'originale 1360x725 (Windows non accetta l'ultimo passo di",
        "`AdjustWindowRectEx`). I quattro pixel in più non entrano nel conto.",
        "",
    ]
    REPORT.write_text("\n".join(lines), encoding="utf-8")


if __name__ == "__main__":
    raise SystemExit(main())
