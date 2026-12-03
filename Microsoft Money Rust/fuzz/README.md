# Fuzz target del lettore legacy `.mny`

Questo crate è un fuzz target **eseguibile senza nightly e senza `cargo-fuzz`**.
L'ambiente di sviluppo e la CI non hanno il comando `cargo fuzz`; il target usa
un mutatore deterministico, un corpus versionato e un worker con timeout, così
un panic o un hang falliscono il comando invece di restare nascosti.

## Cosa esercita

Per ogni input:

1. `MnyDatabase::from_bytes_with_password(data, Some("fuzz"))`, che copre anche
   il ramo di rilevamento/decifratura dei file protetti;
2. `MnyDatabase::from_bytes(data)`;
3. se il parsing riesce, `read_table` e `read_table_exact` per **ogni** tabella.

Un `Err(anyhow::Error)` è un esito normale: il requisito è che input arbitrari o
corrotti non producano panic, abort, overflow o hang. Il worker usa
`catch_unwind` e il processo usa `recv_timeout`; in caso di difetto scrive un
artefatto in `fuzz/artifacts/` e termina con codice non zero.

## Corpus

I seed in `seeds/mny/` sono sintetici, generati da `tools/generate_corpus.py`,
e non derivano da archivi reali o da `files/`. Coprono:

| Seed | Contenuto | Tabelle | Righe |
|---|---|---|---|
| `00_header.mny` | header MSISAM minimo | 0 | 0 |
| `01_table_one_row.mny` | TDEF con una colonna e una pagina dati | 1 | 1 |
| `02_table_many_rows.mny` | otto righe nella stessa tabella | 1 | 8 |
| `03_page_mix.mny` | pagina TDEF e pagina dati non collegata | 1 | 0 |

Per rigenerarli:

```sh
cd "Microsoft Money Rust/fuzz"
python tools/generate_corpus.py
cargo run -- --check-seeds
```

`--check-seeds` verifica che il corpus raggiunga davvero tabelle e righe; non
basta che i file siano parsabili.

## Comandi

```sh
cd "Microsoft Money Rust/fuzz"

# Validazione dei seed
cargo run -- --check-seeds

# Run bounded e riproducibile (default: 5.000 iterazioni, seed fisso)
cargo run -- --iterations 5000

# Run con limite temporale aggiuntivo
cargo run -- --seconds 30 --iterations 1000000

# Regressioni deterministiche sul corpus e su input malformati
cargo test
```

Opzioni: `--seed`, `--timeout-ms`, `--max-input`, `--corpus`, `--artifacts`,
`--no-progress`.

La CI usa:

```sh
cd cifra
cargo xtask ci
```

`xtask ci` esegue `cargo fmt --check` del crate fuzz, le regressioni
`cargo test` e un run bounded con iterazioni, seed e timeout fissi
(`--iterations 2000 --seed 0xC1F420261203 --timeout-ms 250`). Non serve rete
né una toolchain nightly.

## Artefatti

`artifacts/` è ignorata da Git. Se il fuzz trova un panic o un hang, il file
`.mny` che lo riproduce viene salvato lì; va copiato in `seeds/mny/` con un
nome stabile, aggiunto un test in `src/main.rs` e corretto il parser alla causa.
