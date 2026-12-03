//! Fuzz target bounded per il percorso di lettura `.mny`.
//!
//! Non usa `cargo-fuzz` perché l'ambiente/CI non ha nightly né il comando
//! installato: il mutatore è deterministico, il corpus è versionato e ogni
//! input viene eseguito in un worker con timeout. Un panic o un hang produce
//! un artefatto e un exit code non zero, quindi il comando è utilizzabile in
//! CI senza servizi esterni.

use std::any::Any;
use std::fs;
use std::panic::{self, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant};

use microsoft_money_rust::mny::MnyDatabase;

const DEFAULT_ITERATIONS: u64 = 5_000;
const DEFAULT_TIMEOUT_MS: u64 = 250;
const DEFAULT_MAX_INPUT: usize = 256 * 1024;

struct Seed {
    name: String,
    data: Vec<u8>,
}

struct Args {
    iterations: u64,
    seconds: u64,
    seed: u64,
    timeout_ms: u64,
    max_input: usize,
    corpus: PathBuf,
    artifacts: PathBuf,
    check_seeds: bool,
    no_progress: bool,
}

impl Args {
    fn parse() -> Result<Self, String> {
        let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut args = Self {
            iterations: DEFAULT_ITERATIONS,
            seconds: 0,
            seed: 0xC1F4_2026_1203,
            timeout_ms: DEFAULT_TIMEOUT_MS,
            max_input: DEFAULT_MAX_INPUT,
            corpus: manifest.join("seeds/mny"),
            artifacts: manifest.join("artifacts"),
            check_seeds: false,
            no_progress: false,
        };
        let mut input = std::env::args().skip(1);
        while let Some(argument) = input.next() {
            match argument.as_str() {
                "--iterations" => args.iterations = parse_u64(&mut input, "--iterations")?,
                "--seconds" => args.seconds = parse_u64(&mut input, "--seconds")?,
                "--seed" => args.seed = parse_u64(&mut input, "--seed")?,
                "--timeout-ms" => args.timeout_ms = parse_u64(&mut input, "--timeout-ms")?,
                "--max-input" => {
                    args.max_input = parse_u64(&mut input, "--max-input")? as usize;
                }
                "--corpus" => args.corpus = PathBuf::from(next_value(&mut input, "--corpus")?),
                "--artifacts" => {
                    args.artifacts = PathBuf::from(next_value(&mut input, "--artifacts")?)
                }
                "--check-seeds" => args.check_seeds = true,
                "--no-progress" => args.no_progress = true,
                "--help" | "-h" => {
                    print_help();
                    std::process::exit(0);
                }
                other => return Err(format!("argomento sconosciuto: {other}")),
            }
        }
        if args.max_input < 4096 {
            return Err("--max-input deve essere almeno 4096".into());
        }
        if args.timeout_ms == 0 {
            return Err("--timeout-ms deve essere maggiore di zero".into());
        }
        Ok(args)
    }
}

fn next_value(input: &mut impl Iterator<Item = String>, name: &str) -> Result<String, String> {
    input
        .next()
        .ok_or_else(|| format!("{name} richiede un valore"))
}

fn parse_u64(input: &mut impl Iterator<Item = String>, name: &str) -> Result<u64, String> {
    let raw = next_value(input, name)?;
    let parsed = if let Some(hex) = raw.strip_prefix("0x") {
        u64::from_str_radix(hex, 16)
    } else {
        raw.parse()
    };
    parsed.map_err(|_| format!("{name}: valore non numerico: {raw}"))
}

fn print_help() {
    println!(
        "mny-fuzz — fuzz deterministico del lettore .mny\n\n\
         Opzioni:\n\
           --iterations N     numero di input (default {DEFAULT_ITERATIONS})\n\
           --seconds N        limite temporale aggiuntivo (0 = nessuno)\n\
           --seed N           seed del mutatore (decimale o 0x...)\n\
           --timeout-ms N     timeout per input (default {DEFAULT_TIMEOUT_MS})\n\
           --max-input N      dimensione massima di un input (default {DEFAULT_MAX_INPUT})\n\
           --corpus DIR       directory dei seed (default seeds/mny)\n\
           --artifacts DIR    directory degli artefatti (default artifacts)\n\
           --check-seeds      valida i seed e termina\n\
           --no-progress      non stampare l'avanzamento\n"
    );
}

