//! model.rs — modello di dominio di Microsoft Money 2000 (conti, categorie,
//! operazioni, titoli, portafoglio, budget, scadenze).

use chrono::{Datelike, NaiveDate};
use serde::{Deserialize, Serialize};

use crate::money::{Money, Price};
use crate::schedule::{Schedule, Unit};

/// Tipo di conto. Le etichette sono quelle italiane di Money 2000.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AccountKind {
    Bank,
    Cash,
    CreditCard,
    Investment,
    Loan,
    Asset,
    Invoice,
}

impl AccountKind {
    pub const ALL: [AccountKind; 7] = [
        AccountKind::Bank,
        AccountKind::Cash,
        AccountKind::CreditCard,
        AccountKind::Investment,
        AccountKind::Loan,
        AccountKind::Asset,
        AccountKind::Invoice,
    ];

    pub fn label(self) -> &'static str {
        match self {
            AccountKind::Bank => "Conto corrente",
            AccountKind::Cash => "Contanti",
            AccountKind::CreditCard => "Carta di credito",
            AccountKind::Investment => "Investimenti",
            AccountKind::Loan => "Prestito",
            AccountKind::Asset => "Bene immobile",
            AccountKind::Invoice => "Fatture",
        }
    }

    /// Icona testuale usata dalla barra di navigazione (nessuna dipendenza da font esterni).
    pub fn glyph(self) -> &'static str {
        match self {
            AccountKind::Bank => "▤",
            AccountKind::Cash => "▣",
            AccountKind::CreditCard => "▭",
            AccountKind::Investment => "▲",
            AccountKind::Loan => "▼",
            AccountKind::Asset => "⌂",
            AccountKind::Invoice => "▦",
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            AccountKind::Bank => "bank",
            AccountKind::Cash => "cash",
            AccountKind::CreditCard => "credit",
            AccountKind::Investment => "investment",
            AccountKind::Loan => "loan",
            AccountKind::Asset => "asset",
            AccountKind::Invoice => "invoice",
        }
    }

    /// Se il saldo del conto entra nel patrimonio e nei totali dell'elenco.
    /// Il conto investimenti no: la sua liquidità è la gamba di cassa delle
    /// vendite, non un'attività dell'utente, e l'originale lo elenca senza
    /// importo. Regola unica per elenco conti, patrimonio e istantanea.
    pub fn enters_net_worth(self) -> bool {
        self != AccountKind::Investment
    }

    pub fn parse(s: &str) -> Self {
        match s {
            "cash" => AccountKind::Cash,
            "credit" => AccountKind::CreditCard,
            "investment" => AccountKind::Investment,
            "loan" => AccountKind::Loan,
            "asset" => AccountKind::Asset,
            "invoice" => AccountKind::Invoice,
            _ => AccountKind::Bank,
        }
    }
}

/// Conto (bancario, contanti, carta, investimenti, prestito, immobile, fatture).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Account {
    pub id: i64,
    pub name: String,
    pub kind: AccountKind,
    pub currency: String,
    /// Saldo iniziale (prima della prima operazione registrata).
    pub opening_balance: Money,
    pub number: String,
    pub institution: String,
    pub note: String,
    pub closed: bool,
    /// Conto di cassa collegato (`hacctRel`): il conto titoli non tiene la
    /// liquidità in sé, la tiene il conto corrente che gli sta accanto.
    #[serde(default)]
    pub linked_account_id: Option<i64>,
    /// Piano pensionistico con la quota del datore di lavoro (`fEmpMatch`):
    /// la sua riga di cassa sono i versamenti, non i contanti.
    #[serde(default)]
    pub retirement: bool,
    /// Situazione fiscale scelta nella creazione guidata originale
    /// ("Soggetto a tassazione" / "Non soggetto a tassazione").
    pub taxable: bool,
    /// Data di acquisto del conto, presente nel modello originale per i conti
    /// che generano redditi da capitale.
    pub purchased_on: Option<NaiveDate>,
    /// Nome fonetico del conto (controllo 16172 della variante 16169): è la
    /// trascrizione con cui Money ritrova il conto quando lo si pronuncia.
    #[serde(default)]
    pub phonetic: String,
}

