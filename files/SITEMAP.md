# SITEMAP.md — Mappa del prodotto Cifra (aree, pagine, sottopagine)

Stato: v1.0. Sostituisce l'elenco di macro-aree di `DESIGN_SYSTEM.md` §4bis. Il look è in `DESIGN_DIRECTION.md`; i calcoli in `DOMAIN.md`.

## 0. Regole per l'agente
1. **Una pagina = un task.** Non costruire mai più pagine nella stessa sessione. Prima la pagina "madre" dell'area, poi le sottopagine, nell'ordine della §7.
2. Simboli: **●** da costruire (approvato) · **◐** proposta, **NON costruire senza OK scritto del proprietario**.
3. Ogni pagina ha un **template** (T1–T6, definiti in `DESIGN_DIRECTION.md` §6): non inventarne di nuovi.
4. Ogni pagina rispetta la sua riga: *Risponde a…* è la domanda che la pagina deve chiarire (appare come sottotitolo). Se un contenuto non aiuta a rispondere, non va nella pagina.
5. **Nessun calcolo nuovo senza voce in `DOMAIN.md`** con formula ed esempio numerico verificato in modo indipendente (come i golden esistenti). Se manca, l'agente si ferma e la scrive/propone prima.
6. Definition of Done di ogni pagina: dati reali dal core Rust (mai logica in React), stato vuoto/caricamento/errore, tastiera completa, vista tabellare dei grafici, Privacy Mode, light/dark × 2 densità, screenshot di riferimento, checklist di revisione umana (`DESIGN_DIRECTION.md` §10).
7. Fuori ambito (qui): mobile, cloud/sync, SdI, consulenza personalizzata.

## 1. Albero di navigazione

```
Oggi · Conti · Flussi · Patrimonio · Investimenti · Pianificazione · Fisco · Attività · Archivio        [⌘K] [occhio] [lucchetto] [Impostazioni]
```
Barra superiore a testo con sottolineatura per la voce attiva (niente "pillole"). Barra laterale: sottopagine dell'area corrente, più azioni rapide in fondo ("Nuovo movimento", "Importa", "Nota").

## 2. Elementi globali
| ID | Elemento | Note |
|---|---|---|
| GLO-1 ● | **Shell**: barra superiore, laterale, barra di stato | stato cifratura, ultimo salvataggio, ultimo prezzo |
| GLO-2 ● | **Selettore di periodo** (mese, trimestre, anno, YTD, 12 mesi, personalizzato) | globale; ogni pagina lo dichiara "sensibile" o "non sensibile" |
| GLO-3 ● | **Command Palette** `Ctrl+K` | registra, cerca, vai a, azioni |
| GLO-4 ● | **Privacy Mode** `Ctrl+Shift+P` e **Blocco** | offuscamento sui dati, non solo CSS |
| GLO-5 ● | **Avvisi** (pannello): scadenze, dati vecchi, riconciliazioni, soglie superate | niente notifiche di sistema di default |
| GLO-6 ● | **Nota rapida** `Ctrl+Shift+N`: appunto datato, collegabile a conto/titolo/immobile/grafico | alimenta il Diario |
| GLO-7 ● | **Primo avvio** (T6): cartella dati → password → chiave di recupero (da stampare) → valuta base → primo conto/import | tono sobrio, 5 minuti |
| GLO-8 ● | **Ricerca globale** (movimenti, beneficiari, titoli, documenti, note) | locale, istantanea |

## 3. Aree e pagine
Tmpl: T1 Tavola · T2 Registro · T3 Scheda · T4 Simulatore · T5 Rendiconto · T6 Procedura.

### 3.1 Oggi
| ID | Pagina | Risponde a… | Contenuti essenziali | Tmpl | |
|---|---|---|---|---|---|
| OGG-1 | **Il quadro** | "Com'è andato questo periodo?" | Sankey grande con annotazioni; patrimonio netto; "il punto sui conti" in forma di rendiconto; scadenze; budget; rendimento anno; "a margine" (2–3 insight) | T1 | ● |
| OGG-2 | **Agenda** | "Cosa devo fare adesso?" | scadenze 30 giorni, movimenti da riconciliare, import in sospeso, dati vecchi, azioni fiscali in arrivo | T1 | ● |
| OGG-3 | **Diario** | "Cosa ho pensato e deciso, e quando?" | note datate, filtri per entità, riga del tempo con eventi (acquisti, estinzioni, decisioni) | T1 | ◐ |

