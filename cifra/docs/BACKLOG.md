# Backlog

Idee fuori ambito rispetto al task corrente. Restano qui finché non vengono promosse in `ROADMAP.md`.

## UI e navigazione

- [x] **Gerarchia di navigazione in stile Microsoft Money.** Chiusa il 2026-12-03 in M1-05a.
  - Il menu superiore mostra solo le cinque **divisioni principali**: Quotidiano, Portafoglio, Patrimonio, Decisioni, Sistema.
  - La sidebar mostra solo le sezioni interne alla divisione attiva; nessuna etichetta è ripetuta tra i due livelli.
  - Portafoglio e Patrimonio hanno viste interne proprie: Portafoglio → Posizioni/Allocazione, Patrimonio → Sintesi/Voci patrimoniali.
  - Sotto 1024 px la navigazione interna resta raggiungibile con una barra compatta orizzontale; la divisione si sceglie dal selettore in testata.

- [ ] **Righe per singolo conto nello stato patrimoniale.** PAT-1 mostra il totale delle passività perché `WealthDto` non espone i saldi per conto: servono i saldi dei conti di debito nel DTO e una riga per conto nel rendiconto. PAT-6 ha aperto la pagina dei debiti ma legge i prestiti dell'archivio, non i conti di passività: il DTO del patrimonio resta senza saldi per conto.
- [ ] **Stati di caricamento ed errore per le pagine a bundle.** Conti, Rendiconti e Patrimonio ricevono i dati già caricati dalla shell (`/api/bundle`): non hanno uno stato di caricamento proprio né un pulsante «Riprova». Serve un comando per pagina, come `wealth(as_of)`, prima di aggiungerli.

- [x] **Leggibilità dei rami finali del Sankey.** Chiusa il 2026-12-03 in M2-03.
  - Le categorie sono raggruppate sotto il gruppo di spesa che le finanzia, così i flussi non si intervallano e non si sovrappongono nell'ultima colonna.
  - Risparmio separato in cima e etichette con alone per restare leggibili sopra i flussi.

## Patrimonio e debiti

- [ ] **Surroga completa.** PAT-6 simula l'estinzione parziale e il reset del tasso sul residuo, non il cambio di banca: spese di istruttoria, perizia, estinzione del vecchio mutuo e decorrenza del nuovo piano richiedono un modello di costo e una regola verificata. Promuovere quando il master chiederà il confronto fra offerte.
- [ ] **Estinguere il debito contro investire.** Il confronto fra rendimento atteso al netto delle imposte e costo del debito (PIA-7) non è in PAT-6: la pagina lo dichiara fra i dati mancanti. Serve un tasso di rendimento atteso scelto dall'utente e la regola fiscale, oggi non verificata.
- [ ] **Commissioni e spese di apertura nel piano.** Il costo mostrato sono solo gli interessi: commissioni, spese di incasso rata e polizze collegate restano fuori perché l'archivio non le modella. Servirebbe un campo per prestito e una quota nel piano.
- [ ] **Inserimento e modifica dei debiti.** Non esiste una schermata per aggiungere, correggere o chiudere un prestito: PAT-6 legge quelli dell'archivio (nel demo, il mutuo casa). Servono i campi (capitale, tasso, rate, prima scadenza) con le stesse validazioni del motore.
- [ ] **Tassi misti e indicizzati.** Un prestito ha un solo tasso e il reset è una simulazione che non salva nulla: piani a tasso misto, indicizzazione all'EURIBOR e storico dei reset richiedono serie di tassi e la loro provenienza.

## Investimenti

- [ ] **Applicazione fiscale delle permute cripto e simulatore "se permuto oggi".** M3-09 registra la permuta e la plusvalenza/minusvalenza, ma non applica aliquote: `crypto_rate` è un seed non verificato e M3-06 è bloccata dalle conferme del commercialista. Promuovere quando M3-06 avrà una regola verificata.
- [ ] **Ritenuta e netto del reddito passivo.** M3-10 mostra solo importi lordi e non applica ritenute: aliquote e categorie dipendono dalle regole fiscali verificate di M3-06 (bloccata dalle conferme del commercialista). Promuovere quando M3-06 sarà sbloccata; nessun tasso è stato inventato.
- [ ] **Aggiornamento automatico dell'indice prezzi.** M4-01 persiste le osservazioni CPI e ne include una serie demo, ma non chiama provider esterni: l'import da una fonte ufficiale (Eurostat/ISTAT) richiede una scelta di provider e consenso rete, fuori dal perimetro di M4-01. Finché non esiste, la UI dichiara i valori reali non disponibili in assenza di osservazioni.
- [ ] **Editor della classificazione di strumenti e quote look-through.** M4-02 legge classe, area e settore dall'anagrafica e le quote di composizione da `security_exposure`, popolate da seed o import; non c'è una schermata per modificarle. Servirebbe un editor con validazione della somma per dimensione e provenienza della composizione. Promuovere quando il master richiederà la gestione manuale dei metadati.
- [ ] **Benchmark total return e ribilanciamento dell'indice.** M3-08 importa una serie di prezzi e replica l'indice con gli stessi acquisti/vendite del portafoglio; dividendi e cedole dell'indice non sono reinvestiti e non c'è ribilanciamento. Servirebbe una serie total return o i proventi dell'indice; promuovere solo se il master lo richiederà.
## Il Fisco

