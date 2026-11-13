# Catture originali — Money aggiornato

Catture fatte dall'app originale in `money aggiornato/work/payload`, non dalla
replica Rust. Tutte le immagini sono 1360×725 e hanno un manifest JSON con
binari, archivio e passi della sessione.

## Binari

- `msmoney.exe`: `0bb3e0d292ee92eee499022a90390ec8e88b10b833c3760946e05f15210bc11d`
- `mnyob99.dll`: `2e20ab92844719f96b76d434793485efcc16130965286ae000f45985581df3c5`

## Pagine

- Home, Conti, Pagamenti, Investimenti, Pianificazione, Categorie, Rendiconti,
  Fatturazione
- Investimenti → Portafoglio, Conti
- Rendiconti → Disponibilità, Impegni di spesa, Investimenti, Imposte,
  Rendiconti mensili, Preferiti
- Rendiconto → Destinazioni di spesa, Spese suddivise per categoria
- Conti → Fineco Corrente → registro
- Conti → Prestito Test → registro (`01_registro_prestito.png`)

## Copertura del confronto

La raccolta copre **tutte le 22 pagine** lette da `tools/parity.py`. I quattro
rendiconti seguenti sono raccolti in un gruppo attivato tramite
`report_group.json`, verificato mediante gli hash dei PNG e dei manifest:

- Patrimonio netto al 31/12/2026, dettaglio Conti
- Saldo conti al 31/12/2026
- Scadenzario 01/01/2026–31/12/2026
- Valore portafoglio per conto investimenti al 31/12/2026

Le quattro catture sono state eseguite nella stessa sessione dell'originale su
una copia di `.parity/reference_aggiornato.mny`. Ognuna è 1360×725 e risulta
pixel-identica al rispettivo riferimento storico. I precedenti tentativi con
date non applicate sono rimasti in staging diagnostico e non sono attivi.

I riferimenti storici in `screenshots/orig/` restano intatti come fallback
esplicito quando non è presente un gruppo attivo.

## Esclusione

`Imposta Prestito Test` e il dialogo `Modifica prestito rateale` non sono
presenti: il clic sul collegamento HTML della pagina prestito non ha cambiato
pagina. Non è stata fatta una seconda apertura per quel flusso.

Le vecchie catture `screenshots/orig/home.png`, `pianificazione.png` e
`conti.png` sono byte per byte identiche alle nuove e non sono state toccate.
Le prove temporanee della replica e le directory `.tmp_gap010_*` sono state
rimosse.
