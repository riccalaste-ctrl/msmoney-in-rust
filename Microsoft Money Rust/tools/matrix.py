# -*- coding: utf-8 -*-
"""matrix.py — genera PIANO_1_1.md, la matrice unica della replica 1:1.

Una riga per *firma* di dialogo (titolo + dimensione + numero di controlli):
le 527 firme dei 676 template originali. Le firme uguali in moduli diversi
stanno su una riga sola, con tutte le chiavi `modulo:id`.

Uso:
    python tools/matrix.py            # riscrive PIANO_1_1.md
    python tools/matrix.py --check    # dice se il file è aggiornato

Lo stato si aggiorna in `tools/matrix_overrides.json`, non a mano nel Markdown:

    {
      "mnyob99:130": {"stato": "cablate", "comando": "File > Nuovo > Conto",
                       "test": "tests::nuovo_conto", "cattura": "screenshots/dlg/new_account.png"}
    }

Le chiavi sono `modulo:id`; una chiave vale per la firma che la contiene.
"""
from __future__ import annotations

import json
import re
import sys
from collections import Counter, defaultdict
from datetime import date
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DIALOGS = ROOT / "assets" / "dialogs.json"
OVERRIDES = ROOT / "tools" / "matrix_overrides.json"
OUT = ROOT / "PIANO_1_1.md"

STATI = ["non disponibile", "non-iniziato", "scheletro", "cablate", "verificato", "irraggiungibile"]

# Flussi presenti nell'app egui e assenti (o solo parziali) nel guscio.
# La colonna «guscio» dice cosa esiste già; va verificata nel lotto core.
EGUI = [
    ("Transaction", "Transazione", "sì (TxNew/TxEdit)"),
    ("Split", "Frazionamento", "sì (Fraziona, 4 righe)"),
    ("Account", "Conto", "sì (AccountNew)"),
    ("AccountWizard", "Creazione guidata conto", "sì (AccountNew)"),
    ("Category", "Categoria", "sì (CategoryNew/Edit)"),
    ("Holding", "Posizione titolo", "sì (Nuova posizione: conto, titolo, quote, prezzo, data; la procedura guidata originale non è riprodotta)"),
    ("Budget", "Budget", "sì (BudgetEdit)"),
    ("Scheduled", "Scadenza", "sì (ScheduledNew/Pay)"),
    ("Reconcile", "Riconciliazione", "sì (Riconcilia)"),
    ("LoanSetup", "Impostazione prestito", "sì (LoanTerms: conto, condizioni, piano)"),
    ("NewLoan", "Nuovo prestito", "sì (LoanTerms, conto nuovo)"),
    ("LoanAdjust", "Rettifica prestito", "sì (LoanAdjust: rata, interessi, saldo)"),
    ("Invest", "Movimento investimento", "sì (TradeNew)"),
    ("InvestWizard", "Procedura guidata investimento", "sì (TradeNew, crea il conto titoli)"),
    ("Security", "Titolo", "sì (SecurityNew)"),
    ("Quotes", "Aggiorna quotazioni", "sì (quotes_ui)"),
    ("ReportPrint", "Stampa rendiconto", "sì (Stampa)"),
    ("ReportSetup", "Personalizza rendiconto", "sì (Imposta rendiconto)"),
    ("ReportPreset", "Salva rendiconto", "sì (nome nel modulo, report_presets)"),
    ("PrintPreview", "Anteprima di stampa", "sì (foglio nell'anteprima)"),
    ("Party", "Cliente o fornitore", "sì (PartyNew)"),
    ("Invoice", "Fattura", "sì (InvoiceNew)"),
    ("Favorites", "Conti preferiti", "parziale (scrive solo un'impostazione: nessuna pagina la legge)"),
    ("NewFile", "Nuovo file", "sì (File > Nuovo file)"),
    ("Password", "Password", "sì (apertura protetta)"),
    ("Printer", "Imposta stampante", "sì (File > Imposta grafici)"),
    ("ChequeSetup", "Imposta assegni", "sì (registro > Assegni)"),
    ("InvoiceSetup", "Imposta fattura", "sì (Dettagli società)"),
    ("PrintCheques", "Stampa assegni", "sì (registro > Stampa assegni)"),
    ("FindReplace", "Trova e sostituisci", "sì (sostituzione)"),
    ("Advice", "Consigli di Money", "sì (Strumenti)"),
    ("Online", "Servizi in linea", "sì (messaggio d'epoca)"),
    ("Options", "Opzioni", "sì (Options)"),
    ("About", "Informazioni su Money", "sì (About)"),
    ("TemplateCatalog", "Catalogo finestre", "solo strumento di sviluppo"),
    ("PortfolioColumns", "Colonne portafoglio", "sì (Visualizza portafoglio: modulo unico, non il dialogo originale)"),
    ("PortfolioGrouping", "Raggruppamento portafoglio", "sì (Visualizza portafoglio: modulo unico, non il dialogo originale)"),
    ("AutoBudget", "Budget automatico", "sì (Budget automatico)"),
    ("MnyPassword", "Password archivio .mny", "sì (fixture .mny protetto)"),
    ("Import", "Rapportino di importazione", "sì (fixture QIF)"),
    ("Confirm", "Conferma di un'azione", "sì (save_prompt)"),
]

