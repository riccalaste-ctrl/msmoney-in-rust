# DESIGN_DIRECTION.md — Il carattere di Cifra

Stato: v1.0. **Integra e in parte sostituisce `DESIGN_SYSTEM.md`.** Dove i due documenti divergono, vale questo (ADR-0010).
Cosa sostituisce: §1 (direzione), §5 (Panoramica come Bento di card uguali), l'uso dell'elevazione 2.5D su tutti i contenitori, gli stati di caricamento con shimmer.
Cosa resta: token di colore/spazio/tipografia di base, accessibilità, densità, tastiera, verifica visiva, Command Palette, Privacy Mode.

## 1. Perché cambiamo
Una griglia di card tutte uguali, con angoli tondi, ombra morbida, icona in cerchio colorato e numero grande con freccetta verde è oggi **il** marchio di un'interfaccia generata. Il Bento "a card uniformi" ha lo stesso problema. Restano valide l'idea di modularità e la profondità leggera, ma applicate con criterio: **la profondità serve a dire cosa è interattivo o in primo piano, non a decorare ogni contenitore**.

## 2. Idea guida: la pagina del buon contabile
Cifra si presenta come un **quaderno di conti ben fatto**, moderno: pagine con un protagonista chiaro, righe sottili al posto dei box, cifre composte con cura, note a margine, totali sottolineati due volte. L'effetto: sembra progettato da una persona che ama i numeri, non assemblato da componenti.
Non è nostalgia: niente carta finta, niente texture, niente grafica "vintage". È un **linguaggio di impaginazione** preso dalla stampa finanziaria e dai rendiconti.

## 3. Segnali di "generato" da evitare (divieti)
1. Griglie di card identiche con ombra e raggio uguali. Massimo **2 contenitori con ombra** per schermata.
2. Icona dentro cerchio/quadrato colorato sopra ogni titolo. Le icone si usano per azioni, non per decorare.
3. Gradienti, alone luminosi, glassmorphism, sfondi sfumati, emoji, "sparkle" per l'IA.
4. Verde/rosso su ogni numero con freccia ▲▼. Il colore compare **solo dove c'è un giudizio** (scostamento, avviso), non sui saldi.
5. Etichette minuscole in MAIUSCOLO grigio spaziato su ogni blocco.
6. Tutto centrato e simmetrico; tre colonne di pari peso.
7. Saluti e frasi di marketing ("Bentornato!", "Ops!", "Ottimo lavoro!").
8. Grafici con aspetto di libreria predefinita: legenda staccata, barre arrotondate, griglia pesante, tooltip generico.
9. Skeleton con scintillio, spinner ovunque, animazioni di ingresso su ogni elemento.
10. Pillole e badge su ogni cosa; più di un tipo di "chip" per schermata.
11. Spaziature a caso o sempre uguali: la gerarchia nasce da pesi diversi.
12. Ombre colorate, bordi neon, angoli iper-arrotondati.

## 4. Principi di carattere
1. **Un protagonista per pagina.** Una cosa grande e chiara (il Sankey, il patrimonio netto, la matrice); il resto è di supporto, più piccolo e senza box.
2. **Righe, non scatole.** Sezioni separate da filetti da 1 px e da spazio. Un riquadro tonale si usa solo per un modulo davvero autonomo (es. il Sankey).
3. **A margine.** Ogni pagina T1/T4/T5 ha una **colonna laterale destra** (280 px) con note brevi: come si calcola una cifra, ipotesi usate, insight. Si chiude con un tasto. È la firma funzionale del prodotto: spiega senza interrompere.
4. **Conti fatti a regola d'arte.** Nei rendiconti: puntini di guida tra voce e importo, totale con **doppia sottolineatura**, importi allineati sulla virgola, importi negativi con segno "−" (mai solo colore).
5. **Colore con parsimonia.** Saldi e importi in inchiostro. Colore solo per: azione primaria, scostamento rilevante, avviso, selezione.
6. **Selezione come evidenziatore.** Riga/cella selezionata = fondo ocra tenue, come un evidenziatore sul foglio. È un dettaglio riconoscibile e coerente.
7. **Spunte da revisore.** Nella riconciliazione e nelle liste di controllo, la spunta è un tratto disegnato a mano libera in SVG (un solo glifo, sempre lo stesso), non un checkbox standard.
8. **Titoli a serif, interfaccia a grotesque.** Il serif dà voce alle pagine e alle cifre-eroe; il grotesque tiene ordinata l'interfaccia. Mai più di 2 famiglie + 1 mono per le cifre di registro.
9. **Sottotitolo-domanda.** Ogni pagina mostra, sotto il titolo, in corsivo e in una riga, la domanda a cui risponde (`SITEMAP.md`). Dà scopo alla pagina e distingue il prodotto.
10. **Profondità con significato.** Ombre solo su: popover, finestre di dialogo, elemento in trascinamento, card realmente cliccabile in hover. Le superfici statiche si distinguono per tono e filetto.
11. **Movimento che spiega.** Le transizioni mostrano un cambiamento reale (un flusso del Sankey che si ridisegna, una riga che si sposta). Niente ingressi decorativi. Massimo 200 ms.
12. **Niente finzione artigianale.** "Fatto da un umano" significa decisioni coerenti e dettagli curati, non finte pennellate o texture.