impl Account {
    pub fn new(name: impl Into<String>, kind: AccountKind) -> Self {
        Account {
            id: 0,
            name: name.into(),
            kind,
            currency: "ITL".into(),
            opening_balance: Money::ZERO,
            number: String::new(),
            institution: String::new(),
            note: String::new(),
            closed: false,
            linked_account_id: None,
            retirement: false,
            taxable: false,
            purchased_on: None,
            phonetic: String::new(),
        }
    }

    /// Etichetta della riga di cassa nel portafoglio, come la scrive
    /// l'originale: «Versamenti» per un piano pensionistico, «Contanti» per
    /// un conto titoli.
    pub fn cash_row_label(&self) -> &'static str {
        if self.retirement {
            "Versamenti"
        } else {
            "Contanti"
        }
    }
}

/// Natura di una categoria.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CategoryKind {
    Expense,
    Income,
    Transfer,
}

impl CategoryKind {
    pub const ALL: [CategoryKind; 3] = [
        CategoryKind::Expense,
        CategoryKind::Income,
        CategoryKind::Transfer,
    ];
    pub fn label(self) -> &'static str {
        match self {
            CategoryKind::Expense => "Spesa",
            CategoryKind::Income => "Reddito",
            CategoryKind::Transfer => "Trasferimento",
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            CategoryKind::Expense => "spesa",
            CategoryKind::Income => "reddito",
            CategoryKind::Transfer => "trasferimento",
        }
    }
    pub fn parse(s: &str) -> Self {
        match s {
            "reddito" | "income" => CategoryKind::Income,
            "trasferimento" | "transfer" => CategoryKind::Transfer,
            _ => CategoryKind::Expense,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Category {
    pub id: i64,
    pub name: String,
    pub kind: CategoryKind,
    pub parent_id: Option<i64>,
    /// Aliquota IVA della categoria in percentuale (`dVat`): 0 = nessuna IVA.
    #[serde(default)]
    pub vat_rate: f64,
}

impl Category {
    pub fn new(name: impl Into<String>, kind: CategoryKind, parent_id: Option<i64>) -> Self {
        Category { id: 0, name: name.into(), kind, parent_id, vat_rate: 0.0 }
    }
}

/// Operazione di registro. L'importo è negativo per le uscite, positivo per le entrate.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Transaction {
    pub id: i64,
    pub account_id: i64,
    pub date: NaiveDate,
    pub amount: Money,
    pub payee: String,
    pub category_id: Option<i64>,
    pub memo: String,
    pub number: String,
    pub cleared: bool,
    pub transfer_account_id: Option<i64>,
    pub security_id: Option<i64>,
    pub shares: f64,
    /// IVA calcolata dal lordo (`amtVat`): `None` quando non si applica.
    #[serde(default)]
    pub vat: Option<Money>,
    /// IVA inserita a mano (`amtVATUser`); quando presente vale come `vat`.
    #[serde(default)]
    pub vat_user: Option<Money>,
}

/// IVA dell'originale: `lordo − lordo / (1 + aliquota / 100)`, al centesimo.
///
/// La prova live sul campione dà 1.234.567,00 al 20% → 205.761,17, quindi
/// l'arrotondamento è al centesimo e l'aliquota è in percentuale (20.0).
pub fn vat_from_gross(gross: Money, rate: f64) -> Option<Money> {
    if !rate.is_finite() || rate <= 0.0 {
        return None;
    }
    // IVA compresa nell'importo: `lordo × aliquota / (100 + aliquota)`, in
    // interi. Il calcolo in virgola mobile spostava il centesimo sui lordi
    // tondi (12.200 al 22% dava 2.200 invece di 2.200,00 esatti).
    let rate_units = crate::arith::scale_decimal(rate, 6);
    let denominator = 100 * 1_000_000 + rate_units;
    if denominator <= 0 {
        return None;
    }
    let vat = crate::arith::div_round(
        gross.cents().abs() as i128 * rate_units,
        denominator,
        crate::arith::Rounding::HalfUp,
    );
    Some(Money::from_cents(vat as i64))
}

impl Transaction {
    pub fn new(account_id: i64, date: NaiveDate, amount: Money) -> Self {
        Transaction {
            id: 0,
            account_id,
            date,
            amount,
            payee: String::new(),
            category_id: None,
            memo: String::new(),
            number: String::new(),
            cleared: false,
            transfer_account_id: None,
            security_id: None,
            shares: 0.0,
            vat: None,
            vat_user: None,
        }
    }

    /// Ricalcola l'IVA dal lordo e scarta un eventuale valore manuale.
    pub fn recalculate_vat(&mut self, rate: f64) -> Option<Money> {
        self.vat = if self.transfer_account_id.is_some() {
            None
        } else {
            vat_from_gross(self.amount, rate)
        };
        self.vat_user = None;
        self.vat
    }

    /// IVA scritta a mano: l'originale la salva in `amtVat` e `amtVATUser`.
    pub fn set_vat_user(&mut self, vat: Money) {
        let vat = vat.abs();
        self.vat = Some(vat);
        self.vat_user = Some(vat);
    }

    /// IVA mostrata: quella manuale se c'è, altrimenti quella calcolata.
    pub fn shown_vat(&self) -> Option<Money> {
        self.vat_user.or(self.vat)
    }
}

/// Operazione arricchita con i nomi per la visualizzazione nel registro.
#[derive(Clone, Debug)]
pub struct TransactionView {
    pub tx: Transaction,
    pub account_name: String,
    pub category_name: String,
    pub transfer_name: String,
    pub running_balance: Money,
    /// Righe di frazionamento; vuoto se l'operazione usa una sola categoria.
    pub splits: Vec<SplitLine>,
}

/// Riga di un'operazione frazionata: una quota dell'importo con la sua
/// categoria, come le righe di "Fraziona" di Microsoft Money.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SplitLine {
    pub id: i64,
    pub transaction_id: i64,
    pub category_id: Option<i64>,
    pub amount: Money,
    pub memo: String,
}

