//! engine/auth.rs — password del file personale.
//!
//! Money 2000 proteggeva l'archivio con una password richiesta all'apertura.
//! Qui la stessa funzione è riprodotta senza dipendenze esterne: si salva solo
//! l'impronta SHA-256 di `SALT:password`, mai la password in chiaro.
//!
//! Attenzione: si tratta di un *gate* sull'apertura dell'archivio, non di
//! cifratura del database. Il file SQLite resta leggibile con un altro
//! programma, esattamente come il `.mny` originale.

use std::fmt::Write as _;

/// Sale fisso del file personale: il gate protegge l'apertura dell'archivio,
/// non è cifratura del database.
pub const SALT: &str = "money2000";

/// SHA-256 esadecimale minuscolo di `SALT:password`.
pub fn hash_password(password: &str) -> String {
    sha256_hex(&format!("{SALT}:{password}"))
}

/// Confronto a tempo costante tra l'hash salvato e la password digitata.
///
/// Il tempo di risposta non dipende da quanti caratteri iniziali coincidono,
/// così il confronto non rivela informazioni utili a indovinare la password.
pub fn verify_password(stored_hash: &str, password: &str) -> bool {
    let candidate = hash_password(password);
    let a = stored_hash.as_bytes();
    let b = candidate.as_bytes();
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

/// SHA-256 esadecimale minuscolo di un testo arbitrario (per i test).
pub fn sha256_hex(input: &str) -> String {
    let digest = sha256(input.as_bytes());
    let mut out = String::with_capacity(64);
    for byte in digest {
        let _ = write!(out, "{byte:02x}");
    }
    out
}

/// Costanti di arrotondamento SHA-256 (prime 32 cifre frazionarie delle radici
/// cubiche dei primi 64 numeri primi).
const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

/// Valori iniziali: prime 32 cifre frazionarie delle radici quadrate dei primi
/// otto numeri primi.
const H0: [u32; 8] = [
    0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
];

fn sha256(data: &[u8]) -> [u8; 32] {
    let mut h: [u32; 8] = H0;

    // Padding Merkle–Damgård: un bit 1, zeri fino a 56 mod 64, lunghezza in bit
    // su 8 byte big-endian.
    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut msg = Vec::with_capacity(data.len() + 72);
    msg.extend_from_slice(data);
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 64];
        for (i, word) in chunk.chunks_exact(4).take(16).enumerate() {
            w[i] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }

        let mut a = h[0];
        let mut b = h[1];
        let mut c = h[2];
        let mut d = h[3];
        let mut e = h[4];
        let mut f = h[5];
        let mut g = h[6];
        let mut hh = h[7];

        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);

            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }

        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }

    let mut out = [0u8; 32];
    for (i, word) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_vettori_noti() {
        assert_eq!(
            sha256_hex(""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex("abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn sha256_confini_del_padding() {
        // 56 byte: il bit 1 non entra nel blocco e serve una seconda pagina.
        assert_eq!(
            sha256_hex("abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
        // 64 byte: blocco esatto, il padding deve occupare una pagina intera
        // senza panico né troncamento (l'input non finisce mai a metà parola).
        let exact = sha256_hex(&"a".repeat(64));
        assert_eq!(exact.len(), 64);
        assert_ne!(exact, sha256_hex(&"a".repeat(56)));
        assert_ne!(exact, sha256_hex(&"a".repeat(63)));
    }

    #[test]
    fn hash_della_password() {
        let stored = hash_password("segreta");
        assert_eq!(stored.len(), 64);
        assert!(stored.chars().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()));
        assert_eq!(stored, sha256_hex(&format!("{SALT}:segreta")));
    }

    #[test]
    fn verifica_password() {
        let stored = hash_password("aprile2026");
        assert!(verify_password(&stored, "aprile2026"));
        assert!(!verify_password(&stored, "aprile2025"));
        assert!(!verify_password(&stored, ""));
        assert!(!verify_password("", "aprile2026"));
        // Un hash troncato non deve mai passare.
        assert!(!verify_password(&stored[..32], "aprile2026"));
    }
}
