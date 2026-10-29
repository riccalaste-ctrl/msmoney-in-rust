//! mny_crypt.rs — cifratura MSISAM dei file `.mny` protetti da password.
//!
//! Porting Rust di `MSISAMCryptCodecHandler` (Jackcess Encrypt), senza
//! dipendenze esterne: maschera dell'header, digest MD5/SHA-1 della password
//! UTF-16LE, verifica RC4 e RC4 per pagina delle prime 14 pagine.
//!
//! Il file non viene mai eseguito: viene solo decifrato in memoria per poterlo
//! leggere. La stessa funzione permette di cifrare una copia, così l'import
//! può leggere sia i file in chiaro sia quelli protetti.

use std::fmt;

pub const PAGE_SIZE: usize = 4096;
/// Sale di 8 byte nell'header in chiaro.
pub const SALT_OFFSET: usize = 0x72;
/// Flag di cifratura (0x06) e algoritmo (0x20 = SHA-1).
pub const ENCRYPTION_FLAGS_OFFSET: usize = 0x298;
/// Inizio del blocco di verifica della password.
pub const CRYPT_CHECK_START: usize = 0x2E9;
/// Le prime 14 pagine (dopo l'header) sono cifrate.
pub const MAX_ENCRYPTED_PAGE: usize = 0xE;
const USE_SHA1: u8 = 0x20;
const MASK_OFFSET: usize = 0x18;

/// Maschera dell'header MSISAM (Jackcess `JetFormat.BASE_HEADER_MASK`).
const HEADER_MASK: [u8; 126] = [
    0xB5, 0x6F, 0x03, 0x62, 0x61, 0x08, 0xC2, 0x55, 0xEB, 0xA9, 0x67, 0x72, 0x43, 0x3F, 0x00, 0x9C,
    0x7A, 0x9F, 0x90, 0xFF, 0x80, 0x9A, 0x31, 0xC5, 0x79, 0xBA, 0xED, 0x30, 0xBC, 0xDF, 0xCC, 0x9D,
    0x63, 0xD9, 0xE4, 0xC3, 0x7B, 0x42, 0xFB, 0x8A, 0xBC, 0x4E, 0x86, 0xFB, 0xEC, 0x37, 0x5D, 0x44,
    0x9C, 0xFA, 0xC6, 0x5E, 0x28, 0xE6, 0x13, 0xB6, 0x8A, 0x60, 0x54, 0x94, 0x7B, 0x36, 0xF5, 0x72,
    0xDF, 0xB1, 0x77, 0xF4, 0x13, 0x43, 0xCF, 0xAF, 0xB1, 0x33, 0x34, 0x61, 0x79, 0x5B, 0x92, 0xB5,
    0x7C, 0x2A, 0x05, 0xF1, 0x7C, 0x99, 0x01, 0x1B, 0x98, 0xFD, 0x12, 0x4F, 0x4A, 0x94, 0x6C, 0x3E,
    0x60, 0x26, 0x5F, 0x95, 0xF8, 0xD0, 0x89, 0x24, 0x85, 0x67, 0xC6, 0x1F, 0x27, 0x44, 0xD2, 0xEE,
    0xCF, 0x65, 0xED, 0xFF, 0x07, 0xC7, 0x46, 0xA1, 0x78, 0x16, 0x0C, 0xED, 0xE9, 0x2D,
];

/// Errori di lettura di un `.mny` cifrato.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CryptError {
    /// Il file è protetto e nessuna password è stata fornita.
    PasswordRequired,
    /// La password non supera la verifica del file.
    WrongPassword,
}

impl fmt::Display for CryptError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CryptError::PasswordRequired => write!(
                f,
                "il file .mny è protetto da password: aprirlo chiedendo la password"
            ),
            CryptError::WrongPassword => write!(f, "password del file .mny non corretta"),
        }
    }
}

impl std::error::Error for CryptError {}

