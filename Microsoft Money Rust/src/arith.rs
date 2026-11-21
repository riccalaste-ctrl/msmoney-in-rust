//! arith.rs — regola unica di divisione esatta e di arrotondamento.
//!
//! L'archivio originale conserva gli importi a 1/10000 e calcola con interi:
//! una divisione che perde il resto butta via la metà degli importi visibili.
//! Qui vivono le quattro regole che possono cambiare un centesimo, e nient'altro:
//!
//! - [`Rounding::HalfUp`] — mezzo verso l'esterno (0,5 → 1; −0,5 → −1): è la
//!   regola dell'originale, **provata con l'oracolo**. `_RoundToInt` di
//!   `inv7.ocx` (0x6006a5c3), chiamato con la firma `dr` su valori costruiti,
//!   restituisce `2,5 → 3`, `−2,5 → −3`, `2,4 → 2`, `2,6 → 3`, `3,5 → 4`,
//!   `4,5 → 5`, `0,5 → 1`, `−0,5 → −1`: dieci casi su dieci coincidono con
//!   questa regola, mentre `half_even` ne azzecca 5, `truncate` 3 e `up` 7
//!   (prova `proofs/calcoli/arith__half_up.json`). Il decompilato dice la
//!   stessa cosa: `trunc(x + 0,5)` per i positivi, `trunc(x − 0,5)` per i
//!   negativi. Gli archivi non bastavano — la rata della fixture esce identica
//!   con tutte e quattro le regole, i 69 totali di fattura sono riprodotti
//!   69/69 da tutte e quattro, e la scansione di 19.664 valori a 1/10000 in 8
//!   archivi ha trovato zero importi con resto 50 — ma la funzione esportata
//!   risponde a valori scelti apposta;
//! - [`Rounding::HalfEven`] — mezzo all'ultima cifra pari, per le medie;
//! - [`Rounding::Truncate`] — troncamento verso lo zero;
//! - [`Rounding::Up`] — somma `denominatore - 1` e tronca, come
//!   `RoundingHelper` (inv7:60019ac7, canale `up`): 1 su 3 → 1, ma −101 su 100
//!   → 0. Serve alle rate intere e ai mesi necessari, sempre positivi.
//!
//! Nessuna di queste funzioni passa da `f64`. L'unico punto in cui un decimale
//! esterno (tasso, percentuale, quantità) entra nel calcolo è
//! [`scale_decimal`], che lo fissa una volta sola come intero e da lì in poi
//! tutto è aritmetica intera su `i128`.

/// Le quattro regole di arrotondamento del programma.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rounding {
    /// Mezzo verso l'esterno: 2,5 → 3; −2,5 → −3. È `f64::round`.
    HalfUp,
    /// Mezzo verso la cifra pari: 2,5 → 2; 3,5 → 4.
    HalfEven,
    /// Verso lo zero: 2,9 → 2; −2,9 → −2.
    Truncate,
    /// Come l'originale: si somma `denominatore - 1` e si tronca verso lo
    /// zero, quindi 2,1 → 3 ma −1,01 → 0 (vedi `div_round`).
    Up,
}

impl Rounding {
    /// Nome stabile usato nelle prove (`proofs/calcoli/*.json`).
    pub fn name(self) -> &'static str {
        match self {
            Rounding::HalfUp => "half_up",
            Rounding::HalfEven => "half_even",
            Rounding::Truncate => "truncate",
            Rounding::Up => "up",
        }
    }

    /// Le quattro regole nell'ordine dell'enum: le prove le interrogano tutte.
    pub const ALL: [Rounding; 4] = [
        Rounding::HalfUp,
        Rounding::HalfEven,
        Rounding::Truncate,
        Rounding::Up,
    ];
}

/// Divisione intera con la regola scelta. Il denominatore è positivo: il segno
/// del numeratore decide quello del risultato, e l'arrotondamento è simmetrico
/// (l'originale non arrotonda «verso +∞» i numeri negativi).
///
/// # Panics
/// Se `denominator <= 0`: una divisione per zero è un errore di programma, non
/// un caso da gestire con un valore finto.
pub fn div_round(numerator: i128, denominator: i128, mode: Rounding) -> i128 {
    assert!(denominator > 0, "denominatore non positivo: {denominator}");
    // `Up` non si esprime come «quoziente + 1 sul valore assoluto»: l'originale
    // somma `denominatore - 1` al numeratore e poi tronca verso lo zero
    // (`RoundingHelper`, inv7:60019ac7, canale `up`). Misurato al passo 100:
    // 1 → 100, 101 → 200, 250 → 300, −1 → 0, −101 → 0, −201 → −100. Per i
    // negativi non è quindi «fuori dallo zero»: −101 resta 0, perché
    // `(−101 + 99) / 100` tronca a zero.
    if mode == Rounding::Up {
        let adjusted = numerator.saturating_add(denominator - 1);
        let negative = adjusted < 0;
        let value = (adjusted.unsigned_abs() / denominator as u128) as i128;
        return if negative { -value } else { value };
    }
    let negative = numerator < 0;
    let magnitude = numerator.unsigned_abs();
    let denominator = denominator as u128;
    let quotient = magnitude / denominator;
    let remainder = magnitude % denominator;
    let away = match mode {
        Rounding::Truncate => false,
        // Gestito prima della divisione: qui non può arrivare.
        Rounding::Up => false,
        Rounding::HalfUp => remainder * 2 >= denominator,
        Rounding::HalfEven => {
            let twice = remainder * 2;
            twice > denominator || (twice == denominator && quotient % 2 == 1)
        }
    };
    let value = quotient + u128::from(away);
    let value = value as i128;
    if negative {
        -value
    } else {
        value
    }
}

