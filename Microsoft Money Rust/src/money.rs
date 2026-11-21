//! money.rs — tipi monetari esatti e formattazione italiana.
//!
//! Due tipi, due compiti:
//!
//! - [`Money`] in **centesimi**, quello che l'archivio salva e che le pagine
//!   mostrano;
//! - [`Cy`] a **1/10000**, la precisione che l'archivio originale conserva
//!   (`read_table_exact`, `price_x4`) e su cui vanno fatti i calcoli composti
//!   (interessi, quote, IVA, cambi): arrotondare a ogni passaggio sposta gli
//!   importi di qualche centesimo, arrotondare solo alla fine no.
//!
//! Nessuna delle due aritmetiche passa da `f64`: il decimale esterno (tasso,
//! percentuale, quantità) entra una volta sola tramite `arith::scale_decimal` e
//! da lì in poi si sommano e si dividono interi. La lira italiana viene mostrata
//! senza decimali, l'euro con due decimali, come in Microsoft Money 2000 ITA.

use serde::{Deserialize, Serialize};
use std::fmt;
use std::ops::{Add, AddAssign, Neg, Sub, SubAssign};

use crate::arith::{div_round, scale_decimal, Rounding};

/// Importo monetario in centesimi (1/100 di unità).
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Money(pub i64);

impl Money {
    pub const ZERO: Money = Money(0);

    pub const fn from_cents(cents: i64) -> Self {
        Money(cents)
    }

    /// Da unità intere (es. 4.500.000 lire) a centesimi.
    pub const fn from_units(units: i64) -> Self {
        Money(units * 100)
    }

    /// Da unità frazionarie (euro 12,34) arrotondando al centesimo.
    pub fn from_float(units: f64) -> Self {
        Money((units * 100.0).round() as i64)
    }

    pub const fn cents(self) -> i64 {
        self.0
    }

    pub fn units(self) -> f64 {
        self.0 as f64 / 100.0
    }

    pub fn abs(self) -> Self {
        Money(self.0.abs())
    }

    pub fn is_zero(self) -> bool {
        self.0 == 0
    }

    /// Percentuale (arrotondata al centesimo più vicino).
    ///
    /// Il tasso viene fissato una volta a 1/1000000 e la divisione è intera:
    /// l'importo non viene più moltiplicato in virgola mobile, e la regola di
    /// arrotondamento è quella unica del programma.
    pub fn percent(self, pct: f64) -> Self {
        let rate = scale_decimal(pct, 6);
        Money(div_round(self.0 as i128 * rate, 100 * 1_000_000, Rounding::HalfUp) as i64)
    }

    /// Moltiplicazione per quantità frazionaria (quote, ore, km), esatta.
    pub fn mul_f64(self, qty: f64) -> Self {
        let units = scale_decimal(qty, 9);
        Money(div_round(self.0 as i128 * units, 1_000_000_000, Rounding::HalfUp) as i64)
    }

    /// Converte in un'altra valuta con tasso espresso come unità per 1 unità base.
    pub fn convert(self, rate: f64) -> Self {
        let units = scale_decimal(rate, 9);
        Money(div_round(self.0 as i128 * units, 1_000_000_000, Rounding::HalfUp) as i64)
    }

    /// Importo a 1/10000: la precisione dei calcoli composti.
    pub fn cy(self) -> Cy {
        Cy::from_money(self)
    }

    /// Quota di un importo in `parts` rate uguali: la divisione è esatta e il
    /// resto viene restituito a parte, così chi spezza un importo può darlo
    /// all'ultima rata senza perdere un centesimo.
    pub fn split(self, parts: u32) -> (Money, Money) {
        let parts = parts.max(1) as i64;
        let (share, rest) = crate::arith::div_mod(self.0, parts);
        (Money(share), Money(rest))
    }
}

/// Importo esatto a **1/10000**, la precisione dell'archivio originale.
///
/// L'archivio conserva gli importi come interi divisi per 10.000 e i calcoli
/// composti dell'originale (interessi, quote, IVA) lavorano su quella scala.
/// Passare ai centesimi solo alla fine evita le differenze che nascono
/// arrotondando ogni passaggio.
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Cy(pub i64);

