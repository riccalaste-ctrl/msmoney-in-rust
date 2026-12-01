# Calcoli 1:1 — ledger delle prove

> Generato da `tools/calculation_ledger.py`. Non si modifica a mano:
> lo stato viene dalle prove in `proofs/calcoli/`, dai call site in `src/`
> e dal registro `tools/calcoli_registry.json`.

## Sintesi

| Misura | Valore |
|---|---:|
| Calcoli registrati | 31 |
| **Provati e collegati** | **18** |
| Provati ma senza call site | 0 |
| Non dimostrati | 13 |
| Prove discordanti | 0 |

Un calcolo conta come fatto solo se la prova esiste, è coerente e la
funzione è chiamata dal prodotto. Tutto il resto è cantiere dichiarato.

## Per area

| Area | Provati | Non dimostrati |
|---|---:|---:|
| aritmetica | 3 | 1 |
| budget | 0 | 3 |
| fatture | 3 | 1 |
| fisco | 0 | 2 |
| investimenti | 1 | 3 |
| pianificazione | 0 | 1 |
| prestiti | 7 | 2 |
| rendiconti | 3 | 0 |
| valute | 1 | 0 |

## Calcoli

| Calcolo | Area | Simbolo | Prova | Atteso | Ottenuto | Stato |
|---|---|---|---|---:|---:|---|
| `arith__half_up` | aritmetica | `div_round` | sì | 3 | 3 | provata+collegata |
| `arith__half_even` | aritmetica | `Rounding::HalfEven` | — | — | — | non_dimostrata |
| `arith__truncate` | aritmetica | `div_mod` | sì | 1200 | 1200 | provata+collegata |
| `arith__up` | aritmetica | `div_round` | sì | 1300 | 1300 | provata+collegata |
| `currency__conto_eur_itl` | valute | `convert_with_rates` | sì | -193627000 | -193627000 | provata+collegata |
| `loans__rata_francese` | prestiti | `french_payment` | sì | 18871234 | 18871234 | provata+collegata |
| `loans__parametri_fixture` | prestiti | `loan_terms` | sì | 1000000000 | 1000000000 | provata+collegata |
| `loans__italiano` | prestiti | `schedule` | — | — | — | non_dimostrata |
| `loans__taeg` | prestiti | `apr` | — | — | — | non_dimostrata |
| `loans__rate_for_payment` | prestiti | `rate_for_payment` | sì | 500 | 500 | provata+collegata |
| `loans__interesse_rata` | prestiti | `interest_on` | sì | 11 | 11 | provata+collegata |
| `loans__capitale_rata` | prestiti | `schedule` | sì | 11 | 11 | provata+collegata |
| `loans__residuo_rata` | prestiti | `schedule` | sì | 11 | 11 | provata+collegata |
| `loans__interessi_totali` | prestiti | `total_interest` | sì | 42421062 | 42421062 | provata+collegata |
| `reports__conto_economico_2026` | rendiconti | `income_statement` | sì | 413816 | 413816 | provata+collegata |
| `reports__patrimonio_2026` | rendiconti | `net_worth_at` | sì | 100130 | 100130 | provata+collegata |
| `reports__flusso_2026` | rendiconti | `cash_flow` | sì | 413816 | 413816 | provata+collegata |
| `reports__irpef` | fisco | `italian_irpef_with_rate` | — | — | — | non_dimostrata |
| `invoices__totali_campione` | fatture | `signed_totals` | sì | 24840000000 | 24840000000 | provata+collegata |
| `invoices__totali_per_fattura` | fatture | `totals` | sì | 69 | 69 | provata+collegata |
| `invoices__iva_per_aliquota` | fatture | `vat_breakdown` | — | — | — | non_dimostrata |
| `invoices__pagamenti_campione` | fatture | `signed_totals` | sì | 2196000000000 | 2196000000000 | provata+collegata |
| `investments__costo_fifo` | investimenti | `consume_fifo` | — | — | — | non_dimostrata |
| `investments__frazionamento` | investimenti | `apply_tx` | — | — | — | non_dimostrata |
| `investments__valore_mercato` | investimenti | `value` | sì | 40 | 40 | provata+collegata |
| `investments__xirr` | investimenti | `xirr` | — | — | — | non_dimostrata |
| `budget__proiezione` | budget | `budget_projection` | — | — | — | non_dimostrata |
| `auto_budget__scaglioni` | budget | `round_to_step` | — | — | — | non_dimostrata |
| `auto_budget__quota` | budget | `monthly_share` | — | — | — | non_dimostrata |
| `planning__fabbisogno` | pianificazione | `required_monthly` | — | — | — | non_dimostrata |
| `tax__aliquota_media` | fisco | `tax_summary` | — | — | — | non_dimostrata |

## Dettaglio e motivi

### `arith__half_up` — provata+collegata

- Simbolo: `div_round`
- Esito: prova coerente e call site in src/arith.rs:139, src/arith.rs:147, src/arith.rs:157
- Fonte originale: _RoundToInt di inv7.ocx (0x6006a5c3, firma dr) su 10 valori costruiti: l'originale arrotonda mezzi verso l'esterno
- Call site: `src/arith.rs:139`, `src/arith.rs:147`, `src/arith.rs:157`, `src/arith.rs:158`, `src/arith.rs:159`
- Nota: Misurato con l'oracolo: `_RoundToInt` di inv7.ocx (0x6006a5c3) chiamato con la firma `dr` sui valori costruiti restituisce 2,5->3, -2,5->-3, 2,4->2, 2,6->3, 3,5->4, 4,5->5, 0,5->1, -0,5->-1, 2076,468->2076, -2076,468->-2076: mezzi verso l'esterno, cioe' `half_up` (10/10). Le altre regole sbagliano gli stessi valori: half_even 5/10, truncate 3/10, up 7/10.

