//! ofx.rs — lettore di estratti conto OFX/QFX (OFX 1.x SGML e 2.x XML).
//!
//! Il parser non dipende da librerie XML: individua i blocchi `<STMTTRN>`,
//! estrae i tag noti e ignora il resto. Supporta i file SGML in cui i tag non
//! sono chiusi (il valore termina al successivo `<`) e i file XML con tag
//! chiusi. Gli importi diventano `Money` in centesimi interi.

use anyhow::{anyhow, Result};
use chrono::NaiveDate;

use crate::money::Money;

/// Movimento letto da un estratto conto OFX.
#[derive(Clone, Debug, Default)]
pub struct OfxTransaction {
    pub fitid: String,
    pub date: NaiveDate,
    pub amount: Money,
    pub payee: String,
    pub memo: String,
    pub check_number: String,
    pub trn_type: String,
}

/// Estratto conto OFX con le sue operazioni.
#[derive(Clone, Debug, Default)]
pub struct OfxStatement {
    pub bank_id: String,
    pub account_id: String,
    pub currency: String,
    pub transactions: Vec<OfxTransaction>,
}

/// Confronto case-insensitive senza allocare una copia del documento.
fn find_ci(hay: &str, needle: &str, from: usize) -> Option<usize> {
    let hb = hay.as_bytes();
    let nb = needle.as_bytes();
    if nb.is_empty() || hb.len() < nb.len() || from >= hb.len() {
        return None;
    }
    let last = hb.len() - nb.len();
    (from..=last).find(|&i| hb[i..i + nb.len()].eq_ignore_ascii_case(nb))
}

/// Valore del primo tag `<name>` nel blocco, senza dipendere dalla chiusura.
fn tag_value(block: &str, name: &str) -> Option<String> {
    let open = format!("<{name}");
    let at = find_ci(block, &open, 0)?;
    let after = at + open.len();
    // Salta eventuali attributi fino alla fine del tag di apertura.
    let gt = block.as_bytes()[after..]
        .iter()
        .position(|b| *b == b'>')?
        + after;
    let start = gt + 1;
    let rest = &block[start..];
    let end = rest.find('<').unwrap_or(rest.len());
    let value = rest[..end].trim();
    if value.is_empty() {
        None
    } else {
        Some(decode_entities(value))
    }
}

/// Decodifica le entità usate dagli estratti bancari.
fn decode_entities(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(pos) = rest.find('&') {
        out.push_str(&rest[..pos]);
        let tail = &rest[pos..];
        let Some(end) = tail.find(';') else {
            out.push_str(tail);
            return out;
        };
        let entity = &tail[1..end];
        let decoded = match entity {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            _ if entity.starts_with("#x") || entity.starts_with("#X") => {
                u32::from_str_radix(&entity[2..], 16).ok().and_then(char::from_u32)
            }
            _ if entity.starts_with('#') => entity[1..]
                .parse::<u32>()
                .ok()
                .and_then(char::from_u32),
            _ => None,
        };
        match decoded {
            Some(ch) => out.push(ch),
            None => out.push_str(&tail[..=end]),
        }
        rest = &tail[end + 1..];
    }
    out.push_str(rest);
    out
}

/// Interpreta la data OFX: `AAAAMMGG`, con orario e fuso opzionali.
fn parse_ofx_date(value: &str) -> Option<NaiveDate> {
    let digits: String = value
        .trim()
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    if digits.len() < 8 {
        return None;
    }
    let year: i32 = digits.get(0..4)?.parse().ok()?;
    let month: u32 = digits.get(4..6)?.parse().ok()?;
    let day: u32 = digits.get(6..8)?.parse().ok()?;
    NaiveDate::from_ymd_opt(year, month, day)
}

