"""coerenza.py — i riferimenti incrociati dei dati nuovi, misurati sul file.

Legge un `.mny` con `mny_dump.exe` (le celle vere, non lo schema) e controlla
che i documenti e i piani scritti dal generatore quadrino con l'archivio:

  * fattura/documento (`htrn_3`): quantità × prezzo = imponibile, IVA 22%,
    importo pari al movimento di cassa che lo origina;
  * progetto (`htmi`): somma delle ore e valore ore × tariffa;
  * viaggio (`htrip`): pedaggio/spese pari alla somma delle operazioni del
    periodo sulle categorie di viaggio;
  * prestito (`hstep`): 60 rate, catena `hstepNext` integra, somma pagamenti;
  * rate pagate (`hpmt`): una riga per ogni movimento «Prestito auto», con
    l'importo del movimento e il riferimento a un `htrn` vero;
  * righe fiscali (`htaxline`): una per ogni movimento «Tasse» o «Interessi
    attivi», con il riferimento a un `htrn` vero.

Uso:
  python tools/coerenza.py dataset/mny/dataset_nostro.mny [--db archivio.db]

Esce con 0 se tutti i controlli tornano, 1 altrimenti.
"""

from __future__ import annotations

import argparse
import re
import sqlite3
import subprocess
import sys
from pathlib import Path

RADICE = Path(__file__).resolve().parent.parent
def _binario(nome: str):
    """Il binario di debug, con o senza `.exe` secondo il sistema."""
    for suffisso in (".exe", ""):
        percorso = RADICE / "target" / "debug" / f"{nome}{suffisso}"
        if percorso.exists():
            return percorso
    return RADICE / "target" / "debug" / f"{nome}.exe"


DUMP = _binario("mny_dump")

CELLA = re.compile(r"([A-Za-z0-9_ ]+?)=(Int|Float|Date|Text)\((.*?)\)(?=\s+[A-Za-z0-9_ ]+=|$)")


def righe_da_dump(percorso: Path, tabella: str, limite: int = 4000) -> list[dict[str, object]]:
    """Le righe di una tabella, lette dal dump del nostro lettore."""
    esito = subprocess.run(
        [str(DUMP), str(percorso), tabella, str(limite)],
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
    )
    if esito.returncode != 0:
        raise SystemExit(f"mny_dump ha fallito su {tabella}: {esito.stderr.strip()}")
    righe: list[dict[str, object]] = []
    for linea in esito.stdout.splitlines():
        if not linea.startswith("  ") or "=" not in linea:
            continue
        riga: dict[str, object] = {}
        for nome, tipo, valore in CELLA.findall(linea.strip()):
            # Il separatore fra i campi è uno spazio e il nome lo cattura:
            # senza `strip` la chiave diventerebbe « dHours».
            nome = nome.strip()
            if tipo == "Int":
                riga[nome] = int(valore)
            elif tipo == "Float":
                riga[nome] = float(valore)
            elif tipo == "Date":
                riga[nome] = valore
            else:
                riga[nome] = valore
        if riga:
            righe.append(riga)
    return righe


def centesimi(valore: object) -> int:
    return int(round(float(valore) * 100))  # type: ignore[arg-type]


class Prova:
    def __init__(self) -> None:
        self.esiti: list[tuple[bool, str]] = []

    def verifica(self, condizione: bool, testo: str) -> None:
        self.esiti.append((bool(condizione), testo))

    def stampa(self) -> int:
        falliti = 0
        for ok, testo in self.esiti:
            print(f"  {'ok ' if ok else 'NO '} {testo}")
            if not ok:
                falliti += 1
        print(f"controlli: {len(self.esiti)} · falliti: {falliti}")
        return 0 if falliti == 0 else 1