impl SplitLine {
    pub fn new(category_id: Option<i64>, amount: Money) -> Self {
        SplitLine {
            id: 0,
            transaction_id: 0,
            category_id,
            amount,
            memo: String::new(),
        }
    }
}

/// Titolo quotato (azione, obbligazione, fondo).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Security {
    pub id: i64,
    pub symbol: String,
    pub name: String,
    pub kind: String,
    /// Ultimo prezzo unitario.
    pub price: Price,
    /// Prezzo precedente per la variazione giornaliera.
    pub prev_close: Price,
    /// Ultimo prezzo dell'anno prima: è la base della rendita dall'inizio
    /// dell'anno. Zero quando il titolo non aveva ancora una quotazione.
    pub prev_year_close: Price,
}

/// Posizione in portafoglio.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Holding {
    pub id: i64,
    pub account_id: i64,
    pub security_id: i64,
    pub shares: f64,
    /// Costo totale di acquisto della posizione (non unitario).
    pub cost_basis: Money,
    pub date: NaiveDate,
}

/// Riga di portafoglio calcolata.
#[derive(Clone, Debug)]
pub struct HoldingView {
    pub holding: Holding,
    pub account_name: String,
    pub symbol: String,
    pub name: String,
    /// Tipo del titolo ("Azione", "Obbligazione", …): intestazione di
    /// raggruppamento e colonna «Tipo» del portafoglio.
    pub kind: String,
    /// Valuta del conto che detiene la posizione.
    pub currency: String,
    pub price: Price,
    pub market_value: Money,
    pub gain: Money,
    pub gain_pct: f64,
}

/// Budget mensile per categoria (`month` = "AAAA-MM").
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Budget {
    pub category_id: i64,
    pub month: String,
    pub amount: Money,
}

