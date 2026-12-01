#!/usr/bin/env python3
"""build_ui_crosswalk.py — mappa generata schermata -> funzione -> tabella.

Produce:
  * tools/ui_crosswalk.json
  * MAPPA_INTEGRAZIONE.md
  * screenshots/mappa/<voce>_{originale,replica,diff}.png

Le schermate delle pagine sono le catture reali. Per i dialoghi senza cattura
originale viene disegnato uno schema del template, etichettato come tale: non
viene mai presentato come screenshot.
"""
from __future__ import annotations

import hashlib
import json
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
REF = ROOT / "screenshots" / "ref"
ORIG = ROOT / "screenshots" / "orig_money_aggiornato"
CURRENT = ROOT / "screenshots" / "runs" / "current" / "parity.json"
COVERAGE = ROOT / "COPERTURA_100.json"
ASSETS = ROOT / "assets" / "dialogs.json"
OUT = ROOT / "screenshots" / "mappa"
JSON_OUT = ROOT / "tools" / "ui_crosswalk.json"
MD_OUT = ROOT / "MAPPA_INTEGRAZIONE.md"

COLORS = {
    "pure": (31, 111, 235),
    "table": (34, 134, 58),
    "ui": (217, 119, 6),
    "blocked": (207, 34, 46),
    "muted": (110, 118, 129),
}
LEGEND = {
    "blu": "funzione pura / funzione tradotta",
    "verde": "tabella o entità dati",
    "arancione": "comando, controllo o handler UI",
    "rosso": "mancante, bloccato o non catturato",
}

# Simboli originali che la cattura della pagina attraversa davvero. La paint
# della singola regione non è simbolizzata nel corpus: il crosswalk lo dice
# con `original_function_status = simbolo_correlato`, invece di lasciare
# `null` o inventare un nome.
PAGE_ORIGINAL = {
    "home": ("mnyob99", "10625836", "OnNavHome"),
    "conti": ("mnyob99", "106a7836", "CReport"),
    "registro": ("mnyob99", "10502c2f", "SetRegisterMode"),
    "pagamenti": ("mnyob99", "105077d6", "FPayBillsGet"),
    "investimenti": ("inv7", "6008fb90", "CPortfolioControl"),
    "investimenti_portafoglio": ("inv7", "6008fb90", "CPortfolioControl"),
    "investimenti_conti": ("inv7", "60063d57", "CInvList"),
    "rendiconti": ("mnyob99", "1050c1b4", "AttachReport"),
    "rendiconti_disponibilita": ("mnyob99", "1050c160", "CReportDisplay"),
    "rendiconti_impegni": ("mnyob99", "1050beaf", "FBgtBudgetted"),
    "rendiconti_investimenti": ("mnyob99", "1050c4a6", "CPortReviewReport"),
    "rendiconti_imposte": ("mnyob99", "105032ae", "CListBoxTaxYear"),
    "rendiconti_mensili": ("mnyob99", "1061f721", "UpdateMonthlyReportReminder"),
    "rendiconti_preferiti": ("mnyob99", "105cbd8c", "CHomePaneSect"),
    "rendiconto_destinazioni": ("mnyob99", "1050c492", "CSimpleReport"),
    "rendiconto_categorie": ("mnyob99", "1050c492", "CSimpleReport"),
    "rendiconto_patrimonio": ("mnyob99", "106a7836", "CReport"),
    "rendiconto_saldo": ("mnyob99", "106a7836", "CReport"),
    "rendiconto_scadenzario": ("mnyob99", "1050beaf", "FBgtBudgetted"),
    "rendiconto_investimenti": ("mnyob99", "1050c4a6", "CPortReviewReport"),
    "fatturazione": ("mnyob99", "10649de5", "FNewInvoice"),
    "pianificazione": ("mnyob99", "10506414", "CBgtBill"),
}

IMAGE_BASE = {
    "mnyob99": 0x10500000,
    "inv7": 0x60000000,
}

