# DESIGN_SYSTEM.md — Cifra

Stato: v1.0. Fonte di verità per l'aspetto. Se un valore non è qui, non esiste: si aggiunge un token con una PR dedicata.

## 1. Direzione
**Direzione editoriale confermata dal proprietario** (ADR 0013 accettata; DES-01 chiusa): una pagina del buon contabile, moderna, con un protagonista, filetti, note a margine e totali a doppia sottolineatura. Densità da strumento professionale, senza texture o nostalgia.
Ergonomia: barra superiore con macro-aree, barra laterale contestuale, area centrale operativa. Aspetto volutamente distinto da qualsiasi software storico: nessuna parità pixel, nessuna terminologia ereditata.

Principi: un protagonista per pagina; colore solo per azione, selezione, scostamento e avviso; ombra riservata a dialoghi, popover, trascinamento e hover di elementi cliccabili; tastiera completa; tabella equivalente per ogni grafico. Le schermate attuali restano da migrare pagina per pagina.

## 2. Token — colore (valori iniziali; contrasto verificato WCAG, ricontrollato in CI)

| Token | Light | Dark | Uso |
|---|---|---|---|
| `--bg-base` | `#F3F1EA` | `#14191A` | sfondo app |
| `--bg-panel` | `#FBFAF6` | `#1B2122` | superficie delle pagine e dei moduli |
| `--bg-raised` | `#FFFFFF` | `#242C2D` | card attive, popover |
| `--border-subtle` | `#E1DDD0` | `#2E3839` | bordi 1px |
| `--border-strong` | `#C5C0AE` | `#44504F` | bordi di focus/selezione |
| `--text-primary` | `#1B2321` | `#E8ECEA` | testo e cifre (15,4:1 / 13,7:1) |
| `--text-secondary` | `#46524E` | `#B0BAB6` | etichette (7,8:1 / 8,2:1) |
| `--text-muted` | `#5E6B66` | `#8F9B97` | note (5,3:1 / 5,7:1) |
| `--brand-700` | `#134E4A` | — | titoli di sezione, nav attiva (9,1:1) |
| `--brand-600` | `#0F6E56` | `#4FB99B` | azione primaria, link (5,9:1 / 6,8:1) |
| `--brand-100` | `#D5EBE3` | `#17332D` | sfondi di selezione |
| `--on-brand` | `#FFFFFF` | `#0B1F1B` | testo su azione primaria (6,2:1 / 7,1:1) |
| `--pos` | `#0F6E56` | `#4FB99B` | entrate/variazioni positive |
| `--neg` | `#A3322A` | `#EB8A7E` | uscite/variazioni negative (6,6:1 / 6,6:1) |
| `--warn` | `#8A5A00` | `#E0AE4F` | avvisi (5,7:1 / 8,0:1) |
| `--info` | `#1F5F8B` | `#6FB0DD` | informazioni (6,6:1 / 6,9:1) |

Token editoriali aggiuntivi: `--terra` #A8481F / #E69A74; `--inchiostro-blu` #2B4A7A / #8FB0E6; `--ocra-testo` #7A5600 / #E2C25E; `--evidenziatore` #F1DC8C / #4A3E12 (light/dark). Scala heatmap `--heat-1…7`: #8C3A18, #B0501F, #E6B497, #F3F0E6, #B5D6CA, #4C9C82, #0F6E56; i numeri restano visibili e il testo va scelto per contrasto. Il secondo passo è stato corretto da #B85A2E a #B0501F: in deuteranopia simulata il testo migliore scendeva a 4,21:1; con il nuovo passo resta ≥ 4,66:1 e i passi adiacenti differiscono di ΔL* ≥ 9,9 anche in deuteranopia, protanopia e tritanopia. I token storici `--neg`, `--warn` e la palette categorie restano in uso nelle schermate precedenti: migrazione e validazione non sono implicite.

Regole: mai `#000000` né `#FFFFFF` come sfondo di pagina; positivo/negativo **sempre** accompagnati da segno (+/−) o icona; palette categorie dei grafici: 8 tinte sobrie distinguibili anche in deuteranopia, definite come `--cat-1…8` (da generare e validare in M0-14 con simulatore di daltonismo).

