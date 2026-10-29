//! help.rs — guida in linea offline (144 argomenti, testo semplice).
//!
//! Sostituisce le 144 pagine HTM della guida originale di Microsoft Money 2000
//! con contenuti equivalenti in italiano, consultabili senza Internet Explorer
//! e senza alcun file esterno. Ogni voce è composta da titolo e corpo; i
//! paragrafi sono separati da una riga vuota.

pub const TOPICS: &[(&str, &str)] = &[
    // ---------------------------------------------------------- primi passi
    (
        "Come iniziare con Money 2000",
        "Microsoft Money 2000 organizza conti, operazioni, categorie, budget, portafoglio, prestiti, fatture e rendiconti in un unico archivio locale.\n\nAl primo avvio l'applicazione crea il database e carica i dati di esempio; da quel momento ogni modifica viene salvata automaticamente. Non serve alcuna connessione a Internet e non viene inviato nulla all'esterno.",
    ),
    (
        "La finestra principale",
        "La finestra è composta da menu, barra di navigazione, linguette delle aree, pannello laterale a sinistra e area di lavoro centrale.\n\nLe linguette Conti, Pagamenti, Investimenti, Fatturazione, Rendiconti e Altro aprono i menu delle pagine; l'area centrale mostra la pagina scelta. Le dimensioni della finestra vengono ricordate tra un avvio e l'altro, insieme alla posizione sullo schermo.",
    ),
    (
        "Barra dei menu",
        "La barra dei menu contiene File, Modifica, Vai a, Preferiti, Strumenti e il menu ?. File raccoglie apertura, importazione, esportazione, backup e uscita; Modifica le operazioni di inserimento; Vai a permette di saltare a qualsiasi pagina.\n\nLe voci con tre puntini aprono una finestra di dialogo, quelle senza puntini eseguono subito il comando. Le scorciatoie da tastiera sono indicate a destra della voce.",
    ),
    (
        "Barra delle aree",
        "Sotto la barra di navigazione si trovano le linguette delle aree: Conti, Pagamenti, Investimenti, Fatturazione, Rendiconti e Altro. Ogni linguetta apre un menu con le pagine dell'area, per esempio Conti raccoglie Panoramica, Registro dei conti, Tutte le operazioni e Categorie.\n\nA destra della barra il pulsante ? apre la guida in linea, come il tasto F1. Le linguette sono sempre visibili e non modificano i dati.",
    ),
    (
        "Pannello laterale",
        "Il pannello blu a sinistra mostra il logo Money 2000, il nome del file personale e la voce Visualizza: con le opzioni Base, Completa e Personalizzata si sceglie quanto dettaglio mostrare nelle pagine.\n\nIn basso il collegamento Aggiorna informazioni via Internet ricorda che l'applicazione lavora interamente offline: non vengono inviati dati e non serve una connessione. Le pagine si aprono dalle linguette in alto o dal menu Vai a.",
    ),
    (
        "Barra di navigazione",
        "La barra grigia sotto il menu contiene i pulsanti Indietro, Avanti e Principale. Indietro e Principale riportano alla pagina Panoramica; Avanti è disattivato finché non si torna indietro da una pagina.\n\nLe stesse destinazioni sono raggiungibili dal menu Vai a e dalle linguette delle aree. I messaggi di conferma compaiono in un avviso nella parte alta della finestra e scompaiono dopo pochi secondi.",
    ),
    (
        "La pagina Panoramica",
        "La Panoramica riassume la situazione in quattro colonne: Operazioni frequenti, Vai ai centri finanziari di Money, Conti giornalieri e Promemoria con Annunci.\n\nDai collegamenti si registra un'operazione, si apre una pagina o si sceglie un conto; un clic sul nome del conto apre il suo registro. I saldi mostrati sono sempre calcolati dall'archivio, non inseriti a mano.",
    ),
    (
        "Scegliere la visualizzazione",
        "Le pagine possono essere dense o essenziali. I riquadri riepilogativi mostrano i totali; le tabelle mostrano il dettaglio. Le colonne sono dimensionate per restare leggibili anche con importi grandi in lire.\n\nSe una pagina è più lunga della finestra compare la barra di scorrimento verticale. Il contenuto non viene mai troncato senza possibilità di scorrimento.",
    ),
    (
        "Trovare una funzione",
        "Ogni funzione ha una sola collocazione principale: le operazioni nel registro, i budget nella pagina Budget, le fatture nella pagina Fatture e IVA, i prestiti nella pagina Prestiti.\n\nSe non si ricorda dove si trova un comando, aprire la Guida e usare il campo Cerca: vengono cercati i termini nel titolo e nel testo di tutti i 144 argomenti.",
    ),
    (
        "Guida in linea",
        "Premere F1 oppure scegliere ? > Guida in linea. La guida è interamente locale: non apre browser, non richiede Internet Explorer e non scarica pagine.\n\nIl riquadro a sinistra elenca gli argomenti, il campo Cerca filtra per parola chiave e il riquadro a destra mostra il testo. Il pulsante Azzera ripristina l'elenco completo.",
    ),
    (
        "Requisiti e avvio",
        "L'applicazione è un eseguibile Windows x64 autonomo. Non richiede Jet, MSISAM, MDAC, MFC, Visual Basic 6, ActiveX, Internet Explorer né runtime VC++ legacy.\n\nAll'avvio apre il database in %LOCALAPPDATA%\\Money2000Rust\\money.db e, se manca, lo crea con i dati di esempio. Il parametro --self-check stampa un riepilogo e termina senza aprire finestre.",
    ),
    (
        "Differenze rispetto all'originale",
        "Questa edizione conserva il modello contabile e la terminologia italiana di Microsoft Money 2000, ma usa un motore SQLite e un'interfaccia nativa moderna al posto di Jet e dei componenti COM del 1999.\n\nAlcune funzioni online dell'originale (quotazioni MSN, sincronizzazione bancaria, annunci) non sono presenti per scelta: tutti i dati restano sul computer e le quotazioni si inseriscono a mano.",
    ),

    // ---------------------------------------------------------------- conti
    (
        "Creare un conto",
        "Scegliere File > Nuovo conto oppure la voce Nuovo conto nel menu Strumenti. Indicare nome, tipo, valuta, saldo iniziale ed eventualmente numero e istituto.\n\nIl conto compare subito nella Panoramica e nel registro dei conti. Il saldo mostrato è sempre il saldo iniziale più la somma delle operazioni registrate, quindi non va mantenuto a mano.",
    ),
    (
        "I sette tipi di conto",
        "Money 2000 distingue conto corrente, contanti, carta di credito, investimenti, prestito, bene immobile e registro fatture. Il tipo determina il simbolo, il trattamento nel patrimonio e le pagine collegate.\n\nIl tipo può essere cambiato modificando il conto, ma le operazioni già registrate restano invariate. Scegliere il tipo giusto fin dall'inizio semplifica i rendiconti.",
    ),
    (
        "Conto corrente",
        "Il conto corrente rappresenta un deposito bancario o postale. Il saldo positivo è un'attività, quello negativo una passività scoperta.\n\nNumero e istituto sono facoltativi e servono solo come promemoria. La riconciliazione con l'estratto conto si esegue dalla pagina Strumenti o dal registro del conto.",
    ),
    (
        "Contanti",
        "Il conto contanti rappresenta il denaro liquido posseduto. Si comporta come un conto corrente, ma in genere non viene riconciliato con un estratto conto.\n\nÈ utile per separare le piccole spese quotidiane dai movimenti bancari e per conoscere in ogni momento quanto denaro è disponibile in casa o nel portafoglio.",
    ),
    (
        "Carta di credito",
        "La carta di credito è un conto con saldo normalmente negativo: le spese aumentano il debito, i pagamenti della carta lo riducono.\n\nRegistrare gli acquisti con importo negativo e il pagamento mensile come trasferimento dal conto corrente alla carta. Il patrimonio netto tiene conto automaticamente del debito residuo.",
    ),
    (
        "Conto investimenti",
        "Il conto investimenti raccoglie titoli, quote e fondi. Le posizioni si gestiscono nella pagina Investimenti, mentre il conto mostra la liquidità e il valore degli acquisti e delle vendite.\n\nUn acquisto genera un'operazione in uscita e un lotto di quote; una vendita genera un'incasso e una plusvalenza o minusvalenza calcolata sui lotti FIFO.",
    ),
    (
        "Conto prestito",
        "Il conto prestito ha saldo iniziale pari al capitale finanziato con segno negativo e si estingue con le rate. Le condizioni e il piano di ammortamento si impostano nella pagina Prestiti.\n\nIl pulsante Nuovo prestito crea conto, condizioni e piano in un unico passaggio. Ogni rata registrata riduce il debito e lascia traccia nel registro.",
    ),
    (
        "Bene immobile",
        "Il conto bene immobile rappresenta una casa, un terreno o un altro cespite. Il saldo iniziale è il valore stimato al momento dell'inserimento.\n\nLe spese di manutenzione si registrano come uscite del conto corrente, non del bene, per non alterare la stima del valore. Le rivalutazioni si effettuano modificando il saldo iniziale.",
    ),
    (
        "Registro fatture",
        "Il conto registro fatture rappresenta i crediti verso clienti e i debiti verso fornitori. Nella pagina Fatture e IVA si creano documenti, righe, aliquote e registri IVA.\n\nIl saldo del conto riflette l'importo delle fatture aperte; segnare una fattura come saldata la chiude e aggiorna i totali mostrati.",
    ),
    (
        "Saldo iniziale",
        "Il saldo iniziale è la situazione del conto prima della prima operazione registrata. Si inserisce in fase di creazione o si modifica nelle impostazioni del conto.\n\nModificarlo ricalcola immediatamente tutti i saldi progressivi e il patrimonio netto. Non è un'operazione di registro e non compare nell'elenco dei movimenti.",
    ),
    (
        "Modificare un conto",
        "Aprire il registro del conto e scegliere le impostazioni del conto, oppure usare la voce di menu dedicata. Nome, tipo, valuta, saldo iniziale, numero, istituto e nota sono modificabili.\n\nLe modifiche sono immediate e non richiedono la riapertura dell'applicazione. Il tipo di conto influisce sulle pagine collegate ma non cancella alcun dato.",
    ),
    (
        "Chiudere o riaprire un conto",
        "Un conto chiuso resta nell'archivio con tutte le sue operazioni ma non entra più nel patrimonio netto e nei riepiloghi correnti.\n\nLa chiusura è reversibile: riaprendo il conto i saldi tornano a essere conteggiati. È il modo corretto per archiviare un conto estinto senza perdere la storia.",
    ),
    (
        "Eliminare un conto",
        "L'eliminazione cancella il conto e tutte le operazioni collegate, incluse quelle di trasferimento. L'operazione chiede conferma e non è reversibile.\n\nPrima di eliminare conviene creare un backup da File > Backup. Se il conto è usato in un trasferimento, anche la gamba sull'altro conto viene rimossa per evitare saldi incoerenti.",
    ),

    // ---------------------------------------------------------- operazioni
    (
        "Registrare la prima operazione",
        "Premere Ctrl+N o il pulsante Nuovo. Scegliere il conto, la data, l'importo, il beneficiario e la categoria, quindi Salva.\n\nL'operazione compare nel registro con il saldo progressivo aggiornato. Un importo negativo è un'uscita, uno positivo un'entrata. La finestra resta aperta in caso di errore di compilazione.",
    ),
    (
        "Campi dell'operazione",
        "Ogni operazione ha data, importo, beneficiario, categoria, memo, numero documento, stato di riconciliazione ed eventuale conto di trasferimento.\n\nI campi obbligatori sono data e importo; gli altri migliorano ricerche e rendiconti. Il numero può contenere lettere, ad esempio il numero di una fattura o di un assegno.",
    ),
    (
        "Segno dell'importo",
        "Money non usa colonne separate per entrate e uscite: il segno dell'importo determina il verso. Un valore negativo riduce il saldo, uno positivo lo aumenta.\n\nNel registro gli importi negativi sono in rosso e quelli positivi in verde. Nei trasferimenti il segno è opposto sui due conti coinvolti.",
    ),
    (
        "Data e numero del documento",
        "La data determina il mese, l'anno e il periodo dei rendiconti. Il formato accettato è GG/MM/AAAA, ma vengono riconosciuti anche AAAA-MM-GG e MM/GG/AAAA.\n\nIl numero è un riferimento libero: assegno, fattura, ricevuta o pratica. Non deve essere univoco, ma ripeterlo aiuta la ricerca e la riconciliazione.",
    ),
    (
        "Beneficiario e memo",
        "Il beneficiario indica chi ha ricevuto o effettuato il pagamento; il memo aggiunge dettagli come la causale o il periodo di servizio.\n\nEntrambi sono ricercabili dal registro e compaiono nei rendiconti delle spese per beneficiario. Il memo non sostituisce la categoria: serve a spiegare, non a classificare.",
    ),
    (
        "Categoria dell'operazione",
        "La categoria collega l'operazione ai rendiconti e al budget. Sceglierla dall'elenco gerarchico; la voce radice determina se il movimento è entrata, spesa o trasferimento.\n\nUna categoria mancante non impedisce il salvataggio, ma l'operazione non entrerà nei totali per categoria. Le categorie si gestiscono dalla pagina Categorie.",
    ),
    (
        "Modificare un'operazione",
        "Fare doppio clic sulla riga del registro oppure selezionarla e usare Modifica. La finestra mostra i valori correnti; dopo il salvataggio il saldo progressivo viene ricalcolato.\n\nModificare un'operazione riconciliata non è vietato, ma conviene controllare la differenza di riconciliazione. Le modifiche sono immediate e non richiedono conferme aggiuntive.",
    ),
    (
        "Eliminare un'operazione",
        "Selezionare la riga e scegliere Elimina, quindi confermare. L'operazione sparisce dal registro e il saldo viene ricalcolato.\n\nSe l'operazione fa parte di un trasferimento vengono rimosse entrambe le gambe. L'eliminazione non è reversibile: in caso di dubbio creare prima un backup.",
    ),
    (
        "Ricerca nel registro",
        "Il campo Cerca filtra per beneficiario, memo, numero e nome della categoria, senza distinzione tra maiuscole e minuscole.\n\nLa ricerca si combina con il conto selezionato e con il filtro per periodo. Svuotare il campo ripristina l'elenco completo del conto.",
    ),
    (
        "Filtri per periodo",
        "Il selettore del periodo offre Tutto, Anno corrente e Mese corrente. Il filtro si applica all'elenco delle operazioni e ai totali visualizzati.\n\nPer analisi diverse usare i rendiconti, che permettono di scegliere l'anno e l'intervallo. Il filtro del registro non modifica i dati, cambia solo ciò che viene mostrato.",
    ),
    (
        "Saldo progressivo",
        "Nel registro di un singolo conto ogni riga mostra il saldo dopo l'operazione, calcolato dal saldo iniziale in ordine cronologico.\n\nIl saldo progressivo è utile per confrontare il registro con l'estratto conto. Nell'elenco di tutti i conti la colonna non viene mostrata perché i saldi apparterrebbero a conti diversi.",
    ),
    (
        "Operazioni riconciliate",
        "Un'operazione riconciliata è stata verificata con l'estratto conto. Il registro la evidenzia e la riconciliazione la esclude dai movimenti ancora da controllare.\n\nLo stato si imposta manualmente o automaticamente importando un estratto OFX. La riconciliazione non cambia l'importo né la data dell'operazione.",
    ),
    (
        "Duplicare un'operazione",
        "Aprire l'operazione, copiare i valori in una nuova, cambiare data e importo e salvare. È il modo più rapido per registrare movimenti ripetuti con piccole differenze.\n\nPer i movimenti periodici veri e propri conviene usare le scadenze, che avanzano da sole la data e possono essere registrate con un solo comando.",
    ),
    (
        "Dividere una spesa",
        "Una spesa che riguarda più categorie si registra come più operazioni distinte, ciascuna con la propria categoria e il proprio importo.\n\nLa somma deve coincidere con l'uscita totale. Nei rendiconti le quote appariranno nelle rispettive categorie, mentre il saldo del conto resta unico.",
    ),
    (
        "Registro multi-conto",
        "La pagina Operazioni mostra i movimenti di tutti i conti insieme, con la colonna del conto. È utile per cercare un pagamento senza sapere da quale conto è partito.\n\nIl filtro per periodo e la ricerca funzionano anche qui. Per il saldo progressivo e la riconciliazione usare il registro del singolo conto.",
    ),

    // ------------------------------------- trasferimenti e riconciliazione
    (
        "Trasferimenti tra conti",
        "Un trasferimento sposta denaro tra due conti senza modificare il patrimonio complessivo. Nel dialogo dell'operazione scegliere il conto di destinazione.\n\nMoney crea due gambe collegate: un'uscita dal conto di partenza e un'entrata nel conto di arrivo. Modificare o eliminare una gamba aggiorna anche l'altra.",
    ),
    (
        "Effetti sul patrimonio",
        "Il trasferimento non è né un'entrata né una spesa: il denaro cambia posto. Per questo non compare nei totali delle categorie e non altera il risultato economico.\n\nComparirà invece nel flusso di cassa come movimento tra conti. Il patrimonio netto resta invariato se entrambi i conti sono aperti.",
    ),
    (
        "Modificare un trasferimento",
        "Aprire una delle due gambe dal registro e modificare importo, data o conto di destinazione. Il salvataggio aggiorna entrambe le operazioni collegate.\n\nSe si cambia il conto di destinazione, la gamba precedente viene rimossa e ne viene creata una nuova sul conto scelto. Il saldo di entrambi i conti viene ricalcolato.",
    ),
    (
        "Eliminare un trasferimento",
        "Eliminando una gamba viene eliminata anche l'altra, per evitare che il denaro risulti contemporaneamente presente e assente.\n\nLa conferma riguarda l'intero trasferimento. Se si vuole eliminare solo un lato, prima si trasforma la gamba in un'operazione normale modificando il conto di destinazione.",
    ),
    (
        "Assegni",
        "Un assegno è un'uscita dal conto corrente con un numero di documento. Registrarlo con il numero permette di riconoscerlo nell'estratto conto e di cercarlo.\n\nUn assegno non ancora incassato può restare non riconciliato: il saldo contabile lo sottrae subito, quello bancario solo all'incasso. La differenza è normale e va spiegata in riconciliazione.",
    ),
    (
        "Assegni non incassati",
        "Gli assegni emessi ma non ancora addebitati creano una differenza tra saldo contabile e saldo bancario. Non vanno eliminati: restano in attesa di riconciliazione.\n\nQuando compaiono nell'estratto conto si riconciliano. Il saldo riconciliato esclude le operazioni non ancora comparse, avvicinandosi al saldo della banca.",
    ),
    (
        "Riconciliazione guidata",
        "Aprire Strumenti > Riconcilia conto, scegliere il conto, inserire saldo e data dell'estratto conto, quindi selezionare le operazioni presenti nell'estratto.\n\nIl dialogo mostra il saldo riconciliato e la differenza residua. Quando la differenza è zero la riconciliazione è completa e viene memorizzata nelle impostazioni.\n\nSe la differenza viene da commissioni o interessi che non sono stati registrati, «Rettifica saldo...» crea l'operazione mancante, già spuntata e datata come l'estratto: il conto quadra subito e la rettifica entra nell'Annulla come qualsiasi altra operazione.",
    ),
    (
        "Saldo dell'estratto conto",
        "Il saldo dell'estratto conto è quello comunicato dalla banca alla data indicata. Va inserito con il segno corretto: positivo per un conto in attivo, negativo per uno scoperto o una carta.\n\nNon è il saldo contabile di Money: comprende solo le operazioni già registrate dalla banca. La differenza con il saldo contabile dipende dagli assegni e dalle operazioni in sospeso.",
    ),
    (
        "Differenza di riconciliazione",
        "La differenza è saldo dell'estratto conto meno saldo delle operazioni riconciliate. Un valore diverso da zero segnala operazioni mancanti, importi errati o voci non ancora registrate.\n\nControllare le operazioni non selezionate, le date e gli importi. Non forzare la differenza a zero con un'operazione fittizia: nasconderebbe un errore reale.",
    ),
    (
        "Operazioni in sospeso",
        "Sono movimenti registrati in Money ma non ancora presenti nell'estratto conto: assegni, bonifici in transito, pagamenti con carta non contabilizzati.\n\nRestano non riconciliati finché la banca non li addebita. La riconciliazione li mostra nell'elenco e li propone quando l'importo e la data coincidono.",
    ),
    (
        "Riconciliazione automatica OFX",
        "Importando un estratto OFX o QFX, per ogni movimento Money cerca un'operazione con lo stesso importo entro pochi giorni di distanza.\n\nSe la trova la segna come riconciliata invece di duplicarla; altrimenti crea una nuova operazione già riconciliata. L'identificativo FITID impedisce che lo stesso estratto venga importato due volte.",
    ),

    // ------------------------------------------------- categorie e budget
    (
        "Le categorie",
        "Le categorie classificano entrate e spese. Sono organizzate in un albero: la radice REDDITO raccoglie le entrate, SPESA le uscite, TRASFERIMENTO i movimenti tra conti.\n\nOgni operazione può avere una categoria; le categorie senza operazioni non compaiono nei rendiconti. La pagina Categorie mostra conteggi e totali dell'anno.",
    ),
    (
        "Creare una categoria",
        "Scegliere Modifica > Nuova categoria o il pulsante nella pagina Categorie. Indicare nome, tipo e categoria padre se si tratta di una sottocategoria.\n\nIl nome deve essere univoco all'interno dello stesso livello. Dopo il salvataggio è subito disponibile nel dialogo delle operazioni e nel budget.",
    ),
    (
        "Sottocategorie",
        "Una sottocategoria appartiene a una categoria padre e ne eredita il tipo. Serve a distinguere, ad esempio, SPESA > Casa > Riscaldamento.\n\nNei rendiconti le sottocategorie possono essere sommate nel totale del padre. Eliminando il padre le figlie restano ma senza padre, quindi conviene riassegnarle prima.",
    ),
    (
        "Tipi di categoria",
        "Il tipo può essere Spesa, Reddito o Trasferimento. Determina la sezione del conto economico e il segno atteso degli importi.\n\nUn tipo incoerente non blocca il salvataggio, ma produce rendiconti meno chiari. Le categorie di trasferimento non entrano nei totali economici.",
    ),
    (
        "Rinominare una categoria",
        "Aprire la categoria nella pagina Categorie e modificarne il nome. Tutte le operazioni collegate mantengono il collegamento e mostrano il nuovo nome.\n\nLa rinomina non altera importi né date. Se la categoria è usata in un budget, il budget resta associato all'identificativo e continua a funzionare.",
    ),
    (
        "Eliminare una categoria",
        "L'eliminazione scollega le operazioni ma non le cancella: restano registrate senza categoria. Il dialogo chiede conferma.\n\nPrima di eliminare conviene riassegnare le operazioni a un'altra categoria per non perdere l'analisi delle spese. Le sottocategorie restano e perdono il riferimento al padre.",
    ),
    (
        "Categorie nei rendiconti",
        "Il conto economico somma gli importi per categoria e separa entrate e spese. Le sottocategorie contribuiscono al totale del padre e possono essere mostrate in dettaglio.\n\nUna categoria senza operazioni nell'anno non compare. Le categorie di trasferimento sono escluse perché non rappresentano ricchezza prodotta o consumata.",
    ),
    (
        "Categorie nel budget",
        "Il budget si imposta per categoria e per mese. Il confronto avviene tra importo previsto e spese effettive della categoria nel mese scelto.\n\nLe sottocategorie possono avere un budget proprio oppure essere coperte dal budget del padre, a seconda di come sono registrate le operazioni. La barra di avanzamento evidenzia le soglie.",
    ),
    (
        "Categorie di trasferimento",
        "Le categorie di tipo Trasferimento servono per movimenti che non sono né entrate né spese, come il giroconto tra due conti.\n\nNon entrano nel conto economico e non alterano il risultato. Se un trasferimento viene registrato con una categoria di spesa, il rendiconto lo conterà come uscita: evitare questa combinazione.",
    ),
    (
        "Budget mensile",
        "Nella pagina Budget scegliere il mese e impostare per ogni categoria l'importo previsto. Il valore viene salvato per quel mese e non si ripete automaticamente nei mesi successivi.\n\nIl totale del budget e il totale speso sono mostrati in alto. Le categorie senza budget ma con spese restano visibili per non sfuggire al controllo.",
    ),
    (
        "Modificare il budget",
        "Fare clic sull'importo previsto, digitare il nuovo valore e premere Invio. La modifica è immediata e riguarda solo il mese visualizzato.\n\nIl pulsante ✕ azzera la voce. I valori sono in valuta di visualizzazione e vengono arrotondati al centesimo; per la lira non si usano decimali.",
    ),
    (
        "Budget e spese effettive",
        "Per ogni categoria il budget mostra previsto, speso, residuo e percentuale utilizzata. La barra diventa arancione oltre l'ottanta per cento e rossa oltre il cento per cento.\n\nLe spese sono quelle registrate nel mese, indipendentemente dal conto. Un rimborso positivo riduce la spesa effettiva e libera budget.",
    ),
    (
        "Proiezione di fine mese",
        "La proiezione stima la spesa a fine mese al ritmo giornaliero corrente. Serve a capire in anticipo se il budget verrà superato.\n\nÈ un calcolo lineare: non conosce le spese future già pianificate. Per una stima più accurata considerare anche le scadenze del mese nella pagina Scadenze.",
    ),
    (
        "Sforamento del budget",
        "Quando la spesa supera il previsto la riga diventa rossa e il residuo è negativo. Non è un errore: segnala semplicemente che la categoria ha superato il limite.\n\nSi può aumentare il budget, spostare una spesa in un'altra categoria o accettare lo sforamento. Il confronto tra mesi aiuta a correggere la pianificazione.",
    ),

    // ------------------------------------------------------ rendiconti e fisco
    (
        "Conto economico",
        "Il conto economico somma entrate e spese dell'anno per categoria e calcola il risultato netto. È disponibile nella pagina Rendiconti, scheda Conto economico.\n\nLe entrate hanno segno positivo, le spese negativo; il risultato è la differenza. I trasferimenti tra conti sono esclusi per non gonfiare i totali.",
    ),
    (
        "Stato patrimoniale",
        "Lo stato patrimoniale elenca attività e passività alla data corrente: saldi dei conti, portafoglio titoli e debiti. La differenza è il patrimonio netto.\n\nUn saldo negativo è una passività. Il valore del portafoglio usa l'ultima quotazione inserita, non il costo di acquisto, e viene aggiunto alle attività.",
    ),
    (
        "Flusso di cassa",
        "Il flusso di cassa mostra per ogni mese entrate, uscite e saldo netto. Serve a vedere quando il denaro entra ed esce, indipendentemente dalla categoria.\n\nInclude i trasferimenti tra conti, che nello stato patrimoniale non cambiano nulla ma spostano liquidità. Il grafico copre gli ultimi dodici mesi.",
    ),
    (
        "Andamento del patrimonio",
        "Il grafico del patrimonio calcola, per ogni mese, la somma dei saldi di tutti i conti alla fine del mese. Mostra come evolve la ricchezza nel tempo.\n\nNon include le plusvalenze non realizzate del portafoglio, che restano nel valore di mercato corrente. Un salto improvviso indica in genere un trasferimento o una rettifica.",
    ),
    (
        "Riepilogo fiscale",
        "La scheda Fisco stima l'IRPEF applicando gli scaglioni al reddito dell'anno, al netto degli oneri deducibili individuati dalle categorie.\n\nÈ un calcolo indicativo per uso personale: non sostituisce il commercialista e non considera detrazioni, addizionali o casi particolari. Il risultato va letto come ordine di grandezza.",
    ),
    (
        "Scaglioni IRPEF",
        "Il calcolo applica tre scaglioni: 23 per cento fino a 28.000 euro, 33 per cento da 28.000 a 50.000 euro, 43 per cento oltre 50.000 euro.\n\nGli importi sono convertiti in euro usando il cambio fisso lira-euro. La conversione serve solo al calcolo fiscale: i dati restano memorizzati nella valuta originale.",
    ),
    (
        "Oneri deducibili",
        "Sono considerate deducibili le spese con categorie che contengono termini come medic, sanitar, previdenz, assicuraz o mutuo. La deduzione è stimata al diciannove per cento.\n\nLa stima è volutamente semplice. Per un calcolo corretto verificare le singole voci con la documentazione fiscale e le regole dell'anno d'imposta.",
    ),
    (
        "Esportare un rendiconto",
        "Il pulsante Esporta CSV salva il rendiconto della scheda corrente in un file di testo con separatore punto e virgola, apribile con qualsiasi foglio elettronico.\n\nI numeri usano la virgola decimale italiana. Il file contiene solo i dati visualizzati: cambiare scheda o anno prima di esportare se serve un'altra vista.",
    ),
    (
        "Confronto tra anni",
        "L'anno dei rendiconti si cambia in alto nella pagina. Scegliendo un anno diverso vengono ricalcolati conto economico, fisco e totali per categoria.\n\nIl confronto tra anni si fa esportando i due rendiconti o leggendo i totali. Il patrimonio e il flusso di cassa restano riferiti alla data corrente.",
    ),
    (
        "Rendiconto per conto",
        "Il registro di un conto mostra il saldo progressivo e i totali del periodo. Per un'analisi per conto usare il filtro del registro e la ricerca.\n\nI rendiconti globali aggregano tutti i conti. Un rendiconto separato per conto si ottiene esportando il registro filtrato in CSV.",
    ),
    (
        "Spese per beneficiario",
        "Il rendiconto delle spese per beneficiario raggruppa le uscite per nome del beneficiario. Aiuta a capire a chi va la maggior parte del denaro.\n\nNomi scritti in modo diverso creano gruppi distinti: usare sempre la stessa forma. Il rendiconto include solo le operazioni con importo negativo.",
    ),
    (
        "Entrate e uscite",
        "Il totale delle entrate somma gli importi positivi, quello delle uscite gli importi negativi in valore assoluto. Il risparmio è la differenza.\n\nI trasferimenti sono esclusi dal conto economico ma inclusi nel flusso di cassa. Un mese con entrate pari alle uscite ha risparmio zero.",
    ),
    (
        "Attività e passività",
        "Le attività sono i saldi positivi dei conti più il valore del portafoglio; le passività i saldi negativi, come carte di credito e prestiti.\n\nIl patrimonio netto è attività meno passività. Un conto chiuso non viene conteggiato. Il valore del portafoglio può cambiare senza operazioni quando si aggiorna una quotazione.",
    ),
    (
        "Valute e cambi",
        "Ogni conto ha una valuta, ma i totali sono mostrati nella valuta di visualizzazione scelta in Strumenti. Il convertitore applica i cambi fissi dell'euro e un tasso manuale per le altre valute.\n\nLa conversione è di sola visualizzazione: gli importi memorizzati non vengono modificati. Per cambiare valuta di visualizzazione usare il selettore nelle impostazioni.",
    ),

    // -------------------------------------------------------- investimenti
    (
        "Il portafoglio titoli",
        "La pagina Portafoglio elenca le posizioni con quote, prezzo, valore di mercato, costo e guadagno. La pagina Investimenti gestisce acquisti, vendite, frazionamenti e plusvalenze.\n\nLe posizioni nascono dai lotti di apertura e dai movimenti registrati. Il valore di mercato usa l'ultima quotazione inserita manualmente.\n\n«Colonne...» sceglie quali colonne mostrare e in che ordine (Conto, Simbolo, Titolo, Tipo, Quote, Prezzo, Valore, Costo, Guadagno, Guadagno %, Peso %), con allineamento e decimali; «Predefinite» riporta la vista storica. «Raggruppa...» divide l'elenco per conto, tipo o valuta, con l'intestazione e il totale di ogni gruppo. Le due scelte restano salvate nell'archivio.",
    ),
    (
        "Creare un titolo",
        "Nella pagina Investimenti scegliere Nuovo titolo e indicare simbolo, nome, tipo e prezzo corrente. Il simbolo deve essere univoco.\n\nIl titolo è subito disponibile per acquisti e vendite. Il prezzo può essere aggiornato in qualsiasi momento dal riquadro delle quotazioni.",
    ),
    (
        "Acquistare un titolo",
        "Scegliere Acquisto/vendita, selezionare il conto investimenti, il titolo, la data, le quote, il prezzo e le commissioni. Il totale viene calcolato automaticamente.\n\nIl salvataggio crea un lotto di quote e un'operazione in uscita nel registro del conto. L'importo negativo comprende prezzo per quote più commissioni.",
    ),
    (
        "Vendere un titolo",
        "Scegliere Acquisto/vendita e impostare il tipo Vendita. Indicare quote, prezzo e commissioni: l'incasso è prezzo per quote meno commissioni.\n\nLa vendita consuma i lotti più antichi e genera una plusvalenza o minusvalenza. Se le quote richieste superano quelle possedute, il movimento viene limitato alla disponibilità.",
    ),
    (
        "Frazionamento azionario",
        "Un frazionamento moltiplica le quote senza cambiare il costo complessivo. Scegliere Frazionamento e indicare il rapporto: 2 significa due nuove quote per ogni quota posseduta.\n\nIl valore di carico unitario si riduce in proporzione. Il frazionamento non genera movimenti monetari e non compare nel registro del conto.",
    ),
    (
        "Frazionamento inverso",
        "Un frazionamento inverso riduce il numero di quote e aumenta il valore unitario. Si registra con un rapporto minore di uno, ad esempio 0,5 per un raggruppamento uno a due.\n\nIl costo totale resta invariato e le quote vengono dimezzate. Le eventuali frazioni derivanti dal calcolo vengono mantenute come decimali.",
    ),
    (
        "Lotti FIFO",
        "Ogni acquisto crea un lotto con data, quote e costo. Le vendite consumano prima i lotti più vecchi, secondo il criterio first in first out.\n\nIl costo venduto è la quota parte del lotto consumato, arrotondata al centesimo. La somma dei lotti residui coincide sempre con il costo della posizione.",
    ),
    (
        "Costo di carico",
        "Il costo di carico è quanto è stato pagato per le quote possedute, commissioni incluse. Non cambia quando il prezzo di mercato sale o scende.\n\nIl guadagno non realizzato è valore di mercato meno costo di carico. Dopo una vendita il costo residuo è quello dei lotti non consumati.",
    ),
    (
        "Plusvalenze realizzate",
        "Una plusvalenza nasce quando il ricavo di vendita supera il costo FIFO delle quote vendute. Il risultato è mostrato nella tabella delle plusvalenze e nel totale della pagina.\n\nIl dato è storico: resta anche se in seguito il titolo scende. Le plusvalenze non modificano direttamente il saldo del conto, che riflette solo gli incassi.",
    ),
    (
        "Minusvalenze",
        "Una minusvalenza nasce quando il ricavo di vendita è inferiore al costo FIFO. Viene registrata con segno negativo e riduce il totale realizzato.\n\nMinusvalenze e plusvalenze si compensano nel totale. Per il trattamento fiscale rivolgersi a un professionista: l'applicazione non calcola imposte sulle plusvalenze.",
    ),
    (
        "Quote frazionarie",
        "Le quote sono memorizzate come numeri decimali: sono ammessi acquisti e vendite di frazioni di quota, tipici dei fondi comuni.\n\nIl costo viene ripartito in proporzione e arrotondato al centesimo. L'ultima quota consumata assorbe l'intero costo residuo del lotto per evitare differenze di arrotondamento.",
    ),
    (
        "Reinvestimento dei dividendi",
        "Il reinvestimento registra l'acquisto di nuove quote con i proventi del titolo. Scegliere il tipo Reinvestimento e indicare quote e importo.\n\nIl movimento crea un nuovo lotto e un'operazione nel registro. Il costo di carico delle nuove quote è l'importo reinvestito, comprensivo delle eventuali commissioni.",
    ),
    (
        "Aggiunta e prelievo quote",
        "Aggiunta quote registra quote già possedute senza un acquisto monetario, ad esempio un trasferimento da un altro istituto. Prelievo quote le rimuove senza incasso.\n\nEntrambi i movimenti consumano o creano lotti e non generano operazioni di conto. Sono utili per allineare il portafoglio alla realtà senza alterare la liquidità.",
    ),
    (
        "Aggiornare le quotazioni",
        "Nel riquadro Quotazioni digitare il nuovo prezzo accanto al titolo e premere Invio. Il prezzo precedente viene conservato per calcolare la variazione.\n\nL'aggiornamento ricalcola valore di mercato e guadagno non realizzato di tutte le posizioni del titolo. Non genera operazioni e non modifica il costo di carico.",
    ),
    (
        "Valore di mercato",
        "Il valore di mercato è la quotazione corrente moltiplicata per le quote possedute. Per i titoli senza quotazione il valore è zero finché non si inserisce un prezzo.\n\nIl totale del portafoglio somma tutte le posizioni e viene aggiunto alle attività nello stato patrimoniale. Non coincide con il costo di acquisto.",
    ),
    (
        "Registro dei movimenti",
        "La tabella Registro movimenti elenca acquisti, vendite, frazionamenti, reinvestimenti e rettifiche in ordine di data. Ogni riga mostra tipo, titolo, quote, prezzo e importo.\n\nIl pulsante ✕ elimina il movimento e l'operazione di registro collegata. L'eliminazione ricalcola l'intero libro a lotti e le plusvalenze storiche.",
    ),

    // ------------------------------------------------------------ prestiti
    (
        "Il conto prestito",
        "Un prestito è un conto con saldo iniziale negativo pari al capitale finanziato. Le rate registrate lo portano verso zero.\n\nIl piano di ammortamento è memorizzato nel database e resta disponibile tra un avvio e l'altro. La pagina Prestiti mostra rata, interessi, capitale e saldo residuo.",
    ),
    (
        "Nuovo prestito guidato",
        "Il pulsante Nuovo prestito crea in un solo passaggio il conto, le condizioni e il piano rate. Indicare nome, capitale, tasso annuo, numero di rate, metodo, data di inizio ed eventuale rata extra.\n\nAl salvataggio il conto compare nella Panoramica con saldo negativo e il piano viene calcolato subito. Il primo pagamento si registra dalla pagina Prestiti.",
    ),
    (
        "Capitale e tasso",
        "Il capitale è la somma finanziata, al netto di eventuali spese trattenute. Il tasso annuo nominale è espresso in percentuale, ad esempio 6,5.\n\nIl calcolo usa il tasso mensile pari al tasso annuo diviso dodici. Un tasso zero produce rate di sola quota capitale, senza interessi.",
    ),
    (
        "Piano francese",
        "Nel piano francese la rata è costante: cambia la composizione tra interessi e capitale. All'inizio prevalgono gli interessi, alla fine il capitale.\n\nLa quota interessi si calcola sul saldo residuo del mese precedente. L'ultima rata viene arrotondata per chiudere esattamente a zero.",
    ),
    (
        "Piano italiano",
        "Nel piano italiano la quota capitale è costante e la rata diminuisce nel tempo, perché gli interessi calano con il debito residuo.\n\nLa prima rata è la più alta e l'ultima la più bassa. Il totale degli interessi è inferiore rispetto al piano francese a parità di tasso e durata.",
    ),
    (
        "Piano scalare",
        "Il piano scalare rimborsa il capitale in quote crescenti o secondo uno schema personalizzato. È utile per prestiti con rimborso progressivo.\n\nLa rata varia di periodo in periodo. Il piano mostra per ogni riga interessi, capitale e saldo, così da poter verificare la chiusura a zero.",
    ),
    (
        "Rata extra",
        "La rata extra è un importo aggiuntivo mensile applicato al capitale. Riduce il debito più rapidamente e il piano viene ricalcolato.\n\nNel piano francese e italiano l'extra accorcia la durata o riduce la rata finale. Il risparmio di interessi è visibile nel totale del piano.",
    ),
    (
        "Registrare una rata",
        "Nella pagina Prestiti scegliere il conto e premere Registra rata. L'applicazione propone la rata successiva con data, importo e numero.\n\nDopo la conferma viene creata un'operazione nel registro, il contatore delle rate avanza e il piano resta invariato. Un doppio clic non duplica il pagamento perché la conferma è obbligatoria.",
    ),
    (
        "Rettifica della rata",
        "La rettifica della rata modifica la quota capitale di una rata specifica e ricalcola le rate successive. Serve quando la banca applica un importo diverso da quello previsto.\n\nIndicare il numero della rata e il nuovo valore. Il saldo finale viene riportato a zero e il piano salvato nel database.",
    ),
    (
        "Rettifica degli interessi",
        "La rettifica degli interessi cambia la quota interessi di una rata. La differenza viene assorbita dalla quota capitale per mantenere il totale della rata.\n\nÈ utile per correggere arrotondamenti o variazioni del tasso. Le rate successive vengono ricalcolate sul nuovo saldo residuo.",
    ),
    (
        "Rettifica del saldo",
        "La rettifica del saldo imposta il debito residuo dopo una certa rata, ad esempio dopo un rimborso parziale anticipato. Il piano successivo viene ricostruito su quel saldo.\n\nIndicare numero della rata e nuovo saldo. Il piano mostra la chiusura a zero e il totale interessi aggiornato.",
    ),
    (
        "Estinzione anticipata",
        "Per estinguere un prestito si registra un'operazione di rimborso del saldo residuo nel conto e si porta il piano a zero con una rettifica di saldo.\n\nL'applicazione non calcola penali o commissioni di estinzione: vanno aggiunte all'importo se previste dal contratto. Conservare la documentazione della banca.",
    ),

    // ----------------------------------------------------------- scadenze
    (
        "Scadenze e pagamenti",
        "La pagina Scadenze elenca i pagamenti futuri con data, importo, beneficiario, categoria e ricorrenza. È il promemoria dei movimenti periodici.\n\nUna scadenza non è un'operazione: non modifica il saldo finché non viene registrata. Le scadenze possono essere modificate ed eliminate in qualsiasi momento.",
    ),
    (
        "Creare una scadenza",
        "Premere Nuova scadenza, indicare conto, data, importo, beneficiario, categoria, ricorrenza e memo. Il salvataggio la inserisce nell'elenco ordinato per data.\n\nL'importo segue la convenzione del registro: negativo per un pagamento, positivo per un'entrata. La categoria collega la scadenza al budget quando viene registrata.",
    ),
    (
        "Ricorrenze",
        "Le ricorrenze disponibili sono una volta sola, settimanale, mensile, trimestrale e annuale. La data avanza automaticamente dopo la registrazione.\n\nGli avanzamenti mensili rispettano la fine del mese: il 31 gennaio più un mese diventa l'ultimo giorno di febbraio. Una ricorrenza una volta sola elimina la voce dopo l'uso.",
    ),
    (
        "Registrare una scadenza",
        "Premere Registra accanto alla scadenza. Viene creata un'operazione nel conto con data, importo e categoria della scadenza, poi la data avanza o la voce viene eliminata.\n\nLa conferma evita duplicati da doppio clic. Il registro del conto mostra subito il nuovo movimento e il saldo aggiornato.",
    ),
    (
        "Modificare una scadenza",
        "Selezionare la scadenza e modificarne i campi. La modifica non tocca le operazioni già registrate: vale solo per le registrazioni future.\n\nPer cambiare l'importo di un pagamento già avvenuto occorre modificare l'operazione nel registro. Le due cose sono separate per non riscrivere la storia.",
    ),
    (
        "Scadenze e budget",
        "Le scadenze non entrano nel budget finché non vengono registrate. Per una previsione completa considerare le scadenze del mese insieme alle spese già effettuate.\n\nLa categoria della scadenza determina la voce di budget al momento della registrazione. Una scadenza senza categoria non compare nei totali per categoria.",
    ),

    // ------------------------------------------------------- fatture e IVA
    (
        "Fatture emesse",
        "La pagina Fatture e IVA raccoglie documenti emessi e ricevuti. Una fattura emessa ha tipo Emessa, un numero, una data, un cliente e una o più righe.\n\nI totali di imponibile, IVA e totale sono calcolati dalle righe. Lo stato indica se la fattura è aperta o saldata. La stampa PDF riproduce il documento.\n\nPer stornare in tutto o in parte una fattura si usa «Nota di credito»: il documento ha una numerazione propria, entra nel registro IVA con segno negativo e nel PDF è intestato NOTA DI CREDITO.",
    ),
    (
        "Fatture ricevute",
        "Una fattura ricevuta ha tipo Ricevuta e un fornitore. Serve per il registro IVA acquisti e per il costo sostenuto.\n\nLe righe seguono le stesse regole delle fatture emesse: quantità per prezzo, aliquota IVA e totale. La numerazione è separata da quella delle fatture emesse.",
    ),
    (
        "Rubrica clienti",
        "La scheda Clienti e fornitori contiene ragione sociale, partita IVA, codice fiscale, indirizzo ed email. Il campo fornitore distingue i due ruoli.\n\nUn soggetto può essere usato da più fatture. Eliminandolo le fatture restano ma senza riferimento anagrafico. I dati sono solo locali e non vengono inviati altrove.",
    ),
    (
        "Rubrica fornitori",
        "I fornitori si creano nella stessa rubrica dei clienti attivando la casella Fornitore. Compaiono nell'elenco dei soggetti delle fatture ricevute.\n\nPartita IVA e codice fiscale sono facoltativi ma utili per la stampa. La ricerca nella rubrica è alfabetica e non distingue maiuscole e minuscole.",
    ),
    (
        "Righe di fattura",
        "Ogni riga ha descrizione, quantità, prezzo unitario e aliquota IVA. L'imponibile è quantità per prezzo, arrotondato al centesimo; l'IVA è l'imponibile per l'aliquota.\n\nIl totale della fattura somma le righe. Aggiungere una riga con il pulsante dedicato e rimuoverla con la ✕. Le righe senza descrizione vengono ignorate al salvataggio.",
    ),
    (
        "Aliquote IVA",
        "L'aliquota è espressa in percentuale e può variare per riga. Sono ammesse aliquote da zero a cento; le più comuni sono 22, 10 e 4 per cento.\n\nL'IVA di ogni riga viene arrotondata al centesimo prima della somma. Il registro raggruppa le righe per aliquota nella stampa del documento.",
    ),
    (
        "Numerazione delle fatture",
        "Se il numero viene lasciato vuoto, al salvataggio l'applicazione assegna il progressivo dell'anno nel formato AAAA/NNN, separato per fatture emesse e ricevute.\n\nIl numero può essere modificato a mano per rispettare il registro dei documenti. Numeri duplicati non vengono bloccati: controllare prima di stampare.",
    ),
    (
        "Scadenza e stato di pagamento",
        "La scadenza predefinita è trenta giorni dopo la data della fattura e può essere cambiata. Lo stato pagata si imposta manualmente.\n\nLe fatture aperte alimentano il totale da incassare o pagare nella pagina. La scadenza non genera automaticamente una scadenza o un'operazione di registro.",
    ),
    (
        "Saldare una fattura",
        "Il pulsante con il simbolo dell'euro segna la fattura come saldata o la riapre. Il totale da incassare viene aggiornato subito.\n\nIl pagamento effettivo va registrato nel conto con un'operazione o un trasferimento. Marcare la fattura non crea movimenti bancari: sono due passaggi distinti e complementari.",
    ),
    (
        "Registro IVA vendite",
        "La liquidazione mensile somma l'IVA delle fatture emesse nel mese. Il registro mostra imponibile, IVA e totale per ciascun documento.\n\nSono incluse anche le fatture non ancora saldate, perché l'IVA è dovuta all'emissione. La stampa PDF produce il registro del mese selezionato.",
    ),
    (
        "Registro IVA acquisti",
        "L'IVA delle fatture ricevute nel mese è a credito e si sottrae all'IVA a debito nella liquidazione. Il registro elenca i documenti con imponibile, IVA e totale.\n\nSolo le fatture registrate entrano nel calcolo. Le spese senza fattura non generano credito IVA nell'applicazione.",
    ),
    (
        "Liquidazione IVA mensile",
        "La scheda Registro IVA mostra il mese selezionato con IVA a debito, IVA a credito, credito precedente, saldo e importo da versare.\n\nIl saldo è IVA vendite meno IVA acquisti meno credito precedente. Se il risultato è negativo diventa credito da riportare al mese successivo, senza importo da versare.",
    ),
    (
        "Credito IVA",
        "Il credito residuo viene salvato con il pulsante Chiudi liquidazione e riportato automaticamente al mese successivo. La data di riferimento è il mese visualizzato.\n\nIl credito non viene applicato retroattivamente: chiudere i mesi in ordine cronologico. Il valore è memorizzato nelle impostazioni dell'archivio.",
    ),
    (
        "Stampa fattura PDF",
        "Il pulsante stampante nella riga della fattura genera un PDF con intestazione, dati del soggetto, righe, riepilogo IVA e totale. Il file viene salvato nella posizione scelta.\n\nLa stampa usa caratteri standard e non richiede driver o Internet Explorer. Il PDF può essere aperto con qualsiasi lettore e archiviato come copia del documento.",
    ),

    // ------------------------------------------------- importazione ed export
    (
        "Importare un file .mny",
        "File > Apri file di Money importa un archivio originale leggendo direttamente le pagine MSISAM/Jet 4, senza installare componenti Microsoft.\n\nSe l'archivio è protetto da password (cifratura MSISAM: RC4 con digest MD5 o SHA-1) compare la finestra «Password» originale: la password non viene memorizzata e il file non viene modificato.\n\nL'importazione sostituisce l'intero file personale — conti, categorie, operazioni, titoli, posizioni, budget, fatture, scadenze e prestiti — e al termine mostra un riepilogo con i conteggi importati.",
    ),
    (
        "Importare QIF",
        "Un file QIF di Quicken si importa nel conto selezionato con File > Importa QIF. Sono riconosciute date italiane e americane, importi con virgola o punto, categorie e trasferimenti.\n\nLe categorie sconosciute vengono lasciate vuote e conteggiate nel messaggio finale. L'importazione non crea categorie automaticamente.",
    ),
    (
        "Importare CSV",
        "File > Importa > Foglio di calcolo CSV legge un file esportato da Excel, LibreOffice o da un'altra applicazione. Il separatore può essere il punto e virgola, la virgola o la tabulazione; le intestazioni possono essere in italiano o in inglese.\n\nSenza intestazione si assume l'ordine Data, Descrizione, Importo, Memo. Le date sono accettate come GG/MM/AAAA o AAAA-MM-GG, gli importi con virgola o punto decimale. Le categorie sconosciute non bloccano l'importazione: vengono conteggiate e lasciate vuote, per assegnarle dal registro.",
    ),
    (
        "Esportare QIF",
        "File > Esporta QIF salva le operazioni del conto selezionato, o di tutti i conti, in formato QIF. Il file può essere aperto da Quicken e da altri programmi finanziari.\n\nL'esportazione include date, importi, categorie, memo e trasferimenti. Le frazioni di quota sono mantenute con la precisione disponibile.",
    ),
    (
        "Esportare CSV",
        "L'esportazione CSV produce un file di testo con separatore punto e virgola, intestazione in italiano e importi con virgola decimale.\n\nIl file contiene data, conto, descrizione, categoria, importo, memo, numero e stato di riconciliazione. È apribile con Excel, LibreOffice e qualsiasi editor.",
    ),
    (
        "Importare OFX/QFX",
        "File > Importa > Estratto conto OFX/QFX legge un estratto bancario nei formati OFX 1.x e 2.x. I movimenti già presenti vengono riconciliati, gli altri vengono inseriti.\n\nL'identificativo FITID evita duplicati se lo stesso estratto viene importato più volte. Il risultato indica nuove operazioni, riconciliate e già presenti.",
    ),
    (
        "Esportare un estratto OFX",
        "File > Esporta estratto conto (OFX) scrive le operazioni del conto selezionato in un file OFX 1.02, rileggibile da Money, Quicken e dagli home banking che accettano questo formato.\n\nIl file contiene data, importo, beneficiario, memo, numero assegno e un identificativo stabile per ogni operazione, oltre al saldo del conto. Non sostituisce il backup: è un formato di scambio, non una copia completa dell'archivio.",
    ),
    (
        "Rettificare una posizione",
        "Investimenti > Rettifica corregge quote e costo di carico senza registrare un movimento di denaro. Indicare la variazione delle quote (positiva o negativa) e quella del costo; zero in un campo significa che quel dato non cambia.\n\nLa rettifica non genera plusvalenze e non compare nel registro del conto: serve per allineare il portafoglio a saldi importati o a errori di digitazione. Le quote tolte consumano i lotti più antichi, come una vendita, ma senza incasso.",
    ),
    (
        "Backup dell'archivio",
        "File > Backup crea una copia coerente del database con estensione mbf. La copia può essere salvata su un altro disco o su una chiavetta.\n\nIl backup include conti, operazioni, categorie, budget, titoli, prestiti, fatture e impostazioni. Eseguirlo prima di importazioni, ripristini e modifiche importanti.",
    ),
    (
        "Ripristino di un backup",
        "File > Ripristina backup copia un archivio scelto nel database attivo, dopo aver salvato una copia di sicurezza automatica con estensione before_restore.mbf.\n\nIl ripristino sostituisce tutti i dati correnti. Al termine l'applicazione ricarica conti, operazioni e rendiconti. Verificare i conteggi nella pagina Conti e nella Panoramica.",
    ),
    (
        "Archivio e percorso dati",
        "Il database si trova in %LOCALAPPDATA%\\Money2000Rust\\money.db. La variabile MONEY2000RUST_HOME permette di usare una cartella diversa, utile per più archivi o per le prove.\n\nIl file va copiato solo a programma chiuso oppure tramite la funzione di backup. Non modificare il database con altri programmi mentre Money è aperto.",
    ),

    // ------------------------------------- stampa, sicurezza, riferimenti
    (
        "Stampa PDF",
        "Tutti i documenti si stampano in PDF tramite una finestra di salvataggio. Non serve una stampante fisica né un driver: il file viene generato direttamente dall'applicazione.\n\nSono disponibili rendiconti, fatture e registro IVA. Il PDF usa formato A4, caratteri standard e impaginazione automatica su più pagine.",
    ),
    (
        "Stampare un rendiconto",
        "Nella pagina Rendiconti scegliere la scheda e l'anno, quindi scegliere File > Stampa rendiconto. Viene prodotto un PDF con le voci e i totali visualizzati.\n\nIl nome predefinito contiene l'anno. La stampa non modifica i dati e non richiede di chiudere i dialoghi aperti.",
    ),
    (
        "Sicurezza dei dati",
        "L'archivio non viene inviato in rete e non contiene credenziali bancarie. Chi ha accesso al computer può leggere il database: proteggere la sessione Windows e la cartella dei dati.\n\nPer una copia sicura usare il backup e conservarlo su un supporto separato. Non esistono sincronizzazioni automatiche o servizi cloud attivati dall'applicazione.",
    ),
    (
        "Scorciatoie da tastiera",
        "Ctrl+N apre una nuova operazione, Ctrl+S crea un backup, F1 apre la guida e Esc chiude il dialogo aperto. Nei dialoghi Tab passa al campo successivo e Invio conferma.\n\nNel registro il doppio clic modifica la riga selezionata. I campi importo accettano il punto come separatore delle migliaia e la virgola come separatore decimale.",
    ),
    (
        "Risoluzione dei problemi",
        "Se l'applicazione non si avvia, eseguire --self-check da una console per vedere il riepilogo. Un database danneggiato può essere sostituito da un backup o rigenerato con Ripristina dati originali.\n\nErrori di importazione indicano in genere un formato non riconosciuto: controllare estensione e codifica del file. I messaggi di errore compaiono in un avviso nella parte alta della finestra.",
    ),
    (
        "Domande frequenti",
        "Dove sono salvati i dati? Nel database locale indicato in ? > Informazioni su Microsoft Money. Posso usare più archivi? Sì, impostando cartelle diverse con MONEY2000RUST_HOME. Serve Internet? No.\n\nPosso aprire un file di Money originale? Sì, con File > Apri file di Money. Le quotazioni sono automatiche? No, si inseriscono a mano. Il programma invia statistiche? No.",
    ),
    (
        "Glossario A-M",
        "Archivio: il database con tutti i dati. Categoria: classificazione di un movimento. Conto: contenitore di denaro o debito. FIFO: primo entrato, primo uscito. Imponibile: importo al netto dell'IVA.\n\nLiquidazione: calcolo periodico dell'IVA. Lotto: acquisto di quote con data e costo. Memo: nota libera sull'operazione. Movimento: acquisto, vendita o rettifica di titoli.",
    ),
    (
        "Glossario N-Z",
        "Patrimonio netto: attività meno passività. Plusvalenza: guadagno realizzato vendendo un titolo. Quota: unità di partecipazione a un fondo o azione. Riconciliazione: confronto con l'estratto conto.\n\nScadenza: pagamento pianificato. Trasferimento: spostamento tra conti. Valuta di visualizzazione: moneta usata per i totali. Vendita: cessione di quote con incasso.",
    ),
    (
        "Informazioni tecniche",
        "Microsoft Money 2000 Rust Edition è un'applicazione nativa x64 scritta in Rust. Usa SQLite incorporato per la persistenza ed egui/eframe per l'interfaccia; non dipende da Jet, MSISAM, MDAC, MFC, ActiveX, Internet Explorer o Visual Basic 6.\n\nIl lettore .mny è un parser originale in Rust. I PDF sono generati internamente. Piattaforme supportate: Windows 10 e Windows 11.",
    ),
];