- [ ] **Regole fiscali verificate e datate.** `rules/IT/2025.toml` e `2026.toml` sono seed non verificati: per ADR 0006 il quadro espone le basi e lascia le imposte vuote con lo stato «non verificata». Serve una regola per anno con fonte, data e nota di verifica prima che il totale stimato compaia; i test del motore usano oggi una fixture verificata, non i file reali.
- [ ] **Un solo criterio fiscale per anno.** Il saldo realizzato arriva dagli scarichi e dalle scritture, senza applicare il metodo (FIFO, LIFO, costo medio, lotto specifico) e senza separare redditi da capitale e plusvalenze per strumento: aliquote ridotte per titoli di Stato e ritenute su dividendi e cedole non sono calcolate. La definizione unica va decisa con FIS-2 e documentata in `DOMAIN.md` con un esempio verificato.
- [ ] **IVIE e IMU fuori dal quadro.** Le imposte sugli immobili restano nelle voci patrimoniali e il quadro le dichiara fra le mancanti: portarle richiede valori catastali, aliquote comunali e regole che oggi non esistono nel repository (PAT-3, FIS-2).
- [ ] **Domicilio fiscale degli strumenti.** La quota estera e l'IVAFE dipendono dal domicilio fiscale dello strumento, che nessuna schermata inserisce: gli strumenti senza domicilio finiscono fra i dati mancanti e la quota estera resta incompleta. Serve un campo nell'anagrafica strumento, come l'emittente di INV-5.
- [ ] **Basi non modificabili dall'interfaccia.** Plusvalenze, minusvalenze e proventi vengono solo dall'archivio: non c'è modo di dichiarare una base realizzata altrove (un altro intermediario, un anno precedente). Un inserimento manuale richiede una provenienza dichiarata e non deve sporcare i totali del motore.
- [ ] **Un solo anno e nessuna scadenza.** Il quadro copre l'anno della data scelta e non confronta anni: saldo realizzato, imposte e versamenti di più anni, e le scadenze fiscali, sono FIS-5 e FIS-6, non questa pagina.
- [ ] **Esportazione del prospetto.** Il quadro non si esporta in CSV o PDF: `export_report` non conosce `AnnualTaxDto` e va esteso con gli stessi totali, basi, regola e fonte mostrati in pagina, senza ricalcoli nel front-end.
- [ ] **Nessun modello compilato e nessun F24.** Il prospetto di FIS-4 dispone i numeri per quadro ma non produce un modello (PDF Ministero), non calcola acconti e non prepara un F24: la compilazione resta al contribuente o al commercialista.
- [ ] **CSV del prospetto scritto nel front-end.** Lo scarico di FIS-4 compone le righe nel browser dal `DeclarationDto`: `export_report` non lo conosce e non esiste un'esportazione lato motore con le stesse righe, i riporti e la regola.
- [ ] **Metodo fiscale non applicato al registro.** Il costo del lotto arriva dagli scarichi così come sono registrati: FIFO, LIFO, costo medio e lotto specifico non sono applicati e il registro non li dichiara. La scelta unica va decisa con FIS-3 e documentata in `DOMAIN.md` con un esempio verificato, come per FIS-1.
- [ ] **Scadenze delle minusvalenze non calcolate.** La pagina mostra gli anni di riporto e il residuo, ma senza regola verificata il motore non dichiara la scadenza: il conteggio dei quattro anni resta da fissare su una regola con fonte e data.
- [ ] **Selettore a cinque anni.** Il registro copre un anno per volta entro la finestra di riporto e non confronta anni: saldo realizzato, imposte e versamenti di più anni sono FIS-5 e FIS-6.
- [ ] **Nessuna esportazione del registro.** `export_report` non conosce `RealizedDto`: va esteso con le stesse righe, totali, debito, credito e regola mostrati in pagina, senza ricalcoli nel front-end.
- [ ] **Filtro tipo solo sulle righe calcolate.** Il filtro plus/minus restringe le righe che il motore ha già calcolato e non cambia totali, debito o credito: filtrare anche i totali richiede un secondo calcolo nel motore, non ancora previsto.