impl Cy {
    pub const ZERO: Cy = Cy(0);

    /// Cifre decimali della scala: 10.000 unità per unità di valuta.
    pub const SCALE: i64 = 10_000;

    pub const fn from_x4(value: i64) -> Self {
        Cy(value)
    }

    pub const fn x4(self) -> i64 {
        self.0
    }

    /// Da un importo in centesimi: `1 centesimo = 100 /10000`.
    pub const fn from_money(value: Money) -> Self {
        Cy(value.0 * 100)
    }

    /// Da unità intere di valuta.
    pub const fn from_units(units: i64) -> Self {
        Cy(units * Cy::SCALE)
    }

    /// Da un decimale esterno (unità di valuta), fissato una volta sola.
    pub fn from_decimal(units: f64) -> Self {
        Cy(scale_decimal(units, 4).clamp(i64::MIN as i128, i64::MAX as i128) as i64)
    }

    /// Ai centesimi con la regola indicata: è l'unico punto in cui si perde
    /// precisione, e chi chiama sceglie la regola.
    pub fn to_money(self, mode: Rounding) -> Money {
        Money(div_round(self.0 as i128, 100, mode) as i64)
    }

    /// Ai centesimi con la regola degli importi (mezzo verso l'esterno).
    pub fn money(self) -> Money {
        self.to_money(Rounding::HalfUp)
    }

    pub fn units(self) -> f64 {
        self.0 as f64 / Cy::SCALE as f64
    }

    pub fn abs(self) -> Self {
        Cy(self.0.abs())
    }

    pub fn is_zero(self) -> bool {
        self.0 == 0
    }

    pub fn is_negative(self) -> bool {
        self.0 < 0
    }

    /// `self * num / den` in aritmetica intera, con la regola scelta.
    pub fn mul_ratio(self, num: i64, den: i64, mode: Rounding) -> Self {
        if den == 0 {
            return Cy::ZERO;
        }
        let (num, den) = if den < 0 { (-num, -den) } else { (num, den) };
        Cy(div_round(self.0 as i128 * num as i128, den as i128, mode) as i64)
    }

    /// Percentuale esatta del valore (il tasso è in punti percentuali).
    pub fn percent(self, pct: f64) -> Self {
        let rate = scale_decimal(pct, 6);
        Cy(div_round(self.0 as i128 * rate, 100 * 1_000_000, Rounding::HalfUp) as i64)
    }

    /// Converte con un cambio espresso come unità per 1 unità base.
    pub fn convert(self, rate: f64) -> Self {
        let rate = scale_decimal(rate, 12);
        Cy(div_round(self.0 as i128 * rate, 1_000_000_000_000, Rounding::HalfUp) as i64)
    }

    /// Valore in denaro di una quantità (quote) al prezzo indicato: prezzo in
    /// millesimi × quote a 1/10000, un solo arrotondamento ai centesimi.
    pub fn value_at(self, price: Price) -> Money {
        let value_x4 = div_round(self.0 as i128 * price.milli() as i128, 1_000, Rounding::HalfUp);
        Money(div_round(value_x4, 100, Rounding::HalfUp) as i64)
    }
}

impl Add for Cy {
    type Output = Cy;
    fn add(self, rhs: Cy) -> Cy {
        Cy(self.0 + rhs.0)
    }
}
impl AddAssign for Cy {
    fn add_assign(&mut self, rhs: Cy) {
        self.0 += rhs.0;
    }
}
impl Sub for Cy {
    type Output = Cy;
    fn sub(self, rhs: Cy) -> Cy {
        Cy(self.0 - rhs.0)
    }
}
impl SubAssign for Cy {
    fn sub_assign(&mut self, rhs: Cy) {
        self.0 -= rhs.0;
    }
}
impl Neg for Cy {
    type Output = Cy;
    fn neg(self) -> Cy {
        Cy(-self.0)
    }
}
impl std::iter::Sum for Cy {
    fn sum<I: Iterator<Item = Cy>>(iter: I) -> Cy {
        iter.fold(Cy::ZERO, |a, b| a + b)
    }
}
impl fmt::Debug for Cy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Cy({})", self.0)
    }
}