## 3. Token — tipografia
- **UI:** *Instrument Sans* (OFL). **Cifre e registro:** stessa famiglia con `font-variant-numeric: tabular-nums slashed-zero`; se il test di M0-14 mostra che le cifre tabellari non sono adeguate, fallback *IBM Plex Mono* (OFL) per importi. **Titoli di pagina, sezione e cifre-eroe:** *Newsreader* (OFL), peso 500; corsivo per la domanda e le note a margine.
- Tutti i font **in `woff2` locali**, subset latino esteso (con `€`, `à è é ì ò ù`). Nessun CDN. Fallback: `system-ui`.
- Nota: Inter, Roboto, Plus Jakarta Sans e DM Sans sono scelte ormai onnipresenti nelle UI generate da IA: evitarle è parte dell'identità.
- Scala (px, rapporto ~1.2): 11 · 12 · 13 · 14 (base) · 16 · 20 · 24 · 32 · 44. Interlinea 1.4 testo, 1.15 cifre-eroe. In CSS sono token: `--fs-11…--fs-44`, `--line-body`, `--line-figure`, `--measure-ch` (68 caratteri). Un componente non scrive dimensioni tipografiche in px.
- Allineamento: importi sempre **a destra**, stessa lunghezza decimali per colonna, simbolo valuta in colonna dedicata o suffisso fisso.
- **Dimensione del testo (IMP-5):** le pagine usano misure fisse in px, quindi la scala non passa dai token `--fs-*`: `html[data-text-size="large"] body { zoom: 1.08 }` e `html[data-text-size="xlarge"] body { zoom: 1.16 }` ingrandiscono tutta l'interfaccia senza lasciare aree fuori scala. `normal` non scrive l'attributo, quindi i riferimenti visivi non cambiano. La scelta vale subito, resta su questo dispositivo e non entra nell'archivio.

## 4. Token — spazio, forma, profondità, movimento
- **Spaziatura:** base 4 px → `1:4 2:8 3:12 4:16 5:24 6:32 7:48`, come token `--space-1…--space-7`. Gap comoda 16 px / compatta 12 px. Anche margini, padding e gap usano questi token: restano in px solo i punti di rottura `@media`.
- **Raggi:** `r-sm 6` · `r-md 10` · `r-lg 14`. Bordo standard 1 px `--border-subtle`.
- **Filetti:** `--filetto` per sezioni, `--filetto-forte` per testate, `--doppio` per totali; margine 48 px e colonna laterale 280 px su desktop. Ritmo verticale 8 px, salti 24/48 px.
- **Elevazione:** nessuna ombra sulle superfici statiche; ombre solo su popover, dialoghi, trascinamento e hover di elementi realmente cliccabili, massimo due contenitori con ombra per schermata. I vecchi token restano per schermate non ancora migrate.
- **Movimento:** durate 120 / 160 / 200 ms; curva a molla leggera (`cubic-bezier(.2,.8,.2,1)`); solo `transform` e `opacity`. Rispettare `prefers-reduced-motion` (nessuna traslazione, solo dissolvenza). Nessun parallasse, nessuna animazione continua.
- **Densità:** *Comoda* (riga 36 px) e *Compatta* (riga 28 px), commutabile da Impostazioni e da scorciatoia. Tutti i componenti la supportano.

## 4bis. Layout
- Finestra minima 1100×680; ottimizzata 1366×768 → 2560×1440; scalatura Windows 100–200% testata.
- **Struttura:** barra superiore (macro-aree, ricerca/Command Palette, Privacy Mode, blocco, periodo globale) · barra laterale contestuale (azioni rapide e sotto-sezioni, comprimibile) · area centrale. Barra di stato: stato cifratura, ultimo salvataggio, ultimo aggiornamento prezzi.
- **Divisioni principali:** Quotidiano · Portafoglio · Patrimonio · Rendiconti · Sistema. Il menu superiore non ripete mai le voci della sidebar.
- **Sidebar contestuale:** contiene solo le sezioni interne alla divisione attiva (es. Portafoglio → Posizioni · Allocazione; Patrimonio → Sintesi · Voci patrimoniali). Sotto 1024 px le stesse sezioni restano raggiungibili con una barra compatta orizzontale sotto la testata.
- Il layout deve ridursi con grazia sotto 1280 px mantenendo la navigazione interna compatta.

