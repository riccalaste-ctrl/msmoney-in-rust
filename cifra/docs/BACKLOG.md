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
