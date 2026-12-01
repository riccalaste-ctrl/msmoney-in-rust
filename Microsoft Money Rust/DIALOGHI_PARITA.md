# Parità dialoghi — L1/L2/L3

Generato da `tools/dialog_reports.py` il 2026-11-16T21:25:20+00:00 dal manifest `screenshots\replica\record_manifest.json` e dai PNG della stessa run.

- Binario: `C:\Users\Utente1\Desktop\File Riccardo\Money2000_REA\microsoft money replica 1 a 1 in rust\Microsoft Money Rust\target\debug\shell_native.exe`
- SHA-256 binario: `a0f0bd90582d3d21dab6cd31e80001ac5712ab430ae563ccce2bbcd265281278`
- Archivio: `per dialogo: assets/sample.mny (mnyob99/mnyagent) + screenshots/loan_fixture.mny (prestiti)`
- SHA-256 archivio: ``
- Firme catturate: **14**
- PNG più vecchi del binario: **13** (mnyob99:130, mnyagent:130, mnyob99:12000, mnyob99:12072, mnyob99:12042, mnyob99:12345, mnyob99:12346, mnyob99:12347, mnyob99:12348, mnyob99:16168, mnyob99:12324, mnyob99:12289, mnyob99:12233)

| Firma | L1 | L2 | L3 | Pixel diversi | Su |
|---|---:|---:|---:|---:|---:|
| `mnyagent:130` | esatto | esatto | esatto | 0 | 159744 |
| `mnyob99:12000` | esatto | esatto | differente | 16327 | 231393 |
| `mnyob99:12042` | esatto | esatto | differente | 6088 | 30592 |
| `mnyob99:12072` | esatto | esatto | differente | 11817 | 171710 |
| `mnyob99:12233` | esatto | esatto | differente | 6826 | 91770 |
| `mnyob99:12289` | esatto | esatto | differente | 14115 | 77814 |
| `mnyob99:12324` | esatto | esatto | differente | 4087 | 170924 |
| `mnyob99:12345` | esatto | esatto | differente | 7414 | 170924 |
| `mnyob99:12346` | esatto | esatto | differente | 7325 | 170924 |
| `mnyob99:12347` | esatto | esatto | differente | 5273 | 170924 |
| `mnyob99:12348` | esatto | esatto | differente | 4008 | 170924 |
| `mnyob99:12454` | esatto | esatto | differente | 29704 | 154066 |
| `mnyob99:130` | esatto | esatto | differente | 4258 | 151380 |
| `mnyob99:16168` | esatto | esatto | differente | 4490 | 24017 |

**Firme a 0 px con L1/L2 esatti: 1/14.**

## Regioni di `mnyob99:130`

| Regione | Pixel diversi |
|---|---:|
| radio STATIC 1208/1209 | 2752 |
| disclaimer STATIC 1230 | 13 |
| resto del dialogo | 1493 |

Totale dialogo: **4258** px.

## Attribuzione delle regioni di `mnyob99:130`

| Controllo | Rettangolo cliente | Pixel diversi | Meccanismo |
|---|---|---:|---|
| 3 `Conto non tenuto presso una banca, u` | [140,117,281,31] | 2665 | radio: advances GDI+ ClearTypeGridFit; il testo GDI TextOut è più stretto |
| 2 `Conto tenuto presso:` | [141,66,128,16] | 656 | geometria/stato del controllo |
| 9 `Avanti >` | [282,313,68,20] | 242 | pulsante Avanti: ancoraggio footer e bordo default |
| 8 `< Indietro` | [209,313,66,20] | 235 | pulsante Indietro: ancoraggio footer e stato disabilitato |
| 10 `Annulla` | [356,313,68,20] | 196 | pulsante Annulla: ancoraggio footer e superficie beige |
| 4 `` | [198,86,224,21] | 71 | combo: chiusa a 21 px e y originale, non altezza lista 70 |
| 0 `XBANK` | [12,11,116,276] | 43 | bitmap XBANK: geometria/estensione del controllo, non il DLU 77×170 |
| 5 `` | [200,88,203,17] | 16 | geometria/stato del controllo |
| 6 `<b>Nota</b>: i servizi bancari in li` | [141,161,278,120] | 12 | disclaimer: bordo ClearType del run grassetto `Nota` |

Fuori dai rettangoli dei controlli: **122** px.