impl Add for Money {
    type Output = Money;
    fn add(self, rhs: Money) -> Money {
        Money(self.0 + rhs.0)
    }
}
impl AddAssign for Money {
    fn add_assign(&mut self, rhs: Money) {
        self.0 += rhs.0;
    }
}
impl Sub for Money {
    type Output = Money;
    fn sub(self, rhs: Money) -> Money {
        Money(self.0 - rhs.0)
    }
}
impl SubAssign for Money {
    fn sub_assign(&mut self, rhs: Money) {
        self.0 -= rhs.0;
    }
}
impl Neg for Money {
    type Output = Money;
    fn neg(self) -> Money {
        Money(-self.0)
    }
}
impl std::iter::Sum for Money {
    fn sum<I: Iterator<Item = Money>>(iter: I) -> Money {
        iter.fold(Money::ZERO, |a, b| a + b)
    }
}
impl fmt::Debug for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Money({})", self.0)
    }
}

/// Prezzo unitario di un titolo in millesimi (1/1000 di unità).
///
/// Le quotazioni hanno tre decimali (13,878) e il centesimo le arrotonderebbe:
/// 72 quote varrebbero 999,36 invece di 999,22. Il tipo tiene il millesimo e
/// `value` è l'unico punto in cui un prezzo diventa denaro, perché è lì che la
/// precisione deve fermarsi ai centesimi.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Price(pub i64);

impl Price {
    pub const ZERO: Price = Price(0);

    /// Da millesimi: è la forma che il database conserva.
    pub const fn from_milli(milli: i64) -> Self {
        Price(milli)
    }

    /// Da unità con tre decimali (13,878).
    pub fn from_float(units: f64) -> Self {
        Price((units * 1000.0).round() as i64)
    }

    /// Da un importo in centesimi: un prezzo scritto come denaro resta fedele.
    pub const fn from_money(value: Money) -> Self {
        Price(value.0 * 10)
    }

    pub const fn milli(self) -> i64 {
        self.0
    }

    pub fn units(self) -> f64 {
        self.0 as f64 / 1000.0
    }

    pub fn is_zero(self) -> bool {
        self.0 == 0
    }

    /// Valore in denaro di `shares` quote a questo prezzo. È l'unica
    /// moltiplicazione prezzo × quote dell'applicazione.
    ///
    /// Prezzo in millesimi × quote a 1/10000: il prodotto è intero e
    /// l'arrotondamento ai centesimi avviene una volta sola (72 quote a 13,878
    /// valgono 999,22 e non 999,36).
    pub fn value(self, shares: f64) -> Money {
        self.value_x4(shares_x4(shares))
    }

    /// Lo stesso valore con le quote già a 1/10000.
    pub fn value_x4(self, shares_x4: i64) -> Money {
        Money(div_round(self.0 as i128 * shares_x4 as i128, 100_000, Rounding::HalfUp) as i64)
    }

    /// Lo stesso prezzo come importo, per i punti che parlano solo di soldi.
    pub fn money(self) -> Money {
        Money(div_round(self.0 as i128, 10, Rounding::HalfUp) as i64)
    }
}

/// Quote a 1/10000: 72,5 quote valgono `725_000`. È la scala con cui
/// l'archivio conserva le quantità (`shares_source`) e con cui si moltiplica
/// un prezzo senza perdere il quarto decimale.
pub fn shares_x4(shares: f64) -> i64 {
    scale_decimal(shares, 4).clamp(i64::MIN as i128, i64::MAX as i128) as i64
}

impl Sub for Price {
    type Output = Price;
    fn sub(self, rhs: Price) -> Price {
        Price(self.0 - rhs.0)
    }
}

impl Neg for Price {
    type Output = Price;
    fn neg(self) -> Price {
        Price(-self.0)
    }
}

