"""Aggiunge al dataset le fatture di tre anni e i budget di tre anni.

Le fatture non sono un blocco inventato a parte: ogni riga di fattura diventa
un movimento vero del conto corrente (positivo per le vendite, negativo per gli
acquisti) con la sua IVA. Cosi' lo stesso numero che il motore mostra in
«Fatture» esiste anche nel `.mny` come operazione, e il confronto puo' leggerlo
da entrambe le parti:

  * `number` = numero della fattura (le righe della stessa fattura lo condividono);
  * `vat_cents` = IVA della riga, scritta in `htrn.amtVat`;
  * `amount_cents` = imponibile + IVA della riga;
  * `invoice_*` = testata della fattura (scadenza, stato pagato, tipo).

Uso: python tools/aggiungi_fatture.py
"""

from __future__ import annotations

import json
from pathlib import Path

RADICE = Path(__file__).resolve().parent.parent
DATASET = RADICE / "dataset/archivio_completo.json"

CATEGORIA_VENDITE = 285
CATEGORIA_ACQUISTI = 286
CONTO = 1
PARTNER = ["Studio Rossi", "Alfa Costruzioni", "Forniture Beta"]
# Due righe per fattura: consulenza al 22% e materiale al 10%.
RIGHE = [
    ("Consulenza", 2.0, 50_000, 22.0, "Ore"),
    ("Materiale", 1.5, 12_000, 10.0, "Pezzi"),
]
ANNI = (2023, 2024, 2025)


def riga_fattura(descrizione, quantita, prezzo, aliquota):
    imponibile = round(quantita * prezzo)
    iva = round(imponibile * aliquota / 100)
    return imponibile, iva, imponibile + iva


def main() -> int:
    dati = json.loads(DATASET.read_text(encoding="utf-8"))

    # --- categorie delle fatture ---------------------------------------------
    categorie = {c["id"]: c for c in dati["categories"]}
    categorie.setdefault(
        CATEGORIA_VENDITE,
        {
            "id": CATEGORIA_VENDITE,
            "name": "Fatture emesse",
            "kind": "reddito",
            "parent_id": 100,
            "vat_rate": 22,
        },
    )
    categorie.setdefault(
        CATEGORIA_ACQUISTI,
        {
            "id": CATEGORIA_ACQUISTI,
            "name": "Fatture ricevute",
            "kind": "spesa",
            "parent_id": 200,
            "vat_rate": 22,
        },
    )
    dati["categories"] = [categorie[k] for k in sorted(categorie)]

    # --- operazioni: si riparte dalle operazioni senza fattura ---------------
    operazioni = [t for t in dati["transactions"] if not t.get("invoice_number")]
    prossimo = max(t["id"] for t in operazioni) + 1
    fatture = 0
    righe = 0
    for anno in ANNI:
        for indice in range(8):
            numero = f"{100 + indice}/{anno}"
            vendita = indice % 3 != 2
            chiarita = indice % 2 == 0
            partner = PARTNER[indice % len(PARTNER)]
            data = f"{anno}-{indice + 1:02d}-15"
            scadenza = f"{anno}-{indice + 1:02d}-15"
            # Scadenza a 30 giorni, calcolata sul calendario vero.
            from datetime import date, timedelta

            scadenza = (date.fromisoformat(data) + timedelta(days=30)).isoformat()
            for descrizione, quantita, prezzo, aliquota, unita in RIGHE:
                _imponibile, iva, lordo = riga_fattura(
                    descrizione, quantita, prezzo, aliquota
                )
                operazioni.append(
                    {
                        "id": prossimo,
                        "account_id": CONTO,
                        "date": data,
                        "amount_cents": lordo if vendita else -lordo,
                        "payee": partner,
                        "category_id": CATEGORIA_VENDITE
                        if vendita
                        else CATEGORIA_ACQUISTI,
                        "memo": f"Fattura {numero} - {descrizione}",
                        "cleared": chiarita,
                        "number": numero,
                        "vat_cents": iva if vendita else -iva,
                        "invoice_number": numero,
                        "invoice_due": scadenza,
                        "invoice_paid": chiarita,
                        "invoice_kind": "sale" if vendita else "purchase",
                        "invoice_line": {
                            "description": descrizione,
                            "quantity": quantita,
                            "unit_price_cents": prezzo,
                            "vat_rate": aliquota,
                            "unit": unita,
                        },
                    }
                )
                prossimo += 1
                righe += 1
            fatture += 1
    operazioni.sort(key=lambda t: (t["date"], t["id"]))
    dati["transactions"] = operazioni

    # --- budget: lo stesso schema mensile su tre anni ------------------------
    modello = [b for b in dati["budgets"] if b["month"].startswith("2025-")]
    if not modello:
        raise SystemExit("budget 2025 assenti: schema mensile non ricavabile")
    budget = []
    for anno in ANNI:
        for voce in modello:
            budget.append(
                {
                    "category_id": voce["category_id"],
                    "month": f"{anno}-{voce['month'][5:]}",
                    "amount_cents": voce["amount_cents"],
                }
            )
    dati["budgets"] = budget

    DATASET.write_text(
        json.dumps(dati, ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
    )
    print(
        f"fatture: {fatture} su {len(ANNI)} anni, {righe} righe di movimento; "
        f"budget: {len(budget)} voci su {len(ANNI)} anni; "
        f"operazioni: {len(operazioni)}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
