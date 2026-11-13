# Audit parità — registrazioni P0.3

Record: **527** · catturate: **13** · bloccate: **27** · irraggiungibili: **487**.

## Sintesi

| `capture_status` | Conteggio |
|---|---:|
| `blocked` | 27 |
| `captured` | 13 |
| `unreachable` | 487 |

| `matrix_status` | Conteggio |
|---|---:|
| `cablate` | 27 |
| `non disponibile` | 487 |
| `verificato` | 13 |

## Firme bloccate (27)

| Chiave | Modulo | Titolo | Motivo | Comando |
|---|---|---|---|---|
| `mnyob99:12032` | `mnyob99` | Riconcilia saldo conto | Percorso originale non automatizzato: il comando della matrice è un modulo nativo della replica, non un dialogo originale. | Registro > Riconcilia (modulo nativo) |
| `mnyob99:12041` | `mnyob99` | Password | Percorso originale non automatizzato: il comando della matrice è un modulo nativo della replica, non un dialogo originale. | File > Password (modulo nativo) |
| `mnyob99:12047` | `mnyob99` | Stampa rendiconto | Percorso originale non automatizzato in questa passata: dialogo contestuale da pagina/menu con sequenza di clic non ancora documentata. | File > Stampa (anteprima di stampa) |
| `mnyob99:12048` | `mnyob99` | Impostazione fattura | Percorso originale non automatizzato: il comando della matrice è un modulo nativo della replica, non un dialogo originale. | Fatturazione > Dettagli societa (modulo nativo) |
| `mnyob99:12050` | `mnyob99` | Impostazione assegni | Percorso originale non automatizzato: il comando della matrice è un modulo nativo della replica, non un dialogo originale. | Registro > Assegni (modulo nativo) |
| `mnyob99:12058` | `mnyob99` | Stampa assegni | Percorso originale non automatizzato in questa passata: dialogo contestuale da pagina/menu con sequenza di clic non ancora documentata. | Registro > Stampa assegni (PDF) |
| `mnyob99:12092` | `mnyob99` | Rettifica importo rata | La pagina originale «Prestiti e mutui» con «Rettifica rata» non è raggiungibile dal menu Altro né dopo il riavvio; il registro non espone il comando e «Aggiorna importo dovuto» apre 12289. Non è stato possibile creare la condizione di rata incoerente senza inventare la prova. | Prestiti > Rettifica rata (modulo nativo) |
| `mnyob99:12095` | `mnyob99` | Rettifica interessi prestito rateale | La rettifica interessi non è esposta dal registro né dalla pagina conto. La pagina originale con i tre pulsanti di rettifica non è presente nel menu Altro; non è stata provocata una divergenza interessi senza una prova originale del dialogo. | Prestiti > Rettifica interessi (modulo nativo) |
| `mnyob99:12115` | `mnyob99` | Budget automatico | Percorso originale non automatizzato: il comando della matrice è un modulo nativo della replica, non un dialogo originale. | Budget > Budget automatico (modulo nativo) |
| `mnyob99:12130` | `mnyob99` | Nuovo investimento | Percorso originale non automatizzato in questa passata: dialogo contestuale da pagina/menu con sequenza di clic non ancora documentata. | Registra attività speciale > Nuovo investimento (12130 -> 12134/12135) |
| `mnyob99:12134` | `mnyob99` | Nuovo titolo azionario | Percorso originale non automatizzato in questa passata: dialogo contestuale da pagina/menu con sequenza di clic non ancora documentata. | Registra attività speciale > Nuovo investimento > Titoli azionari (12134) |
| `mnyob99:12135` | `mnyob99` | Nuovo titolo obbligazionario | Percorso originale non automatizzato in questa passata: dialogo contestuale da pagina/menu con sequenza di clic non ancora documentata. | Registra attività speciale > Nuovo investimento > Titoli obbligazionari (12135) |
| `mnyob99:12137` | `mnyob99` | Nuovo titolo obbligazionario | Percorso originale non automatizzato in questa passata: dialogo contestuale da pagina/menu con sequenza di clic non ancora documentata. | Registra attività speciale > Nuovo investimento > Dettagli obbligazione (12137) |
| `mnyob99:12138` | `mnyob99` | Nuovo titolo azionario | Percorso originale non automatizzato in questa passata: dialogo contestuale da pagina/menu con sequenza di clic non ancora documentata. | Registra attività speciale > Nuovo investimento > Classe di attività (12138) |
| `mnyob99:12183` | `mnyob99` | Acquisto investimento | Percorso originale non automatizzato in questa passata: dialogo contestuale da pagina/menu con sequenza di clic non ancora documentata. | Investimenti > Aggiungi investimento |
| `mnyob99:12395` | `mnyob99` | Dettagli previsione | Percorso originale non automatizzato in questa passata: dialogo contestuale da pagina/menu con sequenza di clic non ancora documentata. | Pagamenti > Prevedi saldo conto (dialogo originale 12395, sola lettura) |
| `mnyob99:12413` | `mnyob99` | Previsione minima | Solo catalogo replica: il percorso «Strumenti > Finestre originali» non esiste nell'originale; la firma resta da provare dagli handler. | Strumenti > Finestre originali > mnyob99 > Previsione minima (proiezione del conto aperto in forma ridotta) |
| `mnyob99:12417` | `mnyob99` | Dettagli previsione | Percorso originale non automatizzato in questa passata: dialogo contestuale da pagina/menu con sequenza di clic non ancora documentata. | Pagamenti > Prevedi saldo conto > Visualizza: tutti i dettagli (variante compatta 12417, sola lettura) |
| `mnyob99:12419` | `mnyob99` | Personalizza rendiconto | Percorso originale non automatizzato in questa passata: dialogo contestuale da pagina/menu con sequenza di clic non ancora documentata. | Rendiconti > Personalizza / Salva rendiconto |
| `mnyob99:16169` | `mnyob99` | Modifica prestito rateale | La variante completa 16169 (224x61, 8 controlli, campo Fonetico 16172) non è comparsa: «Rinomina...» dal dettaglio conto apre la variante 16168 a 6 controlli. L'elenco conti non ha aperto un comando di rinomina distinto e l'area Prestiti non è presente nel menu Altro dell'installazione italiana. | Prestiti > Modifica prestito... > rinomina con nome fonetico (dialogo originale 16169: nome precedente, nuovo nome e fonetico, id invariato) |
| `mpport:18437` | `mpport` | Seleziona investimento | Percorso originale non automatizzato in questa passata: dialogo contestuale da pagina/menu con sequenza di clic non ancora documentata. | Investimenti > Portafoglio > Elimina investimento... (dialogo originale 18437: elenco delle posizioni reali con conto, titolo e quote) |
| `mpport:25600` | `mpport` | Nuovo conto o investimento | Percorso originale non automatizzato in questa passata: dialogo contestuale da pagina/menu con sequenza di clic non ancora documentata. | Investimenti > Aggiungi investimento (archivio senza conti titoli) > 25600, scelta conto o posizione |
| `mpport:25604` | `mpport` | Conti | Percorso originale non automatizzato in questa passata: dialogo contestuale da pagina/menu con sequenza di clic non ancora documentata. | Investimenti > Portafoglio > Conti del portafoglio... (dialogo originale 25604: inclusione e ordine dei conti, nuovo conto investimenti; modifiche salvate subito, il dump non ha OK/Cancel) |
| `mpport:25605` | `mpport` | Ordinamento | Percorso originale non automatizzato in questa passata: dialogo contestuale da pagina/menu con sequenza di clic non ancora documentata. | Investimenti > Portafoglio > Ordina elenco conti per (dialogo originale 25605, ordinamento applicato e persistito) |
| `mpport:25606` | `mpport` | Raggruppamento | Percorso originale non automatizzato in questa passata: dialogo contestuale da pagina/menu con sequenza di clic non ancora documentata. | Investimenti > Portafoglio > Visualizza (dialogo originale 25606, raggruppamento applicato e persistito) |
| `mpport:25608` | `mpport` | Elimina investimento | Percorso originale non automatizzato in questa passata: dialogo contestuale da pagina/menu con sequenza di clic non ancora documentata. | Investimenti > Portafoglio > Elimina investimento... (conferma nel dialogo originale 25608: aperture, movimenti e operazioni di registro collegate rimossi in una transazione; il titolo resta in anagrafica) |
| `mpport:25615` | `mpport` | Cambia quote | Percorso originale non automatizzato in questa passata: dialogo contestuale da pagina/menu con sequenza di clic non ancora documentata. | Investimenti > Portafoglio > Cambia quote... (dialogo originale 25615, frazionamento del libro a lotti e persistenza) |