### 3.2 Conti
| ID | Pagina | Risponde a… | Contenuti essenziali | Tmpl | |
|---|---|---|---|---|---|
| CNT-1 | **Elenco conti** | "Dove sono i miei soldi, conto per conto?" | gruppi (liquidità, carte, risparmio, titoli, debiti), valute, saldo, ultimo movimento, stato riconciliazione | T1 | ● |
| CNT-2 | **Registro** (per conto e "tutti") | "Cosa è successo su questo conto?" | griglia modificabile, split, filtri salvabili, ricerca, selezione multipla, undo/redo | T2 | ● |
| CNT-3 | **Riconciliazione** | "Il mio registro coincide con l'estratto conto?" | spunta, differenza residua, saldo finale dichiarato | T6 | ● |
| CNT-4 | **Importazioni** | "Cosa ho importato e da dove?" | batch, profili banca, anteprima, annulla batch, righe scartate/duplicate | T6 | ● |
| CNT-5 | **Regole** | "Come vengono categorizzati i movimenti?" | regole spiegabili, priorità, test su movimenti reali | T2 | ● |
| CNT-6 | **Beneficiari** | "Con chi ho a che fare?" | anagrafica, totale speso/incassato, unione duplicati | T2 | ● |
| CNT-7 | **Categorie e tag** | "Come classifico?" | albero categorie, essenziale/discrezionale, tag (es. *deducibile*, *casa*, *viaggio*) | T2 | ● |
| CNT-8 | **Conti condivisi e prestiti tra persone** | "Chi deve cosa a chi?" | quote, saldi tra persone, promemoria | T2 | ◐ |

### 3.3 Flussi (entrate e uscite)
| ID | Pagina | Risponde a… | Contenuti essenziali | Tmpl | |
|---|---|---|---|---|---|
| FLU-1 | **Flussi del periodo** | "Da dove entrano e dove vanno i soldi?" | Sankey a schermo intero, drill-down, confronto con periodo precedente, vista tabellare | T1 | ● |
| FLU-2 | **Entrate** | "Quanto è stabile ciò che guadagno?" | fonti, ricorrenza, stagionalità, lordo/netto se disponibile | T1 | ● |
| FLU-3 | **Uscite** | "Dove spendo davvero?" | per categoria/beneficiario, essenziali vs discrezionali, fisse vs variabili, top voci | T1 | ● |
| FLU-4 | **Budget** | "Sto dentro i limiti che mi sono dato?" | mensile/annuale, riporto, avanzamento come righe sottili, avvisi | T1 | ● |
| FLU-5 | **Scadenze e ricorrenze** | "Cosa pagherò e quando?" | calendario, abbonamenti rilevati, rate, tributi | T1 | ● |
| FLU-6 | **Confronti** | "Com'è cambiato rispetto a prima?" | periodo vs periodo, anno su anno, per categoria | T1 | ● |
| FLU-7 | **Risparmio e riserva** | "Quanto metto da parte e quanto reggerei?" | tasso di risparmio, fondo di emergenza in mesi, tendenza | T1 | ● |
| FLU-8 | **Previsione di cassa** | "Avrò liquidità nei prossimi 12 mesi?" | saldo atteso da scadenze, ricorrenze, rate; soglia minima; giorni critici | T1 | ● |
| FLU-9 | **Insight** | "C'è qualcosa che non ho notato?" | abbonamenti, anomalie, con spiegazione e silenziamento | T1 | ● |
| FLU-10 | **Salvadanai (obiettivi di spesa)** | "Sto mettendo da parte per le spese grosse?" | buste per vacanza, auto, tasse, manutenzione | T1 | ◐ |