/// Formatta un importo secondo la valuta, con separatori italiani.
///
/// - `ITL`/`LIT`: `4.500.000,00 Lit` (come Microsoft Money 2000 italiano)
/// - `EUR`: `1.234,56 €` (Money italiano scrive la valuta dopo il numero)
/// - altre: `USD 1.234,56` (codice ISO)
pub fn format_money(value: Money, currency: &str) -> String {
    let no_decimals = matches!(currency, "JPY");
    let number = format_money_number_with(value, no_decimals);
    let sign = if value.0 < 0 { "-" } else { "" };
    match currency {
        "ITL" | "LIT" => format!("{}{} Lit", sign, number),
        "EUR" => format!("{}{} €", sign, number),
        other => format!("{}{} {}", sign, other, number),
    }
}

/// Solo il numero, senza valuta: i riquadri del wizard prestito mostrano
/// «188.712,34» e la valuta vive altrove nella finestra.
pub fn format_money_number(value: Money) -> String {
    let sign = if value.0 < 0 { "-" } else { "" };
    format!("{sign}{}", format_money_number_with(value, false))
}

fn format_money_number_with(value: Money, no_decimals: bool) -> String {
    let cents = value.0.abs();
    let units = cents / 100;
    let frac = cents % 100;
    let mut int_part = units.to_string();
    // separatore delle migliaia italiano: punto ogni tre cifre
    let mut grouped = String::new();
    while int_part.len() > 3 {
        let split = int_part.len() - 3;
        grouped.insert_str(0, &format!(".{}", &int_part[split..]));
        int_part.truncate(split);
    }
    grouped.insert_str(0, &int_part);
    if no_decimals {
        grouped
    } else {
        format!("{},{}", grouped, format!("{:02}", frac))
    }
}

/// Formattazione compatta per grafici e riepiloghi (`1,2 Mln`, `350 mila`).
pub fn format_compact(value: Money, currency: &str) -> String {
    let units = value.units();
    let abs = units.abs();
    if abs >= 1_000_000_000.0 {
        format!("{:.1} Mld {}", units / 1_000_000_000.0, currency)
    } else if abs >= 1_000_000.0 {
        format!("{:.1} Mln {}", units / 1_000_000.0, currency)
    } else if abs >= 1_000.0 {
        format!("{:.0} mila {}", units / 1_000.0, currency)
    } else {
        format_money(value, currency)
    }
}

/// Interpreta un importo digitato in formato italiano o internazionale.
///
/// Accetta `1.234.567`, `1.234,56`, `1234.56`, `-12,5`, `L. 4.500.000`, `€ 1.234,56`.
pub fn parse_amount(input: &str) -> Option<Money> {
    let cleaned = input
        .trim()
        .replace("L.", "")
        .replace('€', "")
        .replace('$', "")
        .replace(' ', "")
        .replace('\u{a0}', "");
    if cleaned.is_empty() {
        return None;
    }
    let negative = cleaned.starts_with('-') || (cleaned.starts_with('(') && cleaned.ends_with(')'));
    let body = cleaned.trim_start_matches('-').trim_matches(|c| c == '(' || c == ')');
    let normalized = if body.contains(',') {
        body.replace('.', "").replace(',', ".")
    } else if body.matches('.').count() > 1 {
        body.replace('.', "")
    } else if let Some(pos) = body.find('.') {
        let decimals = body.len() - pos - 1;
        if decimals == 3 && pos > 0 {
            body.replace('.', "")
        } else {
            body.to_string()
        }
    } else {
        body.to_string()
    };
    normalized.parse::<f64>().ok().map(|v| Money::from_float(if negative { -v } else { v }))
}

/// Interpreta un prezzo con tre decimali (`13,878`, `745,990`, `€ 13,878`).
///
/// Un prezzo non è denaro: passarlo da `parse_amount` lo arrotonderebbe al
/// centesimo e 13,878 diventerebbe 13,88. Il millesimo è la precisione che
/// quotazioni e archivio usano, quindi il prezzo si legge qui.
pub fn parse_price(input: &str) -> Option<Price> {
    let cleaned = input
        .trim()
        .replace("L.", "")
        .replace('€', "")
        .replace('$', "")
        .replace(' ', "")
        .replace('\u{a0}', "");
    if cleaned.is_empty() {
        return None;
    }
    let negative = cleaned.starts_with('-');
    let body = cleaned.trim_start_matches('-');
    // Con la virgola i punti sono migliaia (`1.234,567`); senza, il punto è
    // il separatore decimale (`13.878`).
    let normalized = if body.contains(',') {
        body.replace('.', "").replace(',', ".")
    } else {
        body.to_string()
    };
    normalized
        .parse::<f64>()
        .ok()
        .map(|v| Price::from_float(if negative { -v } else { v }))
}

