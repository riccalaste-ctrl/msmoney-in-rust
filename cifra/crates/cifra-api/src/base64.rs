//! Base64 standard (RFC 4648) per il contenuto dei documenti della cassaforte.
//!
//! Perché a mano: il contenuto viaggia in JSON fra interfaccia e motore e il
//! workspace non ha una dipendenza base64. L'implementazione è piccola, senza
//! tabelle di ricerca e verificata dai test qui sotto; l'alternativa (array di
//! numeri in JSON) triplicherebbe il payload.

const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Codifica i byte in base64 con padding `=`.
pub fn encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0];
        let b1 = chunk.get(1).copied().unwrap_or(0);
        let b2 = chunk.get(2).copied().unwrap_or(0);
        out.push(ALPHABET[(b0 >> 2) as usize] as char);
        out.push(ALPHABET[(((b0 & 0b11) << 4) | (b1 >> 4)) as usize] as char);
        out.push(if chunk.len() > 1 {
            ALPHABET[(((b1 & 0b1111) << 2) | (b2 >> 6)) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            ALPHABET[(b2 & 0b11_1111) as usize] as char
        } else {
            '='
        });
    }
    out
}

/// Decodifica base64. Gli spazi e gli accapo sono ignorati; il padding può
/// mancare. Un carattere fuori alfabeto è un errore.
pub fn decode(text: &str) -> Result<Vec<u8>, String> {
    let mut values: Vec<u8> = Vec::with_capacity(text.len());
    let mut padding = 0_usize;
    for ch in text.chars() {
        if ch.is_ascii_whitespace() {
            continue;
        }
        if ch == '=' {
            padding += 1;
            continue;
        }
        if padding > 0 {
            return Err("padding in mezzo al contenuto".to_string());
        }
        let index = ALPHABET
            .iter()
            .position(|byte| *byte as char == ch)
            .ok_or_else(|| format!("carattere non valido in base64: {ch}"))?;
        values.push(index as u8);
    }
    if padding > 2 {
        return Err("padding non valido".to_string());
    }
    if values.len() % 4 == 1 {
        return Err("lunghezza base64 non valida".to_string());
    }
    let mut out = Vec::with_capacity(values.len() * 3 / 4);
    for chunk in values.chunks(4) {
        let b0 = chunk[0];
        let b1 = *chunk.get(1).unwrap_or(&0);
        let b2 = *chunk.get(2).unwrap_or(&0);
        let b3 = *chunk.get(3).unwrap_or(&0);
        out.push((b0 << 2) | (b1 >> 4));
        if chunk.len() > 2 {
            out.push(((b1 & 0b1111) << 4) | (b2 >> 2));
        }
        if chunk.len() > 3 {
            out.push(((b2 & 0b11) << 6) | b3);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn casi_di_riferimento_rfc_4648() {
        assert_eq!(encode(b""), "");
        assert_eq!(encode(b"f"), "Zg==");
        assert_eq!(encode(b"fo"), "Zm8=");
        assert_eq!(encode(b"foo"), "Zm9v");
        assert_eq!(encode(b"foob"), "Zm9vYg==");
        assert_eq!(encode(b"fooba"), "Zm9vYmE=");
        assert_eq!(encode(b"foobar"), "Zm9vYmFy");
        for text in ["", "f", "fo", "foo", "foob", "fooba", "foobar"] {
            assert_eq!(decode(&encode(text.as_bytes())).unwrap(), text.as_bytes());
        }
    }

    #[test]
    fn un_pdf_finto_torna_identico() {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"%PDF-1.7\n");
        bytes.extend((0_u8..=255).cycle().take(5_000));
        let encoded = encode(&bytes);
        assert!(encoded
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || "+/=".contains(ch)));
        assert_eq!(decode(&encoded).unwrap(), bytes);
    }

    #[test]
    fn spazi_e_padding_mancante_sono_accettati() {
        assert_eq!(decode("Zm9v YmFy").unwrap(), b"foobar");
        assert_eq!(decode("Zm9v\nYmFy\n").unwrap(), b"foobar");
        assert_eq!(decode("Zg").unwrap(), b"f");
        assert_eq!(decode("Zm8").unwrap(), b"fo");
    }

    #[test]
    fn contenuto_non_valido_e_rifiutato() {
        assert!(decode("Zm9v!").is_err());
        assert!(decode("Z").is_err());
        assert!(decode("Zg==Zg==").is_err());
        assert!(decode("Zg===").is_err());
    }
}
