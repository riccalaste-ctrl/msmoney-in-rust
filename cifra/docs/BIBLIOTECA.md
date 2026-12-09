# Biblioteca finanziaria e note di calcolo

Questa pagina è l'indice dei documenti di supporto usati per Cifra e delle
formule implementate nei crate Rust. Non copia libri o testi di terzi: la
raccolta originale resta nella cartella Omnia Finance e viene citata per
consentire la consultazione senza duplicare materiale protetto.

## 1. Dove si trovano i documenti originali

Raccolta di riferimento (fuori dal repository Cifra):

`%USERPROFILE%\Desktop\File Riccardo\money-finance\omnia finance\finanza\wiki\`

Punti di ingresso utili:

| Documento | Contenuto |
| --- | --- |
| `INDEX.md` | indice completo della raccolta |
| `RIFERIMENTI-FORMULE.md` | formule e riferimenti dei modelli |
| `tutto_montecarlo.md` | metodi Monte Carlo e simulazione FIRE |
| `tutto_monte_carlo_methods_in_financial_enginee.md` | testo di riferimento sul Monte Carlo |
| documenti su FIRE, portafoglio, MiFID, immobili e fisco | note tematiche della raccolta |

La cartella `finanza/TUTTO/` contiene i PDF originali. Cifra non li incorpora
nel repository perché sono materiale di terzi e perché il pacchetto desktop non
deve diventare un archivio di libri.

## 2. Regola sui contenuti di terzi

`AGENTS.md` vieta di copiare o parafrasare asset e testi di terzi. Per questo
motivo:

- i documenti restano dove sono;
- eventuali nuovi riassunti devono essere scritti ex novo e citare la fonte;
- il repository contiene solo formule, note tecniche e collegamenti, non libri.

## 3. Formule implementate

### 3.1 Monte Carlo FIRE

Motore: `crates/cifra-plan/src/fire.rs`.

Ogni anno simulato estrae due shock normali standard indipendenti e applica:

- `R_azioni = rendimento_atteso_azioni + volatilità_azioni × Z_azioni`;
- `R_obbligazioni = rendimento_atteso_obbligazioni + volatilità_obbligazioni × Z_obbligazioni`;
- `R = quota_azioni × R_azioni + (1 − quota_azioni) × R_obbligazioni`,
  troncato a −100% per evitare patrimoni negativi.

Rendimenti attesi, volatilità, inflazione, quota azionaria, orizzonte e numero
di percorsi sono scelti dall'utente e restituiti nelle assunzioni del
risultato. Non c'è un dataset storico incorporato: il modello è parametrico e
la distribuzione degli esiti nasce dalla volatilità, non da una previsione.

1. applica il rendimento del portafoglio e la tassa patrimoniale annua;
2. durante l'accumulo aggiunge il versamento annuo, inflazionato al tasso
   dichiarato;
3. dopo l'indipendenza preleva la spesa annua inflazionata, al netto della
   pensione;
4. tassa la plusvalenza realizzata in proporzione al costo di carico e applica
   una commissione sul prelievo;
5. mantiene un buffer di liquidità pari a `anni_buffer × spesa_annua`;
6. misura il successo come patrimonio ancora positivo fino all'età finale;
7. calcola il numero FIRE come `spese_annue / tasso_di_prelievo` e registra il
   primo anno in cui il patrimonio reale lo raggiunge.

Output: probabilità di successo con intervallo di confidenza al 95%,
probabilità di raggiungere il numero FIRE, anni mediani al raggiungimento,
percentili 10/50/90 del capitale all'indipendenza e alla fine, sia nominali sia
reali (deflazionati all'inflazione assunta), numero FIRE nominale
all'indipendenza, tasso di prelievo implicito (spese future ÷ capitale mediano
nominale), prelievo sostenibile al tasso scelto, capitale richiesto, distanza
dal capitale richiesto, matrice di sensibilità per quota azionaria, traiettoria
e probabilità di solvibilità per età.

Default: rendimento azioni 7% con volatilità 15%, rendimento obbligazioni 3%
con volatilità 5%, inflazione 2% (obiettivo BCE), quota azionaria 70%, SWR 4%
(Trinity study), 5.000 percorsi e seed 42. Patrimonio netto, spese annue e
versamento predefinito vengono dal vault; il resto è modificabile e viene
salvato in `app_meta` (`planning.fire_config`) dentro l'archivio, così
sopravvive alla chiusura dell'app.

Il seed `0` genera un nuovo seed casuale a ogni esecuzione; un seed positivo
rende il risultato riproducibile. Dopo il calcolo la UI fissa nella forma il
seed effettivamente usato, restituito dall'API, così la riesecuzione è identica.

Il tasso di prelievo è un'ipotesi visualizzata, non una raccomandazione.

### 3.2 MiFID in tempo reale

Metodo: `crates/cifra-api/src/lib.rs`, `mifid_live`.

- periodo: 1° gennaio → data richiesta;
- rendimento YTD: stesso motore Modified Dietz/TWR/MWR del rendiconto annuale;
- proiezione: `rendimento_YTD × giorni_dell'anno / giorni_trascorsi`;
- la proiezione è lineare e dichiarata come tale: non è una previsione e non
  sostituisce il rendiconto ufficiale della banca.

