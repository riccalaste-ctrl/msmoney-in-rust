# PAT-1 — Stato patrimoniale

Data: 2026-12-09. Pagina T5 `Rendiconto` della divisione *Patrimonio* (`SITEMAP.md` §3.4, §7 passo 3).

## Cosa è stato fatto
- La sintesi della divisione *Patrimonio* non è più una griglia di card Bento: è una pagina **T5 `Rendiconto`** (`embedded`) con titolo «Stato patrimoniale» e domanda «Quanto valgo, e di cosa sono fatto?».
- **Cifra-eroe** del patrimonio netto alla data scelta; accanto, *Nominale* e *Reale (euro di oggi)*.
- **Rendiconto**: `Liquidità`, `Investimenti`, `Altri beni`, `Totale attività` (doppia sottolineatura), `Passività`, `Patrimonio netto` (doppia sottolineatura). Puntini di guida fra voce e importo, importi allineati a destra.
- **Macchina del tempo** a cursore sui 24 mesi (fine mese), con «Oggi» e data in lettere nella testata; ogni posizione aggiorna cifra-eroe e rendiconto.
- **Tabelle alternative**: composizione dell'attivo con quote (`Liquidità`, `Investimenti`, `Altri beni`) e valori del patrimonio nel tempo (nominale e reale). Grafico ad area con reale tratteggiato, senza gradienti.
- A margine: macchina del tempo, regola «patrimonio netto = attività − passività», indice dei prezzi con area, data e fonte, nota sul perimetro.
- Barra di stato con mesi di storia e data. Voce di secondo livello rinominata «Stato patrimoniale» (prima «Sintesi»).
- La sezione «Voci patrimoniali» (PAT-8) resta una tavola separata, invariata.

## Dati e calcoli
Nessun calcolo nuovo. La pagina legge `WealthDto` del comando `wealth(as_of)`:
- `net_worth` per la data del bundle: `liquid`, `invested`, `other_assets`, `assets`, `liabilities`, `net`;
- `history` per la macchina del tempo: ogni punto a fine mese con gli stessi campi e `real_net`;
- `inflation` per la nota sulle fonti.

`real_net` è presente solo se l'indice dei prezzi esiste alla data del punto e alla data corrente: senza indice la pagina dichiara l'assenza e mostra «—», non un valore inventato. Le quote della tabella sono rapporti fra gli importi del motore, formattate con `Intl` (stessa regola della pagina precedente).

## Difetti corretti
1. La testata di shell restava sopra il titolo T5: «Patrimonio / Stato patrimoniale» seguito di nuovo da «Stato patrimoniale». Aggiunta l'esclusione di `wealth` in `App.tsx`, come per le altre pagine editoriali.
2. A 1366×768 il rendiconto finiva sotto la piega e «Passività» restava tagliata. La macchina del tempo è passata a margine e la tabella vive in una regione scorrevole focalizzabile.
3. Con patrimonio a zero la pagina elencava tre righe a zero e il grafico piatto. Ora il messaggio sostituisce la tavola, la composizione non compare e il grafico non si disegna.
4. Nel vuoto il valore reale mostrava `0,00 €` mentre il nominale mostrava «—». Ora entrambi mostrano «—» e la cifra-eroe dichiara «Nessun dato».
5. La sezione di composizione cadeva subito sotto la barra di stato, con il titolo tagliato. I due riepiloghi sono ora affiancati e richiudibili.
6. La macchina del tempo a margine schiacciava il cursore e tagliava «Oggi»: cursore a tutta larghezza e comandi su una riga sotto.

## Verifiche
- `./node_modules/.bin/tsc -b` → 0.
- `bun test src` → **149 pass, 0 fail, 773 expect, 29 file** (5 test di `Wealth.test.tsx`, incluso il vuoto).
- `bun run build` → 0 (solo l'avviso noto sui chunk oltre 500 kB).
- `playwright test` (suite completa, tutti i progetti) → **396 pass, 0 fail, exit 0, 28,6 m**.
- `playwright test --project=patrimonio` → **3/3**: voci e importi uguali a `wealth.net_worth` del motore, macchina del tempo sulla prima e sull'ultima data con i valori del motore, vuoto dichiarato senza righe.
- `playwright test --project=a11y -g patrimonio` → **8/8**: axe senza violazioni serie o critiche, tastiera, reflow al 200%, landmark e nomi accessibili.
- `playwright test --project=chromium -g patrimonio --update-snapshots` → **2 storie, 32 PNG** (light/dark × comoda/compatta × 1366×768 e 1920×1080 × scala 1×/1,5×). Scatti ispezionati: `m1-05-schermate--patrimonio-light-comfortable-1366x768-1x`, `...-dark-compact-1366x768-1x`, `...-dark-comfortable-1920x1080-1x`, `m1-05-schermate--patrimonio-vuoto-light-comfortable-1366x768-1x`, `...-vuoto-dark-compact-1920x1080-1x`.
- Numeri visti a schermo a 1366×768: patrimonio netto **205.135,41 €**, attività 371.859,44 € (liquidità 27.683,44 €, investimenti 26.676,00 €, altri beni 317.500,00 €), passività 166.724,03 €.

## Checklist `DESIGN_DIRECTION.md` §10
1. **Riconoscibile come Cifra senza logo?** Sì: serif, filetti, puntini di guida, doppia sottolineatura, note a margine.
2. **Un solo protagonista?** Sì: la cifra-eroe del patrimonio netto, subito sopra il rendiconto.
3. **Più di due contenitori con ombra?** No: nessun contenitore con ombra.
4. **Icone decorative, emoji, gradienti, verde/rosso sui saldi?** No. Solo il reale tratteggiato in ocra.
5. **Cifre allineate sulla virgola?** Sì, `tabular-nums` e colonna importi a destra.
6. **Larghezze tutte uguali?** No: hero, rendiconto e riepiloghi hanno pesi diversi.
7. **Voce del §9?** Sì: frasi brevi, nessuna esclamazione, date in lettere.
8. **Grafici con etichette dirette, tabella equivalente e note?** Sì: due tabelle alternative e asse con mesi.
9. **Ipotesi visibili a margine?** Sì: regola, indice dei prezzi con fonte, nota sul perimetro.
10. **Regge in dark e compatto al 150 %?** Sì: dark comoda/compatta e scala 1,5× nella matrice.

## Limiti dichiarati
- Righe per singolo conto di debito non mostrate: `WealthDto` espone solo il totale delle passività. Servono saldi per conto nel DTO.
- Stati di caricamento ed errore restano quelli della shell: il patrimonio arriva con il bundle già caricato (`/api/bundle`), come per Conti e Rendiconti. La pagina ha gli stati vuoto e «indice assente» propri.
- Prova con Narrator/NVDA e scala Windows reale restano prove umane (M5-04).
- Nessun commit e nessun push: HEAD resta `d8a3fee`.
