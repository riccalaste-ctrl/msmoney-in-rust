# 0004 — Partita doppia interna con interfaccia a registro semplice
**Stato:** accettato
**Decisione:** ogni operazione è una `journal_entry` bilanciata per valuta; l'utente vede il registro "da/a, importo, categoria". Cambi tramite conti di conversione. Differenze di arrotondamento in conto tecnico con soglia.
**Conseguenze:** rendiconti, patrimonio e Sankey derivano dagli stessi posting e quadrano al centesimo; l'import deve produrre scritture complete; più rigore ma niente "stati incoerenti".
