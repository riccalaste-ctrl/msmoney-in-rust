# Baseline 1:1 — 26/10/2026

Istantanea presa all'inizio della Fase 0. Non è una previsione: è ciò contro cui
si misurano i lotti successivi. Se un numero cambia, si aggiorna il documento
che lo possiede, non questo snapshot.

## Riferimento

| Controllo | Esito |
|---|---|
| Cartella | `../Money2000_Aggiornato` (copia congelata di «money aggiornato») |
| File | 2.127 |
| `python tools/ref_manifest.py --verify` | **identico al manifest** |
| `python tools/golden.py --verify` | **11 pagine con manifest, 0 senza PNG, 0 problemi** |

La cartella `C:\Users\Utente1\Desktop\money aggiornato` non è più presente su
questa macchina: il riferimento verificabile è la copia `Money2000_Aggiornato`.

## Parità misurata

Generata da `python tools/parity.py` il 26/10/2026, stesso archivio
(`reference.mny`, sha256 `370e22840704db6d…`).

| Pagina | Pixel diversi | % |
|---|---:|---:|
| home | 46.198 | 4,69% |
| conti | 31.417 | 3,19% |
| pagamenti | 101.036 | 10,25% |
| investimenti | 41.799 | 4,24% |
| investimenti_portafoglio | — | manca il riferimento (ultimo 1,75%) |
| investimenti_conti | — | manca il riferimento (ultimo 1,59%) |
| rendiconti | 2.321 | 0,24% |
| rendiconto_destinazioni | 5.575 | 0,57% |
| rendiconto_categorie | 7.455 | 0,76% |
| fatturazione | 29.367 | 2,98% |
| pianificazione | 5.912 | 0,60% |

## Menu e comandi

| Controllo | Esito |
|---|---|
| `python tools/menu_diff.py` | originale 87 voci, guscio 87 voci, **0 differenze** |

## Codice e test

| Controllo | Esito |
|---|---|
| `cargo test` (toolchain GNU) | **233 verdi** (225 libreria + 7 setup + 1 doc-test), 1 di rete ignorato |
| `cargo build --release` | **0 warning** |
| Test della matrice | `python tools/matrix.py --check` |

## Prodotto installato

| Binario | Dimensione | Interfaccia |
|---|---:|---|
| `dist\MSMONEY.EXE` e `%LOCALAPPDATA%\Programs\Money2000\System\MSMONEY.EXE` | 7.538.688 | guscio nativo (GDI); **è il prodotto installato dal 26/10** |
| `target\release\microsoft-money-rust.exe` | 16.869.888 | app egui, congelata come riferimento di confronto e fuori dal pacchetto |

La Fase 1 ha portato il guscio nel pacchetto: `Setup.exe` installa `MSMONEY.EXE`
e il vecchio eseguibile egui non viene più distribuito.

## Come si riproduce

```bash
python tools/ref_manifest.py --verify
python tools/golden.py --verify
python tools/parity.py
python tools/menu_diff.py
python tools/matrix.py --check
rustup run stable-x86_64-pc-windows-gnu cargo test
rustup run stable-x86_64-pc-windows-gnu cargo build --release
```

Nessuna cattura o file di lavoro deve restare nel repository dopo la verifica:
la baseline vive nei manifest e nei PNG certificati.
