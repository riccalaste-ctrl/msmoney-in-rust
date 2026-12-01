# Parità pixel: stato finale misurato

Data della misura: **16/11/2026**.

Comandi eseguiti, senza numeri copiati a mano:

```text
cargo build --bin shell_native
python tools/parity_current.py
cargo test --lib
cargo run --bin calcoli_prove
python tools/calculation_ledger.py --check
```

Artefatti:

- report: `screenshots/runs/current/parity.json`
- catture: `screenshots/shell/current/p_*.png`
- mappe diff: `screenshots/runs/current/*-diff.png`
- archivio: `.parity/reference_aggiornato.mny`
  (`sha256 370e22840704db6d…`, identica a `.parity/reference.mny`)
- database di verifica: `target-gnu/parity_current_home/reference_aggiornato.db`

## Risultato

**22 pagine catturate: 11 esatte, 11 con residuo.** In tutto 33.412 pixel
diversi su 21.692.000 (0,154%). `CAP_EXIT=1` è atteso finché una pagina non è
a zero pixel; non è un errore della cattura.

Pagine esatte (0 px): `home`, `conti`, `pagamenti`,
`rendiconti_disponibilita`, `rendiconti_impegni`, `rendiconti_mensili`,
`rendiconti_preferiti`, `rendiconto_patrimonio`, `rendiconto_saldo`,
`rendiconto_scadenzario`, `pianificazione`.

| Pagina | Pixel diversi | Nuclei scuri non combaciati a 1 px | Residuo |
|---|---:|---:|---|
| registro | 4.635 | 592 | glifi dei controlli nativi (footer e casella) e frangia ClearType |
| investimenti | 5.876 | 263 | spessore del nucleo del titolo «Consigli di Money» |
| investimenti_portafoglio | 1.645 | 0 | solo rasterizzazione |
| investimenti_conti | 429 | 1 | solo rasterizzazione |
| rendiconti | 235 | 0 | solo rasterizzazione |
| rendiconti_investimenti | 171 | 0 | solo rasterizzazione |
| rendiconti_imposte | 276 | 0 | solo rasterizzazione |
| rendiconto_destinazioni | 636 | 0 | solo rasterizzazione |
| rendiconto_categorie | 281 | 0 | solo rasterizzazione |
| rendiconto_investimenti | 64 | 0 | solo rasterizzazione |
| fatturazione | 19.164 | 0 | solo rasterizzazione del testo |

La metrica dei nuclei usa la maschera `max(rgb) < 120` su originale e replica,
con tolleranza di dilatazione di 1 px. Nelle nove pagine con 0 o 1 pixel non
combaciato nessun bordo, filetto, icona, torta o numero è spostato: cambiano
soltanto le sfumature ClearType. Su `fatturazione`, per esempio, 8.102 dei
19.164 pixel differiscono di **una sola unità per canale**; i riquadri
d'inchiostro delle intestazioni e dei collegamenti coincidono.

Restano due residui di **spessore del glifo**, non di layout:

- `investimenti`: il titolo ha la stessa larghezza d'inchiostro
  (x 893..1067); l'originale occupa y 124..144, la replica y 124..143 per il
  descender di un pixel. Il nucleo GDI della replica è inoltre più pieno di
  quello prodotto dal percorso HTML/GDI+ dell'originale (816 contro 621 pixel
  scuri); 263 pixel non rientrano nella tolleranza di 1 px.
