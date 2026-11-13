# Ondata predicati e campi annidati — lotto `1B-91`

Stato: **139 funzioni `compila`**, 139 test, 0 equivalenze runtime dichiarate.

L’ondata è generata da `tools/generate_predicate_wave.py` a partire da
`tools/predicate_wave_candidates.json`, prodotto da
`tools/discover_predicate_wave.py`. I candidati sono stati selezionati dal
decompilato con forme esatte; non sono state ricostruite funzioni con chiamate,
tabelle globali, vtable o COM.

| Tipo | Funzioni |
|---|---:|
| Predicati su campi (`mask`, `cmp0`, `cmpconst`, `add`) | 36 |
| Getter annidati (`*(T *)(*(int *)(base + off) + off2)`) | 34 |
| Costanti a zero argomenti | 69 |
| Totale | **139** |

I 139 candidati coprono **49 moduli**. I gruppi principali sono `msjet35` (41),
`msisam10` (18), `planui` (12), `dbcnv99`, `itircl`, `itss`, `mpbill`,
`msinfo32` e `qread` (3 ciascuno). Gli altri moduli hanno una o due funzioni.

## File

- `tools/discover_predicate_wave.py` — seleziona i candidati dal corpus e dal
  ledger, senza modificare gli override.
- `tools/predicate_wave_candidates.json` — 139 candidati con modulo, batch,
  indirizzo, firma, tipo, offset, operatore e corpo decompilato.
- `tools/generate_predicate_wave.py` — genera il modulo Rust, i test e gli
  override con lotto `1B-91`.
- `src/translated/predicate_wave.rs` — 139 funzioni e 139 test.
- `tools/functions_overrides.json` — stato `compila`, lotto `1B-91`.

## Verifica

```bash
python tools/discover_predicate_wave.py
python tools/generate_predicate_wave.py
cargo test --lib predicate_wave
python tools/build_batch_ledger.py --hash-batches
python tools/functions_matrix.py
python tools/check_translated.py --require-hashes
cargo check --all-targets
cargo test --lib
```

Risultati: 139 test dell’ondata passati; ledger con **2.545** accettate;
matrice con 2.545 `compila` e 128.082 `da tradurre`; checker con 0 warning.

## Limiti

- I getter annidati leggono il primo puntatore con la larghezza del target:
  su x64 sono 8 byte, mentre il binario Win32 originale usa 4 byte. I test
  usano quindi il layout nativo x64 e **non** dimostrano l’equivalenza su
  un’esecuzione a 32 bit. Il primo offset del campo scalare resta quello del
  decompilato.
- Le costanti a zero argomenti includono anche funzioni `FUN_*` che restituiscono
  valori numerici; il valore è preservato, ma non è stata attribuita loro una
  semantica di prodotto ulteriore.
- I predicati usano la larghezza del tipo indicata dal decompilato Win32
  (`long`/`ulong` a 4 byte, `undefined8` a 8 byte).
- I test verificano offset, tipo, operatore e valore; **non** sono un test
  differenziale contro il binario originale.
- `compila` non significa “tradotta” né “equivalente”.