### 3.4 Patrimonio
| ID | Pagina | Risponde a… | Contenuti essenziali | Tmpl | |
|---|---|---|---|---|---|
| PAT-1 | **Stato patrimoniale** | "Quanto valgo, e di cosa sono fatto?" | attività − passività, quote liquide/illiquide, nominale/reale, **macchina del tempo** (cursore sulla storia) | T5 | ● |
| PAT-2 | **Evoluzione** | "Come è cresciuto il patrimonio e perché?" | serie storica, scomposizione (risparmio, mercato, cambio, rivalutazioni), pietre miliari | T1 | ● |
| PAT-3 | **Immobili** (elenco) | "Quali immobili ho e cosa rendono?" | valore, mutuo residuo, rendimento lordo/netto, costi annui | T1 | ● |
| PAT-3a | **Scheda immobile** | "Quanto vale questa casa e quanto mi costa?" | valutazioni datate (manuale o €/mq × superficie × coefficienti), **svalutazione/rivalutazione** con modello scelto, costi (IMU, condominio, manutenzione, assicurazione), affitti, mutuo collegato, rendimento netto, documenti | T3 | ● |
| PAT-3b | **Stima del valore** | "Come ho stimato il valore?" | metodo, ipotesi, confronto con valori di riferimento importati dall'utente | T4 | ● |
| PAT-4 | **Veicoli e beni durevoli** | "Quanto perdono valore le cose che compro?" | curva di deprezzamento, costo totale di possesso, vendita attesa | T3 | ● |
| PAT-5 | **Previdenza e TFR** | "Cosa avrò quando smetto di lavorare?" | TFR, fondo pensione (versamenti, rendimento, costi), pensione pubblica stimata inserita dall'utente, contributi | T3 | ● |
| PAT-6 | **Debiti e prestiti** | "Quanto devo e quanto mi costa?" | mutui, finanziamenti, carte; piano di ammortamento, estinzione anticipata, tasso variabile | T3 | ● |
| PAT-7 | **Assicurazioni e protezione** | "Sono coperto dai rischi che contano?" | polizze (vita, invalidità, casa, RC, salute), scadenze, massimali, **lacune di copertura** | T3 | ◐ |
| PAT-8 | **Crediti e altri beni** | "Cosa ho che non è in nessun conto?" | crediti, oro/metalli, arte e collezioni, quote societarie, con valutazioni datate | T3 | ● |

### 3.5 Investimenti
| ID | Pagina | Risponde a… | Contenuti essenziali | Tmpl | |
|---|---|---|---|---|---|
| INV-1 | **Portafoglio** | "Cosa possiedo e come va?" | posizioni, pesi, valore, P/L realizzato e latente, filtri per conto/classe/valuta | T2 | ● |
| INV-1a | **Scheda strumento** | "Questo titolo come ha contribuito?" | lotti, operazioni, proventi, costi, storico prezzi, note | T3 | ● |
| INV-2 | **Operazioni** | "Cosa ho comprato, venduto, incassato?" | acquisti, vendite, dividendi, cedole, split, commissioni, trasferimenti | T2 | ● |
| INV-3 | **Lotti e costo fiscale** | "Quanto è costato davvero ciò che ho?" | lotti aperti/chiusi, metodo, plus/minus per lotto | T2 | ● |
| INV-4 | **Performance** | "Quanto ho reso, e merito mio o del mercato?" | TWR, XIRR, attribuzione (prezzo, proventi, cambio, costi), benchmark, periodi | T1 | ● |
| INV-5 | **Allocazione** | "Come sono distribuito?" | classe, area, valuta, settore, emittente, look-through, concentrazione (HHI) | T1 | ● |
| INV-6 | **Rischio** | "Quanto potrei perdere e quanto ho oscillato?" | volatilità, max drawdown, Sharpe, correlazioni, stress test storici, **VaR/CVaR** | T1 | ● |
| INV-7 | **Costi** | "Quanto mi costa investire?" | TER, commissioni, bollo, impatto composto in 10/20/30 anni | T1 | ● |
| INV-8 | **Reddito** | "Quanto incasserò e quando?" | calendario dividendi e cedole, yield on cost, previsione 12 mesi | T1 | ● |
| INV-9 | **Obbligazioni** | "Cosa scade, cosa rende?" | scadenziario, rendimento a scadenza, duration, cedole attese | T2 | ● |
| INV-10 | **Ribilanciamento** | "Quanto sono lontano dal mio target?" | target per classe, scostamenti, "dove destinare i prossimi X €" (solo calcolo) | T4 | ● |
| INV-11 | **Profilo investitore** | "Che investitore sono, e il mio portafoglio gli somiglia?" | questionario in stile MiFID (§4), punteggio per dimensione, **coerenza** con volatilità e allocazione effettive | T6 | ● |
| INV-12 | **Cripto** | "Cosa ho in cripto e con che regime fiscale?" | posizioni a quantità frazionarie, permute, regole dedicate | T2 | ● |
| INV-13 | **Titoli osservati** | "Cosa sto guardando?" | watchlist con prezzi manuali/importati, note | T2 | ◐ |
| INV-14 | **Diario degli investimenti** | "Perché ho comprato questo?" | tesi, orizzonte, condizioni di uscita, revisione periodica; confronto "tesi vs risultato" | T3 | ◐ |