/// RC4 classico: chiave di qualunque lunghezza non nulla.
fn rc4(key: &[u8], data: &[u8]) -> Vec<u8> {
    if key.is_empty() {
        return data.to_vec();
    }
    let mut s: [u8; 256] = [0; 256];
    for (i, v) in s.iter_mut().enumerate() {
        *v = i as u8;
    }
    let mut j = 0usize;
    for i in 0..256 {
        j = (j + s[i] as usize + key[i % key.len()] as usize) & 0xFF;
        s.swap(i, j);
    }
    let mut out = Vec::with_capacity(data.len());
    let (mut i, mut j) = (0usize, 0usize);
    for b in data {
        i = (i + 1) & 0xFF;
        j = (j + s[i] as usize) & 0xFF;
        s.swap(i, j);
        let k = s[(s[i] as usize + s[j] as usize) & 0xFF];
        out.push(b ^ k);
    }
    out
}

/// La XOR dell'header è simmetrica: la stessa funzione applica e rimuove la
/// maschera.
fn unmask_header(header: &[u8]) -> Vec<u8> {
    let mut out = header.to_vec();
    let end = (out.len()).min(MASK_OFFSET + HEADER_MASK.len());
    for i in MASK_OFFSET..end {
        out[i] ^= HEADER_MASK[i - MASK_OFFSET];
    }
    out
}

fn utf16le_bytes(text: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len() * 2);
    for unit in text.encode_utf16() {
        out.extend_from_slice(&unit.to_le_bytes());
    }
    out
}

/// Digest MSISAM: password in maiuscolo, UTF-16LE, padding a 40 byte, MD5
/// (Money 2000) o SHA-1 troncato (file più recenti, flag 0x20).
pub fn password_digest(password: &str, use_sha1: bool) -> [u8; 16] {
    let mut raw = utf16le_bytes(&password.to_uppercase());
    raw.truncate(40);
    raw.resize(40, 0);
    let mut out = [0u8; 16];
    if use_sha1 {
        out.copy_from_slice(&sha1(&raw)[..16]);
    } else {
        out.copy_from_slice(&md5(&raw));
    }
    out
}

/// True se l'header dichiara la cifratura MSISAM.
pub fn is_protected(data: &[u8]) -> bool {
    data.len() > ENCRYPTION_FLAGS_OFFSET
        && (data[ENCRYPTION_FLAGS_OFFSET] & 0x06) != 0
}

/// Sale salvato nell'header (in chiaro dopo la rimozione della maschera).
pub fn salt(data: &[u8]) -> Option<[u8; 8]> {
    if data.len() < SALT_OFFSET + 8 {
        return None;
    }
    let clear = unmask_header(&data[..PAGE_SIZE.min(data.len())]);
    let mut out = [0u8; 8];
    out.copy_from_slice(&clear[SALT_OFFSET..SALT_OFFSET + 8]);
    Some(out)
}

/// True se il file richiede davvero una password (verifica non azzerata).
pub fn needs_password(data: &[u8]) -> bool {
    if !is_protected(data) {
        return false;
    }
    let Some(salt) = salt(data) else { return false };
    let clear = unmask_header(&data[..PAGE_SIZE.min(data.len())]);
    let off = CRYPT_CHECK_START + salt[0] as usize;
    off + 4 <= clear.len() && clear[off..off + 4] != [0, 0, 0, 0]
}

fn page_key(digest: &[u8; 16], salt: &[u8; 8], page: usize) -> Vec<u8> {
    let salt_page = u32::from_le_bytes([salt[0], salt[1], salt[2], salt[3]]);
    let mut key = digest.to_vec();
    key.extend_from_slice(&((page as u32) ^ salt_page).to_le_bytes());
    key
}

