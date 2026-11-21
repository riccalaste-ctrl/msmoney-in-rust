//! Traduzioni delle funzioni data di `inv7` usate dai moduli del guscio.
//!
//! Gli indirizzi sono quelli dell'immagine 32-bit; il comportamento è quello
//! del decompilato, compresa la tabella dei giorni e il limite d'anno 1899.

/// `inv7:600bd0ac` — giorni del mese.
///
/// L'originale legge una tabella di char a `g_szNA + mese + 3`; per febbraio
/// usa `_IsLeapYear`. La tabella è riprodotta per i mesi 0..13, che sono
/// quelli raggiungibili dai chiamanti osservati.
pub fn fn_600bd0ac(month: i32, year: i32) -> i32 {
    // La tabella originale porta 29 a febbraio; il ramo non bisestile
    // restituisce 28 prima di leggerla.
    const DAYS: [i8; 14] = [0, 31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31, 16];
    if month == 2 && fn_600bdcad(year) == 0 {
        return 28;
    }
    DAYS.get(month as usize).copied().unwrap_or(16) as i32
}

/// `inv7:600bdcad` — vero per gli anni bisestili.
pub fn fn_600bdcad(year: i32) -> u32 {
    if ((year % 100 == 0) || (year % 4 != 0)) && (year % 400 != 0) {
        0
    } else {
        1
    }
}

/// `inv7:600bd7d9` — valida anno, mese e giorno.
///
/// L'anno deve essere maggiore di 1899, il mese 1..12 e il giorno 1..giorni
/// del mese. Per il 29 febbraio il risultato è quello di `_IsLeapYear`, come
/// nell'originale.
pub fn fn_600bd7d9(year: i32, month: i32, day: i32) -> u32 {
    if year > 0x76b
        && month > 0
        && month < 13
        && day > 0
        && day <= fn_600bd0ac(month, year)
    {
        if month == 2 && day == 29 {
            return fn_600bdcad(year);
        }
        1
    } else {
        0
    }
}
