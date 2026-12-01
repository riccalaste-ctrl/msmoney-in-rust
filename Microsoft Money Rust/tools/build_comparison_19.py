#!/usr/bin/env python3
"""Costruisce l'artefatto comparativo delle 19 pagine del guscio.

Per ogni pagina produce un PNG affiancato 1:1:
  riferimento originale (o placeholder dichiarato) | redesign 1360x725

Le reference con overlay di misura sono usate solo quando non esiste la
cattura pulita corrispondente; il nome del file resta scritto nel piede.
"""

from __future__ import annotations

import html
import json
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont, ImageOps

ROOT = Path(__file__).resolve().parent.parent
SHOTS = ROOT / "screenshots"
OUT = SHOTS / "comparison_final"
FINAL = SHOTS / "final_redesign_demo"
ORIG = SHOTS / "orig"
MAPPA = SHOTS / "mappa"

PAGE_W, PAGE_H = 1360, 725
MARGIN = 24
GAP = 20
HEADER = 74
FOOTER = 52
LABEL_H = 30

# (numero, nome pagina, file redesign, reference, motivo se manca)
PAGES = [
    ("01", "Panoramica", "panoramica.png", ORIG / "home.png", None),
    ("02", "Conti", "conti.png", ORIG / "conti.png", None),
    ("03", "Registro dei conti", "registro.png", ORIG / "registro.png", None),
    ("04", "Effettuare pagamenti", "pagamenti.png", ORIG / "pagamenti.png", None),
    ("05", "Calendario delle scadenze", "calendario.png", None,
     "Nessuna cattura Money 2000 disponibile nel repository per questa vista."),
    ("06", "Beneficiari", "beneficiari.png", None,
     "Nessuna cattura Money 2000 disponibile nel repository per questa vista."),
    ("07", "Piano di riduzione del debito", "debiti.png", None,
     "Nessuna cattura Money 2000 disponibile nel repository per questa vista."),
    ("08", "Tutte le operazioni", "transactions.png", None,
     "Nessuna cattura Money 2000 disponibile nel repository per questa vista."),
    ("09", "Impostare le categorie", "categorie.png", ORIG / "categorie.png", None),
    ("10", "Pianificazione budget", "budget.png", ROOT / "screenshots" / "design2_Budget.png", None),
    ("11", "Portafoglio", "portafoglio.png", ORIG / "investimenti_portafoglio.png", None),
    ("12", "Gestione degli investimenti", "investimenti.png", ORIG / "investimenti.png", None),
    ("13", "Prestiti e mutui", "prestiti.png", None,
     "Nessuna cattura Money 2000 disponibile nel repository per questa vista."),
    ("14", "Fatturazione", "fatturazione.png", ORIG / "fatturazione.png", None),
    ("15", "Pianificazione delle finanze", "pianificazione.png",
     MAPPA / "pianificazione_originale.png", None),
    ("16", "Scenari", "scenari.png", None,
     "Nessuna cattura Money 2000 disponibile nel repository per questa vista."),
    ("17", "Fatture e IVA", "invoices.png", ROOT / "screenshots" / "design2_Invoices.png", None),
    ("18", "Rendiconti", "rendiconti.png", ORIG / "rendiconti.png", None),
    ("19", "Strumenti", "strumenti.png", None,
     "Nessuna cattura Money 2000 disponibile nel repository per questa vista."),
]


def font(size: int, bold: bool = False) -> ImageFont.FreeTypeFont:
    candidates = [
        Path("C:/Windows/Fonts/segoeuib.ttf" if bold else "C:/Windows/Fonts/segoeui.ttf"),
        Path("C:/Windows/Fonts/arialbd.ttf" if bold else "C:/Windows/Fonts/arial.ttf"),
        Path("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else
             "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"),
    ]
    for candidate in candidates:
        if candidate.exists():
            return ImageFont.truetype(str(candidate), size)
    return ImageFont.load_default()


def open_rgb(path: Path) -> Image.Image:
    im = Image.open(path).convert("RGB")
    return im