### `arith__half_even` — non_dimostrata

- Simbolo: `Rounding::HalfEven`
- Esito: nessuna prova registrata
- Nota: Esclusa dall'oracolo: `_RoundToInt` (inv7:6006a5c3, firma `dr` = double in ingresso, intero letto dallo slot argomento) riproduce la regola solo in 5 casi dei 10 costruiti: 2,5 darebbe 2 mentre l'originale scrive 3. Resta disponibile nel modulo ma non e' la regola degli importi.

### `arith__truncate` — provata+collegata

- Simbolo: `div_mod`
- Esito: prova coerente e call site in src/arith.rs:207, src/arith.rs:208, src/arith.rs:209
- Fonte originale: RoundingHelper di inv7.ocx (0x60019ac7, firma rh, canale up=0) su 10 valori costruiti al passo 100: la divisione dell'originale tronca verso lo zero
- Call site: `src/arith.rs:207`, `src/arith.rs:208`, `src/arith.rs:209`, `src/money.rs:92`
- Nota: Provata come divisione troncante dell'originale: `RoundingHelper` (inv7:60019ac7, firma `rh`, canale `up=0`) riporta 1234 -> 1200, -1234 -> -1200, 1250 -> 1200, -1250 -> -1200, 99 -> 0, -99 -> 0, 100 -> 100, -100 -> -100, 149 -> 100, -149 -> -100: dieci casi su dieci uguali a `div_round(v, 100, Truncate) * 100`. Il call site e' `arith::div_mod`, usato da `Money::split` (src/money.rs:92) per spezzare un importo in parti uguali senza perdere centesimi. Non e' la regola degli importi - quella e' `half_up`, provata con `_RoundToInt`.

### `arith__up` — provata+collegata

- Simbolo: `div_round`
- Esito: prova coerente e call site in src/arith.rs:139, src/arith.rs:147, src/arith.rs:157
- Fonte originale: RoundingHelper di inv7.ocx (0x60019ac7, firma rh, canale up=1) su 14 valori costruiti al passo 100: somma passo-1 e tronca verso lo zero
- Call site: `src/arith.rs:139`, `src/arith.rs:147`, `src/arith.rs:157`, `src/arith.rs:158`, `src/arith.rs:159`
- Nota: Provata sul canale `up=1` di `RoundingHelper` (inv7:60019ac7, firma `rh`) con 14 valori costruiti al passo 100: originale e nostro coincidono 14/14, perche' l'originale somma `passo-1` e tronca verso lo zero (1 -> 100, 101 -> 200, 250 -> 300, -1 -> 0, -101 -> 0, -201 -> -100). La regola e' stata allineata in `div_round`: prima arrotondava fuori dallo zero anche sui negativi, ora fa la stessa somma e lo stesso troncamento dell'originale. Serve alle rate intere e ai mesi necessari, sempre positivi, quindi nessun numero visibile cambia; il caso discriminante e' 1250 al passo 100: 1300 per eccesso contro 1200 per difetto.

### `currency__conto_eur_itl` — provata+collegata

- Simbolo: `convert_with_rates`
- Esito: prova coerente e call site in src/engine/currency.rs:65, src/storage.rs:2410
- Fonte originale: fixtures/valuta_estera.mny: movimento di −1.000,00 EUR convertito in −1.936.270 ITL
- Call site: `src/engine/currency.rs:65`, `src/storage.rs:2410`
- Nota: Conto in euro della fixture originale (nostro nome «Corrente», EUR): saldo −100.000 centesimi, uguale a quello letto dall'originale (−10.000.000 diecimillesimi = −1.000,00 EUR); −1.000,00 EUR = −1.936.270 ITL al cambio 1936.27, anch'esso misurato, e il ritorno in euro non perde unità. Misure: proofs/calcoli/currency__conto_eur_itl.oracolo.md

### `loans__rata_francese` — provata+collegata

- Simbolo: `french_payment`
- Esito: prova coerente e call site in src/engine/loans.rs:181, src/engine/loans.rs:369, src/engine/loans.rs:376
- Fonte originale: hacct.amtPI 188.712,34 della fixture .parity/loan_session3.mny (§3.10 di VALUTAZIONE_GAP_X.md)
- Call site: `src/engine/loans.rs:181`, `src/engine/loans.rs:369`, `src/engine/loans.rs:376`, `src/engine/loans.rs:497`, `src/engine/loans.rs:627`
- Nota: 10.000.000 ITL, 5%, 60 rate: la rata calcolata deve essere l'amtPI che l'originale ha scritto nell'archivio.

### `loans__parametri_fixture` — provata+collegata

