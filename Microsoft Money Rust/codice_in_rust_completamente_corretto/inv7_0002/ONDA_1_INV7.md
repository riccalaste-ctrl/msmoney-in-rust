# Onda 1 — `inv7_0002`

Stato: **18 funzioni `compila`**, 11 test unitari, 0 equivalenze runtime
dichiarate.

Le funzioni sono in `src/translated/inv7_onda1.rs`, registrate in
`src/translated/mod.rs` e collegate agli override `inv7:ADDR` con lotto
`1B-89`. Il batch passa da 54 a **72 funzioni accettate** su 500.

Le 18 funzioni sono compilate, testate e chiamabili dal crate, ma non hanno
ancora un call site UI o di dominio: l’unico percorso di prodotto cablato resta
il facade ROI in `translated::api`.

## Funzioni

| Indirizzo | Funzione | Offset/campi letti | Test |
|---|---|---|---|
| `6003f6c0` | `SupportsTimeZones` | costante `1` | `timezones_e_get_heading` |
| `6003f703` | `GetHeading` (`CPosition`) | `+0x13c` | `timezones_e_get_heading` |
| `6003f84d` | `GetHeading` (`CSubtotal`) | `+0x270` | `subtotal_heading_legge_e_scrive` |
| `6003f831` | `SetHeading` (`CSubtotal`) | `+0x270` | `subtotal_heading_legge_e_scrive` |
| `600470c6` | `GetCachedBitmap` (`CFindMenu`) | `+0x38 + 0x10 * i` | `bitmap_e_menu_pad` |
| `6004bdcc` | `ResetActiveMenuPad` | `+0x174` → `+0x14 = -1` | `bitmap_e_menu_pad` |
| `6004c893` | `GetCachedBitmap` (`CFndrCtl`) | `+0x154 + 0x10 * i` | `bitmap_e_menu_pad` |
| `6003e59f` | `TranslateCurrency` | `+0x320` → maschera `+0x6fc` | `translate_currency_legge_la_maschera` |
| `6003f4a4` | `Prev` | puntatore `+0x4`, nodo `+0x0` | `prev_avanza_e_restituisce_il_nodo` |
| `6004a53e` | `GetMode` | `+0x230` → `+0x2c` → `+0x40` | `mode_e_ticker_annidati` |
| `60050a32` | `SetType` | tipo `+0x4`, limite `0..=9` | `set_type_conserva_i_limiti` |
| `60050bce` | `GetTicker` | puntatore annidato `+0x8` | `mode_e_ticker_annidati` |
| `6004e6f4` | `SetLastWosaError` | `+0x1f0` | `errore_wosa_non_sovrascrive_zero` |
| `6004ca1f` | `GetContextMenu` | `+0x198 + 4 * i` | `context_menu_solo_indici_validi` |
| `60050057` | `SetAlignmentFromFormat` | `+0x318` | `formattazione_e_menu_id` |
| `60043b1b` | `CMyDrag` | azzera `0`…`+0x1c` | `drag_e_parametri_scrivono_i_campi` |
| `60043070` | `SetParams` | `+0x14`, `+0x18`, `+0x1c`, `+0x20` | `drag_e_parametri_scrivono_i_campi` |
| `6004bccd` | `GetColSetMenuId` | `+0x184` | `formattazione_e_menu_id` |

## Verifica

```bash
cargo test --lib inv7_onda1
python tools/build_batch_ledger.py --hash-batches
python tools/check_translated.py --require-hashes
cargo check --all-targets
cargo test --lib
```

Risultati di questa esecuzione:

- `cargo test --lib inv7_onda1`: **11 passati, 0 falliti**;
- `python tools/check_translated.py --require-hashes`: **ok**, 314 batch,
  130.629 funzioni, 2.276 accettate, 91 moduli, 0 warning;
- `cargo check --all-targets`: exit 0, 4 warning preesistenti;
- `cargo test --lib`: **517 passati, 0 falliti, 1 ignorato**;

## Limiti

- I puntatori sono trattati come indirizzi macchina a 64 bit, coerenti con il
  corpus analizzato.
- `GetMode`, `TranslateCurrency` e `GetTicker` restituiscono `0` se i
  puntatori annidati sono null. È una precondition difensiva, non una prova di
  equivalenza: il binario originale non è stato eseguito con input null.
- `GetCachedBitmap` e `GetContextMenu` non validano l’indice; il chiamante deve
  rispettare i limiti della struttura.
- `GetTicker` e `GetContextMenu` conservano lo stride di 4 byte del decompilato
  32-bit, mentre i puntatori sono letti a 8 byte. Il layout dell’array su x64 va
  rimappato: è un limite esplicito, non un’equivalenza.
- Nessuna funzione è dichiarata `equivalenza provata`: manca un test
  differenziale contro l’originale.
- Le restanti 428 funzioni del batch restano `da correggere`.