def page_canvas(title: str, number: str, ref_path: Path | None, ref_note: str | None,
                final_path: Path) -> Image.Image:
    width = MARGIN * 2 + PAGE_W * 2 + GAP
    height = HEADER + LABEL_H + PAGE_H + FOOTER
    canvas = Image.new("RGB", (width, height), (247, 247, 250))
    draw = ImageDraw.Draw(canvas)
    ink = (29, 29, 31)
    muted = (110, 110, 115)
    accent = (14, 124, 107)
    border = (217, 217, 222)

    draw.text((MARGIN, 18), f"{number} · {title}", font=font(24, True), fill=ink)
    draw.text(
        (MARGIN, 48),
        "Riferimento Microsoft Money 2000" if ref_path else "Nessuna reference originale",
        font=font(13), fill=muted,
    )
    draw.text(
        (MARGIN + PAGE_W + GAP, 48),
        "Redesign Cifra · 1360×725",
        font=font(13), fill=accent,
    )

    left_x = MARGIN
    right_x = MARGIN + PAGE_W + GAP
    label_y = HEADER
    right_label = "REDESIGN"
    draw.rounded_rectangle(
        (left_x, label_y, left_x + PAGE_W, label_y + LABEL_H - 6),
        6, fill=(236, 236, 240),
    )
    draw.text((left_x + 12, label_y + 5), "ORIGINALE / REFERENCE", font=font(13, True), fill=muted)
    draw.rounded_rectangle(
        (right_x, label_y, right_x + PAGE_W, label_y + LABEL_H - 6),
        6, fill=(230, 243, 239),
    )
    draw.text((right_x + 12, label_y + 5), right_label, font=font(13, True), fill=accent)

    image_y = HEADER + LABEL_H
    if ref_path is not None:
        ref = open_rgb(ref_path)
        if ref.size != (PAGE_W, PAGE_H):
            # Le catture Money con cornice (1040×739) non vanno stirate sul
            # cliente 1360×725: si conserva il rapporto e si centra il riquadro.
            fitted = ImageOps.contain(ref, (PAGE_W, PAGE_H), Image.Resampling.LANCZOS)
            panel = Image.new("RGB", (PAGE_W, PAGE_H), (255, 255, 255))
            panel.paste(
                fitted,
                ((PAGE_W - fitted.width) // 2, (PAGE_H - fitted.height) // 2),
            )
            ref = panel
        canvas.paste(ref, (left_x, image_y))
    else:
        draw.rounded_rectangle(
            (left_x, image_y, left_x + PAGE_W, image_y + PAGE_H),
            12, fill=(255, 255, 255), outline=border, width=2,
        )
        placeholder = "REFERENCE ORIGINALE NON DISPONIBILE"
        draw.text(
            (left_x + PAGE_W // 2, image_y + PAGE_H // 2 - 26),
            placeholder, font=font(20, True), fill=muted, anchor="mm",
        )
        note = ref_note or ""
        # Wrap esplicito, senza dipendere da textwrap sulle stringhe italiane.
        words = note.split()
        lines: list[str] = []
        line = ""
        for word in words:
            trial = (line + " " + word).strip()
            if draw.textlength(trial, font=font(14)) > PAGE_W - 120:
                lines.append(line)
                line = word
            else:
                line = trial
        if line:
            lines.append(line)
        for index, text in enumerate(lines):
            draw.text(
                (left_x + PAGE_W // 2, image_y + PAGE_H // 2 + 14 + index * 22),
                text, font=font(14), fill=muted, anchor="mm",
            )

    final = open_rgb(final_path)
    if final.size != (PAGE_W, PAGE_H):
        final = final.resize((PAGE_W, PAGE_H), Image.Resampling.LANCZOS)
    canvas.paste(final, (right_x, image_y))

    draw.rectangle((left_x, image_y, left_x + PAGE_W - 1, image_y + PAGE_H - 1), outline=border)
    draw.rectangle((right_x, image_y, right_x + PAGE_W - 1, image_y + PAGE_H - 1), outline=border)

    reference = f"Reference: {ref_path.relative_to(ROOT).as_posix()}" if ref_path else "Reference: nessuna"
    draw.text((MARGIN, image_y + PAGE_H + 14), reference, font=font(12), fill=muted)
    note = f"Redesign: screenshots/final_redesign_demo/{final_path.name}"
    draw.text((MARGIN, image_y + PAGE_H + 31), note, font=font(12), fill=muted)
    return canvas


EXCLUDED_REFERENCES = [
    (
        "screenshots/orig/investimenti_conti.png",
        "Variante «Conti» dell'area Investimenti: è una sotto-linguetta, non una delle 19 pagine.",
    ),
    (
        "screenshots/orig/investimenti_ricerca.png",
        "Variante «Ricerca» dell'area Investimenti: è una sotto-linguetta, non una delle 19 pagine.",
    ),
    (
        "screenshots/design2_Investments.png",
        "Duplicato della pagina Investimenti, già rappresentata da orig/investimenti.png.",
    ),
    (
        "screenshots/design2_Register.png",
        "Duplicato del Registro, già rappresentato da orig/registro.png.",
    ),
    (
        "screenshots/design_home*.png",
        "Varianti della Panoramica, già rappresentata da orig/home.png.",
    ),
    (
        "screenshots/design2_Help.png",
        "Guida: non è una delle 19 pagine del guscio conteggiate nel manifest.",
    ),
]


def build_index(rows: list[dict]) -> str:
    cards = []
    for row in rows:
        ref = row["reference"] or "Nessuna reference originale"
        badge = "badge-ok" if row["reference"] else "badge-missing"
        cards.append(
            f"""
      <article class="card">
        <header>
          <div><span class="num">{html.escape(row['number'])}</span>
          <h2>{html.escape(row['title'])}</h2></div>
          <span class="badge {badge}">{'Confronto' if row['reference'] else 'Solo redesign'}</span>
        </header>
        <p class="ref">{html.escape(ref)}</p>
        <a href="{html.escape(row['image'])}"><img src="{html.escape(row['image'])}" alt="{html.escape(row['title'])}: originale e redesign affiancati"></a>
        <p class="note">{html.escape(row['note'])}</p>
      </article>"""
        )
    inventory_rows = ''.join(
        f"<li><span>{html.escape(row['title'])}</span><code>{html.escape(row['reference'])}</code></li>"
        for row in rows if row["reference"]
    )
    excluded_rows = ''.join(
        f"<li><code>{html.escape(path)}</code><span>{html.escape(note)}</span></li>"
        for path, note in EXCLUDED_REFERENCES
    )
    return f"""<!doctype html>
<html lang="it">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Cifra · confronto 19 pagine con Money 2000</title>
<style>
  :root {{ color-scheme: light; --ink:#1d1d1f; --muted:#6e6e73; --accent:#0e7c6b;
           --page:#f7f7fa; --card:#fff; --line:#d9d9de; }}
  * {{ box-sizing: border-box; }}
  body {{ margin:0; padding:40px 32px 64px; background:var(--page); color:var(--ink);
          font:15px/1.5 system-ui, -apple-system, "Segoe UI", sans-serif; }}
  .wrap {{ max-width:1500px; margin:0 auto; }}
  .intro h1 {{ font-size:34px; line-height:1.1; letter-spacing:-.02em; margin:0 0 10px; }}
  .intro p {{ max-width:850px; color:var(--muted); margin:0 0 8px; }}
  .summary {{ display:flex; gap:10px; flex-wrap:wrap; margin:24px 0 34px; }}
  .chip {{ padding:8px 13px; border:1px solid var(--line); border-radius:999px;
           background:var(--card); font-size:13px; }}
  .chip strong {{ color:var(--accent); }}
  .grid {{ display:grid; gap:26px; }}
  .card {{ background:var(--card); border:1px solid var(--line); border-radius:16px;
           padding:20px; box-shadow:0 1px 2px rgba(0,0,0,.04); }}
  .card header {{ display:flex; align-items:center; justify-content:space-between; gap:16px; }}
  .card header div {{ display:flex; align-items:center; gap:12px; }}
  .card h2 {{ font-size:21px; margin:0; letter-spacing:-.01em; }}
  .num {{ display:inline-grid; place-items:center; width:38px; height:38px; border-radius:10px;
          background:#ecf7f4; color:var(--accent); font-weight:700; font-size:13px; }}
  .badge {{ font-size:12px; font-weight:650; padding:6px 10px; border-radius:999px; }}
  .badge-ok {{ background:#e6f3ef; color:#0b5f52; }}
  .badge-missing {{ background:#f1f1f5; color:#6e6e73; }}
  .ref {{ color:var(--muted); font-size:13px; margin:8px 0 14px; }}
  .card img {{ display:block; width:100%; height:auto; border-radius:10px; border:1px solid var(--line); }}
  .note {{ color:var(--muted); font-size:13px; margin:13px 0 0; }}
  .inventory {{ margin:0 0 34px; padding:22px 24px; background:var(--card);
                border:1px solid var(--line); border-radius:16px; }}
  .inventory h2 {{ margin:0 0 8px; font-size:20px; letter-spacing:-.01em; }}
  .inventory p {{ color:var(--muted); margin:0 0 14px; }}
  .inventory ul {{ list-style:none; margin:0; padding:0; display:grid;
                   grid-template-columns:repeat(auto-fit,minmax(470px,1fr)); gap:8px 24px; }}
  .inventory li {{ display:flex; justify-content:space-between; gap:16px; font-size:13px;
                   padding:5px 0; border-bottom:1px solid var(--line); }}
  .inventory code {{ color:var(--accent); font-size:12px; overflow-wrap:anywhere; text-align:right; }}
  .inventory .excluded {{ margin-top:20px; padding-top:14px; border-top:1px solid var(--line); }}
  .inventory .excluded h3 {{ margin:0 0 8px; font-size:14px; }}
  .inventory .excluded li {{ display:block; color:var(--muted); }}
  .inventory .excluded code {{ display:block; text-align:left; margin-bottom:2px; }}
  @media (max-width:900px) {{ body {{ padding:24px 14px 40px; }} .intro h1 {{ font-size:26px; }} }}
</style>
</head>
<body><div class="wrap">
  <section class="intro">
    <h1>Cifra · confronto con Microsoft Money 2000</h1>
    <p>Le 19 pagine dichiarate del guscio, affiancate al riferimento disponibile. Le immagini sono
    a 1360×725; il redesign è la cattura cliente, il riferimento può contenere la cornice Windows
    e, in un caso, l’overlay verde di misura.</p>
    <p>Dove non esiste una cattura Money originale, l’artefatto lo dichiara esplicitamente e non
    inventa un confronto.</p>
  </section>
  <div class="summary">
    <span class="chip"><strong>19</strong> pagine</span>
    <span class="chip"><strong>12</strong> con reference Money</span>
    <span class="chip"><strong>7</strong> senza reference dichiarata</span>
    <span class="chip">Build e test: vedi verifica finale</span>
  </div>
  <section class="inventory">
    <h2>Reference Money reali nel repository</h2>
    <p><strong>12 pagine</strong> delle 19 hanno una cattura originale utilizzabile. Le sette restanti
    non hanno alcuna cattura Money nel repository e sono dichiarate nel confronto.</p>
    <ul>{inventory_rows}</ul>
    <div class="excluded">
      <h3>Catture aggiuntive non conteggiate come pagine</h3>
      <ul>{excluded_rows}</ul>
    </div>
  </section>
  <main class="grid">{''.join(cards)}
  </main>
</div></body></html>
"""


def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    rows = []
    for number, title, final_name, ref_path, missing_note in PAGES:
        final_path = FINAL / final_name
        if not final_path.exists():
            raise SystemExit(f"manca la cattura redesign: {final_path}")
        slug = final_name.removesuffix(".png")
        out_name = f"{number}_{slug}.png"
        image = page_canvas(title, number, ref_path, missing_note, final_path)
        image.save(OUT / out_name)
        rows.append({
            "number": number,
            "title": title,
            "image": out_name,
            "reference": ref_path.relative_to(ROOT).as_posix() if ref_path else None,
            "note": missing_note or "Confronto disponibile.",
        })
    (OUT / "index.html").write_text(build_index(rows), encoding="utf-8")
    (OUT / "manifest.json").write_text(
        json.dumps(
            {
                "pages": rows,
                "reference_pages": sum(1 for row in rows if row["reference"]),
                "without_reference_pages": sum(1 for row in rows if not row["reference"]),
                "excluded_references": [
                    {"path": path, "note": note} for path, note in EXCLUDED_REFERENCES
                ],
            },
            ensure_ascii=False,
            indent=2,
        )
        + "\n",
        encoding="utf-8",
    )
    print(f"scritte {len(rows)} pagine in {OUT}")


if __name__ == "__main__":
    main()