- Simbolo: `loan_terms`
- Esito: prova coerente e call site in src/engine/loans.rs:281, src/engine/loans.rs:830, src/engine/loans.rs:858
- Fonte originale: .parity/loan_session3.mny, tabella loan_terms importata da hacct
- Call site: `src/engine/loans.rs:281`, `src/engine/loans.rs:830`, `src/engine/loans.rs:858`, `src/engine/loans.rs:921`, `src/mny.rs:1811`
- Nota: I parametri con cui l'originale ha calcolato la rata (capitale, tasso, durata) sono quelli letti dalla fixture: se cambiano, la prova della rata non vale più.

### `loans__italiano` — non_dimostrata

- Simbolo: `schedule`
- Esito: nessuna prova registrata
- Call site: `src/engine/loans.rs:348`, `src/engine/loans.rs:467`, `src/engine/loans.rs:469`, `src/engine/loans.rs:487`, `src/engine/loans.rs:500`
- Nota: Via `.mny` misurata il 16/11 dentro l'oracolo, sulla fixture `fixtures/valuta_estera.mny`: `?HOpen@@YAPAXPADKK@Z` (mnyob99:1058ea79) chiamata con (percorso, 0, 0) torna handle 0x318, quindi il file si apre; `?FIsDocOpen@@YAHXZ` (mnyob99:10590566) pero' resta 0 prima e dopo, cioe' il documento non entra nel motore oggetti. La vtable di `?mnyfileCur@@3VCMoneyFile@@A` (oggetto 0x10885940, vtable 0x10791388) ha 11 slot reali - PreGlobalOfdObjsInit 1061d340, GlobalOfdObjsInit 1061e5c4, PostGlobalOfdObjsInit 1061d3d8, GlobalOfdObjsTerm 1061ec67, PostGlobalOfdObjsTerm 1061dba6, PostClose 1058d329, CloseAllPools 1061e576, OUPoolAcctGet 1061e234, OUPoolPayGet 1061e388, piu' due thunk - e nessuno prende un percorso: l'apertura non passa da questa interfaccia ma da `COfdUtil::OpenFile` (ofdutil:0000f79e) e da `CTransBlock::FFramesOpen` (ofdutil:00018bf6), che vogliono un `COfdEngine` costruito da `CObeliskDLL::InitInstance` (mnyob99:10621388). `CLoan::LcrCalc` (mnyob99:107226ae) chiamata con (0, NULL, 0) su un `CLoan` costruito in memoria zero lancia un'eccezione C++ 0xE06D7363 a 0x7747D444 (RaiseException dentro `CStepLoan::CStepLoan`), non una violazione di accesso: l'originale getta invece di calcolare. Dipendenza minima che basterebbe: un `COfdEngine` vivo, cioe' `CObeliskDLL::InitInstance` eseguita, da cui `COfdPoolAcct` restituisca un `CLoan` vero.

### `loans__taeg` — non_dimostrata

- Simbolo: `apr`
- Esito: nessuna prova registrata
- Call site: `src/engine/loans.rs:674`, `src/engine/loans.rs:679`, `src/engine/loans.rs:683`
- Nota: Via `.mny` misurata il 16/11 dentro l'oracolo, sulla fixture `fixtures/valuta_estera.mny`: `?HOpen@@YAPAXPADKK@Z` (mnyob99:1058ea79) chiamata con (percorso, 0, 0) torna handle 0x318, quindi il file si apre; `?FIsDocOpen@@YAHXZ` (mnyob99:10590566) pero' resta 0 prima e dopo, cioe' il documento non entra nel motore oggetti. La vtable di `?mnyfileCur@@3VCMoneyFile@@A` (oggetto 0x10885940, vtable 0x10791388) ha 11 slot reali - PreGlobalOfdObjsInit 1061d340, GlobalOfdObjsInit 1061e5c4, PostGlobalOfdObjsInit 1061d3d8, GlobalOfdObjsTerm 1061ec67, PostGlobalOfdObjsTerm 1061dba6, PostClose 1058d329, CloseAllPools 1061e576, OUPoolAcctGet 1061e234, OUPoolPayGet 1061e388, piu' due thunk - e nessuno prende un percorso: l'apertura non passa da questa interfaccia ma da `COfdUtil::OpenFile` (ofdutil:0000f79e) e da `CTransBlock::FFramesOpen` (ofdutil:00018bf6), che vogliono un `COfdEngine` costruito da `CObeliskDLL::InitInstance` (mnyob99:10621388). `CLoan::LcrCalc` (mnyob99:107226ae) chiamata con (0, NULL, 0) su un `CLoan` costruito in memoria zero lancia un'eccezione C++ 0xE06D7363 a 0x7747D444 (RaiseException dentro `CStepLoan::CStepLoan`), non una violazione di accesso: l'originale getta invece di calcolare. Vale lo stesso per `FCalcIrr` (mnyob99:105fec03).

### `loans__rate_for_payment` — provata+collegata

- Simbolo: `rate_for_payment`
- Esito: prova coerente e call site in src/engine/loans.rs:865, src/engine/loans.rs:878, src/ui/shell/commands.rs:4082
- Fonte originale: tasso memorizzato dall'originale (hacct.amtRate) ritrovato invertendo la rata che ha scritto
- Call site: `src/engine/loans.rs:865`, `src/engine/loans.rs:878`, `src/ui/shell/commands.rs:4082`
- Nota: Inversione provata: dal pagamento che l'originale ha scritto (18.871.234) sui parametri dell'archivio si ritrova il tasso che l'originale ha scritto, 5,00% → 500 punti base.