/// Decifra le prime 14 pagine di un file protetto. Un file in chiaro viene
/// restituito così com'è; una password errata produce `WrongPassword`.
pub fn decrypt(data: &[u8], password: &str) -> Result<Vec<u8>, CryptError> {
    if !is_protected(data) {
        return Ok(data.to_vec());
    }
    let Some(salt) = salt(data) else {
        return Ok(data.to_vec());
    };
    let header = unmask_header(&data[..PAGE_SIZE.min(data.len())]);
    if header.len() <= ENCRYPTION_FLAGS_OFFSET {
        return Ok(data.to_vec());
    }
    let use_sha1 = (header[ENCRYPTION_FLAGS_OFFSET] & USE_SHA1) != 0;
    let digest = password_digest(password, use_sha1);
    let off = CRYPT_CHECK_START + salt[0] as usize;
    if off + 4 > header.len() {
        return Ok(data.to_vec());
    }
    let check = &header[off..off + 4];
    if check == [0, 0, 0, 0] {
        // File marcato come protetto ma senza verifica: niente da decifrare.
        return Ok(data.to_vec());
    }
    let mut key = digest.to_vec();
    key.extend_from_slice(&salt);
    if rc4(&key, check) != salt[..4] {
        return Err(CryptError::WrongPassword);
    }
    let mut out = data.to_vec();
    for page in 1..=MAX_ENCRYPTED_PAGE {
        let start = page * PAGE_SIZE;
        if start + PAGE_SIZE > out.len() {
            break;
        }
        let key = page_key(&digest, &salt, page);
        let plain = rc4(&key, &out[start..start + PAGE_SIZE]);
        out[start..start + PAGE_SIZE].copy_from_slice(&plain);
    }
    Ok(out)
}

/// Cifra le prime 14 pagine e scrive sale, flag e verifica nell'header. Serve
/// ai test e alla copia protetta di un archivio (mai al file dell'utente).
pub fn protect(data: &[u8], password: &str, salt: [u8; 8]) -> Vec<u8> {
    let mut header = unmask_header(&data[..PAGE_SIZE.min(data.len())]);
    if header.len() < ENCRYPTION_FLAGS_OFFSET + 1 {
        return data.to_vec();
    }
    let digest = password_digest(password, false);
    header[SALT_OFFSET..SALT_OFFSET + 8].copy_from_slice(&salt);
    header[ENCRYPTION_FLAGS_OFFSET] = (header[ENCRYPTION_FLAGS_OFFSET] | 0x06) & !USE_SHA1;
    let off = CRYPT_CHECK_START + salt[0] as usize;
    if off + 4 <= header.len() {
        let mut key = digest.to_vec();
        key.extend_from_slice(&salt);
        let check = rc4(&key, &salt[..4]);
        header[off..off + 4].copy_from_slice(&check);
    }
    let masked = unmask_header(&header);
    let mut out = data.to_vec();
    let len = masked.len().min(out.len());
    out[..len].copy_from_slice(&masked[..len]);
    for page in 1..=MAX_ENCRYPTED_PAGE {
        let start = page * PAGE_SIZE;
        if start + PAGE_SIZE > out.len() {
            break;
        }
        let key = page_key(&digest, &salt, page);
        let crypt = rc4(&key, &out[start..start + PAGE_SIZE]);
        out[start..start + PAGE_SIZE].copy_from_slice(&crypt);
    }
    out
}

/// Cambia (o rimuove, con `new` vuota) la password di un file protetto.
pub fn change_password(data: &[u8], old: &str, new: &str) -> Result<Vec<u8>, CryptError> {
    if !is_protected(data) {
        return Err(CryptError::WrongPassword);
    }
    let plain = decrypt(data, old)?;
    if new.is_empty() {
        let mut out = plain.clone();
        let mut header = unmask_header(&plain[..PAGE_SIZE.min(plain.len())]);
        if header.len() > ENCRYPTION_FLAGS_OFFSET {
            header[ENCRYPTION_FLAGS_OFFSET] &= !0x26;
            let off = CRYPT_CHECK_START + salt(data).map(|s| s[0] as usize).unwrap_or(0);
            if off + 4 <= header.len() {
                header[off..off + 4].copy_from_slice(&[0, 0, 0, 0]);
            }
            let masked = unmask_header(&header);
            let len = masked.len().min(out.len());
            out[..len].copy_from_slice(&masked[..len]);
        }
        return Ok(out);
    }
    Ok(protect(&plain, new, salt(data).unwrap_or([0x11; 8])))
}

// ---------------------------------------------------------------- MD5 ----