## 5. Panoramica (schermata iniziale)
Direzione proposta: T1 Tavola con Sankey protagonista, annotazioni e totale; sotto, sezioni di larghezze diverse separate da filetti per conti, scadenze e portafoglio; note a margine. Non una griglia di card uniformi. Questa è la specifica futura: la schermata attuale non è stata migrata in DES-01.

### Template T1–T6
T1 Tavola: testata, protagonista e sezioni di supporto; T2 Registro: filtri, griglia virtualizzata fornita dalla pagina, stato; T3 Scheda: cifra-eroe, sezioni testuali, note; T4 Simulatore: parametri, risultato e ipotesi, con seme/data/regole e avvertenza; T5 Rendiconto: righe, totali e note stampabili; T6 Procedura: passi e azioni. Componenti e storie in `apps/cifra-desktop/src/components/EditorialTemplates*`. Ogni pagina concreta deve completare interazioni, accessibilità, dati e stampa secondo i propri requisiti.

### Reddito passivo (Panoramica)
- Card a tutta larghezza: cinque indicatori in riga (ultimi 12 mesi, media mensile, previsione 12 mesi, yield on cost, yield corrente). La previsione dichiara se usa lo storico o i proventi futuri inseriti.
- Sotto, due sezioni affiancate: calendario dei prossimi proventi (data, strumento/affitto, lordo) e rendimento per strumento (proventi 12 mesi, yield on cost, yield corrente). Tabelle con didascalia, intestazioni e regione focalizzabile; "—" quando non ci sono proventi o la base non è positiva.
- Importi sempre lordi; la nota dice che la ritenuta dipende da regole fiscali verificate e non è calcolata. In Privacy Mode si mascherano importi e percentuali, non le etichette.

### Sankey (specifica)
- Flusso: **Fonti di entrata → Entrate → Macro-categorie (spese fisse, spese variabili, imposte, risparmio, investimenti, …) → Sottocategorie** (drill-down al clic su un nodo; clic su un flusso = registro filtrato).
- **Disavanzo:** se le uscite superano le entrate, nodo sorgente "Dal patrimonio" visibile e spiegato nel tooltip.
- **Invariante:** Σ ingressi = Σ uscite per ogni nodo (i dati arrivano da `cifra-engine`, mai calcolati nel front-end). Test: il totale del Sankey coincide con il rendiconto.
- Confronto periodi: nodi del periodo precedente come "ombra" con variazione in %; tooltip con importo, quota, variazione.
- Libreria: `d3-sankey` (layout) + SVG proprio. Nodi minori sotto soglia raggruppati in "Altro". Ordine stabile per gruppo (categorie contigue sotto il gruppo che le finanzia, gruppi per importo) così i rami finali non si sovrappongono; etichette con alone sul fondo pannello. Vista tabellare alternativa, modalità tastiera (frecce tra nodi, Invio = drill-down).

## 5.1 Patrimonio (macchina del tempo)

- Card a tutta larghezza con slider della data (24 punti mensili), valore selezionato e pulsante «Oggi»; il cursore è un `input[type=range]` con etichetta accessibile e `aria-valuetext` in data italiana.
- Card Sintesi: patrimonio netto nominale in cifra eroe, accanto il valore reale in euro di oggi. Il grafico mostra la serie nominale continua e quella reale tratteggiata, con tabella alternativa espandibile (data, nominale, reale).
- La composizione (liquidità, investito, altri beni, passività) e la tabella «Voci patrimoniali» seguono la data scelta, non sempre l'oggi. Ogni riga mostra la data di valutazione e la fonte; immobili, veicoli e TFR usano l'ultima valutazione non successiva alla data. Anche le barre di composizione hanno una tabella espandibile con voce, valore e quota.
- Se manca un indice dei prezzi alla data del punto o alla data corrente, il valore reale è «—» e la nota dice che resta nascosto: nessun valore reale viene dedotto o interpolato. L'indice usato è sempre dichiarato con area, data e fonte.