### `loans__interesse_rata` — provata+collegata

- Simbolo: `interest_on`
- Esito: prova coerente e call site in src/engine/loans.rs:197, src/engine/loans.rs:599
- Fonte originale: ripartizione «Interessi» di ogni movimento «Capitale» del conto prestito nell'archivio originale
- Call site: `src/engine/loans.rs:197`, `src/engine/loans.rs:599`
- Nota: La fixture prestiti conserva ogni rata spezzata in pagamento e interessi: 11 rate su 11 coincidono. È la prova che ha scoperto un doppio arrotondamento (rata 9: 3.669.307 invece di 3.669.306), corretto in `interest_on`.

### `loans__capitale_rata` — provata+collegata

- Simbolo: `schedule`
- Esito: prova coerente e call site in src/engine/loans.rs:348, src/engine/loans.rs:467, src/engine/loans.rs:469
- Fonte originale: importo del movimento «Capitale» di ogni rata nell'archivio originale
- Call site: `src/engine/loans.rs:348`, `src/engine/loans.rs:467`, `src/engine/loans.rs:469`, `src/engine/loans.rs:487`, `src/engine/loans.rs:500`
- Nota: Quota capitale di ogni rata contro l'importo del movimento «Capitale» che l'originale ha registrato: 11 su 11.

### `loans__residuo_rata` — provata+collegata

- Simbolo: `schedule`
- Esito: prova coerente e call site in src/engine/loans.rs:348, src/engine/loans.rs:467, src/engine/loans.rs:469
- Fonte originale: residuo dopo ogni rata: capitale iniziale meno le quote capitale che l'originale ha registrato
- Call site: `src/engine/loans.rs:348`, `src/engine/loans.rs:467`, `src/engine/loans.rs:469`, `src/engine/loans.rs:487`, `src/engine/loans.rs:500`
- Nota: Residuo dopo ogni rata calcolato dal capitale iniziale meno le quote capitale dell'archivio: 11 su 11 uguali al nostro saldo.

### `loans__interessi_totali` — provata+collegata

- Simbolo: `total_interest`
- Esito: prova coerente e call site in src/engine/loans.rs:488, src/engine/loans.rs:501, src/ui/shell/pages/loans.rs:64
- Fonte originale: somma delle ripartizioni «Interessi» di tutte le rate dell'archivio originale
- Call site: `src/engine/loans.rs:488`, `src/engine/loans.rs:501`, `src/ui/shell/pages/loans.rs:64`, `src/ui/views_more.rs:680`
- Nota: Somma delle ripartizioni «Interessi» delle 11 rate registrate dall'originale contro gli stessi 11 mesi del nostro piano.

### `reports__conto_economico_2026` — provata+collegata

- Simbolo: `income_statement`
- Esito: prova coerente e call site in src/engine/reports.rs:574, src/engine/reports.rs:619, src/ui/app.rs:762
- Fonte originale: screenshots/orig/orig_r_incassi-2026_07_personalizzato.json (Incassi e spese 2026)
- Call site: `src/engine/reports.rs:574`, `src/engine/reports.rs:619`, `src/ui/app.rs:762`, `src/ui/app.rs:767`, `src/ui/shell/rendiconti.rs:1405`
- Nota: Tre campi (entrate, spese, netto) letti dalla cattura «Incassi e spese» 2026 dell'originale.

### `reports__patrimonio_2026` — provata+collegata

- Simbolo: `net_worth_at`
- Esito: prova coerente e call site in src/engine/reports.rs:135, src/engine/reports.rs:639, src/engine/reports.rs:658
- Fonte originale: screenshots/orig/orig_r_patrimonio-20261231_07_personalizzato.json
- Call site: `src/engine/reports.rs:135`, `src/engine/reports.rs:639`, `src/engine/reports.rs:658`, `src/engine/reports.rs:721`, `src/storage.rs:2956`
- Nota: Patrimonio netto al 31/12/2026 letto dalla cattura «Patrimonio netto».

### `reports__flusso_2026` — provata+collegata

- Simbolo: `cash_flow`
- Esito: prova coerente e call site in src/engine/reports.rs:662, src/ui/app.rs:774, src/ui/app.rs:1677
- Fonte originale: screenshots/orig/orig_r_flusso-2026_07_personalizzato.json (colonne mensili)
- Call site: `src/engine/reports.rs:662`, `src/ui/app.rs:774`, `src/ui/app.rs:1677`, `src/ui/shell/rendiconti.rs:1749`, `src/ui/shell/rendiconti.rs:3039`
- Nota: Dodici colonne mensili confrontate una per una con la cattura «Flusso di cassa mensile».

### `reports__irpef` — non_dimostrata