- `registro`: gli importi, il saldo e le colonne sono allineati (deposito
  corretto a x 1096, saldo negativo in rosso come nell'originale); i 592 pixel
  residui sono il nucleo dei caratteri dei controlli nativi del footer e
  dell'etichetta della casella, più la frangia del testo della griglia.

Per portare queste due pagine a zero servirebbe sostituire il rasterizzatore
GDI con lo stesso percorso dell'originale: non c'è una coordinata o una
dimensione da correggere. Il gate stretto resta quindi **11/22 esatte** e la
replica non va dichiarata identica al pixel.

### Seconda diagnosi del raster (16/11/2026)

La cattura fresca dell'originale installato è stata ripetuta su `rendiconti` e
`fatturazione`: è **byte per byte identica** ai PNG di riferimento (0 px,
stesso SHA-256). L'ambiente di cattura, quindi, non è cambiato e il residuo
non nasce dall'harness.

Sui pixel in dissenso la geometria coincide: stesse colonne di inchiostro,
stesso numero di pixel di nucleo e di frangia, stesse advance. Cambia solo il
colore della sfumatura: per esempio sul footer dei rendiconti il riferimento
ha `(58,58,144)` dove la replica ha `(57,57,143)`, e su Fatturazione i nuclei
sono `(52,52,138)` contro `(58,57,140)`. È una differenza di **gamma/coverage
ClearType**, non di posizione, font o spessore.

Sonde eseguite, tutte reversibili e senza effetto sul gate:

- `lfOutPrecision` da 0 a 8: nessuna variazione;
- `SetICMMode(ICM_OFF)` e `TextOut` opaco: nessuna variazione;
- `DrawTextW` al posto di `TextOutW`: stesse frange, solo il bordo del clip
  cambia (19.213 px invece di 19.164 su Fatturazione);
- GDI+ `ClearTypeGridFit` con contrasto 0–6, anche carattere per carattere per
  conservare le advance GDI: i colori si avvicinano al riferimento solo a
  contrasto 1, ma il pattern ClearType resta di 4 colonne invece di 3 e le
  posizioni non coincidono;
- cattura diretta dal DC dello schermo e con `PrintWindow` full-content: il
testo resta identico alla cattura `PW_CLIENTONLY`, che è la stessa usata da
`golden.py` per il riferimento;
- prova DirectWrite tramite rendering Chromium della stessa stringa Tahoma
  11 px: frange molto più sature del riferimento, quindi neppure il percorso
  DirectWrite/MSHTML è riproducibile con le API disponibili.

Nessuna di queste strade porta una pagina a zero. Il residuo è confinato al
rasterizzatore interno del controllo HTML/rendiconto dell'originale, che non è
GDI, GDI+ né il DirectWrite del browser installato; non esiste una modifica di
tema o di harness che lo riduca senza alterare le pagine già esatte.

## Finestre di dialogo

Le 14 firme certificate sono state ricatturate su due archivi, quello del
riferimento per ciascun dialogo (`assets/sample.mny` e
`screenshots/loan_fixture.mny`), con `MONEY_TODAY=2026-11-08` come il giorno
della cattura originale. Tutte hanno **L1 e L2 esatti**; una sola è a 0 px
(`mnyagent:130`). Il residuo L3 è **121.732 px su 1.947.106** (6,25%) e
riguarda la resa dei dialoghi, non i valori: rasterizzazione del testo,
spaziatura dei controlli disegnati a mano, icone della barra di importazione
e geometria dei radio. Il wizard prestito copre i passi
12324/12345/12346/12347/12348 con 4.087/7.414/7.325/5.273/4.008 pixel
diversi.

Correzioni di contenuto e calcolo fatte in questa passata:

- import `.mny`: una rata prestito è composta da capitale, pagamento e
  interessi; ora nel conto prestito entra **solo la quota capitale**. Prima
  il pagamento veniva contato due volte e il saldo 12289 mostrava
  `6.508.037,42` invece di `8.348.374,88`;
- 12289: saldo e data ora coincidono con l'originale (`8.348.374,88`,
  `08/11/2026`);
- 12346: la data di efficacia coincide (`08/11/2026`);
- 12042: il corpo è quello di «Nuova password», non quello della rimozione;
- 12454: la prima casella resta non spuntata, come nel riferimento.

## Funzioni, calcoli e grafici

- Archivio: 1.063 operazioni; saldi dei conti 64.928 + 32.894 + 2.308 =
  **100.130 centesimi**; saldo odierno e saldo finale del registro **649,28 €**.
- Le prove esistenti verificano la torta con 5,80 / 250,00 / 26,50 / 20,00 e il
  totale categorie «-80,08».
- `calcoli_prove`: **18 prove coerenti, 0 discordanti**.
- `calculation_ledger.py --check`: **cancello verde**, 31 calcoli, 18
  provati+collegati, 0 solo funzione, 13 non dimostrati (stato atteso nel
  registro, non un fallimento).
- La barra «Mostra moduli operazione» del registro apre davvero «Assegni…» e
  «Stampa assegni…»; la barra non compare nella cattura iniziale, che ferma la
  casella spuntata ma i moduli chiusi, come il riferimento.

## Verifiche

```text
cargo build --bin shell_native                    EXIT 0
python tools/parity_current.py                    EXIT 1 (11 pagine diverse)
cargo test --lib                                  846 passati, 0 falliti, 1 ignorato
cargo run --bin calcoli_prove                      EXIT 0
python tools/calculation_ledger.py --check         EXIT 0, cancello verde
```

Nessun commit, push, PR o merge è stato eseguito. Nessuna modifica distruttiva
ai dati: il database di verifica è stato ricostruito dall'archivio certificato.
