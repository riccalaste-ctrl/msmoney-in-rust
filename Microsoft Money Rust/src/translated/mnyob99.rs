//! Traduzioni 1:1 da `mnyob99.dll` (nucleo Money), lotti 1B-11..1B-36.
//!
//! Lotti: 744 funzioni `compila` di `CDebtOptimizer`, `CDebtAccount`,
//! `CForecastAccumLoan`, `CDebtEvent`, `CForecast`, `CForecastBucket`,
//! `CForecastQueueItem`, `CForecastItem`, `CForecastAccum`, `CViewTrn`,
//! `CReport`, `CReconStmt`, `CReportPopup`, `CWndChart`, `CReportDisplay`,
//! `CAmountEdit`, `CMiniReport`, `CCalendar`, `CNvcTemplates`, `CMoneyFile`,
//! `CButtonEdit`, `CTrnContextMenu`, `CBgtKey`, `CConcept`, `CBgtData`,
//! `CMoneyMCListBox`, `CRateEdit`, `CRecon`, `CMoneyDuelCat`, `CSizer`,
//! `CListBoxCategory`, `CComboBoxCat`, `CDateEdit`, `CPlace`, `CGenData`,
//! `CForecastSavPlan`, `CMiniReportAB`, `CInflation`, `CAmtBillCustom`,
//! `CComboBoxAcctDC`, `CComboBoxTaxYear`, `CListBoxTaxYear`, `CComboBoxAcct`,
//! `CMoneyBaseComboBox`, `CWndReport`, `CDebtAcctDlg`, `CReconStmtTrn`,
//! `CSpendingThermometers`, `CChartOTDSect`, `CHeadlineSect`, `CListBoxSec`,
//! `CMoneyComboBox`, `CComboBoxPerson`, `CBgtEng`, `CNadGroup`,
//! `CForecastItemRef`, `CAddressEdit`, `CListBoxQuotes`, `CColumnSizer`,
//! `CSimpleReport`, `CMoneyListBox`, `CListBoxTrnAB`, `COFDComboBox`,
//! `COFDListBox`, `CListPopup`, `CComboBoxAcctGrp`, `CComboBoxBank`,
//! `CComboBoxCrnc`, `CComboBoxSec`, `CListBoxTrn`, `CListContextMenu`,
//! `CMileageRates`, `CQuarterlyPayments`, `CNewListPopupBank`,
//! `CAdvFindDialogPage`, `CHomePaneSect`, `PUF`, `CBgtBill`, `CBillSP`,
//! `CHomepageSectMgr`, `CMenuPopupAcct`, `CReconTrn`, `CAddressLabel`,
//! `BAB`, `COnlineWrapper`, `HtmlOutput`, `CContentModuleMgr`,
//! `CPayeeWizard`, `CInsiderItem`, `CDlgNewProj`, `CDlgRenameProj`,
//! `CPortReviewReport`, `CReminderMgr`, `CValidate`, `CInvBar` e `FIsError`,
//! tutte leaf: nessuna
//! chiamata, nessuna tabella dati, nessuna vtable, nessuna jumptable e nessuna
//! base assoluta. Gli offset sono quelli del decompilato.
//!
//! Dopo il lotto 1B-10 `ocvt` conserva un solo corpo modellabile
//! (`CJetCvt::operator=`); gli altri candidati puliti sono `Catch` o runtime
//! CRT, mentre `UpdateEcst` dereferenzia l'oggetto puntato da `this+0x10`.
//! `ofx` ha 13 corpi puliti, `ofcimp` 0, `mplplan` 0 funzioni reali (i suoi 140
//! candidati sono tutti handler `Catch` da 6 byte). Il successivo modulo di
//! calcolo/dati con un blocco omogeneo sufficiente e' quindi `mnyob99`, nucleo
//! Money: la classe `CDebtOptimizer` ha 37 corpi leaf puliti, di cui 30 scelti.
//!
//! Struttura `CDebtOptimizer` ricostruita dagli offset osservati:
//!
//! - `DRP_PLANTYPE` a `+0x10`, `DRP_ERROR` a `+0x14`.
//! - `CAmt` pool a `+0x28/+0x2c/+0x30`, extra a `+0x38/+0x3c/+0x40`,
//!   ex-used a `+0x48/+0x4c/+0x50`, income a `+0x78/+0x7c/+0x80`,
//!   bonus a `+0xd8/+0xdc/+0xe0`.
//! - Date `double`: finish a `+0x68`, end a `+0x70`, income a `+0x98`,
//!   bonus a `+0xf8`; `today` a `+0xa8`.
//! - Frequenze/valori: income a `+0x88`, `CInstIncome` a `+0x90`,
//!   `LRounding` a `+0xa0`, bonus a `+0xe8`, `CInstBonus` a `+0xf0`,
//!   `MonBonus` a `+0x100`.
//! - Flag di calcolo valido a `+0x11c`.
//!
//! Asimmetrie conservate: `SetDtFinish`, `SetFrqIncome`, `SetCInstIncome`,
//! `SetDtIncome`, `SetLRounding`, `SetFrqBonus` azzerano `+0x11c` prima della
//! scrittura, mentre `SetDtEnd`, `SetCInstBonus`, `SetDtBonus` e `SetMonBonus`
//! non lo fanno. `SetAmtPool`, `SetAmtExtra`, `SetAmtIncome` e `SetAmtBonus`
//! azzerano il flag dopo aver copiato le tre dword del `CAmt`.
//!
//! `CAmt` e' un valore da 12 byte restituito per puntatore nascosto, come nel
//! decompilato: i getter scrivono tre dword nell'`out`. I campi da 4 byte che
//! nel binario contengono indirizzi restano handle `u32`; qui non sono toccati.
//!
//! Lotto 1B-12: completati i sette accessori `CDebtOptimizer` rimasti
//! (`SetHobjAcctSel`, `IviewResultsGet`, `DrptCalcType`, `CdbtacctGet`,
//! `CdbtevntGet`, `DirtyCalc`, `operator=` no-op) e aggiunti 23 accessori di
//! `CDebtAccount`. Quest'ultima classe usa `CAmt` a `+0x30` (balance), `+0x40`
//! (limit), `+0x78` (min), `+0x98` (fees), `+0xa8` (spend); date/valori a
//! `+0x50` (payment), `+0x58` (frequenza), `+0x60` (`CInst`), `+0xb8`
//! (`DtIntRateChg`); flag a `+0xcc/+0xd0/+0xd4`, handle `HobjBillMatch` a
//! `+0xd8`, `FFirstPaid` a `+0x120`. I campi non toccati restano fuori.
//!
//! Lotto 1B-13: completati i 14 accessori `CDebtAccount` rimasti e aggiunti 16
//! accessori di `CForecastAccumLoan`, la struttura di accumulo prestiti dello
//! stesso blocco di calcolo debiti. Layout osservato: `FDRP` a `+0x18`, `FLent`
//! a `+0x1c`, `FCoupon` a `+0x20`; `CAmt` bal a `+0x8/+0xc/+0x10` e balloon a
//! `+0x58/+0x5c/+0x60`; `DtLast` a `+0x28`, `DtEnd` a `+0x30`, `DRate` a
//! `+0x38`, `CLoanLength` a `+0x44`. `PfcalnNextGet` restituisce un puntatore
//! memorizzato a `+0x68` (handle `u32`) ed e' lasciato fuori; il copy ctor
//! `10506e03` resta fuori perche' duplica la copia integrale gia' coperta dai
//! getter/setter scelti. `DnmidGet` restituisce l'handle a `+0xe4`; i `CAmt`
//! usano il puntatore nascosto e copiano tre dword.
//!
//! Lotto 1B-14: completati `CForecastAccumLoan::PfcalnNextGet` e il copy ctor,
//! aggiunti i 7 accessori `CDebtEvent` e 21 accessori `CForecast`.
//! `CDebtEvent` ha `Dt` a `+8`, `Amt` a `+0x10/+0x14/+0x18`, pre-balance a
//! `+0x38`, interest a `+0x48`, extra a `+0x68`; il copiatore segue i campi
//! osservati, saltando `+4`, `+0xc` e `+0x24` come l'originale. `CForecast`
//! espone errori/flag a `+0x130/+0x134/+0x144/+0x148/+0x150`, inizializzazione
//! a `+0x114`, frequenza a `+0x104`, opzioni a `+0x110`, pump a `+0x14c`,
//! `HfcaMac` a `+0x124`, `CInflation` interna a `+0xb8`, `Dbtopt` a `+0x260`
//! (handle `u32`) e indici Fcb a `+0x118/+0x11c`; `_GetBaseClass`/`GetRuntimeClass`
//! restano fuori per dipendenza da globali `classCObject_exref`/`classCForecast`.
//!
//! Lotto 1B-15: 30 accessori/copiatori/costruttori di `CForecastBucket`,
//! `CForecastQueueItem`, `CForecastItem` e `CForecastAccum`, piu'
//! `NComparePfciDt`. `CForecastBucket` ha un handle/base a `+0` usato da
//! `GrfGrpGet` (legge `+0x100` della base), date a `+8/+0x10`, array `CAmt` a
//! `+0x18/+0x68` (5 voci, stride `0x10`) e `+0xb8` (2 voci), contributi a
//! `+0xd8/+0xe8`, indici Fci a `+0xf8/+0xec/+0xf0`, flag a `+0xfc`, coda a
//! `+0x108`. Il copy ctor copia 0/8/0x10, i tre array, i campi
//! `0xd8..0x100` e il blocco `0x108`, saltando `0xe4` e `0x104` come
//! l'originale. `CForecastQueueItem` ha `Dt` a `+8`, `Frq` a `+0x14`,
//! `CFrqInst` a `+0x18`, `CAmt` a `+0x28`, `Grp` a `+0x38`; il copiatore parte
//! da `+8` e salta `+0x34`. `CForecastItem` ha `Dt` a 0, `CAmt` a `+8`,
//! `Pfcb` (handle) a `+0x3c`; il copiatore salta `+4/+0x14/+0x24/+0x34`.
//! `CForecastAccum` ha int a 0 e `FCATYPE` a `+4`; i due costruttori scrivono
//! i campi. `NComparePfciDt` dereferenzia due puntatori a double forniti dal
//! chiamante (nel modello, chiavi ottenute da due `CForecast*` validi); non
//! usa globali, tabelle `DAT_*` o basi assolute.
//!
//! Lotto 1B-16: 30 accessori di `CViewTrn`, tutti leaf e senza chiamate. La
//! struttura osservata usa `+8` come tipo della vista, `+0xc`/`+0x10` per la
//! selezione `Cs`, `+0x14`/`+0x18` per `GrfTt`, `+0x24` per `Ast`, `+0x28` per
//! `GrfAst`, `+0x2c` per `At`, `+0x30` per `GrfAt`, il vettore `Hcat` a
//! `+0x34/+0x38/+0x3c`, `Hpay` a `+0x48`, `Hproj` a `+0x4c`, `Hsec` a `+0xa8`,
//! `Act` a `+0xac`, `Sct` a `+0xb4`, `GrfSct` a `+0xb8`, `GrfUser` a `+0xc0`,
//! i flag a `+0xc4`, `FBusinessAcctOnly` a `+0xc8`, `IncludeWatchAccount` a
//! `+0xcc` e `Grfpsb` a `+0xd0`. I flag occupano i bit 0..4 di `+0xc4`
//! (`Spent`, `Received`, `Unprinted`, `Unsent`, `Transfer`); `FVisChildren`
//! usa il bit 4 e i tre handle `Hcat`. Gli enum sono a 32 bit; `Hcat` ha passo
//! `4` e nessun controllo di bounds, come il decompilato.
//!
//! Lotto 1B-17: completati i 19 getter costanti rimasti di `CViewTrn` e aggiunti
//! 11 setter/getter semplici di `CReport`, il secondo gruppo coerente dell'area
//! report/view. `CReport` usa `+0x1330` idle, `+0x1334` clean-fonts, `+0x133c`
//! in-generation, `+0x1340/+0x1344/+0x1348` handle HFONT, `+0x1350` popup,
//! `+0x1368` maybe-dirty, `+0x1370/+0x1374/+0x1378` `CAmt` alternativo 1,
//! `+0x1398` area e `+0x13b0` conversione valuta. I campi puntatore da 4 byte
//! restano handle `u32`; `AmtAlt1Get` usa il puntatore nascosto e copia tre
//! dword. Non si dereferenzia alcun handle.

#![allow(dead_code)]

use super::mfc::{cp, rd32, rdf64, wr32, wrf64};

// ---------------------------------------------------------------------------
// Stato e flag.
// ---------------------------------------------------------------------------

/// `mnyob99:105031ae` — `CDebtOptimizer::FIsCalcValid`: flag a `+0x11c`.
pub unsafe fn fn_105031ae(this: *const u8) -> i32 {
    rd32(this, 0x11c) as i32
}

/// `mnyob99:1050669d` — `CDebtOptimizer::SetDrpt`: enum a `+0x10`.
pub unsafe fn fn_1050669d(this: *mut u8, param_1: u32) {
    wr32(this, 0x10, param_1);
}

/// `mnyob99:105066a7` — `CDebtOptimizer::DrptGet`: enum a `+0x10`.
pub unsafe fn fn_105066a7(this: *const u8) -> i32 {
    rd32(this, 0x10) as i32
}

/// `mnyob99:1050677f` — `CDebtOptimizer::ErrorGet`: enum a `+0x14`.
pub unsafe fn fn_1050677f(this: *const u8) -> i32 {
    rd32(this, 0x14) as i32
}

// ---------------------------------------------------------------------------
// Date.
// ---------------------------------------------------------------------------

/// `mnyob99:1050757e` — `CDebtOptimizer::DtTodayGet`: double a `+0xa8`.
pub unsafe fn fn_1050757e(this: *const u8) -> f64 {
    rdf64(this, 0xa8)
}

/// `mnyob99:1050766b` — `CDebtOptimizer::DtFinishGet`: double a `+0x68`.
pub unsafe fn fn_1050766b(this: *const u8) -> f64 {
    rdf64(this, 0x68)
}

/// `mnyob99:1050766f` — `CDebtOptimizer::SetDtFinish`: azzera `+0x11c`, poi
/// scrive il double a `+0x68`.
pub unsafe fn fn_1050766f(this: *mut u8, param_1: f64) {
    wr32(this, 0x11c, 0);
    wrf64(this, 0x68, param_1);
}

/// `mnyob99:10507680` — `CDebtOptimizer::DtEndGet`: double a `+0x70`.
pub unsafe fn fn_10507680(this: *const u8) -> f64 {
    rdf64(this, 0x70)
}

/// `mnyob99:10507684` — `CDebtOptimizer::SetDtEnd`: scrive il double a `+0x70`
/// senza azzerare il flag a `+0x11c`.
pub unsafe fn fn_10507684(this: *mut u8, param_1: f64) {
    wrf64(this, 0x70, param_1);
}

/// `mnyob99:105076fb` — `CDebtOptimizer::DtIncomeGet`: double a `+0x98`.
pub unsafe fn fn_105076fb(this: *const u8) -> f64 {
    rdf64(this, 0x98)
}

/// `mnyob99:10507702` — `CDebtOptimizer::SetDtIncome`: azzera `+0x11c`, poi
/// scrive il double a `+0x98`.
pub unsafe fn fn_10507702(this: *mut u8, param_1: f64) {
    wr32(this, 0x11c, 0);
    wrf64(this, 0x98, param_1);
}

/// `mnyob99:105077c2` — `CDebtOptimizer::DtBonusGet`: double a `+0xf8`.
pub unsafe fn fn_105077c2(this: *const u8) -> f64 {
    rdf64(this, 0xf8)
}

/// `mnyob99:105077c9` — `CDebtOptimizer::SetDtBonus`: scrive il double a
/// `+0xf8` senza azzerare il flag a `+0x11c`.
pub unsafe fn fn_105077c9(this: *mut u8, param_1: f64) {
    wrf64(this, 0xf8, param_1);
}

// ---------------------------------------------------------------------------
// CAmt — pool, extra, ex-used, income, bonus.
// ---------------------------------------------------------------------------

/// `mnyob99:1050759d` — `CDebtOptimizer::SetAmtPool`: copia tre dword a
/// `+0x28/+0x2c/+0x30`, poi azzera `+0x11c`.
pub unsafe fn fn_1050759d(this: *mut u8, param_1: *const u8) {
    wr32(this, 0x28, rd32(param_1, 0));
    wr32(this, 0x2c, rd32(param_1, 4));
    wr32(this, 0x30, rd32(param_1, 8));
    wr32(this, 0x11c, 0);
}

/// `mnyob99:105075bc` — `CDebtOptimizer::AmtExtraGet`: tre dword da `+0x38`.
pub unsafe fn fn_105075bc(this: *const u8, out: *mut u8) {
    cp(out, this.add(0x38), 12);
}

/// `mnyob99:105075d4` — `CDebtOptimizer::SetAmtExtra`: copia tre dword a
/// `+0x38/+0x3c/+0x40`, poi azzera `+0x11c`.
pub unsafe fn fn_105075d4(this: *mut u8, param_1: *const u8) {
    wr32(this, 0x38, rd32(param_1, 0));
    wr32(this, 0x3c, rd32(param_1, 4));
    wr32(this, 0x40, rd32(param_1, 8));
    wr32(this, 0x11c, 0);
}

/// `mnyob99:105075f3` — `CDebtOptimizer::AmtExUsedGet`: tre dword da `+0x48`.
pub unsafe fn fn_105075f3(this: *const u8, out: *mut u8) {
    cp(out, this.add(0x48), 12);
}

/// `mnyob99:1050768e` — `CDebtOptimizer::AmtIncomeGet`: tre dword da `+0x78`.
pub unsafe fn fn_1050768e(this: *const u8, out: *mut u8) {
    cp(out, this.add(0x78), 12);
}

/// `mnyob99:105076a9` — `CDebtOptimizer::SetAmtIncome`: copia tre dword a
/// `+0x78/+0x7c/+0x80`, poi azzera `+0x11c`.
pub unsafe fn fn_105076a9(this: *mut u8, param_1: *const u8) {
    wr32(this, 0x78, rd32(param_1, 0));
    wr32(this, 0x7c, rd32(param_1, 4));
    wr32(this, 0x80, rd32(param_1, 8));
    wr32(this, 0x11c, 0);
}

/// `mnyob99:1050774c` — `CDebtOptimizer::AmtBonusGet`: tre dword da `+0xd8`.
pub unsafe fn fn_1050774c(this: *const u8, out: *mut u8) {
    cp(out, this.add(0xd8), 12);
}

/// `mnyob99:1050776d` — `CDebtOptimizer::SetAmtBonus`: copia tre dword a
/// `+0xd8/+0xdc/+0xe0`, poi azzera `+0x11c`.
pub unsafe fn fn_1050776d(this: *mut u8, param_1: *const u8) {
    wr32(this, 0xd8, rd32(param_1, 0));
    wr32(this, 0xdc, rd32(param_1, 4));
    wr32(this, 0xe0, rd32(param_1, 8));
    wr32(this, 0x11c, 0);
}

// ---------------------------------------------------------------------------
// Frequenze e valori istantanei.
// ---------------------------------------------------------------------------

/// `mnyob99:105076cc` — `CDebtOptimizer::SetFrqIncome`: azzera `+0x11c`, poi
/// scrive l'enum a `+0x88`.
pub unsafe fn fn_105076cc(this: *mut u8, param_1: u32) {
    wr32(this, 0x11c, 0);
    wr32(this, 0x88, param_1);
}

/// `mnyob99:105076e0` — `CDebtOptimizer::CInstIncomeGet`: double a `+0x90`.
pub unsafe fn fn_105076e0(this: *const u8) -> f64 {
    rdf64(this, 0x90)
}

/// `mnyob99:105076e7` — `CDebtOptimizer::SetCInstIncome`: azzera `+0x11c`,
/// poi scrive il double a `+0x90`.
pub unsafe fn fn_105076e7(this: *mut u8, param_1: f64) {
    wr32(this, 0x11c, 0);
    wrf64(this, 0x90, param_1);
}

/// `mnyob99:10507716` — `CDebtOptimizer::LRoundingGet`: long a `+0xa0`.
pub unsafe fn fn_10507716(this: *const u8) -> i32 {
    rd32(this, 0xa0) as i32
}

/// `mnyob99:1050771d` — `CDebtOptimizer::SetLRounding`: azzera `+0x11c`, poi
/// scrive il long a `+0xa0`.
pub unsafe fn fn_1050771d(this: *mut u8, param_1: i32) {
    wr32(this, 0x11c, 0);
    wr32(this, 0xa0, param_1 as u32);
}

/// `mnyob99:1050779a` — `CDebtOptimizer::SetFrqBonus`: azzera `+0x11c`, poi
/// scrive l'enum a `+0xe8`.
pub unsafe fn fn_1050779a(this: *mut u8, param_1: u32) {
    wr32(this, 0x11c, 0);
    wr32(this, 0xe8, param_1);
}

/// `mnyob99:105077ae` — `CDebtOptimizer::CInstBonusGet`: double a `+0xf0`.
pub unsafe fn fn_105077ae(this: *const u8) -> f64 {
    rdf64(this, 0xf0)
}

/// `mnyob99:105077b5` — `CDebtOptimizer::SetCInstBonus`: scrive il double a
/// `+0xf0` senza azzerare il flag a `+0x11c`.
pub unsafe fn fn_105077b5(this: *mut u8, param_1: f64) {
    wrf64(this, 0xf0, param_1);
}

/// `mnyob99:105077dd` — `CDebtOptimizer::SetMonBonus`: scrive l'enum a
/// `+0x100` senza azzerare il flag a `+0x11c`.
pub unsafe fn fn_105077dd(this: *mut u8, param_1: u32) {
    wr32(this, 0x100, param_1);
}

// ---------------------------------------------------------------------------
// Lotto 1B-12 — CDebtOptimizer: sette residui.
// ---------------------------------------------------------------------------

/// `mnyob99:10507731` — `CDebtOptimizer::SetHobjAcctSel`: handle a `+0x148`.
pub unsafe fn fn_10507731(this: *mut u8, param_1: i32) {
    wr32(this, 0x148, param_1 as u32);
}

/// `mnyob99:10507745` — `CDebtOptimizer::IviewResultsGet`: long a `+0x14c`.
pub unsafe fn fn_10507745(this: *const u8) -> i32 {
    rd32(this, 0x14c) as i32
}

/// `mnyob99:105077ea` — `CDebtOptimizer::DrptCalcType`: enum a `+0x118`.
pub unsafe fn fn_105077ea(this: *const u8) -> i32 {
    rd32(this, 0x118) as i32
}

/// `mnyob99:105077f9` — `CDebtOptimizer::CdbtacctGet`: contatore a `+0x164`.
pub unsafe fn fn_105077f9(this: *const u8) -> i32 {
    rd32(this, 0x164) as i32
}

/// `mnyob99:10507800` — `CDebtOptimizer::CdbtevntGet`: contatore a `+0x178`.
pub unsafe fn fn_10507800(this: *const u8) -> i32 {
    rd32(this, 0x178) as i32
}

/// `mnyob99:1050780d` — `CDebtOptimizer::DirtyCalc`: azzera `+0x11c`.
pub unsafe fn fn_1050780d(this: *mut u8) {
    wr32(this, 0x11c, 0);
}

/// `mnyob99:10507815` — `CDebtOptimizer::operator=`: restituisce `this` senza
/// copiare campi, come nel decompilato.
pub unsafe fn fn_10507815(this: *mut u8) -> *mut u8 {
    this
}

// ---------------------------------------------------------------------------
// Lotto 1B-12 — CDebtAccount.
// ---------------------------------------------------------------------------

/// `mnyob99:105013ab` — `CDebtAccount::FProtectLimitGet`: flag a `+0xd0`.
pub unsafe fn fn_105013ab(this: *const u8) -> i32 {
    rd32(this, 0xd0) as i32
}

/// `mnyob99:105014a0` — `CDebtAccount::SetAmtMin`: copia tre dword a `+0x78`.
pub unsafe fn fn_105014a0(this: *mut u8, param_1: *const u8) {
    wr32(this, 0x78, rd32(param_1, 0));
    wr32(this, 0x7c, rd32(param_1, 4));
    wr32(this, 0x80, rd32(param_1, 8));
}

/// `mnyob99:105031b5` — `CDebtAccount::FFirstPaidGet`: flag a `+0x120`.
pub unsafe fn fn_105031b5(this: *const u8) -> i32 {
    rd32(this, 0x120) as i32
}

/// `mnyob99:10503d4b` — `CDebtAccount::SetCInst`: double a `+0x60`.
pub unsafe fn fn_10503d4b(this: *mut u8, param_1: f64) {
    wrf64(this, 0x60, param_1);
}

/// `mnyob99:10506eb0` — `CDebtAccount::AmtBalanceGet`: `CAmt` da `+0x30`.
pub unsafe fn fn_10506eb0(this: *const u8, out: *mut u8) {
    cp(out, this.add(0x30), 12);
}

/// `mnyob99:10506ec8` — `CDebtAccount::SetAmtBalance`: copia tre dword a `+0x30`.
pub unsafe fn fn_10506ec8(this: *mut u8, param_1: *const u8) {
    wr32(this, 0x30, rd32(param_1, 0));
    wr32(this, 0x34, rd32(param_1, 4));
    wr32(this, 0x38, rd32(param_1, 8));
}

/// `mnyob99:10506ee0` — `CDebtAccount::AmtLimitGet`: `CAmt` da `+0x40`.
pub unsafe fn fn_10506ee0(this: *const u8, out: *mut u8) {
    cp(out, this.add(0x40), 12);
}

/// `mnyob99:10506ef8` — `CDebtAccount::SetAmtLimit`: copia tre dword a `+0x40`.
pub unsafe fn fn_10506ef8(this: *mut u8, param_1: *const u8) {
    wr32(this, 0x40, rd32(param_1, 0));
    wr32(this, 0x44, rd32(param_1, 4));
    wr32(this, 0x48, rd32(param_1, 8));
}

/// `mnyob99:10506f10` — `CDebtAccount::DtPaymentGet`: double a `+0x50`.
pub unsafe fn fn_10506f10(this: *const u8) -> f64 {
    rdf64(this, 0x50)
}

/// `mnyob99:10506f14` — `CDebtAccount::SetDtPayment`: double a `+0x50`.
pub unsafe fn fn_10506f14(this: *mut u8, param_1: f64) {
    wrf64(this, 0x50, param_1);
}

/// `mnyob99:10506f1e` — `CDebtAccount::FrqGet`: enum a `+0x58`.
pub unsafe fn fn_10506f1e(this: *const u8) -> i32 {
    rd32(this, 0x58) as i32
}

/// `mnyob99:10506f48` — `CDebtAccount::CInstGet`: double a `+0x60`.
pub unsafe fn fn_10506f48(this: *const u8) -> f64 {
    rdf64(this, 0x60)
}

/// `mnyob99:10506f4c` — `CDebtAccount::AmtFeesGet`: `CAmt` da `+0x98`.
pub unsafe fn fn_10506f4c(this: *const u8, out: *mut u8) {
    cp(out, this.add(0x98), 12);
}

/// `mnyob99:10506f6d` — `CDebtAccount::SetAmtFees`: copia tre dword a `+0x98`.
pub unsafe fn fn_10506f6d(this: *mut u8, param_1: *const u8) {
    wr32(this, 0x98, rd32(param_1, 0));
    wr32(this, 0x9c, rd32(param_1, 4));
    wr32(this, 0xa0, rd32(param_1, 8));
}

/// `mnyob99:10506fb6` — `CDebtAccount::AmtSpendGet`: `CAmt` da `+0xa8`.
pub unsafe fn fn_10506fb6(this: *const u8, out: *mut u8) {
    cp(out, this.add(0xa8), 12);
}

/// `mnyob99:10506fd7` — `CDebtAccount::SetAmtSpend`: copia tre dword a `+0xa8`.
pub unsafe fn fn_10506fd7(this: *mut u8, param_1: *const u8) {
    wr32(this, 0xa8, rd32(param_1, 0));
    wr32(this, 0xac, rd32(param_1, 4));
    wr32(this, 0xb0, rd32(param_1, 8));
}

/// `mnyob99:10506ff4` — `CDebtAccount::DtIntRateChgGet`: double a `+0xb8`.
pub unsafe fn fn_10506ff4(this: *const u8) -> f64 {
    rdf64(this, 0xb8)
}

/// `mnyob99:10506ffb` — `CDebtAccount::SetDtIntRateChg`: double a `+0xb8`.
pub unsafe fn fn_10506ffb(this: *mut u8, param_1: f64) {
    wrf64(this, 0xb8, param_1);
}

/// `mnyob99:10507034` — `CDebtAccount::SetFTaxExempt`: flag booleano a `+0xcc`.
pub unsafe fn fn_10507034(this: *mut u8, param_1: i32) {
    wr32(this, 0xcc, (param_1 != 0) as u32);
}

/// `mnyob99:10507046` — `CDebtAccount::SetFProtectLimit`: flag booleano a `+0xd0`.
pub unsafe fn fn_10507046(this: *mut u8, param_1: i32) {
    wr32(this, 0xd0, (param_1 != 0) as u32);
}

/// `mnyob99:10507058` — `CDebtAccount::SetFPayBalance`: flag booleano a `+0xd4`.
pub unsafe fn fn_10507058(this: *mut u8, param_1: i32) {
    wr32(this, 0xd4, (param_1 != 0) as u32);
}

/// `mnyob99:1050706a` — `CDebtAccount::HobjBillMatchGet`: handle a `+0xd8`.
pub unsafe fn fn_1050706a(this: *const u8) -> i32 {
    rd32(this, 0xd8) as i32
}

/// `mnyob99:10507071` — `CDebtAccount::SetHobjBillMatch`: handle a `+0xd8`.
pub unsafe fn fn_10507071(this: *mut u8, param_1: i32) {
    wr32(this, 0xd8, param_1 as u32);
}

// ---------------------------------------------------------------------------
// Lotto 1B-13 — completamento di CDebtAccount.
// ---------------------------------------------------------------------------

/// `mnyob99:10507090` — `CDebtAccount::DnmidGet`: handle a `+0xe4`.
pub unsafe fn fn_10507090(this: *const u8) -> u32 {
    rd32(this, 0xe4)
}

/// `mnyob99:1050707e` — `CDebtAccount::SetFDRPMatch`: flag booleano a `+0xdc`.
pub unsafe fn fn_1050707e(this: *mut u8, param_1: i32) {
    wr32(this, 0xdc, (param_1 != 0) as u32);
}

/// `mnyob99:10507097` — `CDebtAccount::AmtPrincipalGet`: `CAmt` da `+0x138`.
pub unsafe fn fn_10507097(this: *const u8, out: *mut u8) {
    cp(out, this.add(0x138), 12);
}

/// `mnyob99:105070b8` — `CDebtAccount::AmtInterestGet`: `CAmt` da `+0x148`.
pub unsafe fn fn_105070b8(this: *const u8, out: *mut u8) {
    cp(out, this.add(0x148), 12);
}

/// `mnyob99:105070d9` — `CDebtAccount::AmtTotalGet`: `CAmt` da `+0x158`.
pub unsafe fn fn_105070d9(this: *const u8, out: *mut u8) {
    cp(out, this.add(0x158), 12);
}

/// `mnyob99:105070fa` — `CDebtAccount::DtOutOfDebtGet`: double a `+0x168`.
pub unsafe fn fn_105070fa(this: *const u8) -> f64 {
    rdf64(this, 0x168)
}