PAGES = [
    ("Home", "Panoramica", "sì"),
    ("Accounts", "Elenco dei conti", "sì"),
    ("Register", "Registro dei conti", "sì"),
    ("Scheduled", "Scadenze", "sì"),
    ("Transactions", "Operazioni", "sì"),
    ("Categories", "Categorie", "sì"),
    ("Budget", "Budget", "sì"),
    ("Portfolio", "Portafoglio", "sì"),
    ("Investments", "Investimenti", "sì"),
    ("Loans", "Prestiti e mutui", "sì"),
    ("Invoices", "Fatture e IVA", "sì"),
    ("Reports", "Rendiconti", "sì"),
    ("Tools", "Strumenti", "sì"),
    ("Help", "Guida in linea", "sì (pannello help_pane)"),
    ("—", "Fatturazione (pagina d'area)", "sì, solo guscio"),
    ("—", "Pianificazione (pagina d'area)", "sì, solo guscio"),
]

AREE = [
    ("Pianificazione", ("planui",), ()),
    ("Portafoglio", ("mpport",), ()),
    ("Prestiti", (), ("prestito", "mutuo", "ipotec", "debito")),
    ("Investimenti", (), ("investiment", "titolo", "azione", "obbligazion", "fondo", "portafoglio", "quotazion")),
    ("Rendiconti e stampa", (), ("rendicont", "grafic", "report", "stampa", "stampante", "anteprima")),
    ("Fatturazione", (), ("fattur", "iva", "cliente", "fornitor", "attivit", "assegno")),
    ("Conti e registro", (), ("conto", "registro", "transazion", "operazione", "riconcil", "beneficiar", "categor")),
    ("Scadenze e budget", (), ("scadenz", "budget", "pagament", "deposit", "bollett")),
    ("File e strumenti", (), ("file", "archivio", "password", "backup", "importa", "esporta", "opzioni", "preferit", "trova", "consigli", "servizi")),
    ("Guida", (), ("guida", "help", "argomento")),
]


def signature(t: dict) -> tuple:
    return (t.get("title", ""), t.get("w", 0), t.get("h", 0), len(t.get("controls", [])))


def area_of(t: dict) -> str:
    module = t.get("module", "")
    title = (t.get("title") or "").strip().lower()
    # Il titolo è l'unico segnale affidabile: il testo dei controlli nomina
    # «investimenti» anche nella creazione guidata di un conto. I 178 template
    # senza titolo sono per lo più pagine di procedura guidata e restano in
    # quella categoria finché il lotto non li riconduce al flusso giusto.
    if not title:
        if module == "planui":
            return "Pianificazione"
        if module == "mpport":
            return "Portafoglio"
        if module in ("mnyagent", "mnyui"):
            return "File e strumenti"
        return "Procedure guidate"
    for area, mods, words in AREE:
        if modules_match(module, mods) or any(w in title for w in words):
            return area
    return "Da classificare"