/// Operazione pianificata / scadenza.
///
/// `recurrence` è l'unità (`weekly`, `monthly`, `quarterly`, `yearly`), `every`
/// il numero di unità fra una scadenza e la successiva e `anchor_day` il giorno
/// del mese su cui la serie resta ancorata anche dopo i mesi corti. `remaining`
/// conta le occorrenze ancora da pagare (compresa quella corrente); `None` =
/// serie senza fine. `auto` registra il pagamento da solo quando arriva la
/// scadenza, `notice` sono i giorni di preavviso usati per evidenziare la riga.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Scheduled {
    pub id: i64,
    pub account_id: i64,
    pub due_date: NaiveDate,
    pub amount: Money,
    pub payee: String,
    pub category_id: Option<i64>,
    pub recurrence: String,
    #[serde(default = "one")]
    pub every: u32,
    /// Giorno del mese della prima rata (1..=31); `0` = ricavalo da `due_date`
    /// (archivi scritti prima che la colonna esistesse).
    #[serde(default)]
    pub anchor_day: u32,
    #[serde(default)]
    pub remaining: Option<u32>,
    #[serde(default)]
    pub auto: bool,
    #[serde(default)]
    pub notice: u32,
    pub memo: String,
    /// Righe di frazionamento per categoria. Sommano sempre all'importo della
    /// scadenza; se vuote vale `category_id`.
    #[serde(default)]
    pub splits: Vec<ScheduledSplit>,
}

/// Una riga del frazionamento di una scadenza: categoria, importo e memo.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ScheduledSplit {
    pub id: i64,
    pub scheduled_id: i64,
    pub category_id: Option<i64>,
    pub amount: Money,
    pub memo: String,
}

fn one() -> u32 {
    1
}

impl Scheduled {
    /// La politica della serie, presa dal modulo che la possiede.
    pub fn schedule(&self) -> Schedule {
        let anchor_day = if self.anchor_day == 0 {
            self.due_date.day()
        } else {
            self.anchor_day
        };
        Schedule::new(Unit::from_key(&self.recurrence), self.every, anchor_day)
    }

    /// Data della `index`-esima rata: `0` è quella in scadenza adesso.
    pub fn occurrence(&self, index: u32) -> Option<NaiveDate> {
        self.schedule().occurrence(self.due_date, index)
    }

    /// Vero se la scadenza si ripete (ha una data successiva).
    pub fn recurring(&self) -> bool {
        self.occurrence(1).is_some()
    }

    /// Passa all'occorrenza successiva. Restituisce `false` quando la serie è
    /// esaurita (una sola volta o numero di rate raggiunto): il chiamante
    /// elimina la scadenza.
    pub fn advance(&mut self) -> bool {
        // Un archivio senza ancoraggio lo ricava dalla rata corrente, e da qui
        // in poi lo porta con sé: altrimenti la seconda avanzata ripartirebbe
        // dal giorno sbagliato.
        if self.anchor_day == 0 {
            self.anchor_day = self.due_date.day();
        }
        if let Some(left) = self.remaining {
            if left <= 1 {
                self.remaining = Some(0);
                return false;
            }
            self.remaining = Some(left - 1);
        }
        match self.occurrence(1) {
            Some(next) => {
                self.due_date = next;
                true
            }
            None => false,
        }
    }
}

/// Condizioni di un prestito collegato a un conto.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LoanTerms {
    pub account_id: i64,
    pub principal: Money,
    pub annual_rate: f64,
    pub months: u32,
    /// `francese`, `italiano` o `scalare`.
    pub method: String,
    pub start: NaiveDate,
    pub extra_payment: Money,
    /// Spese accessorie mensili incluse nel pagamento del prestito
    /// (assicurazioni o imposte): riga «Altre spese» del riepilogo 12346.
    #[serde(default)]
    pub other_expenses: Money,
    /// Numero di rate già registrate nel conto.
    pub paid: u32,
}

// ------------------------------------------------------------ investimenti

/// Tipo di movimento di investimento registrato sul conto titoli.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum InvestKind {
    Buy,
    Sell,
    Reinvest,
    Split,
    AddShares,
    RemoveShares,
    /// Rettifica manuale di quote e costo di carico: non muove denaro dal
    /// conto, corregge soltanto la posizione (saldi di apertura importati,
    /// errori di digitazione, quote rettificate dalla banca).
    Adjust,
}