/// Interpreta un importo OFX (`-1234.56`, `1234,56`).
fn parse_ofx_amount(value: &str) -> Option<Money> {
    let cleaned = value.trim().replace(' ', "");
    if cleaned.is_empty() {
        return None;
    }
    // OFX usa il punto decimale, ma alcuni estratti italiani esportano
    // "1.234,56": in quel caso il punto è separatore delle migliaia.
    let normalized = if cleaned.contains(',') {
        if cleaned.contains('.') && cleaned.rfind(',') > cleaned.rfind('.') {
            cleaned.replace('.', "").replace(',', ".")
        } else {
            cleaned.replace(',', ".")
        }
    } else {
        cleaned
    };
    normalized.parse::<f64>().ok().map(Money::from_float)
}

/// Estrae tutti i blocchi `<STMTTRN>` restituendo (inizio, fine) del contenuto.
fn transaction_blocks(text: &str) -> Vec<(usize, usize)> {
    let mut blocks = Vec::new();
    let mut cursor = 0;
    while let Some(open) = find_ci(text, "<STMTTRN>", cursor) {
        let start = open + "<STMTTRN>".len();
        let close = find_ci(text, "</STMTTRN>", start).unwrap_or(text.len());
        let next = find_ci(text, "<STMTTRN>", start).unwrap_or(text.len());
        let end = close.min(next);
        if end > start {
            blocks.push((start, end));
        }
        cursor = if end > cursor { end + 1 } else { cursor + 1 };
        if cursor >= text.len() {
            break;
        }
    }
    blocks
}

/// Legge un estratto conto OFX/QFX.
pub fn parse(text: &str) -> Result<OfxStatement> {
    if !find_ci(text, "<OFX", 0).is_some() && !find_ci(text, "<STMTTRN>", 0).is_some() {
        return Err(anyhow!("file OFX non riconosciuto: manca l'intestazione <OFX>"));
    }
    let mut statement = OfxStatement {
        bank_id: tag_value(text, "BANKID").unwrap_or_default(),
        account_id: tag_value(text, "ACCTID").unwrap_or_default(),
        currency: tag_value(text, "CURDEF").unwrap_or_default(),
        transactions: Vec::new(),
    };
    for (start, end) in transaction_blocks(text) {
        let block = &text[start..end];
        let Some(date) = tag_value(block, "DTPOSTED").and_then(|v| parse_ofx_date(&v)) else {
            continue;
        };
        let Some(amount) = tag_value(block, "TRNAMT").and_then(|v| parse_ofx_amount(&v)) else {
            continue;
        };
        statement.transactions.push(OfxTransaction {
            fitid: tag_value(block, "FITID").unwrap_or_default(),
            date,
            amount,
            payee: tag_value(block, "NAME").unwrap_or_default(),
            memo: tag_value(block, "MEMO").unwrap_or_default(),
            check_number: tag_value(block, "CHECKNUM").unwrap_or_default(),
            trn_type: tag_value(block, "TRNTYPE").unwrap_or_default(),
        });
    }
    if statement.transactions.is_empty() {
        return Err(anyhow!(
            "nessuna operazione trovata nell'estratto conto OFX/QFX"
        ));
    }
    Ok(statement)
}

