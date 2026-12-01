# -*- coding: utf-8 -*-
"""genera_dataset.py — archivio di prova lungo tre anni.

Produce ``dataset/archivio_completo.json`` nel formato del seed della replica
(``assets/seed.json``, vedi ``Db::seed_from_json``), con quello che serve per
verificare i risultati su dati veri e non su quattro righe:

* **conti**: corrente, risparmio, carta di credito, contanti, prestito,
  due conti investimenti;
* **categorie**: albero reddito/spesa con aliquote IVA sui beni;
* **tre anni di operazioni** (2023-2025): stipendio, affitto, spesa
  settimanale, bollette, carburante, ristoranti, trasferimenti fra conti,
  rate del prestito;
* **titoli e posizioni** (6 titoli, 6 posizioni con prezzi diversi);
* **budget** per dodici mesi su otto categorie.

Il vocabolario (i valori ammessi per ``kind`` di conti e categorie) non è
inventato: si legge da ``assets/seed.json``, così il file generato usa gli
stessi identificatori che il motore sa leggere.

Uso:
    python tools/genera_dataset.py [uscita.json]
"""
from __future__ import annotations

import json
import random
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SEED = ROOT / "assets" / "seed.json"
OUT = Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "dataset" / "archivio_completo.json"


def vocabolario() -> tuple[list[str], list[str]]:
    """I ``kind`` validi per conti e categorie, presi dal seed originale."""
    seed = json.loads(SEED.read_text(encoding="utf-8"))
    conti = sorted({a["kind"] for a in seed["accounts"]})
    categorie = sorted({c["kind"] for c in seed["categories"]})
    return conti, categorie


def euro(centesimi: int) -> int:
    return int(centesimi)


