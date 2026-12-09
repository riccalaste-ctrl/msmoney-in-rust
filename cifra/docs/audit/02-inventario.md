# Audit 02 — Inventario e grafo delle dipendenze (M0-02)

Misure eseguite il 2026-12-02 sul repository legacy, senza modificarlo. Le
quantità sono conteggi di righe fisiche (`wc -l`), non righe logiche.

## Dimensioni

| Misura | Valore |
|---|---|
| File `.rs` in `src/` | 290 |
| Righe totali in `src/` | 271.559 |
| Test (`#[test]`) totali | 910 |
| Test dentro `src/translated/` | 307 |
| Esito `cargo test --quiet` del 2026-12-03 | 894 pass, 9 fail, 1 ignored (la suite si interrompe sul primo gruppo di fallimenti; non è una baseline verde) |
| Commit | 106 |
| Crate nel workspace legacy | 1 binario + moduli interni |

Dopo la correzione di `mny_write` (M0-04) il target lib del legacy è **895
pass / 8 fail / 1 ignored**: la riga 894/9 sopra è la misura precedente e resta
solo come storico. Gli 8 rossi residui dipendono dalla fixture `.mny`.

## Ripartizione per modulo

| Modulo | Righe | Note |
|---|---:|---|
| `src/translated/` | 153.500 | codice derivato dal prodotto storico; 307 test |
| `src/ui/` | 80.294 | di cui `ui/shell/` 57.784 (guscio Win32) |
| `src/bin/` | 10.746 | diagnostica, probe, strumenti |
| `src/engine/` | 6.137 | calcoli finanziari e valute |
| `src/canon/` | 4.754 | modello canonico |
| `src/storage/` | 3.734 | accesso al database |
| `src/mny/` | 2.872 | lettura formati proprietari |
| `src/mny_write/` | 1.896 | scrittura formati proprietari |
| altro | 7.626 | utility, test di integrazione, asset Rust |

## Grafo delle dipendenze interne

Il grafo è stato ricostruito con `cargo tree` e con una ricerca degli `use`
interni. I punti di contatto con `translated` sono pochi e identificati:

```
bin/* ───────────────► translated (probe, diagnostica)
ui/shell/format.rs ──► translated (formattazione valuta/data)
ui/shell/forms.rs ───► translated (validazione campi)
engine/currency.rs ──► translated (tabella valute e conversioni)
main.rs ─────────────► translated (avvio)
bin/translated_probe ► translated (copertura pcode)
```

Nessun crate del nuovo workspace `cifra/` dipende dal legacy: la verifica è
automatica in `cargo xtask graph`, che fallisce se un `Cargo.toml` sotto
`crates/` contiene un percorso verso `legacy`, `translated` o `apps/`.

## Funzioni di `translated` effettivamente raggiunte

`bin/translated_probe.rs` espone un conteggio di copertura (`pcode_coverage`) e
un elenco di funzioni. Le uniche raggiunte da codice non-`translated` sono:

| Funzione | Chiamante | Uso |
|---|---|---|
| `api::valid_date_params` | `ui/shell/forms.rs` | validazione date |
| `calculate_roi` | `engine/currency.rs` | calcolo rendimento |
| `is_leap_year` | `ui/shell/format.rs` | anni bisestili |
| `days_in_month_original` | `ui/shell/format.rs` | giorni del mese |
| `between` | `engine/currency.rs` | intervalli di date |

Tutte e cinque sono state riscritte da specifica nei crate `cifra-money`,
`cifra-domain` e `cifra-invest`, senza leggere il corpo originale: la
specifica viene da `DOMAIN.md` e dai golden ricavati per induzione matematica.
La copertura reale di `translated` è quindi **molto bassa** rispetto alla sua
dimensione: il 95% del codice derivato non è raggiunto dal prodotto nuovo.

## Dipendenze esterne del legacy

Il legacy usa direttamente: `rusqlite`, `chrono`, `serde`, `encoding_rs`,
`windows` (Win32), `egui`/`eframe`, `clap`, `anyhow`, `thiserror`, `regex`,
`walkdir`, `zip`, `quick-xml`. Le licenze sono compatibili con l'uso interno;
il nuovo prodotto non eredita `egui`, `windows` né `mny*` (ADR 0001 e 0005).

## Conseguenze per il nuovo prodotto

1. La quarantena può essere **logica**: il legacy resta intatto accanto al nuovo
   workspace, che non lo compila e non lo importa.
2. Le cinque funzioni condivise sono già state riscritte e testate: non serve
   alcun adattatore.
3. Gli asset (guida, template, icone) non sono stati copiati: il nuovo prodotto
   usa solo elementi originali o font con licenza OFL.

## Riproducibilità

I conteggi si ottengono con:

```bash
find "src" -name '*.rs' | wc -l
find "src" -name '*.rs' -exec cat {} + | wc -l
grep -r '#\[test\]' src | wc -l
grep -r '#\[test\]' src/translated | wc -l
git rev-list --count HEAD
```