impl InvestKind {
    pub const ALL: [InvestKind; 7] = [
        InvestKind::Buy,
        InvestKind::Sell,
        InvestKind::Reinvest,
        InvestKind::Split,
        InvestKind::AddShares,
        InvestKind::RemoveShares,
        InvestKind::Adjust,
    ];

    pub fn label(self) -> &'static str {
        match self {
            InvestKind::Buy => "Acquisto",
            InvestKind::Sell => "Vendita",
            InvestKind::Reinvest => "Reinvestimento",
            InvestKind::Split => "Frazionamento",
            InvestKind::AddShares => "Aggiunta quote",
            InvestKind::RemoveShares => "Prelievo quote",
            InvestKind::Adjust => "Rettifica posizione",
        }
    }

    /// Vero se il movimento muove denaro dal conto e genera un'operazione di
    /// registro. Frazionamenti e rettifiche cambiano solo le quote.
    pub fn moves_cash(self) -> bool {
        !matches!(self, InvestKind::Split | InvestKind::Adjust)
    }

    pub fn as_str(self) -> &'static str {
        match self {
            InvestKind::Buy => "buy",
            InvestKind::Sell => "sell",
            InvestKind::Reinvest => "reinvest",
            InvestKind::Split => "split",
            InvestKind::AddShares => "add",
            InvestKind::RemoveShares => "remove",
            InvestKind::Adjust => "adjust",
        }
    }

    pub fn parse(s: &str) -> Self {
        match s {
            "sell" => InvestKind::Sell,
            "reinvest" => InvestKind::Reinvest,
            "split" => InvestKind::Split,
            "add" => InvestKind::AddShares,
            "remove" => InvestKind::RemoveShares,
            "adjust" => InvestKind::Adjust,
            _ => InvestKind::Buy,
        }
    }
}

/// Movimento su un conto investimenti (acquisto, vendita, frazionamento...).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct InvestmentTx {
    pub id: i64,
    pub account_id: i64,
    pub security_id: i64,
    pub date: NaiveDate,
    pub kind: InvestKind,
    pub shares: f64,
    pub price: Price,
    pub fee: Money,
    pub amount: Money,
    pub memo: String,
    pub tx_id: Option<i64>,
}

impl InvestmentTx {
    pub fn new(account_id: i64, security_id: i64, date: NaiveDate, kind: InvestKind) -> Self {
        InvestmentTx {
            id: 0,
            account_id,
            security_id,
            date,
            kind,
            shares: 0.0,
            price: Price::ZERO,
            fee: Money::ZERO,
            amount: Money::ZERO,
            memo: String::new(),
            tx_id: None,
        }
    }
}

// -------------------------------------------------------- fatture e IVA

/// Direzione di una fattura: emessa (vendita) o ricevuta (acquisto).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum InvoiceKind {
    Sale,
    Purchase,
    /// Nota di credito emessa: storna una fattura di vendita.
    SaleCredit,
    /// Nota di credito ricevuta: storna una fattura di acquisto.
    PurchaseCredit,
}

impl InvoiceKind {
    pub const ALL: [InvoiceKind; 4] = [
        InvoiceKind::Sale,
        InvoiceKind::Purchase,
        InvoiceKind::SaleCredit,
        InvoiceKind::PurchaseCredit,
    ];

