//! cheques.rs — stampa degli assegni ("Imposta assegni..." e "Stampa assegni").
//!
//! Microsoft Money 2000 stampava gli assegni su modulo continuo, con il numero
//! progressivo del libretto e l'importo ripetuto in cifre e in lettere. Qui la
//! stessa informazione viene impaginata in un PDF A4: un assegno per pagina, con
//! la matrice del libretto in alto e la ricevuta (matrice) in basso.
//!
//! Il modulo non conosce il database: riceve le impostazioni del libretto e le
//! righe già pronte, così la stampa è verificabile senza interfaccia grafica.

use crate::pdf::{truncate_to_width, PdfDoc};

/// Impostazioni del libretto d'assegni, salvate nel database.
#[derive(Clone, Debug, PartialEq)]
pub struct ChequeSettings {
    /// Nome della banca stampato in alto a sinistra.
    pub bank: String,
    /// Intestatario del conto corrente.
    pub holder: String,
    /// Coordinate bancarie (ABI/CAB o IBAN) mostrate sotto l'intestatario.
    pub account: String,
    /// Numero del primo assegno del libretto.
    pub start_number: u32,
    /// Testo fisso stampato nella riga del memo.
    pub memo: String,
}

impl Default for ChequeSettings {
    fn default() -> Self {
        ChequeSettings {
            bank: String::new(),
            holder: String::new(),
            account: String::new(),
            start_number: 1001,
            memo: String::new(),
        }
    }
}

impl ChequeSettings {
    /// Ricostruisce le impostazioni dalle coppie chiave/valore della tabella
    /// `settings`, ignorando le chiavi assenti o non numeriche.
    pub fn from_pairs(pairs: &[(String, String)]) -> Self {
        let mut s = ChequeSettings::default();
        for (key, value) in pairs {
            match key.as_str() {
                "cheque_bank" => s.bank = value.clone(),
                "cheque_holder" => s.holder = value.clone(),
                "cheque_account" => s.account = value.clone(),
                "cheque_start" => {
                    if let Ok(n) = value.trim().parse::<u32>() {
                        s.start_number = n;
                    }
                }
                "cheque_memo" => s.memo = value.clone(),
                _ => {}
            }
        }
        s
    }

    /// Coppie chiave/valore da scrivere nella tabella `settings`.
    pub fn to_pairs(&self) -> Vec<(String, String)> {
        vec![
            ("cheque_bank".to_string(), self.bank.clone()),
            ("cheque_holder".to_string(), self.holder.clone()),
            ("cheque_account".to_string(), self.account.clone()),
            ("cheque_start".to_string(), self.start_number.to_string()),
            ("cheque_memo".to_string(), self.memo.clone()),
        ]
    }
}

/// Un assegno da stampare.
#[derive(Clone, Debug)]
pub struct ChequeRow {
    pub number: u32,
    /// Data già formattata `gg/mm/aaaa`.
    pub date: String,
    pub payee: String,
    /// Importo in centesimi, sempre positivo.
    pub amount: i64,
    /// Importo in lettere già pronto, per esempio `millecinquecento/00`.
    pub amount_text: String,
    pub memo: String,
}

/// Formatta un importo in centesimi come cifra leggibile, senza simbolo.
fn amount_digits(cents: i64) -> String {
    let cents = cents.max(0);
    let units = cents / 100;
    let frac = cents % 100;
    let mut digits = String::new();
    let text = units.to_string();
    for (i, ch) in text.chars().enumerate() {
        if i > 0 && (text.len() - i) % 3 == 0 {
            digits.push('.');
        }
        digits.push(ch);
    }
    format!("{digits},{frac:02}")
}

