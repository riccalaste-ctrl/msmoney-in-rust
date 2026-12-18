# Widget Cifra per Scriptable (iOS)

Su iPhone i widget si creano con **Scriptable**, non con un'estensione
dell'app. Cifra espone i numeri in sola lettura su `127.0.0.1`: Scriptable li
legge e disegna il widget. Nessun dato dell'archivio esce dal telefono.

## Passi

1. Installa **Scriptable** dall'App Store.
2. Apri Cifra > **Altro** > **Dati per Scriptable**.
3. Scegli un livello di consenso. Consiglio:
   - **Conti e saldi** per il widget Liquidità;
   - **Completo** per il widget Portafoglio (serve per composizione e ticker).
4. Scegli fino a quattro **conti preferiti**: valgono per Liquidità e
   Patrimonio. Il totale liquidità somma sempre **tutti** i conti, anche
   quelli non selezionati.
5. Tocca **Copia** accanto allo script che vuoi e incollalo in Scriptable:
   - `Liquidita.js` — 2×2, 2×4 o grande: totale di tutti i conti e conti
     preferiti (nome, saldo e numero di movimenti);
   - `Portafoglio.js` — 2×4, grande o a schermo intero: valore, guadagno,
     composizione con barre, andamento e prezzi in tempo reale da Yahoo Finance;
   - `Patrimonio.js` — piccolo, 2×4 o grande: liquidità più portafoglio in un
     numero, con i conti preferiti.
6. In Scriptable: **+** > incolla > dai un nome (per esempio «Cifra
   liquidità»).
7. Home > tieni premuto > **+** > **Scriptable** > scegli lo script, la
   dimensione e (facoltativo) il parametro.

I file in questa cartella hanno `__CIFRA_URL__` e `__CIFRA_TOKEN__` al posto
dei valori. La schermata dell'app li sostituisce quando copia. Se preferisci
usare questi file a mano, sostituisci le due righe con URL e token mostrati
nell'app.

## Parametro del widget

Tutti e tre gli script leggono `config.widgetParameter`. Esempi:

- `auto` — segue chiaro/scuro di iOS;
- `chiaro`, `scuro`, `vetro` — forza il tema; `vetro` usa sfondi traslucidi;
- `tema=vetro` — forma esplicita;
- `tema=vetro; conti=Conto corrente, Risparmio` — tema e conti scelti per
  Liquidità (separare le opzioni con `;`, i nomi con `,`);
- `conti=Conto corrente` — solo scelta conti, tema automatico.

Senza parametro: tema `auto` e conti preferiti salvati nell'app. Se il
parametro `conti` non trova un nome, il widget lo segnala e mostra gli altri
trovati.

Scriptable non permette di disegnare il vero Liquid Glass di iOS: applica
colori dinamici e sfondi traslucidi; il vetro di sistema resta quello che iOS
mette dietro al widget. La resa va verificata su iPhone.

## Dati esposti dallo snapshot

Il server locale `/scriptable/v1/snapshot` (solo `127.0.0.1`, token Bearer)
espone:

- liquidità totale su tutti i conti (`liquidity.total_minor`, `total_text`);
- elenco conti con saldo, numero di movimenti e flag preferito
  (`liquidity.accounts`, `liquidity.preferred`) ai livelli che mostrano i conti;
- portafoglio: valore, costo, guadagno, composizione con ticker e quantità per
  ogni posizione (`portfolio.holdings`), serie di 6 settimane
  (`portfolio.series`);
- data e ora dell'ultimo aggiornamento (`generated_at`, UTC RFC 3339: gli
  script la mostrano nell'ora locale).

## Livelli di consenso

| Livello | Cosa esce |
| --- | --- |
| Spento (predefinito) | niente, il server non risponde |
| Solo totali | liquidità totale e valore del portafoglio, senza nomi |
| Conti e saldi | totali più elenco conti (nome, saldo, numero movimenti, preferiti) |
| Completo | saldi più posizioni con ticker/quantità e serie di 6 settimane |

Non escono mai movimenti, note, categorie, password, chiavi o percorsi.
L'archivio resta cifrato: il server calcola i numeri solo mentre è aperto.
Token, livelli e endpoint restano quelli già usati dagli script esistenti.

## Prezzi Yahoo Finance

`Portafoglio.js` chiede i prezzi correnti direttamente a Yahoo Finance
(`query1.finance.yahoo.com`), solo per i titoli con ticker. Esce **solo il
ticker**: quantità, saldi e valori restano sul telefono. Serve la connessione
a Internet.

Se Yahoo non risponde o un ticker non è noto, lo script usa l'ultima
quotazione salvata nella cache locale di Scriptable e, se manca anche quella,
il valore dell'archivio Cifra. Il piè di pagina dice la fonte: `Yahoo HH:MM`,
`Cache Yahoo`, `Yahoo assente` o `Archivio`. Per titoli in valuta diversa dalla
valuta base del portafoglio resta il valore dell'archivio (nessun cambio
inventato).

## Cache e limite noto

iOS sospende le app in secondo piano. Il server risponde mentre Cifra è
aperta. Quando non risponde, gli script mostrano l'ultima risposta salvata con
l'ora: nessun numero inventato. Per aggiornare i widget, apri Cifra (tocca il
widget: apre il portafoglio e riallinea i dati).

iOS decide quando eseguire uno script: il minimo tipico è 15 minuti. Può
rimandare per risparmiare batteria. Ogni transazione cambia subito lo snapshot
dell'app, ma il widget iOS lo vede alla prossima esecuzione.

## Sicurezza

- Il server ascolta **solo** su `127.0.0.1`: nessun altro dispositivo della
  rete Wi-Fi lo raggiunge.
- Ogni richiesta deve portare `Authorization: Bearer <token>`. Il token ha 32
  byte casuali e si cambia con **Nuovo token**; gli script vecchi smettono
  subito di leggere.
- Massimo 120 richieste al minuto.
- Il token vale come una password: non incollarlo in chat o siti.

## Se il widget dice «Apri Cifra»

1. Controlla che il livello non sia **Spento**.
2. Apri Cifra e lasciala in primo piano, poi aggiorna il widget.
3. Se hai cambiato token, copia di nuovo lo script: quello vecchio riceve 401.
