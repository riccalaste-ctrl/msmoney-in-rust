# Riconciliazione funzioni tradotte

Generato da `tools/translated_accounting.py` il 2026-11-14T17:17:19+00:00. I numeri vengono dal codice, da `tools/functions_overrides.json` e dai file di prova in `proofs/translated/`; nessun valore è scritto a mano.

## Totali

| Misura | Valore | Fonte |
|---|---:|---|
| File Rust tradotti | 127 | `src/translated/**/*.rs` |
| Definizioni `fn` | 3106 | scansione delle righe `fn` |
| Definizioni `pub fn` | 2572 | scansione delle righe `pub fn` |
| Voci in matrice | 2549 | `functions_overrides.json` |
| Accettate (`compila`) | 2547 | stato della matrice |
| **Con prova di equivalenza** | **12** | `proofs/translated/*.json` |
| **Provate e collegate** | **12** | prova + call site nel prodotto |
| Collegate con prova | 12 | prove + call site |
| **Accettate senza prova** | **2535** | differenza misurata |

## Funzioni con prova originale↔replica

| Funzione | Indirizzo | Voce matrice | Casi | Call site | File di prova | Stato |
|---|---|---|---:|---|---|---|
| `between` | `6006985a` | `inv7:6006985a` | 10/10 | `src/ui/shell/format.rs:71`, `src/ui/shell/format.rs:84`, `src/ui/shell/format.rs:99`, `src/ui/shell/format.rs:116` | `proofs/translated/inv7__6006985a__between.json` | provata + collegata |
| `calculate_roi` | `6003f44d` | `inv7:6003f44d` | 8/8 | `src/engine/portfolio_view.rs:306` | `proofs/translated/inv7__6003f44d__calculate_roi.json` | provata + collegata |
| `days_in_month_original` | `600bd0ac` | `inv7:600bd0ac` | 16/16 | `src/ui/shell/format.rs:107` | `proofs/translated/inv7__600bd0ac__days_in_month_original.json` | provata + collegata |
| `is_alpha` | `600be24c` | `inv7:600be24c` | 9/9 | `src/engine/currency.rs:43` | `proofs/translated/inv7__600be24c__is_alpha.json` | provata + collegata |
| `is_digit` | `600be267` | `inv7:600be267` | 8/8 | `src/ui/shell/forms.rs:301` | `proofs/translated/inv7__600be267__is_digit.json` | provata + collegata |
| `is_leap_year` | `600bdcad` | `inv7:600bdcad` | 12/12 | `src/ui/shell/format.rs:108` | `proofs/translated/inv7__600bdcad__is_leap_year.json` | provata + collegata |
| `is_space` | `600be231` | `inv7:600be231` | 8/8 | `src/ui/shell/forms.rs:281` | `proofs/translated/inv7__600be231__is_space.json` | provata + collegata |
| `is_valid_currency_id` | `6009877b` | `inv7:6009877b` | 7/7 | `src/engine/currency.rs:50` | `proofs/translated/inv7__6009877b__is_valid_currency_id.json` | provata + collegata |
| `is_valid_date_char` | `6006faed` | `inv7:6006faed` | 15/15 | `src/ui/shell/forms.rs:293` | `proofs/translated/inv7__6006faed__is_valid_date_char.json` | provata + collegata |
| `make_four_digit_year` | `600bd92d` | `inv7:600bd92d` | 15/15 | `src/ui/shell/format.rs:72`, `src/ui/shell/format.rs:85`, `src/ui/shell/forms.rs:307` | `proofs/translated/inv7__600bd92d__make_four_digit_year.json` | provata + collegata |
| `upper_ascii` | `600bfb55` | `inv7:600bfb55` | 8/8 | `src/engine/currency.rs:83`, `src/engine/currency.rs:93` | `proofs/translated/inv7__600bfb55__upper_ascii.json` | provata + collegata |
| `valid_date_params` | `600bd7d9` | `inv7:600bd7d9` | 12/12 | `src/ui/shell/forms.rs:308` | `proofs/translated/inv7__600bd7d9__valid_date_params.json` | provata + collegata |

## Come si legge la tabella

- `casi` è il numero di input confrontati; `equal` è il numero di output identici.
- L'output originale è letto da `inv7.ocx` con `tools/inv7_oracle.exe`, non dal decompilato.
- L'output replica è letto da `translated_probe`, che chiama i wrapper di `src/translated/api.rs`.
- Un call site è tale solo se la chiamata parte da `src/` fuori da `src/translated/` e da `src/bin/translated_probe.rs`.

## Funzioni accettate senza prova

Le altre **2535** voci `compila` non hanno ancora un file con input, output originale, output replica ed esito. Non vengono conteggiate come implementate: la matrice le accetta perché il corpo Rust compila, non perché sia stata dimostrata l'equivalenza. Il ledger dei batch riporta per ogni batch quante prove esistono e quante sono collegate.

## Perché “130 mila” non compare

Il corpus P-Code contiene 130.629 righe in 314 batch, ma nel repository non ci sono 130.000 corpi Rust. Le definizioni misurabili sono quelle della tabella; il numero del corpus non viene usato come copertura del prodotto.

## Limiti tecnici registrati

- Le funzioni con stato `compila` ma senza file in `proofs/translated/` restano senza prova di equivalenza; non basta un `cargo check`.
- L'oracolo copre le funzioni leaf pure richiamabili senza stato globale. Funzioni che richiedono inizializzazione COM o oggetti `State` non sono state dichiarate provate.
- Le voci di dialogo senza cattura originale restano `non_catturata`; il loro legame è registrato come `risolto_handler` o `risolto_risorsa` con l'evidenza PE/xref, e non viene inventata una funzione di apertura.
