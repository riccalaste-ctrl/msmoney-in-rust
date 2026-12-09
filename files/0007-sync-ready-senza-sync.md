# 0007 — Architettura sync-ready senza implementare il sync
**Stato:** accettato
**Decisione:** UUIDv7, `device_id`, hybrid logical clock, `change_log` append-only con tombstone, payload serializzabile e cifrabile lato client. Nessun trasporto in questa fase.
**Conseguenze:** la scelta futura (cartella cifrata sincronizzata / rete locale / server zero-knowledge) non richiede di riscrivere il motore; costo ora: disciplina su ogni scrittura.