    pub fn label(self) -> &'static str {
        match self {
            InvoiceKind::Sale => "Emessa",
            InvoiceKind::Purchase => "Ricevuta",
            InvoiceKind::SaleCredit => "Nota di credito emessa",
            InvoiceKind::PurchaseCredit => "Nota di credito ricevuta",
        }
    }

    /// Etichetta breve per la colonna «Tipo» dell'elenco.
    pub fn short_label(self) -> &'static str {
        match self {
            InvoiceKind::Sale => "Emessa",
            InvoiceKind::Purchase => "Ricevuta",
            InvoiceKind::SaleCredit => "NC emessa",
            InvoiceKind::PurchaseCredit => "NC ricevuta",
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            InvoiceKind::Sale => "sale",
            InvoiceKind::Purchase => "purchase",
            InvoiceKind::SaleCredit => "sale_credit",
            InvoiceKind::PurchaseCredit => "purchase_credit",
        }
    }

    pub fn parse(s: &str) -> Self {
        match s {
            "purchase" => InvoiceKind::Purchase,
            "sale_credit" => InvoiceKind::SaleCredit,
            "purchase_credit" => InvoiceKind::PurchaseCredit,
            _ => InvoiceKind::Sale,
        }
    }

    /// Indice usato dai menu a discesa della finestra fattura.
    pub fn from_index(index: usize) -> Self {
        match index {
            1 => InvoiceKind::Purchase,
            2 => InvoiceKind::SaleCredit,
            3 => InvoiceKind::PurchaseCredit,
            _ => InvoiceKind::Sale,
        }
    }

    pub fn index(self) -> usize {
        match self {
            InvoiceKind::Sale => 0,
            InvoiceKind::Purchase => 1,
            InvoiceKind::SaleCredit => 2,
            InvoiceKind::PurchaseCredit => 3,
        }
    }

    /// Vendita o storno di vendita: il documento parte dal cedente.
    pub fn is_sale(self) -> bool {
        matches!(self, InvoiceKind::Sale | InvoiceKind::SaleCredit)
    }

    pub fn is_credit(self) -> bool {
        matches!(self, InvoiceKind::SaleCredit | InvoiceKind::PurchaseCredit)
    }
}

/// Cliente o fornitore della rubrica fatture.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Party {
    pub id: i64,
    pub name: String,
    pub vat_number: String,
    pub tax_code: String,
    pub address: String,
    pub email: String,
    pub supplier: bool,
}

impl Party {
    pub fn new(name: impl Into<String>) -> Self {
        Party {
            id: 0,
            name: name.into(),
            vat_number: String::new(),
            tax_code: String::new(),
            address: String::new(),
            email: String::new(),
            supplier: false,
        }
    }
}

/// Riga di fattura.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct InvoiceLine {
    pub id: i64,
    pub invoice_id: i64,
    pub description: String,
    pub quantity: f64,
    pub unit_price: Money,
    pub vat_rate: f64,
}

impl InvoiceLine {
    pub fn new(description: impl Into<String>, quantity: f64, unit_price: Money, vat_rate: f64) -> Self {
        InvoiceLine {
            id: 0,
            invoice_id: 0,
            description: description.into(),
            quantity,
            unit_price,
            vat_rate,
        }
    }

    /// Imponibile della riga, arrotondato al centesimo.
    pub fn taxable(&self) -> Money {
        self.unit_price.mul_f64(self.quantity)
    }

    pub fn vat(&self) -> Money {
        self.taxable().percent(self.vat_rate)
    }
}

/// Fattura con le sue righe.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Invoice {
    pub id: i64,
    pub kind: InvoiceKind,
    pub party_id: Option<i64>,
    pub number: String,
    pub date: NaiveDate,
    pub due_date: NaiveDate,
    pub paid: bool,
    pub notes: String,
    pub lines: Vec<InvoiceLine>,
}

impl Invoice {
    pub fn new(kind: InvoiceKind, party_id: Option<i64>, date: NaiveDate) -> Self {
        Invoice {
            id: 0,
            kind,
            party_id,
            number: String::new(),
            date,
            due_date: date.checked_add_days(chrono::Days::new(30)).unwrap_or(date),
            paid: false,
            notes: String::new(),
            lines: Vec::new(),
        }
    }
}

/// Totali di una fattura.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct InvoiceTotals {
    pub taxable: Money,
    pub vat: Money,
    pub total: Money,
}

/// Filtro per l'elenco operazioni.
#[derive(Clone, Debug, Default)]
pub struct TxFilter {
    pub account_id: Option<i64>,
    pub category_id: Option<i64>,
    pub from: Option<NaiveDate>,
    pub to: Option<NaiveDate>,
    pub text: String,
    pub limit: Option<usize>,
}

/// Riga di riepilogo per categoria (rendiconti/budget).
#[derive(Clone, Debug)]
pub struct CategoryTotal {
    pub category_id: i64,
    pub name: String,
    pub kind: CategoryKind,
    pub budget: Money,
    pub actual: Money,
    pub count: usize,
}