PAGE_REGIONS = {
    "home": [
        ("header", "Titolo e barra", (145, 0, 1360, 66), None, "chrome::paint_header"),
        ("sidebar", "Barra laterale / viste", (0, 40, 145, 725), None, "chrome::paint_sidebar"),
        ("frequent", "Operazioni frequenti", (158, 82, 435, 300), "transactions", "pages/home.rs::paint_home_base"),
        ("centers", "Centri finanziari", (455, 82, 732, 300), "accounts", "pages/home.rs::paint_home_base"),
        ("favorites", "Conti preferiti", (752, 82, 1029, 300), "accounts", "pages/home.rs::paint_home_base"),
        ("news", "Annunci e quotazioni", (1049, 82, 1326, 300), "security_prices", "pages/home.rs::paint_home_base"),
    ],
    "conti": [
        ("header", "Titolo", (145, 0, 1360, 66), None, "chrome::paint_header"),
        ("sidebar", "Barra laterale", (0, 40, 145, 725), None, "chrome::paint_sidebar"),
        ("groups", "Gruppi e conti", (158, 73, 606, 600), "accounts", "pages/accounts.rs::paint_accounts"),
        ("total", "Totali e istituti", (158, 520, 606, 700), "accounts", "pages/accounts.rs::paint_accounts"),
    ],
    "registro": [
        ("header", "Titolo registro", (145, 0, 1360, 66), None, "chrome::paint_header"),
        ("columns", "Intestazioni e filtro", (158, 66, 1360, 150), "transactions", "pages/register.rs::paint_register"),
        ("rows", "Righe del registro", (158, 150, 1360, 620), "transactions", "pages/register.rs::paint_register"),
        ("entry", "Pannello operazione", (158, 620, 1360, 725), "transactions", "pages/register.rs::paint_entry_panel"),
    ],
    "pagamenti": [
        ("header", "Titolo", (145, 0, 1360, 66), None, "chrome::paint_header"),
        ("sidebar", "Barra laterale", (0, 40, 145, 725), None, "chrome::paint_sidebar"),
        ("list", "Pagamenti e depositi", (158, 82, 1360, 620), "scheduled", "pagamenti::paint"),
        ("footer", "Comandi", (158, 620, 1360, 725), "scheduled_occurrences", "pagamenti::paint"),
    ],
    "investimenti": [
        ("header", "Titolo", (145, 0, 1360, 66), None, "chrome::paint_header"),
        ("tabs", "Portafoglio / Conti / Ricerca", (158, 62, 340, 90), None, "investimenti::paint_tabs"),
        ("body", "Corpo investimenti", (158, 90, 1360, 700), "securities", "investimenti::paint_investments"),
    ],
    "investimenti_portafoglio": [
        ("header", "Titolo", (145, 0, 1360, 66), None, "chrome::paint_header"),
        ("tabs", "Sotto-linguette", (158, 62, 340, 90), None, "investimenti::paint_tabs"),
        ("table", "Posizioni e quotazioni", (158, 90, 1360, 700), "positions", "investimenti::paint_portfolio"),
    ],
    "investimenti_conti": [
        ("header", "Titolo", (145, 0, 1360, 66), None, "chrome::paint_header"),
        ("tabs", "Sotto-linguette", (158, 62, 340, 90), None, "investimenti::paint_tabs"),
        ("accounts", "Conti investimenti", (158, 90, 1360, 700), "accounts", "investimenti::paint_accounts"),
    ],
    "rendiconti": [
        ("header", "Titolo", (145, 0, 1360, 66), None, "chrome::paint_header"),
        ("groups", "Categorie di rendiconti", (0, 66, 145, 650), None, "rendiconti.rs::paint"),
        ("list", "Elenco rendiconti", (145, 66, 1360, 650), "transactions", "rendiconti.rs::paint"),
        ("footer", "Intervallo e comandi", (145, 650, 1360, 725), "budgets", "rendiconti.rs::paint"),
    ],
    "rendiconto_destinazioni": [
        ("header", "Titolo e ritorno", (0, 0, 1360, 66), None, "rendiconti.rs::paint_report"),
        ("period", "Intervallo", (145, 100, 700, 125), "transactions", "rendiconti.rs::paint_report"),
        ("pie", "Torta destinazioni", (300, 150, 830, 660), "categories", "rendiconti.rs::paint_report"),
        ("legend", "Legenda", (1120, 360, 1360, 520), "categories", "rendiconti.rs::paint_report"),
        ("footer", "Comandi e intervallo", (0, 690, 1360, 725), "transactions", "rendiconti.rs::footer"),
    ],
    "rendiconto_categorie": [
        ("header", "Titolo e ritorno", (0, 0, 1360, 66), None, "rendiconti.rs::paint_report"),
        ("period", "Intervallo", (145, 100, 700, 125), "transactions", "rendiconti.rs::paint_report"),
        ("table", "Dettaglio per categoria", (15, 160, 520, 690), "categories", "rendiconti.rs::paint_report"),
        ("footer", "Comandi", (0, 690, 1360, 725), "transactions", "rendiconti.rs::footer"),
    ],
    "fatturazione": [
        ("header", "Titolo e barra", (145, 0, 1360, 66), None, "chrome::paint_header"),
        ("sidebar", "Fatture, clienti, prodotti, IVA", (0, 40, 145, 725), None, "pages/invoices.rs::paint_invoices"),
        ("body", "Moduli e operazioni", (158, 82, 1100, 650), "invoices", "pages/invoices.rs::paint_invoices"),
        ("links", "Collegamenti utili", (700, 82, 1300, 500), "parties", "pages/invoices.rs::paint_invoices"),
    ],
    "pianificazione": [
        ("header", "Titolo", (145, 0, 1360, 66), None, "chrome::paint_header"),
        ("sidebar", "Pianificazione", (0, 40, 145, 725), None, "attivita.rs::paint_sidebar"),
        ("body", "Budget e obiettivi", (158, 82, 1100, 650), "budgets", "attivita.rs::paint_planning"),
        ("footer", "Comandi", (158, 650, 1360, 725), "scheduled", "attivita.rs::paint_planning"),
    ],
}