## 5. Token aggiuntivi (si sommano a `DESIGN_SYSTEM.md` §2–4)

### Colore (contrasto verificato)
| Token | Light | Dark | Uso |
|---|---|---|---|
| `--terra` | `#A8481F` | `#E69A74` | scostamento negativo, avviso, negativi in tabella (5,6:1 / 7,2:1) |
| `--inchiostro-blu` | `#2B4A7A` | `#8FB0E6` | link, informazione, note a margine (8,5:1 / 7,4:1) |
| `--ocra-testo` | `#7A5600` | `#E2C25E` | testo di evidenziazione, "attenzione" lieve (6,4:1 / 9,4:1) |
| `--evidenziatore` | `#F1DC8C` | `#4A3E12` | fondo di selezione e di nota (testo su di esso ≥ 8,8:1) |
Sostituiscono `--neg`/`--warn` dove coincidono. `--pos` resta il verde petrolio ma si usa solo per azioni e miglioramenti significativi, non per i saldi.
Palette dei grafici (`--cat-1…8`): derivata da petrolio, terra, inchiostro-blu, ocra e tre neutri caldi; validata in M0-14 con simulatore di daltonismo (deuteranopia/protanopia/tritanopia).

### Scala heatmap (divergente, centro = soglia scelta dall'utente)
`#8C3A18` · `#B85A2E` · `#E6B497` · `#F3F0E6` (centro) · `#B5D6CA` · `#4C9C82` · `#0F6E56`
Terra → petrolio è leggibile anche in daltonismo perché varia di **luminosità** e non solo di tinta. Il testo di ogni cella è scelto in automatico fra `#1B2321` e `#FFFFFF` (contrasto ≥ 4,5:1 su tutti i passi). **I numeri sono sempre scritti nelle celle**: il colore non è l'unico canale.

### Filetti e layout
- `--filetto`: 1 px `--border-subtle` (sezioni) · `--filetto-forte`: 1 px `--border-strong` (testate) · `--doppio`: due righe da 1 px a 2 px di distanza (totali).
- Pagina: colonna principale a 12 colonne con **margine laterale di 48 px** su schermi ≥ 1366; colonna "a margine" 280 px opzionale; larghezza massima del contenuto di testo 68 caratteri.
- Spaziatura verticale a ritmo di **8 px**, con salti a 24/48 px fra sezioni: la gerarchia viene dal ritmo.

### Tipografia (conferma e regole d'uso)
- **Newsreader** (serif): titoli di pagina (32), cifre-eroe (44), titoli di sezione (20). Peso 500. Cifre tabellari se disponibili (verifica M0-14).
- **Instrument Sans**: tutta l'interfaccia (13/14 px). Etichette in minuscolo con peso 500 e colore `--text-secondary`.
- **IBM Plex Mono** (o cifre tabellari del grotesque, secondo la prova M0-14): importi nel registro.
- Corsivo serif per il sottotitolo-domanda e per le note a margine.
- M0-14 deve confrontare **due coppie** di font candidate su una pagina vera (Sankey + rendiconto + matrice) e proporre la migliore; nessuna scelta "al buio".

