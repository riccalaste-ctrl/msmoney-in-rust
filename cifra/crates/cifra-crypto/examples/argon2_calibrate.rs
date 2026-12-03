//! Calibrazione locale di Argon2id (M0-10).
//!
//! Misura il tempo di derivazione per alcune combinazioni e stampa la mediana
//! di tre prove. Non fa parte della build distribuita: serve a scegliere i
//! parametri da mettere in `Argon2Params::default()` e da annotare in ADR 0009.
//!
//! Uso: `cargo run --release -p cifra-crypto --example argon2_calibrate`

use std::hint::black_box;
use std::time::Instant;

use cifra_crypto::{derive_kek, Argon2Params};

fn median(mut samples: Vec<f64>) -> f64 {
    samples.sort_by(|a, b| a.partial_cmp(b).unwrap());
    samples[samples.len() / 2]
}

fn main() {
    let salt = [0x42_u8; 16];
    let candidates = [
        (65_536, 3),
        (98_304, 3),
        (131_072, 3),
        (65_536, 4),
        (98_304, 4),
        (131_072, 4),
    ];

    println!("memoria_MiB\tpassate\tmediana_ms");
    for (memory_kib, iterations) in candidates {
        let params = Argon2Params {
            memory_kib,
            iterations,
            parallelism: 1,
        };
        let mut samples = Vec::with_capacity(3);
        for _ in 0..3 {
            let start = Instant::now();
            let key = derive_kek(black_box("password-di-prova"), &salt, params).unwrap();
            black_box(key.expose());
            samples.push(start.elapsed().as_secs_f64() * 1_000.0);
        }
        println!(
            "{}\t{}\t{:.1}",
            memory_kib / 1024,
            iterations,
            median(samples)
        );
    }
}