# I rendiconti di gruppo condividono la geometria del selettore; le regioni
# cambiano solo per il contenuto.
for _p in ("rendiconti_disponibilita", "rendiconti_impegni", "rendiconti_investimenti", "rendiconti_imposte", "rendiconti_mensili", "rendiconti_preferiti"):
    PAGE_REGIONS[_p] = PAGE_REGIONS["rendiconti"]
for _p in ("rendiconto_patrimonio", "rendiconto_saldo", "rendiconto_scadenzario", "rendiconto_investimenti"):
    PAGE_REGIONS[_p] = PAGE_REGIONS["rendiconto_categorie"]


def font(size: int = 11):
    for candidate in ("C:/Windows/Fonts/arial.ttf", "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"):
        if Path(candidate).is_file():
            return ImageFont.truetype(candidate, size)
    return ImageFont.load_default()


FONT = font(11)
FONT_SMALL = font(9)
FONT_TITLE = font(16)


def load(path: Path):
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return {}


def safe(key: str) -> str:
    return key.replace(":", "__").replace("/", "_")


def sha(path: Path | None) -> str:
    if path is None or not path.is_file():
        return ""
    return hashlib.sha256(path.read_bytes()).hexdigest()


CURRENT_EXE_SHA = sha(ROOT / "target" / "debug" / "shell_native.exe")


def ensure_size(img: Image.Image, size=(1360, 725)) -> Image.Image:
    if img.size == size:
        return img.convert("RGB")
    return img.convert("RGB").resize(size)


def wrap(draw, text: str, width: int, fnt) -> list[str]:
    words = text.split()
    lines, current = [], ""
    for word in words:
        trial = (current + " " + word).strip()
        if draw.textlength(trial, font=fnt) <= width:
            current = trial
        else:
            if current:
                lines.append(current)
            current = word
    return lines + ([current] if current else [])