## 6. Template di pagina (si costruisce solo con questi)
**T1 Tavola** — testata (titolo serif, sottotitolo-domanda, periodo) · protagonista (largo 8–12 colonne) · sezioni di supporto separate da filetti, larghezze **diverse** tra loro · colonna "a margine" opzionale. Usato per Oggi, Flussi, Performance, Obiettivi.
**T2 Registro** — testata compatta · barra filtri · griglia a tutta altezza (virtualizzata) · barra di stato con somme della selezione. Nessun box attorno alla griglia.
**T3 Scheda** — testata con nome e **cifra-eroe**; sotto, schede a testo (Panoramica · Storico · Documenti · Note); a destra "a margine". Usato per immobile, strumento, polizza, mutuo.
**T4 Simulatore** — colonna sinistra 320 px con i **parametri** (etichette chiare, valori con unità, bottone "Ripristina"); centro: risultato principale (ventaglio, matrice, tabella); a margine: **ipotesi usate** e "come si legge". Ogni risultato riporta seme, data e versione delle regole. Etichetta fissa: "Scenario simulato, non previsione".
**T5 Rendiconto** — foglio stampabile: testata, righe con puntini di guida, subtotali, totale con doppia sottolineatura, note a piè di pagina. Stessa impaginazione a schermo e in PDF.
**T6 Procedura** — passi numerati a sinistra in testo, un solo compito per passo, sotto: "Indietro / Continua". Per primo avvio, import, riconciliazione, profilo investitore.

## 7. Schermate-tipo
**Oggi / Il quadro (T1).** In alto: data in lettere ("domenica 6 dicembre") e periodo. Protagonista: **Sankey** su tutta la larghezza, con 2–3 annotazioni scritte (es. "Qui il saldo dal conto estero") e il totale del periodo in serif. Sotto, tre sezioni di larghezze diverse separate da filetti: *Il punto sui conti* (mini-rendiconto con puntini e doppia sottolineatura sul patrimonio netto), *Prossime scadenze* (elenco a righe), *Il portafoglio nell'anno* (cifra-eroe, linea sottile, scostamento dal benchmark). A margine: due o tre note brevi e spiegabili. Nessuna card con icona.
**Matrice delle allocazioni (T4).** A sinistra parametri; al centro heatmap 11 × N con numeri nelle celle, riga dell'allocazione attuale con cornice 2 px in `--evidenziatore`, scala con soglia modificabile; sotto la seconda matrice (capitale al 10° percentile); a margine: ipotesi di rendimento, volatilità e correlazione per classe (modificabili), costi e imposte considerati, avvertenza.
**Ventaglio Monte Carlo.** Fascia 10–90 % tratteggiata a linee sottili (non gradiente), mediana in linea piena, 5–10 percorsi campione in grigio caldo, etichette dirette sulle linee, asse in euro reali/nominali selezionabile, marcatore dell'anno di pensionamento.
**Scheda immobile (T3).** Cifra-eroe = valore stimato con la sua **data**; sotto, grafico a scalini delle valutazioni (non linea liscia: le stime sono punti nel tempo); costi annui in rendiconto; mutuo collegato; rendimento netto spiegato a margine.