const MD5_S: [u32; 64] = [
    7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 5, 9, 14, 20, 5, 9, 14, 20, 5, 9,
    14, 20, 5, 9, 14, 20, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 6, 10, 15,
    21, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21,
];

const MD5_K: [u32; 64] = [
    0xd76aa478, 0xe8c7b756, 0x242070db, 0xc1bdceee, 0xf57c0faf, 0x4787c62a, 0xa8304613, 0xfd469501,
    0x698098d8, 0x8b44f7af, 0xffff5bb1, 0x895cd7be, 0x6b901122, 0xfd987193, 0xa679438e, 0x49b40821,
    0xf61e2562, 0xc040b340, 0x265e5a51, 0xe9b6c7aa, 0xd62f105d, 0x02441453, 0xd8a1e681, 0xe7d3fbc8,
    0x21e1cde6, 0xc33707d6, 0xf4d50d87, 0x455a14ed, 0xa9e3e905, 0xfcefa3f8, 0x676f02d9, 0x8d2a4c8a,
    0xfffa3942, 0x8771f681, 0x6d9d6122, 0xfde5380c, 0xa4beea44, 0x4bdecfa9, 0xf6bb4b60, 0xbebfbc70,
    0x289b7ec6, 0xeaa127fa, 0xd4ef3085, 0x04881d05, 0xd9d4d039, 0xe6db99e5, 0x1fa27cf8, 0xc4ac5665,
    0xf4292244, 0x432aff97, 0xab9423a7, 0xfc93a039, 0x655b59c3, 0x8f0ccc92, 0xffeff47d, 0x85845dd1,
    0x6fa87e4f, 0xfe2ce6e0, 0xa3014314, 0x4e0811a1, 0xf7537e82, 0xbd3af235, 0x2ad7d2bb, 0xeb86d391,
];

fn md5(data: &[u8]) -> [u8; 16] {
    let mut state: [u32; 4] = [0x67452301, 0xefcdab89, 0x98badcfe, 0x10325476];
    let mut message = data.to_vec();
    let bit_len = (data.len() as u64) * 8;
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&bit_len.to_le_bytes());

    for chunk in message.chunks_exact(64) {
        let mut m = [0u32; 16];
        for (i, word) in m.iter_mut().enumerate() {
            *word = u32::from_le_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        let (mut a, mut b, mut c, mut d) = (state[0], state[1], state[2], state[3]);
        for i in 0..64 {
            let (f, g) = match i / 16 {
                0 => ((b & c) | (!b & d), i),
                1 => ((d & b) | (!d & c), (5 * i + 1) % 16),
                2 => (b ^ c ^ d, (3 * i + 5) % 16),
                _ => (c ^ (b | !d), (7 * i) % 16),
            };
            let next = b.wrapping_add(
                a.wrapping_add(f)
                    .wrapping_add(MD5_K[i])
                    .wrapping_add(m[g])
                    .rotate_left(MD5_S[i]),
            );
            a = d;
            d = c;
            c = b;
            b = next;
        }
        state[0] = state[0].wrapping_add(a);
        state[1] = state[1].wrapping_add(b);
        state[2] = state[2].wrapping_add(c);
        state[3] = state[3].wrapping_add(d);
    }

    let mut out = [0u8; 16];
    for (i, word) in state.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&word.to_le_bytes());
    }
    out
}