def draw_region(draw, rect, label, color, index):
    x0, y0, x1, y1 = rect
    draw.rectangle((x0, y0, x1 - 1, y1 - 1), outline=color, width=2)
    text = f"{index} {label}"
    bbox = draw.textbbox((0, 0), text, font=FONT_SMALL)
    tw, th = bbox[2] - bbox[0], bbox[3] - bbox[1]
    tx, ty = x0 + 3, max(0, y0 + 2)
    draw.rectangle((tx - 2, ty - 1, tx + tw + 2, ty + th + 2), fill=(255, 255, 255))
    draw.text((tx, ty), text, fill=color, font=FONT_SMALL)


def page_map(page: dict) -> dict:
    ref_path = ROOT / page["reference"] if page.get("reference") else None
    rep_path = ROOT / page["replica"] if page.get("replica") else None
    out = {"page": page["page"], "reference": None, "replica": None, "diff": None, "regions": []}
    original = PAGE_ORIGINAL.get(page["page"])
    if original:
        module, address, symbol = original
        original_entry = {
            "module": module,
            "address": address,
            "rva": f"0x{int(address, 16) - IMAGE_BASE[module]:x}",
            "symbol": symbol,
            "scope": "pagina",
            "status": "simbolo_correlato",
            "note": (
                "La funzione di paint della singola regione non è simbolizzata: "
                "il simbolo è quello del percorso originale attraversato dalla "
                "cattura, non una corrispondenza 1:1 della regione."
            ),
            "evidence": page.get("proof"),
        }
    else:
        original_entry = None
    base = None
    if ref_path and ref_path.is_file():
        base = Image.open(ref_path).convert("RGB")
        out["reference"] = str((OUT / f"{page['page']}_originale.png").relative_to(ROOT))
    if base is None:
        base = Image.new("RGB", (1360, 725), (240, 240, 240))
        ImageDraw.Draw(base).text((20, 20), f"{page['title']} — riferimento assente", fill=COLORS["blocked"], font=FONT_TITLE)
    annotated = base.copy()
    draw = ImageDraw.Draw(annotated)
    for index, (rid, label, rect, table, fn) in enumerate(PAGE_REGIONS.get(page["page"], []), 1):
        color = COLORS["table"] if table else COLORS["ui"]
        draw_region(draw, rect, f"{label}" + (f" [{table}]" if table else ""), color, index)
        out["regions"].append({
            "id": rid,
            "index": index,
            "label": label,
            "rect": list(rect),
            "table": table,
            "function": fn,
            "replica_function": fn,
            "original_function": f"{original_entry['module']}:{original_entry['address']}" if original_entry else None,
            "original_function_name": original_entry["symbol"] if original_entry else None,
            "original_function_rva": original_entry["rva"] if original_entry else None,
            "original_function_status": original_entry["status"] if original_entry else "non_simbolizzato",
            "original_function_scope": original_entry["scope"] if original_entry else None,
            "original_evidence": original_entry,
            "translation": fn if fn else None,
            "handler": page.get("command"),
            "status": "presente" if ref_path and ref_path.is_file() else "riferimento_assente",
            "proof": page.get("proof"),
        })
    OUT.mkdir(parents=True, exist_ok=True)
    annotated.save(OUT / f"{page['page']}_originale.png")
    if rep_path and rep_path.is_file():
        rep = Image.open(rep_path).convert("RGB")
        rep_map = rep.copy()
        rdraw = ImageDraw.Draw(rep_map)
        for index, (rid, label, rect, table, fn) in enumerate(PAGE_REGIONS.get(page["page"], []), 1):
            color = COLORS["table"] if table else COLORS["ui"]
            draw_region(rdraw, rect, f"{label}" + (f" [{table}]" if table else ""), color, index)
        rep_map.save(OUT / f"{page['page']}_replica.png")
        out["replica"] = str((OUT / f"{page['page']}_replica.png").relative_to(ROOT))
    else:
        rep = Image.new("RGB", (1360, 725), (245, 245, 245))
        ImageDraw.Draw(rep).text((20, 20), "Replica non catturata", fill=COLORS["blocked"], font=FONT_TITLE)
        rep.save(OUT / f"{page['page']}_replica.png")
        out["replica"] = str((OUT / f"{page['page']}_replica.png").relative_to(ROOT))
    diff = ROOT / page["diff_map"] if page.get("diff_map") else None
    if diff and diff.is_file():
        Image.open(diff).convert("RGB").save(OUT / f"{page['page']}_diff.png")
        out["diff"] = str((OUT / f"{page['page']}_diff.png").relative_to(ROOT))
    else:
        empty = Image.new("RGB", (1360, 725), (255, 255, 255))
        ImageDraw.Draw(empty).text((20, 20), "Diff non disponibile", fill=COLORS["blocked"], font=FONT_TITLE)
        empty.save(OUT / f"{page['page']}_diff.png")
        out["diff"] = str((OUT / f"{page['page']}_diff.png").relative_to(ROOT))
    return out


