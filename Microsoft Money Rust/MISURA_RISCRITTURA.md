# Cosa riscrive Money

Misura su `dataset_conto.mny`: copia aperta e chiusa con il backup rifiutato.

- prima: `4d61dadea6586ec18a80c8a38a08023a8c35be0881a8280fb80bffcfd0bbd5d7` (3870720 byte)
- dopo: `c45702dccfbfb418c63dc2a4d6701f72dc9cccea456cda916256654ed31c4f5f` (3870720 byte)
- tabelle: 72 · con differenze: 2
- righe aggiunte: 0 · rimosse: 0
- celle cambiate: 6
- dimensione: 3870720 → 3870720 byte
- contatore di sessione (3586-3587): 0xFF7F → 0x0100

## I campi che interessano

| tabella | righe | celle cambiate |
|---|---:|---:|
| hstep | 0 (tabella vuota) | 0 |
| hpmt | 0 (tabella vuota) | 0 |
| hacct_2.cstmt | 11 | 0 |
| fUpdated (tutte) | 6 | 0 |

## Sintesi per tabella

| tabella | righe prima | righe dopo | + | − | campi cambiati |
|---|---:|---:|---:|---:|---:|
| hclidat | 90 | 90 | 0 | 0 | 1 |
| hcrnc | 44 | 44 | 0 | 0 | 1 |

## Campi cambiati

### hclidat — 90 → 90 righe (+0 / −0)


| campo | righe cambiate | esempio |
|---|---:|---|
| `rgbVal` | 5 | 18: Bytes([2, 0, 0, 128, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]) → Bytes([2, 0, 0, 128, 0, 0, 0, 0, 0, 0, 0, 0, 255, 255]) |

### hcrnc — 44 → 44 righe (+0 / −0)


| campo | righe cambiate | esempio |
|---|---:|---|
| `dtSerial` | 1 | 43: 2026-11-21 → 2026-12-02 |

## Come leggerlo

Le righe sono accoppiate per la colonna chiave della tabella (il nome della
tabella stessa, altrimenti `szId`); senza chiave si usa il numero di riga.
I valori sono quelli decodificati dal nostro lettore, non i byte grezzi.