### 3.6 Pianificazione
| ID | Pagina | Risponde a… | Contenuti essenziali | Tmpl | |
|---|---|---|---|---|---|
| PIA-1 | **Obiettivi** | "Cosa voglio ottenere e a che punto sono?" | casa, studi, pensione, viaggi; importo, data, risorse assegnate, gap, contributo mensile | T1 | ● |
| PIA-2 | **Indipendenza finanziaria (FIRE)** | "Quando potrei smettere di dipendere dal lavoro?" | numero FIRE, tasso di prelievo, varianti (Lean, Coast, Barista, Fat), sensibilità | T4 | ● |
| PIA-3 | **Simulazione Monte Carlo** | "Quanto è probabile che il piano regga?" | parametri per classe, contributi, prelievi, inflazione, tasse; **ventaglio dei percorsi**, probabilità di successo, percentili, seme riproducibile | T4 | ● |
| PIA-4 | **Matrice delle allocazioni (heatmap)** | "Quale mix azioni/obbligazioni regge meglio, e a che costo in rischio?" | righe: quota azionaria 0–100 % a passi del 10 %; colonne: tasso di prelievo oppure orizzonte; cella: probabilità di successo; seconda matrice: capitale finale mediano e peggior 10 %; casella dell'allocazione attuale evidenziata | T4 | ● |
| PIA-4a | **Prova sulla storia (backtest)** | "E se tornassero i mercati del passato?" | finestre storiche scorrevoli, sequenza dei rendimenti, peggior partenza (anno di pensionamento) | T4 | ● |
| PIA-5 | **Scalette obbligazionarie (bond ladder)** | "Posso coprire le uscite future con scadenze ordinate?" | costruttore (scalino per anno, importo, rendimento), flussi di cassa, reinvestimento, confronto con fondo equivalente, copertura del fabbisogno | T4 | ● |
| PIA-6 | **Decumulo e pensione** | "Come trasformo il patrimonio in reddito?" | piano di prelievo, regole dinamiche (soglie di guardia), ordine di prelievo, rendita vs capitale, pensione pubblica inserita | T4 | ● |
| PIA-7 | **Mutui e debiti: simulatore** | "Conviene estinguere, surrogare o investire?" | estinzione parziale/totale, surroga, tasso variabile, confronto con rendimento atteso netto | T4 | ● |
| PIA-8 | **Linea della vita** | "Cosa cambierà nei prossimi anni?" | eventi pianificati (figli, acquisto casa, cambio reddito, pensione) che alimentano Monte Carlo e obiettivi | T1 | ● |
| PIA-9 | **Scenari "e se…"** | "Cosa succede se va storto?" | perdita di reddito, crollo mercato, inflazione alta, tassi, imprevisti; scenari salvati e confrontabili | T4 | ● |
| PIA-10 | **Grandi decisioni** | "Posso permettermelo? Meglio affitto o acquisto?" | acquisto casa/auto, affitto vs acquisto, leasing vs acquisto | T4 | ◐ |
| PIA-11 | **Successione e donazioni** | "Cosa passerà ai miei cari e con quali oneri?" | simulazione oneri secondo regole dell'anno (dati verificati), elenco beni | T4 | ◐ |