def template_image(template: dict | None, label: str, reason: str) -> Image.Image:
    template = template or {}
    w = max(360, int(template.get("w", 300) * 1.6))
    h = max(260, int(template.get("h", 200) * 1.6) + 70)
    img = Image.new("RGB", (w, h), (236, 233, 216))
    draw = ImageDraw.Draw(img)
    draw.rectangle((0, 0, w - 1, 28), fill=(48, 74, 124))
    draw.text((8, 6), template.get("title", "(senza titolo)"), fill=(255, 255, 255), font=FONT)
    draw.text((8, 34), label, fill=COLORS["muted"], font=FONT_SMALL)
    for c in template.get("controls", []):
        x0 = int(c.get("x", 0) * 1.6) + 8
        y0 = int(c.get("y", 0) * 1.6) + 48
        x1 = x0 + max(8, int(c.get("w", 1) * 1.6))
        y1 = y0 + max(8, int(c.get("h", 1) * 1.6))
        if x0 >= w or y0 >= h:
            continue
        color = COLORS["ui"] if c.get("class", "").lower() in ("button", "edit", "combobox", "listbox") else COLORS["muted"]
        draw.rectangle((x0, y0, min(x1, w - 2), min(y1, h - 2)), outline=color, width=1)
        text = f"{c.get('id')} {c.get('class', '')}"
        draw.text((x0 + 2, y0 + 1), text, fill=color, font=FONT_SMALL)
    draw.text((8, h - 20), reason[:140], fill=COLORS["blocked"], font=FONT_SMALL)
    return img


