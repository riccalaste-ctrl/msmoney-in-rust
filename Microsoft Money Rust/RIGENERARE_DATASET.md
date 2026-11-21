# Rigenerare il dataset `dataset_nostro.mny`

Il `.mny` di prova è un **artefatto di build**: non sta in git e si ricostruisce
da tre ingressi tracciati, senza Money e senza rete.

## Cosa sta in git

| percorso | cos'è |
|---|---|
| `dataset/archivio_completo.json` | il seed dei dati, testo leggibile: 7 conti, 19 categorie, 738 operazioni, 39 fatture con 78 righe, 8 clienti e fornitori, 6 titoli con 6 posizioni, 9 acquisti, 30 scadenze, i termini del prestito, i 288 budget. Contiene anche il blocco `motore`, che è la fotografia delle tabelle del database |
| `dataset/seed/schema.sql` | lo schema del database del motore (43 statement), testo |
| `dataset/seed/scheletro_money.mny.gz` | lo scheletro scritto da Money (452 pagine, 2 righe in `htrn`), compresso: 267 KB invece di 1,85 MB. Non è sintetizzabile — è l'unico binario della catena e sta qui perché il builder ne copia pagine e definizioni di tabella |
| `tools/prepara_dataset.py` | ricostruisce gli ingressi: decomprime lo scheletro (verificandone l'impronta SHA-256) e ricrea il database dal seed e dallo schema |

Non stanno in git, perché sono artefatti: `dataset/mny/archivio_completo.mny`
(decompresso dallo scheletro), `dataset/archivio_completo.db`,
`dataset/mny/dataset_nostro.mny`, `dataset/mny/campi_*.json`.

## I comandi

Dalla cartella `Microsoft Money Rust`:

```bash
# 1. ingressi: scheletro .mny e database del motore  (--forza per rifarli da zero)
python tools/prepara_dataset.py --forza

# 2. l'archivio di prova
cargo run --bin mny_dataset -- dataset/mny/dataset_nostro.mny
```

Atteso dal passo 2: `hUKInvCustomer: 8 clienti`, `hUKInvForm: 39 fatture`,
`hUKInvOrderLine: 78 righe`, `hUKInvVatRate: 4 aliquote`, `hUKInvItem: 10 articoli`,
`hUKInvShipBy: 6 corrieri`, `hUKInvUnitDescriptions: 8 unità`.

## I controlli

```bash
cargo run --bin verifica_campi -- dataset/mny/dataset_nostro.mny dataset/mny/campi_attesi.json
python tools/coerenza.py dataset/mny/dataset_nostro.mny
cargo run --bin confronto_mny -- --mny dataset/mny/dataset_nostro.mny
cargo run --bin mny_copertura -- dataset/mny/dataset_nostro.mny
```

Numeri attesi:

| controllo | atteso |
|---|---|
| `verifica_campi` | 1985 righe, **45.642 valori, 0 scarti** |
| `coerenza.py` | **36 controlli, 0 falliti** (39 fatture × 2 righe, IVA 22/10/4/esente su 78/78, 25 incassi) |
| `confronto_mny` | **338 confronti, 0 scostamenti** |
| `mny_copertura` | **1089/1162 = 93,7%** |

Il file prodotto è deterministico: il suo SHA-256 è

```
8e5e361d5b37ad018d5b286ab021dcf0283b90ffa0f4c6985cb13c1523248006
```

Se cambia, qualcosa nella catena non è più riproducibile.

## Il giro in Money 2000

Su una **copia** del file (Money riscrive l'archivio che apre):

```bash
cp dataset/mny/dataset_nostro.mny "$TEMP/giro.mny"
python tools/money_prova.py "$TEMP/giro.mny"
cargo run --bin verifica_campi -- "$TEMP/giro.mny" dataset/mny/campi_attesi.json
```

Atteso: `esito: pulito`, `mostrato: true` (finestra col nome del file),
`avvisi_apertura` e `avvisi_chiusura` vuoti, `orfani: false`, `risalvato: true`,
e sul file risalvato ancora **45.642 valori con 0 scarti**.
