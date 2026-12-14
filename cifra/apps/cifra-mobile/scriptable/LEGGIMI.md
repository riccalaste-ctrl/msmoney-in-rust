# Widget Cifra per Scriptable (iOS)

Su iPhone i widget si creano con **Scriptable**, non con un'estensione
dell'app. Cifra espone i numeri in sola lettura su `127.0.0.1`: Scriptable li
legge e disegna il widget. Nessun dato esce dal telefono.

## Passi

1. Installa **Scriptable** dall'App Store.
2. Apri Cifra > **Altro** > **Dati per Scriptable**.
3. Scegli un livello di consenso. Consiglio:
   - **Conti e saldi** per il widget Liquidità;
   - **Completo** per il widget Portafoglio.
4. Tocca **Copia** accanto allo script che vuoi e incollalo in Scriptable:
   - `Liquidita.js` — widget piccolo 2×2: totale di tutti i conti e i conti
     scelti;
   - `Portafoglio.js` — widget medio, grande o a schermo intero: valore,
     guadagno, composizione, andamento breve;
   - `Patrimonio.js` — piccolo o medio: liquidità più portafoglio in un numero.
5. In Scriptable: **+** > incolla > dai un nome (per esempio «Cifra
   liquidità»).
6. Home > tieni premuto > **+** > **Scriptable** > scegli lo script e la
   dimensione.

I file in questa cartella hanno `__CIFRA_URL__` e `__CIFRA_TOKEN__` al posto
dei valori. La schermata dell'app li sostituisce quando copia. Se preferisci
usare questi file a mano, sostituisci le due righe con URL e token mostrati
nell'app.

## Livelli di consenso

| Livello | Cosa esce |
| --- | --- |
| Spento (predefinito) | niente, il server non risponde |
| Solo totali | liquidità totale e valore del portafoglio, senza nomi |
| Conti e saldi | totali più nome e saldo dei soli conti scelti |
| Completo | saldi più composizione del portafoglio e serie di 6 settimane |

Non escono mai movimenti, note, categorie, password, chiavi o percorsi.
L'archivio resta cifrato: il server calcola i numeri solo mentre è aperto.

## Sicurezza

- Il server ascolta **solo** su `127.0.0.1`: nessun altro dispositivo della
  rete Wi-Fi lo raggiunge.
- Ogni richiesta deve portare `Authorization: Bearer <token>`. Il token ha 32
  byte casuali e si cambia con **Nuovo token**; gli script vecchi smettono
  subito di leggere.
- Massimo 120 richieste al minuto.
- Il token vale come una password: non incollarlo in chat o siti.

## Limite noto

iOS sospende le app in secondo piano. Il server risponde mentre Cifra è
aperta. Quando non risponde, gli script mostrano l'ultima risposta salvata con
l'ora: nessun numero inventato. Per aggiornare i widget, apri Cifra (tocca il
widget: apre il portafoglio e riallinea i dati).

IOS decide quando eseguire uno script: il minimo richiesto è 15 minuti per la
liquidità e 60 minuti per portafoglio e patrimonio. Può rimandare per
risparmiare batteria. Ogni transazione cambia lo snapshot dell'app subito, ma
il widget iOS lo vede alla prossima esecuzione.

## Se il widget dice «Apri Cifra»

1. Controlla che il livello non sia **Spento**.
2. Apri Cifra e lasciala in primo piano, poi aggiorna il widget.
3. Se hai cambiato token, copia di nuovo lo script: quello vecchio riceve 401.
