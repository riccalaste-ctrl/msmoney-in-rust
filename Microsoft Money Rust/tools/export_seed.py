# -*- coding: utf-8 -*-
"""Estrae i dati reali da sample.mny (MSISAM/Jet 4) e scrive assets/seed.json.

Uso:  python tools/export_seed.py [percorso_sample.mny] [seed.json]
Il file prodotto è il seed embedded dell'applicazione Rust.
"""
from __future__ import annotations

import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT.parent / "dev_modern" / "app"))

from mny_reader import MnyDatabase  # noqa: E402

SRC = Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT.parent / "dev_modern" / "assets" / "sample.mny"
OUT = Path(sys.argv[2]) if len(sys.argv) > 2 else ROOT / "assets" / "seed.json"

mny = MnyDatabase(SRC)
print(f"lette {len(mny.tables)} tabelle da {SRC}")

accounts = []
for row in mny.read_table("hacct"):
    at = row.get("at")
    aid = row.get("hacct")
    if not aid:
        continue
    if aid in (1, 9, 10):
        kind = "investment"
    elif aid == 11:
        kind = "invoice"
    else:
        kind = "bank"
    accounts.append(
        {
            "id": int(aid),
            "name": (row.get("szFull") or f"Conto {aid}").strip(),
            "kind": kind,
            "currency": "ITL",
            "opening_balance_cents": int(round((row.get("amtOpen") or 0) * 100)),
            "note": f"at={at}",
        }
    )

raw_categories = mny.read_table("hcat")
parent_of = {
    int(r["hcat"]): (int(r["hcatParent"]) if r.get("hcatParent") else None)
    for r in raw_categories
    if r.get("hcat")
}

def category_kind(cid):
    cur = cid
    for _ in range(20):
        if cur == 130:
            return "reddito"
        cur = parent_of.get(cur)
        if not cur:
            break
    return "spesa"

categories = []
for row in raw_categories:
    cid = row.get("hcat")
    if not cid:
        continue
    category = {
        "id": int(cid),
        "name": (row.get("szFull") or f"Categoria {cid}").strip(),
        "kind": category_kind(int(cid)),
        "parent_id": int(row["hcatParent"]) if row.get("hcatParent") else None,
    }
    vat = row.get("dVat")
    if vat is not None and float(vat) > 0:
        category["vat_rate"] = float(vat)
    categories.append(category)
categories.sort(key=lambda c: c["id"])

payees = {r["hpay"]: (r.get("szFull") or "").strip() for r in mny.read_table("hpay") if r.get("hpay")}
cat_names = {c["id"]: c["name"] for c in categories}
sec_names = {r["hsec"]: (r.get("szFull") or "").strip() for r in mny.read_table("hsec") if r.get("hsec")}
sec_symbols = {r["hsec"]: (r.get("szSymbol") or "").strip() for r in mny.read_table("hsec") if r.get("hsec")}

transactions = []
for row in mny.read_table("htrn"):
    tid = row.get("htrn")
    if not tid:
        continue
    amount = row.get("amt") or 0.0
    transaction = {
        "id": int(tid),
        "account_id": int(row["hacct"]) if row.get("hacct") else 1,
        "date": row.get("dt") or "1999-01-01",
        "amount_cents": int(round(amount * 100)),
        "payee": (payees.get(row.get("hpay")) or "").strip(),
        "category_id": int(row["hcat"]) if row.get("hcat") and row["hcat"] in cat_names else None,
        "memo": (row.get("mComment") or "").strip(),
        "cleared": (row.get("cs") or 0) in (1, 2, 3, True),
        "number": (row.get("szId") or "").strip(),
        "transfer_account_id": int(row["hacctLink"]) if row.get("hacctLink") else None,
        "security_id": int(row["hsec"]) if row.get("hsec") else None,
    }
    vat = row.get("amtVat")
    vat_user = row.get("amtVATUser")
    if vat is not None:
        transaction["vat_cents"] = int(round(float(vat) * 100))
    if vat_user is not None:
        transaction["vat_user_cents"] = int(round(float(vat_user) * 100))
    transactions.append(transaction)
transactions.sort(key=lambda t: (t["date"], t["id"]))

securities = []
for row in mny.read_table("hsec"):
    sid = row.get("hsec")
    if not sid:
        continue
    securities.append(
        {
            "id": int(sid),
            "symbol": (row.get("szSymbol") or f"SEC{sid}").strip(),
            "name": (row.get("szFull") or "").strip(),
            "kind": "titolo",
        }
    )
securities.sort(key=lambda s: s["id"])

prices = {}
for row in mny.read_table("hsp"):
    sid = row.get("hsec")
    if sid and row.get("dPrice") is not None:
        prices[int(sid)] = int(round(float(row["dPrice"]) * 100))

holdings = []
for row in mny.read_table("hlot"):
    hid = row.get("hlot")
    if not hid or not row.get("hsec"):
        continue
    sid = int(row["hsec"])
    holdings.append(
        {
            "id": int(hid),
            "account_id": int(row["hacct"]) if row.get("hacct") else 1,
            "security_id": sid,
            "shares": float(row.get("qty") or 0.0),
            "price_cents": prices.get(sid, 0),
            "date": row.get("dtBuy") or "1999-01-01",
        }
    )

budgets = []
for row in mny.read_table("hbgtitm"):
    if row.get("hcat") and (row.get("amtMonthly") or 0) > 0:
        budgets.append(
            {
                "category_id": int(row["hcat"]),
                "month": "2000-01",
                "amount_cents": int(round(float(row["amtMonthly"]) * 100)),
            }
        )

seed = {
    "source": "Microsoft Money 2000 Professional ITA sample.mny",
    "accounts": accounts,
    "categories": categories,
    "transactions": transactions,
    "securities": securities,
    "holdings": holdings,
    "budgets": budgets,
}

OUT.write_text(json.dumps(seed, ensure_ascii=False, indent=1), encoding="utf-8")
print(
    "scritto",
    OUT,
    {k: len(v) for k, v in seed.items() if isinstance(v, list)},
)