fn main() -> ExitCode {
    let args = match Args::parse() {
        Ok(args) => args,
        Err(message) => {
            eprintln!("mny-fuzz: {message}");
            return ExitCode::from(64);
        }
    };
    let seeds = match load_seeds(&args.corpus) {
        Ok(seeds) if !seeds.is_empty() => seeds,
        Ok(_) => {
            eprintln!("mny-fuzz: corpus vuoto in {}", args.corpus.display());
            return ExitCode::from(65);
        }
        Err(message) => {
            eprintln!("mny-fuzz: {message}");
            return ExitCode::from(65);
        }
    };

    // Il panic hook standard stamperebbe il payload: il worker lo cattura e
    // lo riporta come artefatto, senza far fallire il processo in modo opaco.
    panic::set_hook(Box::new(|_| {}));

    if args.check_seeds {
        return if check_seeds(&seeds) {
            ExitCode::SUCCESS
        } else {
            ExitCode::from(1)
        };
    }

    match run(&args, &seeds) {
        Ok(()) => ExitCode::SUCCESS,
        Err(code) => ExitCode::from(code),
    }
}

fn load_seeds(directory: &Path) -> Result<Vec<Seed>, String> {
    let mut paths = fs::read_dir(directory)
        .map_err(|error| format!("corpus non leggibile {}: {error}", directory.display()))?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.extension().is_some_and(|extension| extension == "mny"))
        .collect::<Vec<_>>();
    paths.sort();
    let mut seeds = Vec::with_capacity(paths.len());
    for path in paths {
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("seed")
            .to_string();
        let data = fs::read(&path)
            .map_err(|error| format!("seed non leggibile {}: {error}", path.display()))?;
        seeds.push(Seed { name, data });
    }
    Ok(seeds)
}

fn check_seeds(seeds: &[Seed]) -> bool {
    let mut parsed = 0usize;
    let mut total_tables = 0usize;
    let mut total_rows = 0usize;
    for seed in seeds {
        let result = panic::catch_unwind(AssertUnwindSafe(|| {
            match MnyDatabase::from_bytes(seed.data.clone()) {
                Ok(database) => {
                    let tables = database.list_tables();
                    let mut rows = 0usize;
                    for table in &tables {
                        if let Ok(entries) = database.read_table(table) {
                            rows = rows.saturating_add(entries.len());
                        }
                        let _ = database.read_table_exact(table);
                    }
                    Some((tables.len(), rows))
                }
                Err(error) => {
                    eprintln!("seed {}: errore di parsing: {error}", seed.name);
                    None
                }
            }
        }));
        match result {
            Ok(Some((tables, rows))) => {
                parsed += 1;
                total_tables = total_tables.saturating_add(tables);
                total_rows = total_rows.saturating_add(rows);
                println!(
                    "seed {}: {} byte, {} tabelle, {} righe",
                    seed.name,
                    seed.data.len(),
                    tables,
                    rows
                );
            }
            Ok(None) => {}
            Err(payload) => {
                eprintln!(
                    "seed {}: PANIC: {}",
                    seed.name,
                    panic_message(payload.as_ref())
                );
            }
        }
    }
    if parsed == 0 {
        eprintln!("mny-fuzz: nessun seed valido");
    } else if total_tables == 0 || total_rows == 0 {
        eprintln!("mny-fuzz: il corpus non esercita né tabelle né righe");
    }
    parsed > 0 && total_tables > 0 && total_rows > 0
}

enum Outcome {
    Ok,
    Panic(String),
}