/// Scrive un estratto conto OFX 1.02 (SGML) con le operazioni del conto.
/// Il file è rileggibile da [`parse`] e dagli altri programmi di finanza
/// personale, quindi la riconciliazione può fare il giro completo.
pub fn export(
    db: &crate::storage::Db,
    path: &std::path::Path,
    account_id: i64,
    currency: &str,
) -> Result<usize> {
    use crate::model::TxFilter;

    let accounts = db.accounts()?;
    let account = accounts
        .iter()
        .find(|a| a.id == account_id)
        .or_else(|| accounts.first())
        .ok_or_else(|| anyhow!("nessun conto da esportare"))?;
    let mut views = db.transactions(&TxFilter {
        account_id: Some(account.id),
        ..Default::default()
    })?;
    views.sort_by_key(|v| (v.tx.date, v.tx.id));
    let escape = |s: &str| -> String {
        s.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace(['\r', '\n'], " ")
    };
    let today = chrono::Local::now().format("%Y%m%d").to_string();
    let mut out = String::from(
        "OFXHEADER:100\nDATA:OFXSGML\nVERSION:102\nSECURITY:NONE\nENCODING:USASCII\n\
CHARSET:1252\nCOMPRESSION:NONE\nOLDFILEUID:NONE\nNEWFILEUID:NONE\n\n<OFX>\n\
<SIGNONMSGSRSV1>\n<SONRS>\n<STATUS><CODE>0<SEVERITY>INFO</STATUS>\n",
    );
    out.push_str(&format!("<DTSERVER>{today}\n<LANGUAGE>ITA\n<FI><ORG>Money2000<FID>1000</FI>\n</SONRS>\n</SIGNONMSGSRSV1>\n"));
    out.push_str("<BANKMSGSRSV1>\n<STMTTRNRS>\n<TRNUID>1\n<STATUS><CODE>0<SEVERITY>INFO</STATUS>\n<STMTRS>\n");
    let currency = if currency.trim().is_empty() {
        "EUR"
    } else {
        currency.trim()
    };
    out.push_str(&format!("<CURDEF>{currency}\n"));
    out.push_str(&format!(
        "<BANKACCTFROM><BANKID>MONEY2000<ACCTID>{}</BANKACCTFROM>\n",
        escape(&account.name)
    ));
    let first = views.first().map(|v| v.tx.date);
    let last = views.last().map(|v| v.tx.date);
    if let (Some(from), Some(to)) = (first, last) {
        out.push_str(&format!(
            "<BANKTRANLIST>\n<DTSTART>{}\n<DTEND>{}\n",
            from.format("%Y%m%d"),
            to.format("%Y%m%d")
        ));
    } else {
        out.push_str(&format!("<BANKTRANLIST>\n<DTSTART>{today}\n<DTEND>{today}\n"));
    }
    for view in &views {
        let tx = &view.tx;
        out.push_str(&format!(
            "<STMTTRN><TRNTYPE>{}\n<DTPOSTED>{}\n<TRNAMT>{:.2}\n<FITID>M{}\n",
            if tx.amount.cents() < 0 { "DEBIT" } else { "CREDIT" },
            tx.date.format("%Y%m%d"),
            tx.amount.units(),
            tx.id
        ));
        if !tx.payee.trim().is_empty() {
            out.push_str(&format!("<NAME>{}\n", escape(&tx.payee)));
        }
        if !tx.memo.trim().is_empty() {
            out.push_str(&format!("<MEMO>{}\n", escape(&tx.memo)));
        }
        if !tx.number.trim().is_empty() {
            out.push_str(&format!("<CHECKNUM>{}\n", escape(&tx.number)));
        }
        out.push_str("</STMTTRN>\n");
    }
    out.push_str(&format!(
        "</BANKTRANLIST>\n<LEDGERBAL><BALAMT>{:.2}\n<DTASOF>{today}\n</LEDGERBAL>\n\
</STMTRS>\n</STMTTRNRS>\n</BANKMSGSRSV1>\n</OFX>\n",
        db.balance(account.id)?.units()
    ));
    std::fs::write(path, out)?;
    Ok(views.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SGML: &str = "OFXHEADER:100\nDATA:OFXSGML\nVERSION:102\n\n<OFX>\n\
<BANKMSGSRSV1><STMTTRNRS><STMTRS>\n<CURDEF>EUR\n\
<BANKACCTFROM><BANKID>12345<ACCTID>000123456</BANKACCTFROM>\n\
<BANKTRANLIST>\n\
<STMTTRN><TRNTYPE>DEBIT<DTPOSTED>20260402120000.000[-5:EST]<TRNAMT>-1250.40<FITID>FIT001<NAME>Bolletta luce<MEMO>Marzo</STMTTRN>\n\
<STMTTRN><TRNTYPE>CREDIT<DTPOSTED>20260405<TRNAMT>900.00<FITID>FIT002<NAME>Rimborso</STMTTRN>\n\
</BANKTRANLIST></STMTRS></STMTTRNRS></BANKMSGSRSV1></OFX>";

    const XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<OFX><BANKMSGSRSV1><STMTTRNRS><STMTRS>
<CURDEF>EUR</CURDEF>
<BANKACCTFROM><BANKID>999</BANKID><ACCTID>777</ACCTID></BANKACCTFROM>
<BANKTRANLIST>
<STMTTRN>
<TRNTYPE>CREDIT</TRNTYPE>
<DTPOSTED>20260131103000</DTPOSTED>
<TRNAMT>1500.25</TRNAMT>
<FITID>X1</FITID>
<NAME>Stipendio</NAME>
<MEMO>Gennaio</MEMO>
<CHECKNUM>42</CHECKNUM>
</STMTTRN>
</BANKTRANLIST></STMTRS></STMTTRNRS></BANKMSGSRSV1></OFX>"#;

    #[test]
    fn sgml_senza_tag_chiusi_e_fuso() {
        let stmt = parse(SGML).unwrap();
        assert_eq!(stmt.bank_id, "12345");
        assert_eq!(stmt.account_id, "000123456");
        assert_eq!(stmt.currency, "EUR");
        assert_eq!(stmt.transactions.len(), 2);
        let first = &stmt.transactions[0];
        assert_eq!(first.fitid, "FIT001");
        assert_eq!(first.date, NaiveDate::from_ymd_opt(2026, 4, 2).unwrap());
        assert_eq!(first.amount, Money::from_float(-1250.40));
        assert_eq!(first.payee, "Bolletta luce");
        assert_eq!(first.memo, "Marzo");
        assert_eq!(first.trn_type, "DEBIT");
    }

    #[test]
    fn xml_con_tag_chiusi() {
        let stmt = parse(XML).unwrap();
        assert_eq!(stmt.transactions.len(), 1);
        let t = &stmt.transactions[0];
        assert_eq!(t.date, NaiveDate::from_ymd_opt(2026, 1, 31).unwrap());
        assert_eq!(t.amount, Money::from_float(1500.25));
        assert_eq!(t.check_number, "42");
        assert_eq!(t.payee, "Stipendio");
    }

    #[test]
    fn importo_negativo_con_virgola() {
        assert_eq!(parse_ofx_amount("-12,50"), Some(Money::from_float(-12.5)));
        assert_eq!(parse_ofx_amount("1.234,56"), Some(Money::from_float(1234.56)));
        assert_eq!(parse_ofx_amount("abc"), None);
    }

    #[test]
    fn entita_html_decodificate() {
        let text = "<OFX><STMTTRN><DTPOSTED>20260501<TRNAMT>-10<FITID>E1\
<NAME>Bar &amp; Tabacchi &quot;Centro&quot;</NAME></STMTTRN></OFX>";
        let stmt = parse(text).unwrap();
        assert_eq!(stmt.transactions[0].payee, "Bar & Tabacchi \"Centro\"");
        assert_eq!(decode_entities("A&lt;B &#39;x&#x27;"), "A<B 'x'");
    }

    #[test]
    fn esportazione_rileggibile() {
        let db = crate::storage::Db::memory(true).unwrap();
        let account = db.accounts().unwrap().into_iter().next().unwrap();
        let path = std::env::temp_dir().join("money_ofx_export.ofx");
        let written = export(&db, &path, account.id, "ITL").unwrap();
        assert!(written > 0);
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("<CURDEF>ITL"));
        let stmt = parse(&text).unwrap();
        assert_eq!(stmt.transactions.len(), written);
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn testo_vuoto_restituisce_errore() {
        assert!(parse("").is_err());
        assert!(parse("<OFX><BANKTRANLIST></BANKTRANLIST></OFX>").is_err());
        let err = parse("<OFX></OFX>").unwrap_err().to_string();
        assert!(err.contains("nessuna operazione"));
    }
}