/// PDF con un assegno per pagina: intestazione banca, numero, data, beneficiario,
/// importo in cifre e in lettere, memo, linea firma.
pub fn cheques_pdf(settings: &ChequeSettings, rows: &[ChequeRow]) -> Vec<u8> {
    let mut doc = PdfDoc::new("Assegni");
    let width = PdfDoc::WIDTH;
    let margin = PdfDoc::MARGIN;
    let inner = width - margin * 2.0;

    if rows.is_empty() {
        doc.heading("Assegni");
        doc.text("Nessun assegno da stampare.");
        return doc.finish();
    }

    let top = PdfDoc::HEIGHT - margin;
    for (index, row) in rows.iter().enumerate() {
        if index > 0 {
            doc.page_break();
        }

        // ---- matrice dell'assegno -------------------------------------
        let cheque_top = top - 40.0;
        let cheque_height = 250.0;
        let cheque_bottom = cheque_top - cheque_height;
        doc.rect(margin, cheque_bottom, inner, cheque_height, 0.35, 0.8);

        let left = margin + 12.0;
        let right = margin + inner - 12.0;

        let bank = if settings.bank.trim().is_empty() {
            "Banca"
        } else {
            settings.bank.trim()
        };
        doc.at(left, cheque_top - 22.0, bank, true, 13.0);
        doc.right(right, cheque_top - 22.0, &format!("Assegno n. {}", row.number), true, 11.0);
        doc.at(left, cheque_top - 38.0, &truncate_to_width(&settings.holder, 9.0, 300.0, false), false, 9.0);
        doc.at(left, cheque_top - 51.0, &truncate_to_width(&settings.account, 8.5, 300.0, false), false, 8.5);
        doc.right(right, cheque_top - 38.0, &format!("Data {}", row.date), false, 9.5);

        doc.line(left, cheque_top - 58.0, right, cheque_top - 58.0, 0.55, 0.5);

        // Beneficiario
        let payee_y = cheque_top - 82.0;
        doc.at(left, payee_y + 10.0, "Beneficiario", false, 7.5);
        let payee = truncate_to_width(&row.payee, 11.5, 320.0, false);
        doc.at(left, payee_y - 6.0, &payee, false, 11.5);
        doc.line(left, payee_y - 12.0, left + 330.0, payee_y - 12.0, 0.55, 0.5);

        // Importo in cifre, dentro il riquadro come nel modulo continuo.
        let box_w = 150.0;
        let box_h = 26.0;
        let box_x = right - box_w;
        let box_y = payee_y - 4.0;
        doc.rect(box_x, box_y, box_w, box_h, 0.45, 0.7);
        doc.right(box_x + box_w - 6.0, box_y + 8.0, &amount_digits(row.amount), true, 12.0);

        // Importo in lettere
        let words_y = payee_y - 40.0;
        doc.at(left, words_y + 9.0, "Importo in lettere", false, 7.5);
        let words = truncate_to_width(&row.amount_text, 10.5, inner - 24.0, false);
        doc.at(left, words_y - 5.0, &words, false, 10.5);

        // Memo e causale
        let memo_y = words_y - 34.0;
        doc.at(left, memo_y + 9.0, "Memo", false, 7.5);
        let memo = if row.memo.trim().is_empty() {
            settings.memo.trim()
        } else {
            row.memo.trim()
        };
        doc.at(left, memo_y - 5.0, &truncate_to_width(memo, 9.5, inner - 24.0, false), false, 9.5);

        // Firma
        let sign_y = cheque_bottom + 34.0;
        doc.line(right - 210.0, sign_y, right, sign_y, 0.45, 0.7);
        doc.right(right, sign_y - 11.0, "Firma", false, 7.5);

        // ---- matrice (ricevuta) ---------------------------------------
        let stub_top = cheque_bottom - 18.0;
        let stub_height = 74.0;
        let stub_bottom = stub_top - stub_height;
        doc.rect(margin, stub_bottom, inner, stub_height, 0.4, 0.7);
        doc.at(left, stub_top - 16.0, &format!("Assegno n. {}", row.number), true, 9.5);
        doc.right(right, stub_top - 16.0, &row.date, false, 9.0);
        doc.at(
            left,
            stub_top - 31.0,
            &truncate_to_width(&row.payee, 9.0, inner - 170.0, false),
            false,
            9.0,
        );
        doc.right(right, stub_top - 31.0, &amount_digits(row.amount), true, 9.5);
        doc.at(
            left,
            stub_top - 46.0,
            &truncate_to_width(memo, 8.0, inner - 24.0, false),
            false,
            8.0,
        );
        doc.at(left, stub_bottom + 8.0, &truncate_to_width(&settings.holder, 7.5, inner - 24.0, false), false, 7.5);

        // Piè di pagina con la progressione del libretto.
        doc.at(
            margin,
            margin - 12.0,
            &format!(
                "Assegno {} di {} · primo numero del libretto {}",
                index + 1,
                rows.len(),
                settings.start_number
            ),
            false,
            7.0,
        );
    }

    doc.finish()
}

/// Numeri italiani da 0 a 999 scritti in lettere.
fn under_1000(n: u32) -> String {
    const UNITS: [&str; 20] = [
        "zero",
        "uno",
        "due",
        "tre",
        "quattro",
        "cinque",
        "sei",
        "sette",
        "otto",
        "nove",
        "dieci",
        "undici",
        "dodici",
        "tredici",
        "quattordici",
        "quindici",
        "sedici",
        "diciassette",
        "diciotto",
        "diciannove",
    ];
    const TENS: [&str; 10] = [
        "", "", "venti", "trenta", "quaranta", "cinquanta", "sessanta", "settanta", "ottanta",
        "novanta",
    ];

    if n < 20 {
        return UNITS[n as usize].to_string();
    }
    if n < 100 {
        let t = (n / 10) as usize;
        let u = n % 10;
        let mut out = TENS[t].to_string();
        if u > 0 {
            // "ventuno", "ventotto": la vocale finale cade davanti a 1 e 8.
            if u == 1 || u == 8 {
                out.pop();
            }
            out.push_str(UNITS[u as usize]);
        }
        return out;
    }
    let h = n / 100;
    let rest = n % 100;
    let mut out = String::new();
    if h > 1 {
        out.push_str(UNITS[h as usize]);
    }
    out.push_str("cento");
    if rest > 0 {
        out.push_str(&under_1000(rest));
    }
    out
}