## 5.2 Analisi e Pianificazione

- **Analisi:** le categorie principali e le entrate/uscite mensili hanno ciascuna una tabella equivalente in un `<details>`, con categoria, importo e mese; in Privacy Mode importi e percentuali sono offuscati anche nelle tabelle.
- **Pianificazione:** le barre di avanzamento FIRE e degli obiettivi sono `role="progressbar"` con etichetta e valore, affiancate dalla percentuale e dagli importi in testo; l'ammortamento del mutuo è già una tabella con rata, interessi, capitale e debito residuo. Nessun grafico resta senza una rappresentazione tabellare o testuale equivalente.
- Le tabelle alternative non duplicano il grafico a vista: restano chiuse in `<details>` e si aprono da tastiera, con intestazioni di colonna e `aria-label` esplicita.

## 6. Registro (cuore operativo)
Griglia stile foglio di calcolo: celle modificabili in linea, **virtualizzata** (TanStack Table + Virtual), 100k righe fluide.
- Tastiera: frecce, `Invio` conferma/sposta giù, `Tab` campo successivo, `Esc` annulla, `Ctrl+Invio` salva e nuovo, `Ctrl+D` duplica, `Ctrl+Z / Ctrl+Y` undo/redo globale, `F2` modifica cella, `Ctrl+K` palette.
- **Split** di una riga su più categorie con somma controllata; **modalità riconciliazione** (spunta, differenza residua con l'estratto conto); filtri salvabili; ricerca istantanea; colonne ridimensionabili e ordinabili; selezione multipla con azioni di gruppo.
- Autocompletamento beneficiario/categoria da storico. Importi con parser italiano (`1.234,56`) e calcolo in linea (`=120+45,5`).

### Operazioni titoli (Portafoglio)
- Una sola card contestuale: il tipo di operazione (acquisto, vendita, permuta, dividendo, cedola, split, commissione, trasferimento) mostra solo i campi necessari; griglia 1 colonna sotto 640 px, 2 fino a 1280 px, 4 sopra. La permuta aggiunge «Strumento acquistato» e «Quantità acquistata», riusa il conto titoli di partenza e mostra il metodo di scarico.
- Etichette sempre visibili sopra il campo, importi con `tabular-nums` e parser italiano; il conto titoli e quello di liquidità si scelgono per nome, mai per ID.
- Esito inline: successo in `--pos`, errore in `--neg` con `role="status"`/`role="alert"`; il pulsante resta disabilitato durante l'invio. Le note sui limiti residui (commissioni come spesa separata anche in permuta, imposte non calcolate) stanno sotto il form in `--text-muted`; split e trasferimento parziale usano la storia eventi dei lotti.
- La testata del Portafoglio separa P/L latente, P/L realizzato e rendimento sul costo; sotto, una riga con rendimento del periodo, valore iniziale/finale e flussi netti. Il rendimento è già formattato dal motore, con "—" quando la base non è positiva.

### Benchmark (Portafoglio)
- Card «Confronto benchmark» a tutta larghezza, sotto «Prezzi e dati»: selettore dell'indice importato, periodo globale corrente e cifre calcolate solo dal motore Rust.
- Riga dei risultati: rendimento del portafoglio, rendimento del benchmark, differenza (portafoglio meno benchmark), valore del benchmark a inizio e fine periodo. La differenza usa `--pos`/`--neg` ed è sempre accompagnata dal segno; con base non positiva o storia insufficiente compare "—", mai un rendimento inventato.
- Import inline: nome, valuta, CSV `data;valore`; l'esito dichiara punti e ultima data, gli errori sono in `role="alert"`. I dati restano nell'archivio cifrato: nessuna richiesta di rete.
- Il benchmark è replicato con gli stessi acquisti e vendite del portafoglio alle stesse date; la nota lo dichiara. Storia più corta del periodo o cambio mancante sono errori espliciti, non valori a zero.
- In Privacy Mode si mascherano rendimenti, differenza e valori; i selettori e le etichette restano leggibili.

### Allocazione (Portafoglio)
- La card «Concentrazione e costi» apre la sezione: HHI, numero effettivo di posizioni, numero di posizioni, TER ponderato, costo annuo e copertura TER. Se non esiste un TER, il valore è «—» e non viene stimato; la copertura dichiara quanta parte del portafoglio è coperta.
- Sotto, quattro card affiancate (due per riga da 1280 px): classe, area, settore e valuta. Ogni riga ha etichetta, peso, barra proporzionale e valore di mercato; i colori restano nella palette categoriale e non codificano da soli un giudizio.
- Il badge «Look-through» indica che la composizione usa le quote dichiarate dello strumento; «Dati diretti» indica il metadato dell'anagrafica. La nota spiega che il resto è dato diretto, senza duplicare le quote.
- Area e settore senza metadati compaiono come «Non classificato» e la card elenca i dati mancanti: nessuna categoria viene dedotta dal nome o dal tipo. La classe mancante ricade sul tipo di strumento, dichiarato.
- In Privacy Mode si mascherano HHI, numero effettivo, TER, costo annuo, copertura, pesi e valori; etichette, badge e note restano leggibili.

### Rendiconti ed export (Rendiconti)
- La card «Esporta report» apre la schermata: selettore «Periodo del report» (mese, trimestre, anno) e pulsanti PDF/Excel, disabilitati durante la generazione. L'etichetta accessibile distingue il selettore dal periodo globale nell'header.
- Il periodo scritto è quello del rendiconto visualizzato, non la data di oggi: `YYYY-MM`, `YYYY-Qn` o `YYYY`. Trimestre e anno includono tutte le righe del periodo e il confronto con il periodo precedente.
- Il file nasce dal motore Rust e viene scaricato dal webview con il suo nome (`cifra-report-…`); l'esito compare in `role="status"`, l'errore in `role="alert"`, e una nota dichiara che nessun dato esce dal computer.
- PDF e XLSX condividono lo stesso documento: intestazione, sintesi, categorie a confronto, beneficiari e conti. Nel foglio Excel importi e percentuali sono celle numeriche formattate, così si possono sommare e filtrare; non sono testo.
- In Impostazioni il pulsante «Esporta report» non è più disabilitato: porta a Rendiconti, dove la scelta del periodo e del formato è esplicita. In Privacy Mode l'export resta disponibile perché il file è locale e il contenuto è quello del rendiconto.

## 7. Altri elementi trasversali
- **Soglie degli insight (Impostazioni):** campo numerico intero 1–100 con etichetta sempre visibile, pulsante «Salva soglia» e note in `--text-muted`; esito in `--pos` con `role="status"`, errore di intervallo in `--neg` con `role="alert"`. La soglia controlla solo l'avviso di concentrazione, non genera raccomandazioni e non modifica il portafoglio.
- **Command Palette** (`Ctrl+K`): registra un movimento, cerca beneficiario/titolo, salta a conto/pagina, esegui azioni. Navigabile solo da tastiera.
- **Privacy Mode** (icona occhio, `Ctrl+Shift+P`): cifre offuscate; l'offuscamento è applicato ai dati della vista, non solo con blur CSS.
- **Formati italiani:** `1.234,56 €`, date `gg/mm/aaaa`, percentuali `12,3 %`; tutti i testi in file di traduzione (`i18n`) dal giorno 1, mai stringhe nel JSX; formattazione tramite `Intl`.
- **Formati scelti (IMP-5):** data `gg/mm/aaaa` · `aaaa-mm-gg` · in lettere, numeri `1.234,56` · `1,234.56`. Le preferenze vivono in `src/lib/preferences.ts` (chiavi `cifra.textSize`, `cifra.dateStyle`, `cifra.numberStyle`, come `cifra.theme` e `cifra.density`) e `formatDate`/`formatNumber` le leggono; le varianti pure `formatDateWith`/`formatNumberWith` servono all'anteprima della pagina Aspetto.
- **Scorciatoie (IMP-6):** registro in `src/lib/shortcuts.ts` con le sole azioni che esistono (`Ctrl+K` palette, `Ctrl+Shift+P` Privacy Mode, `Ctrl+Shift+T` tema, `Ctrl+Shift+D` densità), tasti normalizzati `Ctrl+Shift+X`, cattura in fase di cattura con `stopPropagation` (mentre si registra non parte l'azione vecchia), conflitti rifiutati prima di salvare.
- **Sicurezza (IMP-1):** lo stato in alto è una tavola di fatti letti dal motore (cifratura, password minima, blocco automatico, Privacy Mode, ultimo sblocco con data e ora locali), poi le tre sezioni che agiscono. I comandi che toccano il portachiavi restano visibili ma spenti con archivio in chiaro, e la pagina lo scrive invece di nasconderli.
- **Informazioni (IMP-7):** la cifra-eroe è la versione del manifest; licenze e distinta base vengono da `src/generated/sbom.json`, rigenerato da `Cargo.lock`, `package.json` e cache Cargo con `bun run sbom`. La pagina dichiara i componenti senza licenza nella cache invece di indovinarli.
- **Stati vuoti, di caricamento, di errore:** progettati per ogni vista con testo utile e progresso reale dove disponibile; niente shimmer decorativo o spinner senza spiegazione.
- **Tono dei testi:** asciutto, preciso, senza esclamazioni né gergo; ogni messaggio d'errore dice cosa è successo e cosa fare.

## 8. Accessibilità (obbligatoria)
WCAG 2.2 AA · navigazione completa da tastiera con focus visibile (`--focus-ring`: anello 2 px `--brand-600`, offset `--focus-offset`) · ruoli/etichette ARIA (usare primitive headless **Radix UI**) · mai solo colore · target minimi 24×24 px · tabella alternativa per ogni grafico · supporto a testo ingrandito e scalatura OS · `prefers-reduced-motion` e `prefers-color-scheme` (con override manuale).

## 9. Componenti ammessi (libreria di riferimento)
Template T1–T6 · Button · IconButton · Input numerico/valuta/data · Select/Combobox · Table/Grid editabile · Card (solo moduli autonomi o interattivi, non griglie uniformi) · Stat (cifra + delta) · Sparkline · SankeyChart · LineChart/AreaChart · BarChart · Treemap/Donut (con tabella) · Tabs · Dialog · Drawer · Popover · Tooltip · Toast · Command Palette · Badge di stato · Skeleton · EmptyState · Banner (avviso fiscale/dati vecchi).
Nessun componente fuori elenco senza aggiungerlo qui (con motivo).

## 10. Icone
Set **originale** SVG, viewBox 24×24, tratto 1,5 px, estremità arrotondate, nessun riempimento decorativo, colore `currentColor`. Una cartella `icons/` con indice e convenzione di nome; vietate icone di terzi senza licenza verificata e registrata in `DEPENDENCIES.md`.

## 11. Verifica visiva (obbligatoria per ogni schermata)
1. Storybook o Ladle con storie per ogni componente e per ogni schermata con dati sintetici (`fixtures/`).
2. Playwright: screenshot di riferimento in **light/dark × comoda/compatta × 1366×768 e 1920×1080 × scala 100%/150%**; la differenza oltre soglia blocca la CI.
3. `axe-core` su ogni storia: zero violazioni serie/critiche.
4. Script che controlla i contrasti dei token e fallisce sotto 4,5:1 (testo) / 3:1 (elementi grafici).
5. Revisione "anti-AI-slop" a mano: nessun valore fuori token, nessun gradiente, nessuna ombra colorata, spaziature coerenti, allineamento cifre.
6. Tastiera: ogni schermata si percorre con Tab senza trappole, ogni fermata ha un nome accessibile e un focus visibile.
7. Lettore di schermo automatico: un `main`, un `h1`, gerarchia dei titoli senza salti, `nav` nominate e nessun controllo interattivo senza nome nell'albero accessibile.
8. Lettore di schermo reale: prova manuale con Narrator o NVDA secondo `audit/10-protocollo-lettore-schermo.md`, con esito registrato. L'albero accessibile da solo non soddisfa questo punto.
9. Reflow al 200%: viewport CSS 683×384 senza scorrimento orizzontale della pagina; le tabelle scorrono solo dentro regioni etichettate e focalizzabili. axe resta verde anche a questa larghezza.
10. Una schermata è **finita** solo quando 1–9 sono verdi; M5-04 resta `[~]` finché il punto 8 non è stato eseguito su tutte le schermate.