## Firme catturate senza prova completa (13/13)

| Chiave | Prova L1/L2/L3 | Shot | Passi | Albero |
|---|---|---|---|---|
| `mnyob99:12000` | assente | sì | sì | sì |
| `mnyob99:12042` | assente | sì | sì | sì |
| `mnyob99:12072` | assente | sì | sì | sì |
| `mnyob99:12233` | assente | sì | sì | sì |
| `mnyob99:12289` | assente | sì | sì | sì |
| `mnyob99:12324` | assente | sì | sì | sì |
| `mnyob99:12345` | assente | sì | sì | sì |
| `mnyob99:12346` | assente | sì | sì | sì |
| `mnyob99:12347` | assente | sì | sì | sì |
| `mnyob99:12348` | assente | sì | sì | sì |
| `mnyob99:12454` | assente | sì | sì | sì |
| `mnyob99:130` | fallito | sì | sì | sì |
| `mnyob99:16168` | assente | sì | sì | sì |

## Irraggiungibili (487) — motivi raggruppati

| Motivo | Conteggio |
|---|---:|
| Firma non cablata. Prova mancante: Nessun override/handler applicativo: il catalogo mostra i controlli e il test è quello generico di conferma spenta. | 389 |
| Sequenza dei passi non documentata. Prova mancante: Il dump contiene una sola pagina del wizard; non ci sono etichette dei passi successivi né un test del percorso completo. | 74 |
| Firma di servizio senza modello dati. Prova mancante: Il modulo è di servizio: il template non ha un modello applicativo né un handler oltre al catalogo. | 11 |
| Servizio esterno non disponibile. Prova mancante: Il servizio Microsoft del 2000 non esiste più e il repository non contiene un sostituto né un fixture di risposta. | 10 |
| LISTBOX 2097 vuota nel dump. Prova mancante: La LISTBOX 2097 non ha elementi e la 25503 ha le liste 2103/2115 vuote: non esiste un elenco di visualizzazioni da popolare. | 1 |
| Liste 2103/2115 vuote nel dump. Prova mancante: I due SysListView32 2103 e 2115 esistono in assets/dialogs.json ma non hanno elementi; il guscio espone solo portfolio_columns come | 1 |
| Variante non usata dal wizard titoli. Prova mancante: Il percorso cablato apre 12134 per le azioni; 12497 non è raggiunto da nessun handler applicativo. | 1 |