/// Indice di un argomento per titolo esatto.
pub fn index_of(title: &str) -> Option<usize> {
    TOPICS.iter().position(|(t, _)| *t == title)
}

/// Argomento della guida pertinente alla pagina corrente.
///
/// La chiave è quella di `Page::key`; la mappa è esplicita perché la guida
/// originale aveva una pagina per ogni area e il tasto F1 apriva quella.
pub fn topic_for_page(page: &str) -> &'static str {
    match page.to_lowercase().as_str() {
        "accounts" => "Creare un conto",
        "register" => "Registrare la prima operazione",
        "scheduled" => "Scadenze e pagamenti",
        "transactions" => "Registro multi-conto",
        "categories" => "Le categorie",
        "budget" => "Budget mensile",
        "portfolio" => "Il portafoglio titoli",
        "investments" => "Acquistare un titolo",
        "loans" => "Il conto prestito",
        "invoices" => "Fatture emesse",
        "reports" => "Conto economico",
        "tools" => "Valute e cambi",
        "help" => "Guida in linea",
        _ => "La pagina Panoramica",
    }
}

/// Argomento della guida pertinente a una finestra di dialogo.
///
/// Le chiavi sono stabili e non dipendono dalle etichette della finestra, così
/// un cambio di titolo non rompe il collegamento con la guida.
pub fn topic_for_dialog(dialog: &str) -> &'static str {
    match dialog {
        "transaction" => "Campi dell'operazione",
        "split" => "Dividere una spesa",
        "account" => "Modificare un conto",
        "category" => "Creare una categoria",
        "holding" | "security" | "invest" => "Acquistare un titolo",
        "budget" => "Modificare il budget",
        "scheduled" => "Creare una scadenza",
        "reconcile" => "Riconciliazione guidata",
        "loan_setup" | "new_loan" => "Nuovo prestito guidato",
        "loan_adjust" => "Rettifica della rata",
        "quotes" => "Aggiornare le quotazioni",
        "report_print" | "report_setup" => "Stampare un rendiconto",
        "print_preview" | "printer" => "Stampa PDF",
        "party" => "Rubrica clienti",
        "invoice" => "Righe di fattura",
        "favorites" => "Trovare una funzione",
        "new_file" | "options" => "Archivio e percorso dati",
        "password" => "Sicurezza dei dati",
        "cheque_setup" | "print_cheques" => "Assegni",
        "find_replace" => "Ricerca nel registro",
        "advice" => "Il portafoglio titoli",
        "portfolio_columns" | "portfolio_grouping" => "Il portafoglio titoli",
        "online" | "about" => "Informazioni tecniche",
        "import" => "Importare un file .mny",
        _ => "Guida in linea",
    }
}

