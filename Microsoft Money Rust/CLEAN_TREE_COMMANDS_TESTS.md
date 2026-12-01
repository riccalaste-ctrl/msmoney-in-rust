# Esito della verifica sui due test di `commands.rs`

Data: 2026-11-14.

## Domanda

I due test falliti in `src/ui/shell/commands.rs` (`il_prestito_si_rinomina_e_le_operazioni_restano`,
riga 5462, e `senza_rate_future_e_rinomina_vuota_non_scrivono`, riga 5640)
sono preesistenti o sono una regressione del working tree?

## Metodo

Albero pulito dal commit corrente, senza copiare le modifiche non committate:

```bash
git rev-parse HEAD
# bf3d0290740abe3b2c907e4588f43146bea83be1

rm -rf target/clean-bf3d029
mkdir -p target/clean-bf3d029
git archive HEAD Cargo.toml Cargo.lock build.rs src assets | tar -x -C target/clean-bf3d029
cd target/clean-bf3d029
cargo +stable-x86_64-pc-windows-gnu test --lib ui::shell::commands::loan_modify_tests --no-fail-fast
```

L'archivio contiene solo sorgenti, manifest e asset di compilazione del commit
`bf3d029`; non contiene `target/` né le modifiche non committate.

## Esito sull'albero pulito

```text
running 10 tests
...
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 777 filtered out
```

Il commit `bf3d029` **supera** già i due test. Non sono quindi preesistenti.
Il log completo di questa esecuzione è in
`proofs/clean_tree_commands_tests.log` (exit code 0).

## Causa della regressione

Il working tree aveva cambiato `open_loan_rename_dialog` per aprire il template
`16168` invece di `16169` e per omettere il campo fonetico `16172`. I test
verificano la variante completa `16169`, con `16172` valorizzato.

La modifica è stata ripristinata al comportamento del commit: apertura di
`16169`, copia del nome in `16170`/`16171` e del fonetico in `16172`.

## Esito sul working tree corretto

```bash
cargo +stable-x86_64-pc-windows-gnu test --lib ui::shell::commands::loan_modify_tests --no-fail-fast
```

```text
running 10 tests
test result: ok. 10 passed; 0 failed
```

Suite completa:

```bash
cargo +stable-x86_64-pc-windows-gnu test --lib
```

```text
test result: ok. 789 passed; 0 failed; 1 ignored
```

## Conclusione

I due fallimenti erano una regressione introdotta nel working tree, non un
difetto del commit di partenza. La correzione è applicata e i test sono verdi.