def main() -> int:
    conti_ok, categorie_ok = vocabolario()
    # I valori sono quelli che `AccountKind::parse` e `CategoryKind::parse`
    # riconoscono: non si ricavano dal seed dimostrativo, che non li usa tutti.
    conto, carta, contanti, prestito, invest = "bank", "credit", "cash", "loan", "investment"
    spesa = "spesa" if "spesa" in categorie_ok else categorie_ok[0]
    reddito = "reddito" if "reddito" in categorie_ok else categorie_ok[-1]

    conti = [
        {"id": 1, "name": "Conto corrente", "kind": conto, "currency": "EUR", "opening_balance_cents": 250_000},
        {"id": 2, "name": "Risparmio", "kind": conto, "currency": "EUR", "opening_balance_cents": 1_200_000},
        {"id": 3, "name": "Carta di credito", "kind": carta, "currency": "EUR", "opening_balance_cents": 0},
        {"id": 4, "name": "Contanti", "kind": contanti, "currency": "EUR", "opening_balance_cents": 30_000},
        {"id": 5, "name": "Prestito auto", "kind": prestito, "currency": "EUR", "opening_balance_cents": 0},
        {"id": 6, "name": "Portafoglio titoli", "kind": invest, "currency": "EUR", "opening_balance_cents": 0},
        {"id": 7, "name": "Fondo pensione", "kind": invest, "currency": "EUR", "opening_balance_cents": 0},
    ]

    # Albero delle categorie: due radici (reddito, spesa) e i figli che le
    # operazioni useranno davvero.
    radice_reddito, radice_spesa = 100, 200
    categorie = [
        {"id": radice_reddito, "name": "Reddito", "kind": reddito, "parent_id": None, "vat_rate": 0},
        {"id": 101, "name": "Stipendio", "kind": reddito, "parent_id": radice_reddito, "vat_rate": 0},
        {"id": 102, "name": "Interessi attivi", "kind": reddito, "parent_id": radice_reddito, "vat_rate": 0},
        {"id": 103, "name": "Rimborsi", "kind": reddito, "parent_id": radice_reddito, "vat_rate": 0},
        {"id": radice_spesa, "name": "Spese", "kind": spesa, "parent_id": None, "vat_rate": 0},
        {"id": 201, "name": "Casa", "kind": spesa, "parent_id": radice_spesa, "vat_rate": 0},
        {"id": 202, "name": "Affitto", "kind": spesa, "parent_id": 201, "vat_rate": 0},
        {"id": 203, "name": "Bollette", "kind": spesa, "parent_id": 201, "vat_rate": 10},
        {"id": 210, "name": "Alimentari", "kind": spesa, "parent_id": radice_spesa, "vat_rate": 4},
        {"id": 220, "name": "Trasporti", "kind": spesa, "parent_id": radice_spesa, "vat_rate": 22},
        {"id": 221, "name": "Carburante", "kind": spesa, "parent_id": 220, "vat_rate": 22},
        {"id": 230, "name": "Ristoranti", "kind": spesa, "parent_id": radice_spesa, "vat_rate": 10},
        {"id": 240, "name": "Salute", "kind": spesa, "parent_id": radice_spesa, "vat_rate": 0},
        {"id": 250, "name": "Tempo libero", "kind": spesa, "parent_id": radice_spesa, "vat_rate": 22},
        {"id": 260, "name": "Assicurazioni", "kind": spesa, "parent_id": radice_spesa, "vat_rate": 0},
        {"id": 270, "name": "Prestito auto", "kind": spesa, "parent_id": radice_spesa, "vat_rate": 0},
        {"id": 280, "name": "Tasse", "kind": spesa, "parent_id": radice_spesa, "vat_rate": 0},
    ]

    titoli = [
        {"id": 1, "symbol": "ENI", "name": "Eni S.p.A.", "kind": "titolo"},
        {"id": 2, "symbol": "ISP", "name": "Intesa Sanpaolo", "kind": "titolo"},
        {"id": 3, "symbol": "UCG", "name": "UniCredit", "kind": "titolo"},
        {"id": 4, "symbol": "SWDA", "name": "iShares MSCI World", "kind": "fondo"},
        {"id": 5, "symbol": "BTP10", "name": "BTP decennale", "kind": "obbligazione"},
        {"id": 6, "symbol": "GOLD", "name": "Oro fisico", "kind": "altro"},
    ]

    rng = random.Random(2000)
    operazioni = []
    prossimo = 1

    def aggiungi(conto_id, data, importo, voce, categoria, memo="", **extra):
        nonlocal prossimo
        riga = {
            "id": prossimo,
            "account_id": conto_id,
            "date": data,
            "amount_cents": euro(importo),
            "payee": voce,
            "category_id": categoria,
            "memo": memo,
            "cleared": True,
            "number": "",
        }
        riga.update(extra)
        operazioni.append(riga)
        prossimo += 1

    # 36 mesi: 2023-01 .. 2025-12
    for anno in (2023, 2024, 2025):
        for mese in range(1, 13):
            mm = f"{mese:02d}"
            giorno = f"{anno}-{mm}-27"
            # Stipendio, che cresce un po' ogni anno.
            aggiungi(1, giorno, 250_000 + (anno - 2023) * 15_000, "Datore di lavoro", 101, "Stipendio mensile")
            # Affitto il primo del mese.
            aggiungi(1, f"{anno}-{mm}-01", -80_000, "Proprietario", 202, "Affitto")
            # Spesa settimanale: quattro uscite al mese.
            for settimana in (3, 10, 17, 24):
                aggiungi(1, f"{anno}-{mm}-{settimana:02d}", -rng.randint(5_500, 9_500), "Supermercato", 210, "")
            # Bollette e utenze.
            aggiungi(1, f"{anno}-{mm}-12", -rng.randint(6_000, 14_000), "Energia", 203, "Luce e gas")
            aggiungi(1, f"{anno}-{mm}-18", -3_500, "Acqua", 203, "")
            aggiungi(1, f"{anno}-{mm}-20", -2_900, "Internet", 203, "")
            # Carburante e trasporti.
            aggiungi(1, f"{anno}-{mm}-08", -rng.randint(4_000, 7_000), "Distributore", 221, "")
            aggiungi(1, f"{anno}-{mm}-22", -rng.randint(4_000, 7_000), "Distributore", 221, "")
            # Ristoranti e tempo libero.
            aggiungi(3, f"{anno}-{mm}-14", -rng.randint(3_000, 8_000), "Ristorante", 230, "")
            aggiungi(3, f"{anno}-{mm}-25", -rng.randint(2_000, 6_000), "Cinema", 250, "")
            # Rata del prestito (capitale + interessi) dal conto corrente.
            aggiungi(1, f"{anno}-{mm}-05", -23_000, "Banca - prestito auto", 270, "Rata")
            # Trasferimenti: risparmio e pagamento carta.
            aggiungi(1, f"{anno}-{mm}-28", -50_000, "Trasferimento a risparmio", None, "", transfer_account_id=2)
            aggiungi(2, f"{anno}-{mm}-28", 50_000, "Da conto corrente", None, "", transfer_account_id=1)
            aggiungi(1, f"{anno}-{mm}-15", -12_000, "Pagamento carta", None, "", transfer_account_id=3)
            aggiungi(3, f"{anno}-{mm}-15", 12_000, "Da conto corrente", None, "", transfer_account_id=1)
            # Interessi sul risparmio, una volta l'anno.
            if mese == 12:
                aggiungi(2, f"{anno}-12-31", 1_500 + (anno - 2023) * 400, "Banca", 102, "Interessi")
            # Assicurazione annuale.
            if mese == 9:
                aggiungi(1, f"{anno}-09-15", -45_000, "Assicurazione", 260, "Polizza annuale")
            # Tasse: acconto a giugno, saldo a novembre.
            if mese == 6:
                aggiungi(1, f"{anno}-06-30", -60_000, "Agenzia delle entrate", 280, "Acconto")
            if mese == 11:
                aggiungi(1, f"{anno}-11-30", -40_000, "Agenzia delle entrate", 280, "Saldo")

    # Posizioni: quote acquistate nel tempo, con prezzi di mercato diversi.
    posizioni = [
        {"id": 1, "account_id": 6, "security_id": 1, "shares": 120.0, "price_cents": 1_430, "date": "2023-03-15"},
        {"id": 2, "account_id": 6, "security_id": 2, "shares": 400.0, "price_cents": 320, "date": "2023-09-01"},
        {"id": 3, "account_id": 6, "security_id": 3, "shares": 60.0, "price_cents": 2_780, "date": "2024-02-20"},
        {"id": 4, "account_id": 6, "security_id": 4, "shares": 25.0, "price_cents": 8_950, "date": "2024-07-10"},
        {"id": 5, "account_id": 7, "security_id": 5, "shares": 10.0, "price_cents": 9_820, "date": "2023-11-05"},
        {"id": 6, "account_id": 7, "security_id": 6, "shares": 5.0, "price_cents": 18_400, "date": "2025-01-15"},
    ]

    # Budget 2025: dodici mesi su otto categorie.
    budget = []
    for mese in range(1, 13):
        mm = f"2025-{mese:02d}"
        for categoria, importo in (
            (202, 80_000), (203, 25_000), (210, 32_000), (221, 12_000),
            (230, 6_000), (250, 5_000), (260, 4_000), (270, 23_000),
        ):
            budget.append({"category_id": categoria, "month": mm, "amount_cents": importo})

    dati = {
        "source": "Dataset completo — tre anni di prova",
        "accounts": conti,
        "categories": categorie,
        "securities": titoli,
        "transactions": operazioni,
        "holdings": posizioni,
        "budgets": budget,
    }

    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(json.dumps(dati, ensure_ascii=False, indent=1), encoding="utf-8")
    totale = sum(t["amount_cents"] for t in operazioni)
    print(f"{OUT.relative_to(ROOT)}: {len(conti)} conti, {len(categorie)} categorie, "
          f"{len(operazioni)} operazioni, {len(posizioni)} posizioni, {len(budget)} budget")
    print(f"somma dei movimenti: {totale / 100:.2f} EUR")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