/// `mnyob99:10507101` — `CDebtAccount::SetAmtToBePaid`: copia tre dword a
/// `+0x170/+0x174/+0x178`.
pub unsafe fn fn_10507101(this: *mut u8, param_1: *const u8) {
    wr32(this, 0x170, rd32(param_1, 0));
    wr32(this, 0x174, rd32(param_1, 4));
    wr32(this, 0x178, rd32(param_1, 8));
}

/// `mnyob99:1050711e` — `CDebtAccount::SetAmtNextPayment`: copia tre dword a
/// `+0x128/+0x12c/+0x130`.
pub unsafe fn fn_1050711e(this: *mut u8, param_1: *const u8) {
    wr32(this, 0x128, rd32(param_1, 0));
    wr32(this, 0x12c, rd32(param_1, 4));
    wr32(this, 0x130, rd32(param_1, 8));
}

/// `mnyob99:1050713b` — `CDebtAccount::SetFRateSwitch`: long a `+0xe8`.
pub unsafe fn fn_1050713b(this: *mut u8, param_1: i32) {
    wr32(this, 0xe8, param_1 as u32);
}

/// `mnyob99:105071a7` — `CDebtAccount::SetDtNextCalc`: double a `+0x108`.
pub unsafe fn fn_105071a7(this: *mut u8, param_1: f64) {
    wrf64(this, 0x108, param_1);
}

/// `mnyob99:105071b4` — `CDebtAccount::AmtBalCalcGet`: `CAmt` da `+0x110`.
pub unsafe fn fn_105071b4(this: *const u8, out: *mut u8) {
    cp(out, this.add(0x110), 12);
}

/// `mnyob99:105071d5` — `CDebtAccount::SetAmtBalCalc`: copia tre dword a
/// `+0x110/+0x114/+0x118`.
pub unsafe fn fn_105071d5(this: *mut u8, param_1: *const u8) {
    wr32(this, 0x110, rd32(param_1, 0));
    wr32(this, 0x114, rd32(param_1, 4));
    wr32(this, 0x118, rd32(param_1, 8));
}

/// `mnyob99:105071f2` — `CDebtAccount::SetFFirstPaid`: flag booleano a `+0x120`.
pub unsafe fn fn_105071f2(this: *mut u8, param_1: i32) {
    wr32(this, 0x120, (param_1 != 0) as u32);
}

/// `mnyob99:10507793` — `CDebtAccount::FRateSwitchGet`: long a `+0xe8`.
pub unsafe fn fn_10507793(this: *const u8) -> i32 {
    rd32(this, 0xe8) as i32
}

// ---------------------------------------------------------------------------
// Lotto 1B-13 — CForecastAccumLoan.
// ---------------------------------------------------------------------------

/// `mnyob99:1050133f` — `CForecastAccumLoan::FLentGet`: flag a `+0x1c`.
pub unsafe fn fn_1050133f(this: *const u8) -> i32 {
    rd32(this, 0x1c) as i32
}

/// `mnyob99:105067a5` — `CForecastAccumLoan::FCouponGet`: flag a `+0x20`.
pub unsafe fn fn_105067a5(this: *const u8) -> i32 {
    rd32(this, 0x20) as i32
}

/// `mnyob99:1050689f` — `CForecastAccumLoan::SetFDRP`: long a `+0x18`.
pub unsafe fn fn_1050689f(this: *mut u8, param_1: i32) {
    wr32(this, 0x18, param_1 as u32);
}

/// `mnyob99:105068a9` — `CForecastAccumLoan::FDRPGet`: long a `+0x18`.
pub unsafe fn fn_105068a9(this: *const u8) -> i32 {
    rd32(this, 0x18) as i32
}

/// `mnyob99:105068ad` — `CForecastAccumLoan::SetFLent`: long a `+0x1c`.
pub unsafe fn fn_105068ad(this: *mut u8, param_1: i32) {
    wr32(this, 0x1c, param_1 as u32);
}

/// `mnyob99:10506da9` — `CForecastAccumLoan::AmtBalGet`: `CAmt` da `+0x8`.
pub unsafe fn fn_10506da9(this: *const u8, out: *mut u8) {
    cp(out, this.add(0x8), 12);
}

/// `mnyob99:10506dc1` — `CForecastAccumLoan::SetDtLast`: double a `+0x28`.
pub unsafe fn fn_10506dc1(this: *mut u8, param_1: f64) {
    wrf64(this, 0x28, param_1);
}

/// `mnyob99:10506dcb` — `CForecastAccumLoan::DtLastGet`: double a `+0x28`.
pub unsafe fn fn_10506dcb(this: *const u8) -> f64 {
    rdf64(this, 0x28)
}

/// `mnyob99:10506dcf` — `CForecastAccumLoan::SetDtEnd`: double a `+0x30`.
pub unsafe fn fn_10506dcf(this: *mut u8, param_1: f64) {
    wrf64(this, 0x30, param_1);
}

/// `mnyob99:10506dd9` — `CForecastAccumLoan::DtEndGet`: double a `+0x30`.
pub unsafe fn fn_10506dd9(this: *const u8) -> f64 {
    rdf64(this, 0x30)
}

/// `mnyob99:10506ddd` — `CForecastAccumLoan::SetDRate`: double a `+0x38`.
pub unsafe fn fn_10506ddd(this: *mut u8, param_1: f64) {
    wrf64(this, 0x38, param_1);
}

/// `mnyob99:10506de7` — `CForecastAccumLoan::DRateGet`: double a `+0x38`.
pub unsafe fn fn_10506de7(this: *const u8) -> f64 {
    rdf64(this, 0x38)
}

/// `mnyob99:10506deb` — `CForecastAccumLoan::SetCLoanLength`: long a `+0x44`.
pub unsafe fn fn_10506deb(this: *mut u8, param_1: i32) {
    wr32(this, 0x44, param_1 as u32);
}

/// `mnyob99:105074ef` — `CForecastAccumLoan::SetFCoupon`: flag a `+0x20`.
pub unsafe fn fn_105074ef(this: *mut u8, param_1: i32) {
    wr32(this, 0x20, param_1 as u32);
}

/// `mnyob99:1050760b` — `CForecastAccumLoan::AmtBalloonGet`: `CAmt` da `+0x58`.
pub unsafe fn fn_1050760b(this: *const u8, out: *mut u8) {
    cp(out, this.add(0x58), 12);
}

/// `mnyob99:10507623` — `CForecastAccumLoan::SetAmtBalloon`: copia tre dword a
/// `+0x58/+0x5c/+0x60`.
pub unsafe fn fn_10507623(this: *mut u8, param_1: *const u8) {
    wr32(this, 0x58, rd32(param_1, 0));
    wr32(this, 0x5c, rd32(param_1, 4));
    wr32(this, 0x60, rd32(param_1, 8));
}

// ---------------------------------------------------------------------------
// Lotto 1B-14 — residui CForecastAccumLoan.
// ---------------------------------------------------------------------------

/// `mnyob99:10506dff` — `CForecastAccumLoan::PfcalnNextGet`: handle a `+0x68`.
pub unsafe fn fn_10506dff(this: *const u8) -> u32 {
    rd32(this, 0x68)
}

/// `mnyob99:10506e03` — `CForecastAccumLoan::CForecastAccumLoan(const &)`:
/// copia i campi osservati senza chiamate.
pub unsafe fn fn_10506e03(this: *mut u8, param_1: *const u8) {
    wr32(this, 0, rd32(param_1, 0));
    wr32(this, 4, rd32(param_1, 4));
    wr32(this, 8, rd32(param_1, 8));
    wr32(this, 0xc, rd32(param_1, 0xc));
    wr32(this, 0x10, rd32(param_1, 0x10));
    wr32(this, 0x18, rd32(param_1, 0x18));
    wr32(this, 0x1c, rd32(param_1, 0x1c));
    wr32(this, 0x20, rd32(param_1, 0x20));
    wrf64(this, 0x28, rdf64(param_1, 0x28));
    wrf64(this, 0x30, rdf64(param_1, 0x30));
    wrf64(this, 0x38, rdf64(param_1, 0x38));
    wr32(this, 0x40, rd32(param_1, 0x40));
    wr32(this, 0x44, rd32(param_1, 0x44));
    wr32(this, 0x48, rd32(param_1, 0x48));
    wr32(this, 0x4c, rd32(param_1, 0x4c));
    wr32(this, 0x50, rd32(param_1, 0x50));
    wr32(this, 0x58, rd32(param_1, 0x58));
    wr32(this, 0x5c, rd32(param_1, 0x5c));
    wr32(this, 0x60, rd32(param_1, 0x60));
    wr32(this, 0x68, rd32(param_1, 0x68));
}

// ---------------------------------------------------------------------------
// Lotto 1B-14 — CDebtEvent.
// ---------------------------------------------------------------------------

/// `mnyob99:1050746d` — `CDebtEvent::SetDt`: double a `+8`.
pub unsafe fn fn_1050746d(this: *mut u8, param_1: f64) {
    wrf64(this, 8, param_1);
}

/// `mnyob99:10507477` — `CDebtEvent::AmtGet`: `CAmt` da `+0x10`.
pub unsafe fn fn_10507477(this: *const u8, out: *mut u8) {
    cp(out, this.add(0x10), 12);
}

/// `mnyob99:1050748f` — `CDebtEvent::SetAmtPreBal`: copia tre dword a `+0x38`.
pub unsafe fn fn_1050748f(this: *mut u8, param_1: *const u8) {
    wr32(this, 0x38, rd32(param_1, 0));
    wr32(this, 0x3c, rd32(param_1, 4));
    wr32(this, 0x40, rd32(param_1, 8));
}

/// `mnyob99:105074a7` — `CDebtEvent::SetAmtInterest`: copia tre dword a `+0x48`.
pub unsafe fn fn_105074a7(this: *mut u8, param_1: *const u8) {
    wr32(this, 0x48, rd32(param_1, 0));
    wr32(this, 0x4c, rd32(param_1, 4));
    wr32(this, 0x50, rd32(param_1, 8));
}

/// `mnyob99:105074bf` — `CDebtEvent::AmtExtraGet`: `CAmt` da `+0x68`.
pub unsafe fn fn_105074bf(this: *const u8, out: *mut u8) {
    cp(out, this.add(0x68), 12);
}

/// `mnyob99:105074d7` — `CDebtEvent::SetAmtExtra`: copia tre dword a `+0x68`.
pub unsafe fn fn_105074d7(this: *mut u8, param_1: *const u8) {
    wr32(this, 0x68, rd32(param_1, 0));
    wr32(this, 0x6c, rd32(param_1, 4));
    wr32(this, 0x70, rd32(param_1, 8));
}

/// `mnyob99:105074f9` — `CDebtEvent::operator=`: copia i campi osservati e
/// restituisce `this`; salta `+4`, `+0xc` e `+0x24` come l'originale.
pub unsafe fn fn_105074f9(this: *mut u8, param_1: *const u8) -> *mut u8 {
    wr32(this, 0, rd32(param_1, 0));
    wrf64(this, 8, rdf64(param_1, 8));
    wr32(this, 0x10, rd32(param_1, 0x10));
    wr32(this, 0x14, rd32(param_1, 0x14));
    wr32(this, 0x18, rd32(param_1, 0x18));
    wr32(this, 0x20, rd32(param_1, 0x20));
    wr32(this, 0x28, rd32(param_1, 0x28));
    wr32(this, 0x2c, rd32(param_1, 0x2c));
    wr32(this, 0x30, rd32(param_1, 0x30));
    wr32(this, 0x38, rd32(param_1, 0x38));
    wr32(this, 0x3c, rd32(param_1, 0x3c));
    wr32(this, 0x40, rd32(param_1, 0x40));
    wr32(this, 0x48, rd32(param_1, 0x48));
    wr32(this, 0x4c, rd32(param_1, 0x4c));
    wr32(this, 0x50, rd32(param_1, 0x50));
    wr32(this, 0x58, rd32(param_1, 0x58));
    wr32(this, 0x5c, rd32(param_1, 0x5c));
    wr32(this, 0x60, rd32(param_1, 0x60));
    wr32(this, 0x68, rd32(param_1, 0x68));
    wr32(this, 0x6c, rd32(param_1, 0x6c));
    wr32(this, 0x70, rd32(param_1, 0x70));
    this
}

// ---------------------------------------------------------------------------
// Lotto 1B-14 — CForecast.
// ---------------------------------------------------------------------------

/// `mnyob99:10503466` — `CForecast::ErrLastGet`: int a `+0x130`.
pub unsafe fn fn_10503466(this: *const u8) -> i32 {
    rd32(this, 0x130) as i32
}

/// `mnyob99:105062d0` — `CForecast::SetFRunPump`: int a `+0x14c`.
pub unsafe fn fn_105062d0(this: *mut u8, param_1: i32) {
    wr32(this, 0x14c, param_1 as u32);
}

/// `mnyob99:10506ca7` — `CForecast::FInitializedGet`: int a `+0x114`.
pub unsafe fn fn_10506ca7(this: *const u8) -> i32 {
    rd32(this, 0x114) as i32
}

/// `mnyob99:10506cae` — `CForecast::FrqFcbGet`: enum a `+0x104`.
pub unsafe fn fn_10506cae(this: *const u8) -> i32 {
    rd32(this, 0x104) as i32
}

/// `mnyob99:10506cb5` — `CForecast::GrfFcuoptGet`: uint a `+0x110`.
pub unsafe fn fn_10506cb5(this: *const u8) -> u32 {
    rd32(this, 0x110)
}

/// `mnyob99:10506cd4` — `CForecast::DbtoptGet`: handle a `+0x260`.
pub unsafe fn fn_10506cd4(this: *const u8) -> u32 {
    rd32(this, 0x260)
}

/// `mnyob99:10506cdb` — `CForecast::FResultsValidGet`: int a `+0x134`.
pub unsafe fn fn_10506cdb(this: *const u8) -> i32 {
    rd32(this, 0x134) as i32
}

/// `mnyob99:10506ce2` — `CForecast::SetFBail`: scrive 1 a `+0x144`.
pub unsafe fn fn_10506ce2(this: *mut u8) {
    wr32(this, 0x144, 1);
}

/// `mnyob99:10506ced` — `CForecast::SetNoBail`: scrive 0 a `+0x144`.
pub unsafe fn fn_10506ced(this: *mut u8) {
    wr32(this, 0x144, 0);
}

/// `mnyob99:10506cf5` — `CForecast::FMCGet`: int a `+0x150`.
pub unsafe fn fn_10506cf5(this: *const u8) -> i32 {
    rd32(this, 0x150) as i32
}

/// `mnyob99:10506d2a` — `CForecast::HfcaMacGet`: int a `+0x124`.
pub unsafe fn fn_10506d2a(this: *const u8) -> i32 {
    rd32(this, 0x124) as i32
}

/// `mnyob99:10506d31` — `CForecast::PinflGet`: indirizzo interno `this+0xb8`.
pub unsafe fn fn_10506d31(this: *mut u8) -> *mut u8 {
    this.add(0xb8)
}

/// `mnyob99:10506d38` — `CForecast::AmtMinGrpGet`: `CAmt` a
/// `this + index*0x10 + 0x158`; la moltiplicazione resta a 32 bit.
pub unsafe fn fn_10506d38(this: *const u8, out: *mut u8, index: i32) {
    let off = index.wrapping_mul(0x10) as isize + 0x158;
    cp(out, this.offset(off), 12);
}

/// `mnyob99:105071a0` — `CForecast::CFrqInstFcbGet`: double a `+0x108`.
pub unsafe fn fn_105071a0(this: *const u8) -> f64 {
    rdf64(this, 0x108)
}

/// `mnyob99:1050773e` — `CForecast::FAmtOverflowGet`: int a `+0x148`.
pub unsafe fn fn_1050773e(this: *const u8) -> i32 {
    rd32(this, 0x148) as i32
}

/// `mnyob99:1050814a` — `CForecast::FBailGet`: int a `+0x144`.
pub unsafe fn fn_1050814a(this: *const u8) -> i32 {
    rd32(this, 0x144) as i32
}

/// `mnyob99:1059ea40` — `CForecast::AmtPreCGTax`: copia tre dword dalla
/// sorgente all'`out`; il terzo argomento e' ignorato dal corpo originale.
pub unsafe fn fn_1059ea40(_this: *const u8, out: *mut u8, src: *const u8, _param_3: i32) {
    cp(out, src, 12);
}

/// `mnyob99:105a0420` — `CForecast::MoveFirstFcb`: indice `+0x118` = 0.
pub unsafe fn fn_105a0420(this: *mut u8) {
    wr32(this, 0x118, 0);
}

/// `mnyob99:105a0430` — `CForecast::MoveLastFcb`: indice = count-1, a 32 bit.
pub unsafe fn fn_105a0430(this: *mut u8) {
    wr32(this, 0x118, rd32(this, 0x11c).wrapping_add(0xffff_ffff));
}

/// `mnyob99:105a0440` — `CForecast::MoveNextFcb`: indice +1, a 32 bit.
pub unsafe fn fn_105a0440(this: *mut u8) {
    wr32(this, 0x118, rd32(this, 0x118).wrapping_add(1));
}

/// `mnyob99:105a0450` — `CForecast::MovePrevFcb`: indice -1, a 32 bit.
pub unsafe fn fn_105a0450(this: *mut u8) {
    wr32(this, 0x118, rd32(this, 0x118).wrapping_add(0xffff_ffff));
}

// ---------------------------------------------------------------------------
// Lotto 1B-15 — NComparePfciDt.
// ---------------------------------------------------------------------------