fn run(args: &Args, seeds: &[Seed]) -> Result<(), u8> {
    let (job_tx, job_rx) = mpsc::channel::<Vec<u8>>();
    let (out_tx, out_rx) = mpsc::channel::<Outcome>();
    let worker = thread::spawn(move || worker_loop(job_rx, out_tx));

    let mut rng = Rng::new(args.seed);
    let start = Instant::now();
    let mut iteration = 0u64;
    while iteration < args.iterations {
        if args.seconds > 0 && start.elapsed() >= Duration::from_secs(args.seconds) {
            break;
        }
        let input = if rng.below(24) == 0 {
            random_input(&mut rng, args.max_input)
        } else {
            let seed = &seeds[rng.below(seeds.len())];
            mutate(&mut rng, seed, seeds, args.max_input)
        };
        let artifact_input = input.clone();
        if job_tx.send(input).is_err() {
            eprintln!("mny-fuzz: worker terminato inaspettatamente");
            return Err(70);
        }
        match out_rx.recv_timeout(Duration::from_millis(args.timeout_ms)) {
            Ok(Outcome::Ok) => {}
            Ok(Outcome::Panic(message)) => {
                let path = save_artifact(&args.artifacts, iteration, &artifact_input, "panic");
                eprintln!(
                    "mny-fuzz: PANIC all'iterazione {iteration}: {message}; artefatto: {}",
                    path.display()
                );
                return Err(1);
            }
            Err(RecvTimeoutError::Timeout) => {
                let path = save_artifact(&args.artifacts, iteration, &artifact_input, "hang");
                eprintln!(
                    "mny-fuzz: HANG oltre {} ms all'iterazione {iteration}; artefatto: {}",
                    args.timeout_ms,
                    path.display()
                );
                return Err(2);
            }
            Err(RecvTimeoutError::Disconnected) => {
                eprintln!("mny-fuzz: worker terminato senza risposta");
                return Err(70);
            }
        }
        iteration += 1;
        if !args.no_progress && iteration % 1_000 == 0 {
            eprintln!("mny-fuzz: {iteration} iterazioni");
        }
    }

    drop(job_tx);
    let _ = worker.join();
    eprintln!(
        "mny-fuzz: completato, {iteration} iterazioni, {} seed, timeout {} ms, zero panic/hang",
        seeds.len(),
        args.timeout_ms
    );
    Ok(())
}

fn worker_loop(jobs: mpsc::Receiver<Vec<u8>>, outcomes: Sender<Outcome>) {
    while let Ok(data) = jobs.recv() {
        let result = panic::catch_unwind(AssertUnwindSafe(|| exercise(data)));
        let outcome = match result {
            Ok(()) => Outcome::Ok,
            Err(payload) => Outcome::Panic(panic_message(payload.as_ref())),
        };
        if outcomes.send(outcome).is_err() {
            break;
        }
    }
}

fn exercise(data: Vec<u8>) {
    // Copre anche il ramo password/decifratura: senza password un file
    // protetto deve restituire un errore, non panicare.
    let _ = MnyDatabase::from_bytes_with_password(data.clone(), Some("fuzz"));
    if let Ok(database) = MnyDatabase::from_bytes(data) {
        for table in database.list_tables() {
            let _ = database.read_table(&table);
            let _ = database.read_table_exact(&table);
        }
    }
}

fn panic_message(payload: &(dyn Any + Send)) -> String {
    if let Some(message) = payload.downcast_ref::<&str>() {
        return (*message).to_string();
    }
    if let Some(message) = payload.downcast_ref::<String>() {
        return message.clone();
    }
    "panic non testuale".into()
}

fn save_artifact(directory: &Path, iteration: u64, data: &[u8], kind: &str) -> PathBuf {
    let path = directory.join(format!("{kind}-{iteration:06}-{:016x}.mny", fnv1a(data)));
    if let Err(error) = fs::create_dir_all(directory) {
        eprintln!(
            "mny-fuzz: impossibile creare {}: {error}",
            directory.display()
        );
        return path;
    }
    if let Err(error) = fs::write(&path, data) {
        eprintln!("mny-fuzz: impossibile scrivere {}: {error}", path.display());
    }
    path
}

fn fnv1a(data: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in data {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Self(seed.max(1))
    }

    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    fn below(&mut self, bound: usize) -> usize {
        if bound == 0 {
            return 0;
        }
        (self.next() % bound as u64) as usize
    }
}

