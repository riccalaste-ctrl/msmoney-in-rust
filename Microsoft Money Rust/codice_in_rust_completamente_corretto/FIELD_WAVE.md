# Ondata campi scalari — lotto `1B-90`

Stato: **130 funzioni `compila`**, 130 test di layout, 0 equivalenze runtime
dichiarate.

L’ondata è generata da `tools/generate_field_wave.py` a partire da
`tools/field_wave_candidates.json`. Ogni candidato è stato selezionato dal
decompilato con una delle sole forme ammesse:

- `return *(T *)(base + offset);`
- `*(T *)(base + offset) = param;`
- `return *(T *)(base + offset) != 0;`

Non sono stati inclusi chiamate, tabelle globali, vtable, COM o campi
puntatore. I 130 candidati sono distribuiti su **27 moduli** e **39 batch**:

| Tipo | Funzioni |
|---|---:|
| Getter scalari | 68 |
| Setter scalari | 62 |
| Totale | **130** |

| Modulo | Funzioni |
|---|---:|
| `inv7` | 46 |
| `dbcnv99` | 11 |
| `hhctrl` | 11 |
| `msisam10` | 7 |
| `msjet35` | 7 |
| `mpbdgt` | 5 |
| `j3cvt`, `mnyui`, `ocvt`, `qread` | 4 ciascuno |
| `mnyinet`, `mpamgr`, `mpbill`, `mpcshfn` | 3 ciascuno |
| `mpacct`, `mpiue`, `planui` | 2 ciascuno |
| `itircl`, `mfc42`, `mnyagent`, `mpbank`, `mploan`, `mpplan`, `mpweb`, `msinfo32`, `onlsetup` | 1 ciascuno |

## File

- `tools/field_wave_candidates.json` — 130 candidati con modulo, batch,
  indirizzo, firma, offset e corpo decompilato.
- `tools/generate_field_wave.py` — genera il modulo Rust e gli override.
- `src/translated/field_wave.rs` — 130 funzioni e 130 test.
- `tools/functions_overrides.json` — stato `compila`, lotto `1B-90`.

## Verifica

```bash
python tools/generate_field_wave.py
cargo test --lib field_wave
python tools/build_batch_ledger.py --hash-batches
python tools/functions_matrix.py
python tools/check_translated.py --require-hashes
cargo check --all-targets
cargo test --lib
```

Risultati: 130 test dell’ondata passati; ledger con 2.406 accettate; matrice
con 2.406 `compila` e 128.221 `da tradurre`; checker con 0 warning.

## Limiti

- I campi sono letti con la larghezza indicata dal decompilato Win32: `long` e
  `ulong` restano a 4 byte, `undefined4` a 4 byte, `undefined8` a 8 byte.
- I puntatori non sono inclusi in questa ondata; il problema del layout x64
  resta confinato alle funzioni che li usano.
- I test verificano offset, tipo, lettura e scrittura; **non** sono un test
  differenziale contro il binario originale.
- `compila` non significa “tradotta” né “equivalente”.