Vista pluriennale: `mifid_history` restituisce un rendiconto annuale per ogni
anno dal primo movimento dell'archivio all'anno della data scelta. Ogni riga
usa lo stesso `period_performance` del rendiconto annuale (quindi MWRR lordo,
netto, TWR, costi espliciti e giacenza media), senza i quattro trimestri per
non moltiplicare il lavoro. La UI affianca i valori dichiarati dalla banca
(inseriti dall'utente e salvati in `app_meta` dentro l'archivio cifrato, quindi
anche dopo il riavvio dell'app) e calcola lo scostamento in punti percentuali;
non corregge né sostituisce i calcoli dell'app.

### 3.3 Bond ladder corta (metodo Ongaro)

Metodo: `crates/cifra-market/src/btp.rs`, esposto da `bond_ladder_plan` in
`crates/cifra-api/src/lib.rs`.

Fonti, tutte opt-in e senza scraping dei dati HTML:

- **MEF** — CSV ufficiale «Scadenze suddivise per anno»:
  `https://www.dt.mef.gov.it/export/sites/sitodt/modules/documenti_it/debito_pubblico/scadenze_titoli_suddivise_per_anno/`.
  Il file viene composto per l'ultimo giorno dei quattro mesi precedenti; il
  primo che risponde fornisce ISIN, tipo, cedola e scadenza. Sono inclusi solo
  BTP a tasso fisso: BTP, BTP 3/5/7/10/15/20/30/50 e BTP Short. Sono esclusi
  BTP Italia, BTP€i, BTP Valore, BTP Futura e BTP Green.
- **Yahoo Finance** — endpoint JSON `quoteSummary` degli ETF BTP
  `BTP13.MI` (1–3 anni) e `IITB.MI` (aggregato Italia). Yahoo non indicizza i
  singoli BTP del MOT: la curva di rendimento è quindi dichiarata come dato di
  mercato ETF, non come YTM del titolo. Il crumb anonimo viene ottenuto dal
  cookie pubblico `fc.yahoo.com`; non vengono usati cookie dell'utente.
- **Borsa Italiana** — API JSON del grafico:
  `https://grafici.borsaitaliana.it/api/instruments/{ISIN},XMIL,ISIN/history/period?period=1M&add-last-price=true`.
  Restituisce l'ultimo prezzo di mercato e la data. Il token anonimo è letto
  dalla pagina dedicata al grafico; i dati di mercato arrivano solo dall'API
  JSON. Yahoo Finance viene tentato anche per il singolo ISIN con ricerca e
  endpoint `chart`; se non espone il BTP, la risposta resta nelle chiamate di
  rete e il prezzo passa a Borsa Italiana. La UI mostra il motivo del fallback
  invece di nasconderlo.

Per ogni anno futuro `t` (anno solare successivo alla data di regolamento):

- spesa-obiettivo: `spesa_annua × (1 + inflazione)^t`;
- candidati: BTP MEF non ancora usati, con scadenza entro 18 mesi dal 1° luglio
  dell'anno-obiettivo, ordinati per distanza; ogni ISIN viene usato una sola
  volta. Una scadenza troppo lontana viene scartata, non scelta come ripiego;
- prezzo: Yahoo Finance quando disponibile, altrimenti ultimo prezzo Borsa
  Italiana; se non arriva, stima a 100 marcata in tabella, mentre ISIN, cedola e
  scadenza restano quelli MEF;
- rateo: giorni effettivi dall'ultima cedola / giorni del periodo cedolare;
- prezzo tel quel: `prezzo_secco + rateo`;
- YTM: tasso annuo che eguaglia il prezzo tel quel ai flussi cedolari
  semestrali e al rimborso, con convenzione ACT/ACT;
- nominale: risolve `somma_cedole + nominale = spesa`, arrotondato a lotti di
  1.000 €;
- investito: `nominale × prezzo_tel_quel / 100`;
- rendimento di mercato: curva lineare fra i rendimenti Yahoo degli ETF BTP
  (2 e 7 anni di riferimento); oltre l'ultima ancora si usa l'ultima letta,
  senza estrapolare;
- interessi stimati: `nominale × rendimento_Yahoo × anni_alla_scadenza`
  (interesse semplice ACT/365, convenzione mostrata a schermo);
- cedole effettive: somma delle cedole dalla data di regolamento alla scadenza,
  mostrate separatamente dalla stima;
- copertura: `(nominale + interessi_stimati) / spesa`;
- residuo non coperto: `max(0, spesa − nominale − interessi_stimati)`;
- duration modificata dello scalino: Macaulay / `(1 + YTM / frequenza)`;
- duration media della scala: media delle duration modificata pesata sul
  capitale investito in ogni scalino.

La scala segue il metodo descritto da Matteo Ongaro: obbligazioni singole
governative a tasso fisso, portate a scadenza, con scalini annuali e scadenze
vicine all'anno di spesa. Il riferimento è una duration media di circa 3 anni:
così, se i tassi salgono, la scala perde meno di un ETF obbligazionario 7–10
anni e i titoli prossimi al rimborso restano disponibili senza vendite in
perdita. La UI mostra la duration media, la quota azionaria effettiva e una
stima lineare della perdita per +1% di tassi (`duration × 1%`). Non è una
previsione né una raccomandazione.

Budget:

- budget obbligazionario scelto: `disponibile × (1 − quota_azioni)`;
- se il costo della scala supera il budget, i nominali vengono ridotti
  proporzionalmente e la copertura scende anno per anno;
- se il costo è inferiore, la differenza resta in azioni o liquidità;
- `budget_obbligazionario` mostrato è l'investito effettivo, mentre
  `budget_obbligazionario_scelto` è la quota teorica.

YTM, prezzo e copertura sono calcoli, non raccomandazioni. Il rateo di acquisto
è incluso nell'investito; commissioni, tasse e fiscalità del capital gain non
sono simulate.

La spesa annua predefinita è quella reale degli ultimi 12 mesi usata da FIRE e
Rendiconti. Le scelte (spesa, orizzonte, capitale, inflazione, quota azionaria
e consenso di rete) vengono salvate in `app_meta` con la chiave
`planning.bond_ladder_config`, nello stesso archivio del vault, e ripristinate
al riavvio. Le richieste identiche entro 5 minuti usano una cache in memoria
del processo: il timestamp originale e lo stato `cache` restano visibili.

### 3.4 Analisi immobiliare

Metodo: `property_analysis` (what-if su un singolo immobile) e
`property_portfolio_analysis` (analisi aggregata multi-immobile) in
`crates/cifra-api/src/lib.rs`; motore puro in
`crates/cifra-plan/src/property.rs`.

Per ogni immobile del workspace:

- valore attuale: ultima valutazione datata disponibile, con fonte e data;
- valore proiettato: `valore attuale × (1 + rivalutazione annua)^anni`;
- valore reale proiettato: `valore proiettato / (1 + inflazione annua)^anni`;
- equity netta: `valore attuale − mutuo residuo`; un mutuo assente è
  considerato 0 con assunzione dichiarata;
- LTV: `mutuo residuo / valore attuale`;
- rendimento lordo: `canone annuo / valore attuale`;
- reddito operativo netto: `canone annuo − spese annue`;
- rendimento netto: `NOI / valore attuale`;
- plusvalenza: `valore attuale − prezzo di acquisto`;
- rivalutazione storica composta:
  `(valore attuale / prezzo di acquisto)^(1/anni) − 1`;
- incidenza sul patrimonio: `valore attuale / patrimonio netto`;
- incidenza sulla liquidità: `valore attuale / liquidità`;
- età: `anno di analisi − anno di costruzione`.

Scenario di ristrutturazione, calcolato solo con input espliciti:

- valore dopo: `valore attuale × (1 + rivalutazione attesa)`;
- valore creato: `valore dopo − valore attuale`;
- ROI: `(valore creato − costo) / costo`;
- anni di rientro: `costo / aumento annuo del canone`.

Totali aggregati: somma dei valori, delle equity, dei mutui, dei canoni,
del NOI, dei costi di ristrutturazione e incidenze sul patrimonio e sulla
liquidità. La proiezione aggregata comprende anche il valore reale, l'equity
proiettata, la rivalutazione cumulata `(1 + tasso)^anni − 1`, il valore
proiettato dopo gli interventi e il beneficio netto degli stessi. Il totale
dopo gli interventi usa la proiezione base per gli immobili senza
ristrutturazione, così non esclude nessuna voce.

Canone, spese, prezzo di acquisto, data di acquisto, anno di costruzione e
costo di ristrutturazione sono opzionali: se mancano, la metrica
corrispondente è restituita come non calcolabile con la ragione, senza
inventare valori. L'orizzonte è limitato a 100 anni; i tassi devono essere
maggiori di −100%. Le proiezioni usano il tasso scelto dall'utente e non sono
previsioni. I calcoli sono al lordo delle imposte e non sostituiscono una
perizia.

La schermata «Immobili» legge valore, fonte e data dalle voci patrimoniali
del vault (le stesse che alimentano patrimonio netto e FIRE). Prezzo di
acquisto, mutuo, ristrutturazione e assunzioni globali sono una
configurazione separata, salvata in `app_meta` con la chiave
`planning.property_config`; non finisce in `localStorage` e non sovrascrive i
valori del vault. Il mutuo viene associato automaticamente quando il nome
del prestito è riconoscibile (un solo immobile e un solo mutuo, oppure parole
in comune fra etichetta e nome); altrimenti resta modificabile a mano. Se il
vault non contiene immobili la schermata lo dichiara e non mostra totali
finti.

## 4. Limiti dichiarati

- Il Monte Carlo FIRE è parametrico, con rendimenti normali indipendenti e
  assunzioni dichiarate: non è una previsione e non incorpora la correlazione
  storica fra mercati. Il seed 0 cambia scenario a ogni calcolo, un seed
  positivo rende i risultati riproducibili. Inflazione costante e rendimenti
  nominali sono limiti espliciti.
- La MiFID live è una proiezione lineare, non il documento della banca.
- La scala bond usa MEF e Borsa Italiana; se una fonte non risponde, il
  fallback è mostrato e non viene inventato alcun ISIN.
- L'analisi immobiliare non stima il valore di mercato: usa il valore inserito.
- Nessuna funzione produce raccomandazioni personalizzate di investimento.