/// `mnyob99:105a0560` — `CForecast::NComparePfciDt`: confronta due chiavi
/// `double` fornite dal chiamante. Il chiamante fornisce due `CForecast*`
/// validi, qui modellati come due puntatori a chiave `double`; il corpo
/// dereferenzia solo i due argomenti e non usa globali, tabelle `DAT_*` o basi
/// assolute.
pub unsafe fn fn_105a0560(param_1: *const *const f64, param_2: *const *const f64) -> i32 {
    let a = **param_1;
    let b = **param_2;
    if a < b {
        -1
    } else if b < a {
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// Lotto 1B-15 — CForecastBucket.
// ---------------------------------------------------------------------------

/// `mnyob99:10506928` — `CForecastBucket::SetDtMost`: double a `+0x10`.
pub unsafe fn fn_10506928(this: *mut u8, param_1: *const f64) {
    wrf64(this, 0x10, *param_1);
}

/// `mnyob99:10506934` — `CForecastBucket::SetAmtRbGrpPrev`: `CAmt` a
/// `this + group*0x10 + 0x18`.
pub unsafe fn fn_10506934(this: *mut u8, param_1: i32, param_2: *const u8) {
    let off = param_1.wrapping_mul(0x10) as isize + 0x18;
    let p = this.offset(off);
    wr32(p, 0, rd32(param_2, 0));
    wr32(p, 4, rd32(param_2, 4));
    wr32(p, 8, rd32(param_2, 8));
}

/// `mnyob99:1050698e` — `CForecastBucket::SetAmtRbGrpCur`: `CAmt` a
/// `this + group*0x10 + 0x68`.
pub unsafe fn fn_1050698e(this: *mut u8, param_1: i32, param_2: *const u8) {
    let off = param_1.wrapping_mul(0x10) as isize + 0x68;
    let p = this.offset(off);
    wr32(p, 0, rd32(param_2, 0));
    wr32(p, 4, rd32(param_2, 4));
    wr32(p, 8, rd32(param_2, 8));
}

/// `mnyob99:105069b0` — `CForecastBucket::SetAmtRetContrib`: `CAmt` a
/// `this + (param != 0)*0x10 + 0xb8`.
pub unsafe fn fn_105069b0(this: *mut u8, param_1: i32, param_2: *const u8) {
    let off = (param_1 != 0) as isize * 0x10 + 0xb8;
    let p = this.offset(off);
    wr32(p, 0, rd32(param_2, 0));
    wr32(p, 4, rd32(param_2, 4));
    wr32(p, 8, rd32(param_2, 8));
}

/// `mnyob99:10506a1a` — `CForecastBucket::SetAmtLTContrib`: `CAmt` a `+0xd8`.
pub unsafe fn fn_10506a1a(this: *mut u8, param_1: *const u8) {
    wr32(this, 0xd8, rd32(param_1, 0));
    wr32(this, 0xdc, rd32(param_1, 4));
    wr32(this, 0xe0, rd32(param_1, 8));
}

/// `mnyob99:10506a6b` — `CForecastBucket::FInitializedDrillGet`: int a `+0xfc`.
pub unsafe fn fn_10506a6b(this: *const u8) -> i32 {
    rd32(this, 0xfc) as i32
}

/// `mnyob99:10506a72` — `CForecastBucket::CForecastBucket(const&)`: copia i
/// campi e i tre array, con gli stessi salti dell'originale.
pub unsafe fn fn_10506a72(this: *mut u8, param_1: *const u8) {
    wr32(this, 0, rd32(param_1, 0));
    wrf64(this, 8, rdf64(param_1, 8));
    wrf64(this, 0x10, rdf64(param_1, 0x10));
    for i in 0..5usize {
        let o = 0x18 + i * 0x10;
        wr32(this, o, rd32(param_1, o));
        wr32(this, o + 4, rd32(param_1, o + 4));
        wr32(this, o + 8, rd32(param_1, o + 8));
    }
    for i in 0..5usize {
        let o = 0x68 + i * 0x10;
        wr32(this, o, rd32(param_1, o));
        wr32(this, o + 4, rd32(param_1, o + 4));
        wr32(this, o + 8, rd32(param_1, o + 8));
    }
    for i in 0..2usize {
        let o = 0xb8 + i * 0x10;
        wr32(this, o, rd32(param_1, o));
        wr32(this, o + 4, rd32(param_1, o + 4));
        wr32(this, o + 8, rd32(param_1, o + 8));
    }
    for o in [0xd8, 0xdc, 0xe0, 0xe8, 0xec, 0xf0, 0xf4, 0xf8, 0xfc, 0x100] {
        wr32(this, o, rd32(param_1, o));
    }
    wrf64(this, 0x108, rdf64(param_1, 0x108));
}

/// `mnyob99:105a2af0` — `CForecastBucket::GrfGrpGet`: legge la base handle a
/// `+0` e il campo uint a `+0x100` della base.
pub unsafe fn fn_105a2af0(this: *const u8) -> u32 {
    let base = rd32(this, 0);
    rd32(base as usize as *const u8, 0x100)
}

/// `mnyob99:105a3060` — `CForecastBucket::MoveFirstFci`: indice `+0xf8` da
/// `+0xec`.
pub unsafe fn fn_105a3060(this: *mut u8) {
    wr32(this, 0xf8, rd32(this, 0xec));
}

/// `mnyob99:105a3070` — `CForecastBucket::MoveNextFci`: indice +1 a 32 bit.
pub unsafe fn fn_105a3070(this: *mut u8) {
    wr32(this, 0xf8, rd32(this, 0xf8).wrapping_add(1));
}

/// `mnyob99:105a3080` — `CForecastBucket::MoveLastFci`: indice `+0xf8` da
/// `+0xf0`.
pub unsafe fn fn_105a3080(this: *mut u8) {
    wr32(this, 0xf8, rd32(this, 0xf0));
}

/// `mnyob99:105a3090` — `CForecastBucket::MoveToItemFci`: indice =
/// `+0xec + param`, a 32 bit.
pub unsafe fn fn_105a3090(this: *mut u8, param_1: i32) {
    wr32(this, 0xf8, rd32(this, 0xec).wrapping_add(param_1 as u32));
}

// ---------------------------------------------------------------------------
// Lotto 1B-15 — CForecastQueueItem.
// ---------------------------------------------------------------------------

/// `mnyob99:10506765` — `CForecastQueueItem::SetDt`: double a `+8`.
pub unsafe fn fn_10506765(this: *mut u8, param_1: *const f64) {
    wrf64(this, 8, *param_1);
}

/// `mnyob99:10506775` — `CForecastQueueItem::SetFrq`: enum a `+0x14`.
pub unsafe fn fn_10506775(this: *mut u8, param_1: i32) {
    wr32(this, 0x14, param_1 as u32);
}

/// `mnyob99:10506783` — `CForecastQueueItem::SetCFrqInst`: double a `+0x18`.
pub unsafe fn fn_10506783(this: *mut u8, param_1: *const f64) {
    wrf64(this, 0x18, *param_1);
}

/// `mnyob99:1050678f` — `CForecastQueueItem::CFrqInstGet`: double a `+0x18`.
pub unsafe fn fn_1050678f(this: *const u8) -> f64 {
    rdf64(this, 0x18)
}

/// `mnyob99:10506797` — `CForecastQueueItem::SetGrp`: enum a `+0x38`.
pub unsafe fn fn_10506797(this: *mut u8, param_1: i32) {
    wr32(this, 0x38, param_1 as u32);
}

/// `mnyob99:105067a1` — `CForecastQueueItem::GrpGet`: enum a `+0x38`.
pub unsafe fn fn_105067a1(this: *const u8) -> i32 {
    rd32(this, 0x38) as i32
}

/// `mnyob99:105068b7` — `CForecastQueueItem::SetAmt`: `CAmt` a `+0x28`.
pub unsafe fn fn_105068b7(this: *mut u8, param_1: *const u8) {
    wr32(this, 0x28, rd32(param_1, 0));
    wr32(this, 0x2c, rd32(param_1, 4));
    wr32(this, 0x30, rd32(param_1, 8));
}

/// `mnyob99:10507585` — `CForecastQueueItem::AmtGet`: `CAmt` da `+0x28`.
pub unsafe fn fn_10507585(this: *const u8, out: *mut u8) {
    cp(out, this.add(0x28), 12);
}

/// `mnyob99:105a3a80` — `CForecastQueueItem::operator=`: copia da `+8` a
/// `+0x38`, saltando `+0x34`, e restituisce `this`.
pub unsafe fn fn_105a3a80(this: *mut u8, param_1: *const u8) -> *mut u8 {
    wr32(this, 8, rd32(param_1, 8));
    wr32(this, 0xc, rd32(param_1, 0xc));
    wr32(this, 0x10, rd32(param_1, 0x10));
    wr32(this, 0x14, rd32(param_1, 0x14));
    wr32(this, 0x18, rd32(param_1, 0x18));
    wr32(this, 0x1c, rd32(param_1, 0x1c));
    wr32(this, 0x20, rd32(param_1, 0x20));
    wr32(this, 0x24, rd32(param_1, 0x24));
    wr32(this, 0x28, rd32(param_1, 0x28));
    wr32(this, 0x2c, rd32(param_1, 0x2c));
    wr32(this, 0x30, rd32(param_1, 0x30));
    wr32(this, 0x38, rd32(param_1, 0x38));
    this
}

// ---------------------------------------------------------------------------
// Lotto 1B-15 — CForecastItem.
// ---------------------------------------------------------------------------

/// `mnyob99:1050683f` — `CForecastItem::SetDt`: double a 0.
pub unsafe fn fn_1050683f(this: *mut u8, param_1: *const f64) {
    wrf64(this, 0, *param_1);
}

/// `mnyob99:1050684a` — `CForecastItem::SetPfcb`: handle a `+0x3c`.
pub unsafe fn fn_1050684a(this: *mut u8, param_1: u32) {
    wr32(this, 0x3c, param_1);
}

/// `mnyob99:10506854` — `CForecastItem::PfcbGet`: handle a `+0x3c`.
pub unsafe fn fn_10506854(this: *const u8) -> u32 {
    rd32(this, 0x3c)
}

/// `mnyob99:10506858` — `CForecastItem::SetAmt`: `CAmt` a `+8`.
pub unsafe fn fn_10506858(this: *mut u8, param_1: *const u8) {
    wr32(this, 8, rd32(param_1, 0));
    wr32(this, 0xc, rd32(param_1, 4));
    wr32(this, 0x10, rd32(param_1, 8));
}

/// `mnyob99:105068d9` — `CForecastItem::CForecastItem(const&)`: copia i
/// campi osservati, saltando `+4`, `+0x14`, `+0x24` e `+0x34`.
pub unsafe fn fn_105068d9(this: *mut u8, param_1: *const u8) {
    wrf64(this, 0, rdf64(param_1, 0));
    wr32(this, 8, rd32(param_1, 8));
    wr32(this, 0xc, rd32(param_1, 0xc));
    wr32(this, 0x10, rd32(param_1, 0x10));
    wr32(this, 0x18, rd32(param_1, 0x18));
    wr32(this, 0x1c, rd32(param_1, 0x1c));
    wr32(this, 0x20, rd32(param_1, 0x20));
    wr32(this, 0x28, rd32(param_1, 0x28));
    wr32(this, 0x2c, rd32(param_1, 0x2c));
    wr32(this, 0x30, rd32(param_1, 0x30));
    wr32(this, 0x38, rd32(param_1, 0x38));
    wr32(this, 0x3c, rd32(param_1, 0x3c));
}

/// `mnyob99:105a2940` — `CForecastItem::AmtStandard`: copia tre dword dalla
/// sorgente all'`out`; l'enum `FAMTT` non viene letto.
pub unsafe fn fn_105a2940(_this: *const u8, out: *mut u8, src: *const u8, _param_2: i32) {
    cp(out, src, 12);
}

// ---------------------------------------------------------------------------
// Lotto 1B-15 — CForecastAccum.
// ---------------------------------------------------------------------------

/// `mnyob99:1050645d` — `CForecastAccum::SetFcat`: enum a `+4`.
pub unsafe fn fn_1050645d(this: *mut u8, param_1: i32) {
    wr32(this, 4, param_1 as u32);
}

/// `mnyob99:105066ab` — `CForecastAccum::CForecastAccum(int)`: int a 0.
pub unsafe fn fn_105066ab(this: *mut u8, param_1: i32) {
    wr32(this, 0, param_1 as u32);
}

/// `mnyob99:1059c9a0` — `CForecastAccum::CForecastAccum()`: -1 a `+4` e 0.
pub unsafe fn fn_1059c9a0(this: *mut u8) {
    wr32(this, 4, 0xffff_ffff);
    wr32(this, 0, 0xffff_ffff);
}

// ---------------------------------------------------------------------------
// Lotto 1B-16 — CViewTrn: filtri della vista registro.
// ---------------------------------------------------------------------------

/// `mnyob99:105012cf` — `CViewTrn::SetGrfUser`: ulong a `+0xc0`.
pub unsafe fn fn_105012cf(this: *mut u8, param_1: u32) {
    wr32(this, 0xc0, param_1);
}

/// `mnyob99:105012dc` — `CViewTrn::SetGrfpsb`: ulong a `+0xd0`.
pub unsafe fn fn_105012dc(this: *mut u8, param_1: u32) {
    wr32(this, 0xd0, param_1);
}

/// `mnyob99:105012e9` — `CViewTrn::AddGrfpsbFilterBits`: OR dei bit a `+0xd0`.
pub unsafe fn fn_105012e9(this: *mut u8, param_1: u32) {
    wr32(this, 0xd0, rd32(this, 0xd0) | param_1);
}

/// `mnyob99:105012f6` — `CViewTrn::RemoveGrfpsbFilterBits`: AND con il
/// complemento dei bit a `+0xd0`.
pub unsafe fn fn_105012f6(this: *mut u8, param_1: u32) {
    wr32(this, 0xd0, rd32(this, 0xd0) & !param_1);
}

/// `mnyob99:10501305` — `CViewTrn::GrfAstFilterGet`: dword a `+0x28`.
pub unsafe fn fn_10501305(this: *const u8) -> u32 {
    rd32(this, 0x28)
}

/// `mnyob99:10501309` — `CViewTrn::FBusinessAcctOnly`: int a `+0xc8` (200).
pub unsafe fn fn_10501309(this: *const u8) -> i32 {
    rd32(this, 0xc8) as i32
}

/// `mnyob99:10501310` — `CViewTrn::AtFilterGet`: enum a `+0x2c`.
pub unsafe fn fn_10501310(this: *const u8) -> i32 {
    rd32(this, 0x2c) as i32
}

/// `mnyob99:10501314` — `CViewTrn::GrfAtFilterGet`: dword a `+0x30`.
pub unsafe fn fn_10501314(this: *const u8) -> u32 {
    rd32(this, 0x30)
}

/// `mnyob99:10501318` — `CViewTrn::GrfTtFilterGet`: `+0x18` se l'indice e'
/// zero, altrimenti `+0x14`.
pub unsafe fn fn_10501318(this: *const u8, param_1: i32) -> u32 {
    if param_1 == 0 {
        rd32(this, 0x18)
    } else {
        rd32(this, 0x14)
    }
}

/// `mnyob99:1050132a` — `CViewTrn::SctFilterGet`: enum a `+0xb4`.
pub unsafe fn fn_1050132a(this: *const u8) -> i32 {
    rd32(this, 0xb4) as i32
}

/// `mnyob99:10501410` — `CViewTrn::SetAst`: enum a `+0x24`.
pub unsafe fn fn_10501410(this: *mut u8, param_1: i32) {
    wr32(this, 0x24, param_1 as u32);
}

/// `mnyob99:1050141a` — `CViewTrn::SetGrfAst`: dword a `+0x28` e int a `+0xc8`.
pub unsafe fn fn_1050141a(this: *mut u8, param_1: u32, param_2: i32) {
    wr32(this, 0x28, param_1);
    wr32(this, 0xc8, param_2 as u32);
}

/// `mnyob99:1050142e` — `CViewTrn::SetGrfAt`: dword a `+0x30`.
pub unsafe fn fn_1050142e(this: *mut u8, param_1: u32) {
    wr32(this, 0x30, param_1);
}

/// `mnyob99:10501438` — `CViewTrn::SetIncludWatchAccount`: int a `+0xcc`.
pub unsafe fn fn_10501438(this: *mut u8, param_1: i32) {
    wr32(this, 0xcc, param_1 as u32);
}

/// `mnyob99:10501445` — `CViewTrn::SetHpay`: long a `+0x48`.
pub unsafe fn fn_10501445(this: *mut u8, param_1: i32) {
    wr32(this, 0x48, param_1 as u32);
}

/// `mnyob99:1050144f` — `CViewTrn::SetHsec`: long a `+0xa8`.
pub unsafe fn fn_1050144f(this: *mut u8, param_1: i32) {
    wr32(this, 0xa8, param_1 as u32);
}

/// `mnyob99:1050145c` — `CViewTrn::SetHproj`: long a `+0x4c`.
pub unsafe fn fn_1050145c(this: *mut u8, param_1: i32) {
    wr32(this, 0x4c, param_1 as u32);
}

/// `mnyob99:10501466` — `CViewTrn::SetAct`: enum a `+0xac`.
pub unsafe fn fn_10501466(this: *mut u8, param_1: i32) {
    wr32(this, 0xac, param_1 as u32);
}

/// `mnyob99:10501473` — `CViewTrn::SetGrfSct`: dword a `+0xb8`.
pub unsafe fn fn_10501473(this: *mut u8, param_1: u32) {
    wr32(this, 0xb8, param_1);
}

/// `mnyob99:105014ba` — `CViewTrn::SetCs`: enum a `+0xc` e int a `+0x10`.
pub unsafe fn fn_105014ba(this: *mut u8, param_1: i32, param_2: i32) {
    wr32(this, 0xc, param_1 as u32);
    wr32(this, 0x10, param_2 as u32);
}

/// `mnyob99:105014cb` — `CViewTrn::SetFSpent`: inverte il bit 0 di `+0xc4`
/// con la formula originale `(old ^ param) & 1 ^ old`.
pub unsafe fn fn_105014cb(this: *mut u8, param_1: i32) {
    let old = rd32(this, 0xc4);
    wr32(this, 0xc4, ((old ^ (param_1 as u32)) & 1) ^ old);
}

/// `mnyob99:105014e7` — `CViewTrn::SetFReceived`: bit 1 di `+0xc4`.
pub unsafe fn fn_105014e7(this: *mut u8, param_1: i32) {
    let old = rd32(this, 0xc4);
    wr32(this, 0xc4, (((param_1 as u32) & 1) << 1) | (old & 0xffff_fffd));
}

/// `mnyob99:10501506` — `CViewTrn::SetFUnprinted`: bit 2 di `+0xc4`.
pub unsafe fn fn_10501506(this: *mut u8, param_1: i32) {
    let old = rd32(this, 0xc4);
    wr32(this, 0xc4, (((param_1 as u32) & 1) << 2) | (old & 0xffff_fffb));
}

/// `mnyob99:10501526` — `CViewTrn::SetFUnsent`: bit 3 di `+0xc4`.
pub unsafe fn fn_10501526(this: *mut u8, param_1: i32) {
    let old = rd32(this, 0xc4);
    wr32(this, 0xc4, (((param_1 as u32) & 1) << 3) | (old & 0xffff_fff7));
}

/// `mnyob99:10501546` — `CViewTrn::SetFTransfer`: bit 4 di `+0xc4`.
pub unsafe fn fn_10501546(this: *mut u8, param_1: i32) {
    let old = rd32(this, 0xc4);
    wr32(this, 0xc4, (((param_1 as u32) & 1) << 4) | (old & 0xffff_ffef));
}

/// `mnyob99:10506ea6` — `CViewTrn::SetAt`: enum a `+0x2c`.
pub unsafe fn fn_10506ea6(this: *mut u8, param_1: i32) {
    wr32(this, 0x2c, param_1 as u32);
}

/// `mnyob99:107525bc` — `CViewTrn::SetGrfTt`: `+0x18` se l'indice e' zero,
/// altrimenti `+0x14`.
pub unsafe fn fn_107525bc(this: *mut u8, param_1: u32, param_2: i32) {
    if param_2 == 0 {
        wr32(this, 0x18, param_1);
    } else {
        wr32(this, 0x14, param_1);
    }
}

/// `mnyob99:10754533` — `CViewTrn::GrfViewFilterGet`: rimappa i bit 0..4 di
/// `+0xc4` in `1/2/0x20/0x40/4`.
pub unsafe fn fn_10754533(this: *const u8) -> u32 {
    let flags = rd32(this, 0xc4);
    let mut out = ((flags & 1) != 0) as u32;
    if (flags & 2) != 0 {
        out |= 2;
    }
    if (flags & 4) != 0 {
        out |= 0x20;
    }
    if (flags & 8) != 0 {
        out |= 0x40;
    }
    if (flags & 0x10) != 0 {
        out |= 4;
    }
    out
}

/// `mnyob99:10756a53` — `CViewTrn::SetHcat`: long nell'array a `+0x34`, passo
/// 4, senza controllo dell'indice.
pub unsafe fn fn_10756a53(this: *mut u8, param_1: i32, param_2: i32) {
    let offset = param_1.wrapping_mul(4) as usize + 0x34;
    wr32(this, offset, param_2 as u32);
}

/// `mnyob99:10756d27` — `CViewTrn::FVisChildren`: vero se il tipo non e'
/// 10/12/13, se almeno un `Hcat` non e' `-1` oppure se e' acceso il bit 4 di
/// `+0xc4`.
pub unsafe fn fn_10756d27(this: *const u8) -> i32 {
    let view_type = rd32(this, 8) as i32;
    let hidden = view_type != 10
        && view_type != 0xc
        && view_type != 0xd
        && (rd32(this, 0x34) as i32) == -1
        && (rd32(this, 0x38) as i32) == -1
        && (rd32(this, 0x3c) as i32) == -1
        && (*this.add(0xc4) & 0x10) == 0;
    (!hidden) as i32
}

// ---------------------------------------------------------------------------
// Lotto 1B-17 — CViewTrn: getter residui.
// ---------------------------------------------------------------------------

/// `mnyob99:10501331` — `CViewTrn::GrfSctFilterGet`: dword a `+0xb8`.
pub unsafe fn fn_10501331(this: *const u8) -> u32 {
    rd32(this, 0xb8)
}

/// `mnyob99:10501338` — `CViewTrn::ActFilterGet`: enum a `+0xac`.
pub unsafe fn fn_10501338(this: *const u8) -> i32 {
    rd32(this, 0xac) as i32
}

/// `mnyob99:10501343` — `CViewTrn::HcatFilterGet`: long a `+0x34`, passo 4.
pub unsafe fn fn_10501343(this: *const u8, param_1: i32) -> i32 {
    let offset = param_1.wrapping_mul(4) as usize + 0x34;
    rd32(this, offset) as i32
}

/// `mnyob99:1050134e` — `CViewTrn::FIncludeUnassignedIncome`: int a `+0x40`.
pub unsafe fn fn_1050134e(this: *const u8) -> i32 {
    rd32(this, 0x40) as i32
}

/// `mnyob99:10501356` — `CViewTrn::HpayFilterGet`: long a `+0x48`.
pub unsafe fn fn_10501356(this: *const u8) -> i32 {
    rd32(this, 0x48) as i32
}

/// `mnyob99:1050135a` — `CViewTrn::HsecFilterGet`: long a `+0xa8`.
pub unsafe fn fn_1050135a(this: *const u8) -> i32 {
    rd32(this, 0xa8) as i32
}

/// `mnyob99:10501361` — `CViewTrn::HprojFilterGet`: long a `+0x4c`.
pub unsafe fn fn_10501361(this: *const u8) -> i32 {
    rd32(this, 0x4c) as i32
}

/// `mnyob99:10501365` — `CViewTrn::FTrnSubFilterExists`: int a `+0x88`.
pub unsafe fn fn_10501365(this: *const u8) -> i32 {
    rd32(this, 0x88) as i32
}

/// `mnyob99:10501396` — `CViewTrn::TszIdMinFilterGet`: puntatore interno a
/// `+0x8c`.
pub unsafe fn fn_10501396(this: *const u8) -> *const u8 {
    this.add(0x8c)
}

/// `mnyob99:1050139d` — `CViewTrn::TszIdMostFilterGet`: puntatore interno a
/// `+0x99`.
pub unsafe fn fn_1050139d(this: *const u8) -> *const u8 {
    this.add(0x99)
}

/// `mnyob99:105013a4` — `CViewTrn::GrfUserGet`: ulong a `+0xc0`.
pub unsafe fn fn_105013a4(this: *const u8) -> u32 {
    rd32(this, 0xc0)
}

/// `mnyob99:105013b2` — `CViewTrn::FSpentFilterGet`: bit 0 di `+0xc4`,
/// esteso con shift aritmetico.
pub unsafe fn fn_105013b2(this: *const u8) -> i32 {
    (rd32(this, 0xc4) as i32).wrapping_shl(0x1f) >> 0x1f
}

/// `mnyob99:105013bf` — `CViewTrn::FReceivedFilterGet`: bit 1 di `+0xc4`.
pub unsafe fn fn_105013bf(this: *const u8) -> i32 {
    (rd32(this, 0xc4) as i32).wrapping_shl(0x1e) >> 0x1f
}

/// `mnyob99:105013cc` — `CViewTrn::FUnprintedFilterGet`: bit 2 di `+0xc4`.
pub unsafe fn fn_105013cc(this: *const u8) -> i32 {
    (rd32(this, 0xc4) as i32).wrapping_shl(0x1d) >> 0x1f
}

/// `mnyob99:105013d9` — `CViewTrn::FUnsentFilterGet`: bit 3 di `+0xc4`.
pub unsafe fn fn_105013d9(this: *const u8) -> i32 {
    (rd32(this, 0xc4) as i32).wrapping_shl(0x1c) >> 0x1f
}

/// `mnyob99:105013e6` — `CViewTrn::FTransferFilterGet`: bit 4 di `+0xc4`.
pub unsafe fn fn_105013e6(this: *const u8) -> i32 {
    (rd32(this, 0xc4) as i32).wrapping_shl(0x1b) >> 0x1f
}

/// `mnyob99:10501400` — `CViewTrn::FIncludeWatchAccount`: int a `+0xcc`.
pub unsafe fn fn_10501400(this: *const u8) -> i32 {
    rd32(this, 0xcc) as i32
}

/// `mnyob99:10506699` — `CViewTrn::CsFilterGet`: enum a `+0xc`.
pub unsafe fn fn_10506699(this: *const u8) -> i32 {
    rd32(this, 0xc) as i32
}

/// `mnyob99:10506793` — `CViewTrn::AstFilterGet`: enum a `+0x24`.
pub unsafe fn fn_10506793(this: *const u8) -> i32 {
    rd32(this, 0x24) as i32
}

// ---------------------------------------------------------------------------
// Lotto 1B-17 — CReport: stato e risorse del report.
// ---------------------------------------------------------------------------

/// `mnyob99:1050bdbf` — `CReport::SetFInGenReport`: int a `+0x133c`.
pub unsafe fn fn_1050bdbf(this: *mut u8, param_1: i32) {
    wr32(this, 0x133c, param_1 as u32);
}

/// `mnyob99:1050bdcc` — `CReport::SetIdleGen`: int a `+0x1330`.
pub unsafe fn fn_1050bdcc(this: *mut u8, param_1: i32) {
    wr32(this, 0x1330, param_1 as u32);
}

/// `mnyob99:1050be0c` — `CReport::SetPRP`: handle `CReportPopup*` a `+0x1350`.
pub unsafe fn fn_1050be0c(this: *mut u8, param_1: u32) {
    wr32(this, 0x1350, param_1);
}

/// `mnyob99:1050be2a` — `CReport::SetArea`: int a `+0x1398`.
pub unsafe fn fn_1050be2a(this: *mut u8, param_1: i32) {
    wr32(this, 0x1398, param_1 as u32);
}

/// `mnyob99:1050befb` — `CReport::SetCvtCrnc`: int a `+0x13b0`.
pub unsafe fn fn_1050befb(this: *mut u8, param_1: i32) {
    wr32(this, 0x13b0, param_1 as u32);
}

/// `mnyob99:1050bf99` — `CReport::SetHFontRpt`: handle HFONT a `+0x1340`.
pub unsafe fn fn_1050bf99(this: *mut u8, param_1: u32) {
    wr32(this, 0x1340, param_1);
}

/// `mnyob99:1050bfad` — `CReport::SetHFontRptBold`: handle HFONT a `+0x1344`.
pub unsafe fn fn_1050bfad(this: *mut u8, param_1: u32) {
    wr32(this, 0x1344, param_1);
}

/// `mnyob99:1050bfc1` — `CReport::SetHFontCrtAxes`: handle HFONT a `+0x1348`.
pub unsafe fn fn_1050bfc1(this: *mut u8, param_1: u32) {
    wr32(this, 0x1348, param_1);
}

/// `mnyob99:1050bfd5` — `CReport::SetFCleanFonts`: int a `+0x1334`.
pub unsafe fn fn_1050bfd5(this: *mut u8, param_1: i32) {
    wr32(this, 0x1334, param_1 as u32);
}

/// `mnyob99:1050bfe9` — `CReport::SetFMaybeDirty`: int a `+0x1368`.
pub unsafe fn fn_1050bfe9(this: *mut u8, param_1: i32) {
    wr32(this, 0x1368, param_1 as u32);
}

/// `mnyob99:1050c10f` — `CReport::AmtAlt1Get`: copia tre dword da
/// `+0x1370/+0x1374/+0x1378` nell'`out`.
pub unsafe fn fn_1050c10f(this: *const u8, out: *mut u8) {
    cp(out, this.add(0x1370), 12);
}

// ---------------------------------------------------------------------------
// Lotto 1B-18 — CReport: getter di stato, flag, geometria e risorse.
// ---------------------------------------------------------------------------

/// `mnyob99:1050bd9b` — `CReport::RptGet`: puntatore interno a `+8`.
pub unsafe fn fn_1050bd9b(this: *const u8) -> *const u8 {
    this.add(8)
}

/// `mnyob99:1050bdb1` — `CReport::FBusyGet`: int a `+0x1394`.
pub unsafe fn fn_1050bdb1(this: *const u8) -> i32 {
    rd32(this, 0x1394) as i32
}

/// `mnyob99:1050bdb8` — `CReport::FInGenReport`: int a `+0x133c`.
pub unsafe fn fn_1050bdb8(this: *const u8) -> i32 {
    rd32(this, 0x133c) as i32
}

/// `mnyob99:1050bddf` — `CReport::FDoIdleGen`: int a `+0x1330`.
pub unsafe fn fn_1050bddf(this: *const u8) -> i32 {
    rd32(this, 0x1330) as i32
}

/// `mnyob99:1050bde6` — `CReport::FIsStreamOpen`: vero se `+0x2f4` non e'
/// zero.
pub unsafe fn fn_1050bde6(this: *const u8) -> i32 {
    (rd32(this, 0x2f4) != 0) as i32
}

/// `mnyob99:1050be05` — `CReport::PRPGet`: handle `CReportPopup*` a `+0x1350`.
pub unsafe fn fn_1050be05(this: *const u8) -> u32 {
    rd32(this, 0x1350)
}

/// `mnyob99:1050be19` — `CReport::CTGet`: byte a `+0x172`, maschera `3`.
pub unsafe fn fn_1050be19(this: *const u8) -> u32 {
    (*this.add(0x172) & 3) as u32
}

/// `mnyob99:1050be23` — `CReport::FArea`: int a `+0x1398`.
pub unsafe fn fn_1050be23(this: *const u8) -> i32 {
    rd32(this, 0x1398) as i32
}

/// `mnyob99:1050be37` — `CReport::RctGet`: short con segno a `+0xea`.
pub unsafe fn fn_1050be37(this: *const u8) -> i32 {
    (this.add(0xea) as *const i16).read_unaligned() as i32
}

/// `mnyob99:1050be3f` — `CReport::FLegend`: bit 6 del byte a `+0x172`.
pub unsafe fn fn_1050be3f(this: *const u8) -> u32 {
    ((*this.add(0x172) & 0x40) >> 6) as u32
}

/// `mnyob99:1050be4c` — `CReport::FLegendBottom`: bit 15 della word a `+0x172`.
pub unsafe fn fn_1050be4c(this: *const u8) -> u32 {
    ((this.add(0x172) as *const u16).read_unaligned() >> 0xf) as u32
}

/// `mnyob99:1050be57` — `CReport::FStacked`: bit 4 del byte a `+0x172`.
pub unsafe fn fn_1050be57(this: *const u8) -> u32 {
    ((*this.add(0x172) & 0x10) >> 4) as u32
}

/// `mnyob99:1050be64` — `CReport::FShow3D`: bit 14 della word a `+0x172`.
pub unsafe fn fn_1050be64(this: *const u8) -> u32 {
    (((this.add(0x172) as *const u16).read_unaligned() & 0x4000) >> 0xe) as u32
}

/// `mnyob99:1050be72` — `CReport::FGridLines`: bit 10 della word a `+0x172`.
pub unsafe fn fn_1050be72(this: *const u8) -> u32 {
    (((this.add(0x172) as *const u16).read_unaligned() & 0x400) >> 10) as u32
}

/// `mnyob99:1050be80` — `CReport::FShowPct`: bit 5 del byte a `+0x172`.
pub unsafe fn fn_1050be80(this: *const u8) -> u32 {
    ((*this.add(0x172) & 0x20) >> 5) as u32
}

/// `mnyob99:1050be95` — `CReport::FShowPieLabels`: bit 4 della dword a
/// `+0x174`.
pub unsafe fn fn_1050be95(this: *const u8) -> u32 {
    (rd32(this, 0x174) >> 4) & 1
}

/// `mnyob99:1050bea2` — `CReport::FBgtActual`: bit 7 del byte a `+0x172`.
pub unsafe fn fn_1050bea2(this: *const u8) -> u32 {
    (*this.add(0x172) >> 7) as u32
}

/// `mnyob99:1050beaf` — `CReport::FBgtBudgetted`: bit 8 della word a `+0x172`.
pub unsafe fn fn_1050beaf(this: *const u8) -> u32 {
    (((this.add(0x172) as *const u16).read_unaligned() & 0x100) >> 8) as u32
}

/// `mnyob99:1050bebd` — `CReport::FBgtDiff`: bit 9 della word a `+0x172`.
pub unsafe fn fn_1050bebd(this: *const u8) -> u32 {
    (((this.add(0x172) as *const u16).read_unaligned() & 0x200) >> 9) as u32
}

/// `mnyob99:1050becb` — `CReport::WdthGet`: short con segno a `+0xf0`.
pub unsafe fn fn_1050becb(this: *const u8) -> i32 {
    (this.add(0xf0) as *const i16).read_unaligned() as i32
}

/// `mnyob99:1050bed3` — `CReport::RFIGet`: puntatore interno a `+0x1300`.
pub unsafe fn fn_1050bed3(this: *const u8) -> *const u8 {
    this.add(0x1300)
}

/// `mnyob99:1050beda` — `CReport::RlnMacRpt`: int a `+0x1304`.
pub unsafe fn fn_1050beda(this: *const u8) -> i32 {
    rd32(this, 0x1304) as i32
}

/// `mnyob99:1050bef4` — `CReport::FCvtCrncGet`: int a `+0x13b0`.
pub unsafe fn fn_1050bef4(this: *const u8) -> i32 {
    rd32(this, 0x13b0) as i32
}

/// `mnyob99:1050bf08` — `CReport::DnmidUsedGet`: handle `_Dnmid*` a `+0x13a8`.
pub unsafe fn fn_1050bf08(this: *const u8) -> u32 {
    rd32(this, 0x13a8)
}

/// `mnyob99:1050bf0f` — `CReport::DnmidBaseGet`: handle `_Dnmid*` a `+0x13ac`.
pub unsafe fn fn_1050bf0f(this: *const u8) -> u32 {
    rd32(this, 0x13ac)
}

/// `mnyob99:1050bf92` — `CReport::HFontRptGet`: handle HFONT a `+0x1340`.
pub unsafe fn fn_1050bf92(this: *const u8) -> u32 {
    rd32(this, 0x1340)
}

/// `mnyob99:1050bfa6` — `CReport::HFontRptBoldGet`: handle HFONT a `+0x1344`.
pub unsafe fn fn_1050bfa6(this: *const u8) -> u32 {
    rd32(this, 0x1344)
}

/// `mnyob99:1050bfba` — `CReport::HFontCrtAxesGet`: handle HFONT a `+0x1348`.
pub unsafe fn fn_1050bfba(this: *const u8) -> u32 {
    rd32(this, 0x1348)
}

/// `mnyob99:1050bfce` — `CReport::FCleanFontsGet`: int a `+0x1334`.
pub unsafe fn fn_1050bfce(this: *const u8) -> i32 {
    rd32(this, 0x1334) as i32
}

/// `mnyob99:1050bfe2` — `CReport::FMaybeDirtyGet`: int a `+0x1368`.
pub unsafe fn fn_1050bfe2(this: *const u8) -> i32 {
    rd32(this, 0x1368) as i32
}

// ---------------------------------------------------------------------------
// Lotto 1B-19 — CReconStmt: stato, flag e oggetti interni.
// ---------------------------------------------------------------------------

/// `mnyob99:10504d59` — `CReconStmt::MatchList`: puntatore interno a `+0x60`.
pub unsafe fn fn_10504d59(this: *const u8) -> *const u8 {
    this.add(0x60)
}

/// `mnyob99:10504d5d` — `CReconStmt::PselectedTrn`: handle a `+0x74`.
pub unsafe fn fn_10504d5d(this: *const u8) -> u32 {
    rd32(this, 0x74)
}

/// `mnyob99:10504d61` — `CReconStmt::ISelectedTrn`: int a `+0x78`.
pub unsafe fn fn_10504d61(this: *const u8) -> i32 {
    rd32(this, 0x78) as i32
}

/// `mnyob99:10504d65` — `CReconStmt::FQIsPayeeAmbig`: bit 0 a `+0`.
pub unsafe fn fn_10504d65(this: *const u8) -> u32 {
    rd32(this, 0) & 1
}

/// `mnyob99:10504d6b` — `CReconStmt::FQIsPossibleSplit`: bit 1 a `+0`.
pub unsafe fn fn_10504d6b(this: *const u8) -> u32 {
    rd32(this, 0) & 2
}

/// `mnyob99:10504d71` — `CReconStmt::FQIsTrnPossibleBill`: bit 2 a `+0`.
pub unsafe fn fn_10504d71(this: *const u8) -> u32 {
    rd32(this, 0) & 4
}

/// `mnyob99:10504d77` — `CReconStmt::FQIsTrnBillToBePaid`: bit 3 a `+0`.
pub unsafe fn fn_10504d77(this: *const u8) -> u32 {
    rd32(this, 0) & 8
}

/// `mnyob99:10504d7d` — `CReconStmt::FQIsPayeeNew`: bit 4 a `+0`.
pub unsafe fn fn_10504d7d(this: *const u8) -> u32 {
    rd32(this, 0) & 0x10
}

/// `mnyob99:10504db1` — `CReconStmt::PayProxyCur`: `CPay` interno a `+0x18`.
pub unsafe fn fn_10504db1(this: *const u8) -> *const u8 {
    this.add(0x18)
}

/// `mnyob99:10504db5` — `CReconStmt::Fi`: `CFi` interno a `+0x28`.
pub unsafe fn fn_10504db5(this: *const u8) -> *const u8 {
    this.add(0x28)
}

/// `mnyob99:10504db9` — `CReconStmt::PayOrig`: `CPay` interno a `+0x38`.
pub unsafe fn fn_10504db9(this: *const u8) -> *const u8 {
    this.add(0x38)
}

/// `mnyob99:10504dbd` — `CReconStmt::PayProxyOrig`: `CPay` interno a `+0x40`.
pub unsafe fn fn_10504dbd(this: *const u8) -> *const u8 {
    this.add(0x40)
}

/// `mnyob99:10504dc1` — `CReconStmt::FPayOrigNew`: int a `+0x54`.
pub unsafe fn fn_10504dc1(this: *const u8) -> i32 {
    rd32(this, 0x54) as i32
}

/// `mnyob99:10504dc5` — `CReconStmt::FTransfer`: int a `+0x50`.
pub unsafe fn fn_10504dc5(this: *const u8) -> i32 {
    rd32(this, 0x50) as i32
}

/// `mnyob99:10504dc9` — `CReconStmt::AcctLink`: `CAcct` interno a `+0x30`.
pub unsafe fn fn_10504dc9(this: *const u8) -> *const u8 {
    this.add(0x30)
}

/// `mnyob99:10504dcd` — `CReconStmt::Cat`: `CCat` interno a `+0x48`.
pub unsafe fn fn_10504dcd(this: *const u8) -> *const u8 {
    this.add(0x48)
}

/// `mnyob99:10504dd1` — `CReconStmt::TrnPrev`: `CTrn` interno a `+0x58`.
pub unsafe fn fn_10504dd1(this: *const u8) -> *const u8 {
    this.add(0x58)
}

/// `mnyob99:10504e48` — `CReconStmt::Acct`: `CAcct` interno a `+0x20`.
pub unsafe fn fn_10504e48(this: *const u8) -> *const u8 {
    this.add(0x20)
}

/// `mnyob99:10505a03` — `CReconStmt::PayCur`: `CPay` interno a `+0x10`.
pub unsafe fn fn_10505a03(this: *const u8) -> *const u8 {
    this.add(0x10)
}

/// `mnyob99:10688c3c` — `CReconStmt::Cleanup`: azzera l'handle a `+0x74`.
pub unsafe fn fn_10688c3c(this: *mut u8) {
    wr32(this, 0x74, 0);
}

/// `mnyob99:10689e5d` — `CReconStmt::FIsAutoMatch`: decide con le maschere
/// `0x6000`, `0xa08`, `0xaa0`, `0xa80`, `0x1220`, `0x282` e `0x8000`.
pub unsafe fn fn_10689e5d(this: *const u8, param_1: u32) -> i32 {
    let _ = this;
    if (param_1 & 0x6000) == 0
        && (param_1 & 0xa08) != 0xa08
        && (param_1 & 0xaa0) != 0xaa0
        && (param_1 & 0xa80) != 0xa80
        && (param_1 & 0x1220) != 0x1220
        && (param_1 & 0x282) != 0x282
        && (param_1 & 0x8000) == 0
    {
        0
    } else {
        1
    }
}

// ---------------------------------------------------------------------------
// Lotto 1B-19 — CReport: accessori residui di stato e dati.
// ---------------------------------------------------------------------------

/// `mnyob99:1050c043` — `CReport::SetData`: handle dati a `+0x139c`.
pub unsafe fn fn_1050c043(this: *mut u8, param_1: u32) {
    wr32(this, 0x139c, param_1);
}

/// `mnyob99:1050c050` — `CReport::FInSection`: int a `+0x13a0`.
pub unsafe fn fn_1050c050(this: *const u8) -> i32 {
    rd32(this, 0x13a0) as i32
}

/// `mnyob99:1050c057` — `CReport::PwndChartGet`: handle a `+0x12f8`.
pub unsafe fn fn_1050c057(this: *const u8) -> u32 {
    rd32(this, 0x12f8)
}

/// `mnyob99:1050c05e` — `CReport::PwndReportGet`: handle a `+0x12fc`.
pub unsafe fn fn_1050c05e(this: *const u8) -> u32 {
    rd32(this, 0x12fc)
}

/// `mnyob99:1050c0a6` — `CReport::FLeftLabelRpt`: int a `+0x1318`.
pub unsafe fn fn_1050c0a6(this: *const u8) -> i32 {
    rd32(this, 0x1318) as i32
}

/// `mnyob99:1050c0f4` — `CReport::DrtGet`: enum a `+0x134c`.
pub unsafe fn fn_1050c0f4(this: *const u8) -> i32 {
    rd32(this, 0x134c) as i32
}

/// `mnyob99:1050c0fb` — `CReport::SetDrt`: enum a `+0x134c`.
pub unsafe fn fn_1050c0fb(this: *mut u8, param_1: i32) {
    wr32(this, 0x134c, param_1 as u32);
}

/// `mnyob99:1050c108` — `CReport::StrBulletsGet`: `CString` interno a `+0x2d8`.
pub unsafe fn fn_1050c108(this: *const u8) -> *const u8 {
    this.add(0x2d8)
}

/// `mnyob99:1050c130` — `CReport::AmtAlt2Get`: copia il `CAmt` da
/// `+0x1380/+0x1384/+0x1388` nell'`out` nascosto.
pub unsafe fn fn_1050c130(this: *const u8, out: *mut u8) {
    cp(out, this.add(0x1380), 12);
}

// ---------------------------------------------------------------------------
// Lotto 1B-20 — CReport: residui di valuta e distacco.
// ---------------------------------------------------------------------------

/// `mnyob99:1050bf48` — `CReport::TestAmtCurrency`: aggiorna il `Dnmid`
/// (`+0x13a8`) e il flag di conversione (`+0x13b0`) dal `CAmt` passato.
pub unsafe fn fn_1050bf48(this: *mut u8, param_1: *const u8) {
    if rd32(this, 0x13a8) == 0xffff {
        if rd32(param_1, 8) != 0 {
            wr32(this, 0x13a8, rd32(param_1, 8));
        }
    } else if rd32(this, 0x13b0) == 0
        && rd32(this, 0x13a8) != rd32(param_1, 8)
        && rd32(param_1, 8) != 0
    {
        wr32(this, 0x13b0, 1);
    }
}

/// `mnyob99:1050c151` — `CReport::FShowCrncSymbol`: int a `+0x13b8`.
pub unsafe fn fn_1050c151(this: *const u8) -> i32 {
    rd32(this, 0x13b8) as i32
}

/// `mnyob99:1050c3c4` — `CReport::IrftMacRpt`: int a `+0x1308`.
pub unsafe fn fn_1050c3c4(this: *const u8) -> i32 {
    rd32(this, 0x1308) as i32
}

/// `mnyob99:106a7f77` — `CReport::Detach`: azzera selettivamente gli handle
/// delle finestre a `+0x12f8` e `+0x12fc`.
pub unsafe fn fn_106a7f77(this: *mut u8, param_1: i32, param_2: i32) {
    if param_1 != 0 {
        wr32(this, 0x12f8, 0);
    }
    if param_2 != 0 {
        wr32(this, 0x12fc, 0);
    }
}

// ---------------------------------------------------------------------------
// Lotto 1B-20 — CReportPopup: parametri di drill-down e visualizzazione.
// ---------------------------------------------------------------------------

/// `mnyob99:106e95dc` — `CReportPopup::SetRpt`: tipo a `+0xac`, sottotipo a
/// `+0xb0`.
pub unsafe fn fn_106e95dc(this: *mut u8, param_1: i32, param_2: i32) {
    wr32(this, 0xac, param_1 as u32);
    wr32(this, 0xb0, param_2 as u32);
}

/// `mnyob99:106e95f3` — `CReportPopup::SetPay`: long a `+0xf4`.
pub unsafe fn fn_106e95f3(this: *mut u8, param_1: i32) {
    wr32(this, 0xf4, param_1 as u32);
}

/// `mnyob99:106e9600` — `CReportPopup::SetCat`: `RRT` 3/4/5 seleziona
/// `+0xe8/+0xec/+0xf0`; gli altri valori non scrivono.
pub unsafe fn fn_106e9600(this: *mut u8, param_1: i32, param_2: i32) {
    if param_1 == 3 {
        wr32(this, 0xe8, param_2 as u32);
    } else if param_1 == 4 {
        wr32(this, 0xec, param_2 as u32);
    } else if param_1 == 5 {
        wr32(this, 0xf0, param_2 as u32);
    }
}

/// `mnyob99:106e9634` — `CReportPopup::SetSec`: long a `+0xf8`.
pub unsafe fn fn_106e9634(this: *mut u8, param_1: i32) {
    wr32(this, 0xf8, param_1 as u32);
}

/// `mnyob99:106e9641` — `CReportPopup::SetPort`: long a `+0x100`.
pub unsafe fn fn_106e9641(this: *mut u8, param_1: i32) {
    wr32(this, 0x100, param_1 as u32);
}

/// `mnyob99:106e964e` — `CReportPopup::SetAcct`: long a `+0xfc`.
pub unsafe fn fn_106e964e(this: *mut u8, param_1: i32) {
    wr32(this, 0xfc, param_1 as u32);
}

/// `mnyob99:106e965b` — `CReportPopup::SetLoan`: long a `+0x104`.
pub unsafe fn fn_106e965b(this: *mut u8, param_1: i32) {
    wr32(this, 0x104, param_1 as u32);
}

/// `mnyob99:106e9668` — `CReportPopup::SetCrnc`: long a `+0x108`.
pub unsafe fn fn_106e9668(this: *mut u8, param_1: i32) {
    wr32(this, 0x108, param_1 as u32);
}

/// `mnyob99:106e9675` — `CReportPopup::SetAt`: enum a `+0xbc`.
pub unsafe fn fn_106e9675(this: *mut u8, param_1: i32) {
    wr32(this, 0xbc, param_1 as u32);
}

/// `mnyob99:106e9682` — `CReportPopup::SetTransfer`: int a `+0xdc`.
pub unsafe fn fn_106e9682(this: *mut u8, param_1: i32) {
    wr32(this, 0xdc, param_1 as u32);
}

/// `mnyob99:106e968f` — `CReportPopup::SetRlt`: enum a `+0xd8`.
pub unsafe fn fn_106e968f(this: *mut u8, param_1: i32) {
    wr32(this, 0xd8, param_1 as u32);
}

/// `mnyob99:106e969c` — `CReportPopup::SetDrillable`: int a `+0xe0`.
pub unsafe fn fn_106e969c(this: *mut u8, param_1: i32) {
    wr32(this, 0xe0, param_1 as u32);
}

/// `mnyob99:106e96a9` — `CReportPopup::FDrillable`: int a `+0xe0`.
pub unsafe fn fn_106e96a9(this: *const u8) -> i32 {
    rd32(this, 0xe0) as i32
}

/// `mnyob99:106e96b0` — `CReportPopup::SetDrillDownParams`: due int a
/// `+0xb4/+0xb8`.
pub unsafe fn fn_106e96b0(this: *mut u8, param_1: i32, param_2: i32) {
    wr32(this, 0xb4, param_1 as u32);
    wr32(this, 0xb8, param_2 as u32);
}

// ---------------------------------------------------------------------------
// Lotto 1B-20 — CWndChart: stato, cache, margini e sezioni.
// ---------------------------------------------------------------------------

/// `mnyob99:1050c2cc` — `CWndChart::DetachReport`: azzera gli handle a
/// `+0x60` e `+0xa4`.
pub unsafe fn fn_1050c2cc(this: *mut u8) {
    wr32(this, 0x60, 0);
    wr32(this, 0xa4, 0);
}

/// `mnyob99:1050c2d8` — `CWndChart::PrcGetPaint`: `tagRECT` interno a `+0x138`.
pub unsafe fn fn_1050c2d8(this: *const u8) -> *const u8 {
    this.add(0x138)
}

/// `mnyob99:1050c2df` — `CWndChart::FInitialized`: int a `+0xa4`.
pub unsafe fn fn_1050c2df(this: *const u8) -> i32 {
    rd32(this, 0xa4) as i32
}

/// `mnyob99:1050c2e6` — `CWndChart::FUseCache`: int a `+0x268`.
pub unsafe fn fn_1050c2e6(this: *const u8) -> i32 {
    rd32(this, 0x268) as i32
}

/// `mnyob99:1050c2ed` — `CWndChart::FHasCache`: vero se `+0x268` e `+0x264`
/// sono entrambi non nulli.
pub unsafe fn fn_1050c2ed(this: *const u8) -> i32 {
    (rd32(this, 0x268) != 0 && rd32(this, 0x264) != 0) as i32
}

/// `mnyob99:1050c303` — `CWndChart::SetDxTitle`: int a `+0x1b8`.
pub unsafe fn fn_1050c303(this: *mut u8, param_1: i32) {
    wr32(this, 0x1b8, param_1 as u32);
}

/// `mnyob99:1050c310` — `CWndChart::SetOutsideMargin`: copia i quattro long
/// del `tagRECT` in `+0x1bc..+0x1c8`.
pub unsafe fn fn_1050c310(this: *mut u8, param_1: *const u8) {
    wr32(this, 0x1bc, rd32(param_1, 0));
    wr32(this, 0x1c0, rd32(param_1, 4));
    wr32(this, 0x1c4, rd32(param_1, 8));
    wr32(this, 0x1c8, rd32(param_1, 0xc));
}

/// `mnyob99:1055bc08` — `CWndChart::FOneLineSetXTickLabelRects`: calcola i
/// limiti verticali da `+0x120/+0xf8/+0x154/+0x1ec` e scrive due `tagRECT`.
pub unsafe fn fn_1055bc08(this: *const u8, param_1: *mut u8, param_2: *mut u8) -> i32 {
    let i_var2 = rd32(this, 0x120) as i32;
    let mut i_var1 = (rd32(this, 0xf8) as i32)
        .wrapping_mul(3)
        .wrapping_add(i_var2 / 2)
        .wrapping_add(rd32(this, 0x154) as i32);
    wr32(param_1, 4, i_var1 as u32);
    let b_var3 = i_var2.wrapping_mul(2)
        < (rd32(this, 0x1ec) as i32)
            .wrapping_add((rd32(this, 0xf8) as i32).wrapping_mul(-3))
            .wrapping_sub(rd32(this, 0x154) as i32);
    if b_var3 {
        i_var1 = i_var1.wrapping_add(i_var2);
        wr32(param_2, 4, i_var1 as u32);
        wr32(param_1, 0xc, i_var1 as u32);
        wr32(param_2, 0xc, rd32(this, 0x1ec));
    } else {
        wr32(param_1, 0xc, rd32(this, 0x1ec));
    }
    (!b_var3) as i32
}

/// `mnyob99:1056305c` — `CWndChart::FFirstSect`: legge i bit 0..1 di `+0x320`,
/// salvo flag `0x10` o stato `+0x288 == 1`.
pub unsafe fn fn_1056305c(this: *const u8, param_1: *mut u8) -> i32 {
    if (rd32(this, 0x320) & 0x10) == 0 && rd32(this, 0x288) != 1 {
        wr32(param_1, 0, rd32(this, 0x320) & 3);
        1
    } else {
        0
    }
}

/// `mnyob99:10563082` — `CWndChart::FNextSect`: confronta l'indice con i bit
/// 2..3 di `+0x320` e lo incrementa se diverso.
pub unsafe fn fn_10563082(this: *const u8, param_1: *mut u8) -> i32 {
    let old = rd32(param_1, 0);
    let different = old != ((rd32(this, 0x320) >> 2) & 3);
    if different {
        wr32(param_1, 0, old.wrapping_add(1));
    }
    different as i32
}

/// `mnyob99:1056618e` — `CWndChart::SetOOM`: sostituisce il bit 8 di `+0x320`.
pub unsafe fn fn_1056618e(this: *mut u8, param_1: i32) {
    let old = rd32(this, 0x320);
    wr32(
        this,
        0x320,
        (((param_1 as u32) & 1) << 8) | (old & 0xffff_feff),
    );
}

// ---------------------------------------------------------------------------
// Lotto 1B-20 — CReportDisplay: aggancio del report.
// ---------------------------------------------------------------------------

/// `mnyob99:1050c1b4` — `CReportDisplay::AttachReport`: handle `CReport*` a
/// `+0x60`.
pub unsafe fn fn_1050c1b4(this: *mut u8, param_1: u32) {
    wr32(this, 0x60, param_1);
}

// ---------------------------------------------------------------------------
// Lotto 1B-21 — CAmountEdit: stato, valuta e callback.
// ---------------------------------------------------------------------------

/// `mnyob99:10503601` — `CAmountEdit::SetFEnableCurrencyConverter`: int a
/// `+0x120`.
pub unsafe fn fn_10503601(this: *mut u8, param_1: i32) {
    wr32(this, 0x120, param_1 as u32);
}

/// `mnyob99:1050360e` — `CAmountEdit::SetDecPrec`: int a `+0xec`.
pub unsafe fn fn_1050360e(this: *mut u8, param_1: i32) {
    wr32(this, 0xec, param_1 as u32);
}

/// `mnyob99:1050361b` — `CAmountEdit::FToggleDnmid`: int a `+0xf0`.
pub unsafe fn fn_1050361b(this: *const u8) -> i32 {
    rd32(this, 0xf0) as i32
}

/// `mnyob99:10503622` — `CAmountEdit::Dnmid1Get`: handle a `+0xf4`.
pub unsafe fn fn_10503622(this: *const u8) -> u32 {
    rd32(this, 0xf4)
}

/// `mnyob99:10503629` — `CAmountEdit::Dnmid2Get`: handle a `+0xf8`.
pub unsafe fn fn_10503629(this: *const u8) -> u32 {
    rd32(this, 0xf8)
}

/// `mnyob99:10503630` — `CAmountEdit::DnmidCurGet`: handle a `+0x10c`.
pub unsafe fn fn_10503630(this: *const u8) -> u32 {
    rd32(this, 0x10c)
}

/// `mnyob99:10503637` — `CAmountEdit::TszDnmid1Get`: stringa interna a `+0xfc`.
pub unsafe fn fn_10503637(this: *const u8) -> *const u8 {
    this.add(0xfc)
}

/// `mnyob99:1050363e` — `CAmountEdit::TszDnmid2Get`: stringa interna a `+0x103`.
pub unsafe fn fn_1050363e(this: *const u8) -> *const u8 {
    this.add(0x103)
}

/// `mnyob99:10503645` — `CAmountEdit::SetAutoSync`: puntatore a `+0x118` e
/// intero a `+0x11c`.
pub unsafe fn fn_10503645(this: *mut u8, param_1: u32, param_2: i32) {
    wr32(this, 0x118, param_1);
    wr32(this, 0x11c, param_2 as u32);
}

/// `mnyob99:1050365c` — `CAmountEdit::SetPfnDC`: callback a `+0x110` e
/// contesto a `+0x114`.
pub unsafe fn fn_1050365c(this: *mut u8, param_1: u32, param_2: u32) {
    wr32(this, 0x110, param_1);
    wr32(this, 0x114, param_2);
}

// ---------------------------------------------------------------------------
// Lotto 1B-21 — CMiniReport: opzioni di resa.
// ---------------------------------------------------------------------------

/// `mnyob99:105050d6` — `CMiniReport::SetPopupMode`: int a `+0x4ac`.
pub unsafe fn fn_105050d6(this: *mut u8, param_1: i32) {
    wr32(this, 0x4ac, param_1 as u32);
}

/// `mnyob99:105050e3` — `CMiniReport::SetBanding`: int a `+0x4b8`.
pub unsafe fn fn_105050e3(this: *mut u8, param_1: i32) {
    wr32(this, 0x4b8, param_1 as u32);
}

/// `mnyob99:105050f0` — `CMiniReport::SetHorizontalLines`: int a `+0x4bc`.
pub unsafe fn fn_105050f0(this: *mut u8, param_1: i32) {
    wr32(this, 0x4bc, param_1 as u32);
}

/// `mnyob99:105050fd` — `CMiniReport::SetNoEdit`: int a `+0x4b0`.
pub unsafe fn fn_105050fd(this: *mut u8, param_1: i32) {
    wr32(this, 0x4b0, param_1 as u32);
}

/// `mnyob99:1050510a` — `CMiniReport::SetEditTrnPopupExt`: int a `+0x4b4`.
pub unsafe fn fn_1050510a(this: *mut u8, param_1: i32) {
    wr32(this, 0x4b4, param_1 as u32);
}

/// `mnyob99:10505117` — `CMiniReport::SetTopColorScheme`: int a `+0x4c0`.
pub unsafe fn fn_10505117(this: *mut u8, param_1: i32) {
    wr32(this, 0x4c0, param_1 as u32);
}

/// `mnyob99:105061f8` — `CMiniReport::SetColorScheme`: int a `+0x13c`.
pub unsafe fn fn_105061f8(this: *mut u8, param_1: i32) {
    wr32(this, 0x13c, param_1 as u32);
}

/// `mnyob99:10506239` — `CMiniReport::SetEmptyString`: uint a `+0x130`.
pub unsafe fn fn_10506239(this: *mut u8, param_1: u32) {
    wr32(this, 0x130, param_1);
}

/// `mnyob99:10506246` — `CMiniReport::SetEmptyStringHinst`: istanza a `+0x134`
/// e uint a `+0x130`.
pub unsafe fn fn_10506246(this: *mut u8, param_1: u32, param_2: u32) {
    wr32(this, 0x134, param_1);
    wr32(this, 0x130, param_2);
}

// ---------------------------------------------------------------------------
// Lotto 1B-21 — CCalendar: stato, bill list e calendario incorporato.
// ---------------------------------------------------------------------------

/// `mnyob99:105056fd` — `CCalendar::FPopup`: vero se `+0x220` non e' nullo.
pub unsafe fn fn_105056fd(this: *const u8) -> i32 {
    (rd32(this, 0x220) != 0) as i32
}

/// `mnyob99:1050573c` — `CCalendar::FNeedSelectionPaint`: vero se `+0x220`
/// o `+0x604` non sono nulli.
pub unsafe fn fn_1050573c(this: *const u8) -> i32 {
    (rd32(this, 0x220) != 0 || rd32(this, 0x604) != 0) as i32
}

/// `mnyob99:1054f74b` — `CCalendar::SetBillList`: contesto a `+0x218` e
/// callback a `+0x21c`.
pub unsafe fn fn_1054f74b(this: *mut u8, param_1: u32, param_2: u32) {
    wr32(this, 0x218, param_1);
    wr32(this, 0x21c, param_2);
}

/// `mnyob99:10550390` — `CCalendar::OnSize`: azzera lo stato a `+0x5e8`.
pub unsafe fn fn_10550390(
    this: *mut u8,
    _param_1: u32,
    _param_2: i32,
    _param_3: i32,
) {
    wr32(this, 0x5e8, 0);
}

/// `mnyob99:10551c70` — `CCalendar::PcaldFirst`: `CALD` incorporato a `+0x230`.
pub unsafe fn fn_10551c70(this: *const u8) -> *const u8 {
    this.add(0x230)
}

/// `mnyob99:10551c77` — `CCalendar::PcaldLast`: `CALD` incorporato a `+0x564`.
pub unsafe fn fn_10551c77(this: *const u8) -> *const u8 {
    this.add(0x564)
}

/// `mnyob99:1055213b` — `CCalendar::Iclrs`: `0x9c` senza popup, altrimenti il
/// valore originale calcolato con la maschera `0xffffff81`.
pub unsafe fn fn_1055213b(this: *const u8) -> i32 {
    let flag = (rd32(this, 0x220) != 0) as u32;
    (0u32.wrapping_sub(flag) & 0xffff_ff81).wrapping_add(0x9c) as i32
}

// ---------------------------------------------------------------------------
// Lotto 1B-21 — CNvcTemplates: due getter e due setter.
// ---------------------------------------------------------------------------

/// `mnyob99:1050812f` — `CNvcTemplates::FLogoGet`: int a `+0x138`.
pub unsafe fn fn_1050812f(this: *const u8) -> i32 {
    rd32(this, 0x138) as i32
}

/// `mnyob99:10508136` — `CNvcTemplates::FRupSrvGet`: int a `+0x140`.
pub unsafe fn fn_10508136(this: *const u8) -> i32 {
    rd32(this, 0x140) as i32
}

/// `mnyob99:1050813d` — `CNvcTemplates::SetFRupSrv`: int a `+0x140`.
pub unsafe fn fn_1050813d(this: *mut u8, param_1: i32) {
    wr32(this, 0x140, param_1 as u32);
}

/// `mnyob99:10508151` — `CNvcTemplates::SetFRupRE`: int a `+0x144`.
pub unsafe fn fn_10508151(this: *mut u8, param_1: i32) {
    wr32(this, 0x144, param_1 as u32);
}

// ---------------------------------------------------------------------------
// Lotto 1B-22 — CMoneyFile: stato del file e oggetti interni.
// ---------------------------------------------------------------------------

/// `mnyob99:1050250f` — `CMoneyFile::HrLastGet`: long a `+0x19c`.
pub unsafe fn fn_1050250f(this: *const u8) -> i32 {
    rd32(this, 0x19c) as i32
}

/// `mnyob99:10502524` — `CMoneyFile::FPlanEngineValid`: flag a `+0x154`.
pub unsafe fn fn_10502524(this: *const u8) -> i32 {
    (rd32(this, 0x154) != 0) as i32
}

/// `mnyob99:10502530` — `CMoneyFile::PlanEngineGet`: `CPlanEngine` incorporato
/// a `+0x150`.
pub unsafe fn fn_10502530(this: *const u8) -> *const u8 {
    this.add(0x150)
}

/// `mnyob99:10502537` — `CMoneyFile::PlanEDIGet`: `CPlanEDI` incorporato a
/// `+0x160`.
pub unsafe fn fn_10502537(this: *const u8) -> *const u8 {
    this.add(0x160)
}

/// `mnyob99:1050253e` — `CMoneyFile::FPlanModelLoaded`: flag a `+0x15c`.
pub unsafe fn fn_1050253e(this: *const u8) -> i32 {
    (rd32(this, 0x15c) != 0) as i32
}

/// `mnyob99:1050254a` — `CMoneyFile::StateGet`: `+0x144` nullo vale 2,
/// altrimenti 0, con la formula originale a 32 bit.
pub unsafe fn fn_1050254a(this: *const u8) -> i32 {
    let flag = (rd32(this, 0x144) != 0) as u32;
    (0u32.wrapping_sub(flag) & 0xffff_fffe).wrapping_add(2) as i32
}

/// `mnyob99:10502808` — `CMoneyFile::UKInvoiceOfdFileGet`: `COfdFile`
/// incorporato a `+0x140`.
pub unsafe fn fn_10502808(this: *const u8) -> *const u8 {
    this.add(0x140)
}

// ---------------------------------------------------------------------------
// Lotto 1B-22 — CButtonEdit: flag, larghezze e reset.
// ---------------------------------------------------------------------------

/// `mnyob99:10502d77` — `CButtonEdit::SetFValidate`: int a `+0x98`.
pub unsafe fn fn_10502d77(this: *mut u8, param_1: i32) {
    wr32(this, 0x98, param_1 as u32);
}

/// `mnyob99:105034f4` — `CButtonEdit::FDrawBorder`: int a `+0xb0`.
pub unsafe fn fn_105034f4(this: *const u8) -> i32 {
    rd32(this, 0xb0) as i32
}

/// `mnyob99:105034fb` — `CButtonEdit::SetFDeleteOnDestroy`: int a `+0xb4`.
pub unsafe fn fn_105034fb(this: *mut u8, param_1: i32) {
    wr32(this, 0xb4, param_1 as u32);
}

/// `mnyob99:10503508` — `CButtonEdit::CxDropButtonWidth`: int a `+0x8c`.
pub unsafe fn fn_10503508(this: *const u8) -> i32 {
    rd32(this, 0x8c) as i32
}

/// `mnyob99:1050350f` — `CButtonEdit::CxToggleButton`: word a `+0xbc`,
/// estesa a 32 bit senza segno.
pub unsafe fn fn_1050350f(this: *const u8) -> i32 {
    (this.add(0xbc) as *const u16).read_unaligned() as i32
}

/// `mnyob99:1054d2c1` — `CButtonEdit::Reset`: inizializza i campi da `+0x90`
/// a `+0xbc`, con due sentinelle `-1` a `+0xa8/+0xac`.
pub unsafe fn fn_1054d2c1(this: *mut u8) {
    wr32(this, 0xa8, 0xffff_ffff);
    wr32(this, 0xac, 0xffff_ffff);
    wr32(this, 0xa0, 0);
    wr32(this, 0xa4, 0);
    wr32(this, 0x94, 0);
    wr32(this, 0xb0, 0);
    wr32(this, 0xb4, 0);
    wr32(this, 0x98, 0);
    wr32(this, 0x9c, 0);
    wr32(this, 0x90, 0);
    (this.add(0xb8) as *mut u16).write_unaligned(0);
    (this.add(0xba) as *mut u16).write_unaligned(0);
    (this.add(0xbc) as *mut u16).write_unaligned(0);
}

// ---------------------------------------------------------------------------
// Lotto 1B-22 — CTrnContextMenu: parametri del menu contestuale.
// ---------------------------------------------------------------------------

/// `mnyob99:10502d50` — `CTrnContextMenu::SetReg`: handle `CReg*` a `+0x8c`.
pub unsafe fn fn_10502d50(this: *mut u8, param_1: u32) {
    wr32(this, 0x8c, param_1);
}

/// `mnyob99:10502d5d` — `CTrnContextMenu::OmitCommand`: int a `+0x90`.
pub unsafe fn fn_10502d5d(this: *mut u8, param_1: i32) {
    wr32(this, 0x90, param_1 as u32);
}

/// `mnyob99:10502d6a` — `CTrnContextMenu::OmitCommand2`: int a `+0x94`.
pub unsafe fn fn_10502d6a(this: *mut u8, param_1: i32) {
    wr32(this, 0x94, param_1 as u32);
}

/// `mnyob99:10502d84` — `CTrnContextMenu::SetCmtt`: enum a `+0x9c`.
pub unsafe fn fn_10502d84(this: *mut u8, param_1: i32) {
    wr32(this, 0x9c, param_1 as u32);
}

/// `mnyob99:10502d91` — `CTrnContextMenu::SetHwndNotifyOnGoto`: handle a
/// `+0xa4`.
pub unsafe fn fn_10502d91(this: *mut u8, param_1: u32) {
    wr32(this, 0xa4, param_1);
}

/// `mnyob99:1074be24` — `CTrnContextMenu::SetHreg`: handle a `+0x8c`, stesso
/// campo di `SetReg`.
pub unsafe fn fn_1074be24(this: *mut u8, param_1: u32) {
    wr32(this, 0x8c, param_1);
}

// ---------------------------------------------------------------------------
// Lotto 1B-22 — CBgtKey: chiave di budget e conversione intera.
// ---------------------------------------------------------------------------

/// `mnyob99:10504ed8` — `CBgtKey::SetBit`: enum a `+0`.
pub unsafe fn fn_10504ed8(this: *mut u8, param_1: i32) {
    wr32(this, 0, param_1 as u32);
}

/// `mnyob99:10506467` — `CBgtKey::SetFExact`: int a `+8`.
pub unsafe fn fn_10506467(this: *mut u8, param_1: i32) {
    wr32(this, 8, param_1 as u32);
}

/// `mnyob99:10506471` — `CBgtKey::operator=`: copia le tre dword e restituisce
/// `this`.
pub unsafe fn fn_10506471(this: *mut u8, param_1: *const u8) -> *mut u8 {
    wr32(this, 0, rd32(param_1, 0));
    wr32(this, 4, rd32(param_1, 4));
    wr32(this, 8, rd32(param_1, 8));
    this
}

/// `mnyob99:10506692` — `CBgtKey::BitGet`: enum a `+0`.
pub unsafe fn fn_10506692(this: *const u8) -> i32 {
    rd32(this, 0) as i32
}

/// `mnyob99:1053e270` — `CBgtKey::CBgtKey()`: `+4 = -1`, `+0 = -1`, `+8 = 1`.
pub unsafe fn fn_1053e270(this: *mut u8) {
    wr32(this, 4, 0xffff_ffff);
    wr32(this, 0, 0xffff_ffff);
    wr32(this, 8, 1);
}

/// `mnyob99:1053e281` — `CBgtKey::CBgtKey(long,int,enum)`: `+4`, `+8`, `+0`.
pub unsafe fn fn_1053e281(
    this: *mut u8,
    param_1: i32,
    param_2: i32,
    param_3: i32,
) {
    wr32(this, 4, param_1 as u32);
    wr32(this, 8, param_2 as u32);
    wr32(this, 0, param_3 as u32);
}

/// `mnyob99:1053e2be` — `CBgtKey::operator_int`: compone la chiave dai bit
/// 0..2 di `+0`, dal long a `+4` e dall'int a `+8`.
pub unsafe fn fn_1053e2be(this: *const u8) -> i32 {
    let head = (rd32(this, 8).wrapping_shl(3) | (rd32(this, 0) & 7)).wrapping_shl(0x1c);
    (head | (rd32(this, 4) & 0x0fff_ffff)) as i32
}

// ---------------------------------------------------------------------------
// Lotto 1B-22 — CNvcTemplates: indice corrente e logo.
// ---------------------------------------------------------------------------

/// `mnyob99:1066e716` — `CNvcTemplates::ItdCurGet`: int a `+0x254`.
pub unsafe fn fn_1066e716(this: *const u8) -> i32 {
    rd32(this, 0x254) as i32
}

/// `mnyob99:1066e71d` — `CNvcTemplates::CtdGet`: int a `+8`.
pub unsafe fn fn_1066e71d(this: *const u8) -> i32 {
    rd32(this, 8) as i32
}

/// `mnyob99:1066e721` — `CNvcTemplates::SetFLogo`: aggiorna `+0x138` e alza il
/// flag dirty a `+0x13c` solo se il valore cambia.
pub unsafe fn fn_1066e721(this: *mut u8, param_1: i32) {
    if param_1 != rd32(this, 0x138) as i32 {
        wr32(this, 0x138, param_1 as u32);
        wr32(this, 0x13c, 1);
    }
}

// ---------------------------------------------------------------------------
// Lotto 1B-22 — CReportDisplay: distacco del report.
// ---------------------------------------------------------------------------

/// `mnyob99:1050c1be` — `CReportDisplay::DetachReport`: azzera l'handle a
/// `+0x60`.
pub unsafe fn fn_1050c1be(this: *mut u8) {
    wr32(this, 0x60, 0);
}

// ---------------------------------------------------------------------------
// Lotto 1B-23 — CConcept: valore e predicati.
// ---------------------------------------------------------------------------

/// `mnyob99:10505be3` — `CConcept::operator==(CConcept&)`: confronta `+4`.
pub unsafe fn fn_10505be3(this: *const u8, param_1: *const u8) -> i32 {
    (rd32(this, 4) == rd32(param_1, 4)) as i32
}

/// `mnyob99:10505bf5` — `CConcept::operator==(CONCEPTVAL)`: confronta `+4`
/// con l'enum passato.
pub unsafe fn fn_10505bf5(this: *const u8, param_1: i32) -> i32 {
    (rd32(this, 4) as i32 == param_1) as i32
}

/// `mnyob99:10505c04` — `CConcept::operator!=(CConcept&)`: confronta `+4`.
pub unsafe fn fn_10505c04(this: *const u8, param_1: *const u8) -> i32 {
    (rd32(this, 4) != rd32(param_1, 4)) as i32
}

/// `mnyob99:10505c18` — `CConcept::operator!=(CONCEPTVAL)`: confronta `+4`
/// con l'enum passato.
pub unsafe fn fn_10505c18(this: *const u8, param_1: i32) -> i32 {
    (rd32(this, 4) as i32 != param_1) as i32
}

/// `mnyob99:10505c27` — `CConcept::operator CONCEPTVAL`: enum a `+4`.
pub unsafe fn fn_10505c27(this: *const u8) -> i32 {
    rd32(this, 4) as i32
}

/// `mnyob99:10505c2b` — `CConcept::FExp`: vero per `+4` in `0..0x30`.
pub unsafe fn fn_10505c2b(this: *const u8) -> i32 {
    let v = rd32(this, 4) as i32;
    (v > -1 && v < 0x31) as i32
}

/// `mnyob99:10505c3e` — `CConcept::FInc`: vero per `+4` in `0x8000..0x8018`.
pub unsafe fn fn_10505c3e(this: *const u8) -> i32 {
    let v = rd32(this, 4) as i32;
    (v > 0x7fff && v < 0x8019) as i32
}

/// `mnyob99:10505c56` — `CConcept::FValid`: valido nei due intervalli originali
/// `0..0x30` e `0x8000..0x8018`.
pub unsafe fn fn_10505c56(this: *const u8) -> i32 {
    let v = rd32(this, 4) as i32;
    let invalid = (v < 0 || 0x30 < v) && (v < 0x8000 || 0x8018 < v);
    (!invalid) as i32
}

// ---------------------------------------------------------------------------
// Lotto 1B-23 — CBgtData: importi e stato del budget.
// ---------------------------------------------------------------------------

/// `mnyob99:105064f8` — `CBgtData::AmtBillCustomGet`: `CAmt` a
/// `+0x98 + index*0x10` nel puntatore nascosto.
pub unsafe fn fn_105064f8(this: *const u8, out: *mut u8, param_2: i32) {
    let off = (param_2.wrapping_mul(0x10) as isize).wrapping_add(0x98);
    cp(out, this.offset(off), 12);
}

/// `mnyob99:10506522` — `CBgtData::PbillGetHead`: handle a `+0x90`.
pub unsafe fn fn_10506522(this: *const u8) -> u32 {
    rd32(this, 0x90)
}

/// `mnyob99:1053eadd` — `CBgtData::TotalBgtGet`: `CBgtTotal` incorporato a
/// `+0x50`.
pub unsafe fn fn_1053eadd(this: *const u8) -> *const u8 {
    this.add(0x50)
}

/// `mnyob99:1053eae1` — `CBgtData::AmtBgtOccasionalGet`: `CAmt` da `+0x60`.
pub unsafe fn fn_1053eae1(this: *const u8, out: *mut u8) {
    cp(out, this.add(0x60), 12);
}

/// `mnyob99:1053eb25` — `CBgtData::AmtBgtAnnualize`: `CAmt` da `+0x70`.
pub unsafe fn fn_1053eb25(this: *const u8, out: *mut u8) {
    cp(out, this.add(0x70), 12);
}

/// `mnyob99:105c3be2` — `CBgtData::AmtBgtMonthlyGet`: `CAmt` da `+0x50`.
pub unsafe fn fn_105c3be2(this: *const u8, out: *mut u8) {
    cp(out, this.add(0x50), 12);
}

/// `mnyob99:1074ab66` — `CBgtData::FBillsOnly`: vero se `+4` e' zero.
pub unsafe fn fn_1074ab66(this: *const u8) -> i32 {
    (rd32(this, 4) == 0) as i32
}

// ---------------------------------------------------------------------------
// Lotto 1B-23 — CMoneyMCListBox: opzioni di resa della lista.
// ---------------------------------------------------------------------------

/// `mnyob99:10502b45` — `CMoneyMCListBox::FPopupMode`: flag a `+0x78`.
pub unsafe fn fn_10502b45(this: *const u8) -> i32 {
    (rd32(this, 0x78) != 0) as i32
}

/// `mnyob99:10502b4e` — `CMoneyMCListBox::SetEmptyStringHinst`: istanza a
/// `+0x5c` e uint a `+0x58`.
pub unsafe fn fn_10502b4e(this: *mut u8, param_1: u32, param_2: u32) {
    wr32(this, 0x5c, param_1);
    wr32(this, 0x58, param_2);
}

/// `mnyob99:10502b5f` — `CMoneyMCListBox::SetColorScheme`: int a `+0x64`.
pub unsafe fn fn_10502b5f(this: *mut u8, param_1: i32) {
    wr32(this, 0x64, param_1 as u32);
}

/// `mnyob99:10502b69` — `CMoneyMCListBox::CltClickedGet`: enum a `+0x7c`.
pub unsafe fn fn_10502b69(this: *const u8) -> i32 {
    rd32(this, 0x7c) as i32
}

/// `mnyob99:10503d91` — `CMoneyMCListBox::SetEmptyString`: uint a `+0x58`.
pub unsafe fn fn_10503d91(this: *mut u8, param_1: u32) {
    wr32(this, 0x58, param_1);
}

/// `mnyob99:10506df5` — `CMoneyMCListBox::SetBanding`: int a `+0x68`.
pub unsafe fn fn_10506df5(this: *mut u8, param_1: i32) {
    wr32(this, 0x68, param_1 as u32);
}

/// `mnyob99:105f5533` — `CMoneyMCListBox::UpdateCache`: int a `+0x54`.
pub unsafe fn fn_105f5533(this: *mut u8, param_1: i32) {
    wr32(this, 0x54, param_1 as u32);
}

// ---------------------------------------------------------------------------
// Lotto 1B-23 — CRateEdit: flag e precisione del tasso.
// ---------------------------------------------------------------------------

/// `mnyob99:10503d41` — `CRateEdit::SetFValidate`: int a `+0x40`.
pub unsafe fn fn_10503d41(this: *mut u8, param_1: i32) {
    wr32(this, 0x40, param_1 as u32);
}

/// `mnyob99:10503d55` — `CRateEdit::SetRateMin`: double a `+0x68`.
pub unsafe fn fn_10503d55(this: *mut u8, param_1: f64) {
    wrf64(this, 0x68, param_1);
}

/// `mnyob99:10503d5f` — `CRateEdit::SetFormatFlags`: int a `+0x70`.
pub unsafe fn fn_10503d5f(this: *mut u8, param_1: i32) {
    wr32(this, 0x70, param_1 as u32);
}

/// `mnyob99:10503d69` — `CRateEdit::SetCchDecMax`: int a `+0x74`.
pub unsafe fn fn_10503d69(this: *mut u8, param_1: i32) {
    wr32(this, 0x74, param_1 as u32);
}

/// `mnyob99:10503d73` — `CRateEdit::SetCchDecMin`: int a `+0x78`.
pub unsafe fn fn_10503d73(this: *mut u8, param_1: i32) {
    wr32(this, 0x78, param_1 as u32);
}

// ---------------------------------------------------------------------------
// Lotto 1B-23 — CRecon: ultimo errore e rettangolo.
// ---------------------------------------------------------------------------

/// `mnyob99:10504c1f` — `CRecon::SetLastError`: long a `+0x4c` e int a `+0x50`.
pub unsafe fn fn_10504c1f(this: *mut u8, param_1: i32, param_2: i32) {
    wr32(this, 0x4c, param_1 as u32);
    wr32(this, 0x50, param_2 as u32);
}

/// `mnyob99:10684bdf` — `CRecon::GetLastError`: copia `+0x4c/+0x50` nei due
/// puntatori forniti dal chiamante, solo se entrambi sono non nulli.
pub unsafe fn fn_10684bdf(this: *const u8, param_1: *mut i32, param_2: *mut i32) {
    if !param_1.is_null() && !param_2.is_null() {
        *param_1 = rd32(this, 0x4c) as i32;
        *param_2 = rd32(this, 0x50) as i32;
    }
}

/// `mnyob99:1068bb2c` — `CRecon::FRectSet`: vero se `+0x10` e almeno uno dei
/// quattro long `+0..+0xc` non e' `-1`.
pub unsafe fn fn_1068bb2c(this: *const u8) -> i32 {
    let has_rect = rd32(this, 0x10) != 0
        && (rd32(this, 0) != 0xffff_ffff
            || rd32(this, 4) != 0xffff_ffff
            || rd32(this, 8) != 0xffff_ffff
            || rd32(this, 0xc) != 0xffff_ffff);
    has_rect as i32
}

// ---------------------------------------------------------------------------
// Lotto 1B-24 — CMoneyDuelCat: stato delle categorie.
// ---------------------------------------------------------------------------

/// `mnyob99:10504041` — `CMoneyDuelCat::FInited`: vero se `+0x10` non e' `-1`.
pub unsafe fn fn_10504041(this: *const u8) -> i32 {
    (rd32(this, 0x10) != 0xffff_ffff) as i32
}

/// `mnyob99:1050404b` — `CMoneyDuelCat::SetTxnInfo`: due int a `+0x3c/+0x40`.
pub unsafe fn fn_1050404b(this: *mut u8, param_1: i32, param_2: i32) {
    wr32(this, 0x3c, param_1 as u32);
    wr32(this, 0x40, param_2 as u32);
}

/// `mnyob99:1050405c` — `CMoneyDuelCat::ClearSubcatInvalid`: azzera `+0x1bb0`.
pub unsafe fn fn_1050405c(this: *mut u8) {
    wr32(this, 0x1bb0, 0);
}

/// `mnyob99:10504064` — `CMoneyDuelCat::FSubcatInvalid`: int a `+0x1bb0`.
pub unsafe fn fn_10504064(this: *const u8) -> i32 {
    rd32(this, 0x1bb0) as i32
}

/// `mnyob99:10504079` — `CMoneyDuelCat::FSingleCatMode`: int a `+0x1ba0`.
pub unsafe fn fn_10504079(this: *const u8) -> i32 {
    rd32(this, 0x1ba0) as i32
}

/// `mnyob99:10504080` — `CMoneyDuelCat::FIncBeforeExp`: int a `+0x1bac`.
pub unsafe fn fn_10504080(this: *const u8) -> i32 {
    rd32(this, 0x1bac) as i32
}

/// `mnyob99:1059491d` — `CMoneyDuelCat::PcomboMainGet`: handle a `+0x44`.
pub unsafe fn fn_1059491d(this: *const u8) -> u32 {
    rd32(this, 0x44)
}

// ---------------------------------------------------------------------------
// Lotto 1B-24 — CSizer: colonne, colori e margini.
// ---------------------------------------------------------------------------

/// `mnyob99:10501352` — `CSizer::CColumns`: int a `+0x44`.
pub unsafe fn fn_10501352(this: *const u8) -> i32 {
    rd32(this, 0x44) as i32
}

/// `mnyob99:105055ec` — `CSizer::SetColorScheme`: short a `+0x104`.
pub unsafe fn fn_105055ec(this: *mut u8, param_1: i16) {
    (this.add(0x104) as *mut u16).write_unaligned(param_1 as u16);
}

/// `mnyob99:105055fb` — `CSizer::ColorSchemeGet`: short a `+0x104`.
pub unsafe fn fn_105055fb(this: *const u8) -> i16 {
    (this.add(0x104) as *const u16).read_unaligned() as i16
}

/// `mnyob99:10713c38` — `CSizer::GetColumnCxs`: copia `param_1` dword da
/// `+0x78` nell'array del chiamante.
pub unsafe fn fn_10713c38(this: *const u8, param_1: i32, param_2: *mut i32) {
    if param_1 > 0 {
        let mut src = this.add(0x78);
        let mut dst = param_2;
        let mut left = param_1;
        loop {
            *dst = (src as *const i32).read_unaligned();
            src = src.add(4);
            dst = dst.add(1);
            left -= 1;
            if left == 0 {
                break;
            }
        }
    }
}

/// `mnyob99:10713c5c` — `CSizer::GetColumnPcts`: copia le percentuali da
/// `+0x50` per `CColumns` (`+0x44`); il primo parametro e' ignorato dal corpo.
pub unsafe fn fn_10713c5c(this: *const u8, _param_1: i32, param_2: *mut i32) {
    let mut i = 0;
    if rd32(this, 0x44) as i32 > 0 {
        let mut src = this.add(0x50);
        let mut dst = param_2;
        loop {
            i += 1;
            *dst = (src as *const i32).read_unaligned();
            src = src.add(4);
            dst = dst.add(1);
            if i >= rd32(this, 0x44) as i32 {
                break;
            }
        }
    }
}

/// `mnyob99:107141b5` — `CSizer::XMargin`: margine fra la colonna `param_1` e
/// il bordo sinistro (`param_2 == 0`) o destro, limitato a 3.
pub unsafe fn fn_107141b5(this: *const u8, param_1: i32, param_2: i32) -> i32 {
    let idx = param_1.wrapping_mul(4);
    let mut value = rd32(this, idx.wrapping_add(0x78) as usize) as i32;
    if param_2 == 0 {
        let other = if param_1 == rd32(this, 0x44) as i32 - 2 {
            rd32(this, 0xf4) as i32
        } else {
            rd32(this, idx.wrapping_add(0x7c) as usize) as i32
        };
        value = other - value;
    } else {
        let other = if param_1 == 0 {
            value.wrapping_neg()
        } else {
            rd32(this, idx.wrapping_add(0x74) as usize) as i32
        };
        value -= other;
    }
    value /= 2;
    if value > 2 {
        value = 3;
    }
    value
}

/// `mnyob99:10714537` — `CSizer::FCaptured`: vero se `+0x100` non e' `-1`.
pub unsafe fn fn_10714537(this: *const u8) -> i32 {
    (rd32(this, 0x100) != 0xffff_ffff) as i32
}

// ---------------------------------------------------------------------------
// Lotto 1B-24 — CListBoxCategory: categoria selezionata.
// ---------------------------------------------------------------------------

/// `mnyob99:10503e84` — `CListBoxCategory::SetCtid`: enum a `+0x1bc`.
pub unsafe fn fn_10503e84(this: *mut u8, param_1: i32) {
    wr32(this, 0x1bc, param_1 as u32);
}

/// `mnyob99:10503e91` — `CListBoxCategory::CtidGet`: enum a `+0x1bc`.
pub unsafe fn fn_10503e91(this: *const u8) -> i32 {
    rd32(this, 0x1bc) as i32
}

/// `mnyob99:105f9021` — `CListBoxCategory::SetSelectableUncat`: int a `+0x1b4`.
pub unsafe fn fn_105f9021(this: *mut u8, param_1: i32) {
    wr32(this, 0x1b4, param_1 as u32);
}

/// `mnyob99:105f902e` — `CListBoxCategory::SetSingleCatMode`: int a `+0x1b8`.
pub unsafe fn fn_105f902e(this: *mut u8, param_1: i32) {
    wr32(this, 0x1b8, param_1 as u32);
}

/// `mnyob99:105fa415` — `CListBoxCategory::OnRelease`: categoria a `-1` in
/// `+0x1bc`.
pub unsafe fn fn_105fa415(this: *mut u8) {
    wr32(this, 0x1bc, 0xffff_ffff);
}

// ---------------------------------------------------------------------------
// Lotto 1B-24 — CComboBoxCat: categoria e limite di testo.
// ---------------------------------------------------------------------------

/// `mnyob99:10503ed0` — `CComboBoxCat::SetCtid`: enum a `+0x914`.
pub unsafe fn fn_10503ed0(this: *mut u8, param_1: i32) {
    wr32(this, 0x914, param_1 as u32);
}

/// `mnyob99:10503edd` — `CComboBoxCat::CtidGet`: enum a `+0x914`.
pub unsafe fn fn_10503edd(this: *const u8) -> i32 {
    rd32(this, 0x914) as i32
}

/// `mnyob99:10503ee4` — `CComboBoxCat::FSubCatSingleCat`: int a `+0x91c`.
pub unsafe fn fn_10503ee4(this: *const u8) -> i32 {
    rd32(this, 0x91c) as i32
}

/// `mnyob99:105042c8` — `CComboBoxCat::CatListGet`: `CListBoxCategory`
/// incorporata a `+0x758`.
pub unsafe fn fn_105042c8(this: *const u8) -> *const u8 {
    this.add(0x758)
}

/// `mnyob99:1056b1a3` — `CComboBoxCat::CchTextLimit`: `0x43` se `+0x918` e
/// `+0x91c` sono entrambi non nulli, altrimenti `0x20`.
pub unsafe fn fn_1056b1a3(this: *const u8) -> i32 {
    if rd32(this, 0x918) != 0 && rd32(this, 0x91c) != 0 {
        0x43
    } else {
        0x20
    }
}

// --------------------------------------------------------------------------
// Lotto 1B-24 — CDateEdit: date e flag di modifica.
// --------------------------------------------------------------------------

/// `mnyob99:1050318f` — `CDateEdit::SetDefDate`: enum a `+0xdc`.
pub unsafe fn fn_1050318f(this: *mut u8, param_1: i32) {
    wr32(this, 0xdc, param_1 as u32);
}

/// `mnyob99:10505988` — `CDateEdit::SetFBarn`: int a `+0xc4`.
pub unsafe fn fn_10505988(this: *mut u8, param_1: i32) {
    wr32(this, 0xc4, param_1 as u32);
}

/// `mnyob99:10505995` — `CDateEdit::SetFUpdateOnGet`: int a `+0xe0`.
pub unsafe fn fn_10505995(this: *mut u8, param_1: i32) {
    wr32(this, 0xe0, param_1 as u32);
}

// --------------------------------------------------------------------------
// Lotto 1B-24 — CPlace: stato del dialogo.
// --------------------------------------------------------------------------

/// `mnyob99:1050319c` — `CPlace::FCritical`: int a `+0xdc`.
pub unsafe fn fn_1050319c(this: *const u8) -> i32 {
    rd32(this, 0xdc) as i32
}

/// `mnyob99:105031a3` — `CPlace::SetQuitting`: imposta `+0x11c` a 1.
pub unsafe fn fn_105031a3(this: *mut u8) {
    wr32(this, 0x11c, 1);
}

/// `mnyob99:105031bc` — `CPlace::FDialogInitialized`: vero se l'oggetto e i
/// campi `+0x20` e `+0x104` sono non nulli.
pub unsafe fn fn_105031bc(this: *const u8) -> i32 {
    (!this.is_null() && rd32(this, 0x20) != 0 && rd32(this, 0x104) != 0) as i32
}

// ---------------------------------------------------------------------------
// Lotto 1B-25 — CGenData: identificatori e date.
// ---------------------------------------------------------------------------

/// `mnyob99:105084bf` — `CGenData::SetPriElid`: long a `+0xa090`.
pub unsafe fn fn_105084bf(this: *mut u8, param_1: i32) {
    wr32(this, 0xa090, param_1 as u32);
}

/// `mnyob99:105084cc` — `CGenData::SetSecElid`: long a `+0xa094`.
pub unsafe fn fn_105084cc(this: *mut u8, param_1: i32) {
    wr32(this, 0xa094, param_1 as u32);
}

/// `mnyob99:105084d9` — `CGenData::SetStartDate`: short a `+4`.
pub unsafe fn fn_105084d9(this: *mut u8, param_1: i16) {
    (this.add(4) as *mut u16).write_unaligned(param_1 as u16);
}

/// `mnyob99:105084e5` — `CGenData::SetEndDate`: short a `+6`.
pub unsafe fn fn_105084e5(this: *mut u8, param_1: i16) {
    (this.add(6) as *mut u16).write_unaligned(param_1 as u16);
}

/// `mnyob99:1050850f` — `CGenData::GetXB`: elemento `param_1` a
/// `+0x10 + index*0x88`.
pub unsafe fn fn_1050850f(this: *const u8, param_1: i32) -> *const u8 {
    let off = (param_1.wrapping_mul(0x88).wrapping_add(0x10)) as isize;
    this.offset(off)
}

// ---------------------------------------------------------------------------
// Lotto 1B-25 — CForecastSavPlan: importo base e stato.
// ---------------------------------------------------------------------------

/// `mnyob99:10506630` — `CForecastSavPlan::SetAmtBase`: copia i tre dword di
/// `CAmt` in `+0..+8`.
pub unsafe fn fn_10506630(this: *mut u8, param_1: *const u8) {
    cp(this, param_1, 12);
}

/// `mnyob99:10506647` — `CForecastSavPlan::AmtBaseGet`: copia i tre dword di
/// `+0..+8` nel `CAmt` restituito per stack.
pub unsafe fn fn_10506647(this: *const u8, out: *mut u8) {
    cp(out, this, 12);
}

/// `mnyob99:1050665e` — `CForecastSavPlan::SetFPercent`: normalizza a 0/1 a
/// `+0x10`.
pub unsafe fn fn_1050665e(this: *mut u8, param_1: i32) {
    wr32(this, 0x10, (param_1 != 0) as u32);
}

/// `mnyob99:1050666d` — `CForecastSavPlan` copy constructor: copia
/// `+0..+8` e `+0x10/+0x14`.
pub unsafe fn fn_1050666d(this: *mut u8, param_1: *const u8) {
    cp(this, param_1, 12);
    cp(this.add(0x10), param_1.add(0x10), 8);
}

/// `mnyob99:105a9e98` — `CForecastSavPlan::Init`: salva `CInflation*` a
/// `+0x14`.
pub unsafe fn fn_105a9e98(this: *mut u8, param_1: *const u8) {
    wr32(this, 0x14, param_1 as u32);
}

// ---------------------------------------------------------------------------
// Lotto 1B-25 — CMiniReportAB: opzioni della mini-report.
// ---------------------------------------------------------------------------

/// `mnyob99:105061eb` — `CMiniReportAB::SetPopupMode`: int a `+0x650`.
pub unsafe fn fn_105061eb(this: *mut u8, param_1: i32) {
    wr32(this, 0x650, param_1 as u32);
}

/// `mnyob99:10506205` — `CMiniReportAB::SetBanding`: int a `+0x658`.
pub unsafe fn fn_10506205(this: *mut u8, param_1: i32) {
    wr32(this, 0x658, param_1 as u32);
}

/// `mnyob99:10506212` — `CMiniReportAB::SetHorizontalLines`: int a `+0x65c`.
pub unsafe fn fn_10506212(this: *mut u8, param_1: i32) {
    wr32(this, 0x65c, param_1 as u32);
}

/// `mnyob99:1050621f` — `CMiniReportAB::SetNoEdit`: int a `+0x654`.
pub unsafe fn fn_1050621f(this: *mut u8, param_1: i32) {
    wr32(this, 0x654, param_1 as u32);
}

/// `mnyob99:1050622c` — `CMiniReportAB::SetTopColorScheme`: int a `+0x660`.
pub unsafe fn fn_1050622c(this: *mut u8, param_1: i32) {
    wr32(this, 0x660, param_1 as u32);
}

// ---------------------------------------------------------------------------
// Lotto 1B-25 — CInflation: tassi e inflattore.
// ---------------------------------------------------------------------------

/// `mnyob99:105066b6` — `CInflation::DRateGet`: double a `+0`.
pub unsafe fn fn_105066b6(this: *const u8) -> f64 {
    rdf64(this, 0)
}

/// `mnyob99:105066b9` — `CInflation::DInflatorCurGet`: double a `+0x10`.
pub unsafe fn fn_105066b9(this: *const u8) -> f64 {
    rdf64(this, 0x10)
}

/// `mnyob99:10506771` — `CInflation::DRateMonthGet`: double a `+8`.
pub unsafe fn fn_10506771(this: *const u8) -> f64 {
    rdf64(this, 8)
}

// ---------------------------------------------------------------------------
// Lotto 1B-25 — CAmtBillCustom: conteggio e importi.
// ---------------------------------------------------------------------------

/// `mnyob99:10506435` — `CAmtBillCustom::CountOf`: costante `0xc`.
pub unsafe fn fn_10506435(_this: *const u8) -> i32 {
    0xc
}

/// `mnyob99:1050644a` — `CAmtBillCustom::AmtGet`: `CAmt` a `index*0x10`.
pub unsafe fn fn_1050644a(this: *const u8, param_1: i32) -> *const u8 {
    this.offset(param_1.wrapping_mul(0x10) as isize)
}

/// `mnyob99:10506456` — `CAmtBillCustom::AmtFudgeGet`: `CAmt` a `+0xc0`.
pub unsafe fn fn_10506456(this: *const u8) -> *const u8 {
    this.add(0xc0)
}

// ---------------------------------------------------------------------------
// Lotto 1B-25 — CComboBoxAcctDC: conto principale.
// ---------------------------------------------------------------------------

/// `mnyob99:10594f33` — `CComboBoxAcctDC::ClearCiidMain`: `-1` a `+0x90c`.
pub unsafe fn fn_10594f33(this: *mut u8) {
    wr32(this, 0x90c, 0xffff_ffff);
}

/// `mnyob99:10594f3b` — `CComboBoxAcctDC::SetCiidMain`: int a `+0x90c`.
pub unsafe fn fn_10594f3b(this: *mut u8, param_1: i32) {
    wr32(this, 0x90c, param_1 as u32);
}

/// `mnyob99:10594f48` — `CComboBoxAcctDC::CiidMainGet`: int a `+0x90c`.
pub unsafe fn fn_10594f48(this: *const u8) -> i32 {
    rd32(this, 0x90c) as i32
}

// ---------------------------------------------------------------------------
// Lotto 1B-25 — CComboBoxTaxYear: anno fiscale.
// ---------------------------------------------------------------------------

/// `mnyob99:1050332a` — `CComboBoxTaxYear::DyrGet`: double a `+0x620`.
pub unsafe fn fn_1050332a(this: *const u8) -> f64 {
    rdf64(this, 0x620)
}

/// `mnyob99:10503331` — `CComboBoxTaxYear::SetDyr`: double a `+0x620`.
pub unsafe fn fn_10503331(this: *mut u8, param_1: f64) {
    wrf64(this, 0x620, param_1);
}

// ---------------------------------------------------------------------------
// Lotto 1B-25 — CListBoxTaxYear: anno fiscale.
// ---------------------------------------------------------------------------

/// `mnyob99:105032c8` — `CListBoxTaxYear::DyrGet`: double a `+0x190`.
pub unsafe fn fn_105032c8(this: *const u8) -> f64 {
    rdf64(this, 0x190)
}

/// `mnyob99:105032cf` — `CListBoxTaxYear::SetDyr`: double a `+0x190`.
pub unsafe fn fn_105032cf(this: *mut u8, param_1: f64) {
    wrf64(this, 0x190, param_1);
}

// ---------------------------------------------------------------------------
// Lotto 1B-25 — CComboBoxAcct: stato del conto.
// ---------------------------------------------------------------------------

/// `mnyob99:10504886` — `CComboBoxAcct::AstGet`: enum a `+0x908`.
pub unsafe fn fn_10504886(this: *const u8) -> i32 {
    rd32(this, 0x908) as i32
}

/// `mnyob99:10514818` — `CComboBoxAcct::SetAst`: enum a `+0x908`.
pub unsafe fn fn_10514818(this: *mut u8, param_1: i32) {
    wr32(this, 0x908, param_1 as u32);
}

// ---------------------------------------------------------------------------
// Lotto 1B-26 — CMoneyBaseComboBox: modalita' di registrazione.
// ---------------------------------------------------------------------------

/// `mnyob99:10502c1f` — `CMoneyBaseComboBox::FHandleChar`: azzera l'out e
/// restituisce 0.
pub unsafe fn fn_10502c1f(
    _this: *mut u8,
    _param_1: *mut u8,
    _param_2: u32,
    param_3: *mut i32,
) -> i32 {
    *param_3 = 0;
    0
}

/// `mnyob99:10502c2b` — `CMoneyBaseComboBox::Arg1Get`: costante `-1`.
pub unsafe fn fn_10502c2b(_this: *const u8) -> i32 {
    -1
}

/// `mnyob99:10502c2f` — `CMoneyBaseComboBox::SetRegisterMode`: modo a
/// `+0x2f4` e flag normalizzato a `+0x2f8`.
pub unsafe fn fn_10502c2f(this: *mut u8, param_1: i32, param_2: i32) {
    wr32(this, 0x2f4, param_1 as u32);
    let flag = if param_1 == 0 || param_2 != 0 { 1 } else { 0 };
    wr32(this, 0x2f8, flag);
}

/// `mnyob99:10502c54` — `CMoneyBaseComboBox::FRegisterMode`: int a `+0x2f4`.
pub unsafe fn fn_10502c54(this: *const u8) -> i32 {
    rd32(this, 0x2f4) as i32
}

/// `mnyob99:105031da` — `CMoneyBaseComboBox::FSetCaretCustom`: costante 0.
pub unsafe fn fn_105031da(_this: *const u8, _param_1: i32, _param_2: i32) -> i32 {
    0
}

// ---------------------------------------------------------------------------
// Lotto 1B-26 — CWndReport: stato del report.
// ---------------------------------------------------------------------------

/// `mnyob99:1050c32c` — `CWndReport::PrpdGet`: struttura `RPD` a `+0xa4`.
pub unsafe fn fn_1050c32c(this: *const u8) -> *const u8 {
    this.add(0xa4)
}

/// `mnyob99:1050c333` — `CWndReport::SetUninitialized`: azzera `+0x15c`.
pub unsafe fn fn_1050c333(this: *mut u8) {
    wr32(this, 0x15c, 0);
}

/// `mnyob99:1050c33b` — `CWndReport::DtPrintGet`: costante short 1.
pub unsafe fn fn_1050c33b(_this: *const u8) -> i16 {
    1
}

/// `mnyob99:1070bdc6` — `CWndReport::PreDrillTitleUpdate`: azzera `+0x168`.
pub unsafe fn fn_1070bdc6(this: *mut u8) {
    wr32(this, 0x168, 0);
}

/// `mnyob99:1070bdce` — `CWndReport::PostDrillTitleUpdate`: imposta `+0x168`
/// a 1.
pub unsafe fn fn_1070bdce(this: *mut u8) {
    wr32(this, 0x168, 1);
}

// ---------------------------------------------------------------------------
// Lotto 1B-26 — CDebtAcctDlg: modalita' del dialogo debito.
// ---------------------------------------------------------------------------

/// `mnyob99:10505a67` — `CDebtAcctDlg::SetFDebtPlan`: int a `+0xfc`.
pub unsafe fn fn_10505a67(this: *mut u8, param_1: i32) {
    wr32(this, 0xfc, param_1 as u32);
}

/// `mnyob99:10505a74` — `CDebtAcctDlg::SetFErrorMode`: int a `+0x104`.
pub unsafe fn fn_10505a74(this: *mut u8, param_1: i32) {
    wr32(this, 0x104, param_1 as u32);
}

/// `mnyob99:105077d6` — `CDebtAcctDlg::FPayBillsGet`: int a `+0x100`.
pub unsafe fn fn_105077d6(this: *const u8) -> i32 {
    rd32(this, 0x100) as i32
}

// ---------------------------------------------------------------------------
// Lotto 1B-26 — CReconStmtTrn: delta e copia dello stato.
// ---------------------------------------------------------------------------

/// `mnyob99:10504e93` — `CReconStmtTrn` costruttore: azzera i campi da `0` a
/// `0x1c`, incluso il delta `double` a `+0x10`.
pub unsafe fn fn_10504e93(this: *mut u8) {
    wr32(this, 0x10, 0);
    wr32(this, 0x14, 0);
    wr32(this, 0, 0);
    wr32(this, 4, 0);
    wr32(this, 8, 0);
    wr32(this, 0x18, 0);
    wr32(this, 0x1c, 0);
}

/// `mnyob99:10504ee1` — `CReconStmtTrn::SetDelta`: double a `+0x10`.
pub unsafe fn fn_10504ee1(this: *mut u8, param_1: f64) {
    wrf64(this, 0x10, param_1);
}

/// `mnyob99:10504eeb` — `CReconStmtTrn::operator=`: copia gli 8 dword da
/// `0` a `0x1c`.
pub unsafe fn fn_10504eeb(this: *mut u8, param_1: *const u8) -> *mut u8 {
    cp(this, param_1, 0x20);
    this
}

// ---------------------------------------------------------------------------
// Lotto 1B-26 — CSpendingThermometers: dimensioni e inizializzazione.
// ---------------------------------------------------------------------------

/// `mnyob99:10506695` — `CSpendingThermometers::CThermometers`: int a `+8`.
pub unsafe fn fn_10506695(this: *const u8) -> i32 {
    rd32(this, 8) as i32
}

/// `mnyob99:10508086` — `CSpendingThermometers::CYHeightGet`: int a `+0x168`.
pub unsafe fn fn_10508086(this: *const u8) -> i32 {
    rd32(this, 0x168) as i32
}

/// `mnyob99:1050c325` — `CSpendingThermometers::CXWidthGet`: int a `+0x15c`.
pub unsafe fn fn_1050c325(this: *const u8) -> i32 {
    rd32(this, 0x15c) as i32
}

/// `mnyob99:10531db4` — `CSpendingThermometers::Init`: azzera lo stato e
/// salva l'HWND a `+4`.
pub unsafe fn fn_10531db4(this: *mut u8, param_1: *const u8) {
    wr32(this, 0, 0);
    wr32(this, 4, param_1 as u32);
    wr32(this, 8, 0);
    wr32(this, 0xc, 0);
    wr32(this, 0x10, 0);
    wr32(this, 0x168, 0);
    wr32(this, 0x14, 0);
}

// ---------------------------------------------------------------------------
// Lotto 1B-26 — CChartOTDSect: parametri del grafico OTD.
// ---------------------------------------------------------------------------

/// `mnyob99:105cd7d5` — `CChartOTDSect::IDDGet`: costante `0x177b`.
pub unsafe fn fn_105cd7d5(_this: *const u8) -> i32 {
    0x177b
}

/// `mnyob99:105cd864` — `CChartOTDSect::SetCOTDParams`: cinque campi a
/// `+0x100..+0x110`.
pub unsafe fn fn_105cd864(
    this: *mut u8,
    param_1: *const u8,
    param_2: *const u8,
    param_3: i32,
    param_4: *const u32,
    param_5: u32,
) {
    wr32(this, 0x100, param_1 as u32);
    wr32(this, 0x104, param_2 as u32);
    wr32(this, 0x108, param_3 as u32);
    wr32(this, 0x10c, param_4 as u32);
    wr32(this, 0x110, param_5);
}

/// `mnyob99:105ce049` — `CChartOTDSect::OnCadReportZoom`: azzera `+0xf8` e
/// restituisce 0.
pub unsafe fn fn_105ce049(this: *mut u8, _param_1: u32, _param_2: i32) -> i32 {
    wr32(this, 0xf8, 0);
    0
}

// ---------------------------------------------------------------------------
// Lotto 1B-26 — CHeadlineSect: cache della sezione headline.
// ---------------------------------------------------------------------------

/// `mnyob99:105ccb0e` — `CHeadlineSect::IDDGet`: costante `0x177a`.
pub unsafe fn fn_105ccb0e(_this: *const u8) -> i32 {
    0x177a
}

/// `mnyob99:105ccb14` — `CHeadlineSect::SetCachedParams`: quattro campi a
/// `+0xf8..+0x104`.
pub unsafe fn fn_105ccb14(
    this: *mut u8,
    param_1: *const u8,
    param_2: *const u8,
    param_3: *const u8,
    param_4: u32,
) {
    wr32(this, 0xf8, param_1 as u32);
    wr32(this, 0xfc, param_2 as u32);
    wr32(this, 0x100, param_3 as u32);
    wr32(this, 0x104, param_4);
}

// ---------------------------------------------------------------------------
// Lotto 1B-26 — CListBoxSec: simboli e maschera.
// ---------------------------------------------------------------------------

/// `mnyob99:10504659` — `CListBoxSec::AddSymbol`: imposta `+0x1cc` a 1.
pub unsafe fn fn_10504659(this: *mut u8) {
    wr32(this, 0x1cc, 1);
}

/// `mnyob99:10504664` — `CListBoxSec::GrfMaskRegister`: costante
/// `0xfffefff7`.
pub unsafe fn fn_10504664(_this: *const u8) -> u32 {
    0xfffe_fff7
}

// ---------------------------------------------------------------------------
// Lotto 1B-26 — CMoneyComboBox: lista e ghost data.
// ---------------------------------------------------------------------------

/// `mnyob99:10502cb2` — `CMoneyComboBox::PlistboxGet`: lista incorporata a
/// `+0x2fc`.
pub unsafe fn fn_10502cb2(this: *const u8) -> *const u8 {
    this.add(0x2fc)
}

/// `mnyob99:10502cc6` — `CMoneyComboBox::PrgcidGhostGet`: handle a `+0x48c`.
pub unsafe fn fn_10502cc6(this: *const u8) -> u32 {
    rd32(this, 0x48c)
}

/// `mnyob99:10569145` — `CMoneyComboBox::AddGhostData`: salva l'handle a
/// `+0x48c`.
pub unsafe fn fn_10569145(this: *mut u8, param_1: *const u8) {
    wr32(this, 0x48c, param_1 as u32);
}

// ---------------------------------------------------------------------------
// Lotto 1B-27 — CComboBoxPerson: limiti e ghost text.
// ---------------------------------------------------------------------------

/// `mnyob99:10504477` — `CComboBoxPerson::CchTextLimit`: costante `0x20`.
pub unsafe fn fn_10504477(_this: *const u8) -> i32 {
    0x20
}

/// `mnyob99:1056af04` — `CComboBoxPerson::FInit`: costante 0.
pub unsafe fn fn_1056af04(
    _this: *mut u8,
    _param_1: *const u8,
    _param_2: u32,
    _param_3: i32,
    _param_4: i32,
) -> i32 {
    0
}

/// `mnyob99:1058d568` — `CComboBoxPerson::GetGhostText`: puntatore nullo.
pub unsafe fn fn_1058d568(_this: *const u8, _param_1: i32, _param_2: i32) -> *const u8 {
    std::ptr::null()
}

// ---------------------------------------------------------------------------
// Lotto 1B-27 — CAmountEdit: dimensioni e bitmap.
// ---------------------------------------------------------------------------

/// `mnyob99:105035fd` — `CAmountEdit::CchWidthMin`: costante 3.
pub unsafe fn fn_105035fd(_this: *const u8) -> u32 {
    3
}

/// `mnyob99:10534d6d` — `CAmountEdit::IdBitmapGet`: costante `0x1411`.
pub unsafe fn fn_10534d6d(_this: *const u8) -> u32 {
    0x1411
}

// ---------------------------------------------------------------------------
// Lotto 1B-27 — CReportDisplay: personalizzazione e stampa.
// ---------------------------------------------------------------------------

/// `mnyob99:1050c1c3` — `CReportDisplay::Customize`: corpo vuoto.
pub unsafe fn fn_1050c1c3(_this: *mut u8, _param_1: i32) {}

/// `mnyob99:1050c1c6` — `CReportDisplay::DtPrintGet`: short `-1`.
pub unsafe fn fn_1050c1c6(_this: *const u8) -> i16 {
    -1
}

// ---------------------------------------------------------------------------
// Lotto 1B-27 — CWndChart: stampa e lato destro del vettore.
// ---------------------------------------------------------------------------

/// `mnyob99:1050c2c7` — `CWndChart::DtPrintGet`: short 2.
pub unsafe fn fn_1050c2c7(_this: *const u8) -> i16 {
    2
}

/// `mnyob99:10563c68` — `CWndChart::FIsPtRightVector`: confronto tra il punto
/// e la retta con pendenza `param_2/param_3`; il ramo `param_3 == 0` usa il
/// packed `POINT` come intero a 64 bit.
pub unsafe fn fn_10563c68(
    _this: *const u8,
    param_1_x: i32,
    param_1_y: i32,
    param_2: i32,
    param_3: i32,
) -> i32 {
    if param_3 == 0 {
        if param_2 < 1 {
            return (0 < param_1_y) as i32;
        }
        let packed = ((param_1_x as u32 as u64) | ((param_1_y as u32 as u64) << 32)) as i64;
        return (packed < 0) as i32;
    }
    let slope = (param_2 as f64 / param_3 as f64) * param_1_y as f64;
    if param_3 < 1 {
        (slope > param_1_x as f64) as i32
    } else {
        (param_1_x as f64 > slope) as i32
    }
}

// ---------------------------------------------------------------------------
// Lotto 1B-27 — CMoneyListBox: dati custom e flag di disegno.
// ---------------------------------------------------------------------------

/// `mnyob99:10502b88` — `CMoneyListBox::PrgcidGet`: handle a `+0x188`.
pub unsafe fn fn_10502b88(this: *const u8) -> u32 {
    rd32(this, 0x188)
}

/// `mnyob99:105f596a` — `CMoneyListBox::FSelectable`: bit 31 del campo a
/// `param_1 + 0x2c`, negato.
pub unsafe fn fn_105f596a(_this: *const u8, param_1: *const u8) -> i32 {
    ((!rd32(param_1, 0x2c)) >> 0x1f) as i32
}

/// `mnyob99:105f5979` — `CMoneyListBox::FAltColor`: bit 28 del campo a
/// `param_1 + 0x2c`.
pub unsafe fn fn_105f5979(_this: *const u8, param_1: *const u8) -> i32 {
    ((rd32(param_1, 0x2c) >> 0x1c) & 1) as i32
}

// ---------------------------------------------------------------------------
// Lotto 1B-27 — CBgtEng: oggetto budget, gruppi e mappa.
// ---------------------------------------------------------------------------

/// `mnyob99:1053ecde` — `CBgtEng::BgtGet`: `COfdBgt` incorporato a `+0x10`.
pub unsafe fn fn_1053ecde(this: *const u8) -> *const u8 {
    this.add(0x10)
}

/// `mnyob99:1053f050` — `CBgtEng::PbillSPFromGrp`: handle del gruppo
/// `param_1` a `+0x34 + index*4`.
pub unsafe fn fn_1053f050(this: *const u8, param_1: i32) -> u32 {
    let off = param_1.wrapping_mul(4).wrapping_add(0x34) as isize;
    (this.offset(off) as *const u32).read_unaligned()
}

/// `mnyob99:10562261` — `CBgtEng::GetMapCount`: int a `+0x24`.
pub unsafe fn fn_10562261(this: *const u8) -> i32 {
    rd32(this, 0x24) as i32
}

// ---------------------------------------------------------------------------
// Lotto 1B-27 — CNadGroup: conteggio e accesso all'array.
// ---------------------------------------------------------------------------

/// `mnyob99:10520cc7` — `CNadGroup::CNadGet`: uint a `+0x78`.
pub unsafe fn fn_10520cc7(this: *const u8) -> u32 {
    rd32(this, 0x78)
}

/// `mnyob99:10520ccb` — `CNadGroup::PNadGet`: elemento `param_1` da `+0x74`,
/// con fallback all'ultimo elemento per indici fuori intervallo.
pub unsafe fn fn_10520ccb(this: *const u8, param_1: i32) -> *const u8 {
    let count = rd32(this, 0x78) as i32;
    let delta = if param_1 < 0 || count.wrapping_sub(1) < param_1 {
        count.wrapping_mul(800).wrapping_sub(800)
    } else {
        param_1.wrapping_mul(800)
    };
    rd32(this, 0x74).wrapping_add(delta as u32) as *const u8
}

// ---------------------------------------------------------------------------
// Lotto 1B-27 — CForecastBucket: flag della lista corrente.
// ---------------------------------------------------------------------------

/// `mnyob99:105a30b0` — `CForecastBucket::FBOLFciGet`: confronta `+0xf8` e
/// `+0xec`.
pub unsafe fn fn_105a30b0(this: *const u8) -> i32 {
    (rd32(this, 0xf8) == rd32(this, 0xec)) as i32
}

/// `mnyob99:105a30f0` — `CForecastBucket::FEmptyListFciGet`: vero se `+0xf0`
/// e' `-1`.
pub unsafe fn fn_105a30f0(this: *const u8) -> i32 {
    (rd32(this, 0xf0) == 0xffff_ffff) as i32
}

// ---------------------------------------------------------------------------
// Lotto 1B-27 — CForecastItem: rollup.
// ---------------------------------------------------------------------------

/// `mnyob99:105068cf` — `CForecastItem::FRollup`: vero se `+0x1c` e' 4.
pub unsafe fn fn_105068cf(this: *const u8) -> i32 {
    (rd32(this, 0x1c) == 4) as i32
}

// ---------------------------------------------------------------------------
// Lotto 1B-27 — CForecastItemRef: inizializzazione del riferimento.
// ---------------------------------------------------------------------------

/// `mnyob99:10501012` — `CForecastItemRef::SetHfca`: int a `+0xc`.
pub unsafe fn fn_10501012(this: *mut u8, param_1: i32) {
    wr32(this, 0xc, param_1 as u32);
}

/// `mnyob99:105a2970` — `CForecastItemRef::CommonInit`: id a `+0` e tre
/// `-1` a `+8/+0xc/+0x10`.
pub unsafe fn fn_105a2970(this: *mut u8, param_1: i32) {
    wr32(this, 0, param_1 as u32);
    wr32(this, 8, 0xffff_ffff);
    wr32(this, 0xc, 0xffff_ffff);
    wr32(this, 0x10, 0xffff_ffff);
}

// ---------------------------------------------------------------------------
// Lotto 1B-27 — CAddressEdit: risorsa e indirizzo alternativo.
// ---------------------------------------------------------------------------

/// `mnyob99:10508d9b` — `CAddressEdit::IDDGet`: costante `0x5a1f`.
pub unsafe fn fn_10508d9b(_this: *const u8) -> i32 {
    0x5a1f
}

/// `mnyob99:10508dd6` — `CAddressEdit::SetPAltAddr`: puntatore a `+0x1b0`.
pub unsafe fn fn_10508dd6(this: *mut u8, param_1: *const u8) {
    wr32(this, 0x1b0, param_1 as u32);
}

// ---------------------------------------------------------------------------
// Lotto 1B-27 — CListBoxQuotes: larghezza massima del simbolo.
// ---------------------------------------------------------------------------

/// `mnyob99:10504794` — `CListBoxQuotes::CchMaxSymbol`: uint a `+0x1d0`.
pub unsafe fn fn_10504794(this: *const u8) -> u32 {
    rd32(this, 0x1d0)
}

/// `mnyob99:105f34bb` — `CListBoxQuotes::StoreSymbolLength`: imposta `+0x1d0`
/// a `0xc`.
pub unsafe fn fn_105f34bb(this: *mut u8) {
    wr32(this, 0x1d0, 0xc);
}

// ---------------------------------------------------------------------------
// Lotto 1B-27 — CColumnSizer: tipo di controllo e ordinamento.
// ---------------------------------------------------------------------------

/// `mnyob99:10502e7a` — `CColumnSizer::OnControlType`: costante 2.
pub unsafe fn fn_10502e7a(_this: *const u8, _param_1: u32, _param_2: i32) -> i32 {
    2
}

/// `mnyob99:1071474c` — `CColumnSizer::GetSort`: enum a `+0x54` e int a
/// `+0x58`, scritti solo se i rispettivi out sono non nulli.
pub unsafe fn fn_1071474c(this: *const u8, param_1: *mut i32, param_2: *mut i32) {
    if !param_1.is_null() {
        *param_1 = rd32(this, 0x54) as i32;
    }
    if !param_2.is_null() {
        *param_2 = rd32(this, 0x58) as i32;
    }
}

// ---------------------------------------------------------------------------
// Lotto 1B-27 — CSimpleReport: larghezze e inizializzazione.
// ---------------------------------------------------------------------------

/// `mnyob99:1050c3a9` — `CSimpleReport::SetColWidths`: short a `+0xf0`.
pub unsafe fn fn_1050c3a9(this: *mut u8, param_1: i16) {
    (this.add(0xf0) as *mut u16).write_unaligned(param_1 as u16);
}

/// `mnyob99:1050c48c` — `CSimpleReport::IdInitReport`: costante `-1`.
pub unsafe fn fn_1050c48c(
    _this: *const u8,
    _param_1: i32,
    _param_2: i32,
    _param_3: i32,
) -> i32 {
    -1
}

// ---------------------------------------------------------------------------
// Lotto 1B-28 — CMoneyMCListBox: hook di disegno.
// ---------------------------------------------------------------------------

/// `mnyob99:10502b30` — `CMoneyMCListBox::GetNextItem`: costante `-1`.
pub unsafe fn fn_10502b30(_this: *mut u8, _param_1: i32, _param_2: *mut u8) -> i32 {
    -1
}

/// `mnyob99:10502b6d` — `CMoneyMCListBox::PostDrawItem`: corpo vuoto.
pub unsafe fn fn_10502b6d(
    _this: *mut u8,
    _param_1: *mut u8,
    _param_2: *mut u8,
    _param_3: *mut u8,
) {
}

/// `mnyob99:10502b83` — `CMoneyMCListBox::FColumnSpan`: costante 0.
pub unsafe fn fn_10502b83(
    _this: *const u8,
    _param_1: *const u8,
    _param_2: i32,
    _param_3: i32,
) -> i32 {
    0
}

/// `mnyob99:1050c35c` — `CMoneyMCListBox::FAltColor`: costante 0.
pub unsafe fn fn_1050c35c(_this: *const u8, _param_1: *const u8) -> i32 {
    0
}

/// `mnyob99:10681ae8` — `CMoneyMCListBox::FSelectable`: costante 1.
pub unsafe fn fn_10681ae8(_this: *const u8, _param_1: *const u8) -> i32 {
    1
}

// ---------------------------------------------------------------------------
// Lotto 1B-28 — CMoneyListBox: pallino di stato.
// ---------------------------------------------------------------------------

/// `mnyob99:105f5989` — `CMoneyListBox::FShowDot`: flag a `+0x78` e bit 3 del
/// byte `param_1 + 0x2f`.
pub unsafe fn fn_105f5989(this: *const u8, param_1: *const u8) -> i32 {
    (rd32(this, 0x78) != 0 && (*param_1.add(0x2f) & 8) != 0) as i32
}

// ---------------------------------------------------------------------------
// Lotto 1B-28 — CListBoxTrnAB: colonna fissa e hook.
// ---------------------------------------------------------------------------

/// `mnyob99:106061fc` — `CListBoxTrnAB::SetFixedClt`: puntatore a `+0x1c4`,
/// colonna a `+0x1c8`.
pub unsafe fn fn_106061fc(this: *mut u8, param_1: *const u8, param_2: i32) {
    wr32(this, 0x1c4, param_1 as u32);
    wr32(this, 0x1c8, param_2 as u32);
}

/// `mnyob99:10607e4c` — `CListBoxTrnAB::GetNextItem`: costante `-1`.
pub unsafe fn fn_10607e4c(_this: *mut u8, _param_1: i32, _param_2: *mut u8) -> i32 {
    -1
}

/// `mnyob99:10607fe9` — `CListBoxTrnAB::IItemFind`: costante `-1`.
pub unsafe fn fn_10607fe9(
    _this: *mut u8,
    _param_1: i32,
    _param_2: i32,
    _param_3: *mut u8,
) -> i32 {
    -1
}

// ---------------------------------------------------------------------------
// Lotto 1B-28 — COFDComboBox / COFDListBox: lista incorporata.
// ---------------------------------------------------------------------------

/// `mnyob99:10503e13` — `COFDComboBox::PlistboxGet`: lista a `+0x49c`.
pub unsafe fn fn_10503e13(this: *const u8) -> *const u8 {
    this.add(0x49c)
}

/// `mnyob99:106ab30c` — `COFDListBox::FHasAlias`: costante 1.
pub unsafe fn fn_106ab30c(_this: *const u8) -> i32 {
    1
}

// ---------------------------------------------------------------------------
// Lotto 1B-28 — CListPopup: selezione corrente.
// ---------------------------------------------------------------------------

/// `mnyob99:10503f23` — `CListPopup::SetCurSel`: long a `+0x84`, int a
/// `+0x88`, int a `+0x8c`.
pub unsafe fn fn_10503f23(this: *mut u8, param_1: i32, param_2: i32, param_3: i32) {
    wr32(this, 0x84, param_1 as u32);
    wr32(this, 0x88, param_2 as u32);
    wr32(this, 0x8c, param_3 as u32);
}

// ---------------------------------------------------------------------------
// Lotto 1B-28 — CComboBoxAcctGrp: lista incorporata.
// ---------------------------------------------------------------------------

/// `mnyob99:105049df` — `CComboBoxAcctGrp::PlistboxGet`: lista a `+0x490`.
pub unsafe fn fn_105049df(this: *const u8) -> *const u8 {
    this.add(0x490)
}

// ---------------------------------------------------------------------------
// Lotto 1B-28 — CComboBoxBank: limite testo.
// ---------------------------------------------------------------------------

/// `mnyob99:10504575` — `CComboBoxBank::CchTextLimit`: costante `0xff`.
pub unsafe fn fn_10504575(_this: *const u8) -> i32 {
    0xff
}

// ---------------------------------------------------------------------------
// Lotto 1B-28 — CComboBoxCrnc: dato custom.
// ---------------------------------------------------------------------------

/// `mnyob99:1050488d` — `CComboBoxCrnc::SetPrgcid`: handle a `+0x908`.
pub unsafe fn fn_1050488d(this: *mut u8, param_1: *const u8) {
    wr32(this, 0x908, param_1 as u32);
}

// ---------------------------------------------------------------------------
// Lotto 1B-28 — CComboBoxSec: simbolo.
// ---------------------------------------------------------------------------

/// `mnyob99:105046a3` — `CComboBoxSec::AddSymbol`: imposta `+0x924` a 1.
pub unsafe fn fn_105046a3(this: *mut u8) {
    wr32(this, 0x924, 1);
}

// ---------------------------------------------------------------------------
// Lotto 1B-28 — CListBoxTrn: colonna fissa.
// ---------------------------------------------------------------------------

/// `mnyob99:105fbf52` — `CListBoxTrn::SetFixedClt`: puntatore a `+0x1bc`,
/// colonna a `+0x1c0`.
pub unsafe fn fn_105fbf52(this: *mut u8, param_1: *const u8, param_2: i32) {
    wr32(this, 0x1bc, param_1 as u32);
    wr32(this, 0x1c0, param_2 as u32);
}

// ---------------------------------------------------------------------------
// Lotto 1B-28 — CListContextMenu: parent.
// ---------------------------------------------------------------------------

/// `mnyob99:105031df` — `CListContextMenu::SetParent`: handle a `+0x84`.
pub unsafe fn fn_105031df(this: *mut u8, param_1: *const u8) {
    wr32(this, 0x84, param_1 as u32);
}

// ---------------------------------------------------------------------------
// Lotto 1B-28 — CMileageRates / CQuarterlyPayments: dimensione.
// ---------------------------------------------------------------------------

/// `mnyob99:1050124e` — `CMileageRates::CbSizeGet`: conteggio a `+4` per
/// `0x28`.
pub unsafe fn fn_1050124e(this: *const u8) -> u32 {
    rd32(this, 4).wrapping_mul(0x28)
}

/// `mnyob99:10508f31` — `CQuarterlyPayments::CbSizeGet`: conteggio a `+4`
/// per `0x14`.
pub unsafe fn fn_10508f31(this: *const u8) -> u32 {
    rd32(this, 4).wrapping_mul(0x14)
}

// ---------------------------------------------------------------------------
// Lotto 1B-28 — CNewListPopupBank: combo incorporata.
// ---------------------------------------------------------------------------

/// `mnyob99:10507b1b` — `CNewListPopupBank::PComboGet`: combo a `+0x90`.
pub unsafe fn fn_10507b1b(this: *const u8) -> *const u8 {
    this.add(0x90)
}

// ---------------------------------------------------------------------------
// Lotto 1B-28 — CAdvFindDialogPage: switch e filtri.
// ---------------------------------------------------------------------------

/// `mnyob99:105051a6` — `CAdvFindDialogPage::FCanSwitch`: costante 1.
pub unsafe fn fn_105051a6(_this: *const u8, _param_1: i32, _param_2: i32) -> i32 {
    1
}

/// `mnyob99:105b28d2` — `CAdvFindDialogPage::GetFiltersFromReport`: corpo
/// vuoto.
pub unsafe fn fn_105b28d2(_this: *mut u8, _param_1: i32, _param_2: *mut u8) {}

// ---------------------------------------------------------------------------
// Lotto 1B-28 — CHomePaneSect: layout della sezione.
// ---------------------------------------------------------------------------

/// `mnyob99:1050c564` — `CHomePaneSect::FOmitSect`: int a `+0xd4`.
pub unsafe fn fn_1050c564(this: *const u8) -> i32 {
    rd32(this, 0xd4) as i32
}

/// `mnyob99:1050c56b` — `CHomePaneSect::SetOwner`: handle a `+0xe4`.
pub unsafe fn fn_1050c56b(this: *mut u8, param_1: *const u8) {
    wr32(this, 0xe4, param_1 as u32);
}

/// `mnyob99:105cbdc7` — `CHomePaneSect::CalcLayout`: margine 10 a `+0xdc` e
/// altezza `param_1 - 0x14` a `+0xe0`.
pub unsafe fn fn_105cbdc7(this: *mut u8, param_1: i32) {
    wr32(this, 0xdc, 10);
    wr32(this, 0xe0, param_1.wrapping_sub(0x14) as u32);
}

// ---------------------------------------------------------------------------
// Lotto 1B-28 — CReport: continuazione.
// ---------------------------------------------------------------------------

/// `mnyob99:105fdd05` — `CReport::FContinX`: costante 0.
pub unsafe fn fn_105fdd05(_this: *const u8) -> i32 {
    0
}

// ---------------------------------------------------------------------------
// Lotto 1B-28 — CPlace: spot corrente.
// ---------------------------------------------------------------------------

/// `mnyob99:10660ca1` — `CPlace::GetSpot`: puntatore nullo.
pub unsafe fn fn_10660ca1(_this: *const u8) -> *const u8 {
    std::ptr::null()
}

// ---------------------------------------------------------------------------
// Lotto 1B-28 — CDateEdit: larghezza minima.
// ---------------------------------------------------------------------------

/// `mnyob99:10505984` — `CDateEdit::CchWidthMin`: costante 8.
pub unsafe fn fn_10505984(_this: *const u8) -> u32 {
    8
}

// ---------------------------------------------------------------------------
// Lotto 1B-28 — CMoneyDuelCat: combo slave attiva.
// ---------------------------------------------------------------------------

/// `mnyob99:10594921` — `CMoneyDuelCat::PcomboSlaveGet`: primo dei tre
/// sotto-oggetti con flag non nullo, altrimenti nullo.
pub unsafe fn fn_10594921(this: *const u8) -> *const u8 {
    if rd32(this, 0x68) != 0 {
        return this.add(0x48);
    }
    if rd32(this, 0x988) != 0 {
        return this.add(0x968);
    }
    if rd32(this, 0x12a8) != 0 {
        return this.add(0x1288);
    }
    std::ptr::null()
}

// ---------------------------------------------------------------------------
// Lotto 1B-29 — costruttori e inizializzatori.
// ---------------------------------------------------------------------------

/// `mnyob99:10503db2` — `PUF::PUF`: tipo 0x22 a `+0`, campi a `+4/+8` a 0,
/// limite a `+0xc`.
pub unsafe fn fn_10503db2(this: *mut u8) {
    wr32(this, 4, 0);
    wr32(this, 8, 0);
    wr32(this, 0, 0x22);
    wr32(this, 0xc, 0xffff);
}

/// `mnyob99:10506414` — `CBgtBill::CBgtBill`: zero a `+0`, valore a `+4`.
pub unsafe fn fn_10506414(this: *mut u8, param_1: i32) {
    wr32(this, 0, 0);
    wr32(this, 4, param_1 as u32);
}

/// `mnyob99:10506423` — `CBillSP::CBillSP`: due valori long a `+0/+4`.
pub unsafe fn fn_10506423(this: *mut u8, param_1: i32, param_2: i32) {
    wr32(this, 0, param_1 as u32);
    wr32(this, 4, param_2 as u32);
}

/// `mnyob99:1058d31c` — `HtmlOutput::HtmlOutput`: zero a `+0`, `-1` a `+0x104`.
pub unsafe fn fn_1058d31c(this: *mut u8) {
    wr32(this, 0, 0);
    wr32(this, 0x104, 0xffffffff);
}

/// `mnyob99:1065f87b` — `CPayeeWizard::InitPayeeWizard`: azzera cinque dword e
/// restituisce 0.
pub unsafe fn fn_1065f87b(this: *mut u8) -> i32 {
    wr32(this, 0, 0);
    wr32(this, 4, 0);
    wr32(this, 8, 0);
    wr32(this, 0xc, 0);
    wr32(this, 0x10, 0);
    0
}

/// `mnyob99:10662fe6` — `CInsiderItem::CInsiderItem`: zero a `+4` e `+0x68`.
pub unsafe fn fn_10662fe6(this: *mut u8) {
    wr32(this, 4, 0);
    wr32(this, 0x68, 0);
}

/// `mnyob99:1075f643` — `CValidate::CValidate`: zero a `+4`, puntatore a `+0`.
pub unsafe fn fn_1075f643(this: *mut u8, param_1: *const u8) {
    wr32(this, 4, 0);
    wr32(this, 0, param_1 as u32);
}

/// `mnyob99:1074bd6f` — `CReminderMgr::CReminderMgr`: restituisce `this`.
pub unsafe fn fn_1074bd6f(this: *const u8) -> *const u8 {
    this
}

// ---------------------------------------------------------------------------
// Lotto 1B-29 — distruttori e hook vuoti.
// ---------------------------------------------------------------------------

/// `mnyob99:1050bd9a` — `CDebtAccount::~CDebtAccount`: corpo vuoto.
pub unsafe fn fn_1050bd9a(_this: *mut u8) {}

/// `mnyob99:1058d329` — `CContentModuleMgr::~CContentModuleMgr`: corpo vuoto.
pub unsafe fn fn_1058d329(_this: *mut u8) {}

/// `mnyob99:1059ddf0` — `CForecastBucket::~CForecastBucket`: corpo vuoto.
pub unsafe fn fn_1059ddf0(_this: *mut u8) {}

/// `mnyob99:1059d1e0` — `CForecast::UpdateAnalysisDataTrn`: corpo vuoto.
pub unsafe fn fn_1059d1e0(_this: *mut u8, _param_1: *const u8) {}

// ---------------------------------------------------------------------------
// Lotto 1B-29 — getter, setter e routine pure.
// ---------------------------------------------------------------------------

/// `mnyob99:10506e8d` — `FIsError`: errore se non `-1` e fuori da `0..4`.
pub unsafe fn fn_10506e8d(param_1: i32) -> i32 {
    (param_1 != -1 && (param_1 < 0 || param_1 > 4)) as i32
}

/// `mnyob99:10507c3c` — `CMenuPopupAcct::SetCurSel`: long a `+0xb0`.
pub unsafe fn fn_10507c3c(this: *mut u8, param_1: i32) {
    wr32(this, 0xb0, param_1 as u32);
}

/// `mnyob99:1050812b` — `CReconTrn::StmtRefList`: lista a `+0xc`.
pub unsafe fn fn_1050812b(this: *const u8) -> *const u8 {
    this.add(0xc)
}

/// `mnyob99:10508d2e` — `CAddressLabel::IDDGet`: costante `0x5a20`.
pub unsafe fn fn_10508d2e(_this: *const u8) -> i32 {
    0x5a20
}

/// `mnyob99:1051237f` — `BAB::SetAmtEndUser`: tre dword a `+0x68..+0x70`.
pub unsafe fn fn_1051237f(this: *mut u8, param_1: u32, param_2: u32, param_3: u32) {
    wr32(this, 0x68, param_1);
    wr32(this, 0x6c, param_2);
    wr32(this, 0x70, param_3);
}

/// `mnyob99:105123cf` — `BAB::CTrnClearedWith`: intero a `+0x7c`.
pub unsafe fn fn_105123cf(this: *const u8) -> i32 {
    rd32(this, 0x7c) as i32
}

/// `mnyob99:105299d9` — `CCalendar::OnQueryOpaque`: costante 1.
pub unsafe fn fn_105299d9(_this: *const u8, _param_1: u32, _param_2: i32) -> i32 {
    1
}

/// `mnyob99:10551fc8` — `CCalendar::RowFromPcald`: offset da `this` diviso
/// `0x8c` dopo la base `-0x230`.
pub unsafe fn fn_10551fc8(this: *const u8, param_1: *const u8) -> u32 {
    (((param_1 as isize) - (this as isize) - 0x230) / 0x8c) as u32
}

/// `mnyob99:10551fe2` — `CCalendar::ColFromPcald`: offset diviso `0x14`,
/// modulo 7.
pub unsafe fn fn_10551fe2(this: *const u8, param_1: *const u8) -> u32 {
    ((((param_1 as isize) - (this as isize) - 0x230) / 0x14) % 7) as u32
}

/// `mnyob99:105622b4` — `COnlineWrapper::FAreOnlineCallsEnabled`: campo
/// `+0x28`.
pub unsafe fn fn_105622b4(this: *const u8) -> i32 {
    rd32(this, 0x28) as i32
}

/// `mnyob99:10586d27` — `CDebtAcctDlg::ParentID`: mappa degli ID dialoghi.
pub unsafe fn fn_10586d27(_this: *const u8, param_1: i32) -> i32 {
    if param_1 < 0x7ea {
        if param_1 != 0x7e9 && param_1 != 0x402 {
            if param_1 == 0x7e0 {
                return 0x7e4;
            }
            if param_1 < 0x7e2 {
                return 0;
            }
            if param_1 > 0x7e3 && param_1 != 0x7e5 && param_1 != 0x7e7 {
                return 0;
            }
        }
        0x7e6
    } else {
        if param_1 != 0x7eb && param_1 != 0x7ed {
            if param_1 < 0x7f1 {
                return 0;
            }
            if param_1 > 0x7f3 {
                if param_1 < 0x7f6 {
                    return 0;
                }
                if param_1 > 0x7f8 {
                    return 0;
                }
                return 0x7e6;
            }
        }
        0x7e8
    }
}

/// `mnyob99:105b7593` — `CCalendar::OnEraseBkgnd`: costante 1.
pub unsafe fn fn_105b7593(_this: *const u8, _param_1: *const u8) -> i32 {
    1
}

/// `mnyob99:105cc69b` — `CHomepageSectMgr::ClearAll`: zero a `+0`, stato 2 a
/// `+0x1c`, stato 1 a `+0x18`.
pub unsafe fn fn_105cc69b(this: *mut u8) {
    wr32(this, 0, 0);
    wr32(this, 0x1c, 2);
    wr32(this, 0x18, 1);
}

/// `mnyob99:106e6a35` — `CPortReviewReport::IdInitReport`: per RPTSUB in
/// `0x55..0x57` attiva i bit 0/1 e azzera il bit 0 di `+0x174`.
pub unsafe fn fn_106e6a35(
    this: *mut u8,
    _param_1: i32,
    param_2: i32,
    _param_3: i32,
) -> i32 {
    if param_2 > 0x54 && param_2 < 0x58 {
        let flags = *this.add(0x172);
        *this.add(0x172) = flags | 3;
        wr32(this, 0x174, rd32(this, 0x174) & 0xfffffffe);
    }
    0
}

// ---------------------------------------------------------------------------
// Lotto 1B-29 — IDD e liste incorporate.
// ---------------------------------------------------------------------------

/// `mnyob99:105031d3` — `COFDListBox::GetListConst`: lista a `+0x19c`.
pub unsafe fn fn_105031d3(this: *const u8) -> *const u8 {
    this.add(0x19c)
}

/// `mnyob99:10503189` — `CInvBar::IDDGet`: costante `0x30ca`.
pub unsafe fn fn_10503189(_this: *const u8) -> i32 {
    0x30ca
}

/// `mnyob99:10675af2` — `CDlgNewProj::IDDGet`: costante `0x7fb7`.
pub unsafe fn fn_10675af2(_this: *const u8) -> i32 {
    0x7fb7
}

/// `mnyob99:10675fb0` — `CDlgRenameProj::IDDGet`: costante `0x7fb8`.
pub unsafe fn fn_10675fb0(_this: *const u8) -> i32 {
    0x7fb8
}

// ---------------------------------------------------------------------------
// Lotto 1B-30 — costanti, IDD e routine pure.
// ---------------------------------------------------------------------------

/// `mnyob99:10501a3a` — `CRpt::PSrptGet`: blocco `SRPT` a `+0xe0`.
pub unsafe fn fn_10501a3a(this: *const u8) -> *const u8 {
    this.add(0xe0)
}

/// `mnyob99:10502d9e` — `CTrnContextMenu::CmttFromTnt`: il tipo 5 diventa 6.
pub unsafe fn fn_10502d9e(_this: *const u8, param_1: i32) -> i32 {
    if param_1 == 5 {
        6
    } else {
        param_1
    }
}

/// `mnyob99:105080fb` — `TEMPLDESC::TEMPLDESC`: azzera le dword a
/// `+0x148/+0x14c/+0x150` e i byte a `+0` e `+0x21`.
pub unsafe fn fn_105080fb(this: *mut u8) {
    wr32(this, 0x148, 0);
    wr32(this, 0x14c, 0);
    *this = 0;
    *this.add(0x21) = 0;
    wr32(this, 0x150, 0);
}

/// `mnyob99:105c72f7` — `ContextHelp`: corpo vuoto.
pub unsafe fn fn_105c72f7(
    _param_1: u32,
    _param_2: *const u8,
    _param_3: u32,
    _param_4: i32,
    _param_5: i32,
) {
}

/// `mnyob99:105ce072` — `CSingleHTMLSect::IDDGet`: costante `0x177c`.
pub unsafe fn fn_105ce072(_this: *const u8) -> i32 {
    0x177c
}

/// `mnyob99:105ce39e` — `CAdviceSect::IDDGet`: costante `0x177d`.
pub unsafe fn fn_105ce39e(_this: *const u8) -> i32 {
    0x177d
}

/// `mnyob99:1060323d` — `CCalendar::OnGetDlgCode`: costante 1.
pub unsafe fn fn_1060323d(_this: *const u8) -> u32 {
    1
}

/// `mnyob99:106110b8` — `CDlgProdDetails::DoDataExchange`: corpo vuoto.
pub unsafe fn fn_106110b8(_this: *mut u8, _param_1: *const u8) {}

/// `mnyob99:1062aec2` — `CDlgNewProd::IDDGet`: costante `0x32d1`.
pub unsafe fn fn_1062aec2(_this: *const u8) -> i32 {
    0x32d1
}

/// `mnyob99:1064f7dc` — `COnlineWrapper::EnableOnlineCalls`: intero a `+0x28`.
pub unsafe fn fn_1064f7dc(this: *mut u8, param_1: i32) {
    wr32(this, 0x28, param_1 as u32);
}

/// `mnyob99:1062618a` — `CPlaceBar::PlaceBtnGrfFromPlanBtnGrf`: bit 0 -> 2,
/// bit 1 -> 1.
pub unsafe fn fn_1062618a(_this: *const u8, param_1: i32) -> u32 {
    let mut result = 0;
    if param_1 & 1 != 0 {
        result = 2;
    }
    if param_1 & 2 != 0 {
        result |= 1;
    }
    result
}

/// `mnyob99:1074bd6a` — `FUN_1074bd6a`: corpo vuoto.
pub unsafe fn fn_1074bd6a() {}

/// `mnyob99:107615b0` — `__allmul`: prodotto a 64 bit da due coppie
/// alto/basso.
pub unsafe fn fn_107615b0(param_1: u32, param_2: i32, param_3: u32, param_4: i32) -> i64 {
    let a = ((param_2 as u32 as u64) << 32) | param_1 as u64;
    let b = ((param_4 as u32 as u64) << 32) | param_3 as u64;
    a.wrapping_mul(b) as i64
}

/// `mnyob99:107615f0` — `__alldiv`: quoziente intero con segno a 64 bit.
pub unsafe fn fn_107615f0(param_1: u32, param_2: u32, param_3: u32, param_4: u32) -> u64 {
    let dividend = (((param_2 as u64) << 32) | param_1 as u64) as i64;
    let divisor = (((param_4 as u64) << 32) | param_3 as u64) as i64;
    dividend.wrapping_div(divisor) as u64
}

/// `mnyob99:107616a0` — `__allrem`: resto intero con segno a 64 bit.
pub unsafe fn fn_107616a0(param_1: u32, param_2: u32, param_3: u32, param_4: u32) -> u64 {
    let dividend = (((param_2 as u64) << 32) | param_1 as u64) as i64;
    let divisor = (((param_4 as u64) << 32) | param_3 as u64) as i64;
    dividend.wrapping_rem(divisor) as u64
}

// ---------------------------------------------------------------------------
// Lotto 1B-30 — accessori diretti a offset fisso.
// ---------------------------------------------------------------------------

/// `mnyob99:105c3adf` — setter della dword a `+0`.
pub unsafe fn fn_105c3adf(this: *mut u8, param_1: u32) {
    wr32(this, 0, param_1);
}

/// `mnyob99:105c3ae8` — setter della dword a `+4`.
pub unsafe fn fn_105c3ae8(this: *mut u8, param_1: u32) {
    wr32(this, 4, param_1);
}

/// `mnyob99:105c3af2` — getter della dword a `+4`.
pub unsafe fn fn_105c3af2(this: *const u8) -> u32 {
    rd32(this, 4)
}

/// `mnyob99:105c3af6` — getter della dword a `+0x10`.
pub unsafe fn fn_105c3af6(this: *const u8) -> u32 {
    rd32(this, 0x10)
}

/// `mnyob99:105c3b12` — getter della dword a `+0x14`.
pub unsafe fn fn_105c3b12(this: *const u8) -> u32 {
    rd32(this, 0x14)
}

/// `mnyob99:105c3b16` — setter della dword a `+0x18`.
pub unsafe fn fn_105c3b16(this: *mut u8, param_1: u32) {
    wr32(this, 0x18, param_1);
}

/// `mnyob99:105c3b20` — getter della dword a `+0x18`.
pub unsafe fn fn_105c3b20(this: *const u8) -> u32 {
    rd32(this, 0x18)
}

/// `mnyob99:105c3ba0` — setter della dword a `+0x34`.
pub unsafe fn fn_105c3ba0(this: *mut u8, param_1: u32) {
    wr32(this, 0x34, param_1);
}

/// `mnyob99:105c3baa` — getter della dword a `+0x34`.
pub unsafe fn fn_105c3baa(this: *const u8) -> u32 {
    rd32(this, 0x34)
}

/// `mnyob99:105c3bae` — setter della dword a `+0x48`.
pub unsafe fn fn_105c3bae(this: *mut u8, param_1: u32) {
    wr32(this, 0x48, param_1);
}

/// `mnyob99:105c3bb8` — getter della dword a `+0x48`.
pub unsafe fn fn_105c3bb8(this: *const u8) -> u32 {
    rd32(this, 0x48)
}

/// `mnyob99:105c3bbc` — setter della dword a `+0x4c`.
pub unsafe fn fn_105c3bbc(this: *mut u8, param_1: u32) {
    wr32(this, 0x4c, param_1);
}

/// `mnyob99:105c3bc6` — getter della dword a `+0x4c`.
pub unsafe fn fn_105c3bc6(this: *const u8) -> u32 {
    rd32(this, 0x4c)
}

/// `mnyob99:105c3bfa` — setter della dword a `+0x60`.
pub unsafe fn fn_105c3bfa(this: *mut u8, param_1: u32) {
    wr32(this, 0x60, param_1);
}

/// `mnyob99:105c3c04` — getter della dword a `+0x60`.
pub unsafe fn fn_105c3c04(this: *const u8) -> u32 {
    rd32(this, 0x60)
}

// ---------------------------------------------------------------------------
// Lotto 1B-31 — accessori diretti a offset fisso.
// ---------------------------------------------------------------------------

/// `mnyob99:1052b7fe` — setter della dword a `+0x268`.
pub unsafe fn fn_1052b7fe(this: *mut u8, param_1: u32) {
    wr32(this, 0x268, param_1);
}

/// `mnyob99:1053298a` — setter della dword a `+0xcc`.
pub unsafe fn fn_1053298a(this: *mut u8, param_1: u32) {
    wr32(this, 0xcc, param_1);
}

/// `mnyob99:105622b8` — getter della dword a `+0x30`.
pub unsafe fn fn_105622b8(this: *const u8) -> u32 {
    rd32(this, 0x30)
}

/// `mnyob99:105622bc` — getter della dword a `+0x2c`.
pub unsafe fn fn_105622bc(this: *const u8) -> u32 {
    rd32(this, 0x2c)
}

/// `mnyob99:10573e8c` — getter della dword a `+0xa8bc`.
pub unsafe fn fn_10573e8c(this: *const u8) -> u32 {
    rd32(this, 0xa8bc)
}

/// `mnyob99:105c3afa` — setter della dword a `+0x14`; il valore 13 diventa 12.
pub unsafe fn fn_105c3afa(this: *mut u8, param_1: i32) {
    if param_1 == 0xd {
        wr32(this, 0x14, 0xc);
    } else {
        wr32(this, 0x14, param_1 as u32);
    }
}

/// `mnyob99:105c3b70` — tre dword a `+0x38/+0x3c/+0x40`.
pub unsafe fn fn_105c3b70(this: *mut u8, param_1: u32, param_2: u32, param_3: u32) {
    wr32(this, 0x38, param_1);
    wr32(this, 0x3c, param_2);
    wr32(this, 0x40, param_3);
}

/// `mnyob99:105c3bca` — tre dword a `+0x50/+0x54/+0x58`.
pub unsafe fn fn_105c3bca(this: *mut u8, param_1: u32, param_2: u32, param_3: u32) {
    wr32(this, 0x50, param_1);
    wr32(this, 0x54, param_2);
    wr32(this, 0x58, param_3);
}

/// `mnyob99:10655171` — setter della dword a `+0xb4`.
pub unsafe fn fn_10655171(this: *mut u8, param_1: u32) {
    wr32(this, 0xb4, param_1);
}

/// `mnyob99:1069192c` — getter della dword a `+0x124`.
pub unsafe fn fn_1069192c(this: *const u8) -> u32 {
    rd32(this, 0x124)
}

/// `mnyob99:10691935` — setter della dword a `+0x120`.
pub unsafe fn fn_10691935(this: *mut u8, param_1: u32) {
    wr32(this, 0x120, param_1);
}

/// `mnyob99:10691942` — setter della dword a `+0x124`.
pub unsafe fn fn_10691942(this: *mut u8, param_1: u32) {
    wr32(this, 0x124, param_1);
}

/// `mnyob99:10692370` — flag non nullo a `+4`.
pub unsafe fn fn_10692370(this: *const u8) -> i32 {
    (rd32(this, 4) != 0) as i32
}

/// `mnyob99:106f6dd3` — getter della dword a `+0xe0`.
pub unsafe fn fn_106f6dd3(this: *const u8) -> u32 {
    rd32(this, 0xe0)
}

/// `mnyob99:1072af18` — getter della dword a `+0x48e8`.
pub unsafe fn fn_1072af18(this: *const u8) -> u32 {
    rd32(this, 0x48e8)
}

/// `mnyob99:1073bd3a` — puntatore al campo a `+0xa8c4`.
pub unsafe fn fn_1073bd3a(this: *const u8) -> *const u8 {
    this.add(0xa8c4)
}

/// `mnyob99:1073bde8` — getter della dword a `+0xa8a8`.
pub unsafe fn fn_1073bde8(this: *const u8) -> u32 {
    rd32(this, 0xa8a8)
}

/// `mnyob99:10745cc1` — setter della dword a `+0x9c`.
pub unsafe fn fn_10745cc1(this: *mut u8, param_1: u32) {
    wr32(this, 0x9c, param_1);
}

/// `mnyob99:1074a734` — setter della dword a `+0x6c`.
pub unsafe fn fn_1074a734(this: *mut u8, param_1: u32) {
    wr32(this, 0x6c, param_1);
}

/// `mnyob99:1074a73e` — getter della dword a `+0x6c`.
pub unsafe fn fn_1074a73e(this: *const u8) -> u32 {
    rd32(this, 0x6c)
}

/// `mnyob99:1074a787` — puntatore al campo a `+0x18`.
pub unsafe fn fn_1074a787(this: *const u8) -> *const u8 {
    this.add(0x18)
}

/// `mnyob99:1074a968` — zero a `+0x14` e uno a `+0x1c`.
pub unsafe fn fn_1074a968(this: *mut u8) {
    wr32(this, 0x14, 0);
    wr32(this, 0x1c, 1);
}

/// `mnyob99:1074bd72` — setter della dword a `+0x88`.
pub unsafe fn fn_1074bd72(this: *mut u8, param_1: u32) {
    wr32(this, 0x88, param_1);
}

/// `mnyob99:1074bd7f` — getter della dword a `+0x88`.
pub unsafe fn fn_1074bd7f(this: *const u8) -> u32 {
    rd32(this, 0x88)
}

/// `mnyob99:1074be31` — getter della dword a `+0x8c`.
pub unsafe fn fn_1074be31(this: *const u8) -> u32 {
    rd32(this, 0x8c)
}

/// `mnyob99:1074be38` — setter della dword a `+0x90`.
pub unsafe fn fn_1074be38(this: *mut u8, param_1: u32) {
    wr32(this, 0x90, param_1);
}

/// `mnyob99:1074be45` — getter della dword a `+0x90`.
pub unsafe fn fn_1074be45(this: *const u8) -> u32 {
    rd32(this, 0x90)
}

/// `mnyob99:1074be4c` — setter della dword a `+0x94`.
pub unsafe fn fn_1074be4c(this: *mut u8, param_1: u32) {
    wr32(this, 0x94, param_1);
}

/// `mnyob99:1074be59` — getter della dword a `+0x94`.
pub unsafe fn fn_1074be59(this: *const u8) -> u32 {
    rd32(this, 0x94)
}

/// `mnyob99:1074f9a4` — valore a `+0` e costante 1 a `+4`.
pub unsafe fn fn_1074f9a4(this: *mut u8, param_1: u32) {
    wr32(this, 0, param_1);
    wr32(this, 4, 1);
}

// ---------------------------------------------------------------------------
// Lotto 1B-32 — accessori diretti e routine pure.
// ---------------------------------------------------------------------------

/// `mnyob99:10507c6b` — inizializza a zero le dword a `+0x50`, `+0x70`,
/// `+0`..`+0x40` e `+0x58`..`+0x68`.
pub unsafe fn fn_10507c6b(this: *mut u8) {
    wr32(this, 0x50, 0);
    wr32(this, 0x70, 0);
    wr32(this, 0, 0);
    wr32(this, 8, 0);
    wr32(this, 0x10, 0);
    wr32(this, 0x18, 0);
    wr32(this, 0x20, 0);
    wr32(this, 0x28, 0);
    wr32(this, 0x30, 0);
    wr32(this, 0x38, 0);
    wr32(this, 0x40, 0);
    wr32(this, 0x58, 0);
    wr32(this, 0x60, 0);
    wr32(this, 0x68, 0);
}

/// `mnyob99:1050b4a2` — copia il valore a `+8/+0xc/+0x10/+0x14`.
pub unsafe fn fn_1050b4a2(this: *mut u8, param_1: u32) {
    wr32(this, 8, param_1);
    wr32(this, 0xc, param_1);
    wr32(this, 0x10, param_1);
    wr32(this, 0x14, param_1);
}

/// `mnyob99:1052b078` — getter della dword a `+0x20`, zero se `this` e' nullo.
pub unsafe fn fn_1052b078(this: *const u8) -> u32 {
    if this.is_null() {
        0
    } else {
        rd32(this, 0x20)
    }
}

/// `mnyob99:1054ef7d` — zero a `+0x98` e uno a `+0xa0`.
pub unsafe fn fn_1054ef7d(this: *mut u8) {
    wr32(this, 0x98, 0);
    wr32(this, 0xa0, 1);
}

/// `mnyob99:10561ddf` — inizializza `+0x24/+0x28` a `-1` e
/// `+0/+0x2c/+0x30` a zero.
pub unsafe fn fn_10561ddf(this: *mut u8) {
    wr32(this, 0x24, 0xffffffff);
    wr32(this, 0x28, 0xffffffff);
    wr32(this, 0, 0);
    wr32(this, 0x2c, 0);
    wr32(this, 0x30, 0);
}

/// `mnyob99:10561e24` — vero se la dword a `+0` e' nulla.
pub unsafe fn fn_10561e24(this: *const u8) -> i32 {
    (rd32(this, 0) == 0) as i32
}

/// `mnyob99:10562249` — tre dword a `+0x24/+0x28/+0x34`.
pub unsafe fn fn_10562249(this: *mut u8, param_1: u32, param_2: u32, param_3: u32) {
    wr32(this, 0x24, param_1);
    wr32(this, 0x28, param_2);
    wr32(this, 0x34, param_3);
}

/// `mnyob99:10598220` — flag a `+0xd4`: uno se il parametro e' zero.
pub unsafe fn fn_10598220(this: *mut u8, param_1: i32) {
    if param_1 == 0 {
        wr32(this, 0xd4, 1);
    } else {
        wr32(this, 0xd4, 0);
    }
}

/// `mnyob99:105bef41` — azzera le dword a `+0/+4/+0x18/+0x1c`.
pub unsafe fn fn_105bef41(this: *mut u8) {
    wr32(this, 4, 0);
    wr32(this, 0x18, 0);
    wr32(this, 0x1c, 0);
    wr32(this, 0, 0);
}

/// `mnyob99:105d8bc0` — copia il valore a `+0x18/+0x38/+0x48/+0x58/+0x70`.
pub unsafe fn fn_105d8bc0(this: *mut u8, param_1: u32) {
    wr32(this, 0x48, param_1);
    wr32(this, 0x38, param_1);
    wr32(this, 0x58, param_1);
    wr32(this, 0x18, param_1);
    wr32(this, 0x70, param_1);
}

/// `mnyob99:10639a87` — uno a `+0x9c`.
pub unsafe fn fn_10639a87(this: *mut u8) {
    wr32(this, 0x9c, 1);
}

/// `mnyob99:1064c53e` — zero a `+0x1c`, `-1` a `+0xc/+0x10`.
pub unsafe fn fn_1064c53e(this: *mut u8) {
    wr32(this, 0x1c, 0);
    wr32(this, 0xc, 0xffffffff);
    wr32(this, 0x10, 0xffffffff);
}

/// `mnyob99:10666d26` — zero a `+0/+0x10`, `-2` a `+4/+8/+0xc`.
pub unsafe fn fn_10666d26(this: *mut u8) {
    wr32(this, 0, 0);
    wr32(this, 4, 0xfffffffe);
    wr32(this, 8, 0xfffffffe);
    wr32(this, 0xc, 0xfffffffe);
    wr32(this, 0x10, 0);
}

/// `mnyob99:1066e4d1` — confronto della dword a `+0` col parametro.
pub unsafe fn fn_1066e4d1(this: *const u8, param_1: i32) -> i32 {
    ((rd32(this, 0) as i32) <= param_1) as i32
}

/// `mnyob99:1068c932` — due dword a `+0/+4`.
pub unsafe fn fn_1068c932(this: *mut u8, param_1: u32, param_2: u32) {
    wr32(this, 4, param_1);
    wr32(this, 0, param_2);
}

/// `mnyob99:106918b1` — getter della dword a `+0x120`, zero se nullo.
pub unsafe fn fn_106918b1(this: *const u8) -> u32 {
    if this.is_null() {
        0
    } else {
        rd32(this, 0x120)
    }
}

/// `mnyob99:106eb508` — azzera le dword a `+0/+4/+8/+0xc/+0x10/+0x18/+0x1c`
/// e `+0x20/+0x28/+0x2c`.
pub unsafe fn fn_106eb508(this: *mut u8) {
    wr32(this, 8, 0);
    wr32(this, 0xc, 0);
    wr32(this, 0x18, 0);
    wr32(this, 0x1c, 0);
    wr32(this, 0x28, 0);
    wr32(this, 0x2c, 0);
    wr32(this, 0, 0);
    wr32(this, 4, 0);
    wr32(this, 0x10, 0);
    wr32(this, 0x20, 0);
}

/// `mnyob99:10729ced` — azzera otto dword da `+0xc` a `+0x60`.
pub unsafe fn fn_10729ced(this: *mut u8) {
    wr32(this, 0xc, 0);
    wr32(this, 0x18, 0);
    wr32(this, 0x24, 0);
    wr32(this, 0x30, 0);
    wr32(this, 0x3c, 0);
    wr32(this, 0x48, 0);
    wr32(this, 0x54, 0);
    wr32(this, 0x60, 0);
}

/// `mnyob99:1074a71e` — valore a `+0`; 13 diventa 12.
pub unsafe fn fn_1074a71e(this: *mut u8, param_1: i32) {
    if param_1 == 0xd {
        wr32(this, 0, 0xc);
    } else {
        wr32(this, 0, param_1 as u32);
    }
}

/// `mnyob99:1074a742` — tre dword a `+8/+0xc/+0x10`.
pub unsafe fn fn_1074a742(this: *mut u8, param_1: u32, param_2: u32, param_3: u32) {
    wr32(this, 8, param_1);
    wr32(this, 0xc, param_2);
    wr32(this, 0x10, param_3);
}

/// `mnyob99:1074f053` — test del bit `param_1 & 0xf` nella word indicata.
pub unsafe fn fn_1074f053(this: *const u8, param_1: u32) -> i32 {
    let off = ((param_1 >> 4) * 2) as usize;
    let value = *(this.add(off) as *const i16) as i32;
    ((1i32 << (param_1 & 0xf)) & value != 0) as i32
}

/// `mnyob99:1074f075` — imposta il bit `param_1 & 0xf` nella word indicata.
pub unsafe fn fn_1074f075(this: *mut u8, param_1: u32) {
    let off = ((param_1 >> 4) * 2) as usize;
    let ptr = this.add(off) as *mut u16;
    *ptr |= 1u16 << (param_1 & 0xf);
}

/// `mnyob99:1074f091` — azzera il bit `param_1 & 0xf` nella word indicata.
pub unsafe fn fn_1074f091(this: *mut u8, param_1: u32) {
    let off = ((param_1 >> 4) * 2) as usize;
    let ptr = this.add(off) as *mut u16;
    *ptr &= !(1u16 << (param_1 & 0xf));
}

/// `mnyob99:105e51c7` — getter della dword a `+4`, zero se nullo.
pub unsafe fn fn_105e51c7(this: *const u8) -> u32 {
    if this.is_null() {
        0
    } else {
        rd32(this, 4)
    }
}

/// `mnyob99:1068114e` — copia la dword a `+0x44` in dodici slot da `+0x78`,
/// con passo `0x10`.
pub unsafe fn fn_1068114e(this: *mut u8) {
    for i in 0..12 {
        wr32(this, 0x78 + i * 0x10, rd32(this, 0x44));
    }
}

/// `mnyob99:1050b001` — mappa 0x14/0x16 in 0x15 quando il flag e' attivo.
pub unsafe fn fn_1050b001(param_1: i32, param_2: i32) -> i32 {
    if param_2 != 0 && (param_1 == 0x14 || param_1 == 0x16) {
        0x15
    } else {
        param_1
    }
}

/// `mnyob99:105194ec` — 0x85, oppure 0x86 se i bit 0xd0 sono attivi.
pub unsafe fn fn_105194ec(param_1: u8) -> u32 {
    if param_1 & 0xd0 != 0 {
        0x86
    } else {
        0x85
    }
}

/// `mnyob99:10544061` — mappa il tipo in una delle quattro costanti.
pub unsafe fn fn_10544061(param_1: i32) -> u32 {
    if param_1 == 1 {
        0x30
    } else if param_1 == 2 || param_1 == 3 {
        0x18
    } else if param_1 == 4 || param_1 == 5 {
        0xc
    } else {
        1
    }
}

/// `mnyob99:10603ea7` — 3 se il parametro non e' nullo, altrimenti 1.
pub unsafe fn fn_10603ea7(param_1: i32) -> i32 {
    if param_1 != 0 {
        3
    } else {
        1
    }
}

/// `mnyob99:106efc59` — mappa i valori negativi `-4..-1` in `8/4/2/1`.
pub unsafe fn fn_106efc59(param_1: i16) -> i32 {
    match param_1 {
        -4 => 8,
        -3 => 4,
        -2 => 2,
        -1 => 1,
        _ => 0,
    }
}

// ---------------------------------------------------------------------------
// Lotto 1B-33 — accessori diretti e routine pure.
// ---------------------------------------------------------------------------

/// `mnyob99:10501407` — flag non nullo a `+4`.
pub unsafe fn fn_10501407(this: *const u8) -> i32 {
    (rd32(this, 4) != 0) as i32
}

/// `mnyob99:10508e7d` — flag non nullo a `+8`.
pub unsafe fn fn_10508e7d(this: *const u8) -> i32 {
    (rd32(this, 8) != 0) as i32
}

/// `mnyob99:10508e86` — flag non nullo a `+0xc`.
pub unsafe fn fn_10508e86(this: *const u8) -> i32 {
    (rd32(this, 0xc) != 0) as i32
}

/// `mnyob99:10508f50` — flag non nullo a `+0x10`.
pub unsafe fn fn_10508f50(this: *const u8) -> i32 {
    (rd32(this, 0x10) != 0) as i32
}

/// `mnyob99:1058539c` — valore a `+0x140`, zero se il flag `+0x11c` e' spento.
pub unsafe fn fn_1058539c(this: *const u8) -> i32 {
    if rd32(this, 0x11c) == 0 {
        0
    } else {
        rd32(this, 0x140) as i32
    }
}

/// `mnyob99:105853af` — valore a `+0x144`, zero se il flag `+0x11c` e' spento.
pub unsafe fn fn_105853af(this: *const u8) -> i32 {
    if rd32(this, 0x11c) == 0 {
        0
    } else {
        rd32(this, 0x144) as i32
    }
}

/// `mnyob99:10598210` — uno se la dword a `+0xd4` e' nulla.
pub unsafe fn fn_10598210(this: *const u8) -> i32 {
    if rd32(this, 0xd4) == 0 {
        1
    } else {
        0
    }
}

/// `mnyob99:105a0460` — confronta le dword a `+0x118` e `+0x11c`.
pub unsafe fn fn_105a0460(this: *const u8) -> i32 {
    (rd32(this, 0x118) == rd32(this, 0x11c)) as i32
}

/// `mnyob99:105a0480` — vero se la dword a `+0x118` e' nulla.
pub unsafe fn fn_105a0480(this: *const u8) -> i32 {
    (rd32(this, 0x118) == 0) as i32
}

/// `mnyob99:105a0490` — vero se la dword a `+0x11c` e' nulla.
pub unsafe fn fn_105a0490(this: *const u8) -> i32 {
    (rd32(this, 0x11c) == 0) as i32
}

/// `mnyob99:105c5528` — vero se una delle dword da `+0x20` a `+0x54` e' non nulla.
pub unsafe fn fn_105c5528(this: *const u8) -> i32 {
    if rd32(this, 0x20) != 0
        || rd32(this, 0x24) != 0
        || rd32(this, 0x28) != 0
        || rd32(this, 0x2c) != 0
        || rd32(this, 0x34) != 0
        || rd32(this, 0x38) != 0
        || rd32(this, 0x30) != 0
        || rd32(this, 0x3c) != 0
        || rd32(this, 0x40) != 0
        || rd32(this, 0x44) != 0
        || rd32(this, 0x48) != 0
        || rd32(this, 0x50) != 0
        || rd32(this, 0x54) != 0
    {
        1
    } else {
        0
    }
}

/// `mnyob99:1060fb09` — inizializza a zero il qword a `+0`, il byte a `+8`,
/// il byte a `+0x10c` e le dword a `+0x210/+0x214`.
pub unsafe fn fn_1060fb09(this: *mut u8) {
    wr32(this, 0, 0);
    wr32(this, 4, 0);
    *(this.add(8) as *mut u8) = 0;
    *(this.add(0x10c) as *mut u8) = 0;
    wr32(this, 0x210, 0);
    wr32(this, 0x214, 0);
}

/// `mnyob99:1062922a` — getter della dword a `+8` o `+0x1c`.
pub unsafe fn fn_1062922a(this: *const u8, param_1: i32) -> u32 {
    if param_1 == 0 {
        rd32(this, 8)
    } else {
        rd32(this, 0x1c)
    }
}

/// `mnyob99:1065b7e1` — azzera byte e dword iniziali, con byte 1 a `+1`.
pub unsafe fn fn_1065b7e1(this: *mut u8) {
    *(this.add(0x174) as *mut u8) = 0;
    *(this.add(0x175) as *mut u8) = 0;
    wr32(this, 0x72c, 0);
    wr32(this, 0x730, 0);
    wr32(this, 0x734, 0);
    *(this.add(0x739) as *mut u8) = 0;
    *(this.add(0x73a) as *mut u8) = 0;
    *(this.add(0x73c) as *mut u8) = 0;
    *(this.add(2) as *mut u8) = 0;
    *(this.add(1) as *mut u8) = 1;
    wr32(this, 4, 0);
    *(this.add(8) as *mut u8) = 0;
}

/// `mnyob99:1068f980` — divisione della dword a `+0x3c` per quella a `+0x30`,
/// con incremento quando il tipo a `+0x14` vale 3.
pub unsafe fn fn_1068f980(this: *const u8) -> i32 {
    let mut value = rd32(this, 0x3c) as i32;
    if rd32(this, 0x14) as i32 == 3 {
        value += 1;
    }
    value / (rd32(this, 0x30) as i32)
}

/// `mnyob99:1069194f` — flag di validita' dei campi `+0x70/+0x14`.
pub unsafe fn fn_1069194f(this: *const u8) -> i32 {
    if rd32(this, 0x70) == 0 && rd32(this, 0x14) as i32 != 1 {
        0
    } else {
        1
    }
}

/// `mnyob99:1069225b` — vero se il tipo a `+0x14` e' 1 oppure `+0x130` non e' nullo.
pub unsafe fn fn_1069225b(this: *const u8) -> i32 {
    let mut flag = true;
    if rd32(this, 0x14) as i32 != 1 {
        flag = rd32(this, 0x130) != 0;
    }
    flag as i32
}

/// `mnyob99:10708150` — dword a `+8` se `+0x1c` e' non nullo, altrimenti `+4`.
pub unsafe fn fn_10708150(this: *const u8) -> u32 {
    if rd32(this, 0x1c) != 0 {
        rd32(this, 8)
    } else {
        rd32(this, 4)
    }
}

/// `mnyob99:10717bab` — indice a `+0x3c` se valido rispetto alla size a `+8`.
pub unsafe fn fn_10717bab(this: *const u8) -> i32 {
    let size = rd32(this, 8) as i32;
    if size == 0 {
        return -1;
    }
    let index = rd32(this, 0x3c) as i32;
    if size <= index {
        -1
    } else {
        index
    }
}

/// `mnyob99:10717bbd` — size a `+8` meno uno, oppure `-1`.
pub unsafe fn fn_10717bbd(this: *const u8) -> i32 {
    let size = rd32(this, 8) as i32;
    if size == 0 {
        -1
    } else {
        size - 1
    }
}

/// `mnyob99:1073243e` — combinazione valida dei campi `+0x14` e `+0x8c`.
pub unsafe fn fn_1073243e(this: *const u8) -> i32 {
    let kind = rd32(this, 0x14) as i32;
    let flag = rd32(this, 0x8c) as i32;
    if (kind != 2 || flag != 1) && (kind != 1 || flag != 0) {
        0
    } else {
        1
    }
}

/// `mnyob99:10733ae6` — vero se la dword a `+0x58` e' nulla.
pub unsafe fn fn_10733ae6(this: *const u8) -> i32 {
    (rd32(this, 0x58) == 0) as i32
}

/// `mnyob99:1073bd1e` — getter della dword a `+0xa8c0`, con fallback a `+0xa8bc`.
pub unsafe fn fn_1073bd1e(this: *const u8) -> i32 {
    if rd32(this, 0xa8c0) != 0 {
        return rd32(this, 0xa8c0) as i32;
    }
    let mut value = 0;
    if rd32(this, 0xa8bc) != 0 {
        value = rd32(this, 0xa8bc) as i32;
    }
    value
}

/// `mnyob99:1073c08a` — vero se il tipo a `+0x2c` e' 10, 12 o 14.
pub unsafe fn fn_1073c08a(this: *const u8) -> i32 {
    let value = rd32(this, 0x2c) as i32;
    if value != 10 && value != 0xc && value != 0xe {
        0
    } else {
        1
    }
}

/// `mnyob99:1073c396` — test dei bit 1 e 2 del byte a `+0x18`.
pub unsafe fn fn_1073c396(this: *const u8) -> i32 {
    if (*(this.add(0x18) as *const u8) & 6) == 0 {
        0
    } else {
        1
    }
}

/// `mnyob99:10745c2c` — setter condizionale della dword a `+0x4c`.
pub unsafe fn fn_10745c2c(this: *mut u8, param_1: i32) {
    if param_1 != 0 {
        wr32(this, 0x4c, param_1 as u32);
    }
}

/// `mnyob99:1051ec1a` — vero se la dword a `+0x1d0` e' nell'intervallo `0..0x10`.
pub unsafe fn fn_1051ec1a(this: *const u8) -> i32 {
    let value = rd32(this, 0x1d0) as i32;
    if value < 0 || 0x10 < value {
        0
    } else {
        1
    }
}

/// `mnyob99:1053e29a` — confronto di `CBgtKey` su `+0/+4/+8`.
pub unsafe fn fn_1053e29a(
    this: *const u8,
    param_1: i32,
    param_2: i32,
    param_3: i32,
) -> i32 {
    if rd32(this, 4) as i32 == param_2
        && rd32(this, 8) as i32 == param_3
        && rd32(this, 0) as i32 == param_1
    {
        1
    } else {
        0
    }
}

/// `mnyob99:106f6dda` — confronto tra gli indici a `+0xcc` e `+0xd4`.
pub unsafe fn fn_106f6dda(this: *const u8) -> i32 {
    if rd32(this, 0xd4) as i32 != -1 && rd32(this, 0xcc) == rd32(this, 0xd4) {
        1
    } else {
        0
    }
}

/// `mnyob99:10761fd2` — test della maschera `0x7fff0000` sulla dword a `+4`.
pub unsafe fn fn_10761fd2(this: *const u8) -> i32 {
    ((rd32(this, 4) & 0x7fff0000) != 0) as i32
}

// ---------------------------------------------------------------------------
// Lotto 1B-34 — accessor/inizializzatori diretti e routine pure scalari.
// ---------------------------------------------------------------------------

/// `mnyob99:1072af46` — indice scalato su `CAmt` a `+0x24` (stride `0x20`).
pub unsafe fn fn_1072af46(this: *const u8, index: i32) -> i32 {
    index
        .wrapping_mul(0x20)
        .wrapping_add(rd32(this, 0x24) as i32)
}

/// `mnyob99:10540dc3` — sentinella `0xffffffff` se la dword a `+0x24` e' non nulla.
pub unsafe fn fn_10540dc3(this: *const u8) -> *mut u8 {
    if rd32(this, 0x24) != 0 {
        0xffff_ffffu32 as *mut u8
    } else {
        0u32 as *mut u8
    }
}

/// `mnyob99:105b16c5` — IDD iniziale `0x72d8`, oppure `0x72e1` col flag `+0x33c`.
pub unsafe fn fn_105b16c5(this: *const u8) -> i32 {
    let flag = (rd32(this, 0x33c) != 0) as u32;
    (0x72d8 + (flag.wrapping_neg() & 9)) as i32
}

/// `mnyob99:1069213d` — mappa il tipo a `+0x14` nei valori `0..6`.
pub unsafe fn fn_1069213d(this: *const u8) -> i32 {
    match rd32(this, 0x14) {
        1 => 3,
        2 => 4,
        3 => -1,
        4 => 1,
        5 => 5,
        6 => 2,
        7 => 6,
        _ => 0,
    }
}

/// `mnyob99:106e6d21` — inizializza a zero 32 dword a partire da `+8`.
pub unsafe fn fn_106e6d21(this: *mut u8) {
    wr32(this, 8, 0);
    wr32(this, 0xc, 0);
    wr32(this, 0x10, 0);
    wr32(this, 0x14, 0);
    wr32(this, 0x18, 0);
    wr32(this, 0x1c, 0);
    wr32(this, 0x20, 0);
    wr32(this, 0x24, 0);
    wr32(this, 0x28, 0);
    wr32(this, 0x2c, 0);
    wr32(this, 0x30, 0);
    wr32(this, 0x34, 0);
    wr32(this, 0x38, 0);
    wr32(this, 0x3c, 0);
    wr32(this, 0x40, 0);
    wr32(this, 0x44, 0);
    wr32(this, 0x48, 0);
    wr32(this, 0x4c, 0);
    wr32(this, 0x50, 0);
    wr32(this, 0x54, 0);
    wr32(this, 0x58, 0);
    wr32(this, 0x5c, 0);
    wr32(this, 0x60, 0);
    wr32(this, 0x64, 0);
    wr32(this, 0x68, 0);
    wr32(this, 0x6c, 0);
    wr32(this, 0x70, 0);
    wr32(this, 0x74, 0);
    wr32(this, 0x78, 0);
    wr32(this, 0x7c, 0);
    wr32(this, 0x80, 0);
    wr32(this, 0x84, 0);
}

/// `mnyob99:106e469b` — azzera le dword da `+8` a `+0x104` comprese.
pub unsafe fn fn_106e469b(this: *mut u8) {
    wr32(this, 0x8, 0);
    wr32(this, 0xc, 0);
    wr32(this, 0x10, 0);
    wr32(this, 0x14, 0);
    wr32(this, 0x18, 0);
    wr32(this, 0x1c, 0);
    wr32(this, 0x20, 0);
    wr32(this, 0x24, 0);
    wr32(this, 0x28, 0);
    wr32(this, 0x2c, 0);
    wr32(this, 0x30, 0);
    wr32(this, 0x34, 0);
    wr32(this, 0x38, 0);
    wr32(this, 0x3c, 0);
    wr32(this, 0x40, 0);
    wr32(this, 0x44, 0);
    wr32(this, 0x48, 0);
    wr32(this, 0x4c, 0);
    wr32(this, 0x50, 0);
    wr32(this, 0x54, 0);
    wr32(this, 0x58, 0);
    wr32(this, 0x5c, 0);
    wr32(this, 0x60, 0);
    wr32(this, 0x64, 0);
    wr32(this, 0x68, 0);
    wr32(this, 0x6c, 0);
    wr32(this, 0x70, 0);
    wr32(this, 0x74, 0);
    wr32(this, 0x78, 0);
    wr32(this, 0x7c, 0);
    wr32(this, 0x80, 0);
    wr32(this, 0x84, 0);
    wr32(this, 0x88, 0);
    wr32(this, 0x8c, 0);
    wr32(this, 0x90, 0);
    wr32(this, 0x94, 0);
    wr32(this, 0x98, 0);
    wr32(this, 0x9c, 0);
    wr32(this, 0xa0, 0);
    wr32(this, 0xa4, 0);
    wr32(this, 0xa8, 0);
    wr32(this, 0xac, 0);
    wr32(this, 0xb0, 0);
    wr32(this, 0xb4, 0);
    wr32(this, 0xb8, 0);
    wr32(this, 0xbc, 0);
    wr32(this, 0xc0, 0);
    wr32(this, 0xc4, 0);
    wr32(this, 0xc8, 0);
    wr32(this, 0xcc, 0);
    wr32(this, 0xd0, 0);
    wr32(this, 0xd4, 0);
    wr32(this, 0xd8, 0);
    wr32(this, 0xdc, 0);
    wr32(this, 0xe0, 0);
    wr32(this, 0xe4, 0);
    wr32(this, 0xe8, 0);
    wr32(this, 0xec, 0);
    wr32(this, 0xf0, 0);
    wr32(this, 0xf4, 0);
    wr32(this, 0xf8, 0);
    wr32(this, 0xfc, 0);
    wr32(this, 0x100, 0);
    wr32(this, 0x104, 0);
}

/// `mnyob99:105060ff` — vero se la dword a `+0` e' non nulla.
pub unsafe fn fn_105060ff(this: *const u8) -> i32 {
    (rd32(this, 0) != 0) as i32
}

/// `mnyob99:1065b3b4` — costruttore `CRegW`: azzera la dword a `+0`.
pub unsafe fn fn_1065b3b4(this: *mut u8) {
    wr32(this, 0, 0);
}

/// `mnyob99:10506e82` — costruttore `CBgtEngWrapper`: azzera la dword a `+0`.
pub unsafe fn fn_10506e82(this: *mut u8) {
    wr32(this, 0, 0);
}

/// `mnyob99:10666dc6` — legge la dword `+4..+0x14` scelta dal codice `0x9ccc..0x9cd0`.
pub unsafe fn fn_10666dc6(this: *const u8, code: i32) -> u32 {
    if code < 0x9ccc || 0x9cd0 < code {
        0xffff_fffe
    } else {
        rd32(this, 4 + (code as usize - 0x9ccc) * 4)
    }
}

/// `mnyob99:1061fc39` — concatena `param_1` nei 16 bit alti e `param_2` nei bassi.
pub unsafe fn fn_1061fc39(param_1: i32, param_2: u32) -> u32 {
    ((param_1 as u32) << 0x10) | param_2
}

/// `mnyob99:10663084` — vero per spazio, tab, CR o LF.
pub unsafe fn fn_10663084(param_1: i8) -> u32 {
    if param_1 != 0x20 && param_1 != 0x09 && param_1 != 0x0d && param_1 != 0x0a {
        0
    } else {
        1
    }
}

/// `mnyob99:10734bf3` — confronto a tre valori: `-1`, `0`, `1`.
pub unsafe fn fn_10734bf3(param_1: i32, param_2: i32) -> i32 {
    if param_1 == param_2 {
        0
    } else {
        let le = (param_2 <= param_1) as i32;
        (le.wrapping_sub(1) & -2).wrapping_add(1)
    }
}

/// `mnyob99:105eaace` — membership nei valori `0,1,f,10,11,12`.
pub unsafe fn fn_105eaace(param_1: i32) -> u32 {
    if param_1 == 0
        || param_1 == 1
        || param_1 == 0xf
        || param_1 == 0x10
        || param_1 == 0x11
        || param_1 == 0x12
    {
        1
    } else {
        0
    }
}

/// `mnyob99:10697cd2` — membership nei valori `1d..21`.
pub unsafe fn fn_10697cd2(param_1: i32) -> u32 {
    if param_1 == 0x1d
        || param_1 == 0x1e
        || param_1 == 0x1f
        || param_1 == 0x20
        || param_1 == 0x21
    {
        1
    } else {
        0
    }
}

/// `mnyob99:10698683` — mappa l'intervallo `10..15` in `0..3`, altrimenti `-1`.
pub unsafe fn fn_10698683(param_1: i32) -> i32 {
    let mut result = -1;
    if 9 < param_1 && param_1 < 0x10 {
        if 0xb < param_1 {
            return ((0xd < param_1) as i32) + 1;
        }
        result = 0;
    }
    result
}

/// `mnyob99:106de0bf` — mappa `9/10/11` in `5/7/10`, default `0xe`.
pub unsafe fn fn_106de0bf(param_1: i32) -> u32 {
    let mut result = 0xe;
    if param_1 == 9 {
        result = 5;
    } else if param_1 == 10 {
        result = 7;
    } else if param_1 == 0xb {
        result = 10;
    }
    result
}

/// `mnyob99:1071cfa7` — mappa `0..4` nei valori `2,3,4,0,2`.
pub unsafe fn fn_1071cfa7(param_1: i32) -> u32 {
    if param_1 != 0 {
        if param_1 == 1 {
            return 3;
        }
        if param_1 == 2 {
            return 4;
        }
        if param_1 == 3 || param_1 != 4 {
            return 0;
        }
    }
    2
}

/// `mnyob99:1071d2ef` — mappa `0..3` nei valori `3,1,2,0`.
pub unsafe fn fn_1071d2ef(param_1: i32) -> u32 {
    if param_1 != 0 {
        if param_1 == 1 {
            return 1;
        }
        if param_1 == 2 {
            return 2;
        }
        if param_1 == 3 {
            return 0;
        }
    }
    3
}

/// `mnyob99:1071d45c` — mappa `0,2,3,4` nei valori `3,0,1,2`.
pub unsafe fn fn_1071d45c(param_1: i32) -> u32 {
    if param_1 != 0 {
        if param_1 == 2 {
            return 0;
        }
        if param_1 == 3 {
            return 1;
        }
        if param_1 == 4 {
            return 2;
        }
    }
    3
}

/// `mnyob99:105bac85` — mappa un codice con i flag `0x100/0x200` in `0..13`.
pub unsafe fn fn_105bac85(param_1: i32, param_2: u32) -> i32 {
    let threshold = if (param_2 & 0x100) == 0 {
        (((param_2 & 0x200 != 0) as u32).wrapping_neg() & 0xffff_fffe) + 0xd
    } else {
        0xc
    };
    let bit = (param_2 >> 9) & 1;
    if param_1 != 0xe && (bit as i32) <= param_1 && param_1 < threshold as i32 {
        param_1 - bit as i32
    } else {
        -1
    }
}

/// `mnyob99:1071d2bd` — mappa `0..2` in `3,1,2`, default `0`.
pub unsafe fn fn_1071d2bd(param_1: i32) -> i32 {
    let value = if param_1 == 0 {
        0x1f66
    } else if param_1 == 1 {
        0x1f64
    } else if param_1 == 2 {
        0x1f65
    } else {
        0x1f63
    };
    value - 0x1f63
}

/// `mnyob99:106c112e` — mappa tipo e nibble nei valori `0..9`.
pub unsafe fn fn_106c112e(param_1: i32, param_2: u32) -> u32 {
    if param_1 == 1 {
        match param_2 & 0xf0 {
            0x10 => 2,
            0x20 => 3,
            0x30 => 4,
            0x40 => 5,
            0x50 => 1,
            _ => 0,
        }
    } else {
        match param_1 {
            3 => 6,
            0xe => 7,
            0xf => 8,
            0x10 => 9,
            _ => 0,
        }
    }
}

/// `mnyob99:106509e5` — mappa i bit di maschera nei valori `0..11`.
pub unsafe fn fn_106509e5(param_1: u32) -> u32 {
    if param_1 < 0x41 {
        match param_1 {
            0x40 => 6,
            1 => 0,
            2 => 1,
            4 => 2,
            8 => 3,
            0x20 => 5,
            _ => 0,
        }
    } else if param_1 == 0x80 {
        7
    } else {
        match param_1 {
            0x100 => 0,
            0x200 => 9,
            0x400 => 10,
            0x800 => 0xb,
            _ => 0,
        }
    }
}

/// `mnyob99:105915f0` — mappa il tipo nei codici risorsa `0x81d..0x824`.
pub unsafe fn fn_105915f0(param_1: u32) -> u32 {
    match param_1 {
        0 | 2 => 0x81e,
        1 => 10,
        3 | 8 => 0x820,
        4 => 0x81f,
        5 => 0x81d,
        6 => 0x821,
        7 => 0x822,
        9 => 0x13f8,
        10 => 0x823,
        0xb => 0x824,
        0xffff_ffff => 0xffff_ffff,
        _ => 0x22,
    }
}

/// `mnyob99:1074b5eb` — mappa il tipo nei codici `0xecd..0xed0` e `0x19db..0x19e0`.
pub unsafe fn fn_1074b5eb(param_1: u32) -> u32 {
    match param_1 {
        0 => 0x19db,
        1 => 0x19dc,
        2 | 9 => 0x19dd,
        3 => 0x19de,
        4 => 0xece,
        5 => 0xecf,
        6 => 0xecd,
        7 => 0xed0,
        10 => 0x19e0,
        _ => 0x19df,
    }
}

/// `mnyob99:106c106a` — mappa tipo e flag nei valori `0..14`.
pub unsafe fn fn_106c106a(param_1: u32, param_2: u32) -> i32 {
    let flag1 = (param_2 & 1) != 0;
    let flag2 = (param_2 & 2) != 0;
    match param_1 {
        0 | 2 => 0,
        1 => 10 - flag2 as i32,
        3 | 7 => 1,
        4 => ((flag1 as u32).wrapping_neg() & 10) as i32 + 1,
        8 => 2,
        10 | 0xb => {
            if !flag2 {
                ((flag1 as u32).wrapping_neg() & 9) as i32 + 3
            } else {
                4
            }
        }
        0xc => flag2 as i32 + 5,
        0xd => flag2 as i32 + 7,
        0xffff_ffff => flag2 as i32 + 0xd,
        _ => 0,
    }
}

/// `mnyob99:105c30c4` — mappa il tipo nei codici `0xecd..0xed0`, `0x1a16`, `0x19db..0x19e0`.
pub unsafe fn fn_105c30c4(param_1: u32) -> u32 {
    match param_1 {
        0 => 0x19db,
        1 => 0x19dc,
        2 | 9 => 0x19dd,
        3 => 0x19de,
        4 => 0xece,
        5 => 0xecf,
        6 => 0xecd,
        7 => 0xed0,
        8 => 0x1a16,
        10 => 0x19e0,
        _ => 0x19df,
    }
}

/// `mnyob99:10650a55` — converte l'indice nel bit di maschera corrispondente.
pub unsafe fn fn_10650a55(param_1: u32) -> u32 {
    match param_1 {
        0 => 1,
        1 => 2,
        2 => 4,
        3 => 8,
        4 => 0x10,
        5 => 0x20,
        6 => 0x40,
        7 => 0x80,
        8 | 0xc | 0xd => 0,
        9 => 0x200,
        10 => 0x400,
        0xb => 0x800,
        _ => 0,
    }
}

/// `mnyob99:106b7ab1` — combinazione valida dei valori `param_1/param_2`.
pub unsafe fn fn_106b7ab1(param_1: i16, param_2: i32) -> bool {
    let excluded;
    if param_2 < 4 {
        if param_2 != 3 {
            if param_2 == 0 {
                return true;
            }
            if param_2 != 1 {
                if param_2 != 2 {
                    return false;
                }
                return param_1 != 2;
            }
            if param_1 == 1 || param_1 == 0xb {
                return false;
            }
            return true;
        }
        if param_1 == 3 || param_1 == 4 {
            return false;
        }
        excluded = param_1 == 0xc;
    } else if param_2 == 4 {
        if param_1 == 5 {
            return false;
        }
        excluded = param_1 == 6;
    } else if param_2 == 5 {
        if param_1 == 7 {
            return false;
        }
        excluded = param_1 == 8;
    } else {
        if param_2 < 6 || 0xb < param_2 {
            return false;
        }
        if param_1 == 9 {
            return false;
        }
        excluded = param_1 == 10;
    }
    !excluded
}

// ---------------------------------------------------------------------------
// Lotto 1B-35 — 17 voci residue: getter di puntatori/handle, accessor a
// indice costante e una routine pura. Pool valido verificato inferiore a 30.
// ---------------------------------------------------------------------------

/// `mnyob99:10503e07` — getter di `COfdList` a `*(this+0x1dc) + 0x19c`.
pub unsafe fn fn_10503e07(this: *const u8) -> *mut u8 {
    rd32(this, 0x1dc).wrapping_add(0x19c) as *mut u8
}

/// `mnyob99:10504eab` — `TrnMatch`: puntatore a `*this + 0x20`.
pub unsafe fn fn_10504eab(this: *const u8) -> *mut u8 {
    rd32(this, 0).wrapping_add(0x20) as *mut u8
}

/// `mnyob99:105a3cd0` — `PinflGet`: puntatore a `*(this+0x20) + 0xb8`.
pub unsafe fn fn_105a3cd0(this: *const u8) -> *mut u8 {
    rd32(this, 0x20).wrapping_add(0xb8) as *mut u8
}

/// `mnyob99:1068523d` — `Pstmt`: puntatore a `*(this+0x48) + 8`.
pub unsafe fn fn_1068523d(this: *const u8) -> *mut u8 {
    rd32(this, 0x48).wrapping_add(8) as *mut u8
}

/// `mnyob99:10685244` — `PpayProxy`: puntatore a `*(this+0x48) + 0x18`.
pub unsafe fn fn_10685244(this: *const u8) -> *mut u8 {
    rd32(this, 0x48).wrapping_add(0x18) as *mut u8
}

/// `mnyob99:1068489d` — `GetMatchesList`: puntatore a `*(this+0x30) + 0x1c`.
pub unsafe fn fn_1068489d(this: *const u8) -> *mut u8 {
    rd32(this, 0x30).wrapping_add(0x1c) as *mut u8
}

/// `mnyob99:10506107` — `SzName`: `*this + 4`, oppure nullo.
pub unsafe fn fn_10506107(this: *const u8) -> *mut u8 {
    if rd32(this, 0) != 0 {
        rd32(this, 0).wrapping_add(4) as *mut u8
    } else {
        0u32 as *mut u8
    }
}

/// `mnyob99:10506114` — `SzDesc`: `*this + 0x37`, oppure nullo.
pub unsafe fn fn_10506114(this: *const u8) -> *mut u8 {
    if rd32(this, 0) != 0 {
        rd32(this, 0).wrapping_add(0x37) as *mut u8
    } else {
        0u32 as *mut u8
    }
}

/// `mnyob99:1050616b` — `SzLine`: `*this + 0x148`, oppure nullo.
pub unsafe fn fn_1050616b(this: *const u8) -> *mut u8 {
    if rd32(this, 0) != 0 {
        rd32(this, 0).wrapping_add(0x148) as *mut u8
    } else {
        0u32 as *mut u8
    }
}

/// `mnyob99:1068c841` — `PntfcsGet`: `*this + 0x108`, oppure nullo.
pub unsafe fn fn_1068c841(this: *const u8) -> *mut u8 {
    if rd32(this, 0) != 0 {
        rd32(this, 0).wrapping_add(0x108) as *mut u8
    } else {
        0u32 as *mut u8
    }
}

/// `mnyob99:1065b400` — `HregGet`: restituisce l'handle a `+0`.
pub unsafe fn fn_1065b400(this: *const u8) -> *mut u8 {
    rd32(this, 0) as *mut u8
}

/// `mnyob99:1066e6a4` — `PtdGet`: base `+4`, elemento `index*0x154`.
pub unsafe fn fn_1066e6a4(this: *const u8, index: i32) -> *mut u8 {
    let mut index = index;
    if (rd32(this, 8) as i32) <= index {
        index = rd32(this, 0x254) as i32;
    }
    let base = rd32(this, 4);
    if base == 0 {
        0u32 as *mut u8
    } else {
        base
            .wrapping_add((index as u32).wrapping_mul(0x154))
            as *mut u8
    }
}

/// `mnyob99:105ecbc5` — controllo dei campi `+0..+0xc` e `+0x14`.
pub unsafe fn fn_105ecbc5(this: *const u8) -> i32 {
    if rd32(this, 0x14) != 0
        && (rd32(this, 0) != 0xffff_ffff
            || rd32(this, 4) != 0xffff_ffff
            || rd32(this, 8) != 0xffff_ffff
            || rd32(this, 0xc) != 0xffff_ffff)
    {
        1
    } else {
        0
    }
}

/// `mnyob99:1074a93a` — macchina a stati sui campi `+0` e `+0x14`.
pub unsafe fn fn_1074a93a(this: *mut u8) {
    let kind = rd32(this, 0x14) as i32;
    let mut first = 0;
    let mut second = 0;
    if kind == 1 {
        second = 2;
    } else if kind == 2 {
        first = 1;
        second = 3;
    } else if kind == 3 {
        first = 2;
    }
    if rd32(this, 0) == 0 {
        first = second;
    }
    wr32(this, 0x14, first as u32);
}

/// `mnyob99:105c4017` — inizializza i 22 campi dword da `+0` a `+0x54`.
pub unsafe fn fn_105c4017(this: *mut u8) {
    wr32(this, 0x10, 0xffff_ffff);
    wr32(this, 0x18, 0xffff_ffff);
    wr32(this, 0x1c, 0xffff_ffff);
    wr32(this, 0, 0);
    wr32(this, 4, 0);
    wr32(this, 8, 0);
    wr32(this, 0xc, 0);
    wr32(this, 0x14, 1);
    wr32(this, 0x20, 0);
    wr32(this, 0x24, 0);
    wr32(this, 0x28, 0);
    wr32(this, 0x2c, 0);
    wr32(this, 0x30, 0);
    wr32(this, 0x34, 0);
    wr32(this, 0x38, 0);
    wr32(this, 0x3c, 0);
    wr32(this, 0x40, 0);
    wr32(this, 0x44, 0);
    wr32(this, 0x48, 0);
    wr32(this, 0x4c, 0);
    wr32(this, 0x50, 0);
    wr32(this, 0x54, 0);
}

/// `mnyob99:107267be` — costruttore `CTax`: memorizza l'handle in `+0`.
pub unsafe fn fn_107267be(this: *mut u8, param_1: u32) {
    wr32(this, 0, param_1);
}

/// `mnyob99:105057b0` — ricompone i tre bytes `CONCAT21(CONCAT11(...))`.
pub unsafe fn fn_105057b0(param_1: u32) -> u32 {
    let shifted = ((param_1.wrapping_shl(2) as i8) >> 7) as u8;
    let b = shifted | (param_1 & 0xc0) as u8;
    let hi = if (param_1 & 1) != 0 { b } else { 0 };
    let mid = if (param_1 & 2) != 0 { b } else { 0 };
    let lo = if (param_1 & 4) != 0 { b } else { 0 };
    ((hi as u32) << 0x10) | ((mid as u32) << 8) | lo as u32
}

// ---------------------------------------------------------------------------
// Lotto 1B-36 — 6 voci residue: quattro routine leaf e due getter con out.
// Pool stretto verificato; le altre richiedono chiamate, globali, vtable o
// dereferenze di puntatori esterni.
// ---------------------------------------------------------------------------

/// `mnyob99:10639bd1` — cerca la chiave nei sei record da tre dword e scrive il terzo campo.
pub unsafe fn fn_10639bd1(this: *mut u8, param_2: i32, param_3: i32) {
    let mut i = 0i32;
    loop {
        let offset = (i as usize).wrapping_mul(0xc);
        if rd32(this, offset) as i32 == param_2 {
            wr32(this, offset.wrapping_add(8), param_3 as u32);
            return;
        }
        i += 1;
        if i >= 6 {
            return;
        }
    }
}

/// `mnyob99:106a969f` — inizializza `param_2` record da quattro dword con tre valori.
pub unsafe fn fn_106a969f(
    this: *mut u8,
    param_2: i16,
    param_3: u32,
    param_4: u32,
    param_5: u32,
) {
    let short_count = param_2.wrapping_sub(1);
    if short_count >= -1 {
        let mut remaining = short_count as i32 + 1;
        let mut current = this;
        while remaining != 0 {
            remaining -= 1;
            wr32(current, 0, param_3);
            wr32(current, 4, param_4);
            wr32(current, 8, param_5);
            current = current.add(0x10);
        }
    }
}

/// `mnyob99:105e2846` — hash a scorrimento delle due stringhe a `+0x25` e `+4`.
pub unsafe fn fn_105e2846(this: *const u8) -> i32 {
    let mut hash = 0i32;
    let mut current = this.add(0x25);
    let mut byte = *current;
    while byte != 0 {
        current = current.add(1);
        hash = hash.wrapping_add(byte as i32).wrapping_mul(2);
        byte = *current;
    }
    let mut current = this.add(4);
    let mut byte = *current;
    while byte != 0 {
        current = current.add(1);
        hash = hash.wrapping_add(byte as i32).wrapping_mul(2);
        byte = *current;
    }
    hash
}

/// `mnyob99:106b5c7a` — ricerca nell'array a `+0xc` e accoda la chiave se richiesto.
pub unsafe fn fn_106b5c7a(this: *mut u8, param_2: i32, param_3: i32) -> i32 {
    let count = rd32(this, 8) as i32;
    if count > 0 {
        let mut i = 0i32;
        while i < count {
            let offset = 0x0c_i32.wrapping_add(i.wrapping_mul(4));
            if rd32(this, offset as u32 as usize) as i32 == param_2 {
                return i;
            }
            i += 1;
        }
    }
    if param_3 == 0 {
        let offset = 0x0c_i32.wrapping_add(count.wrapping_mul(4));
        wr32(this, offset as u32 as usize, param_2 as u32);
        let new_count = rd32(this, 8).wrapping_add(1);
        wr32(this, 8, new_count);
        (new_count as i32).wrapping_sub(1)
    } else {
        -1
    }
}

/// `mnyob99:105c3c7c` — legge `+0x68` e, se `param_2` non e' nullo, scrive il flag `+0x64`.
pub unsafe fn fn_105c3c7c(this: *const u8, param_2: *mut u32) -> u32 {
    if !param_2.is_null() {
        *param_2 = (rd32(this, 0x64) == 0) as u32;
    }
    rd32(this, 0x68)
}

/// `mnyob99:1073c151` — restituisce 0 se `+0x38 == 8`, altrimenti `0xffffffff`.
pub unsafe fn fn_1073c151(this: *const u8, param_2: *mut u8) -> u32 {
    let result = if rd32(this, 0x38) == 8 {
        0
    } else {
        0xffff_ffff
    };
    *param_2 = 0;
    result
}
