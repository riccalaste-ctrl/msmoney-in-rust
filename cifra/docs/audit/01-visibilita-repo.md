# Audit 01 — Visibilità del repository remoto (M0-01)

Data della verifica: 2026-12-02. Fonte: API GitHub del repository
`riccalaste-ctrl/msmoney-in-rust`, interrogata tramite l'integrazione GitHub
dell'account del proprietario. Nessun dato è stato dedotto dai documenti.

## Esito

| Campo | Valore osservato |
|---|---|
| `private` | `true` |
| `visibility` | `private` |
| Fork | 0 |
| Star | 0 |
| Watcher | 0 |
| Creato | 2026-10-29 |
| Push più recente | 2026-11 (106 commit complessivi) |
| Branch predefinito | `main` |

**Conclusione: il repository è privato.** Non è raggiungibile da utenti non
autenticati né indicizzato pubblicamente.

## Cosa esporrebbe se diventasse pubblico

Anche da privato, il contenuto va trattato come materiale di terzi. In caso di
pubblicazione renderebbe visibili:

- `src/translated/`: 153.500 righe derivate dal codice decompilato del prodotto
  storico, con nomi e costanti riconducibili all'originale.
- File `.chm` della guida e template di dialogo originali.
- Asset grafici, stringhe e terminologia del prodotto storico.
- La cronologia Git completa (106 commit), incluse eventuali versioni
  intermedie dei file sopra.

## Proposta

1. **Mantenere il repository privato** fino al completamento del Gate L
   (M5-06). È la misura più efficace e non richiede lavoro sul codice.
2. Prima di qualunque pubblicazione: rimuovere `translated`, `.chm`, template e
   asset dalla *cronologia* (non solo dall'HEAD), quindi riscrivere la storia
   con `git filter-repo` su un clone dedicato. L'operazione è distruttiva:
   richiede un backup e l'approvazione esplicita del proprietario.
3. Non usare il repository come vetrina: per la distribuzione servirà un
   repository separato con solo il codice clean-room (`cifra/`), come previsto
   dall'ADR 0005.

## Limiti della verifica

- La visibilità è stata letta dall'API, non verificata con una richiesta
  anonima da una rete esterna.
- Non è stato possibile verificare l'eventuale presenza di fork privati creati
  da collaboratori: l'API non li espone a questo livello di permessi.
- La cronologia non è stata analizzata file per file: il conteggio dei commit è
  quello restituito dall'API.

## Decisione richiesta

Confermare il mantenimento del repository privato e l'esclusione della
riscrittura della cronologia in questa fase. Nessuna azione distruttiva è stata
eseguita.