/// Fissa un decimale esterno su una scala intera (`digits` cifre), con la
/// regola half-up.
///
/// È la frontiera fra il mondo dell'utente (un tasso scritto `5`, una quota
/// `72`,5, un cambio `1936,27`) e quello del calcolo. Tutto ciò che segue è
/// intero: nessun importo viene più moltiplicato in virgola mobile.
pub fn scale_decimal(value: f64, digits: u32) -> i128 {
    if !value.is_finite() {
        return 0;
    }
    let factor = 10i128.pow(digits);
    let scaled = value * factor as f64;
    // `f64::round` è half-up verso l'esterno, la stessa regola di `HalfUp`.
    if scaled >= i128::MAX as f64 {
        i128::MAX
    } else if scaled <= i128::MIN as f64 {
        i128::MIN
    } else {
        scaled.round() as i128
    }
}

/// Arrotonda un intero al multiplo di `step` più vicino (half-up, segno
/// conservato). È l'arrotondamento del «Budget automatico» originale
/// (nessuno, cento, mille, diecimila lire).
pub fn round_to_step(value: i64, step: i64) -> i64 {
    if step <= 1 {
        return value;
    }
    (div_round(value as i128, step as i128, Rounding::HalfUp) * step as i128) as i64
}

/// Resto della divisione fra due interi con il segno del dividendo, la
/// definizione che serve a spezzare un importo in rate uguali senza perdere
/// centesimi.
pub fn div_mod(value: i64, parts: i64) -> (i64, i64) {
    assert!(parts > 0, "numero di parti non positivo: {parts}");
    let quotient = div_round(value as i128, parts as i128, Rounding::Truncate) as i64;
    (quotient, value - quotient * parts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mezzo_verso_l_esterno_anche_negativo() {
        assert_eq!(div_round(5, 2, Rounding::HalfUp), 3);
        assert_eq!(div_round(-5, 2, Rounding::HalfUp), -3);
        assert_eq!(div_round(4, 2, Rounding::HalfUp), 2);
        assert_eq!(div_round(-4, 2, Rounding::HalfUp), -2);
        // Sotto il mezzo non si sale: 4,9 su 10 resta 0.
        assert_eq!(div_round(49, 100, Rounding::HalfUp), 0);
        assert_eq!(div_round(50, 100, Rounding::HalfUp), 1);
    }

    #[test]
    fn mezzo_alla_cifra_pari() {
        assert_eq!(div_round(5, 2, Rounding::HalfEven), 2);
        assert_eq!(div_round(7, 2, Rounding::HalfEven), 4);
        assert_eq!(div_round(-5, 2, Rounding::HalfEven), -2);
        assert_eq!(div_round(-7, 2, Rounding::HalfEven), -4);
        assert_eq!(div_round(51, 100, Rounding::HalfEven), 1);
        assert_eq!(div_round(49, 100, Rounding::HalfEven), 0);
    }

    #[test]
    fn troncamento_e_sempre_fuori() {
        assert_eq!(div_round(29, 10, Rounding::Truncate), 2);
        assert_eq!(div_round(-29, 10, Rounding::Truncate), -2);
        assert_eq!(div_round(29, 10, Rounding::Up), 3);
        // L'originale somma `denominatore - 1` e tronca: −29 + 9 = −20 → −2.
        assert_eq!(div_round(-29, 10, Rounding::Up), -2);
        assert_eq!(div_round(30, 10, Rounding::Up), 3, "senza resto non si sale");
    }

    #[test]
    fn scala_decimale_fissa_una_volta_sola() {
        assert_eq!(scale_decimal(1936.27, 6), 1_936_270_000);
        assert_eq!(scale_decimal(5.0, 6), 5_000_000);
        assert_eq!(scale_decimal(0.787564, 6), 787_564);
        assert_eq!(scale_decimal(72.5, 4), 725_000);
        assert_eq!(scale_decimal(-1.2345, 4), -12_345);
        assert_eq!(scale_decimal(f64::NAN, 4), 0);
    }

    #[test]
    fn arrotondamento_al_multiplo() {
        assert_eq!(round_to_step(10_473_000, 10_000), 10_470_000);
        assert_eq!(round_to_step(10_500_000, 10_000), 10_500_000);
        assert_eq!(round_to_step(-240_000, 100_000), -200_000);
        assert_eq!(round_to_step(123, 0), 123, "passo nullo: nessun arrotondamento");
        assert_eq!(round_to_step(150, 100), 200, "mezzo verso l'esterno");
    }

    #[test]
    fn divisione_con_resto_conserva_il_segno() {
        assert_eq!(div_mod(10, 3), (3, 1));
        assert_eq!(div_mod(-10, 3), (-3, -1));
        assert_eq!(div_mod(9, 3), (3, 0));
    }

    /// La regola half-up deve coincidere con quella che l'applicazione usava
    /// (`f64::round`) su tutti i mezzi centesimi: nessuna regressione.
    #[test]
    fn half_up_coincide_con_il_round_del_libreria() {
        for value in -10_000i64..=10_000 {
            let cents = value as f64 / 100.0;
            assert_eq!(
                div_round(value as i128, 100, Rounding::HalfUp),
                cents.round() as i128,
                "valore {value}"
            );
        }
    }
}