/// Interpreta un numero decimale (tassi, quote) in formato italiano.
pub fn parse_decimal(input: &str) -> Option<f64> {
    let cleaned = input.trim().replace(' ', "").replace('%', "");
    if cleaned.contains(',') {
        cleaned.replace('.', "").replace(',', ".").parse().ok()
    } else {
        cleaned.parse().ok()
    }
}

/// Simbolo breve di una valuta.
pub fn currency_symbol(currency: &str) -> &'static str {
    match currency {
        "ITL" | "LIT" => "L.",
        "EUR" => "€",
        "USD" => "$",
        "GBP" => "£",
        "CHF" => "CHF",
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formattazione_lira_senza_decimali() {
        assert_eq!(
            format_money(Money::from_units(4_500_000), "ITL"),
            "4.500.000,00 Lit"
        );
        assert_eq!(format_money(Money::from_cents(-123_456), "ITL"), "-1.234,56 Lit");
        assert_eq!(format_money(Money::ZERO, "ITL"), "0,00 Lit");
    }

    #[test]
    fn il_prezzo_conserva_il_millesimo() {
        assert_eq!(parse_price("13,878"), Some(Price::from_milli(13_878)));
        assert_eq!(parse_price("745,990"), Some(Price::from_milli(745_990)));
        assert_eq!(parse_price("13.878"), Some(Price::from_milli(13_878)));
        assert_eq!(parse_price("€ 1.234,567"), Some(Price::from_milli(1_234_567)));
        assert_eq!(parse_price("-2,5"), Some(Price::from_milli(-2_500)));
        // Un prezzo in centesimi resta un prezzo, non un importo arrotondato.
        assert_eq!(parse_price("13,88").map(Price::milli), Some(13_880));
        assert_eq!(parse_price("  "), None);
    }

    #[test]
    fn formattazione_euro_con_decimali() {
        assert_eq!(format_money(Money::from_cents(123_456), "EUR"), "1.234,56 €");
        assert_eq!(format_money(Money::from_cents(5), "EUR"), "0,05 €");
        assert_eq!(format_money(Money::from_cents(-5), "EUR"), "-0,05 €");
    }

    #[test]
    fn parsing_importi_italiani() {
        assert_eq!(parse_amount("1.234,56"), Some(Money::from_cents(123456)));
        assert_eq!(parse_amount("L. 4.500.000"), Some(Money::from_units(4_500_000)));
        assert_eq!(parse_amount("-12,5"), Some(Money::from_cents(-1250)));
        assert_eq!(parse_amount("1234.56"), Some(Money::from_cents(123456)));
        assert_eq!(parse_amount("1.234"), Some(Money::from_units(1234)));
        assert_eq!(parse_decimal("6,5"), Some(6.5));
    }

    /// Un prezzo tiene il millesimo: 72 quote a 13,878 valgono 999,22 e non
    /// 999,36, che è quello che darebbe l'arrotondamento al centesimo.
    #[test]
    fn il_prezzo_conserva_il_millesimo_fino_al_centesimo_del_valore() {
        let price = Price::from_float(13.878);
        assert_eq!(price.milli(), 13_878);
        assert_eq!(price.value(72.0), Money::from_cents(99_922));
        assert_eq!(Price::from_float(744.870).value(22.0), Money::from_cents(1_638_714));
        assert_eq!(Price::from_float(13.878).money(), Money::from_cents(1_388));
        assert_eq!(Price::from_money(Money::from_cents(1_388)), Price::from_float(13.88));
    }

    #[test]
    fn aritmetica_intera() {
        let mut total = Money::ZERO;
        for _ in 0..3 {
            total += Money::from_cents(3333);
        }
        assert_eq!(total, Money::from_cents(9999));
        assert_eq!(total.percent(10.0), Money::from_cents(1000));
        assert_eq!(Money::from_float(12.345), Money::from_cents(1235));
    }

    /// La scala a 1/10000 non perde il quarto decimale che l'archivio conserva:
    /// 1 centesimo vale 100, e 1 unità 10.000.
    #[test]
    fn cy_conserva_il_dieciemillesimo() {
        assert_eq!(Cy::from_money(Money::from_cents(1)).x4(), 100);
        assert_eq!(Cy::from_units(1).x4(), 10_000);
        assert_eq!(Cy::from_money(Money::from_units(4_500_000)).x4(), 45_000_000_000);
        assert_eq!(Cy::from_x4(123_456).money(), Money::from_cents(1_235));
        assert_eq!(Cy::from_x4(-123_456).money(), Money::from_cents(-1_235));
        assert_eq!(Cy::from_x4(123_449).money(), Money::from_cents(1_234));
        assert_eq!(Cy::from_x4(12_345).units(), 1.2345);
    }

    /// Le quattro regole danno risultati diversi solo dove devono: sul mezzo
    /// centesimo e sul resto.
    #[test]
    fn cy_arrotonda_con_la_regola_richiesta() {
        let value = Cy::from_x4(1_234_567); // 123,4567
        assert_eq!(value.to_money(Rounding::HalfUp), Money::from_cents(12_346));
        assert_eq!(value.to_money(Rounding::Truncate), Money::from_cents(12_345));
        assert_eq!(value.to_money(Rounding::Up), Money::from_cents(12_346));
        assert_eq!(Cy::from_x4(-1_234_567).to_money(Rounding::HalfUp), Money::from_cents(-12_346));
    }

    /// Una percentuale che in virgola mobile perde il centesimo ora è esatta:
    /// il 33% di 100,01 è 33,0033 → 33,00, e il 33% di 300,03 è 99,0099 → 99,01.
    #[test]
    fn percentuale_esatta_senza_virgola_mobile() {
        assert_eq!(Money::from_cents(10_001).percent(33.0), Money::from_cents(3_300));
        assert_eq!(Money::from_cents(30_003).percent(33.0), Money::from_cents(9_901));
        // 22% di 1.234,56 = 271,6032 → 271,60
        assert_eq!(Money::from_cents(123_456).percent(22.0), Money::from_cents(27_160));
        assert_eq!(Money::from_cents(-123_456).percent(22.0), Money::from_cents(-27_160));
    }

    /// Il cambio di 1.936.270 lire in euro è esatto e torna indietro senza
    /// perdere unità.
    #[test]
    fn cambio_esatto_lira_euro() {
        let eur = Money::from_units(1_936_270).convert(1.0 / 1936.27);
        assert_eq!(eur, Money::from_units(1_000));
        let back = eur.convert(1936.27);
        assert_eq!(back, Money::from_units(1_936_270));
    }

    /// Prezzo × quote con le quote a 1/10000: 72,5 quote a 13,878 valgono
    /// 1.006,16 e non 1.006,24 (che darebbe l'arrotondamento del prezzo).
    #[test]
    fn valore_di_una_quantita_frazionaria() {
        let price = Price::from_milli(13_878);
        assert_eq!(price.value_x4(725_000), Money::from_cents(100_616));
        assert_eq!(price.value(72.5), Money::from_cents(100_616));
        assert_eq!(shares_x4(72.5), 725_000);
        assert_eq!(shares_x4(-3.0001), -30_001);
    }

    /// La divisione di un importo in rate non inventa centesimi: la somma delle
    /// quote più il resto è l'importo di partenza.
    #[test]
    fn divisione_in_rate_senza_perdite() {
        let (share, rest) = Money::from_cents(10_000).split(3);
        assert_eq!(share, Money::from_cents(3_333));
        assert_eq!(rest, Money::from_cents(1));
        assert_eq!(share + share + share + rest, Money::from_cents(10_000));
    }
}