### 3.7 Fisco
Tutte le pagine mostrano il banner **"stima di supporto, verificare col commercialista"** e la fonte/data della regola usata.
| ID | Pagina | Risponde a… | Contenuti essenziali | Tmpl | |
|---|---|---|---|---|---|
| FIS-1 | **Quadro dell'anno** | "Quanto potrei dover pagare quest'anno?" | imposte stimate su redditi finanziari, bollo, IVAFE, IVIE, IMU | T1 | ● |
| FIS-2 | **Plus e minusvalenze** | "Cosa ho realizzato e cosa posso compensare?" | realizzate, latenti, minusvalenze riportabili con scadenza | T2 | ● |
| FIS-3 | **Simulatore "se vendo oggi"** | "Se vendo ora, quanto resta?" | per posizione/lotto: imposta stimata, compensazioni, netto | T4 | ● |
| FIS-4 | **Supporto dichiarazione** | "Quali numeri mi servono per la dichiarazione?" | prospetto per quadri, esportazione, elenco dei dati mancanti | T5 | ● |
| FIS-5 | **Spese detraibili e deducibili** | "Sto tenendo traccia di ciò che posso detrarre?" | movimenti con tag, totali per tipologia, documenti collegati | T2 | ● |
| FIS-6 | **Scadenze fiscali** | "Quando devo pagare o presentare?" | calendario F24, acconti, dichiarazione, bollo | T1 | ● |
| FIS-7 | **Regole in vigore** | "Su quali regole si basano questi numeri?" | elenco `rules/`, fonte, validità, chi/quando ha verificato | T5 | ● |
| FIS-8 | **Reddito e netto** | "Dal lordo al netto: quanto mi resta?" | calcolo dal lordo annuo con regole dell'anno, confronto offerte | T4 | ◐ |

### 3.8 Attività (gestionale, non fiscale)
| ID | Pagina | Risponde a… | Contenuti | Tmpl | |
|---|---|---|---|---|---|
| ATT-1 | **Riepilogo** | "Come va l'attività?" | ricavi, costi, incassi attesi, scadenze | T1 | ● |
| ATT-2 | **Documenti** | "Cosa ho emesso e ricevuto?" | preventivi, fatture (non fiscali), stati | T2 | ● |
| ATT-3 | **Clienti e fornitori** | "Con chi lavoro?" | anagrafica, storico, partite aperte | T2 | ● |
| ATT-4 | **Incassi e pagamenti** | "Chi mi deve, a chi devo?" | partite aperte collegate a movimenti | T2 | ● |
Banner fisso: *non è uno strumento di fatturazione elettronica né di conservazione a norma.*

### 3.9 Archivio
| ID | Pagina | Risponde a… | Contenuti | Tmpl | |
|---|---|---|---|---|---|
| ARC-1 | **Report** | "Cosa posso stampare o inviare?" | trimestrale, annuale, patrimoniale, per il commercialista, personalizzato; PDF/Excel | T5 | ● |
| ARC-2 | **Cassaforte documenti** | "Dove sono contratti, polizze, rogiti?" | allegati cifrati collegati a conti/immobili/polizze, scadenze documento | T2 | ● |
| ARC-3 | **Esporta e importa** | "Posso portare i miei dati altrove?" | CSV/OFX/QIF/JSON, pacchetto completo | T6 | ● |
| ARC-4 | **Cronologia modifiche** | "Chi ha cambiato cosa e quando?" | audit trail, ripristino di una versione | T2 | ● |
| ARC-5 | **Fascicolo per i familiari** | "Se io non ci fossi, chi saprebbe dove guardare?" | scheda stampabile: dove sono conti, polizze, documenti, referenti; **mai password né chiavi** | T5 | ◐ |