def dialog_map(row: dict, templates: dict) -> dict:
    key = row["key"]
    name = safe(key)
    t = templates.get((row.get("module"), row.get("id")))
    shot = ROOT / row["shot"] if row.get("shot") else None
    out = {
        "key": key,
        "original": None,
        "replica": None,
        "diff": None,
        "controls": [],
        "replica_fresh": False,
        "link_status": row.get("link_status", "bloccato"),
        "link_reason": row.get("link_reason"),
        "original_function": row.get("original_function"),
        "translation": row.get("translation"),
    }
    if shot and shot.is_file():
        img = Image.open(shot).convert("RGB")
        annotated = img.copy()
        draw = ImageDraw.Draw(annotated)
        tree = load(ROOT / row["tree"]) if row.get("tree") else {}
        elements = tree.get("elements") or tree.get("fallback", {}).get("elements") or []
        if elements:
            xs = [e.get("rect", [0, 0, 0, 0])[0] for e in elements]
            ys = [e.get("rect", [0, 0, 0, 0])[1] for e in elements]
            x0, y0 = min(xs), min(ys)
            for i, e in enumerate(elements):
                r = e.get("rect")
                if not isinstance(r, list) or len(r) != 4:
                    continue
                rect = (r[0] - x0 + 6, r[1] - y0 + 6, r[0] - x0 + 6 + max(2, r[2]), r[1] - y0 + 6 + max(2, r[3]))
                if rect[0] > img.width or rect[1] > img.height:
                    continue
                color = COLORS["ui"]
                draw.rectangle(rect, outline=color, width=1)
                draw.text((rect[0] + 1, rect[1] + 1), f"{i} {e.get('type', e.get('class', ''))}", fill=color, font=FONT_SMALL)
                out["controls"].append({
                    "index": i,
                    "type": e.get("type") or e.get("class"),
                    "text": e.get("name") or e.get("text"),
                    "rect": r,
                    "status": "originale",
                })
        annotated.save(OUT / f"dialogo_{name}_originale.png")
        out["original"] = str((OUT / f"dialogo_{name}_originale.png").relative_to(ROOT))
    else:
        for index, control in enumerate(t.get("controls", []) if t else []):
            out["controls"].append({
                "index": index,
                "type": control.get("class"),
                "text": control.get("text"),
                "rect": None,
                "dialog_units": {
                    "x": control.get("x"),
                    "y": control.get("y"),
                    "w": control.get("w"),
                    "h": control.get("h"),
                },
                "status": "template",
            })
        img = template_image(t, "SCHEMA DEL TEMPLATE — nessuna cattura originale", row.get("reason", "firma non raggiungibile"))
        img.save(OUT / f"dialogo_{name}_originale.png")
        out["original"] = str((OUT / f"dialogo_{name}_originale.png").relative_to(ROOT))
    # replica: la cattura live esiste solo se record_replica.py l'ha prodotta.
    replica_path = ROOT / "screenshots" / "replica" / name / "shot.png"
    replica_state = load(replica_path.parent / "state.json") if replica_path.is_file() else {}
    replica_fresh = bool(replica_state.get("exe_sha256")) and replica_state.get("exe_sha256") == CURRENT_EXE_SHA
    if replica_path.is_file() and replica_fresh:
        rep = Image.open(replica_path).convert("RGB")
        rep.save(OUT / f"dialogo_{name}_replica.png")
        out["replica"] = str((OUT / f"dialogo_{name}_replica.png").relative_to(ROOT))
        out["replica_fresh"] = True
    else:
        rep = template_image(t, "SCHEMA DELLA REPLICA — non catturata", "Aprire il template nel catalogo e registrare L1/L2.")
        rep.save(OUT / f"dialogo_{name}_replica.png")
        out["replica"] = str((OUT / f"dialogo_{name}_replica.png").relative_to(ROOT))
    # diff solo quando esistono due catture reali.
    if shot and replica_path.is_file():
        try:
            import sys
            sys.path.insert(0, str(ROOT / "tools"))
            import pixel_diff
            pixel_diff.diff(shot, replica_path, OUT / f"dialogo_{name}_diff.png")
            out["diff"] = str((OUT / f"dialogo_{name}_diff.png").relative_to(ROOT))
        except Exception:
            pass
    if out["diff"] is None:
        empty = Image.new("RGB", (435, 348), (255, 255, 255))
        ImageDraw.Draw(empty).text((10, 10), "Diff non disponibile: manca una cattura", fill=COLORS["blocked"], font=FONT_SMALL)
        empty.save(OUT / f"dialogo_{name}_diff.png")
        out["diff"] = str((OUT / f"dialogo_{name}_diff.png").relative_to(ROOT))
    return out