- Simbolo: `italian_irpef_with_rate`
- Esito: nessuna prova registrata
- Call site: `src/engine/reports.rs:398`, `src/engine/reports.rs:430`
- Nota: Via `.mny` misurata il 16/11 dentro l'oracolo, sulla fixture `fixtures/valuta_estera.mny`: `?HOpen@@YAPAXPADKK@Z` (mnyob99:1058ea79) chiamata con (percorso, 0, 0) torna handle 0x318, quindi il file si apre; `?FIsDocOpen@@YAHXZ` (mnyob99:10590566) pero' resta 0 prima e dopo, cioe' il documento non entra nel motore oggetti. La vtable di `?mnyfileCur@@3VCMoneyFile@@A` (oggetto 0x10885940, vtable 0x10791388) ha 11 slot reali - PreGlobalOfdObjsInit 1061d340, GlobalOfdObjsInit 1061e5c4, PostGlobalOfdObjsInit 1061d3d8, GlobalOfdObjsTerm 1061ec67, PostGlobalOfdObjsTerm 1061dba6, PostClose 1058d329, CloseAllPools 1061e576, OUPoolAcctGet 1061e234, OUPoolPayGet 1061e388, piu' due thunk - e nessuno prende un percorso: l'apertura non passa da questa interfaccia ma da `COfdUtil::OpenFile` (ofdutil:0000f79e) e da `CTransBlock::FFramesOpen` (ofdutil:00018bf6), che vogliono un `COfdEngine` costruito da `CObeliskDLL::InitInstance` (mnyob99:10621388). `CLoan::LcrCalc` (mnyob99:107226ae) chiamata con (0, NULL, 0) su un `CLoan` costruito in memoria zero lancia un'eccezione C++ 0xE06D7363 a 0x7747D444 (RaiseException dentro `CStepLoan::CStepLoan`), non una violazione di accesso: l'originale getta invece di calcolare. Per `CTaxCal::DTotTaxDue` (taxutil:295bae3c) serve un `IOfdFile` aperto, cioe' lo stesso motore.

### `invoices__totali_campione` — provata+collegata

- Simbolo: `signed_totals`
- Esito: prova coerente e call site in src/engine/invoices.rs:111, src/engine/invoices.rs:163, src/engine/invoices.rs:315
- Fonte originale: hUKInvForm del campione originale: totale testate 248.400.000,00 ITL (§3.11 di VALUTAZIONE_GAP_X.md)
- Call site: `src/engine/invoices.rs:111`, `src/engine/invoices.rs:163`, `src/engine/invoices.rs:315`, `src/ui/app.rs:1376`, `src/ui/app.rs:6144`
- Nota: 69 fatture lette dall'archivio originale per 248.400.000,00 ITL di testate.

### `invoices__totali_per_fattura` — provata+collegata

- Simbolo: `totals`
- Esito: prova coerente e call site in src/canon/tests.rs:599, src/engine/invoices.rs:27, src/engine/invoices.rs:233
- Fonte originale: invoices.total_x4 del campione originale, confrontato fattura per fattura
- Call site: `src/canon/tests.rs:599`, `src/engine/invoices.rs:27`, `src/engine/invoices.rs:233`, `src/engine/invoices.rs:243`, `src/ui/app.rs:1068`
- Nota: Ogni singola fattura confrontata con il totale che l'originale ha scritto in invoices.total_x4: dimostra la regola «arrotonda la riga, poi somma» documento per documento.

### `invoices__iva_per_aliquota` — non_dimostrata

- Simbolo: `vat_breakdown`
- Esito: nessuna prova registrata
- Call site: `src/engine/invoices.rs:257`, `src/ui/app.rs:1273`
- Nota: Via `.mny` misurata il 16/11 dentro l'oracolo, sulla fixture `fixtures/valuta_estera.mny`: `?HOpen@@YAPAXPADKK@Z` (mnyob99:1058ea79) chiamata con (percorso, 0, 0) torna handle 0x318, quindi il file si apre; `?FIsDocOpen@@YAHXZ` (mnyob99:10590566) pero' resta 0 prima e dopo, cioe' il documento non entra nel motore oggetti. La vtable di `?mnyfileCur@@3VCMoneyFile@@A` (oggetto 0x10885940, vtable 0x10791388) ha 11 slot reali - PreGlobalOfdObjsInit 1061d340, GlobalOfdObjsInit 1061e5c4, PostGlobalOfdObjsInit 1061d3d8, GlobalOfdObjsTerm 1061ec67, PostGlobalOfdObjsTerm 1061dba6, PostClose 1058d329, CloseAllPools 1061e576, OUPoolAcctGet 1061e234, OUPoolPayGet 1061e388, piu' due thunk - e nessuno prende un percorso: l'apertura non passa da questa interfaccia ma da `COfdUtil::OpenFile` (ofdutil:0000f79e) e da `CTransBlock::FFramesOpen` (ofdutil:00018bf6), che vogliono un `COfdEngine` costruito da `CObeliskDLL::InitInstance` (mnyob99:10621388). `CLoan::LcrCalc` (mnyob99:107226ae) chiamata con (0, NULL, 0) su un `CLoan` costruito in memoria zero lancia un'eccezione C++ 0xE06D7363 a 0x7747D444 (RaiseException dentro `CStepLoan::CStepLoan`), non una violazione di accesso: l'originale getta invece di calcolare. `AmtTaxTotalFromList` (taxutil:295bb6e3) vuole una `COfdListTrn` di un file aperto.

### `invoices__pagamenti_campione` — provata+collegata

- Simbolo: `signed_totals`
- Esito: prova coerente e call site in src/engine/invoices.rs:111, src/engine/invoices.rs:163, src/engine/invoices.rs:315
- Fonte originale: hUKInvPayments del campione originale: 61 pagamenti, 219.600.000,00 ITL
- Call site: `src/engine/invoices.rs:111`, `src/engine/invoices.rs:163`, `src/engine/invoices.rs:315`, `src/ui/app.rs:1376`, `src/ui/app.rs:6144`
- Nota: 61 pagamenti per 219.600.000,00 ITL, con il numero di righe che l'originale ha scritto.

