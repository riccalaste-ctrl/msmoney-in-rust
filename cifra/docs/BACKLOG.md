# Backlog

Idee fuori ambito rispetto al task corrente. Restano qui finché non vengono promosse in `ROADMAP.md`.

## UI e navigazione

- [x] **Gerarchia di navigazione in stile Microsoft Money.** Chiusa il 2026-12-03 in M1-05a.
  - Il menu superiore mostra solo le cinque **divisioni principali**: Quotidiano, Portafoglio, Patrimonio, Decisioni, Sistema.
  - La sidebar mostra solo le sezioni interne alla divisione attiva; nessuna etichetta è ripetuta tra i due livelli.
  - Portafoglio e Patrimonio hanno viste interne proprie: Portafoglio → Posizioni/Allocazione, Patrimonio → Sintesi/Voci patrimoniali.
  - Sotto 1024 px la navigazione interna resta raggiungibile con una barra compatta orizzontale; la divisione si sceglie dal selettore in testata.

- [x] **Leggibilità dei rami finali del Sankey.** Chiusa il 2026-12-03 in M2-03.
  - Le categorie sono raggruppate sotto il gruppo di spesa che le finanzia, così i flussi non si intervallano e non si sovrappongono nell'ultima colonna.
  - Risparmio separato in cima e etichette con alone per restare leggibili sopra i flussi.

## Investimenti

- [ ] **Applicazione fiscale delle permute cripto e simulatore "se permuto oggi".** M3-09 registra la permuta e la plusvalenza/minusvalenza, ma non applica aliquote: `crypto_rate` è un seed non verificato e M3-06 è bloccata dalle conferme del commercialista. Promuovere quando M3-06 avrà una regola verificata.
- [ ] **Ritenuta e netto del reddito passivo.** M3-10 mostra solo importi lordi e non applica ritenute: aliquote e categorie dipendono dalle regole fiscali verificate di M3-06 (bloccata dalle conferme del commercialista). Promuovere quando M3-06 sarà sbloccata; nessun tasso è stato inventato.
- [ ] **Aggiornamento automatico dell'indice prezzi.** M4-01 persiste le osservazioni CPI e ne include una serie demo, ma non chiama provider esterni: l'import da una fonte ufficiale (Eurostat/ISTAT) richiede una scelta di provider e consenso rete, fuori dal perimetro di M4-01. Finché non esiste, la UI dichiara i valori reali non disponibili in assenza di osservazioni.
- [ ] **Editor della classificazione di strumenti e quote look-through.** M4-02 legge classe, area e settore dall'anagrafica e le quote di composizione da `security_exposure`, popolate da seed o import; non c'è una schermata per modificarle. Servirebbe un editor con validazione della somma per dimensione e provenienza della composizione. Promuovere quando il master richiederà la gestione manuale dei metadati.
- [ ] **Benchmark total return e ribilanciamento dell'indice.** M3-08 importa una serie di prezzi e replica l'indice con gli stessi acquisti/vendite del portafoglio; dividendi e cedole dell'indice non sono reinvestiti e non c'è ribilanciamento. Servirebbe una serie total return o i proventi dell'indice; promuovere solo se il master lo richiederà.
- [ ] **Split e trasferimenti parziali su lotti già scaricati.** M3-01 limita split e trasferimento ai lotti senza scarichi e trasferisce l'intera posizione. Per superare il limite serve una storia delle quantità per lotto e data (o snapshot dei lotti a ogni scarico), così il rapporto e la quantità parziale non riscrivono il passato. Promuovere solo se il master richiederà trasferimenti parziali.