def main() -> int:
    argomenti = argparse.ArgumentParser()
    argomenti.add_argument("mny", type=Path)
    argomenti.add_argument("--db", type=Path, default=RADICE / "dataset/archivio_completo.db")
    opzioni = argomenti.parse_args()
    percorso: Path = opzioni.mny
    if not percorso.exists():
        raise SystemExit(f"file assente: {percorso}")

    db = sqlite3.connect(opzioni.db)
    prova = Prova()
    print(f"coerenza di {percorso.name}")

    # --- fatture ----------------------------------------------------------
    # In questo formato una fattura è un gruppo di movimenti con lo stesso
    # numero: ogni riga porta imponibile + IVA in `amt` e l'IVA in `amtVat`,
    # e la riga `hpmt` con `htrnInvoice` dice che la fattura è stata incassata.
    # Le righe di fattura si riconoscono dalla categoria del movimento (le
    # categorie «Fatture emesse» e «Fatture ricevute»), non dal memo: il memo
    # porta un'intestazione binaria che non si presta a un confronto testuale.
    nomi_categorie = {
        r.get("hcat"): str(r.get("szFull") or "").strip('"')
        for r in righe_da_dump(percorso, "hcat")
    }
    categorie_fattura = {
        h
        for h, nome in nomi_categorie.items()
        if nome in ("Fatture emesse", "Fatture ricevute")
    }
    movimenti_fattura = {
        r["htrn"]: r
        for r in righe_da_dump(percorso, "htrn")
        if r.get("hcat") in categorie_fattura and r.get("szId")
    }
    gruppi: dict[str, list[dict[str, object]]] = {}
    for riga in movimenti_fattura.values():
        gruppi.setdefault(str(riga.get("szId") or ""), []).append(riga)
    prova.verifica(
        len(gruppi) > 0 and all(len(v) == 2 for v in gruppi.values()),
        f"fatture: {len(gruppi)} fatture, ognuna con le sue 2 righe di movimento"
        f" ({len(movimenti_fattura)} movimenti)",
    )
    iva_ok_fatture = 0
    totale_fatture = 0
    for righe_fattura in gruppi.values():
        for riga in righe_fattura:
            lordo = centesimi(riga.get("amt", 0))
            iva = centesimi(riga.get("amtVat", 0))
            imponibile = lordo - iva
            # Le aliquote che il registro usa davvero: ordinaria, ridotta,
            # minima e esente (0%). Lo zero è un valore valido, non l'assenza
            # di aliquota, quindi si confronta per identità e non per verità.
            aliquote = {22: 22, 10: 10, 4: 4, 0: 0}
            aliquota = aliquote.get(round(iva * 100 / imponibile) if imponibile else None)
            if aliquota is not None and abs(iva - round(imponibile * aliquota / 100)) <= 1:
                iva_ok_fatture += 1
        totale_fatture += sum(centesimi(r.get("amt", 0)) for r in righe_fattura)
    prova.verifica(
        iva_ok_fatture == len(movimenti_fattura),
        f"fatture: IVA al 22%, 10%, 4% o esente su {iva_ok_fatture}/{len(movimenti_fattura)} righe",
    )
    incassi = [r for r in righe_da_dump(percorso, "hpmt") if r.get("htrnInvoice")]
    incassato = sum(abs(centesimi(r.get("amt", 0))) for r in incassi)
    fatture_pagate = {}
    for righe_fattura in gruppi.values():
        if any(r.get("htrn") in {x.get("htrnInvoice") for x in incassi} for r in righe_fattura):
            fatture_pagate[str(righe_fattura[0].get("szId"))] = sum(
                abs(centesimi(r.get("amt", 0))) for r in righe_fattura
            )
    prova.verifica(
        len(incassi) == len(fatture_pagate)
        and incassato == sum(fatture_pagate.values()),
        f"fatture: {len(incassi)} incassi in hpmt per {incassato / 100:.2f} EUR,"
        f" ognuno pari al totale della sua fattura",
    )

    # --- documento dietro una spesa -------------------------------------
    documenti = [r for r in righe_da_dump(percorso, "htrn_3") if r.get("htrn")]
    movimenti = {
        r["htrn"]: r
        for r in righe_da_dump(percorso, "htrn")
        if r.get("htrn") is not None
    }
    quadrano = 0
    iva_ok = 0
    cassa_ok = 0
    for documento in documenti:
        imponibile = centesimi(documento.get("amtTotal", 0))
        unitario = centesimi(documento.get("dPriceProd", 0)) * float(documento.get("qtyProd", 0))
        if abs(unitario - imponibile) <= 2:
            quadrano += 1
        if iva_quadra(documento, imponibile):
            iva_ok += 1
        movimento = movimenti.get(documento["htrn"])
        if movimento is not None and abs(abs(centesimi(movimento.get("amt", 0))) - imponibile) <= 2:
            cassa_ok += 1
    prova.verifica(bool(documenti), f"htrn_3: {len(documenti)} documenti")
    prova.verifica(
        quadrano == len(documenti),
        f"htrn_3: quantita x prezzo = imponibile su {quadrano}/{len(documenti)}",
    )
    prova.verifica(
        iva_ok == len(documenti),
        f"htrn_3: IVA 22% calcolata su {iva_ok}/{len(documenti)}",
    )
    prova.verifica(
        cassa_ok == len(documenti),
        f"htrn_3: imponibile = movimento di cassa su {cassa_ok}/{len(documenti)}",
    )

    # --- progetto e ore --------------------------------------------------
    ore = [r for r in righe_da_dump(percorso, "htmi") if r.get("htmi")]
    totale_ore = sum(float(r.get("dHours", 0)) for r in ore)
    valore = sum(float(r.get("dHours", 0)) * float(r.get("dRate", 0)) for r in ore)
    prova.verifica(bool(ore), f"htmi: {len(ore)} voci, {totale_ore:.1f} ore")
    prova.verifica(
        abs(totale_ore - 11.5) < 1e-9 and abs(valore - 287.5) < 0.01,
        f"htmi: ore x tariffa = {valore:.2f} EUR su {totale_ore:.1f} ore",
    )

    # --- viaggi ----------------------------------------------------------
    viaggi = [r for r in righe_da_dump(percorso, "htrip") if r.get("htrip")]
    categorie = {
        r[0]
        for r in db.execute(
            "select id from categories where name in ('Tempo libero','Ristoranti','Carburante','Albergo')"
        )
    }
    spese_ok = 0
    for viaggio in viaggi:
        dal, al = viaggio.get("dtStart"), viaggio.get("dtEnd")
        atteso = db.execute(
            "select coalesce(sum(abs(amount)),0) from transactions "
            "where date between ? and ? and category_id in (%s)"
            % ",".join("?" * len(categorie)),
            (dal, al, *categorie),
        ).fetchone()[0]
        if spese_quadrano(viaggio, atteso):
            spese_ok += 1
    prova.verifica(bool(viaggi), f"htrip: {len(viaggi)} viaggi")
    prova.verifica(
        spese_ok == len(viaggi),
        f"htrip: spese = somma delle operazioni del periodo su {spese_ok}/{len(viaggi)}",
    )

    # --- piano del prestito ---------------------------------------------
    rate = [r for r in righe_da_dump(percorso, "hstep") if r.get("hstep")]
    # Un archivio senza righe `hstep` non ha piano: il difetto si dichiara con
    # un controllo fallito, non morendo sull'indice (era un IndexError).
    catena = (
        all(
            rate[i].get("hstepNext") == rate[i + 1].get("hstep")
            for i in range(len(rate) - 1)
        )
        and rate[-1].get("hstepNext") in (0, None)
        if rate
        else False
    )
    rate_pagate_importi = [centesimi(r.get("amtPayment", 0)) for r in rate]
    capitale, tasso, mesi = db.execute(
        "select principal, annual_rate, months from loan_terms where account_id=5"
    ).fetchone()
    # La rata del piano deve essere l'annualità di capitale e tasso del
    # prestito: è il legame fra `hstep` e le condizioni scritte sul conto.
    interesse = tasso / 1200.0
    attesa = round(capitale * interesse / (1 - (1 + interesse) ** -mesi))
    prova.verifica(len(rate) == mesi, f"hstep: {len(rate)} rate = {mesi} mesi del prestito")
    prova.verifica(catena, "hstep: catena hstepNext integra dalla prima all'ultima")
    if rate_pagate_importi:
        prova.verifica(
            abs(rate_pagate_importi[0] - attesa) <= 1,
            f"hstep: rata {rate_pagate_importi[0] / 100:.2f} EUR = annualità di "
            f"{capitale / 100:.2f} EUR al {tasso:.2f}% ({attesa / 100:.2f} EUR)",
        )
        costante = len(set(rate_pagate_importi[:-1])) == 1
        prova.verifica(
            costante,
            f"hstep: rata costante {rate_pagate_importi[0] / 100:.2f} EUR sulle prime {len(rate) - 1} rate",
        )
    else:
        prova.verifica(
            False,
            f"hstep: rata {attesa / 100:.2f} EUR attesa, nessuna riga hstep nel file",
        )

    # --- rate pagate ------------------------------------------------------
    pagamenti = db.execute(
        "select count(*), coalesce(sum(abs(amount)),0) from transactions where category_id=270"
    ).fetchone()
    # Le righe `hpmt` sono di due tipi: le rate del prestito puntano al
    # movimento con `htrnPmt`, gli incassi delle fatture con `htrnInvoice`.
    rate_pagate = [r for r in righe_da_dump(percorso, "hpmt") if r.get("htrnPmt")]
    somma_pagata = sum(centesimi(r.get("amt", 0)) for r in rate_pagate)
    riferimenti = all(r.get("htrnPmt") in movimenti for r in rate_pagate)
    prova.verifica(
        len(rate_pagate) == pagamenti[0],
        f"hpmt: {len(rate_pagate)} rate pagate = {pagamenti[0]} movimenti «Prestito auto»",
    )
    prova.verifica(
        somma_pagata == pagamenti[1],
        f"hpmt: somma {somma_pagata / 100:.2f} EUR = {pagamenti[1] / 100:.2f} EUR dell'archivio",
    )
    prova.verifica(riferimenti, "hpmt: ogni rata punta a un movimento htrn vero")

    # --- righe fiscali ----------------------------------------------------
    fiscali = db.execute(
        "select count(*), coalesce(sum(abs(amount)),0) from transactions where category_id in (280,102)"
    ).fetchone()
    righe_fiscali = [r for r in righe_da_dump(percorso, "htaxline") if r.get("htaxline")]
    riferimenti_fiscali = all(r.get("txn") in movimenti for r in righe_fiscali)
    prova.verifica(
        len(righe_fiscali) == fiscali[0],
        f"htaxline: {len(righe_fiscali)} righe = {fiscali[0]} movimenti fiscali",
    )
    prova.verifica(riferimenti_fiscali, "htaxline: ogni riga punta a un movimento htrn vero")

    # --- frazionamento ----------------------------------------------------
    fraziamenti = [r for r in righe_da_dump(percorso, "hss") if r.get("hss")]
    prova.verifica(
        len(fraziamenti) == 1,
        f"hss: {len(fraziamenti)} frazionamenti nell'archivio",
    )
    if fraziamenti:
        frazionamento = fraziamenti[0]
        prima = int(frazionamento.get("cshrPre", 0))
        dopo = int(frazionamento.get("cshrPost", 0))
        quote_titolo = sum(
            float(r.get("qty", 0))
            for r in righe_da_dump(percorso, "hlot")
            if r.get("hlot") and r.get("hsec") == 1 and not r.get("dtClose")
        )
        prova.verifica(
            dopo == 2 * prima,
            f"hss: {dopo} quote dopo il frazionamento = 2 x {prima} prima",
        )
        prova.verifica(
            abs(quote_titolo - dopo) < 1e-6,
            f"hss: le quote dopo il frazionamento = {quote_titolo:.0f} dei lotti",
        )
        estratti_split = [
            r
            for r in righe_da_dump(percorso, "hstmt")
            if r.get("hstmt") and r.get("cshrPost")
        ]
        prova.verifica(
            len(estratti_split) == 1
            and int(estratti_split[0]["cshrPre"]) == prima
            and int(estratti_split[0]["cshrPost"]) == dopo,
            "hstmt: la riga di frazionamento porta le stesse quote di hss",
        )

    # --- titolo a scadenza ------------------------------------------------
    obbligazioni = [
        r for r in righe_da_dump(percorso, "hsec") if r.get("hsec") and r.get("dtMaturity")
    ]
    prova.verifica(
        len(obbligazioni) == 1,
        f"hsec: {len(obbligazioni)} titoli con data di scadenza",
    )
    if obbligazioni:
        scadenza = obbligazioni[0]["dtMaturity"]
        posizioni_scadenza = [
            r for r in righe_da_dump(percorso, "hposstmt") if r.get("dtMaturity")
        ]
        prova.verifica(
            bool(posizioni_scadenza)
            and all(r["dtMaturity"] == scadenza for r in posizioni_scadenza),
            f"hposstmt: la scadenza della posizione è quella del titolo ({scadenza})",
        )
        acquisti = [
            r for r in righe_da_dump(percorso, "hstmt") if r.get("hstmt") and r.get("amtPar")
        ]
        prova.verifica(
            len(acquisti) == 1
            and acquisti[0]["dtMaturity"] == scadenza
            and abs(float(acquisti[0]["amtPar"]) - float(acquisti[0]["qty"]) * 1000.0) < 0.01,
            "hstmt: nominale = quantità x 1.000 EUR e scadenza = quella del titolo",
        )

    # --- lotto chiuso -----------------------------------------------------
    lotti = [r for r in righe_da_dump(percorso, "hlot") if r.get("hlot")]
    chiusi = [r for r in lotti if r.get("dtClose")]
    aperti = [r for r in lotti if not r.get("dtClose")]
    prova.verifica(len(chiusi) == 1, f"hlot: {len(chiusi)} lotti chiusi da una vendita")
    if chiusi:
        chiuso = chiusi[0]
        vendita = movimenti.get(int(chiuso.get("htrnSell", 0)))
        prova.verifica(
            vendita is not None and vendita.get("dt") == chiuso.get("dtSell"),
            "hlot: il lotto chiuso punta al movimento di vendita con la stessa data",
        )
        prova.verifica(
            chiuso.get("dtClose") == chiuso.get("dtSell"),
            f"hlot: lotto chiuso il {chiuso.get('dtClose')} con la vendita",
        )
        quote_aperti = sum(
            float(r.get("qty", 0))
            for r in aperti
            if r.get("hsec") == chiuso.get("hsec")
        )
        prova.verifica(
            abs(quote_aperti - 240.0) < 1e-9,
            f"hlot: le quote chiuse non entrano nella posizione ({quote_aperti:.0f} aperte)",
        )

    # --- criteri delle viste ----------------------------------------------
    # Ogni vista salvata porta il blocco dei suoi criteri e la vista
    # contenitore richiama la figlia con `hviewSub`. I `hitm` sono gli id del
    # catalogo dei campi del formato (negativi), non handle di questo file:
    # gli stessi valori stanno in ogni archivio di Money.
    viste = {r.get("hview") for r in righe_da_dump(percorso, "hview")}
    criteri = [r for r in righe_da_dump(percorso, "hcrit") if r.get("hcrit")]
    orfani = [r for r in criteri if r.get("hview") not in viste]
    prova.verifica(
        bool(criteri) and not orfani,
        f"hcrit: {len(criteri)} criteri, ognuno su una vista che esiste",
    )
    collegamenti = [r for r in criteri if r.get("hviewSub")]
    prova.verifica(
        len(collegamenti) == 1 and collegamenti[0].get("hviewSub") in viste,
        "hcrit: la vista contenitore richiama una sottovista che esiste",
    )
    contenitore = next(
        (
            r
            for r in righe_da_dump(percorso, "hview")
            if r.get("hview") == (collegamenti[0].get("hview") if collegamenti else None)
        ),
        None,
    )
    prova.verifica(
        contenitore is not None and contenitore.get("hitmPool") == -4036,
        "hview: la vista contenitore usa il pool standard (-4036)",
    )
    campi_vista = [r for r in criteri if r.get("ifc") is not None and not r.get("hviewSub")]
    catena = [r.get("ifc") for r in campi_vista if r.get("hview") == 2]
    prova.verifica(
        catena == list(range(7)),
        f"hcrit: la vista dei conti ha i 7 criteri in catena (ifc 0..6), trovati {catena}",
    )
    catalogo = all(
        r.get("hitm") is None or r.get("hitm") in (-262078708, -262078466, -262078480, -264437762)
        for r in criteri
    )
    prova.verifica(
        catalogo,
        "hcrit: i campi dei criteri sono id del catalogo del formato",
    )

    return prova.stampa()


def iva_quadra(documento: dict[str, object], imponibile: int) -> bool:
    """L'IVA della riga è il 22% dell'imponibile, arrotondata al centesimo."""
    return abs(centesimi(documento.get("amtTax", 0)) - round(imponibile * 22 / 122)) <= 2


def spese_quadrano(viaggio: dict[str, object], atteso: int) -> bool:
    return abs(centesimi(viaggio.get("amtFees", 0)) - atteso) <= 2


if __name__ == "__main__":
    sys.exit(main())
