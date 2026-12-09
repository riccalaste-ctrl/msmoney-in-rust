# 0005 — Quarantena del codice legacy e processo clean-room
**Stato:** accettato
**Contesto:** 153.408 righe (56%) sono traduzione 1:1 di DLL di terzi; esistono asset originali di terzi. Rischio legale e debito tecnico.
**Decisione:** tutto il legacy in `legacy/`; classificazione A/B/C (M0-03); i moduli B si riscrivono **da specifica** (`DOMAIN.md`) senza consultare il sorgente derivato; CI vieta dipendenze `cifra-* → legacy`. Scrittura `.mny` non migrata; lettura `.mny` dietro feature spenta fino a parere legale.
**Nota:** processo di riduzione del rischio, non un parere legale: la valutazione definitiva spetta a un legale (Gate L).
**Conseguenze:** meno riuso immediato, ma un prodotto distribuibile senza opere derivate.