### `investments__costo_fifo` — non_dimostrata

- Simbolo: `consume_fifo`
- Esito: nessuna prova registrata
- Call site: `src/engine/investments.rs:261`, `src/engine/investments.rs:344`
- Nota: Via `.mny` misurata il 16/11 dentro l'oracolo, sulla fixture `fixtures/valuta_estera.mny`: `?HOpen@@YAPAXPADKK@Z` (mnyob99:1058ea79) chiamata con (percorso, 0, 0) torna handle 0x318, quindi il file si apre; `?FIsDocOpen@@YAHXZ` (mnyob99:10590566) pero' resta 0 prima e dopo, cioe' il documento non entra nel motore oggetti. La vtable di `?mnyfileCur@@3VCMoneyFile@@A` (oggetto 0x10885940, vtable 0x10791388) ha 11 slot reali - PreGlobalOfdObjsInit 1061d340, GlobalOfdObjsInit 1061e5c4, PostGlobalOfdObjsInit 1061d3d8, GlobalOfdObjsTerm 1061ec67, PostGlobalOfdObjsTerm 1061dba6, PostClose 1058d329, CloseAllPools 1061e576, OUPoolAcctGet 1061e234, OUPoolPayGet 1061e388, piu' due thunk - e nessuno prende un percorso: l'apertura non passa da questa interfaccia ma da `COfdUtil::OpenFile` (ofdutil:0000f79e) e da `CTransBlock::FFramesOpen` (ofdutil:00018bf6), che vogliono un `COfdEngine` costruito da `CObeliskDLL::InitInstance` (mnyob99:10621388). `CLoan::LcrCalc` (mnyob99:107226ae) chiamata con (0, NULL, 0) su un `CLoan` costruito in memoria zero lancia un'eccezione C++ 0xE06D7363 a 0x7747D444 (RaiseException dentro `CStepLoan::CStepLoan`), non una violazione di accesso: l'originale getta invece di calcolare. `CPosition::GetCostBasis` (inv7:600357ca) vuole una posizione costruita dalla vista di portafoglio.

### `investments__frazionamento` — non_dimostrata

- Simbolo: `apply_tx`
- Esito: nessuna prova registrata
- Call site: `src/engine/investments.rs:396`, `src/engine/investments.rs:441`, `src/engine/investments.rs:447`, `src/engine/investments.rs:456`, `src/engine/investments.rs:457`
- Nota: Via `.mny` misurata il 16/11 dentro l'oracolo, sulla fixture `fixtures/valuta_estera.mny`: `?HOpen@@YAPAXPADKK@Z` (mnyob99:1058ea79) chiamata con (percorso, 0, 0) torna handle 0x318, quindi il file si apre; `?FIsDocOpen@@YAHXZ` (mnyob99:10590566) pero' resta 0 prima e dopo, cioe' il documento non entra nel motore oggetti. La vtable di `?mnyfileCur@@3VCMoneyFile@@A` (oggetto 0x10885940, vtable 0x10791388) ha 11 slot reali - PreGlobalOfdObjsInit 1061d340, GlobalOfdObjsInit 1061e5c4, PostGlobalOfdObjsInit 1061d3d8, GlobalOfdObjsTerm 1061ec67, PostGlobalOfdObjsTerm 1061dba6, PostClose 1058d329, CloseAllPools 1061e576, OUPoolAcctGet 1061e234, OUPoolPayGet 1061e388, piu' due thunk - e nessuno prende un percorso: l'apertura non passa da questa interfaccia ma da `COfdUtil::OpenFile` (ofdutil:0000f79e) e da `CTransBlock::FFramesOpen` (ofdutil:00018bf6), che vogliono un `COfdEngine` costruito da `CObeliskDLL::InitInstance` (mnyob99:10621388). `CLoan::LcrCalc` (mnyob99:107226ae) chiamata con (0, NULL, 0) su un `CLoan` costruito in memoria zero lancia un'eccezione C++ 0xE06D7363 a 0x7747D444 (RaiseException dentro `CStepLoan::CStepLoan`), non una violazione di accesso: l'originale getta invece di calcolare. Serve un frazionamento reale oppure una `CPosition` viva (inv7:60035fdb).

### `investments__valore_mercato` — provata+collegata

- Simbolo: `value`
- Esito: prova coerente e call site in src/engine/investments.rs:66, src/engine/investments.rs:81, src/engine/investments.rs:134
- Fonte originale: investment_tx degli archivi originali: importo scritto dall'originale = prezzo × quote
- Call site: `src/engine/investments.rs:66`, `src/engine/investments.rs:81`, `src/engine/investments.rs:134`, `src/engine/investments.rs:152`, `src/engine/investments.rs:208`
- Nota: Provato sugli acquisti reali degli 8 archivi: l'importo che l'originale ha scritto è prezzo × quote con un solo arrotondamento, comprese le righe con prezzo a tre decimali e risultato sotto il centesimo.

### `investments__xirr` — non_dimostrata