def main() -> int:
    coverage = load(COVERAGE)
    pages = coverage.get("pages", [])
    dialogs = coverage.get("dialogs", [])
    templates = {(t.get("module"), t.get("id")): t for t in load(ASSETS).get("templates", [])}
    OUT.mkdir(parents=True, exist_ok=True)
    page_maps = [page_map(page) for page in pages]
    dialog_maps = [dialog_map(row, templates) for row in dialogs]
    by_key = {d["key"]: d for d in dialog_maps}

    crosswalk = {
        "schema": "money-ui-crosswalk/v1",
        "generated": coverage.get("generated"),
        "legend": LEGEND,
        "pages": [],
        "dialogs": [],
        "totals": {
            "pages": len(page_maps),
            "dialogs": len(dialog_maps),
            "original_dialog_shots": sum(1 for d in dialogs if d.get("shot")),
            "replica_dialog_shots": sum(1 for d in dialog_maps if d.get("replica_fresh")),
        },
        "linkage": coverage.get("linkage", {}),
    }
    for page, page_map_data in zip(pages, page_maps):
        crosswalk["pages"].append({
            **page,
            "map": page_map_data,
            "regions": page_map_data["regions"],
        })
    for row in dialogs:
        dm = by_key[row["key"]]
        crosswalk["dialogs"].append({
            **row,
            "map": dm,
            "controls": dm["controls"],
            "functions": row.get("functions", []),
        })
    JSON_OUT.write_text(json.dumps(crosswalk, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")

    lines = [
        "# Mappa di integrazione — schermata, funzione, tabella",
        "",
        f"Generata da `tools/build_ui_crosswalk.py` il {coverage.get('generated', '')[:10]}.",
        "Le immagini sono in `screenshots/mappa/`. Le pagine sono catture reali; "
        "per i dialoghi senza cattura viene mostrato uno schema del template, "
        "etichettato come tale.",
        "",
        "## Legenda",
        "",
        "| Colore | Significato |",
        "|---|---|",
        f"| blu | {LEGEND['blu']} |",
        f"| verde | {LEGEND['verde']} |",
        f"| arancione | {LEGEND['arancione']} |",
        f"| rosso | {LEGEND['rosso']} |",
        "",
        "## Pagine",
        "",
        "| Pagina | Funzione | Tabelle | Pixel | Immagini |",
        "|---|---|---|---:|---|",
    ]
    for page, dm in zip(pages, page_maps):
        diff = "—" if page.get("differing") is None else str(page["differing"])
        lines.append(
            f"| `{page['page']}` | `{page['paint']}` | {', '.join(page['tables'])} | {diff} | "
            f"[originale]({dm['reference']}) · [replica]({dm['replica']}) · [diff]({dm['diff']}) |"
        )
    lines += [
        "",
        "## Dialoghi",
        "",
        "| Firma | Titolo | Stato | Controlli | Tabelle | Funzione originale | Traduzione | Legame | Mappa |",
        "|---|---|---|---:|---|---|---|---|---|",
    ]
    for row in dialogs:
        dm = by_key[row["key"]]
        funcs = ", ".join(f"`{f['key']}`" for f in row.get("functions", [])[:2]) or "—"
        translated = ", ".join(f"`{f['rust']}`" for f in row.get("functions", [])[:2]) or "—"
        tables = ", ".join(row.get("tables", [])) or "—"
        lines.append(
            f"| `{row['key']}` | {row.get('title', '')} | {row.get('status')} | "
            f"{len(dm.get('controls', []))} | {tables} | {funcs} | {translated} | "
            f"{row.get('link_status', 'bloccato')} | "
            f"[originale]({dm['original']}) · [replica]({dm['replica']}) · [diff]({dm['diff']}) |"
        )
    lines += [
        "",
        "## Stato",
        "",
        "La mappa non dichiara verificato ciò che non ha prova. Le voci rosse "
        "sono quelle senza cattura o con prova L1/L2/L3 assente; il loro stato "
        "va chiuso prima del 100%.",
        "",
    ]
    MD_OUT.write_text("\n".join(lines), encoding="utf-8", newline="\n")
    print(json.dumps({
        "pages": len(page_maps),
        "dialogs": len(dialog_maps),
        "original_shots": crosswalk["totals"]["original_dialog_shots"],
        "replica_shots": crosswalk["totals"]["replica_dialog_shots"],
        "json": str(JSON_OUT.relative_to(ROOT)),
        "md": str(MD_OUT.relative_to(ROOT)),
    }, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
