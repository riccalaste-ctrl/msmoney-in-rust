# Lavorare da cloud (Linux) su un prodotto Windows

Il prodotto è un `.exe` nativo Win32, ma il dominio è separato dall'interfaccia:
la suite headless gira su Linux, la pittura 1:1 e le catture richiedono Windows.

## Cosa gira dove

| Attività | Ambiente | Comando |
|---|---|---|
| Test di libreria e integrazione | Linux e Windows | `cargo test` |
| Build del programma e del guscio | Windows | `cargo build --release` |
| Catture e misura di parità | Windows | `python tools/parity.py` |
| CI | GitHub Actions | `.github/workflows/ci.yml` (ubuntu + windows) |

Su Linux compilano la libreria, il binario principale, i test e anche i
quattro binari Win32 (`setup`, `shell_native`, `dlg_native`, `text_metrics`):
la loro implementazione sta in un modulo `windows.rs` dietro `cfg(windows)` e
fuori da Windows resta un `main` che spiega perché non parte. I moduli
`ui::shell`, `ui::native` e `ui::native_dlg` non esistono lì: sono chiamate
Win32, non dominio.

## Comandi utili

```bash
cd "Microsoft Money Rust"

# Tutta la suite (su Linux i test Windows-only vengono saltati da cfg)
cargo test

# Solo la suite headless, quella che deve restare verde anche in cloud
cargo test --lib --test cloud_headless

# Un database usa e getta, senza toccare i dati dell'utente
MONEY2000RUST_HOME=/tmp/money-prova cargo test
```

`MONEY2000RUST_HOME` è l'unica variabile necessaria: sceglie la cartella del
database. Su Windows il valore predefinito è `%LOCALAPPDATA%\Money2000Rust`.

## Perché i test possono simulare Windows

- `src/paths.rs` — le regole di `%LOCALAPPDATA%`, `%USERPROFILE%` e
  `MONEY2000RUST_HOME` prendono l'ambiente da un parametro (`Env`), così un test
  Linux può fingersi un profilo Windows senza toccare il processo.
- `src/setup.rs` — argomenti del pacchetto, voci di registro, script dei
  collegamenti e rimozione finale sono funzioni pure. La trait `Host` separa le
  chiamate a `reg.exe`/PowerShell (implementate in `src/bin/setup.rs`) da un
  `FakeHost` che nei test registra cosa sarebbe stato scritto e in che ordine.
- `tests/cloud_headless.rs` — importa `.parity/reference.mny` e confronta i
  rendiconti con i totali letti dall'originale in `RENDICONTI_ORIGINALE.md`.

## Cosa non si può fare in cloud

- Catturare il guscio: `ui::shell` disegna con GDI e vive solo su Windows.
- Misurare la parità pixel: serve l'originale in esecuzione e `tools/golden.py`.
- Costruire l'installer: `src/bin/setup.rs` chiama `reg.exe` e PowerShell.

Queste attività restano sulla macchina Windows; il codice e i test si
sincronizzano da qui. Il workflow GitHub Actions esegue la stessa suite su
`ubuntu-latest`, quindi una modifica al dominio non può rompere Linux senza che
il push lo dica.
