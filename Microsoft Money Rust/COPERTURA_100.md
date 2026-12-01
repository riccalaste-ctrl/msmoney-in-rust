# Copertura 100% — inventario unico

Generato da `tools/build_coverage_100.py` il 15/11/2026.
Ogni voce ha uno stato esplicito; `non_classificata` non è un esito ammesso.

## Sintesi

| Oggetto | Attuale | Traguardo |
|---|---:|---:|
| Pagine esatte | 0/22 | 22/22 |
| Firme catturate | 14/527 | 527/527 |
| Repliche dialogo catturate | 14/527 | 527/527 |
| Pixel L3 dei dialoghi catturati | 336816 | 0 |
| Dialoghi catturati a 0 px | 1/14 | tutti |
| Firme bloccate | 27 | 0 |
| Firme irraggiungibili | 486 | 0 |
| Template censiti | 676/676 | 676/676 |
| Template con firma | 520/676 | 676/676 |
| Voci di menu | 60/100 | 100/100 |
| Funzioni accettate | 2547 | 2547 |
| Funzioni con prova di equivalenza | 12 | tutte le osservabili |
| Funzioni provate e collegate al prodotto | 12 | tutte le osservabili |
| Funzioni collegate al prodotto | 12 | tutte le osservabili |
| Funzioni accettate senza prova | 2535 | 0 |
| Dialoghi con handler originale risolto (PE/xref) | 158/527 | 527/527 |
| Dialoghi con handler candidato (`DoModal` + id) | 66 | 0 |
| Dialoghi con sola risorsa RT_DIALOG (nessun xref) | 303 | 0 |
| Dialoghi con blocco esplicito | 0 | 0 |

## Confronto prima/dopo

| Voce | Prima | Dopo |
|---|---:|---:|
| Pixel L3 dei 14 dialoghi certificati | 340.711 | **336.816** |
| Dialoghi a 0 px | 1/14 | **1/14** |
| Firme con L1/L2 esatti | 14/14 | **14/14** |
| 12042 — nuova password | template grezzo, 10.078 px | `open_password_dialog`, **5.742 px** |
| 12324 — nuovo prestito | template grezzo, 15.450 px | `Act::LoanNew`, **15.384 px** |
| 12289 — rettifica saldo | template grezzo, 13.963 px | `open_loan_balance_dialog`, 14.111 px |
| 16168 — rinomina prestito | template grezzo, 4.298 px | `open_loan_rename_dialog`, 4.490 px |
| 12233 — imposta grafici | template grezzo, 25.735 px | `open_report_print_dialog`, 25.901 px |
| 12072 — importa | template grezzo, 75.619 px | `open_import_picker`, 75.619 px |

Il totale scende di 3.895 px. I quattro dialoghi peggiorati sono riportati con
il delta positivo; la causa e la funzione che carica i dati sono in
`DIALOGHI_PARITA.md`.

## Pagine

| Pagina | Pixel diversi | Esito | Tabelle | Funzione |
|---|---:|---|---|---|
| `home` | — | non_misurata | accounts, transactions, scheduled | `src/ui/shell/pages/home.rs::paint_home_base` |
| `conti` | — | non_misurata | accounts, settings | `src/ui/shell/pages/accounts.rs::paint_accounts` |
| `registro` | — | non_misurata | transactions, tx_splits, accounts, categories, payees | `src/ui/shell/pages/register.rs::paint_register` |
| `pagamenti` | — | non_misurata | scheduled, scheduled_occurrences, accounts, payees | `src/ui/shell/pagamenti.rs::paint` |
| `investimenti` | — | non_misurata | securities, security_prices, holdings, positions, investment_tx | `src/ui/shell/investimenti.rs::paint_investments` |
| `investimenti_portafoglio` | — | non_misurata | securities, security_prices, holdings, lots, positions, investment_tx | `src/ui/shell/investimenti.rs::paint_portfolio` |
| `investimenti_conti` | — | non_misurata | accounts, holdings, positions, securities | `src/ui/shell/investimenti.rs::paint_accounts` |
| `rendiconti` | — | non_misurata | accounts, transactions, categories, budgets, holdings, securities, scheduled | `src/ui/shell/rendiconti.rs::paint` |
| `rendiconti_disponibilita` | — | non_misurata | accounts, transactions, holdings | `src/ui/shell/rendiconti/disponibilita.rs::paint` |
| `rendiconti_impegni` | — | non_misurata | scheduled, scheduled_occurrences, loan_terms, loan_plan, accounts | `src/ui/shell/rendiconti/impegni.rs::paint` |
| `rendiconti_investimenti` | — | non_misurata | securities, holdings, positions, security_prices, investment_tx | `src/ui/shell/rendiconti/investimenti.rs::paint` |
| `rendiconti_imposte` | — | non_misurata | transactions, categories, invoices | `src/ui/shell/rendiconti/imposte.rs::paint` |
| `rendiconti_mensili` | — | non_misurata | transactions, categories, budgets | `src/ui/shell/rendiconti/gruppi.rs::paint` |
| `rendiconti_preferiti` | — | non_misurata | settings | `src/ui/shell/rendiconti/gruppi.rs::paint` |
| `rendiconto_destinazioni` | — | non_misurata | transactions, categories, tx_splits | `src/ui/shell/rendiconti.rs::paint_report` |
| `rendiconto_categorie` | — | non_misurata | transactions, categories, tx_splits | `src/ui/shell/rendiconti.rs::paint_report` |
| `rendiconto_patrimonio` | — | non_misurata | accounts, transactions, holdings | `src/ui/shell/rendiconti/disponibilita.rs::paint` |
| `rendiconto_saldo` | — | non_misurata | accounts, transactions | `src/ui/shell/rendiconti/disponibilita.rs::paint` |
| `rendiconto_scadenzario` | — | non_misurata | scheduled, scheduled_occurrences | `src/ui/shell/rendiconti/impegni.rs::paint` |
| `rendiconto_investimenti` | — | non_misurata | accounts, holdings, positions, securities, security_prices | `src/ui/shell/rendiconti/investimenti.rs::paint` |
| `fatturazione` | 30478 | differente | parties, invoices, invoice_lines, invoice_payments, products, settings | `src/ui/shell/pages/invoices.rs::paint_invoices` |
| `pianificazione` | 14666 | differente | budgets, budget_years, budget_months, scheduled, loan_terms | `src/ui/shell/attivita.rs::paint_planning` |