fn random_input(rng: &mut Rng, max: usize) -> Vec<u8> {
    let len = rng.below(max.saturating_add(1));
    (0..len).map(|_| rng.next() as u8).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const CORPUS: &[(&str, &[u8], usize, usize)] = &[
        (
            "00_header",
            include_bytes!("../seeds/mny/00_header.mny"),
            0,
            0,
        ),
        (
            "01_table_one_row",
            include_bytes!("../seeds/mny/01_table_one_row.mny"),
            1,
            1,
        ),
        (
            "02_table_many_rows",
            include_bytes!("../seeds/mny/02_table_many_rows.mny"),
            1,
            8,
        ),
        (
            "03_page_mix",
            include_bytes!("../seeds/mny/03_page_mix.mny"),
            1,
            0,
        ),
    ];

    fn read_all(data: &[u8]) -> (usize, usize) {
        let database = MnyDatabase::from_bytes(data.to_vec()).expect("seed valido");
        let tables = database.list_tables();
        let mut rows = 0usize;
        for table in &tables {
            let parsed = database.read_table(table).expect("read_table");
            let exact = database.read_table_exact(table).expect("read_table_exact");
            assert_eq!(parsed.len(), exact.len());
            rows = rows.saturating_add(parsed.len());
        }
        (tables.len(), rows)
    }

    #[test]
    fn corpus_seeds_reach_the_expected_tables_and_rows() {
        for (name, data, expected_tables, expected_rows) in CORPUS {
            let (tables, rows) = read_all(data);
            assert_eq!(tables, *expected_tables, "tabelle di {name}");
            assert_eq!(rows, *expected_rows, "righe di {name}");
        }
    }

    #[test]
    fn malformed_inputs_never_panic() {
        let cases = [
            Vec::new(),
            vec![0u8; 100],
            vec![0u8; 4096],
            vec![b'M'; 4096],
            CORPUS[1].1[..CORPUS[1].1.len() - 100].to_vec(),
            CORPUS[2].1.to_vec(),
        ];
        for (index, data) in cases.into_iter().enumerate() {
            let result = panic::catch_unwind(AssertUnwindSafe(|| {
                let _ = MnyDatabase::from_bytes_with_password(data.clone(), Some("fuzz"));
                if let Ok(database) = MnyDatabase::from_bytes(data) {
                    for table in database.list_tables() {
                        let _ = database.read_table(&table);
                        let _ = database.read_table_exact(&table);
                    }
                }
            }));
            assert!(result.is_ok(), "panic sul caso malformato {index}");
        }
    }

    #[test]
    fn empty_and_unknown_headers_are_errors() {
        assert!(MnyDatabase::from_bytes(Vec::new()).is_err());
        assert!(MnyDatabase::from_bytes(vec![0u8; 100]).is_err());
        assert!(MnyDatabase::from_bytes(vec![0u8; 4096]).is_err());
    }
}

fn mutate(rng: &mut Rng, seed: &Seed, corpus: &[Seed], max: usize) -> Vec<u8> {
    let mut data = seed.data.clone();
    let edits = 1 + rng.below(8);
    for _ in 0..edits {
        if data.is_empty() {
            data.push(rng.next() as u8);
            continue;
        }
        match rng.below(11) {
            0 => {
                let at = rng.below(data.len());
                data[at] ^= 1u8 << rng.below(8);
            }
            1 => {
                let at = rng.below(data.len());
                data[at] = rng.next() as u8;
            }
            2 => {
                let at = rng.below(data.len().saturating_add(1));
                data.truncate(at);
            }
            3 => {
                let at = rng.below(data.len().saturating_add(1));
                let len = 1 + rng.below(32);
                let new = (0..len).map(|_| rng.next() as u8).collect::<Vec<_>>();
                data.splice(at..at, new);
            }
            4 => {
                let at = rng.below(data.len());
                let len = 1 + rng.below(32);
                let end = at.saturating_add(len).min(data.len());
                data.drain(at..end);
            }
            5 => {
                let at = rng.below(data.len());
                let len = 1 + rng.below(32);
                let end = at.saturating_add(len).min(data.len());
                let chunk = data[at..end].to_vec();
                let pos = rng.below(data.len().saturating_add(1));
                data.splice(pos..pos, chunk);
            }
            6 => {
                let other = &corpus[rng.below(corpus.len())].data;
                if !other.is_empty() {
                    let at = rng.below(other.len());
                    let len = 1 + rng.below(64);
                    let end = at.saturating_add(len).min(other.len());
                    let chunk = other[at..end].to_vec();
                    let pos = rng.below(data.len().saturating_add(1));
                    data.splice(pos..pos, chunk);
                }
            }
            7 => {
                let at = rng.below(data.len());
                let end = at.saturating_add(1 + rng.below(8)).min(data.len());
                data[at..end].fill(0);
            }
            8 => {
                let page = rng.below(data.len() / 4096 + 1) * 4096;
                if page + 1 < data.len() {
                    data[page] = rng.next() as u8;
                    data[page + 1] = 0x01;
                }
            }
            9 => {
                let at = rng.below(data.len());
                data[at] = 0x01;
            }
            _ => {
                let at = rng.below(data.len());
                let len = 1 + rng.below(32);
                let end = at.saturating_add(len).min(data.len());
                for byte in &mut data[at..end] {
                    *byte = rng.next() as u8;
                }
            }
        }
        if data.len() > max {
            data.truncate(max);
        }
    }
    data
}