/// Numeri italiani in lettere fino a 999.999.999; oltre il limite il valore
/// viene riportato in cifre, perché nessun assegno lo raggiunge.
fn number_in_words(n: u64) -> String {
    if n > 999_999_999 {
        return n.to_string();
    }
    if n < 1000 {
        return under_1000(n as u32);
    }
    let millions = n / 1_000_000;
    let rest = n % 1_000_000;

    let mut out = String::new();
    if millions > 0 {
        if millions == 1 {
            out.push_str("un milione");
        } else {
            out.push_str(&number_in_words(millions));
            out.push_str(" milioni");
        }
    }
    if rest > 0 {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(&under_million(rest as u32));
    }
    out
}

/// Da 1 a 999.999: in italiano si scrive tutto attaccato, con "mila" al posto
/// di "mille" quando le migliaia sono più di una (2000 -> "duemila").
fn under_million(n: u32) -> String {
    let thousands = n / 1000;
    let units = n % 1000;
    let mut out = String::new();
    if thousands > 0 {
        if thousands == 1 {
            out.push_str("mille");
        } else {
            out.push_str(&under_1000(thousands));
            out.push_str("mila");
        }
    }
    if units > 0 {
        out.push_str(&under_1000(units));
    }
    out
}

/// Converte un importo in centesimi nella forma `<lettere>/<centesimi>` usata
/// sugli assegni italiani (es. 150000 -> "millecinquecento/00").
pub fn amount_in_words(cents: i64) -> String {
    let cents = cents.max(0);
    let whole = (cents / 100) as u64;
    let frac = cents % 100;
    format!("{}/{:02}", number_in_words(whole), frac)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numeri_in_lettere() {
        assert_eq!(number_in_words(0), "zero");
        assert_eq!(number_in_words(1), "uno");
        assert_eq!(number_in_words(21), "ventuno");
        assert_eq!(number_in_words(100), "cento");
        assert_eq!(number_in_words(101), "centouno");
        assert_eq!(number_in_words(1000), "mille");
        assert_eq!(number_in_words(2000), "duemila");
        assert_eq!(number_in_words(1_000_000), "un milione");
    }

    #[test]
    fn importi_con_centesimi() {
        assert_eq!(amount_in_words(150_000), "millecinquecento/00");
        assert_eq!(amount_in_words(0), "zero/00");
        assert_eq!(amount_in_words(123_456), "milleduecentotrentaquattro/56");
    }

    #[test]
    fn importi_negativi_azzerati() {
        assert_eq!(amount_in_words(-500), "zero/00");
    }

    #[test]
    fn impostazioni_round_trip() {
        let s = ChequeSettings {
            bank: "Banca d'Italia".into(),
            holder: "Mario Rossi".into(),
            account: "IT60 X054 2811 1010 0000 0123 456".into(),
            start_number: 1042,
            memo: "Affitto".into(),
        };
        let pairs = s.to_pairs();
        assert_eq!(ChequeSettings::from_pairs(&pairs), s);
        // Chiavi mancanti: restano i valori predefiniti.
        let d = ChequeSettings::from_pairs(&[]);
        assert_eq!(d.start_number, 1001);
        // Numero non numerico: si conserva il predefinito.
        let bad = ChequeSettings::from_pairs(&[("cheque_start".into(), "abc".into())]);
        assert_eq!(bad.start_number, 1001);
    }

    #[test]
    fn pdf_con_un_assegno() {
        let settings = ChequeSettings {
            bank: "Banca di Prova".into(),
            holder: "Mario Rossi".into(),
            account: "IT00 0000 0000 0000 0000 0000 000".into(),
            start_number: 1001,
            memo: "Canone".into(),
        };
        let rows = vec![ChequeRow {
            number: 1001,
            date: "18/10/2026".into(),
            payee: "Immobiliare Verdi".into(),
            amount: 150_000,
            amount_text: amount_in_words(150_000),
            memo: "Affitto ottobre".into(),
        }];
        let pdf = cheques_pdf(&settings, &rows);
        let text = String::from_utf8_lossy(&pdf);
        assert!(text.starts_with("%PDF-1.4"));
        assert!(text.contains("Assegno n. 1001"));
        assert!(text.contains("millecinquecento/00"));
        assert!(text.contains("%%EOF"));
    }

    #[test]
    fn pdf_senza_assegni() {
        let pdf = cheques_pdf(&ChequeSettings::default(), &[]);
        let text = String::from_utf8_lossy(&pdf);
        assert!(text.contains("Nessun assegno da stampare"));
    }
}
