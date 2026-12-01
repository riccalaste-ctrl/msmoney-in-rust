# -*- coding: utf-8 -*-
"""Fixture demo per le catture del redesign.

Crea una copia di un archivio di prova e la popola con dati realistici per le
superfici che nell'archivio certificato sono vuote: fatture, clienti/fornitori,
registro IVA, prodotti, beneficiari e scadenze. Aggiunge anche un prestito
reale, così il grafico del capitale residuo non è più solo l'esempio della
pagina vuota.

L'archivio sorgente non viene mai modificato: si legge, si copia e si lavora
solo sulla copia. La destinazione predefinita è
``target-gnu/redesign_demo/money.db``; lo script rifiuta di sovrascrivere un
database che non stia in una cartella ``redesign*``.

Uso:
    python tools/redesign_demo_fixture.py
    python tools/shell_pages.py --home=target-gnu/redesign_demo \
        --out=screenshots/final_redesign_demo ...

Il riepilogo scritto accanto alla copia (``fixture_manifest.json``) contiene i
conteggi e i totali attesi: serve a confrontare le KPI delle catture con i dati
realmente inseriti.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import shutil
import sqlite3
import sys
from datetime import date
from decimal import Decimal, ROUND_HALF_UP
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT_BASE = ROOT / "target-gnu" / "dialoghi_audit" / "money.db"
DEFAULT_OUT = ROOT / "target-gnu" / "redesign_demo" / "money.db"

# Il mese dell'archivio di prova: le scadenze e le fatture stanno qui attorno.
TODAY = date(2000, 8, 31)


def cents(lira: int | float) -> int:
    """Lire -> centesimi, la rappresentazione usata da `Money`.

    Le voci di catalogo restano intere; la rata del mutuo usa i centesimi
    esatti del piano di ammortamento, così scadenze e prestito non divergono.
    """
    return q(Decimal(str(lira)) * 100)


def q(value: Decimal) -> int:
    return int(value.quantize(Decimal("1"), rounding=ROUND_HALF_UP))


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for block in iter(lambda: handle.read(1 << 20), b""):
            digest.update(block)
    return digest.hexdigest()


# ------------------------------------------------------------------ anagrafica
# (nome, partita IVA, codice fiscale, email, fornitore)
PARTIES = [
    ("Studio Legale Marchetti & Associati", "01234567890", "MRCMRC70A01F205X", "amministrazione@marchettilex.it", 0),
    ("Albarelli Software S.p.A.", "02345678901", "ALBRLS80B02F205Y", "fatture@albarelli-software.it", 0),
    ("Farmacia Centrale del Corso", "03456789012", "FRMCNT55C03F205Z", "ordini@farmaciacentrale.it", 0),
    ("Caffè Letterario Aurora", "04567890123", "CFFLTT60D04F205W", "contabilita@auroracaffe.it", 0),
    ("Fondazione Teatro Comunale", "05678901234", "FNDTTR65E05F205V", "biglietteria@teatrocomunale.it", 0),
    ("Azienda Agricola Valle Verde", "06789012345", "AZNGRC70F06F205U", "info@valleverde.it", 0),
    ("Palestra Forma Viva", "07890123456", "PLSFRM75G07F205T", "segreteria@formaviva.it", 0),
    ("Libreria Il Segnalibro", "08901234567", "LBRSNL80H08F205S", "ordini@ilsegnalibro.it", 0),
    ("Studio Dentistico Bianchi", "09012345678", "STDBNC85I09F205R", "studio@dentistabianchi.it", 0),
    ("Condominio Via Roma 42", "10123456789", "CNDRMR90L10F205Q", "amministratore@condominioroma42.it", 0),
    ("Hotel Bellavista", "11234567890", "HTLBLL95M11F205P", "direzione@hotelbellavista.it", 0),
    ("Officina Meccanica Rossi", "12345678901", "FFCMRC00N12F205O", "officina.rossi@meccanica.it", 0),
    ("Forniture Ufficio Lombardia S.r.l.", "23456789012", "FRNUFF10P13F205N", "fatture@forniturelombardia.it", 1),
    ("Enel Energia S.p.A.", "34567890123", "ENLNRG20Q14F205M", "clienti@enelenergia.it", 1),
    ("Fastweb S.p.A.", "45678901234", "FSTWBC30R15F205L", "fatture@fastweb.it", 1),
    ("EDISON Energia", "56789012345", "DSNNRG40S16F205K", "servizioclienti@edison.it", 1),
    ("Cartotecnica Padana", "67890123456", "CRTPDN50T17F205J", "ordini@cartotecnicapadana.it", 1),
    ("Distribuzione Informatica Meridionale S.p.A.", "78901234567", "DSTNFR60U18F205I", "fatture@diminformatica.it", 1),
    ("Assicurazioni Generali", "89012345678", "SSGGRL70V19F205H", "agenzia@generali.it", 1),
    ("Manutenzione Edifici Conti", "90123456789", "MNTDBC80W20F205G", "interventi@ediliconti.it", 1),
    ("Tipografia Moderna", "01234567801", "TPGMDR90X21F205F", "preventivi@tipografiamoderna.it", 1),
    ("Trasporti Veloci Espressi S.r.l.", "12345678902", "TRSVLC00Y22F205E", "spedizioni@trasportiveloci.it", 1),
    ("Arredamenti Contract Italia", "23456789013", "ARRCNT10Z23F205D", "progetti@contractitalia.it", 1),
    ("Servizi Pulizia Aurora", "34567890124", "SRVPLZ20A24F205C", "contratti@puliziaaurora.it", 1),
    ("Telecom Italia", "45678901235", "TLCITL30B25F205B", "fatture@telecomitalia.it", 1),
    ("Acqua Pubblica", "56789012346", "ACQPPB40C26F205A", "utenze@acquapubblica.it", 1),
    ("Studio Commercialista Riva", "67890123457", "STCCMR50D27F205Z", "studio@commercialistariva.it", 1),
    ("Cancelleria Online", "78901234568", "CNCLLN60E28F205Y", "ordini@cancelleriaonline.it", 1),
]

# (tipo, soggetto, numero, data, scadenza, pagata, righe)
# riga = (descrizione, quantità, prezzo unitario in lire, IVA %)
INVOICES = [
    ("sale", "Studio Legale Marchetti & Associati", "1999/012", "1999-12-20", "2000-01-19", 1,
     [("Consulenza archivistica annuale", 1, 3_800_000, 22)]),
    ("purchase", "Forniture Ufficio Lombardia S.r.l.", "1999/101", "1999-11-15", "1999-12-15", 1,
     [("Carta per archivi", 40, 11_500, 22)]),
    ("sale", "Albarelli Software S.p.A.", "2000/001", "2000-02-10", "2000-03-12", 1,
     [("Consulenza software gestionale", 1, 4_500_000, 22),
      ("Formazione utenti", 2, 750_000, 22)]),
    ("purchase", "Enel Energia S.p.A.", "2000/101", "2000-02-14", "2000-03-15", 1,
     [("Energia elettrica febbraio", 1, 480_000, 10),
      ("Oneri di sistema", 1, 65_000, 10)]),
    ("sale", "Farmacia Centrale del Corso", "2000/002", "2000-02-18", "2000-03-19", 1,
     [("Sistema magazzino farmacia", 1, 6_200_000, 22)]),
    ("purchase", "Forniture Ufficio Lombardia S.r.l.", "2000/102", "2000-02-28", "2000-03-29", 1,
     [("Carta A4", 50, 12_000, 22),
      ("Toner compatibile", 8, 185_000, 22)]),
    ("sale", "Caffè Letterario Aurora", "2000/003", "2000-03-02", "2000-04-01", 1,
     [("Registratore di cassa", 1, 2_400_000, 22),
      ("Installazione e configurazione", 1, 350_000, 22)]),
    ("purchase", "Fastweb S.p.A.", "2000/103", "2000-03-10", "2000-04-09", 1,
     [("Canone internet ufficio", 1, 220_000, 22)]),
    ("sale", "Caffè Letterario Aurora", "2000/004", "2000-03-15", "2000-04-14", 0,
     [("Assistenza POS", 1, 650_000, 22)]),
    ("purchase", "Cartotecnica Padana", "2000/104", "2000-03-24", "2000-04-23", 0,
     [("Brochure pieghevoli", 1000, 1_200, 22)]),
    ("sale", "Fondazione Teatro Comunale", "2000/005", "2000-03-28", "2000-04-27", 1,
     [("Biglietteria online", 1, 9_800_000, 22),
      ("Modulo stampa abbonamenti", 1, 1_250_000, 22)]),
    ("sale", "Azienda Agricola Valle Verde", "2000/006", "2000-04-05", "2000-05-05", 1,
     [("Sito e catalogo prodotti", 1, 3_600_000, 22),
      ("Servizio fotografico", 12, 45_000, 22)]),
    ("purchase", "Distribuzione Informatica Meridionale S.p.A.", "2000/105", "2000-04-11", "2000-05-11", 1,
     [("Server reparto", 1, 4_800_000, 22),
      ("Configurazione e consegna", 1, 320_000, 22)]),
    ("sale", "Palestra Forma Viva", "2000/007", "2000-04-19", "2000-05-19", 0,
     [("Gestione iscrizioni", 1, 5_400_000, 22)]),
    ("purchase", "Assicurazioni Generali", "2000/106", "2000-04-27", "2000-05-27", 1,
     [("Polizza RC professionale", 1, 1_250_000, 0)]),
    ("sale", "Libreria Il Segnalibro", "2000/008", "2000-05-03", "2000-06-02", 1,
     [("E-commerce libri", 1, 7_200_000, 22),
      ("Assistenza primo anno", 1, 980_000, 22)]),
    ("purchase", "Manutenzione Edifici Conti", "2000/107", "2000-05-15", "2000-06-14", 1,
     [("Manutenzione sede", 1, 900_000, 22)]),
    ("sale", "Studio Dentistico Bianchi", "2000/009", "2000-05-22", "2000-06-21", 0,
     [("Cartella clinica elettronica", 1, 11_500_000, 22),
      ("Migrazione dati pazienti", 1, 1_450_000, 22)]),
    ("purchase", "Tipografia Moderna", "2000/108", "2000-05-30", "2000-06-29", 0,
     [("Biglietti da visita", 500, 800, 22)]),
    ("sale", "Hotel Bellavista", "2000/010", "2000-06-07", "2000-07-07", 1,
     [("Prenotazioni online", 1, 6_800_000, 22),
      ("Formazione reception", 2, 380_000, 22)]),
    ("purchase", "Trasporti Veloci Espressi S.r.l.", "2000/109", "2000-06-12", "2000-07-12", 1,
     [("Trasporto attrezzature", 1, 680_000, 22)]),
    ("sale", "Condominio Via Roma 42", "2000/011", "2000-06-21", "2000-07-21", 0,
     [("Portale condominiale", 1, 2_900_000, 22)]),
    ("purchase", "Arredamenti Contract Italia", "2000/110", "2000-06-26", "2000-07-26", 0,
     [("Sedute ergonomiche", 6, 420_000, 22),
      ("Tavoli operativi", 3, 580_000, 22)]),
    ("sale", "Officina Meccanica Rossi", "2000/012", "2000-07-04", "2000-08-03", 0,
     [("Gestione officina", 1, 4_100_000, 22)]),
    ("purchase", "Servizi Pulizia Aurora", "2000/111", "2000-07-10", "2000-08-09", 1,
     [("Pulizia uffici luglio", 1, 750_000, 22)]),
    ("sale", "Farmacia Centrale del Corso", "2000/013", "2000-07-18", "2000-08-17", 0,
     [("Assistenza annuale", 1, 1_800_000, 22)]),
    ("purchase", "Telecom Italia", "2000/112", "2000-07-25", "2000-08-24", 0,
     [("Telefonia ufficio", 1, 390_000, 22)]),
    ("sale", "Studio Legale Marchetti & Associati", "2000/014", "2000-08-02", "2000-09-01", 0,
     [("Aggiornamento normativo", 1, 3_200_000, 22)]),
    ("purchase", "Acqua Pubblica", "2000/113", "2000-08-08", "2000-09-07", 0,
     [("Acqua e fognatura", 1, 310_000, 10)]),
    ("sale", "Caffè Letterario Aurora", "2000/015", "2000-08-16", "2000-09-15", 0,
     [("Manutenzione POS", 1, 650_000, 22)]),
    ("sale_credit", "Caffè Letterario Aurora", "2000/001C", "2000-08-20", "2000-08-20", 1,
     [("Storno installazione POS", 1, 350_000, 22)]),
    ("purchase", "Studio Commercialista Riva", "2000/114", "2000-08-22", "2000-09-21", 0,
     [("Consulenza fiscale", 1, 1_400_000, 22)]),
    ("purchase_credit", "Forniture Ufficio Lombardia S.r.l.", "2000/101C", "2000-08-25", "2000-08-25", 1,
     [("Reso toner", 1, 185_000, 22)]),
]

PRODUCTS = [
    ("Consulenza software gestionale", "ora", 125_000, 22),
    ("Sviluppo modulo personalizzato", "giorno", 850_000, 22),
    ("Assistenza telefonica", "ora", 65_000, 22),
    ("Formazione utenti", "sessione", 300_000, 22),
    ("Installazione e configurazione", "intervento", 350_000, 22),
    ("Manutenzione annuale", "anno", 1_800_000, 22),
    ("Licenza software base", "licenza", 480_000, 22),
    ("Licenza software professionale", "licenza", 1_250_000, 22),
    ("Server dipartimentale", "unità", 4_800_000, 22),
    ("Postazione di lavoro completa", "unità", 1_950_000, 22),
    ("Monitor 21 pollici", "unità", 780_000, 22),
    ("Stampante laser multifunzione", "unità", 1_150_000, 22),
    ("Toner compatibile alta capacità", "confezione", 185_000, 22),
    ("Carta riciclata A4", "pacco", 12_000, 22),
    ("Registratore di cassa fiscale", "unità", 2_400_000, 22),
    ("Lettore barcode senza fili", "unità", 145_000, 22),
    ("Sito web vetrina", "progetto", 3_600_000, 22),
    ("E-commerce completo", "progetto", 7_200_000, 22),
    ("Servizio fotografico prodotti", "scatto", 45_000, 22),
    ("Hosting e dominio", "anno", 180_000, 22),
    ("Polizza RC professionale", "anno", 1_250_000, 0),
    ("Pulizia uffici", "mese", 750_000, 22),
    ("Trasporto e consegna", "intervento", 680_000, 22),
    ("Consulenza fiscale", "ora", 140_000, 22),
    ("Brochure pieghevole", "migliaio", 1_200, 22),
    ("Biglietti da visita", "confezione", 80_000, 22),
]

# (conto, data, importo in lire, soggetto, categoria, memo)
TRANSACTIONS = [
    (2, "2000-08-10", 4_500_000, "Studio Legale Marchetti & Associati", 154, "Saldo consulenza"),
    (2, "2000-08-05", -3_200_000, "Forniture Ufficio Lombardia S.r.l.", 219, "Ordine materiali"),
    (2, "2000-07-27", 8_500_000, "Stipendio Studio Marchetti", 154, "Compenso mensile"),
    (2, "2000-07-15", -480_000, "Enel Energia S.p.A.", 162, "Bolletta energia"),
    (2, "2000-07-12", -220_000, "Fastweb S.p.A.", 172, "Canone internet"),
    (2, "2000-06-30", -2_500_000, "Affitto Studio Brera", 166, "Canone luglio"),
    (2, "2000-06-20", 6_200_000, "Farmacia Centrale del Corso", 154, "Saldo sistema magazzino"),
    (2, "2000-06-05", -350_000, "Studio Commercialista Riva", 219, "Consulenza trimestrale"),
    (2, "2000-05-18", 9_800_000, "Fondazione Teatro Comunale", 151, "Biglietteria online"),
    (2, "2000-05-09", -750_000, "Servizi Pulizia Aurora", 198, "Pulizia uffici"),
    (2, "2000-04-22", -1_250_000, "Assicurazioni Generali", 196, "Polizza RC"),
    (2, "2000-04-08", 3_600_000, "Azienda Agricola Valle Verde", 154, "Sito e catalogo"),
    (2, "2000-03-19", -680_000, "Trasporti Veloci Espressi S.r.l.", 196, "Trasporto attrezzature"),
    (2, "2000-03-02", -310_000, "Acqua Pubblica", 168, "Acqua e fognatura"),
    (2, "2000-02-14", 11_500_000, "Studio Dentistico Bianchi", 154, "Acconto cartella clinica"),
    (2, "2000-02-03", -900_000, "Manutenzione Edifici Conti", 198, "Manutenzione sede"),
]

# (conto, scadenza, importo in lire, soggetto, categoria, ricorrenza, ogni, giorno, memo)
SCHEDULED = [
    (2, "2000-06-01", -2_500_000, "Affitto Studio Brera", 166, "monthly", 1, 1, "Canone studio"),
    (2, "2000-06-12", -480_000, "Enel Energia S.p.A.", 162, "monthly", 1, 12, "Bolletta energia"),
    (2, "2000-06-15", -220_000, "Fastweb S.p.A.", 172, "monthly", 1, 15, "Internet ufficio"),
    (2, "2000-06-20", -450_000, "Canone software gestionale", 219, "monthly", 1, 20, "Licenza mensile"),
    (2, "2000-06-25", -390_000, "Telecom Italia", 172, "monthly", 1, 25, "Telefonia"),
    (2, "2000-06-28", -750_000, "Servizi Pulizia Aurora", 198, "monthly", 1, 28, "Pulizia uffici"),
    (2, "2000-07-01", -136_257.57, "Rata mutuo casa", 230, "monthly", 1, 1, "Rata mutuo"),
    (2, "2000-07-05", -350_000, "Forniture Ufficio Lombardia S.r.l.", 219, "monthly", 1, 5, "Materiali di consumo"),
    (2, "2000-07-08", -310_000, "Acqua Pubblica", 168, "monthly", 2, 8, "Acqua e fognatura"),
    (2, "2000-07-10", -1_400_000, "Studio Commercialista Riva", 219, "quarterly", 1, 10, "Consulenza fiscale"),
    (2, "2000-07-27", 8_500_000, "Stipendio Studio Marchetti", 154, "monthly", 1, 27, "Compenso mensile"),
    (2, "2000-09-01", 8_500_000, "Albarelli Software S.p.A.", 151, "quarterly", 1, 1, "Saldo progetto"),
    (2, "2000-09-05", -680_000, "Trasporti Veloci Espressi S.r.l.", 196, "none", 1, 5, "Trasporto attrezzature"),
    (2, "2000-09-08", 1_200_000, "Bonifico da Paola Frassi", 139, "none", 1, 8, "Rimborso spese"),
    (2, "2000-09-10", -2_520_000, "Arredamenti Contract Italia", 198, "none", 1, 10, "Sedute e tavoli"),
    (2, "2000-09-12", 9_800_000, "Fondazione Teatro Comunale", 151, "yearly", 1, 12, "Canone biglietteria"),
    (2, "2000-09-15", -4_800_000, "Distribuzione Informatica Meridionale S.p.A.", 219, "quarterly", 1, 15, "Server reparto"),
    (2, "2000-09-18", 1_250_000, "Rimborso assicurazione", 139, "none", 1, 18, "Rimborso polizza"),
    (2, "2000-09-20", -1_250_000, "Assicurazioni Generali", 196, "yearly", 1, 20, "Polizza RC"),
    (2, "2000-09-30", -180_000, "Hosting e dominio", 219, "yearly", 1, 30, "Rinnovo annuale"),
    (3, "2000-08-18", 6_200_000, "Farmacia Centrale del Corso", 154, "monthly", 1, 18, "Saldo assistenza"),
    (3, "2000-08-22", 3_200_000, "Studio Legale Marchetti & Associati", 151, "monthly", 1, 22, "Acconto consulenza"),
]


def build_products() -> str:
    rows = []
    for index, (name, unit, price, vat) in enumerate(PRODUCTS, start=1):
        rows.append({
            "id": index,
            "name": name,
            "unit": unit,
            "price": cents(price),
            "vat": vat,
        })
    return json.dumps(rows, ensure_ascii=False, separators=(",", ":"))


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--base", type=Path, default=DEFAULT_BASE)
    parser.add_argument("--out", type=Path, default=DEFAULT_OUT)
    args = parser.parse_args()

    base = args.base.resolve()
    out = args.out.resolve()
    if not base.is_file():
        print(f"archivio base assente: {base}", file=sys.stderr)
        return 1
    if out == base:
        print("la destinazione non può essere l'archivio sorgente", file=sys.stderr)
        return 1
    if "redesign" not in out.parent.name.lower():
        print(
            "destinazione rifiutata: usare una cartella 'redesign*' per non "
            "sovrascrivere un archivio personale",
            file=sys.stderr,
        )
        return 1

    out.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(base, out)

    con = sqlite3.connect(out)
    con.execute("PRAGMA foreign_keys = ON")
    try:
        con.executescript(
            """
            DELETE FROM invoice_payments;
            DELETE FROM invoice_lines;
            DELETE FROM invoices;
            DELETE FROM parties;
            DELETE FROM scheduled_occurrences;
            DELETE FROM scheduled_splits;
            DELETE FROM scheduled;
            """
        )

        party_ids = {}
        for index, (name, vat, tax, email, supplier) in enumerate(PARTIES, start=1):
            con.execute(
                """INSERT INTO parties(id,name,vat_number,tax_code,address,email,supplier,code,hidden)
                   VALUES(?,?,?,?,?,?,?,?,0)""",
                (index, name, vat, tax, "", email, supplier, f"C{index:03d}"),
            )
            party_ids[name] = index

        # Il catalogo vive nelle impostazioni, non in una tabella.
        con.execute(
            "INSERT OR REPLACE INTO settings(key,value) VALUES('products',?)",
            (build_products(),),
        )
        con.execute(
            "INSERT OR REPLACE INTO settings(key,value) VALUES('inv_company',?)",
            ("Studio Marchetti & Associati",),
        )
        con.execute(
            "INSERT OR REPLACE INTO settings(key,value) VALUES('inv_terms','30')",
        )
        con.execute(
            "INSERT OR REPLACE INTO settings(key,value) VALUES('seed_source',?)",
            ("Cifra — fixture redesign (demo isolata)",),
        )

        # Tre tipi di titolo: la ciambella e le barre hanno più di una voce.
        for security_id, kind in [
            (58, "Obbligazione"),
            (59, "Azione"),
            (60, "Fondo comune"),
            (61, "Azione"),
            (62, "Azione"),
        ]:
            con.execute("UPDATE securities SET kind=? WHERE id=?", (kind, security_id))

        # L'archivio di prova porta il costo di carico uguale al valore di
        # mercato: la colonna «Guadagno» del portafoglio sarebbe tutta vuota e
        # la pagina sembrerebbe un segnaposto. Questi costi ricostruiscono un
        # guadagno realistico senza toccare quote, prezzi o totali di mercato.
        for holding_id, cost_cents in [
            (1, 2_000_000_000),  # BISSO: 24M di mercato, 20M di costo
            (2, 1_600_000_000),  # Microsoft: 19M di mercato, 16M di costo
            (3, 5_000_000_000),  # Fondo comune: 60M di mercato, 50M di costo
            (4, 1_800_000_000),  # Albarelli: 22,5M di mercato, 18M di costo
            (5, 1_600_000_000),  # Servizi T.E.N.: 19M di mercato, 16M di costo
        ]:
            con.execute("UPDATE holdings SET cost_basis=? WHERE id=?", (cost_cents, holding_id))

        monthly = {}
        invoice_totals = {"sales_taxable": 0, "purchases_taxable": 0, "unpaid": 0}
        line_id = 0
        for inv_id, (kind, party, number, issued, due, paid, lines) in enumerate(INVOICES, start=1):
            taxable = 0
            vat = 0
            computed = []
            for description, quantity, unit_price, rate in lines:
                line_taxable = q(Decimal(cents(unit_price)) * Decimal(str(quantity)))
                line_vat = q(Decimal(line_taxable) * Decimal(str(rate)) / Decimal(100))
                taxable += line_taxable
                vat += line_vat
                computed.append((description, quantity, unit_price, rate, line_taxable))
            signed = -1 if kind.endswith("_credit") else 1
            total = (taxable + vat) * signed
            con.execute(
                """INSERT INTO invoices(id,kind,party_id,number,date,due_date,paid,notes,hidden,total_x4,paid_x4)
                   VALUES(?,?,?,?,?,?,?,?,0,?,?)""",
                (
                    inv_id,
                    kind,
                    party_ids.get(party),
                    number,
                    issued,
                    due,
                    1 if paid else 0,
                    "",
                    total * 100,
                    total * 100 if paid else None,
                ),
            )
            for description, quantity, unit_price, rate, line_taxable in computed:
                line_id += 1
                con.execute(
                    """INSERT INTO invoice_lines(id,invoice_id,description,quantity,unit_price,
                                                 vat_rate,unit_price_x4,line_balance_x4,item_code,unit)
                       VALUES(?,?,?,?,?,?,?,?,?,?)""",
                    (
                        line_id,
                        inv_id,
                        description,
                        quantity,
                        cents(unit_price),
                        rate,
                        cents(unit_price) * 100,
                        line_taxable * 100,
                        "",
                        "unità",
                    ),
                )

            month = issued[:7]
            slot = monthly.setdefault(month, {"sales_taxable": 0, "sales_vat": 0,
                                               "purchases_taxable": 0, "purchases_vat": 0})
            signed_taxable = taxable * signed
            signed_vat = vat * signed
            if kind.startswith("sale"):
                slot["sales_taxable"] += signed_taxable
                slot["sales_vat"] += signed_vat
                invoice_totals["sales_taxable"] += signed_taxable
            else:
                slot["purchases_taxable"] += signed_taxable
                slot["purchases_vat"] += signed_vat
                invoice_totals["purchases_taxable"] += signed_taxable
            if not paid:
                invoice_totals["unpaid"] += total

            if paid:
                con.execute(
                    """INSERT INTO invoice_payments(invoice_id,date,amount_x4,account,category,
                                                    subcategory,tx_id,hidden)
                       VALUES(?,?,?,?,?,?,NULL,0)""",
                    (inv_id, due, total * 100, "Corrente Davide", "Fatturato", ""),
                )

        scheduled_amounts = []
        for index, (account, due, lira, payee, category, recurrence, every, anchor, memo) in enumerate(
            SCHEDULED, start=1
        ):
            amount = cents(lira)
            con.execute(
                """INSERT INTO scheduled(id,account_id,due_date,amount,amount_x4,payee,category_id,
                                         recurrence,memo,anchor_day,every,remaining,auto,notice)
                   VALUES(?,?,?,?,?,?,?,?,?,?,?,?,0,7)""",
                (
                    index,
                    account,
                    due,
                    amount,
                    amount * 100,
                    payee,
                    category,
                    recurrence,
                    memo,
                    anchor,
                    every,
                    1 if recurrence == "none" else None,
                ),
            )
            scheduled_amounts.append((due, payee, amount))

        for account, day, lira, payee, category, memo in TRANSACTIONS:
            amount = cents(lira)
            con.execute(
                """INSERT INTO transactions(account_id,date,amount,payee,category_id,memo,number,
                                            cleared,amount_x4)
                   VALUES(?,?,?,?,?,?,'',1,?)""",
                (account, day, amount, payee, category, memo, amount * 100),
            )

        # Un prestito reale: la pagina usa le condizioni e calcola il piano,
        # quindi il grafico non è più l'esempio mostrato a archivio vuoto.
        con.execute(
            """INSERT OR REPLACE INTO accounts(id,name,kind,currency,opening_balance,number,
                                               institution,note,closed,taxable,purchased_on,
                                               linked_account_id,retirement,phonetic)
               VALUES(12,'Mutuo casa','loan','ITL',?, '', 'Banca Nazionale Risparmio','',0,0,
                      NULL,NULL,0,'')""",
            (-cents(12_000_000),),
        )
        con.execute(
            """INSERT OR REPLACE INTO loan_terms(account_id,principal,annual_rate,months,method,
                                                 start_date,extra_payment,other_expenses,paid,
                                                 rate_user,payment,balloon,interest_category,
                                                 principal_category,service_category)
               VALUES(12,?,6.5,120,'francese','2000-08-01',0,0,0,NULL,NULL,NULL,NULL,NULL,NULL)""",
            (cents(12_000_000),),
        )

        # Budget del mese della fixture: le due categorie con uscite in agosto
        # hanno un limite reale, così la pagina mostra avanzamento e residuo
        # invece dello stato «nessun limite impostato».
        for category_id, lira in [(219, 4_000_000), (228, 12_000_000)]:
            con.execute(
                "INSERT OR REPLACE INTO budgets(category_id,month,amount) VALUES(?,?,?)",
                (category_id, TODAY.strftime("%Y-%m"), cents(lira)),
            )
        # I mesi precedenti hanno già le loro uscite: senza un budget anche lì
        # il riepilogo annuale sommerebbe dodici mesi di spesa contro il solo
        # budget di agosto. Il budget storico pareggia l'effettivo; il mese
        # corrente conserva i due limiti scelti sopra.
        historical = con.execute(
            """SELECT t.category_id, substr(t.date,1,7), ABS(SUM(t.amount))
               FROM transactions t JOIN categories c ON c.id=t.category_id
               WHERE c.kind='spesa' AND t.category_id IS NOT NULL
               GROUP BY t.category_id, substr(t.date,1,7)"""
        ).fetchall()
        for category_id, month, amount in historical:
            con.execute(
                "INSERT OR IGNORE INTO budgets(category_id,month,amount) VALUES(?,?,?)",
                (category_id, month, amount),
            )

        # Due obiettivi finanziari: la dashboard Pianificazione non parte più
        # dalla schermata vuota. Gli importi sono in centesimi, come Money.
        plans = [
            {
                "id": 1,
                "name": "Fondo emergenze",
                "target": cents(20_000_000),
                "saved": cents(8_000_000),
                "monthly": cents(600_000),
                "target_date": "2001-12-31",
            },
            {
                "id": 2,
                "name": "Viaggio in Giappone",
                "target": cents(12_000_000),
                "saved": cents(4_500_000),
                "monthly": cents(500_000),
                "target_date": "2001-06-30",
            },
            {
                "id": 3,
                "name": "Auto nuova",
                "target": cents(30_000_000),
                "saved": cents(5_000_000),
                "monthly": cents(1_000_000),
                "target_date": "2002-12-31",
            },
        ]
        con.execute(
            "INSERT OR REPLACE INTO settings(key,value) VALUES('financial_plans',?)",
            (json.dumps(plans, ensure_ascii=False),),
        )

        con.commit()

        counts = {}
        for table in ("invoices", "invoice_lines", "parties", "scheduled", "transactions"):
            counts[table] = con.execute(f"SELECT COUNT(*) FROM {table}").fetchone()[0]
        products = json.loads(
            con.execute("SELECT value FROM settings WHERE key='products'").fetchone()[0]
        )
        beneficiary_names = {
            row[0].strip().casefold()
            for row in con.execute(
                """SELECT payee FROM transactions WHERE TRIM(payee) <> ''
                   UNION SELECT payee FROM scheduled WHERE TRIM(payee) <> ''"""
            )
            if row[0].strip()
        }
        summary = {
            "source": str(base),
            "source_sha256": sha256(base),
            "database": str(out),
            "database_sha256": sha256(out),
            "today": TODAY.isoformat(),
            "counts": counts,
            "products": len(products),
            "beneficiaries": len(beneficiary_names),
            "scheduled_series": len(SCHEDULED),
            "expected": {
                "sales_taxable_cents": invoice_totals["sales_taxable"],
                "purchases_taxable_cents": invoice_totals["purchases_taxable"],
                "unpaid_total_cents": invoice_totals["unpaid"],
                "invoice_count": len(INVOICES),
                "vat_months": {
                    month: {
                        "sales_taxable_cents": slot["sales_taxable"],
                        "sales_vat_cents": slot["sales_vat"],
                        "purchases_taxable_cents": slot["purchases_taxable"],
                        "purchases_vat_cents": slot["purchases_vat"],
                        "balance_cents": slot["sales_vat"] - slot["purchases_vat"],
                    }
                    for month, slot in sorted(monthly.items())
                },
            },
        }
        (out.parent / "fixture_manifest.json").write_text(
            json.dumps(summary, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
        )
    finally:
        con.close()

    print(f"fixture pronta: {out}")
    print(f"fatture {counts['invoices']} · soggetti {counts['parties']} · "
          f"prodotti {len(products)} · scadenze {counts['scheduled']} · "
          f"beneficiari {len(beneficiary_names)}")
    print(f"riepilogo: {out.parent / 'fixture_manifest.json'}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
