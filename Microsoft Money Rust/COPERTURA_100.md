# Copertura 100% — inventario unico

Generato da `tools/build_coverage_100.py` il 13/11/2026.
Ogni voce ha uno stato esplicito; `non_classificata` non è un esito ammesso.

## Sintesi

| Oggetto | Attuale | Traguardo |
|---|---:|---:|
| Pagine esatte | 0/22 | 22/22 |
| Firme catturate | 13/527 | 527/527 |
| Repliche dialogo catturate | 17/527 | 527/527 |
| Firme bloccate | 27 | 0 |
| Firme irraggiungibili | 487 | 0 |
| Template censiti | 676/676 | 676/676 |
| Template con firma | 520/676 | 676/676 |
| Voci di menu | 60/100 | 100/100 |
| Funzioni accettate | 2545 | 2545 |
| Funzioni collegate al prodotto | 1 | tutte le osservabili |

## Pagine

| Pagina | Pixel diversi | Esito | Tabelle | Funzione |
|---|---:|---|---|---|
| `home` | 22033 | differente | accounts, transactions, scheduled | `src/ui/shell/pages/home.rs::paint_home_base` |
| `conti` | 4588 | differente | accounts, settings | `src/ui/shell/pages/accounts.rs::paint_accounts` |
| `registro` | 555747 | differente | transactions, tx_splits, accounts, categories, payees | `src/ui/shell/pages/register.rs::paint_register` |
| `pagamenti` | 1489 | differente | scheduled, scheduled_occurrences, accounts, payees | `src/ui/shell/pagamenti.rs::paint` |
| `investimenti` | 10820 | differente | securities, security_prices, holdings, positions, investment_tx | `src/ui/shell/investimenti.rs::paint_investments` |
| `investimenti_portafoglio` | 27084 | differente | securities, security_prices, holdings, lots, positions, investment_tx | `src/ui/shell/investimenti.rs::paint_portfolio` |
| `investimenti_conti` | 3099 | differente | accounts, holdings, positions, securities | `src/ui/shell/investimenti.rs::paint_accounts` |
| `rendiconti` | 3900 | differente | accounts, transactions, categories, budgets, holdings, securities, scheduled | `src/ui/shell/rendiconti.rs::paint` |
| `rendiconti_disponibilita` | 3508 | differente | accounts, transactions, holdings | `src/ui/shell/rendiconti/disponibilita.rs::paint` |
| `rendiconti_impegni` | 3328 | differente | scheduled, scheduled_occurrences, loan_terms, loan_plan, accounts | `src/ui/shell/rendiconti/impegni.rs::paint` |
| `rendiconti_investimenti` | 1999 | differente | securities, holdings, positions, security_prices, investment_tx | `src/ui/shell/rendiconti/investimenti.rs::paint` |
| `rendiconti_imposte` | 1150 | differente | transactions, categories, invoices | `src/ui/shell/rendiconti/imposte.rs::paint` |
| `rendiconti_mensili` | 2018 | differente | transactions, categories, budgets | `src/ui/shell/rendiconti/gruppi.rs::paint` |
| `rendiconti_preferiti` | 1440 | differente | settings | `src/ui/shell/rendiconti/gruppi.rs::paint` |
| `rendiconto_destinazioni` | 7484 | differente | transactions, categories, tx_splits | `src/ui/shell/rendiconti.rs::paint_report` |
| `rendiconto_categorie` | 25469 | differente | transactions, categories, tx_splits | `src/ui/shell/rendiconti.rs::paint_report` |
| `rendiconto_patrimonio` | 683 | differente | accounts, transactions, holdings | `src/ui/shell/rendiconti/disponibilita.rs::paint` |
| `rendiconto_saldo` | 683 | differente | accounts, transactions | `src/ui/shell/rendiconti/disponibilita.rs::paint` |
| `rendiconto_scadenzario` | 1044 | differente | scheduled, scheduled_occurrences | `src/ui/shell/rendiconti/impegni.rs::paint` |
| `rendiconto_investimenti` | 1335 | differente | accounts, holdings, positions, securities, security_prices | `src/ui/shell/rendiconti/investimenti.rs::paint` |
| `fatturazione` | 21787 | differente | parties, invoices, invoice_lines, invoice_payments, products, settings | `src/ui/shell/pages/invoices.rs::paint_invoices` |
| `pianificazione` | 154 | differente | budgets, budget_years, budget_months, scheduled, loan_terms | `src/ui/shell/attivita.rs::paint_planning` |

## Firme

| Stato | Conteggio |
|---|---:|
| `bloccata` | 27 |
| `catturata` | 13 |
| `irraggiungibile` | 487 |

Le firme catturate sono 13; le bloccate 27 e le irraggiungibili 487. Il dettaglio è in `COPERTURA_100.json` e in `PARITA_AUDIT.md`.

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