impl CategoryTotal {
    pub fn remaining(&self) -> Money {
        self.budget - self.actual.abs()
    }
    pub fn used_pct(&self) -> f32 {
        if self.budget.is_zero() {
            0.0
        } else {
            (self.actual.abs().units() / self.budget.units()) as f32 * 100.0
        }
    }
}

/// Riepilogo di un conto per la schermata iniziale.
#[derive(Clone, Debug)]
pub struct AccountSummary {
    pub account: Account,
    pub balance: Money,
    pub tx_count: usize,
    pub last_activity: Option<NaiveDate>,
}

/// Vista completa usata dalla UI.
#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    pub accounts: Vec<AccountSummary>,
    pub net_worth: Money,
    pub assets: Money,
    pub liabilities: Money,
    pub tx_count: usize,
    pub category_count: usize,
    pub security_count: usize,
    pub month_income: Money,
    pub month_expense: Money,
    pub base_currency: String,
}

impl Snapshot {
    pub fn account(&self, id: i64) -> Option<&AccountSummary> {
        self.accounts.iter().find(|a| a.account.id == id)
    }
}

/// Data odierna locale (mezzanotte).
///
/// `MONEY_TODAY` (AAAA-MM-GG) fissa l'orologio della sessione: la cattura di
/// parità lo usa per riprodurre i riferimenti certificati, che sono ancorati
/// al 14/11/2026. Senza la variabile il comportamento resta quello reale.
pub fn today() -> NaiveDate {
    if let Ok(value) = std::env::var("MONEY_TODAY") {
        if let Some(date) = parse_date(&value) {
            return date;
        }
    }
    chrono::Local::now().date_naive()
}

/// Parsing tollerante di date italiane e ISO.
pub fn parse_date(s: &str) -> Option<NaiveDate> {
    let s = s.trim();
    for fmt in ["%Y-%m-%d", "%d/%m/%Y", "%d-%m-%Y", "%m/%d/%Y"] {
        if let Ok(d) = NaiveDate::parse_from_str(s, fmt) {
            return Some(d);
        }
    }
    None
}

/// Mese corrente in formato "AAAA-MM".
pub fn current_month() -> String {
    today().format("%Y-%m").to_string()
}

/// Primo e ultimo giorno di un mese "AAAA-MM".
pub fn month_bounds(month: &str) -> (NaiveDate, NaiveDate) {
    let start = NaiveDate::parse_from_str(&format!("{}-01", month), "%Y-%m-%d")
        .unwrap_or_else(|_| today());
    let (ny, nm) = if start.month() == 12 { (start.year() + 1, 1) } else { (start.year(), start.month() + 1) };
    let next = NaiveDate::from_ymd_opt(ny, nm, 1).unwrap_or(start);
    (start, next.pred_opt().unwrap_or(start))
}

/// Sposta un mese "AAAA-MM" di `delta` mesi.
pub fn shift_month(month: &str, delta: i32) -> String {
    let mut y: i32 = month.get(0..4).and_then(|s| s.parse().ok()).unwrap_or(2000);
    let mut m: i32 = month.get(5..7).and_then(|s| s.parse().ok()).unwrap_or(1);
    m += delta;
    while m > 12 {
        m -= 12;
        y += 1;
    }
    while m < 1 {
        m += 12;
        y -= 1;
    }
    format!("{:04}-{:02}", y, m)
}

/// Nome del mese in italiano.
pub fn month_name(month: &str) -> String {
    const NAMES: [&str; 12] = [
        "Gennaio", "Febbraio", "Marzo", "Aprile", "Maggio", "Giugno", "Luglio", "Agosto",
        "Settembre", "Ottobre", "Novembre", "Dicembre",
    ];
    let m: usize = month.get(5..7).and_then(|s| s.parse().ok()).unwrap_or(1);
    let y = month.get(0..4).unwrap_or("");
    format!("{} {}", NAMES[(m.saturating_sub(1)).min(11)], y)
}