- Simbolo: `xirr`
- Esito: nessuna prova registrata
- Call site: `src/engine/portfolio_analysis.rs:167`
- Nota: Via `.mny` misurata il 16/11 dentro l'oracolo, sulla fixture `fixtures/valuta_estera.mny`: `?HOpen@@YAPAXPADKK@Z` (mnyob99:1058ea79) chiamata con (percorso, 0, 0) torna handle 0x318, quindi il file si apre; `?FIsDocOpen@@YAHXZ` (mnyob99:10590566) pero' resta 0 prima e dopo, cioe' il documento non entra nel motore oggetti. La vtable di `?mnyfileCur@@3VCMoneyFile@@A` (oggetto 0x10885940, vtable 0x10791388) ha 11 slot reali - PreGlobalOfdObjsInit 1061d340, GlobalOfdObjsInit 1061e5c4, PostGlobalOfdObjsInit 1061d3d8, GlobalOfdObjsTerm 1061ec67, PostGlobalOfdObjsTerm 1061dba6, PostClose 1058d329, CloseAllPools 1061e576, OUPoolAcctGet 1061e234, OUPoolPayGet 1061e388, piu' due thunk - e nessuno prende un percorso: l'apertura non passa da questa interfaccia ma da `COfdUtil::OpenFile` (ofdutil:0000f79e) e da `CTransBlock::FFramesOpen` (ofdutil:00018bf6), che vogliono un `COfdEngine` costruito da `CObeliskDLL::InitInstance` (mnyob99:10621388). `CLoan::LcrCalc` (mnyob99:107226ae) chiamata con (0, NULL, 0) su un `CLoan` costruito in memoria zero lancia un'eccezione C++ 0xE06D7363 a 0x7747D444 (RaiseException dentro `CStepLoan::CStepLoan`), non una violazione di accesso: l'originale getta invece di calcolare. `CPMRetData::NumIRR` (inv7:60026932) resta un getter su dati WOSA.

### `budget__proiezione` — non_dimostrata

- Simbolo: `budget_projection`
- Esito: nessuna prova registrata
- Call site: `src/engine/mod.rs:54`, `src/ui/views_more.rs:124`
- Nota: Via `.mny` misurata il 16/11 dentro l'oracolo, sulla fixture `fixtures/valuta_estera.mny`: `?HOpen@@YAPAXPADKK@Z` (mnyob99:1058ea79) chiamata con (percorso, 0, 0) torna handle 0x318, quindi il file si apre; `?FIsDocOpen@@YAHXZ` (mnyob99:10590566) pero' resta 0 prima e dopo, cioe' il documento non entra nel motore oggetti. La vtable di `?mnyfileCur@@3VCMoneyFile@@A` (oggetto 0x10885940, vtable 0x10791388) ha 11 slot reali - PreGlobalOfdObjsInit 1061d340, GlobalOfdObjsInit 1061e5c4, PostGlobalOfdObjsInit 1061d3d8, GlobalOfdObjsTerm 1061ec67, PostGlobalOfdObjsTerm 1061dba6, PostClose 1058d329, CloseAllPools 1061e576, OUPoolAcctGet 1061e234, OUPoolPayGet 1061e388, piu' due thunk - e nessuno prende un percorso: l'apertura non passa da questa interfaccia ma da `COfdUtil::OpenFile` (ofdutil:0000f79e) e da `CTransBlock::FFramesOpen` (ofdutil:00018bf6), che vogliono un `COfdEngine` costruito da `CObeliskDLL::InitInstance` (mnyob99:10621388). `CLoan::LcrCalc` (mnyob99:107226ae) chiamata con (0, NULL, 0) su un `CLoan` costruito in memoria zero lancia un'eccezione C++ 0xE06D7363 a 0x7747D444 (RaiseException dentro `CStepLoan::CStepLoan`), non una violazione di accesso: l'originale getta invece di calcolare. Per `CBgtEng::UseBgt` (mnyob99:1053ecaf) serve un `COfdBgt` da `COfdPoolBgt` dello stesso motore.

### `auto_budget__scaglioni` — non_dimostrata

- Simbolo: `round_to_step`
- Esito: nessuna prova registrata
- Call site: `src/arith.rs:198`, `src/arith.rs:199`, `src/arith.rs:200`, `src/arith.rs:201`, `src/arith.rs:202`
- Nota: Scaglioni via `round_to_step` (half-up). `RoundingHelper` (inv7:60019ac7) e' misurato - 1234 al livello 100 da' 1200 per difetto e 1300 per eccesso - ma espone solo difetto ed eccesso: il valore piu' vicino lo compone `CBgtEng` (mnyob99:1053eb68) sui propri `AddRow`/`SetAmts`, che richiedono un `COfdBgt` aperto dal core Money.

### `auto_budget__quota` — non_dimostrata