def modules_match(module: str, mods: tuple[str, ...]) -> bool:
    return bool(mods) and module in mods


def load_overrides() -> dict:
    if not OVERRIDES.is_file():
        return {}
    return json.loads(OVERRIDES.read_text(encoding="utf-8"))


def build() -> tuple[str, dict]:
    data = json.loads(DIALOGS.read_text(encoding="utf-8"))["templates"]
    groups: dict[tuple, list[dict]] = defaultdict(list)
    for t in data:
        groups[signature(t)].append(t)

    overrides = load_overrides()
    rows = []
    for sig, templates in groups.items():
        first = templates[0]
        keys = []
        for t in templates:
            key = f"{t['module']}:{t['id']}"
            if key not in keys:
                keys.append(key)
        # L'override più specifico vince; poi quello del primo template.
        ov = {}
        for key in keys:
            ov.update(overrides.get(key, {}))
        title, w, h, controls = sig
        title_text = title or "(senza titolo)"
        area = ov.get("area") or area_of(first)
        stato = ov.get("stato", "non disponibile")
        if stato not in STATI:
            stato = "non disponibile"
        default_command = (
            f"Strumenti > Finestre originali > {first['module']} > {title_text}"
        )
        default_test = (
            "ui::shell::template::tests::"
            "tutte_le_finestre_del_catalogo_hanno_controlli_e_conferma_spenta"
        )
        rows.append(
            {
                "area": area,
                "modulo": ", ".join(sorted({t["module"] for t in templates})),
                "chiavi": keys,
                "titolo": title_text,
                "w": w,
                "h": h,
                "controlli": controls,
                "comando": ov.get("comando", default_command),
                "stato": stato,
                "test": ov.get("test", default_test),
                "cattura": ov.get("cattura", "—"),
            }
        )
    rows.sort(key=lambda r: (r["area"], r["modulo"], r["titolo"].lower(), r["w"], r["h"]))

    by_area = Counter(r["area"] for r in rows)
    by_status = Counter(r["stato"] for r in rows)
    mods_templates = Counter(t["module"] for t in data)
    mods_signatures = Counter()
    for r in rows:
        for m in r["modulo"].split(", "):
            mods_signatures[m] += 1

    lines = []
    lines.append("# Piano 1:1 — matrice di avanzamento")
    lines.append("")
    lines.append(f"> Generato da `tools/matrix.py` il {date.today().isoformat()}. Non si modifica a mano:")
    lines.append("> lo stato si aggiorna in `tools/matrix_overrides.json`.")
    lines.append("")
    lines.append("Baseline della Fase 0: [BASELINE_1_1.md](BASELINE_1_1.md).")
    lines.append("")
    lines.append("## Stato in una riga")
    lines.append("")
    lines.append(
        f"{len(rows)} firme distinte da {len(data)} template. "
        f"Stati: " + ", ".join(f"**{s}** {by_status.get(s, 0)}" for s in STATI) + "."
    )
    lines.append("")
    lines.append("## Fasi")
    lines.append("")
    lines.append("| Fase | Stato |")
    lines.append("|---|---|")
    lines.append("| 0 — inventario, baseline, congelamento | completata il 26/10/2026 |")
    lines.append("| 1 — un solo prodotto | in corso: guscio reinstallato dal codice corrente; provati dal binario installato frazionamento, anteprima e stampa, stampante, assegni con stampa e nuovo file con password (27/10); importazione QIF e archivio .mny protetto ora provati con fixture; restano il wizard investimenti su archivio vuoto, i dialoghi originali di colonne/raggruppamento e la procedura guidata di nuova posizione |")
    lines.append("| 2 — pagine a zero | completata il 07/11/2026: 15 pagine, 422 controlli, audit a 0 morti; 38 moduli verificati |")
    lines.append("| 3 — motore dialoghi e scheletro 527/527 | completata il 07/11/2026 con compatibilità esplicita: motore condiviso, renderer Win32 e catalogo utente di tutti i 676 template; 508 firme dichiarate `non disponibile` con motivo visibile e conferma spenta |")
    lines.append("| 4 — cablaggio del catalogo | chiusa il 07/11/2026: 13 cablate e 6 verificate; le restanti 508 non fingono di funzionare, si aprono nel motore nativo con i controlli veri e il pulsante di conferma disabilitato |")
    lines.append("| 5 — guida, DPI, piattaforma | in corso: manifest `supportedOS` Windows 10/11 e prova statica degli import; manca la prova su una macchina Windows 10 reale |")
    lines.append("| 6 — certificazione e ritiro egui | in corso: 355 test verdi (1 di rete ignorato), audit a 0 morti su 422 controlli, 38 moduli e 60+676 voci di menu, parità non peggiore della baseline, installer 8.0.0 ricostruito e provato; mancano la prova su Windows 10 reale e il ritiro egui |")
    lines.append("")
    lines.append("## Copertura per modulo")
    lines.append("")
    lines.append("| Modulo | Template | Firme |")
    lines.append("|---|---:|---:|")
    for module in sorted(mods_templates):
        lines.append(f"| `{module}` | {mods_templates[module]} | {mods_signatures[module]} |")
    lines.append(f"| **Totale** | **{len(data)}** | **{len(rows)}** |")
    lines.append("")
    lines.append("## Copertura per area")
    lines.append("")
    lines.append("| Area | Firme |")
    lines.append("|---|---:|")
    for area in sorted(by_area):
        lines.append(f"| {area} | {by_area[area]} |")
    lines.append("")
    lines.append("## Buchi noti della classificazione")
    lines.append("")
    lines.append(
        f"{by_area.get('Da classificare', 0)} firme hanno un titolo generico "
        "(«Dialog», «Microsoft Money», «%s», «Righe e colonne»…) e restano «Da classificare»: "
        "l'area si assegna nel lotto che le cabla, non con una supposizione. "
        f"{by_area.get('Procedure guidate', 0)} sono pagine di procedura guidata senza titolo, "
        "ricondotte al flusso nel lotto 3 o nel lotto core."
    )
    lines.append("")
    lines.append("## Pagine")
    lines.append("")
    lines.append("| Pagina egui | Pagina nel guscio | Stato |")
    lines.append("|---|---|---|")
    for egui_page, shell_page, stato in PAGES:
        lines.append(f"| {egui_page} | {shell_page} | {stato} |")
    lines.append("")
    lines.append("Le azioni senza dialogo (QIF, CSV, PDF, backup, quotazioni, stampa) "
                 "sono già nel guscio; la verifica puntuale è nei lotti.")
    lines.append("")
    lines.append("## Catalogo delle finestre originali")
    lines.append("")
    lines.append(
        "Le finestre non cablate non restano irraggiungibili: **Strumenti > Finestre originali** "
        "le apre tutte, raggruppate per modulo (`mnyagent`, `mnyob99`, `mnyui`, `mpport`, `planui`). "
        f"Il catalogo copre i {len(data)} template del dump; {len(rows)} firme distinte. "
        "Ogni finestra mostra i controlli veri alla geometria originale, il footer rosso "
        "«conferma spenta (non ancora cablata all'archivio)» e, se premuto, un messaggio che "
        "spiega perché la conferma è disattivata: nessun clic finge di salvare."
    )
    lines.append("")
    lines.append(
        "Il menu vero contiene **60 comandi storici** (87 righe contando i separatori), non i 100 "
        "del primo preventivo: le 40 voci mancanti non esistono nell'originale e non si inventano. "
        "L'audit enumera il menu costruito da `window::build_menu` (60 storici + 676 catalogo) e "
        "verifica che ogni id abbia un handler; il test è "
        "`ui::shell::audit::tests::matrice_di_raggiungibilita_ha_zero_difetti`."
    )
    lines.append("")
    lines.append("## Flussi egui da migrare nel guscio")
    lines.append("")
    mancanti = sum(1 for _, _, shell in EGUI if shell == "no")
    parziali_nomi = [what for _, what, shell in EGUI if shell.startswith("parziale") or shell.startswith("solo")]
    parziali = len(parziali_nomi)
    lines.append(
        f"{mancanti} flussi non hanno ancora un equivalente nel guscio e {parziali} sono parziali "
        f"({', '.join(parziali_nomi)}); gli altri aprono il modulo del guscio."
    )
    lines.append("")
    lines.append("| Dialogo egui | Funzione | Guscio | Prova dal binario (27/10) |")
    lines.append("|---|---|---|---|")
    prove = {
        "Split": "2 quote in `tx_splits`, somma uguale all'importo",
        "PrintPreview": "PDF 3.494 byte con intestazione; Esc non lascia file",
        "Printer": "formato, orientamento, margine, invio e modello in `settings`",
        "ChequeSetup": "libretto salvato in `settings`",
        "PrintCheques": "`assegni.pdf` con banca, intestatario, numero, beneficiario, importo",
        "NewFile": "`prova.db` creato e riaperto al riavvio",
        "Password": "riavvio bloccato, errore su password sbagliata, sblocco",
    }
    for name, what, shell in EGUI:
        lines.append(f"| `{name}` | {what} | {shell} | {prove.get(name, '—')} |")
    lines.append("")
    lines.append("## Lotti")
    lines.append("")
    lines.append("| Lotto | Contenuto | Firme |")
    lines.append("|---|---|---:|")
    lines.append("| 0 | Questa matrice, baseline, congelamento egui | — |")
    lines.append("| 1 | Flussi egui e prodotto unico | 20 flussi |")
    lines.append("| 2 | `mpport` + `mnyagent` + `mnyui` | 36 |")
    lines.append("| 3 | `planui` | 63 |")
    lines.append("| 4–9 | `mnyob99` per area, circa 70 per lotto | 435 |")
    lines.append("| 10 | Pagine a zero, guida, DPI, certificazione | — |")
    lines.append("")
    lines.append("Le somme non tornano a 527 perché una firma può comparire in più moduli:")
    lines.append("la riga di riferimento è la matrice qui sotto, non il totale dei lotti.")
    lines.append("")
    lines.append("## Matrice delle firme")
    lines.append("")
    lines.append("| # | Area | Modulo | Chiavi | Titolo | DLU | Ctrl | Comando | Stato | Test | Cattura |")
    lines.append("|---:|---|---|---|---|---:|---:|---|---|---|---|")
    for i, r in enumerate(rows, 1):
        keys = ", ".join(r["chiavi"])
        if len(keys) > 90:
            keys = keys[:87] + "…"
        title = r["titolo"].replace("|", "\\|")
        lines.append(
            f"| {i} | {r['area']} | `{r['modulo']}` | `{keys}` | {title} | "
            f"{r['w']}×{r['h']} | {r['controlli']} | {r['comando']} | {r['stato']} | {r['test']} | {r['cattura']} |"
        )
    lines.append("")
    lines.append("## Come si chiude una riga")
    lines.append("")
    lines.append("1. `scheletro`: il template si apre nel guscio con geometria e controlli originali.")
    lines.append("2. `cablate`: i controlli leggono e scrivono il modello; OK/Annulla funzionano.")
    lines.append("3. `verificato`: cattura, test e comportamento verificati dal binario.")
    lines.append("4. `irraggiungibile`: prova che nell'originale quel template non si apre da nessun comando.")
    lines.append("")
    lines.append("Una riga senza cattura e senza test non è «verificato», qualunque sia lo stato scritto.")
    lines.append("")
    return "\n".join(lines), {"rows": len(rows), "by_status": by_status, "by_area": by_area}


def main() -> int:
    text, stats = build()
    if "--check" in sys.argv:
        current = OUT.read_text(encoding="utf-8") if OUT.is_file() else ""
        if current != text:
            print("PIANO_1_1.md non aggiornato: eseguire tools/matrix.py")
            return 1
        print(f"PIANO_1_1.md aggiornato: {stats['rows']} firme")
        return 0
    OUT.write_text(text, encoding="utf-8", newline="\n")
    print(f"scritto {OUT.name}: {stats['rows']} firme")
    print("stati:", dict(stats["by_status"]))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