fn sha1(data: &[u8]) -> [u8; 20] {
    let mut h: [u32; 5] = [0x67452301, 0xEFCDAB89, 0x98BADCFE, 0x10325476, 0xC3D2E1F0];
    let mut message = data.to_vec();
    let bit_len = (data.len() as u64) * 8;
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in message.chunks_exact(64) {
        let mut w = [0u32; 80];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let (mut a, mut b, mut c, mut d, mut e) = (h[0], h[1], h[2], h[3], h[4]);
        for (i, word) in w.iter().enumerate() {
            let (f, k) = match i / 20 {
                0 => ((b & c) | (!b & d), 0x5A827999),
                1 => (b ^ c ^ d, 0x6ED9EBA1),
                2 => ((b & c) | (b & d) | (c & d), 0x8F1BBCDC),
                _ => (b ^ c ^ d, 0xCA62C1D6),
            };
            let temp = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(*word);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = temp;
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
    }

    let mut out = [0u8; 20];
    for (i, word) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{:02x}", b)).collect()
    }

    #[test]
    fn md5_vettori_noti() {
        assert_eq!(hex(&md5(b"")), "d41d8cd98f00b204e9800998ecf8427e");
        assert_eq!(hex(&md5(b"abc")), "900150983cd24fb0d6963f7d28e17f72");
        assert_eq!(
            hex(&md5(b"The quick brown fox jumps over the lazy dog")),
            "9e107d9d372bb6826bd81d3542a419d6"
        );
    }

    #[test]
    fn sha1_vettori_noti() {
        assert_eq!(hex(&sha1(b"")), "da39a3ee5e6b4b0d3255bfef95601890afd80709");
        assert_eq!(hex(&sha1(b"abc")), "a9993e364706816aba3e25717850c26c9cd0d89d");
    }

    #[test]
    fn rc4_vettore_noto() {
        // Vettore classico: chiave "Key", testo "Plaintext".
        assert_eq!(hex(&rc4(b"Key", b"Plaintext")), "bbf316e8d940af0ad3");
    }

    #[test]
    fn digest_password_maiuscola_utf16() {
        // "abc" in maiuscolo UTF-16LE, padding a 40 byte.
        let digest = password_digest("abc", false);
        assert_eq!(hex(&digest), hex(&md5(&{
            let mut raw = utf16le_bytes("ABC");
            raw.resize(40, 0);
            raw
        })[..16]));
    }

    #[test]
    fn protezione_e_lettura_roundtrip() {
        // Un finto file di tre pagine: header + due pagine di dati.
        let mut data = vec![0u8; PAGE_SIZE * 3];
        data[4..19].copy_from_slice(b"MSISAM Database");
        for (i, b) in data.iter_mut().enumerate() {
            if i > 32 {
                *b = (i % 251) as u8;
            }
        }
        let salt = [0x42, 1, 2, 3, 4, 5, 6, 7];
        let protected = protect(&data, "segreta", salt);
        assert!(is_protected(&protected));
        assert!(needs_password(&protected));
        assert_eq!(decrypt(&protected, "sbagliata"), Err(CryptError::WrongPassword));
        let plain = decrypt(&protected, "segreta").expect("password giusta");
        // L'header cambia per forza (sale, flag e verifica): si confrontano i
        // dati veri, cioè tutto tranne il tratto dell'header riservato dal
        // formato alla cifratura.
        assert_eq!(&plain[..MASK_OFFSET], &data[..MASK_OFFSET]);
        assert_eq!(&plain[PAGE_SIZE..], &data[PAGE_SIZE..]);
        // La stessa password è accettata anche in minuscolo (Money la alza).
        let upper = decrypt(&protected, "SEGRETA").expect("maiuscolo");
        assert_eq!(&upper[PAGE_SIZE..], &data[PAGE_SIZE..]);
        // Cambio password.
        let changed = change_password(&protected, "segreta", "nuova").expect("cambio");
        let changed_plain = decrypt(&changed, "nuova").expect("nuova password");
        assert_eq!(&changed_plain[PAGE_SIZE..], &data[PAGE_SIZE..]);
        assert_eq!(decrypt(&changed, "segreta"), Err(CryptError::WrongPassword));
        // Rimozione.
        let cleared = change_password(&changed, "nuova", "").expect("rimozione");
        assert!(!is_protected(&cleared));
        let cleared_data = decrypt(&cleared, "").expect("in chiaro");
        assert_eq!(&cleared_data[PAGE_SIZE..], &data[PAGE_SIZE..]);
    }

    #[test]
    fn file_in_chiaro_non_viene_toccato() {
        let data = vec![0u8; PAGE_SIZE];
        assert!(!is_protected(&data));
        assert!(!needs_password(&data));
        assert_eq!(decrypt(&data, "").expect("nessuna cifratura"), data);
    }
}