#[cfg(test)]
mod tests {
    use super::{topic_for_dialog, topic_for_page, TOPICS};
    use std::collections::HashSet;

    #[test]
    fn guida_completa_e_coerente() {
        // 144 argomenti originali + import CSV, export OFX e rettifica.
        assert_eq!(TOPICS.len(), 147, "la guida deve avere 147 argomenti");
        let mut titles = HashSet::new();
        for (title, body) in TOPICS {
            assert!(!title.trim().is_empty(), "titolo vuoto");
            assert!(titles.insert(*title), "titolo duplicato: {title}");
            assert!(
                body.chars().count() >= 200,
                "argomento troppo breve: {title}"
            );
            assert!(!body.contains("TODO"), "segnaposto in {title}");
        }
    }

    #[test]
    fn mappature_contestuali_puntano_ad_argomenti_esistenti() {
        let exists = |title: &str| TOPICS.iter().any(|(t, _)| *t == title);
        for page in [
            "home",
            "accounts",
            "register",
            "scheduled",
            "transactions",
            "categories",
            "budget",
            "portfolio",
            "investments",
            "loans",
            "invoices",
            "reports",
            "tools",
            "help",
        ] {
            let topic = topic_for_page(page);
            assert!(exists(topic), "pagina {page}: argomento assente ({topic})");
        }
        for dialog in [
            "transaction",
            "split",
            "account",
            "reconcile",
            "loan_setup",
            "quotes",
            "invoice",
            "print_preview",
            "password",
            "about",
        ] {
            let topic = topic_for_dialog(dialog);
            assert!(exists(topic), "dialogo {dialog}: argomento assente ({topic})");
        }
    }
}