## 8. Grafici: regole
- **Etichette dirette** al posto di legende; massimo 1 legenda per grafico solo se indispensabile.
- Linee da 1,5 px, punti solo dove c'è un dato reale; griglia a filetto `--border-subtle`, solo orizzontale.
- **Annotazioni scritte a mano nel prodotto** (dall'utente tramite Nota rapida o automatiche: "acquisto casa", "estinzione mutuo") ancorate alla data.
- Barre a spigolo vivo; assi con tacche piccole; numeri sempre formattati all'italiana.
- Bande d'incertezza con **tratteggio**, non con trasparenza sfumata.
- Ogni grafico: vista tabellare equivalente, descrizione testuale, navigazione da tastiera.
- Il Sankey: nodi come tratti verticali sottili con etichetta a lato; flussi con opacità uniforme e bordo a filetto; il disavanzo ("dal patrimonio") in `--terra`.
- Nessun grafico a torta 3D, a doppio asse ambiguo o con effetti.

## 9. Voce e testi (profilo)
Italiano **chiaro, asciutto, preciso**; dai del "tu"; frasi brevi; niente esclamazioni; niente gergo non spiegato; calore attraverso la precisione, non attraverso l'entusiasmo. Le date in lettere dove possibile; gli importi sempre con unità.
| Invece di… | Scrivi… |
|---|---|
| "Ops! Qualcosa è andato storto 😕" | "Non sono riuscito a leggere il file. Il formato non corrisponde al profilo scelto: controlla il separatore o scegli un altro profilo." |
| "Nessun dato disponibile" | "Qui non c'è ancora nulla. Importa un estratto conto o registra il primo movimento." |
| "Sei in ottima forma finanziaria! 🎉" | "Nel periodo hai messo da parte il 22 % delle entrate, due punti più dell'anno scorso." |
| "Sicuro di voler eliminare?" | "Eliminare il conto «Fineco Titoli» e i suoi 1.204 movimenti? Puoi annullare per questa sessione." |
| "Calcolo in corso…" (sempre) | "Sto simulando 10.000 percorsi… 6.200 fatti." (con progresso reale e tasto Annulla) |
Regole: ogni errore dice **cosa è successo, perché, cosa fare**; ogni conferma nomina l'oggetto e dice cosa accade; ogni cifra calcolata può mostrare "come si calcola" a margine.
Banner fiscali/di rischio: sobri, una riga, in `--ocra-testo` su `--evidenziatore`, sempre con il link a "Regole in vigore" o alle ipotesi.

## 10. Checklist di revisione umana (parte della Definition of Done di ogni pagina)
1. Togli il logo: la schermata è riconoscibile come Cifra?
2. C'è **un solo protagonista**? Si capisce dove guardare in 2 secondi?
3. Più di 2 contenitori con ombra? Se sì, rimuovi.
4. Ci sono icone decorative, emoji, gradienti, verde/rosso su saldi? Se sì, rimuovi.
5. Le cifre sono allineate sulla virgola e con la stessa precisione per colonna?
6. Le larghezze delle sezioni sono tutte uguali? Se sì, ridisegna con ritmo.
7. Il testo ha la voce del §9, senza esclamazioni né frasi fatte?
8. Ogni grafico ha etichette dirette, tabella equivalente e annotazioni utili?
9. Le ipotesi dei calcoli sono visibili a margine?
10. Il risultato regge in dark mode e in densità compatta, a 150 % di scala?
Chi esegue il task allega gli screenshot e risponde punto per punto. **Il proprietario ha l'ultima parola.**

## 11. Identità
- **Marchio:** il task DES-01 propone **tre** alternative in SVG (non una): wordmark minuscolo in serif con un dettaglio sulla "C" (apertura che richiama una cifra o un'unità di misura) · monogramma geometrico costruito con cerchio e filetto · segno numerico astratto. Il proprietario sceglie. Il nome "Cifra" è soggetto a verifica di anteriorità (Gate L): fino ad allora i file si chiamano `marchio-provvisorio`.
- **Icona dell'app:** semplice, leggibile a 16 px, in verde petrolio su carta chiara; versione scura dedicata.
- **Installer e schermata di avvio:** sobri, con il solo marchio e una riga di testo; niente barre animate decorative.
- **Pagina "Informazioni":** versione, licenze, e una riga di colophon (carattere tipografico e anno): è un tocco da prodotto fatto con cura.

## 12. Come l'agente applica questo documento
1. **DES-01** (prima di costruire pagine nuove): aggiornare i token (colori, filetti, doppia sottolineatura), creare i **6 template** come componenti con storie e screenshot, creare le tre proposte di marchio, aggiornare `DESIGN_SYSTEM.md` rimuovendo le parti sostituite, scrivere ADR-0010. Fatto quando: una pagina di prova per ciascun template passa la checklist del §10 e tutti i controlli di `DESIGN_SYSTEM.md` §11. **[CONFERMA]** sul risultato visivo.
2. Poi, per ogni pagina di `SITEMAP.md`: usare il template indicato, non inventare layout.
3. Se un requisito di design confligge con un'esigenza funzionale, l'agente si ferma e propone un'eccezione motivata: non la applica da solo.