## Firme

| Stato | Conteggio |
|---|---:|
| `bloccata` | 27 |
| `catturata` | 14 |
| `irraggiungibile` | 486 |

Le firme catturate sono 14; le bloccate 27 e le irraggiungibili 486. Il dettaglio è in `COPERTURA_100.json` e in `PARITA_AUDIT.md`.

## Funzioni tradotte

| Funzione | Indirizzo | Casi | Call site | Prova |
|---|---|---:|---:|---|
| `between` | `6006985a` | 10/10 | 4 | `proofs/translated/inv7__6006985a__between.json` |
| `calculate_roi` | `6003f44d` | 8/8 | 1 | `proofs/translated/inv7__6003f44d__calculate_roi.json` |
| `days_in_month_original` | `600bd0ac` | 16/16 | 1 | `proofs/translated/inv7__600bd0ac__days_in_month_original.json` |
| `is_alpha` | `600be24c` | 9/9 | 1 | `proofs/translated/inv7__600be24c__is_alpha.json` |
| `is_digit` | `600be267` | 8/8 | 1 | `proofs/translated/inv7__600be267__is_digit.json` |
| `is_leap_year` | `600bdcad` | 12/12 | 1 | `proofs/translated/inv7__600bdcad__is_leap_year.json` |
| `is_space` | `600be231` | 8/8 | 1 | `proofs/translated/inv7__600be231__is_space.json` |
| `is_valid_currency_id` | `6009877b` | 7/7 | 1 | `proofs/translated/inv7__6009877b__is_valid_currency_id.json` |
| `is_valid_date_char` | `6006faed` | 15/15 | 1 | `proofs/translated/inv7__6006faed__is_valid_date_char.json` |
| `make_four_digit_year` | `600bd92d` | 15/15 | 3 | `proofs/translated/inv7__600bd92d__make_four_digit_year.json` |
| `upper_ascii` | `600bfb55` | 8/8 | 2 | `proofs/translated/inv7__600bfb55__upper_ascii.json` |
| `valid_date_params` | `600bd7d9` | 12/12 | 1 | `proofs/translated/inv7__600bd7d9__valid_date_params.json` |

## Template e menu

Template nel dump: **676**. Firme che li coprono: **520**.
Voci di menu lette da `tools/orig_menus.txt`: **60** (il traguardo di 100 comprende le voci storiche e il catalogo).

## Canon

| Entità | Stato | Mancanti | Extra | Cambiate |
|---|---|---:|---:|---:|
| `accounts` | da_eseguire | 0 | 0 | 0 |
| `categories` | da_eseguire | 0 | 0 | 0 |
| `transactions` | da_eseguire | 0 | 0 | 0 |
| `splits` | da_eseguire | 0 | 0 | 0 |
| `securities` | da_eseguire | 0 | 0 | 0 |
| `prices` | da_eseguire | 0 | 0 | 0 |
| `payees` | da_eseguire | 0 | 0 | 0 |
| `budgets` | da_eseguire | 0 | 0 | 0 |

Il gate `canon_gate.py` ammette ancora `splits` bloccato e `raw_tables` non coperto: finché restano, il 100% non è raggiunto.

## Manifest del riferimento

Stato: **fallito**. Mancanti: `Yahoo/lib/msmquote-4.14.0.jar`, `Yahoo/runtime/jre/lib/modules`. Diversi: `esempio.mny`.