### 3.10 Impostazioni (icona in alto a destra, non area di lavoro)
| ID | Sezione | Contenuti |
|---|---|---|
| IMP-1 ● | **Sicurezza** | password, chiave di recupero, blocco automatico, Privacy Mode, ultimo sblocco |
| IMP-2 ● | **Dati e backup** | posizione database, backup cifrati, ripristino, migrazione dal formato precedente |
| IMP-3 ● | **Valute e cambi** | valuta base, tassi, fonti |
| IMP-4 ● | **Rete e provider** | consenso, elenco simboli che verrebbero richiesti, registro chiamate |
| IMP-5 ● | **Aspetto** | tema, densità, dimensione testo, formati |
| IMP-6 ● | **Scorciatoie** | tabella modificabile |
| IMP-7 ● | **Informazioni** | versione, licenze di terze parti, SBOM |
| IMP-8 ● | **Famiglia (profili)** — più persone nello stesso archivio con viste "mio/nostro" | ◐ |

Stato delle voci ● della sezione: **IMP-1 chiusa in M5-22** (Sicurezza: stato dell'archivio, ultimo sblocco, blocco automatico, Privacy Mode, password, chiave di recupero), **IMP-3 chiusa in M5-17**, **IMP-4 chiusa in M5-18**, **IMP-5 chiusa in M5-19** (Aspetto: tema, densità, dimensione del testo, formati di data e numero), **IMP-6 chiusa in M5-20** (Scorciatoie: tabella consultabile e modificabile che l'app rispetta), **IMP-7 chiusa in M5-21** (Informazioni: versione, licenze di terze parti e SBOM generati dai file del progetto). Resta da costruire **IMP-2**; **IMP-8** resta ◐ come nella §5.

## 4. Profilo investitore (INV-11) — come costruirlo bene
- È un **questionario di autovalutazione** ispirato alla struttura MiFID II (conoscenza ed esperienza, situazione finanziaria, obiettivi e orizzonte, tolleranza al rischio). **Non** è una valutazione di adeguatezza/appropriatezza svolta da un intermediario e va etichettato così.
- Dimensioni con punteggio separato: **capacità** di sostenere perdite (reddito, riserva, orizzonte), **propensione** (reazione a cali ipotetici), **conoscenza** (strumenti già usati, nozioni). Il rischio effettivo del profilo è il **minimo** tra capacità e propensione, e il software lo spiega.
- Output: profilo descrittivo (es. 5 livelli) con intervallo di volatilità storica compatibile; **coerenza** con il portafoglio reale ("la volatilità storica del tuo portafoglio è X; il tuo profilo indica Y–Z"); mai "compra/vendi X".
- Risposte datate e versionate; promemoria di rivalutazione annuale; storico del profilo.
- Se il prodotto verrà distribuito: far valutare a un legale il rischio di qualificazione come consulenza (Gate L).

