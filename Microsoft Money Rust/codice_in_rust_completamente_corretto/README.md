# Codice in Rust completamente corretto

Questa cartella è il banco di lavoro per trasformare le funzioni generate dal
run massivo P-Code in codice Rust rileggibile, testato e integrabile nella
replica.

## Primo lotto: `inv7_0002`

| Voce | Valore |
|---|---:|
| Batch grezzo | `batch_inv7_0002.raw` |
| Funzioni generate | 500 |
| Funzioni `fully_supported` | 500 |
| Funzioni riscritte e testate | 61 |
| File grezzo | `inv7_0002/grezzo/generated.rs` |
| Report del generatore | `inv7_0002/grezzo/gen_report.json` |
| Crate isolato | `inv7_0002/corretto/` |
| Moduli integrati nella replica | `src/translated/inv7_corretto_0002.rs`, `src/translated/inv7_onda1.rs` |

Le 43 funzioni del primo blocco sono accessor e setter di `CAccount`, `CPosition`,
`CHeading`, `CCurrencyHeading`, `CCapitalizationHeading`, `CInvestorRoot`,
`CMyDrag`, `CPortData`, `CDataRecord` e `CFinderScreen`, più i due helper ROI e
`_CalculateROI`. La mappa indirizzo → metodo è in `inv7_0002/MAPPATURA.md`.

L’Onda 1 aggiunge 18 accessor/predicati in `inv7_onda1.rs`, con 11 test sugli
offset P-Code. Il dettaglio è in `inv7_0002/ONDA_1_INV7.md`.

La copia in `grezzo/` è la fotografia del batch prodotto da
`pcode_to_rust.py`: non va modificata a mano. La cartella `corretto/` è una
copia autonoma della fonte integrata e serve a compilare il lotto senza
costruire l'intera applicazione.

## Piano completo delle 500

- `inv7_0002/PIANO_500.md` — piano a ondate, criteri di verifica e dettaglio
  delle 500 funzioni.
- `inv7_0002/PIANO_500.json` — assegnazione macchina, hash e metadati.
- `inv7_0002/genera_piano.py` — rigenera i due file dai dati del batch e dagli
  override, senza modificare codice o stato.

Il piano parte da 72 funzioni `compila` (43 del primo blocco + 18 dell’Onda 1 +
11 dei lotti precedenti) e distribuisce le 428 residue in base a chiamate, dati
globali, vtable, UI/COM e dimensione. Non dichiara equivalente nulla che non
abbia una prova differenziale.

- `inv7_0002/ONDA_UNICA_500.md` — esito dell’onda unica di copertura: 500/500
  localizzate, 72 `compila`, 428 ancora da correggere, 0 equivalenze dichiarate.
- `inv7_0002/ONDA_1_INV7.md` — dettaglio dell’Onda 1: 18 funzioni, 11 test,
  offset e limiti.

## Verifica

```bash
cargo test --manifest-path "codice_in_rust_completamente_corretto/inv7_0002/corretto/Cargo.toml"
cargo test --lib inv7_corretto_0002
```

Il primo comando verifica il crate isolato; il secondo verifica il modulo
integrato nella libreria principale. I test coprono valori, offset, flag e
puntatori; non dichiarano ancora l'equivalenza runtime con l'originale.

## Prossimi passi

1. Proseguire con le funzioni semplici residue dello stesso batch, mantenendo
   la mappa indirizzo → metodo.
2. Correggere le funzioni che richiedono tabelle globali (`_InvType*`,
   `_CurrencyHasSymbol`, `_IsEuroCurrency`) solo dopo aver estratto i byte
   originali, senza inventarli.
3. Collegare i moduli corretti ai percorsi del prodotto quando esiste un
   modello dati Rust equivalente; per ora l'integrazione è a livello di
   libreria e test, non ancora di interfaccia.