#[allow(dead_code)]
fn _assert_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<Account>();
    check::<Transaction>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mesi_e_confini() {
        assert_eq!(shift_month("2000-01", -1), "1999-12");
        assert_eq!(shift_month("1999-12", 1), "2000-01");
        assert_eq!(shift_month("2000-12", 13), "2002-01");
        let (a, b) = month_bounds("2000-02");
        assert_eq!(a.to_string(), "2000-02-01");
        assert_eq!(b.to_string(), "2000-02-29");
        assert_eq!(month_name("2000-02"), "Febbraio 2000");
    }

    #[test]
    fn date_tolleranti() {
        assert_eq!(parse_date("15/01/2000").unwrap().to_string(), "2000-01-15");
        assert_eq!(parse_date("2000-01-15").unwrap().to_string(), "2000-01-15");
        assert!(parse_date("non una data").is_none());
    }

    fn scadenza(recurrence: &str, every: u32, remaining: Option<u32>) -> Scheduled {
        Scheduled {
            id: 1,
            account_id: 1,
            due_date: NaiveDate::from_ymd_opt(2026, 1, 31).unwrap(),
            amount: Money::from_units(-100),
            payee: "Affitto".into(),
            category_id: None,
            recurrence: recurrence.into(),
            every,
            anchor_day: 31,
            remaining,
            auto: false,
            notice: 7,
            memo: String::new(),
            splits: Vec::new(),
        }
    }

    #[test]
    fn la_serie_resta_ancorata_al_giorno_di_partenza() {
        let mut s = scadenza("monthly", 1, None);
        // Gennaio è il 31, febbraio si accorcia, marzo torna al 31.
        assert!(s.advance());
        assert_eq!(s.due_date.to_string(), "2026-02-28");
        assert!(s.advance());
        assert_eq!(s.due_date.to_string(), "2026-03-31");
        assert!(s.advance());
        assert_eq!(s.due_date.to_string(), "2026-04-30");
        assert!(s.advance());
        assert_eq!(s.due_date.to_string(), "2026-05-31");
    }

    #[test]
    fn serie_senza_ancoraggio_lo_ricava_dalla_scadenza() {
        let mut s = scadenza("monthly", 1, None);
        s.anchor_day = 0;
        assert_eq!(s.schedule().anchor_day(), 31);
        assert!(s.advance());
        assert!(s.advance());
        assert_eq!(s.due_date.to_string(), "2026-03-31");
    }

    #[test]
    fn serie_non_ricorrente_non_avanza() {
        let mut s = scadenza("none", 1, None);
        assert!(!s.recurring());
        assert!(!s.advance());
    }

    #[test]
    fn serie_con_numero_di_rate() {
        let mut s = scadenza("monthly", 1, Some(2));
        assert!(s.advance());
        assert_eq!(s.remaining, Some(1));
        assert_eq!(s.due_date.to_string(), "2026-02-28");
        assert!(!s.advance());
        assert_eq!(s.remaining, Some(0));
        // Serie senza fine: continua oltre qualsiasi numero di rate.
        let mut s = scadenza("monthly", 1, None);
        assert_eq!(s.remaining, None);
        for _ in 0..40 {
            assert!(s.advance());
        }
    }

    #[test]
    fn l_iva_dal_lordo_segue_la_formula_dell_originale() {
        let vat = vat_from_gross(Money::from_units(1_234_567), 20.0).unwrap();
        assert_eq!(vat, Money::from_cents(20_576_117)); // 205.761,17
        assert_eq!(
            vat_from_gross(Money::from_units(3_600_000), 20.0),
            Some(Money::from_units(600_000))
        );
        assert_eq!(vat_from_gross(Money::from_units(100), 0.0), None);
    }

    #[test]
    fn l_override_manuale_scrive_entrambi_i_campi() {
        let mut tx = Transaction::new(
            1,
            NaiveDate::from_ymd_opt(1995, 1, 2).unwrap(),
            Money::from_units(1_234_567),
        );
        tx.set_vat_user(Money::from_units(250_000));
        assert_eq!(tx.vat, Some(Money::from_units(250_000)));
        assert_eq!(tx.vat_user, Some(Money::from_units(250_000)));
        tx.recalculate_vat(20.0);
        assert_eq!(tx.vat, Some(Money::from_cents(20_576_117)));
        assert_eq!(tx.vat_user, None);
    }
}