## 5. Aggiunte proposte (◐) — da approvare una per una
Raggruppate per valore. L'agente **non** le costruisce finché il proprietario non scrive "approvo <ID>".
- **Alto valore:** OGG-3 Diario · PAT-7 Assicurazioni e lacune di copertura · FLU-10 Salvadanai · PIA-10 Grandi decisioni · FIS-8 Dal lordo al netto · ARC-5 Fascicolo familiari · IMP-8 Profili famiglia.
- **Valore medio:** CNT-8 Conti condivisi · INV-13 Titoli osservati · INV-14 Diario investimenti · PIA-11 Successione e donazioni.
- **Idee da valutare più avanti (non in mappa):** inflazione personale (paniere dell'utente vs indice ufficiale) · RSU/ESPP e stock option · partita IVA e regime forfettario con soglie (regole da verificare) · garanzie e scadenze di beni acquistati · donazioni deducibili · importazione tramite servizi bancari aperti (PSD2) solo dopo decisione su cloud e privacy.

## 6. Addendum alla ROADMAP (nuovi task, da unire in `docs/ROADMAP.md`)
Primo task: **DOC-01** — l'agente integra questa tabella nella ROADMAP, senza cambiare i task esistenti, e propone l'ordine.
| Task | Cosa | Pagine |
|---|---|---|
| M1-16 | Elenco conti, gruppi, categorie e tag (con tag *deducibile*) | CNT-1, CNT-6, CNT-7 |
| M2-11 | Agenda, Avvisi, Nota rapida | OGG-2, GLO-5, GLO-6 |
| M2-12 | Previsione di cassa | FLU-8 |
| M3-11 | Obbligazioni: scadenziario, rendimento a scadenza, duration | INV-9 |
| M3-12 | Spese detraibili e scadenze fiscali | FIS-5, FIS-6 |
| M4-10 | Immobili: scheda, valutazioni datate, **svalutazione/rivalutazione**, rendimento netto | PAT-3, 3a, 3b |
| M4-11 | Veicoli e beni durevoli (deprezzamento) | PAT-4 |
| M4-12 | Previdenza e TFR | PAT-5 |
| M4-13 | Debiti e prestiti (UI sopra M4-07) | PAT-6 |
| M4-14 | Profilo investitore | INV-11 |
| M4-15 | Scalette obbligazionarie | PIA-5 |
| M4-16 | **Matrice delle allocazioni** (motore + heatmap) | PIA-4 |
| M4-17 | Backtest storico con finestre scorrevoli (verificare licenza dei dati storici) | PIA-4a |
| M4-18 | Decumulo e pensione (regole dinamiche, ordine di prelievo) | PIA-6 |
| M4-19 | Linea della vita e scenari "e se…" | PIA-8, PIA-9 |
| M5-09 | Cassaforte documenti cifrata | ARC-2 |
Ogni task nuovo parte da una voce `DOMAIN.md` con esempio verificato (immobili: modello di svalutazione e rendimento netto; obbligazioni: rendimento a scadenza e duration; scalette: flussi per scalino; matrice: modello dei rendimenti per classe, correlazioni, ipotesi di prelievo; profilo: schema di punteggio e soglie).

## 7. Ordine di costruzione consigliato
1. Shell e globali (GLO-1/2/3/4/7) → **Conti** (CNT-1→CNT-7) → **Flussi** (FLU-1→FLU-9) → **Oggi** (OGG-1/2).
2. **Investimenti** base (INV-1→INV-5, INV-8) → **Fisco** base (FIS-1→FIS-4).
3. **Patrimonio** (PAT-1, PAT-6, PAT-3) → Pianificazione base (PIA-1, PIA-2, PIA-3).
4. **Matrice e scalette** (PIA-4, PIA-5, PIA-4a) → Rischio e costi (INV-6, INV-7) → Profilo (INV-11) → Ribilanciamento (INV-10).
5. Resto di Patrimonio (PAT-2, 4, 5, 8) e Pianificazione (PIA-6→PIA-9).
6. Attività, Archivio, Impostazioni complete, poi le ◐ approvate.

## 8. Dettaglio di pagine chiave
**PIA-4 Matrice delle allocazioni.** Controlli: orizzonte (anni), spesa annua o prelievo iniziale, inflazione, soglia di successo (default scelto dall'utente), metodo (parametrico/storico), numero di scenari, seme. Modello: ipotesi per classe (rendimento atteso, volatilità, correlazioni) **modificabili e visibili a margine**, con rendimenti reali e costi (TER, imposte) inclusi. Output: due matrici affiancate (probabilità di successo; capitale finale al 10° percentile), tooltip con ventaglio della cella, esportazione. Mai presentata come previsione: etichetta fissa "scenario simulato, non previsione". Opzioni di prelievo da confrontare: importo fisso reale, percentuale del patrimonio, soglie di guardia.
**PAT-3a Scheda immobile.** Tre modelli di valore selezionabili: (a) valutazione manuale datata, (b) €/mq × superficie × coefficiente di conservazione, (c) valore iniziale ± tasso annuo (rivalutazione/svalutazione, anche negativo, con scenari). Separare sempre **valore di mercato** da **valore catastale/fiscale** (usato per IMU). Costi ricorrenti e straordinari collegati ai movimenti; rendimento lordo e netto; mutuo collegato (residuo, equity); effetto sul patrimonio netto con la macchina del tempo.
**PIA-5 Bond ladder.** Input: fabbisogno annuo per anno futuro (anche dalla Linea della vita), strumenti candidati inseriti dall'utente (scadenza, cedola, prezzo), tassazione per tipo di titolo dalle regole dell'anno. Output: tabella scalini, flussi di cassa per anno, copertura del fabbisogno, rischio di reinvestimento, confronto con alternativa a duration costante. Nessuna proposta di titoli specifici.