- Simbolo: `monthly_share`
- Esito: nessuna prova registrata
- Call site: `src/engine/auto_budget.rs:119`, `src/engine/auto_budget.rs:162`
- Nota: Via `.mny` misurata il 16/11 dentro l'oracolo, sulla fixture `fixtures/valuta_estera.mny`: `?HOpen@@YAPAXPADKK@Z` (mnyob99:1058ea79) chiamata con (percorso, 0, 0) torna handle 0x318, quindi il file si apre; `?FIsDocOpen@@YAHXZ` (mnyob99:10590566) pero' resta 0 prima e dopo, cioe' il documento non entra nel motore oggetti. La vtable di `?mnyfileCur@@3VCMoneyFile@@A` (oggetto 0x10885940, vtable 0x10791388) ha 11 slot reali - PreGlobalOfdObjsInit 1061d340, GlobalOfdObjsInit 1061e5c4, PostGlobalOfdObjsInit 1061d3d8, GlobalOfdObjsTerm 1061ec67, PostGlobalOfdObjsTerm 1061dba6, PostClose 1058d329, CloseAllPools 1061e576, OUPoolAcctGet 1061e234, OUPoolPayGet 1061e388, piu' due thunk - e nessuno prende un percorso: l'apertura non passa da questa interfaccia ma da `COfdUtil::OpenFile` (ofdutil:0000f79e) e da `CTransBlock::FFramesOpen` (ofdutil:00018bf6), che vogliono un `COfdEngine` costruito da `CObeliskDLL::InitInstance` (mnyob99:10621388). `CLoan::LcrCalc` (mnyob99:107226ae) chiamata con (0, NULL, 0) su un `CLoan` costruito in memoria zero lancia un'eccezione C++ 0xE06D7363 a 0x7747D444 (RaiseException dentro `CStepLoan::CStepLoan`), non una violazione di accesso: l'originale getta invece di calcolare. `CBgtEng::SetAmts` (mnyob99:1053f22b) lavora sulle mappe di `CBgtEng`, vuote senza `COfdBgt`.

### `planning__fabbisogno` — non_dimostrata

- Simbolo: `required_monthly`
- Esito: nessuna prova registrata
- Call site: `src/engine/planning.rs:186`, `src/engine/planning.rs:188`
- Nota: Via `.mny` misurata il 16/11 dentro l'oracolo, sulla fixture `fixtures/valuta_estera.mny`: `?HOpen@@YAPAXPADKK@Z` (mnyob99:1058ea79) chiamata con (percorso, 0, 0) torna handle 0x318, quindi il file si apre; `?FIsDocOpen@@YAHXZ` (mnyob99:10590566) pero' resta 0 prima e dopo, cioe' il documento non entra nel motore oggetti. La vtable di `?mnyfileCur@@3VCMoneyFile@@A` (oggetto 0x10885940, vtable 0x10791388) ha 11 slot reali - PreGlobalOfdObjsInit 1061d340, GlobalOfdObjsInit 1061e5c4, PostGlobalOfdObjsInit 1061d3d8, GlobalOfdObjsTerm 1061ec67, PostGlobalOfdObjsTerm 1061dba6, PostClose 1058d329, CloseAllPools 1061e576, OUPoolAcctGet 1061e234, OUPoolPayGet 1061e388, piu' due thunk - e nessuno prende un percorso: l'apertura non passa da questa interfaccia ma da `COfdUtil::OpenFile` (ofdutil:0000f79e) e da `CTransBlock::FFramesOpen` (ofdutil:00018bf6), che vogliono un `COfdEngine` costruito da `CObeliskDLL::InitInstance` (mnyob99:10621388). `CLoan::LcrCalc` (mnyob99:107226ae) chiamata con (0, NULL, 0) su un `CLoan` costruito in memoria zero lancia un'eccezione C++ 0xE06D7363 a 0x7747D444 (RaiseException dentro `CStepLoan::CStepLoan`), non una violazione di accesso: l'originale getta invece di calcolare. `CForecast` (mnyob99:10503466) e `CInflation::ApplyInflation` (105a0c70) restano legati allo stesso motore.

### `tax__aliquota_media` — non_dimostrata

- Simbolo: `tax_summary`
- Esito: nessuna prova registrata
- Call site: `src/ui/app.rs:776`
- Nota: Via `.mny` misurata il 16/11 dentro l'oracolo, sulla fixture `fixtures/valuta_estera.mny`: `?HOpen@@YAPAXPADKK@Z` (mnyob99:1058ea79) chiamata con (percorso, 0, 0) torna handle 0x318, quindi il file si apre; `?FIsDocOpen@@YAHXZ` (mnyob99:10590566) pero' resta 0 prima e dopo, cioe' il documento non entra nel motore oggetti. La vtable di `?mnyfileCur@@3VCMoneyFile@@A` (oggetto 0x10885940, vtable 0x10791388) ha 11 slot reali - PreGlobalOfdObjsInit 1061d340, GlobalOfdObjsInit 1061e5c4, PostGlobalOfdObjsInit 1061d3d8, GlobalOfdObjsTerm 1061ec67, PostGlobalOfdObjsTerm 1061dba6, PostClose 1058d329, CloseAllPools 1061e576, OUPoolAcctGet 1061e234, OUPoolPayGet 1061e388, piu' due thunk - e nessuno prende un percorso: l'apertura non passa da questa interfaccia ma da `COfdUtil::OpenFile` (ofdutil:0000f79e) e da `CTransBlock::FFramesOpen` (ofdutil:00018bf6), che vogliono un `COfdEngine` costruito da `CObeliskDLL::InitInstance` (mnyob99:10621388). `CLoan::LcrCalc` (mnyob99:107226ae) chiamata con (0, NULL, 0) su un `CLoan` costruito in memoria zero lancia un'eccezione C++ 0xE06D7363 a 0x7747D444 (RaiseException dentro `CStepLoan::CStepLoan`), non una violazione di accesso: l'originale getta invece di calcolare. Idem per `CTaxCal::DMarginalTaxRate` (taxutil:295bad22).

