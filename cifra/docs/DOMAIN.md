# DOMAIN.md — Glossario, formule ed esempi verificabili

Scopo: è il **riferimento di comportamento** per il codice nuovo (clean-room). I valori numerici sono stati ricalcolati con uno script indipendente (Python/SciPy). Ogni esempio diventa un **golden test**.
Tolleranze: importi esatti al centesimo; percentuali ±0,01 punti; XIRR ±1e-6.

> Avvertenza fiscale: le regole italiane qui riportate sono **seed di esempio**. Vanno verificate su fonte ufficiale e dal commercialista, datate e messe in `rules/IT/AAAA.toml`. Il software produce stime di supporto, non consulenza né dichiarazioni.

## 1. Glossario (termini UI proprietari)
| Termine | Significato |
|---|---|
| **Scrittura** | Operazione contabile bilanciata (`journal_entry`). |
| **Movimento** | Vista semplificata di una scrittura nel registro. |
| **Conto** | Contenitore di valore (attivo, passivo, entrata, uscita, patrimonio netto). |
| **Posizione** | Quantità di uno strumento posseduta in un conto titoli. |
| **Lotto** | Acquisto distinto con data, quantità e costo unitario. |
| **Patrimonio netto** | Attività − passività, alla data scelta. |
| **Area finanziaria** | Macro-sezione dell'app (sostituisce ogni terminologia storica). |
| **Periodo** | Intervallo `[inizio, fine]` inclusivo, con valuta di riferimento. |

## 2. Denaro, valute, arrotondamenti
- `Money = (amount_minor: i64, currency)`. Operazioni tra valute diverse **vietate** senza cambio esplicito.
- Prezzi, quantità e tassi sono `Decimal`. Si arrotonda **solo** all'ultimo passaggio, con `RoundingPolicy` (default half-even sul totale; mai sugli intermedi).
- Conversione: `importo_base = importo × tasso(data)`; i tassi storici hanno fonte e data. L'effetto cambio nei rendimenti è scomposto (§6).

## 3. Partita doppia
**Invariante:** per ogni scrittura e per ogni valuta, Σ importi = 0.
Esempio: stipendio 2.000,00 € accreditato sul conto corrente
- Dare `Attività:Conto corrente` +200.000 (centesimi) · Avere `Entrate:Stipendio` −200.000 → somma 0.
Rendiconti e Sankey sono somme di posting: devono quadrare con il saldo dei conti al centesimo (test di coerenza globale).

## 4. Rendimento
**TWR (time-weighted):** concatena i rendimenti dei sotto-periodi tra un flusso e l'altro: `TWR = Π(1 + r_i) − 1`, con `r_i = V_fine,i / (V_inizio,i + flusso_inizio,i) − 1`. Misura la bravura della scelta degli investimenti, indipendente dai versamenti.

**XIRR (money-weighted):** tasso annuo `r` tale che `Σ flusso_k / (1+r)^((d_k − d_0)/365) = 0`. Misura il risultato **per l'investitore**, che dipende da quando versa e preleva. Convenzione: giorni effettivi/365; segno: versamenti negativi, prelievi e valore finale positivi. Solver: Brent con bracket `[−0,99; 10]`; errore esplicito se nessuna radice.

### Golden 4.1 — XIRR semplice
Flussi: 01/01/2025 −1.000; 01/01/2026 +1.100 → **XIRR = 10,00 %**.

### Golden 4.2 — XIRR con versamento
Flussi: 01/01/2025 −1.000; 01/01/2026 −1.000; 01/01/2027 +2.310 → **XIRR = 10,00 %**. (TWR sui due anni = 1,10 × 1,10 − 1 = **21,00 %**.)

### Golden 4.3 — TWR ≠ XIRR
Parti con 1.000; anno 1: +20 % → 1.200; versi 1.000 → 2.200; anno 2: −10 % → 1.980.
- **TWR = 1,20 × 0,90 − 1 = +8,00 %**
- Flussi XIRR: 01/01/2025 −1.000; 01/01/2026 −1.000; 01/01/2027 +1.980 → **XIRR = −0,668 %** (−0,6682 %).
Lezione da mostrare in UI: il gestore ha reso +8 %, ma l'investitore, avendo versato prima di un calo, ha perso un po'.

### Altri indicatori
- **Modified Dietz** (stima rapida): `(V_fine − V_inizio − F) / (V_inizio + Σ w_k·F_k)`, `w_k = (T − t_k)/T`.
- **Rendimento reale:** `valore_reale = valore_nominale / (CPI_t / CPI_0)`. Esempio: 110 con CPI da 100 a 105 → **104,76**.
- **Yield on cost** = proventi annui / costo di acquisto. Esempio: 300 € / 10.000 € = **3,00 %**.
- **Costo TER annuo** = valore × TER. Esempio: 50.000 € × 0,20 % = **100,00 €**.

## 5. Lotti e plus/minusvalenze
Metodi: **FIFO, LIFO, costo medio ponderato, lotto specifico**. Il metodo "fiscale" dipende da strumento e regime (amministrato/dichiarativo): **parametro di `rules/`, da confermare col commercialista**, non scelta del codice.

### Golden 5.1
Acquisti: 10 @ 100 (10/01/2025); 10 @ 120 (10/06/2025). Vendita: 15 @ 130 (10/01/2026). Ricavo = 1.950.
| Metodo | Costo | Plusvalenza |
|---|---:|---:|
| FIFO | 10×100 + 5×120 = 1.600 | **350** |
| LIFO | 10×120 + 5×100 = 1.700 | **250** |
| Costo medio (110) | 15×110 = 1.650 | **300** |
Imposta sostitutiva di esempio al 26 % su 350 = **91,00 €**.
Il simulatore "se vendo oggi, quanto pago" usa lo stesso motore con prezzo di mercato corrente e mostra imposta stimata, minusvalenze compensabili e netto.

### 5.2 Conversione e dati mostrati (INV-3)
Costo e valore dei lotti aperti sono convertiti nella valuta base **alla data di valutazione**; il realizzato è convertito **al giorno dello scarico**. Esempio (dato demo): 10 quote acquistate a 50,00 € e scaricate a 60,00 € → ricavo 600,00, costo 500,00, realizzato **100,00 €**. Il metodo mostrato è quello registrato sullo scarico (FIFO, LIFO, costo medio, lotto specifico); la scelta del metodo fiscale resta un parametro di `rules/` (ADR 0006) e non è applicata dalla pagina.

### Minusvalenze
Registro per anno e per categoria di reddito; riporto e scadenza secondo regola dell'anno (seed: riportabili per i quattro anni successivi, **da verificare**); compensazione solo tra categorie compatibili. Mostra residuo disponibile e anno di scadenza.

## 6. Attribuzione della performance
Identità da rispettare (test): `ΔValore = Versamenti netti + Effetto prezzo + Proventi + Effetto cambio − Costi − Imposte`.
Effetto cambio: variazione del tasso applicata al valore in valuta estera, separata dall'effetto prezzo locale. Benchmark: confronto con indice scelto dall'utente (dati importati), stesso periodo e stessi flussi (benchmark replicato con i versamenti dell'utente).

**Convenzione applicata da INV-4.** L'effetto cambio è calcolato sulle posizioni aperte a inizio periodo in valuta estera: quantità iniziale × prezzo iniziale × (cambio a fine − cambio a inizio), convertito in valuta base. L'effetto prezzo è il resto della variazione: `prezzo = (valore finale − valore iniziale) − versamenti netti − proventi − effetto cambio + costi + imposte`; non è un secondo calcolo indipendente, quindi il residuo dell'identità è zero per costruzione. Imposte e ritenute non sono calcolate e restano a zero, dichiarate in pagina. I flussi esterni, i proventi e le commissioni sono quelli di `period_performance`.

**Golden 6.1.** Posizione iniziale 100 USD, cambio 0,90 EUR/USD → 90,00 €. A fine periodo stesso prezzo e cambio 0,95: valore 95,00 €. Effetto cambio = 100 × (0,95 − 0,90) = **5,00 €**; effetto prezzo = (95,00 − 90,00) − 5,00 = **0,00 €**; residuo **0,00 €**.

## 7. Asset allocation e concentrazione
- Pesi `w_i = valore_i / totale`; viste per classe, area geografica, valuta, settore, strumento.
- **HHI** = Σ w_i²; **N effettivo** = 1/HHI. Esempio pesi 50/30/20 % → HHI = **0,38**, N effettivo = **2,63**.
- Look-through ETF solo con dati di composizione disponibili; altrimenti dichiararlo.

**Convenzione applicata da INV-5.** I pesi sono `valore_i / valore totale` alla data. Classe, area e settore usano le quote look-through dichiarate; la quota non coperta da composizione è attribuita al dato diretto dello strumento e, se manca, a «Non classificato» con il dettaglio nei dati mancanti. La valuta è quella dello strumento. L'emittente è quello dello strumento (società di gestione per un fondo, debitore per un'obbligazione), non gli emittenti delle partecipazioni. HHI e numero effettivo sono calcolati sulle posizioni, non sulle classi.

**Golden 7.1.** Posizioni 16.821,00 € (63,06 %) e 9.855,00 € (36,94 %) su 26.676,00 €: HHI = 0,6306² + 0,3694² = **0,5341**; numero effettivo = 1/0,5341 = **1,8723**.

## 8. Rischio
- **Volatilità annua** = dev. standard dei rendimenti periodici × √(periodi/anno) (252 giornalieri, 52 settimanali, 12 mensili).
- **Max drawdown** = min su t di `(V_t − picco_t)/picco_t`. Esempio serie 100, 120, 90, 110 → **−25,00 %**.
- **Sharpe** = (rendimento medio − tasso privo di rischio)/volatilità, annualizzati. Mostrare sempre l'intervallo e il tasso usato.
- **Correlazioni** (Pearson) su rendimenti allineati per data. **Stress test storici** (2008, 2020, 2022): applicare shock di classe di attivo a una tabella di scenari versionata, mostrando il risultato come *scenario*, non previsione.

**Convenzione applicata da INV-6.** La pagina non calcola statistiche nel front-end: riceve dal motore `market_risk` i valori già misurati e li formatta soltanto. Finestra: gli ultimi **36 mesi** che terminano al mese di `as_of`; ogni mese usa il TWR di `period_performance` sul perimetro titoli, quindi i versamenti non entrano nei rendimenti. Volatilità annua = deviazione standard campionaria dei rendimenti mensili × √12. Rendimento medio annuo = media mensile × 12. Sharpe = rendimento medio annuo / volatilità, con **tasso privo di rischio 0 dichiarato** in pagina. Max drawdown = peggior calo della curva composta dei rendimenti mensili. VaR 95% = quinto percentile storico dei rendimenti mensili; CVaR 95% = media dei rendimenti non migliori del VaR (entrambi negativi o zero). Stress = peggior mese e peggior trimestre applicati al **valore attuale** del portafoglio, mostrati come scenario storico, non come previsione. Servono almeno **6 mesi** con rendimento: sotto quella soglia le misure restano assenti, il motivo è nei dati mancanti e la pagina non stima. La concentrazione riusa le quote di §7 (emittente, settore, valuta) e segnala la dimensione con una quota oltre il **25 %**; HHI e numero effettivo restano quelli delle posizioni.

**Golden 8.1.** Rendimenti mensili 2,00 %, 4,00 %, −3,00 %: media = 1,00 %; scarti 1,00 %, 3,00 %, −4,00 %; varianza campionaria = (0,0001 + 0,0009 + 0,0016) / 2 = 0,0013; deviazione standard = 3,6056 %; **volatilità annua = 3,6056 % × √12 = 12,49 %**; rendimento medio annuo = **12,00 %**; **Sharpe = 12,00 / 12,49 = 0,96**. Curva composta 1,0200 → 1,0608 → 1,0290: picco 1,0608, **max drawdown = 1,0290 / 1,0608 − 1 = −2,998 %**. Su un valore di 100.000 € lo stress del mese peggiore (−3,00 %) vale **−3.000,00 €**.

## 9. Ribilanciamento (calcolo, non raccomandazione)
Dati: pesi target scelti dall'utente. Output: scostamento per classe e **"dove destinare i prossimi X €"** (solo versamenti, senza vendere) o "ribilanciamento completo".

### Golden 9.1
Target 60/40; portafoglio 70.000 azioni / 30.000 obbligazioni (tot 100.000); versamento 10.000.
Nuovo totale 110.000 → target azioni 66.000 (già a 70.000: sovrappeso), obbligazioni 44.000 (servirebbero +14.000).
Solo versamenti: tutti i 10.000 vanno alle obbligazioni → pesi finali **63,64 % / 36,36 %**.
Algoritmo: riempimento progressivo dei sottopesi (water-filling), nessuna vendita; arrotondamento ai lotti minimi/quote intere configurabile.

**Scostamento (drift).** Per classe, sul totale attuale (prima del versamento):
`scostamento = valore attuale − target sul totale attuale`; in punti percentuali:
`peso attuale − peso target`. Una riga è evidenziata quando lo scostamento assoluto
raggiunge **5 punti percentuali** (soglia di evidenziazione, non giudizio).

**Ribilanciamento completo.** Target arrotondati al centesimo sul totale attuale;
l'eventuale residuo di arrotondamento (pochi centesimi) va alla classe col target
maggiore. Per classe: `da comprare = max(target − attuale, 0)`,
`da vendere = max(attuale − target, 0)`; la somma degli acquisti è uguale alla
somma delle vendite al centesimo. È un calcolo di scostamento, non un ordine:
non dice cosa comprare o vendere.

### Golden 9.2
Stesso portafoglio del golden 9.1 (70.000 azioni / 30.000 obbligazioni, target 60/40).
- Azioni: target sul totale attuale **60.000,00 €**; scostamento **+10.000,00 €** (**+10,00 punti**); ribilanciamento completo: **vendere 10.000,00 €**.
- Obbligazioni: target sul totale attuale **40.000,00 €**; scostamento **−10.000,00 €** (**−10,00 punti**); ribilanciamento completo: **comprare 10.000,00 €**.
- Somma acquisti (10.000,00 €) = somma vendite (10.000,00 €). Entrambe le righe sono oltre la soglia di 5 punti.

## 10. Pianificazione
- **Tasso di risparmio** = (entrate − uscite)/entrate. Esempio 3.000 e 2.400 → **20,00 %**.
- **Fondo di emergenza (mesi)** = liquidità / spesa mensile essenziale media (ultimi 12 mesi, categorie marcate "essenziali").
- **Numero FIRE** = spesa annua / tasso di prelievo. Esempio 30.000 / 4 % = **750.000**. Il tasso è parametro dell'utente; mostrare sensibilità (3 %, 3,5 %, 4 %).
- **Monte Carlo:** generatore `ChaCha8` con **seme esplicito** (riproducibile); parametri: rendimento atteso, volatilità, inflazione, contributi, prelievi, orizzonte; output: percentili 10/50/90, probabilità di successo con intervallo. Test: stessa semente ⇒ stesso risultato; proprietà statistiche entro tolleranza. Etichetta fissa: "Scenario simulato, non previsione". Gli eventi della linea della vita (§10.4) alimentano il Monte Carlo tramite il vettore degli aggiustamenti annui: in accumulo modificano il versamento, in fase FIRE il bisogno. Gli scenari «e se…» (§10.5) alimentano il Monte Carlo allo stesso modo, con due corse appaiate sullo stesso seme (con/senza scenario): cambiano solo inflazione e aggiustamenti.
- **Obiettivi** (casa, pensione, studi): importo, data, risorse assegnate, gap, contributo mensile necessario.

### Golden 10.2 — Decumulo e pensione (piano di prelievo deterministico, PIA-6)

Per ogni anno `t = 1..N`, con `B_t` capitale a inizio anno (somma dei comparti liquidità, investimenti, previdenza), `S_0` spesa annua desiderata (anno 1, euro di oggi), `i` inflazione, `r` rendimento netto atteso, ordine fisso delle operazioni: prima il rendimento, poi il prelievo.

1. Spesa obiettivo: `S_t = S_0 · (1+i)^(t−1)`, half-even al centesimo.
2. Soglie di guardia (una sola valutazione per anno, su `w_t = S_t / B_t`): se `w_t > soglia alta` la spesa effettiva è `S_t · (1 − taglio)`; se `w_t < soglia bassa` è `S_t · (1 + aumento)`; altrimenti è `S_t`. Con `B_t = 0` nessuna soglia scatta.
3. Pensione: se `t ≥ anno di inizio`, `P_t = pensione mensile · 12 · (1+i)^(t−1)`, half-even al centesimo; altrimenti `P_t = 0`. Nessuna tassazione in v1.
4. Bisogno: `bisogno_t = max(0, S_eff,t − P_t)`.
5. Rendimento per comparto: `saldo · r`, half-even al centesimo; il capitale dopo il rendimento è `B'_t`.
6. Prelievo: `W_t = min(bisogno_t, B'_t)`, preso dai comparti cresciuti nell'ordine scelto; scoperto `= bisogno_t − W_t`.
7. Capitale fine anno: `E_t = B'_t − W_t`. Se `E_t = 0` e scoperto `> 0`, `t` è l'anno di esaurimento; gli anni successivi restano nel piano con capitale zero e scoperto pari al bisogno.

Esempio verificato (Python, Decimal): capitale 300.000 € (liquidità 30.000 / investimenti 240.000 / previdenza 30.000), spesa 24.000 €, rendimento 4 %, inflazione 2 %, pensione 1.500 €/mese da anno 6, orizzonte 30 anni, soglie 3 % / 6 %, taglio/aumento 10 %. Anno 1: tasso di prelievo 8,00 % (soglia alta), spesa effettiva **21.600,00 €**, capitale fine **290.400,00 €**. Anno 6: pensione **19.873,45 €** (18.000 · 1,02⁵), bisogno 3.974,70 €, capitale fine 249.180,03 €. Anno 30: capitale finale **445.163,88 €**, nessun esaurimento. Totali: spesa effettiva 876.270,49 €, pensione 636.552,70 €, prelievo 239.717,79 € (medio 7.990,59 €/anno). Con tasso di rendita fornito dall'utente 5 %: rendita annua fissa **15.000,00 €**, capitale convertito 0 €. Etichetta fissa: "Scenario simulato, non previsione".

### Golden 10.3 — Mutui e debiti: simulatore (confronto fra scenari, PIA-7)

Il simulatore confronta scenari sullo stesso debito e sulla stessa data, senza ricalcolare l'ammortamento: dispone gli esiti di §10.1 (`amortize`, `plan_with_fixed_payment`) e §18 (`debt_position`). Siano `R` il residuo a `as_of`, `M` le rate che restano, `p` la rata attuale, `I_rest` gli interessi che restano. Il totale ancora da pagare di uno scenario è `R + interessi residui + costi` (per l'estinzione totale: il solo `R`, da versare subito); il risparmio è `totale base − totale scenario` (negativo = più caro della base). Il confronto fra durate diverse si fa sui totali, mai sulla sola rata mensile.

- **Base**: totale `= R + I_rest`; mesi `M`; rata `p`.
- **Estinzione parziale** (`0 < X < R`): durata più corta = `plan_with_fixed_payment(R − X, stessa rata p)` → mesi nuovi `M'`, interessi dopo `I'`, risparmio `= I_rest − I'`, anni guadagnati `= (M − M') / 12`; rata più bassa = `amortize(R − X, stesso TAN, M)` → rata nuova `p'`, risparmio `= I_rest − I'`.
- **Estinzione totale**: importo da versare `= R`; interessi dopo `= 0`; risparmio `= I_rest`; mesi azzerati `= M`.
- **Surroga** (nuovo TAN, nuova durata `N_s`, costi `C` inseriti dall'utente): nuovo piano `= amortize(R, nuovo TAN, N_s)`; risparmio netto `= (I_rest − I_s) − C`; risparmio mensile `= p − p_s`; punto di pareggio = primo mese `m` tale che `m · (p − p_s) ≥ C` (divisione intera per eccesso, minimo 1); se `p_s ≥ p` non c'è pareggio.
- **Tasso variabile**: nuovo piano `= amortize(R, nuovo TAN, M)`; delta interessi `= I_nuovi − I_rest` (positivo = più cari).
- **Investire**: valore futuro `= X · (1 + r/12)^M` con `r` rendimento netto atteso annuo inserito dall'utente (default 4,00 %), capitalizzazione mensile, arrotondamento half-even solo sul valore finale; guadagno `= valore futuro − X`; conviene estinguere se `risparmio > guadagno`, conviene investire se `guadagno > risparmio`, a parità «pari». Tasse e penali fuori v1; la differenza di rata risparmiata non viene investita. Etichetta fissa: «Scenario simulato, non previsione».

Esempio verificato (Python, Decimal): «Mutuo casa» 180.000,00 €, TAN 3,2 %, 240 mesi, prima rata 2024-12-01, posizione a 2026-11-30 (24 rate pagate): rata **1.016,39 €**, residuo **166.724,03 €**, interessi pagati 11.117,39 €, interessi che restano **52.817,23 €**. Estinzione parziale 20.000,00 €: durata più corta → **183 mesi**, interessi dopo 38.782,91 €, risparmio **14.034,32 €**, 33 mesi = 2,75 anni guadagnati, ultima rata 523,96 €; rata più bassa → **894,47 €**, risparmio **6.336,21 €**, delta rata −121,92 €. Estinzione totale → risparmio **52.817,23 €**. Surroga TAN 2,4 %, 216 mesi, costi 1.500,00 € → rata **951,32 €**, risparmio netto **12.555,79 €**, pareggio **mese 24**. Investire 20.000,00 € al 4,00 % per 216 mesi → valore futuro **41.039,50 €**, guadagno **21.039,50 €** → INVESTIRE in entrambi i confronti (ipotesi utente: 4 % costante per 18 anni, senza tasse e senza rischio). Reset a 4,5 % → rata 1.127,60 €, delta interessi +24.018,91 €; a 2,0 % → rata 919,76 €, delta interessi −20.872,73 €. Surroga TAN 2,4 % a 240 mesi, costi 1.500,00 € → rata 875,38 € ma risparmio netto solo 7.951,38 € (rata più bassa, totale più alto); stessi costi 30.000,00 € a 216 mesi → pareggio mese 462, oltre la durata residua, netto −15.944,21 €.

### Golden 10.4 — Linea della vita (proiezione deterministica con eventi, PIA-8)

Per ogni anno `t = 1..N`, con `B_t` capitale a inizio anno, `R_0` reddito annuo base e `S_0` spesa annua base (anno 1, euro di oggi), `i` inflazione, `r` rendimento netto atteso, ordine fisso delle operazioni: prima il rendimento sul capitale di inizio anno, poi reddito e spesa dell'anno (con gli eventi ricorrenti rivalutati) e gli eventi di capitale. Un evento cade nell'anno `t = anno(inizio) − anno(as_of)`; se `t < 1` o `t > N` è escluso (non applicato, elencato fra gli esclusi); giorno e mese della data sono ignorati. L'importo di un evento è firmato nel verso del suo effetto (pensionamento: reddito −30.000 €/anno; nascita figlio: spesa +6.000 €/anno; acquisto casa: capitale −60.000 €; eredità: capitale +40.000 €).

1. Fattore inflazione: `f_t = (1+i)^(t−1)`, mai arrotondato.
2. Reddito e spesa dell'anno: base `round_half_even(R_0 · f_t)` / `round_half_even(S_0 · f_t)`; ogni evento ricorrente attivo in `t` è rivalutato e arrotondato half-even **singolarmente** (`round_half_even(importo · f_t)`) e sommato alla base.
3. Rendimento: `round_half_even(B_t · r)`; se `B_t = 0`, zero.
4. Eventi di capitale: somma degli importi una tantum di capitale dell'anno `t`, **nominali, non rivalutati**.
5. Capitale fine anno: `B_{t+1} = B_t + rendimento_t + reddito_t − spesa_t + capitale_t`; se negativo, `B_{t+1} = 0` e `scoperto_t = −(risultato)`; gli anni successivi continuano da zero, il piano non si tronca.
6. Baseline: stessa proiezione con zero eventi; impatto `= finale − finale baseline`; primo anno sotto baseline: primo `t` con `fine_t < fine_baseline_t`.

Vettore degli aggiustamenti annui (contratto fra PIA-8, Monte Carlo FIRE e PIA-9): per ogni anno, delta rispetto alla baseline (`reddito_t − reddito_baseline_t`, `spesa_t − spesa_baseline_t`, `capitale_t`). Nel Monte Carlo gli aggiustamenti si applicano così: in accumulo il versamento dell'anno diventa `versamento + delta reddito − delta spesa + delta capitale` (dopo il rendimento); in fase FIRE il bisogno diventa `max(0, spese + delta spesa − pensione − reddito_t)` con `reddito_t = (versamento + spese) · fattore inflazione + delta reddito` (il reddito base in FIRE è versamento + spese: ciò che si risparmia più ciò che si spende). Tasse fuori v1. Etichetta fissa: «Scenario simulato, non previsione».

Esempio verificato (Python, Decimal): capitale iniziale 200.000,00 €, reddito 48.000,00 €, spesa 36.000,00 €, rendimento 4 %, inflazione 2 %, orizzonte 15 anni (2027–2041). Eventi: pensionamento reddito ricorrente −30.000,00 €/anno da t=11; acquisto casa capitale una tantum −60.000,00 € a t=3; nascita figlio spesa ricorrente +6.000,00 €/anno da t=2; eredità capitale una tantum +40.000,00 € a t=8. Anno 1: capitale fine **220.000,00 €**. Anno 2: spesa 42.840,00 € (36.720,00 + 6.120,00), fine **234.920,00 €**. Anno 3: fine **190.559,20 €**. Anno 8: fine **307.683,12 €**. Anno 11: reddito **21.941,90 €** (58.511,73 − 36.569,83), fine **331.906,76 €**. Anno 15: capitale finale **257.839,48 €**. Totali: reddito 639.773,14 €, spesa 720.323,52 €, rendimento 158.389,86 €, eventi di capitale −20.000,00 €, scoperto 0,00 €. Baseline (zero eventi): finale **633.233,79 €**; impatto **−375.394,31 €**; primo anno sotto baseline t=2. Mini-esempi: evento a t=20 o t=0 escluso (con gli eventi del golden A la proiezione resta 257.839,48 €; con i soli eventi esclusi è la baseline 633.233,79 €); una tantum −12.000 € a t=3 contro spesa ricorrente +12.000 €/anno da t=3 (capitale 100.000 €, reddito 36.000 €, spesa 30.000 €, rendimento 4 %, inflazione 0 %, 5 anni): finali **141.184,03 €** contro **116.704,03 €** (differenza −24.480,00 €: 24.000 € di spesa in più e 480,00 € di rendimento perso); evento di capitale −250.000,00 € a t=1: scoperto **30.000,00 €**, capitale azzerato, ricostruzione a 12.240,00 € a t=2 e **53.504,95 €** a t=5.

Esempio verificato (Python, Decimal): capitale iniziale 200.000,00 €, reddito 48.000,00 €, spesa 36.000,00 €, rendimento 4 %, inflazione 2 %, orizzonte 15 anni (2027–2041). Eventi: pensionamento reddito ricorrente −30.000,00 €/anno da t=11; acquisto casa capitale una tantum −60.000,00 € a t=3; nascita figlio spesa ricorrente +6.000,00 €/anno da t=2; eredità capitale una tantum +40.000,00 € a t=8. Anno 1: capitale fine **220.000,00 €**. Anno 2: spesa 42.840,00 € (36.720,00 + 6.120,00), fine **234.920,00 €**. Anno 3: fine **190.559,20 €**. Anno 8: fine **307.683,12 €**. Anno 11: reddito **21.941,90 €** (58.511,73 − 36.569,83), fine **331.906,76 €**. Anno 15: capitale finale **257.839,48 €**. Totali: reddito 639.773,14 €, spesa 720.323,52 €, rendimento 158.389,86 €, eventi di capitale −20.000,00 €, scoperto 0,00 €. Baseline (zero eventi): finale **633.233,79 €**; impatto **−375.394,31 €**; primo anno sotto baseline t=2. Mini-esempi: evento a t=20 o t=0 escluso (con gli eventi del golden A la proiezione resta 257.839,48 €; con i soli eventi esclusi è la baseline 633.233,79 €); una tantum −12.000 € a t=3 contro spesa ricorrente +12.000 €/anno da t=3 (capitale 100.000 €, reddito 36.000 €, spesa 30.000 €, rendimento 4 %, inflazione 0 %, 5 anni): finali **141.184,03 €** contro **116.704,03 €** (differenza −24.480,00 €: 24.000 € di spesa in più e 480,00 € di rendimento perso); evento di capitale −250.000,00 € a t=1: scoperto **30.000,00 €**, capitale azzerato, ricostruzione a 12.240,00 € a t=2 e **53.504,95 €** a t=5.

### Golden 10.5 — Scenari «e se…» (confronto fra piano e piano con shock, PIA-9)

Uno scenario è un insieme nominato e salvato di shock applicati al piano (§10.4, con eventi). Il confronto è deterministico e anno per anno: il termine di confronto è il piano ai parametri base; il piano con gli scostamenti parametrici è solo il riferimento per il crollo e per la decomposizione. Lo scenario salva solo gli shock: la base è sempre la linea della vita corrente al momento del confronto (due scenari salvati sono sempre confrontabili per costruzione). Sei tipi di shock in elenco chiuso: perdita di reddito (importo annuo in euro di oggi, da `t0` per `d` anni), spesa ricorrente in più (stessa forma), imprevisto una tantum di capitale (importo firmato, nominale), crollo di mercato con recupero (percentuale del capitale di inizio anno del piano, recupero come percentuale del crollo), inflazione alta (scostamento in punti percentuali), rendimento ridotto (stessa forma).

1. Scostamenti parametrici: ogni shock di inflazione di `+p` punti attivo in `t` e ogni shock di rendimento di `−q` punti attivo in `t` si somma ai parametri del piano: `i_t = i_base + Σ p`, `r_t = r_base − Σ q` (ciascuno in (−100 %, 100 %]). Il fattore di inflazione è cumulato anno per anno con `i_t` dell'anno (`f_1 = 1`, `f_{t+1} = f_t · (1 + i_t)`).
2. Compilazione degli shock in aggiustamenti annui, calcolati **sulla traiettoria del piano** (con gli scostamenti parametrici già applicati, senza shock): combinazione additiva e indipendente dall'ordine. Perdita di reddito di `A` €/anno: `delta reddito_t = −round_half_even(A · f_t)`; spesa in più: `delta spesa_t = +round_half_even(A · f_t)`; una tantum di `X` €: `delta capitale_{t0} = X`, nominale; crollo di `−c` a `t0`: `delta capitale_{t0} = −round_half_even(c · B^piano_{t0})` con `B^piano_{t0}` capitale di inizio anno del piano; recupero di `+ρ` a `t1 > t0`: `delta capitale_{t1} = +round_half_even(ρ · |delta capitale_{t0}|)`.
3. Proiezione dello scenario: stesso ciclo di §10.4 (prima il rendimento sul capitale di inizio anno, poi reddito e spesa dell'anno con eventi e shock ricorrenti rivalutati, poi eventi e shock di capitale), con `i_t`/`r_t` del punto 1 e gli aggiustamenti del punto 2. Uno shock con `start_year > N` o con `recovery_year > N` è escluso (non applicato, elencato fra gli esclusi); `start_year < 1` è rifiutato.
4. Confronto deterministico: impatto `= finale scenario − finale piano`; primo anno sotto il piano: primo `t` con `fine_t < fine_piano_t`. Decomposizione: ogni shock da solo contro il piano con gli scostamenti parametrici; la somma degli impatti singoli differisce dal combinato per l'interazione (rendimento perso sul capitale ridotto dagli altri shock), mostrata come riga «interazione».
5. Identità di chiusura (stessa di §10.4, scoperto che si somma): `finale = iniziale + Σ rendimenti + Σ redditi − Σ spese + Σ capitale + Σ scoperti`, anno per anno e sui totali.
6. Finale in euro di oggi: `finale / Π (1 + i_t)`; il nominale da solo inganna quando c'è uno scostamento di inflazione (golden D).
7. Confronto Monte Carlo (due corse appaiate, stesso seme risolto una sola volta, senza modifiche a `monte_carlo_fire`): MC-A («senza scenario») con inflazione base e aggiustamenti dei soli eventi; MC-B («con scenario») con inflazione di scenario e aggiustamenti di eventi + shock. Gli aggiustamenti sono sempre rispetto alla baseline **alla stessa inflazione della corsa**; uno scostamento parametrico parziale non si applica al Monte Carlo in v1; la volatilità non cambia fra le due corse; lo scostamento di rendimento si mappa su entrambi i rendimenti attesi. Test di coerenza: con volatilità zero, MC-A riproduce il finale del piano e MC-B quello dello scenario entro 1,00 € (scarto residuo: arrotondamento `f64` contro half-even al centesimo). Tasse fuori v1. Etichetta fissa: «Scenario simulato, non previsione».

Esempio verificato (Python, Decimal) — golden A: piano = golden A §10.4 (capitale 200.000,00 €, reddito 48.000,00 €, spesa 36.000,00 €, rendimento 4 %, inflazione 2 %, 15 anni; pensionamento −30.000,00 €/anno da t=11, acquisto casa −60.000,00 € a t=3, nascita figlio +6.000,00 €/anno da t=2, eredità +40.000,00 € a t=8; finale piano **257.839,48 €**). Shock: perdita di reddito −12.000,00 €/anno (euro di oggi) da t=5 per 3 anni; crollo −20 % a t=6 con recupero +50 % del crollo a t=8; inflazione +2 punti (4,00 %) da t=1. Piano a inflazione 4 % (riferimento intermedio): inizio anno 6 **220.549,50 €**, finale **223.253,56 €**. Crollo = 20 % × 220.549,50 = **−44.109,90 €**; recupero = 50 % × 44.109,90 = **+22.054,95 €**. Perdita di reddito rivalutata al 4 %: t=5 **−14.038,30 €**, t=6 **−14.599,83 €**, t=7 **−15.183,83 €**. Anno 5: reddito 42.114,91 € (56.153,21 − 14.038,30), fine **206.511,20 €** (primo anno sotto il piano a inflazione 4 %). Anno 6: fine **163.361,84 €**. Anno 8: capitale +62.054,95 € (eredità 40.000,00 € + recupero 22.054,95 €), fine **238.747,13 €**. Anno 11: reddito 26.644,40 €, fine **250.795,13 €**. Anno 15: finale **127.153,89 €**. Totali: reddito 676.785,83 €, spesa 834.990,66 €, rendimento 127.413,67 €, capitale −42.054,95 €, scoperto 0,00 €. Impatto vs piano (inflazione 2 %) **−130.685,59 €**; impatto vs piano a inflazione 4 % **−96.099,67 €**. Decomposizione (impatti singoli vs piano a inflazione 4 %): perdita di reddito **−62.340,35 €**, crollo con recupero **−33.759,34 €**, inflazione **0,00 €**; interazione **+0,02 €**. Aggiustamenti per il Monte Carlo (delta vs baseline a inflazione 4 %): t=5 reddito −14.038,30 €; t=6 reddito −14.599,83 €, capitale −44.109,90 €; t=7 reddito −15.183,83 €; t=8 capitale +62.054,95 €; t=11 reddito −44.407,33 €, spesa +8.881,47 €; t=15 reddito −51.950,29 €, spesa +10.390,06 €.

Altri esempi verificati (base senza eventi, 15 anni, capitale 200.000,00 €, reddito 48.000,00 €, spesa 36.000,00 €, rendimento 4 %, inflazione 2 %; piano = baseline, finale 633.233,79 €). Golden B (crollo −30 % a t=5, recupero +40 % a t=7): crollo **−85.928,26 €** (30 % × 286.427,55 €, inizio anno 5), recupero **+34.371,30 €**; anno 5: piano 310.873,83 €, scenario **224.945,57 €**; anno 7: piano 363.534,01 €, scenario **304.965,30 €**; finale **553.078,47 €**, impatto **−80.155,32 €**; senza recupero **506.038,97 €** (il recupero vale +47.039,50 €, di cui 12.668,20 € di rendimento maturato dopo). Golden C (perdita −18.000,00 €/anno da t=4, perdita a t=4: −19.101,74 €): temporanea 3 anni **546.700,65 €**, permanente 12 anni **315.389,94 €**, differenza **−231.310,71 €** (perdita diretta anni 7–15 −197.735,33 €, rendimento perso −33.575,38 €). Golden D (inflazione 5,00 % da t=1): finale nominale **693.770,29 €** contro 633.233,79 €, finale in euro di oggi **333.715,37 €** contro 470.502,03 € (perdita reale −136.786,66 €); reddito anno 15: 95.036,72 € contro 63.334,98 €; spesa anno 15: 71.277,54 € contro 47.501,24 €. Mini F (rendimento 2,00 % invece di 4,00 % da t=1): finale **506.679,82 €**, impatto **−126.553,97 €**. Golden E (Monte Carlo a volatilità zero, ponte §10.4): MC-A `p50_final_nominal` **257.839,61 €** contro 257.839,48 € deterministico (scarto +13 centesimi); MC-B **127.153,81 €** contro 127.153,89 € (scarto −8 centesimi); probabilità di successo 1,00 in entrambe; Δ p50 = **−130.685,80 €**.

### Golden 10.1 — Mutuo a rata costante (ammortamento alla francese)
`rata = P·i / (1 − (1+i)^−n)`. Con P = 100.000 €, TAN 3,6 % annuo (i = 0,003 mensile), n = 240:
- **rata = 585,11 €**
- mese 1: interessi **300,00**, capitale **285,11**, residuo **99.714,89**
- mese 2: interessi **299,14**, capitale **285,97**, residuo **99.428,92**
- mese 3: interessi **298,29**, capitale **286,82**, residuo **99.142,10**
Gestire: estinzione anticipata (parziale con riduzione rata o durata), tasso variabile con date di reset, rate d'ingresso/commissioni. Ultimo importo di piano aggiustato per chiudere a zero.

## 11. Reddito passivo
Calendario proventi: dividendi (data stacco/pagamento), cedole, scadenze obbligazionarie; previsione a 12 mesi su base storica e dati inseriti; yield on cost e yield corrente; netto/lordo con ritenuta di regola.

## 12. Fiscalità italiana — seed da verificare (`rules/IT/AAAA.toml`)
| Voce | Seed | Stato |
|---|---|---|
| Imposta sostitutiva redditi diversi/capitale | 26 % | verificare |
| Titoli di Stato (italiani e white list) | 12,5 % | verificare |
| Cripto-attività: plusvalenze dal 01/01/2026 | **33 %**; token di moneta elettronica in euro 26 %; senza soglia di esenzione di 2.000 € dal 2025 (L. 207/2024; L. 199/2025) | verificare con commercialista |
| Imposta di bollo su prodotti finanziari | 0,20 % annuo sul valore | verificare |
| IVAFE (attività finanziarie estere) | 0,20 % annuo, proporzionale ai giorni di detenzione | verificare |
| IVIE (immobili esteri) | 0,76 % | verificare |
Esempio IVAFE: 50.000 € detenuti tutto l'anno → 100,00 € (con le regole di cui sopra).
Output: **report di supporto alla dichiarazione** (quadri e importi stimati), mai sostitutivo. Ogni pagina fiscale mostra il banner "stima di supporto, verificare col commercialista".

## 13. Stato patrimoniale
Voci: liquidità, investimenti (valore di mercato), immobili, veicoli, fondi pensione/TFR, crediti, passività (mutui, prestiti, carte). Valore alla data scelta ("macchina del tempo": slider storico, ricostruito da saldi, prezzi e valutazioni datate); vista nominale e reale (netta inflazione); quota liquida/illiquida.

## 14. Insight automatici (locali, spiegabili)
- Abbonamenti ricorrenti: stessa controparte, importo ±5 %, cadenza regolare (≥3 occorrenze).
- Anomalie di spesa: categoria del periodo oltre media + 2σ degli ultimi 12 mesi.
- Concentrazione: posizione o area oltre soglia scelta dall'utente.
- Ogni insight mostra **perché** è stato generato e i movimenti a supporto; si può silenziare. Nessun testo prescrittivo.

## 15. Fatturazione (gestionale, non fiscale)
Anagrafiche, documenti, partite, pagamenti collegati a scritture. Niente IVA/SdI/conservazione a norma in questa fase: la UI lo dichiara.

### 15.1 Riepilogo dell'attività (ATT-1)
La pagina risponde a una domanda sola: «Come va l'attività?» — ricavi, costi, incassi attesi, scadenze. È una vista aggregata in sola lettura; non crea, non modifica e non cancella nulla. Base di cassa, non competenza: una fattura emessa non incassata è solo un incasso atteso; l'incassato nel periodo è già compreso nei ricavi e non si somma una seconda volta.

**Perimetro (E1).** Siano `C` le categorie il cui insieme di tag contiene `attività` (confronto case-insensitive, nome normalizzato con trim). Un movimento è «di attività» se e solo se la sua `category_id` è in `C`; un movimento senza categoria non è mai di attività. La categoria decide, non il conto. Lo stesso test si applica alla `category_id` di una fattura (incassi attesi) e di una voce programmata (scadenze in arrivo). Le categorie in `C` sono elencate a margine anche quando il loro totale nel periodo è zero. Niente IVA né imponibile in questa pagina (`TODO(verifica-commercialista)` per qualsiasi voce fiscale futura). Nessun debito verso fornitori in v1: non esiste anagrafica fornitori né fattura passiva; le uscite attese sono solo le scadenze programmate.

**Formule (ordine fissato, un solo senso).**
1. Ricavi e costi del periodo: dai dettagli delle scritture nel periodo (stessa fonte di `income_statement`, convertiti in valuta base al giorno): `ricavi = Σ importi (conto Income, categoria in C)`, `costi = Σ |importi| (conto Expense, categoria in C)`. Gli storni (importi di segno opposto nella stessa categoria) si sommano col loro segno: un rimborso riduce i costi, uno storno di entrata riduce i ricavi. `margine = ricavi − costi` (può essere negativo).
2. Percentuali: tutte in `Decimal`, arrotondate half-even a 2 decimali solo sul valore esposto (mai sui passaggi intermedi): `margine% = margine / ricavi`, assente se `ricavi = 0`; `quota_categoria = totale_categoria / totale_sezione`, assente se il totale della sezione è 0; `delta% = (corrente − precedente) / |precedente|`, assente se `precedente = 0` (convenzione FLU-6); `delta_pp_margine = margine%_corrente − margine%_precedente` calcolato sulle frazioni non arrotondate e poi arrotondato.
3. Periodo precedente: `previous_period(period)` (stessa durata, subito prima). Il confronto è su ricavi, costi, margine e margine % (delta assoluto e percentuale; per il margine % solo delta in punti percentuali, mai delta percentuale sul margine % stesso).
4. Incassi attesi: dalle fatture con categoria in `C`. `outstanding` = somma delle fatture aperte; `overdue` = somma delle fatture aperte con `due_on < as_of` (giorni di ritardo = `as_of − due_on`); `paid_in_period` = somma delle fatture con `paid_on` nel periodo e categoria in `C`. Identità: `outstanding = overdue + Σ fatture aperte non scadute`. Una fattura in categoria non di attività è esclusa e contata in `missing`.
5. Scadenze in arrivo: finestra `(as_of, as_of + 30 giorni]`. Entrate attese: fatture aperte (categoria in `C`) con `due_on` nella finestra. Uscite attese: voci programmate attive con `category_id` in `C` e occorrenza nella finestra — espansione con la stessa regola di `schedule_overdue`/`schedule_overview` (cadenza; una tantum una sola volta). Una voce programmata contribuisce secondo il segno del suo importo (negativo = uscita, positivo = entrata). Gli abbonamenti rilevati dai movimenti (regola degli insight) non entrano qui: sono un'osservazione, non una scadenza dichiarata. `saldo_atteso = entrate_attese − uscite_attese`. Le fatture scadute non entrano nella finestra. `beyond_count` = numero di scadenze di attività (fatture aperte + voci programmate) con data oltre la finestra, contate una volta per voce e non per occorrenza.
6. Andamento: sei mesi di calendario che terminano nel mese di `period.end`; per ogni mese, ricavi/costi/margine di attività con la stessa regola del punto 1. Totali dei 6 mesi e `margine_medio_mensile = margine_totale / 6` (Decimal, half-even al centesimo).

Invarianti: `margine = ricavi − costi` in ogni sezione e mese; `outstanding = overdue + non_scadute`; `saldo_atteso = entrate_attese − uscite_attese`; un movimento personale non cambia nessun totale; un movimento fuori periodo non cambia nessun totale; togliere il tag `attività` da una categoria azzera il suo contributo; `ricavi = 0 ⇒ margine% assente`; `precedente = 0 ⇒ delta% assente`; nessuna fattura compare sia fra le scadute sia fra le in arrivo.

**Golden A (novembre 2026, `as_of` 2026-11-30; periodo 2026-11-01→2026-11-30; precedente 2026-10-02→2026-10-31).** Categorie taggate: `Fatturato` (entrata), `Materiali`, `Servizi professionali`, `Utenze studio` (uscite). Ricavi 6.400,00 €, costi 2.300,00 € (Materiali 1.250,00 €, Servizi professionali 1.050,00 €), margine 4.100,00 €, margine % 64,06 %. Precedente: 5.800,00 / 2.050,00 / 3.750,00 €, 64,66 %. Delta: +600,00 (+10,34 %), +250,00 (+12,20 %), +350,00 (+9,33 %), −0,59 pp (frazioni non arrotondate: 64,0625 − 64,6552 = −0,5927). Incassi attesi 3.810,00 € (3 fatture aperte), di cui scadute 1.850,00 € (1 fattura, 5 giorni di ritardo); incassato nel periodo 2.400,00 € (fattura 2026-0009 pagata 2026-11-03, stesso movimento contato nei ricavi). Scadenze in arrivo 30 giorni (2026-12-01→2026-12-30): entrate 1.960,00 € (fatture 720,00 + 1.240,00 €), uscite 770,00 € (Canone studio 650,00 + Bolletta studio 120,00 €), saldo atteso +1.190,00 €, 4 voci. Esclusa: «Affitto casa» −950,00 € del 2026-12-01 (categoria `Casa`, non taggata). Identità: scaduto + in arrivo = 1.850,00 + 1.960,00 = 3.810,00 = outstanding.

**Golden B (vuoto).** Ricavi 0, costi 0, margine 0, margine % assente (non 0 %), incassi attesi 0, scaduto 0, incassato 0, fatture aperte 0, `empty = true`.

**Golden C (andamento 6 mesi, giu–nov 2026).** giu 5.200/1.900/3.300; lug 5.600/2.100/3.500; ago 4.900/1.750/3.150; set 6.100/2.400/3.700; ott 5.800/2.050/3.750; nov 6.400/2.300/4.100. Totali: ricavi 34.000,00 €, costi 12.500,00 €, margine 21.500,00 €; margine medio mensile 3.583,33 € (21.500/6); margine % sui totali 63,24 %.

**Golden D (mese in perdita, gennaio 2027; precedente dicembre 2026).** Ricavi 1.200,00 €, costi 1.850,00 €, margine −650,00 €, margine % −54,17 %. Precedente 2.000,00/1.500,00/500,00 €, 25,00 %. Delta margine −1.150,00 €, delta % margine −230,00 % (−1.150/|500|); delta % ricavi −40,00 %, delta % costi +23,33 %; delta pp −79,17.

**Golden E (base zero, febbraio 2027).** Ricavi 0, costi 500,00 €, margine −500,00 €; precedente gennaio: ricavi 0, costi 400,00 €, margine −400,00 €. Margine % assente; delta % ricavi assente; delta pp assente; delta costi +100,00 €, +25,00 %; delta margine −100,00 €, −25,00 % (−100/|−400|).

**Correzione alla preparazione (2026-12-10).** La preparazione §3.1 elencava un movimento `Fatturato` +999,00 € del 2026-10-31 fra gli «Esclusi» e dichiarava che «non cambiano nessun totale»: è sbagliato, perché il periodo precedente di pari durata è 2–31 ottobre e il mese di ottobre del trend è 1–31 ottobre — il 31 ottobre è dentro entrambi, e contato avrebbe portato i ricavi precedenti (e di ottobre del trend) a 6.799,00 €, non 5.800,00 €. La fixture dei test non contiene quel movimento (l'esclusione «fuori periodo» è coperta dal movimento del 2026-12-01, fuori da novembre, dal precedente e dal trend). I valori dei golden restano quelli sopra.

### 15.2 Documenti emessi e stati (ATT-2)
La pagina risponde a una domanda sola: «Cosa ho emesso e ricevuto?» — registro dei documenti emessi fino alla data di riferimento, con stati, scadenze e flussi del mese. È un registro operativo: qui i documenti si vedono uno per uno, si emettono e si incassano (le API esistenti `create_invoice`/`pay_invoice`, invariate). Niente IVA/SdI/conservazione a norma in questa fase: la UI lo dichiara con il banner SITEMAP §3.8 e il disclaimer della fatturazione.

**Perimetro (E1).** Siano `D` le fatture con `issued_on <= as_of`. Il registro mostra **tutti** i documenti emessi, personali e di attività: il tag `attività` (ATT-1 E1, riuso CNT-7) non filtra il registro, lo annota — ogni riga dichiara `activity: true/false` e i totali di testata sono dati sia complessivi sia per attività (subtotali). Una fattura emessa dopo `as_of` non esiste allo snapshot.

**Stati (E2, v1).** Stati persistiti: `Aperta`, `Pagata` (dominio attuale, `InvoiceStatus`). Stati derivati ad `as_of`: `Scaduta` se aperta e `due_on < as_of` (stessa regola di `Invoice::is_overdue`, con `due_on = as_of` non scaduta); giorni di ritardo = `as_of − due_on` solo per le scadute. Una fattura pagata non è mai scaduta. `Annullata` e `Parzialmente pagata` NON sono in v1: richiedono la migrazione v19 (tabella `invoice_payment`, stato `cancelled` con ricreazione della tabella `invoice`) e l'OK scritto di Riccardo; i golden C/D della preparazione restano documentazione del modello proposto, non valori del motore. Niente stato «Bozza»: un documento non ancora emesso è un preventivo (E3).

**Formule (ordine fissato, un solo senso).**
1. Snapshot: da `D`, in valuta base al giorno di emissione (`to_base` su `issued_on`, come `billing()`): `emesso = Σ importi` (lordo = netto in v1: nessuna annullata); `incassato = Σ importi delle pagate` (nel dominio attuale `pay_invoice` chiude solo per intero, quindi `incassato` è l'intero importo se `status = Paid`, altrimenti 0); `residuo/aperto = Σ importi delle aperte`; `scaduto = Σ importi delle scadute`; `in_scadenza_30 = Σ importi delle aperte con due_on ∈ [as_of, as_of + 30 giorni]`; `oltre_30 = Σ importi delle aperte con due_on > as_of + 30 giorni`. Le tre partizioni del residuo sono disgiunte e coprono tutto il residuo.
2. Mese di calendario di `as_of`: `emesse_nel_mese = Σ importi delle fatture con issued_on nel mese`; `incassate_nel_mese = Σ importi delle fatture con paid_on nel mese` (nel dominio attuale coincide con la somma sui pagamenti; con pagamenti parziali futuri la somma va fatta sui versamenti, non sulle fatture).
3. Raccordo con ATT-1: `residuo_attività` (residuo delle fatture con categoria in `C`, tag `attività`) = `outstanding` di `activity_summary` allo stesso `as_of`; `incassate_nel_mese_attività` = `paid_in_period` di ATT-1 quando il periodo è il mese di calendario. L'incassato nel mese è lo stesso denaro dei ricavi di ATT-1 quando il pagamento è un movimento di attività: le due cifre non si sommano mai.

**Ciò che NON esiste in v1 (dichiarato in `missing`).** Fatture ricevute/passive (E5): non esiste anagrafica fornitori né fattura passiva; la scheda Ricevuti è vuota. Preventivi (E3): non esiste il tipo `Quote`; la scheda Preventivi è vuota. Niente IVA né imponibile (E7, `TODO(verifica-commercialista)` per qualsiasi voce fiscale futura).

Invarianti: `emesso = incassato + residuo`; `residuo = scaduto + in_scadenza_30 + oltre_30`; una fattura non compare in due partizioni del residuo; `residuo >= 0` sempre; una fattura emessa dopo `as_of` non cambia nessun totale; `due_on = as_of ⇒ non scaduta`; `due_on = as_of + 30 ⇒ in scadenza`, `due_on = as_of + 31 ⇒ oltre`.

**Correzione alla preparazione (2026-12-10, checkout).** La preparazione §2.2 punto 4 definiva la finestra «in scadenza 30 giorni» come intervallo aperto `(as_of, as_of + 30]` e la §3.5 E2 verificava che una scadenza esattamente ad `as_of` non fosse «in finestra»: con quelle due definizioni una fattura con scadenza esattamente ad `as_of` non starebbe in nessuna partizione e l'invariante `residuo = scaduto + in_scadenza_30 + oltre_30` fallirebbe. La finestra è quindi chiusa alla data di riferimento, `[as_of, as_of + 30 giorni]`: una fattura che scade oggi scade entro i prossimi 30 giorni. Il test `documents_overview_boundary_due_on_as_of_is_due_within_30_days` fissa la correzione. ATT-1 usa invece la finestra aperta per le scadenze in arrivo: lì non c'è identità di copertura, quindi nessuna contraddizione.

**Golden A (registro emessi, `as_of` 2026-11-30).** 7 documenti: 2026-0008 Rossi 1.500,00 € pagata 2026-10-15; 2026-0009 Rossi 2.400,00 € pagata 2026-11-03; 2026-0011 Rossi 1.850,00 € aperta, scaduta (5 gg); 2026-0012 Bianchi 720,00 € aperta; 2026-0013 Verdi 1.240,00 € aperta; 2026-0014 Azzurra 980,00 € aperta, oltre 30 gg; 2026-0015 privato 500,00 € aperta, personale. Emesso 9.190,00 € (attività 8.690,00 €), incassato 3.900,00 €, residuo 5.290,00 € (attività 4.790,00 €), scaduto 1.850,00 € (1 doc), in scadenza 30 gg 2.460,00 € (3 doc; attività 1.960,00 €), oltre 30 gg 980,00 € (1 doc). Emesse nel mese (novembre) 3.440,00 € (4 doc; attività 2.940,00 €), incassate nel mese 2.400,00 € (1 doc: 2026-0009 — lo stesso denaro dei ricavi di ATT-1). Ricevute 0 documenti, 0,00 €; preventivi 0. Identità: 3.900,00 + 5.290,00 = 9.190,00 €; 1.850,00 + 2.460,00 + 980,00 = 5.290,00 €; attività: 3.900,00 + 4.790,00 = 8.690,00 € e 1.850,00 + 1.960,00 + 980,00 = 4.790,00 €. Esclusa (verificata contro tutte le finestre): fattura 2026-0016, 999,00 €, emessa 2026-12-05 (dopo `as_of`): se contata, l'aperto diventerebbe 6.289,00 € e l'in-scadenza 3.459,00 €.

**Golden B (vuoto).** Nessun documento: emesso 0, incassato 0, residuo 0, scaduto 0, in scadenza 0, oltre 0; conteggi tutti 0; ricevute 0; preventivi 0; `empty = true`.

**Golden C e D (modello PROPOSTO, non implementato in v1 — documentazione di estensioni future, valori verificati in Python con Decimal a 28 cifre, half-even).** C (parziale + annullata, richiede E2/E4): lordo 4.500,00 €, annullato 700,00 €, netto 3.800,00 €, incassato 2.000,00 €, residuo 1.800,00 € (parziale 2026-0020: 2.000,00 − 800,00 = 1.200,00 €, scaduta 20 gg); scaduto per residuo 1.800,00 € (2 doc); incassato in novembre 2.000,00 €. Divergenza col dominio attuale (stessi 4 documenti, parziali ignorati, annullata trattata da aperta): aperto 3.300,00 €, incassato 1.200,00 € — sovrastima dell'aperto di 1.500,00 € = versamento parziale 800,00 + annullata 700,00 €. D (preventivi, richiede E3): emessi 5.750,00 € (4 doc), accettati 3.000,00 € (1), in attesa 1.500,00 € (1), scaduti 800,00 € (1), rifiutati 450,00 € (1); tasso di accettazione 52,17 % per importo (3.000/5.750 = 52,1739 % → half-even 52,17 %), 25,00 % per conteggio; convertiti 1 preventivo, 3.000,00 €; in attesa in scadenza 30 gg 1.500,00 €.

### 15.3 Clienti e fornitori (ATT-3)
La pagina risponde a una domanda sola: «Con chi lavoro?» — registro delle controparti con storico e partite aperte, una riga per controparte in anagrafica. È la terza leaf della divisione Attività. L'anagrafica clienti esiste già (`customer`: solo `id` e `name`; `ensure_customer` con confronto esatto BINARY, unicità `UNIQUE` senza `COLLATE NOCASE` dalla v4): ATT-3 la riusa e la estende, non la ricostruisce. Niente IVA/SdI/conservazione a norma in questa fase: la UI lo dichiara con il banner SITEMAP §3.8.

**Perimetro (E1, decisa al checkout, da confermare).** L'anagrafica è completa: la griglia mostra **tutte** le controparti registrate, con e senza documenti, personali e di attività. Il tag `attività` (ATT-1 E1, riuso CNT-7) non filtra il registro, lo annota — ogni riga dichiara `activity: true` se almeno un suo documento è in categoria taggata, e i totali di testata sono dati sia complessivi sia per attività (subtotali). Una controparte senza documenti ha tutti i totali a zero e `last_issued` assente (E12); `empty = true` solo se l'anagrafica è vuota.

**Formule (ordine fissato, un solo senso).** Siano `D` le fatture con `issued_on <= as_of` (stessa regola di ATT-2). Per ogni documento in `D`: `incassato` = l'intero importo se `status = Paid`, altrimenti 0 (nel dominio attuale `pay_invoice` chiude solo per intero); `residuo = importo − incassato` (mai negativo). Per controparte: somma sulle sue righe. Stati derivati ad `as_of`: `Scaduta` se aperta e `due_on < as_of` (stessa regola di `Invoice::is_overdue`, con `due_on = as_of` non scaduta); giorni di ritardo = `as_of − due_on` solo per le scadute; `max_days_overdue` della riga = massimo sui suoi documenti scaduti (0 se nessuno). Finestra «in scadenza 30 giorni» chiusa `[as_of, as_of + 30 giorni]` (correzione ATT-2 §15.2). Per lato: `emesso = Σ importi`; `incassato = Σ importi delle pagate`; `residuo = Σ residui delle aperte`; `scaduto = Σ residui delle scadute`; `in_scadenza_30 = Σ residui con due_on ∈ [as_of, as_of + 30 giorni]`; `oltre_30 = Σ residui con due_on > as_of + 30 giorni`. Le tre partizioni del residuo sono disgiunte e coprono tutto il residuo. Quote: `quota_residuo(riga) = residuo(riga) / residuo(totale del lato)`, in `Decimal`, arrotondata half-even a 2 decimali solo sul valore esposto; assente se il denominatore è zero (mai 0 % fittizio); 0,00 % quando la riga è zero ma il totale è > 0. Mese di calendario di `as_of`: `emesse_nel_mese = Σ importi dei documenti con issued_on nel mese`; `incassate_nel_mese = Σ importi dei documenti con paid_on nel mese`. Tutti i totali sono in valuta base, convertiti al giorno di emissione (`to_base` su `issued_on`, come `billing()` e `documents_overview`); la riga mostra l'importo in base e, se diversa, la valuta originaria del documento (E9).

**Raccordi (E5, decisa al checkout, da confermare).** `Σ residui per cliente = outstanding` di `documents_overview` allo stesso `as_of`; `Σ emessi per cliente = issued` di `documents_overview`; `Σ scaduti per cliente = overdue` di `documents_overview`; `incassate nel mese (clienti) = incassate nel mese` di ATT-2. La pagina dichiara i raccordi («già compreso nei totali di ATT-2») invece di sommare le cifre. ATT-3 non mostra la graduatoria globale dei debitori/creditori né le partite aperte non documentali: quei totali sono di ATT-4.

**Storico (E4, decisa al checkout, da confermare).** La riga selezionata espande lo storico: i documenti della controparte (numero, emessa, scadenza, importo, incassato, residuo, stato con testo, `entry_id` del pagamento quando esiste). I movimenti generici **non** entrano nello storico: le scritture puntano a `payee_id`, le fatture a `customer_id`, e non esiste alcun legame fra i due identificatori — collegarli per uguaglianza di nome sarebbe un'euristica nascosta (due «Rossi» diversi, omonimi, verrebbero fusi). Il collegamento manuale controparte↔beneficiario è idea registrata, non v1.

**Ciò che NON esiste in v1 (dichiarato in `missing`).** Fornitori (E2) e fatture ricevute/passive (E3): non esiste anagrafica fornitori né fattura passiva; la scheda Fornitori è vuota. La decisione sul perimetro della fattura passiva (documento gestionale speculare alla fattura attiva con numero del fornitore, o partita aperta senza documento) e la migrazione v19 spettano solo a Riccardo: fino ad allora sono blocchi nominati, e il blocco E5 di ATT-2 resta aperto. Rinomina, unione e cancellazione di controparti (E6, resto): non in v1 — la creazione di un cliente (solo nome) è in v1 perché lo stato vuoto rimanda a «Nuovo cliente»; rinomina/unione/cancellazione sono rimandate alla decisione sulla sanatoria NOCASE di `customer` (ricreazione della tabella rilasciata, solo Riccardo). Niente campi anagrafici fiscali o di contatto (E7): v1 nome-solo; qualsiasi campo fiscale futuro richiede `TODO(verifica-commercialista)` e una regola versionata in `rules/`. Niente IVA né imponibile. Pagamenti parziali e annullate assenti finché E2/E4 di ATT-2 non sono approvate (i residui sono allora interi o zero).

**Asimmetria nota (E6).** `customer.name` è `UNIQUE` senza `COLLATE NOCASE` (v4) e `ensure_customer` confronta con `WHERE name = ?1` (BINARY): oggi due clienti «Rossi» e «rossi» possono coesistere come righe distinte, mentre `payee.name` è `UNIQUE COLLATE NOCASE`. La creazione via API rifiuta i duplicati NOCASE (controllo in Rust, senza toccare il vincolo del database), ma `ensure_customer` (usata da `create_invoice`) resta BINARY: l'asimmetria resta un difetto noto finché Riccardo non approva la sanatoria con ricreazione della tabella.

**Correzione alla preparazione (2026-12-10, checkout).** La preparazione §0 afferma che «le date del seed sono relative a oggi (`days_ago`/`days_ahead`), quindi i valori live scorrono col tempo». È impreciso: `seed.rs` fissa `today = 2026-11-30` e `days_ago`/`days_ahead` sono relativi a quella data fissa — le date delle fatture del seed sono fisse (2026-0014 emessa 2026-10-21, scadenza 2026-11-25; 2026-0015 emessa 2026-11-20, scadenza 2026-12-06; 2026-0016 emessa 2026-11-28, scadenza 2026-12-20) e i valori live non scorrono col tempo reale. Nessun valore del golden cambia: la correzione riguarda solo la descrizione del seed.

Invarianti: `emesso = incassato + residuo` per lato e per riga; `residuo = scaduto + in_scadenza_30 + oltre_30` per lato e per riga; `Σ righe = totale del lato` per ogni totale; `residuo >= 0` sempre; una fattura non compare in due partizioni del residuo; una fattura emessa dopo `as_of` non cambia nessun totale; una controparte senza documenti non cambia nessun totale; `residuo totale = 0 ⇒ quota assente`; `due_on = as_of ⇒ non scaduta`; `due_on = as_of + 30 ⇒ in scadenza`, `due_on = as_of + 31 ⇒ oltre`; da incassare e da pagare non si compensano mai (nessun totale netto esposto).

**Golden A (registro clienti, `as_of` 2026-11-30).** Stessa lista unica di 7 documenti del golden A di ATT-2, più un cliente in anagrafica senza documenti («Studio Neri»): Rossi Costruzioni 3 fatture, emesso 5.750,00 € (1.500,00 + 2.400,00 + 1.850,00 €), incassato 3.900,00 €, residuo 1.850,00 €, scaduto 1.850,00 €, giorni di ritardo massimi 5, ultima emissione 2026-10-20 (2026-0011); Studio Bianchi 720,00 € (in scadenza); Verdi Impianti 1.240,00 € (in scadenza); Ditta Azzurra 980,00 € (oltre 30 gg); Vendita usato (privato) 500,00 € (in scadenza, personale); Studio Neri 0 fatture, tutti 0. Clienti in anagrafica 6 (5 con documenti, 1 senza); con partite aperte 5; con almeno una scaduta 1 (Rossi). Emesso totale 9.190,00 € (attività 8.690,00 €), incassato 3.900,00 €, residuo 5.290,00 € (attività 4.790,00 €), scaduto 1.850,00 € (1 doc, 5 gg), in scadenza 30 gg 2.460,00 € (3 doc; attività 1.960,00 €), oltre 30 gg 980,00 € (1 doc). Emesse nel mese (novembre) 3.440,00 € (4 doc; attività 2.940,00 €), incassate nel mese 2.400,00 € (1 doc: 2026-0009). Quote del residuo: Rossi 34,97 %, Bianchi 13,61 %, Verdi 23,44 %, Azzurra 18,53 %, privato 9,45 % (somma 100,00 %). Residuo medio 1.058,00 € per cliente con partita aperta (5.290 / 5); 881,67 € per cliente in anagrafica (5.290 / 6). Identità: 3.900,00 + 5.290,00 = 9.190,00 €; 1.850,00 + 2.460,00 + 980,00 = 5.290,00 €; attività: 3.900,00 + 4.790,00 = 8.690,00 € e 1.850,00 + 1.960,00 + 980,00 = 4.790,00 €. Raccordi con ATT-2: Σ residui per cliente = outstanding ATT-2 5.290,00 €; Σ scaduti = scaduto ATT-2 1.850,00 €; Σ emessi = emesso ATT-2 9.190,00 €. Esclusa (verificata contro tutte le finestre): fattura 2026-0016, 999,00 €, emessa 2026-12-05 (dopo `as_of`), intestata a Rossi: se contata, l'emesso diventerebbe 10.189,00 €, il residuo 6.289,00 €, l'in-scadenza 3.459,00 € e l'emesso Rossi 6.749,00 €; le emesse nel mese resterebbero 3.440,00 €.

**Golden B (anagrafica vuota).** Nessuna controparte in anagrafica, nessun documento: emesso 0, incassato 0, residuo 0, scaduto 0, in scadenza 0, oltre 0; conteggi tutti 0; clienti 0; fornitori 0; `empty = true`; quota del residuo assente (non 0 %).

**Golden C e D (modello PROPOSTO, non implementato in v1 — documentazione di estensioni future, valori verificati in Python con Decimal a 28 cifre, half-even).** C (fornitori e ricevute, richiede E2/E3): 4 fornitori (Beta Srl, Gamma Servizi, Delta Utenze, Epsilon Forniture senza documenti); ricevute emesse 4.850,00 € (4 doc), pagate 800,00 € (1 doc), da pagare 4.050,00 € (3 doc); scaduto 1.200,00 € (Beta, 10 gg), in scadenza 2.500,00 €, oltre 350,00 €; ricevute nel mese 3.650,00 €, pagate nel mese 800,00 €; quote del da pagare: Beta 29,63 %, Gamma 61,73 %, Delta 8,64 % (somma 100,00 %). Da incassare (clienti, golden A) 5.290,00 € e da pagare (fornitori) 4.050,00 € restano due totali separati: la differenza 1.240,00 € non è un totale esposto. D (multivaluta, duplicati/unione, rinomina/cancellazione; richiede E6 per la parte anagrafica): D1 multivaluta (riuso di `to_base`, verificabile sul dominio attuale): Global Parts LLC, 1.000,00 USD a tasso fisso di fixture 0,92 = 920,00 € + 500,00 € → emesso/residuo 1.420,00 €, in scadenza 920,00 € (64,79 %), oltre 500,00 € (35,21 %); D2 unione «Rossi Costruzioni» + «rossi  costruzioni» (normalizzati uguali «rossicostruzioni») → 1 riga, emesso 1.800,00 €, incassato 1.500,00 €, residuo 300,00 €; l'unione conserva emesso e residuo; «Studio Bianchi» vs «Studio Bianchini» non duplicati; «Energia S.p.A.» e «energia spa» stesso normalizzato; D3 rinomina in conflitto NOCASE rifiutata, cancellazione con documenti rifiutata, senza documenti ammessa; D4 numero di ricevuta uguale presso fornitori diversi ammesso, stesso fornitore rifiutato.

### 15.4 Incassi e pagamenti (ATT-4)
La pagina risponde a una domanda sola: «Chi mi deve, a chi devo?» — registro delle partite aperte, una riga per partita, ordinate per quanto resta da incassare o da pagare e per scadenza, con il collegamento al movimento che le ha chiuse quando esiste. È la quarta leaf della divisione Attività. ATT-2 possiede i documenti (emissione, stati, pagamenti sul documento); ATT-3 possiede le anagrafiche e lo storico per controparte; ATT-4 possiede le partite aperte come graduatoria globale e come scadenzario. Il residuo di una fattura è lo stesso numero in ATT-2 (riga del documento), in ATT-3 (riga della controparte) e in ATT-4 (partita aperta nella graduatoria e nello scadenzario): una sola fonte, tre viste. Niente IVA/SdI/conservazione a norma in questa fase: la UI lo dichiara con il banner SITEMAP §3.8.

**Perimetro (E1, decisa al checkout, da confermare).** La graduatoria mostra **tutte** le partite aperte, personali e di attività: il tag `attività` non filtra il registro, lo annota — ogni riga dichiara `activity: true/false` e i totali di testata sono dati sia complessivi sia per attività (subtotali). Una controparte senza documenti non compare né nella graduatoria né nello scadenzario (è in ATT-3, non qui). Una partita chiusa non compare in graduatoria: è nella sezione «Partite chiuse nel mese» se `paid_on` è nel mese di calendario di `as_of`, altrimenti è fuori pagina (lo storico completo è in ATT-3 per controparte e in ATT-2 per documento). ATT-4 è sola lettura in v1 (E6): non emette, non incassa, non annulla, non crea partite; l'incasso avviene in ATT-2 (`pay_invoice`, invariato) e dopo l'incasso la partita sparisce dalla graduatoria e compare fra le chiuse.

**Formule (ordine fissato, un solo senso).** Siano `D` le fatture con `issued_on <= as_of` (stessa regola di ATT-2/ATT-3). Per ogni documento in `D`: `incassato` = l'intero importo se `status = Paid`, altrimenti 0 (nel dominio attuale `pay_invoice` chiude solo per intero); `residuo = importo − incassato` (mai negativo). Per lato (in v1 solo «da incassare»): `emesso = Σ importi`; `incassato = Σ importi delle pagate`; `residuo = Σ residui delle aperte`; `scaduto = Σ residui delle scadute`; `in_scadenza_30 = Σ residui con due_on ∈ [as_of, as_of + 30 giorni]` (finestra chiusa, correzione ATT-2 §15.2); `oltre_30 = Σ residui con due_on > as_of + 30 giorni`. Le tre partizioni del residuo sono disgiunte e coprono tutto il residuo. Graduatoria (E4): una riga per partita aperta (non per controparte); ordinamento di default per residuo decrescente; a pari residuo la scadenza più vicina, poi il numero di documento (ordine totale, deterministico); alternativa «per scadenza» (più urgente prima: scadute per giorni di ritardo decrescenti, poi `due_on` crescente). Quote: `quota_residuo(partita) = residuo(partita) / residuo(totale del lato)`, in `Decimal`, arrotondata half-even a 2 decimali solo sul valore esposto; assente se il denominatore è zero (mai 0 % fittizio); 0,00 % quando la riga è zero ma il totale è > 0; la somma delle quote arrotondate non è forzata a 100,00 % (può scostarsi di 0,01 per arrotondamento). Scadenzario (E5): una riga per data di scadenza delle partite aperte, in ordine di data crescente; per ogni data incassi attesi = Σ residui delle partite aperte con quella scadenza sul lato «da incassare» e pagamenti attesi = Σ residui sul lato «da pagare» — due colonne separate, **nessun saldo netto per data** (E10). Le voci programmate non entrano nello scadenzario: sono flussi attesi, non debiti/crediti verso una controparte. Mese di calendario di `as_of`: `emesse_nel_mese = Σ importi dei documenti con issued_on nel mese`; `incassate_nel_mese = Σ importi dei documenti con paid_on nel mese`; partite chiuse nel mese = documenti con `paid_on` nel mese (con `entry_id` e conto). Tutti i totali sono in valuta base, convertiti al giorno di emissione (`to_base` su `issued_on`, come `billing()`, `documents_overview` e `counterparties_overview`). Residuo medio per partita aperta = residuo / partite aperte, arrotondato half-even al centesimo (media intera in centesimi); assente senza partite aperte.

**Collegamento partita ↔ movimento (E7, decisa al checkout, da confermare).** Fattura → movimento: `Invoice.entry_id` è valorizzato da `pay_invoice_inner` con `mark_invoice_paid`; una fattura aperta ha `entry_id = None` (la partita aperta non ha ancora movimenti collegati). Movimento → fattura: solo per ricerca inversa (la `JournalEntry` non ha campo fattura; la ricerca è per scansione delle fatture su `entry_id`). Il conto di incasso/pagamento è la prima riga della scrittura collegata (il conto patrimoniale del transfer di `pay_invoice_inner`); assente se la scrittura non esiste più. Il `payee_id` impostato da `pay_invoice_inner` col nome del cliente è un collegamento per nome, non per identificativo: due omonimi restano due partite distinte e la pagina non usa il nome per raggruppare.

**Raccordi (E12, decisa al checkout, da confermare).** `Σ residui della graduatoria = outstanding` di `documents_overview` allo stesso `as_of` e = `Σ residui per cliente` di `counterparties_overview`; `Σ residui dello scadenzario (per lato) = residuo del lato`; `Σ scaduti della graduatoria = overdue` di `documents_overview`; `incassate nel mese = incassate nel mese` di ATT-2 e di ATT-3 = `paid_in_period` di ATT-1 quando il periodo è il mese di calendario e il pagamento è un movimento di attività. La pagina dichiara i raccordi («già compreso nei totali di ATT-2/ATT-3») invece di sommare le cifre.

**Ciò che NON esiste in v1 (dichiarato in `missing`).** Lato «da pagare» (E2): non esiste anagrafica fornitori né fattura passiva; la scheda Da pagare è vuota. La decisione sul perimetro della fattura passiva (documento gestionale speculare alla fattura attiva con numero del fornitore, o partita aperta senza documento) e la migrazione v19 spettano solo a Riccardo: fino ad allora sono blocchi nominati (eredità di E2/E3 di ATT-3 ed E5 di ATT-2), e il blocco E5 di ATT-2 resta aperto per la quarta voce consecutiva. Partite aperte non documentali (E3): non esiste alcun tipo nel dominio — voci programmate, prestiti e crediti valutati non sono partite aperte (non hanno controparte, scadenza di debito o chiusura per incasso) e non sono riclassificati; che cos'è una partita aperta senza documento, chi la registra e quando si chiude è una decisione di modello di solo Riccardo, con migrazione v19/v20. Pagamenti parziali e annullate assenti finché E2/E4 di ATT-2 non sono approvate (i residui sono allora interi o zero). Niente IVA né imponibile (E13). Da incassare e da pagare non si compensano mai: nessun totale netto esposto, né per lato né per data (E10).

Invarianti: `emesso = incassato + residuo` per lato; `residuo = scaduto + in_scadenza_30 + oltre_30` per lato; `Σ graduatoria = residuo del lato`; `Σ scadenzario (per lato) = residuo del lato`; `Σ righe = totale del lato` per ogni totale; `residuo >= 0` sempre; una partita non compare in due partizioni del residuo né in due date dello scadenzario; una fattura emessa dopo `as_of` non cambia nessun totale; una controparte senza documenti non compare in graduatoria né in scadenzario; `residuo totale = 0 ⇒ quota assente`; `due_on = as_of ⇒ non scaduta`; `due_on = as_of + 30 ⇒ in scadenza`, `due_on = as_of + 31 ⇒ oltre`; da incassare e da pagare non si compensano mai; l'ordinamento non cambia i totali; la somma delle quote arrotondate può scostarsi di 0,01.

**Golden A (graduatoria e scadenzario, `as_of` 2026-11-30).** Stessa lista unica di 7 documenti del golden A di ATT-2/ATT-3, più un cliente in anagrafica senza documenti («Studio Neri», assente da graduatoria e scadenzario): 2026-0008 Rossi 1.500,00 € pagata 2026-10-15; 2026-0009 Rossi 2.400,00 € pagata 2026-11-03; 2026-0011 Rossi 1.850,00 € aperta, scaduta (5 gg); 2026-0012 Bianchi 720,00 € aperta; 2026-0013 Verdi 1.240,00 € aperta; 2026-0014 Azzurra 980,00 € aperta, oltre 30 gg; 2026-0015 privato 500,00 € aperta, personale. Da incassare (residuo) 5.290,00 € (5 partite aperte); emesso 9.190,00 € (7 doc); incassato 3.900,00 € (2 doc chiuse); di attività: residuo 4.790,00 €. Di cui scaduto 1.850,00 € (1 partita, 5 giorni di ritardo, Rossi); in scadenza 30 giorni 2.460,00 € (3 partite: 720 + 1.240 + 500); oltre 30 giorni 980,00 € (1 partita). Emesse nel mese (novembre) 3.440,00 € (4 doc); incassate nel mese 2.400,00 € (1 doc: 2026-0009). Debitori con partite aperte 5; residuo medio per partita aperta 1.058,00 € (5.290 / 5). Graduatoria debitori (residuo decrescente): Rossi 1.850,00 € (34,97 %); Verdi 1.240,00 € (23,44 %); Azzurra 980,00 € (18,53 %); Bianchi 720,00 € (13,61 %); privato 500,00 € (9,45 %); somma delle quote 100,00 %. Graduatoria per scadenza (alternativa): Rossi (25/11, scaduta 5 gg); Bianchi (06/12, fra 6 gg); privato (10/12, fra 10 gg); Verdi (20/12, fra 20 gg); Azzurra (15/01/2027, fra 46 gg). Scadenzario: 25/11 1.850,00 € (scaduta); 06/12 720,00 €; 10/12 500,00 €; 20/12 1.240,00 €; 15/01/2027 980,00 €; somma 5.290,00 € = residuo. Partite chiuse nel mese: 1 (2026-0009, pagata 2026-11-03; la 2026-0008 è stata pagata in ottobre). Lato «da pagare»: 0,00 €, 0 partite (dichiarato, non nascosto). Identità: 3.900,00 + 5.290,00 = 9.190,00 €; 1.850,00 + 2.460,00 + 980,00 = 5.290,00 €. Raccordi: Σ graduatoria = outstanding ATT-2 5.290,00 €; Σ scadenzario = residuo 5.290,00 €; Σ residui per cliente (ATT-3) = 5.290,00 €. Esclusa (verificata contro tutte le finestre): fattura 2026-0016, 999,00 €, emessa 2026-12-05 (dopo `as_of`): se contata, l'emesso diventerebbe 10.189,00 €, il residuo 6.289,00 €, l'in-scadenza 3.459,00 €. Seed live (stessi 3 documenti del seed, `today` fisso 2026-11-30): da incassare 3.810,00 €, scaduto 1.850,00 €, in scadenza 1.960,00 €, oltre 0,00 €; graduatoria Rossi 1.850,00 € (48,56 %), Verdi 1.240,00 € (32,55 %), Bianchi 720,00 € (18,90 %); somma delle quote arrotondate 100,01 % — scostamento di 0,01 per arrotondamento, dichiarato e non forzato.

**Golden B (nessuna partita aperta).** Nessun documento, nessuna partita: da incassare 0,00 €, emesso 0,00 €, incassato 0,00 €, scaduto 0,00 €, in scadenza 0,00 €, oltre 0,00 €; conteggi tutti 0; da pagare 0,00 €; graduatorie vuote; scadenzario vuoto; quota del residuo assente (non 0 %); `empty = true`.

**Golden C e D (modello PROPOSTO, non implementato in v1 — documentazione di estensioni future, valori verificati in Python con Decimal a 28 cifre, half-even).** C (fornitori e fatture ricevute, richiede E2 — stessi numeri del golden C di ATT-3): da pagare 4.050,00 € (3 partite aperte); ricevute emesse 4.850,00 € (4 doc); pagato 800,00 € (1 doc); scaduto 1.200,00 € (Beta, 10 gg), in scadenza 2.500,00 €, oltre 350,00 €; ricevute nel mese 3.650,00 €, pagate nel mese 800,00 €; graduatoria creditori: Gamma 2.500,00 € (61,73 %), Beta 1.200,00 € (29,63 %), Delta 350,00 € (8,64 %); scadenzario pagamenti: 20/11 1.200,00 €, 18/12 2.500,00 €, 01/02/2027 350,00 €. Nessuna compensazione: da incassare (golden A) 5.290,00 € e da pagare 4.050,00 € restano due totali separati; la differenza 1.240,00 € non è un totale esposto. D (parziale + multivaluta + partite non documentali, richiede E4 di ATT-2 ed E3): versamento parziale di 850,00 € sulla 2026-0011 → residuo 1.000,00 €, resta scaduta (5 gg); fattura 2026-0040 «Global Parts LLC» 1.000,00 USD a tasso fisso di fixture 0,92 = 920,00 €; partite non documentali «Anticipo cliente Alfa» 400,00 € (scadenza 2026-12-15) e «Rimborso atteso Beta» 600,00 € (scadenza 2027-02-10). Emesso documenti 10.110,00 € (9.190 + 920); incassato documenti 4.750,00 € (3.900 + 850); residuo documenti 5.360,00 €; scaduto documenti 1.000,00 €, in scadenza documenti 3.380,00 €, oltre documenti 980,00 €; non documentali 1.000,00 € (400 in scadenza, 600 oltre); da incassare totale 6.360,00 €, scaduto 1.000,00 €, in scadenza 3.780,00 €, oltre 1.580,00 €; emesse nel mese 4.360,00 €, incassate nel mese 3.250,00 €; partite aperte 8 (6 documentali + 2 non documentali); graduatoria: Verdi 1.240,00 € (19,50 %), Rossi 1.000,00 € (15,72 %), Azzurra 980,00 € (15,41 %), Global 920,00 € (14,47 %), Bianchi 720,00 € (11,32 %), Beta 600,00 € (9,43 %), privato 500,00 € (7,86 %), Alfa 400,00 € (6,29 %); somma 100,00 %. Divergenza col dominio attuale: 1.070,00 € = 920 (USD) + 1.000 (non-doc) − 850 (versamento parziale) — la misura di ciò che E3 (ed E4 di ATT-2) cambiano.

## 16. Simulatore «se vendo oggi» (FIS-3)
La pagina risponde a una domanda sola: se vendessi oggi le posizioni aperte, quanto resterebbe dopo l'imposta stimata. Non è un ordine, non è una previsione e non applica il metodo fiscale per lotto: usa il costo che il registro dei lotti dichiara alla data.

Per ogni lotto aperto alla data `as_of` (quantità aperta > 0):
- valore di mercato = quantità aperta × prezzo dello strumento alla data, in valuta base al giorno; senza prezzo il lotto vale al costo e la riga lo dichiara;
- costo residuo = quantità aperta × costo unitario rettificato dagli split, in valuta base al giorno;
- risultato latente = valore di mercato − costo residuo (positivo = plusvalenza, negativo = minusvalenza).

Totali e imposta:
- plusvalenze latenti = somma dei risultati positivi; minusvalenze latenti = somma dei risultati negativi, riportata in positivo;
- base imponibile = plusvalenze latenti, **non** ridotte dalle minusvalenze latenti: una minusvalenza non realizzata non compensa, la compensazione vale solo sui realizzi;
- compensazione = minusvalenze riportabili degli anni precedenti ancora valide all'anno di `as_of`, consumate dalla più vecchia (stessa funzione `compensate` di §12);
- imposta stimata = aliquota della regola dell'anno × (plusvalenze latenti − compensazione), mai negativa;
- netto dopo l'imposta = valore di mercato totale − imposta stimata.

Senza regola fiscale **verificata** (ADR 0006) il motore espone righe, totali e basi, lascia compensazione, imposta e netto vuoti e dichiara la regola «non verificata».

### Golden 16.1 — imposta e netto su un lotto
Un lotto aperto di 10 quote, costo unitario 50,00 € (costo residuo 500,00 €), prezzo alla data 60,00 €: valore di mercato 600,00 €, risultato latente +100,00 €. Minusvalenza riportabile dell'anno precedente: 30,00 €. Aliquota 26 %.
- base imponibile = 100,00 − 30,00 = 70,00 €
- imposta stimata = 70,00 × 0,26 = 18,20 €
- netto dopo l'imposta = 600,00 − 18,20 = 581,80 €

Verifica indipendente: 600,00 − 500,00 = 100,00; 70 × 26 / 100 = 18,20; 600,00 − 18,20 = 581,80. Con la regola non verificata gli stessi dati mostrano 600,00 € di valore, 100,00 € di latente e nessuna imposta.

## 17. Prospetto di supporto alla dichiarazione (FIS-4)
La pagina non calcola nulla di nuovo: prende le basi del quadro dell'anno (§13) e le righe delle plusvalenze realizzate (§14) e le dispone per quadro, con la riga occupata da ogni numero, l'elenco delle minusvalenze riportabili con l'anno di scadenza e i dati mancanti. Il prospetto è un orientamento alla compilazione: non è un modello, non è una dichiarazione e non sostituisce il commercialista.

Righe, nell'ordine:
- **RL — redditi diversi**: plusvalenze realizzate nell'anno, minusvalenze realizzate nell'anno, saldo realizzato, minusvalenze degli anni precedenti compensate (disponibili a inizio anno meno residue dopo la compensazione);
- **RM — redditi di capitale**: proventi da capitale incassati;
- **RW — attività finanziarie**: prodotti finanziari alla data, di cui con domicilio fiscale estero, IVAFE stimata;
- **IM — imposte**: imposta sulle plusvalenze, imposta di bollo, totale delle imposte stimate.

Ogni importo viene dai due report: il prospetto somma e riordina, non ricalcola. Senza regola fiscale **verificata** (ADR 0006) le imposte, l'IVAFE e la compensazione restano assenti, la pagina lo dichiara e la colonna degli importi è vuota per quelle righe.

### Golden 17.1 — prospetto di un anno
Lotto di 20 quote a 50,00 € (1.000,00 €), 10 quote vendute il 2026-05-04 con incasso di 600,00 €, prezzo alla data 60,00 € (restano 10 quote), nessun provento. Aliquota 26 %, bollo 0,20 %.
- RL plusvalenze = 600,00 − 500,00 = 100,00 €; minusvalenze = 0,00 €; saldo realizzato = 100,00 €; pregresse compensate = 0,00 €
- RM proventi = 0,00 €
- RW prodotti finanziari = 10 × 60,00 = 600,00 €; di cui estero = 0,00 €; IVAFE = 0,00 €
- IM imposta plusvalenze = 100,00 × 0,26 = 26,00 €; bollo = 600,00 × 0,002 = 1,20 €; totale = 27,20 €

Verifica indipendente: 10 × 60 = 600; 600 − 500 = 100; 100 × 26 / 100 = 26; 600 × 0,2 / 100 = 1,2; 26 + 1,2 = 27,2. Con la regola non verificata restano saldo 100,00 € e prodotti 600,00 €, senza imposte né compensazione.

## 18. Debiti e prestiti (PAT-6)
La pagina risponde a due domande insieme: quanto resta da pagare oggi, e come cambia il piano se estinguo una parte o se il tasso si muove. **Non introduce formule nuove**: usa il piano di ammortamento alla francese di §10 (`amortize`), l'estinzione anticipata (`early_repayment`) e il reset del tasso (`rate_reset`); il motore nuovo conta soltanto le rate scadute e dispone gli esiti.

Input: un prestito dell'archivio (capitale, TAN annuo, numero di rate, data della prima rata) e la data scelta `as_of`. Le rate sono mensili, in valuta base, con la stessa rata costante di §10.

Stato alla data:
- una rata è **pagata** quando la sua scadenza è minore o uguale a `as_of` (stessa regola di `loan_dto`);
- rate pagate = conteggio delle rate con scadenza ≤ `as_of`; rate che restano = rate del piano − pagate;
- **residuo** = saldo del piano dopo l'ultima rata pagata (capitale intero se nessuna rata è pagata, zero a prestito finito);
- interessi pagati = somma degli interessi delle rate pagate; interessi che restano = somma degli interessi delle rate future; i due importi sommano sempre agli interessi totali del piano;
- prossima rata = prima scadenza successiva a `as_of`, con il suo importo; senza rate future il prestito è **estinto**;
- totale dei debiti = somma dei residui dei prestiti non estinti; rata mensile complessiva = somma delle rate dei prestiti non estinti.

Estinzione anticipata parziale, applicata alla rata successiva (le rate pagate non si toccano):
- importo versato > 0 e minore del residuo, altrimenti la richiesta è rifiutata;
- residuo prima = saldo dopo l'ultima rata pagata; nuovo piano = `early_repayment` sul residuo con due modi: **durata più corta** (stessa rata, meno rate) o **rata più bassa** (stesse rate che restavano, rata minore);
- interessi risparmiati = interessi che restavano − interessi del nuovo piano, mai negativi per costruzione; differenza di rata = rata nuova − rata del piano.

Tasso variabile (reset), applicato alla rata successiva:
- nuovo TAN annuo in punti percentuali, maggiore di zero e al massimo 100;
- nuovo piano = `rate_reset` sul residuo per le rate che restavano, con la stessa data di prima rata;
- differenza di rata = rata nuova − rata del piano; differenza di interessi = interessi nuovi − interessi che restavano (positiva = più cari).

Fuori da questa voce: le commissioni e le spese di apertura, i piani a tasso misto o indicizzato. La surroga completa e il confronto tra estinguere e investire sono coperti da PIA-7 (DOMAIN §10.3). La pagina dichiara queste assenze fra i dati mancanti.

### Golden 18.1 — stato e estinzione a tasso zero
Prestito di 1.200 € in 12 rate mensili a TAN 0 %, prima rata 2026-01-01: rata 100,00 €, interessi totali 0,00 €. Data scelta 2026-04-30.
- rate pagate = 4 (gennaio–aprile), rate che restano = 8
- residuo = 1.200,00 − 4 × 100,00 = 800,00 €; interessi pagati 0,00 €; interessi che restano 0,00 €
- prossima rata = 2026-05-01, 100,00 €

Estinzione di 300,00 € versati con la rata di maggio:
- residuo prima = 800,00 €, residuo dopo = 500,00 €
- **durata più corta**: rata 100,00 €, 5 rate (500,00 / 100,00), interessi risparmiati 0,00 €
- **rata più bassa**: 500,00 / 8 = 62,50 € per 8 rate, differenza di rata −37,50 €

Verifica indipendente: 4 × 100 = 400; 1.200 − 400 = 800; 800 − 300 = 500; 500 / 100 = 5 rate; 500 / 8 = 62,50; 62,50 − 100,00 = −37,50.

### Esempio 18.2 — reset del tasso (Golden 10.1)
Mutuo di 100.000 € a TAN 3,6 % in 240 rate, prima rata 2026-01-01: rata 585,11 €, interessi della prima rata 300,00 €. Dopo 12 rate pagate:
- residuo = saldo del piano dopo la dodicesima rata; gli interessi pagati più gli interessi che restano valgono gli interessi totali del piano;
- reset al 5 % sul residuo per le 228 rate che restano: rata nuova più alta della precedente e interessi nuovi maggiori di quelli che restavano, cioè il debito costa di più;
- reset al 2 %: rata nuova più bassa e interessi nuovi minori.
Il calcolo del nuovo piano è lo stesso `rate_reset` di §10: cambiano solo il tasso e il residuo di partenza, non la formula.

## 19. Copertura assicurativa (INV-6)
La pagina non vende e non consiglia polizze: calcola tre bisogni dai dati dell'archivio, confronta i capitali delle polizze registrate e mostra la lacuna. Senza una polizza in archivio il bisogno resta **scoperto**: nessun valore è stimato.

Bisogni, alla data `as_of` e in valuta base:
- **invalidità** = 5 anni di spese essenziali degli ultimi 12 mesi (`expenses_overview(...).essential_total`);
- **vita** = debiti residui dei prestiti non estinti (`debt_position` di §18) + 1 anno di spese essenziali;
- **responsabilità civile** = massimale di riferimento **1.000.000 €** dichiarato, non un dato dell'utente.

Copertura e lacuna:
- una polizza è **attiva** quando `starts_on ≤ as_of` e (`expires_on` assente oppure `expires_on ≥ as_of`);
- copertura del tipo = somma dei capitali delle polizze attive di quel tipo, nella valuta base;
- **lacuna** = bisogno − copertura, mai negativa; lo stato è `coperto` (lacuna 0), `parziale` (copertura > 0 e lacuna > 0) oppure `scoperto` (copertura 0);
- premi annui = somma dei premi delle polizze attive, tutte le tipologie; `lacune` = numero di bisogni con lacuna positiva.

Le polizze sono un archivio dell'utente (`insurance_policy`, schema v15): tipo (`invalidity`, `life`, `liability`, `home`, `other`), assicuratore, capitale, premio annuo, decorrenza, scadenza, nota. La pagina le registra e le cancella; ogni scrittura passa dalla foto dell'archivio (`snapshot_command`).

Fuori da questa voce: franchigie, massimali per sinistro, polizze collettive, rivalutazione del capitale, adeguamento all'inflazione e suggerimenti su quali polizze comprare. La pagina dichiara queste assenze fra i dati mancanti.

### Golden 19.1 — bisogni, copertura e lacuna
Spese essenziali annuali 24.000,00 €, debiti residui 8.000,00 €, una polizza vita attiva con capitale 20.000,00 € e premio 300,00 €, una polizza casa scaduta (non conta).
- invalidità = 5 × 24.000,00 = **120.000,00 €**, copertura 0,00 → **scoperta**
- vita = 8.000,00 + 24.000,00 = **32.000,00 €**, copertura 20.000,00 → lacuna **12.000,00 €**, stato `parziale`
- responsabilità civile = **1.000.000,00 €**, copertura 0,00 → **scoperta**
- premi annui = **300,00 €** (la polizza scaduta non entra); lacune = **2**

Verifica indipendente: 5 × 24.000 = 120.000; 8.000 + 24.000 = 32.000; 32.000 − 20.000 = 12.000; premi 300,00; lacune 2 (invalidità e responsabilità civile).

## 20. Costi e impatto composto (INV-7)
La pagina risponde a «Quanto mi costa investire?» con i costi annui noti del portafoglio alla data e, quando l'utente sceglie un rendimento lordo ipotetico, con l'impatto composto su 10, 20 e 30 anni. Nessuna stima: gli strumenti senza TER sono esclusi da media ponderata e totale e dichiarati; il bollo è calcolato solo con una regola fiscale verificata (ADR 0006).

Costo TER annuo per strumento:
- costo TER annuo = valore × TER (§4), con arrotondamento half-even all'ultimo passaggio;
- TER medio ponderato = Σ costo TER / Σ valore coperto, solo sul valore coperto; assente senza TER;
- copertura TER = valore coperto / valore totale; il valore non coperto è esposto e il dettaglio è nei dati mancanti.

Commissioni annue note:
- somma delle commissioni registrate negli ultimi 12 mesi che terminano alla data, una sola volta per scrittura (`entry_id`), in valuta base alla data del movimento — la stessa somma di `period_performance.fees` sullo stesso intervallo;
- il periodo è esposto (`fees_period`) e mostrato in pagina.

Bollo:
- base = valore dei prodotti finanziari alla data (stessa base di FIS-1); bollo = base × aliquota, solo con regola verificata;
- senza regola verificata il bollo è assente, il totale annuo è dichiarato parziale e la riga è nei dati mancanti; il seed non verificato non è mai usato come imposta calcolata.

Costo totale annuo noto = costo TER + commissioni + bollo (se presente). Costo annuo in frazione `c` = costo totale annuo noto / valore del portafoglio.

Impatto composto (capitalizzazione annua, costi a fine anno; il costo è modellato come riduzione del rendimento annuo):
- valore finale lordo: `V_lordo(n) = V0·(1+g)^n + C·((1+g)^n − 1)/g` se `g ≠ 0`, altrimenti `V0 + C·n`;
- valore finale netto: `V_netto(n) = V0·(1+g−c)^n + C·((1+g−c)^n − 1)/(g−c)` se `g−c ≠ 0`, altrimenti `V0 + C·n`;
- costo composto (drag) = `V_lordo(n) − V_netto(n)`;
- costo semplice cumulato = costo annuo × `n`, solo come confronto didattico.
- `V0` = valore attuale del portafoglio; `C` = versamento annuo futuro a fine anno (default 0 €); `g` = rendimento lordo ipotetico scelto dall'utente, senza default: se vuoto, la sezione impatto è assente con la spiegazione «scegli un rendimento lordo ipotetico». Etichetta fissa: «scenario simulato, non previsione».

Fuori da questa voce: adeguamento all'inflazione, imposte sulle plusvalenze nell'impatto, IVAFE (resta in FIS-1), variazione del TER nel tempo, commissioni future (quelle note sono storiche: il loro inserimento in `c` è un'ipotesi dichiarata), suggerimenti su strumenti a basso costo.

### Golden 20.1 — costi e impatto composto
Portafoglio alla data, valuta base EUR, nessun versamento futuro (`C = 0`), rendimento lordo ipotizzato `g = 5,00 %` (ipotesi di esempio, non raccomandazione):

| Strumento | Valore | TER | Costo TER annuo |
|---|---:|---:|---:|
| A — ETF azionario | 60.000,00 € | 0,20 % | 60.000 × 0,0020 = **120,00 €** |
| B — ETF obbligazionario | 30.000,00 € | 0,10 % | 30.000 × 0,0010 = **30,00 €** |
| C — Azione singola | 10.000,00 € | assente | — (non coperto) |
| **Totale** | **100.000,00 €** | — | **150,00 €** |

- Valore coperto: 90.000,00 €; **copertura TER = 90.000 / 100.000 = 90,00 %**.
- **TER medio ponderato (sul coperto) = 150,00 / 90.000 = 0,1667 %**.
- Commissioni annue note (ultimi 12 mesi, esempio): **45,00 €**.
- Bollo: regola **non verificata** → **non disponibile** (nessun importo inventato).
- Costo totale annuo noto: 150,00 + 45,00 = **195,00 €** (parziale, senza bollo); `c = 195 / 100.000 = 0,195 %`; rendimento netto `g − c = 4,805 %`.

Impatto composto (`V0 = 100.000 €`, `g = 5,00 %`, `c = 0,195 %`, `C = 0`):

| Orizzonte | Valore finale lordo | Valore finale netto | Costo composto (drag) | Costo semplice cumulato |
|---:|---:|---:|---:|---:|
| 10 anni | 162.889,46 € | 159.889,53 € | **2.999,93 €** (1,84 % del lordo) | 1.950,00 € |
| 20 anni | 265.329,77 € | 255.646,61 € | **9.683,16 €** (3,65 % del lordo) | 3.900,00 € |
| 30 anni | 432.194,24 € | 408.752,17 € | **23.442,07 €** (5,42 % del lordo) | 5.850,00 € |

Passaggi (10 anni): `1,05^10 = 1,6288946…` → lordo `100.000 × 1,6288946 = 162.889,46 €`; `1,04805^10 = 1,5988953…` → netto `159.889,53 €`; drag `162.889,46 − 159.889,53 = 2.999,93 €`. Verifica indipendente in Python (Decimal, precisione 28, + controllo float): stessi valori al centesimo.

**Ramo illustrativo con bollo verificato** (solo per mostrare l'effetto del cancello; non è il golden principale perché oggi la regola non è verificata): bollo `100.000 × 0,20 % = 200,00 €`; costo annuo `395,00 €`; `c = 0,395 %`; netto `4,605 %`; finali netti **156.864,42 € / 246.064,45 € / 385.987,57 €**; drag **6.025,05 € / 19.265,32 € / 46.206,67 €**.

## 21. Profilo investitore (INV-11)
La pagina risponde a «Che investitore sono, e il mio portafoglio gli somiglia?» con un questionario di autovalutazione in stile MiFID II, un punteggio per dimensione e un confronto descrittivo con la volatilità e l'allocazione effettive. **Non** è una valutazione di adeguatezza/appropriatezza svolta da un intermediario e va etichettata così; non contiene giudizi «adatto/non adatto» né indicazioni di acquisto o vendita. Se il prodotto verrà distribuito: far valutare a un legale il rischio di qualificazione come consulenza (Gate L).

### Questionario v1
12 domande, 4 opzioni ciascuna (0–3 punti). Le domande e i testi vivono nel motore (`cifra-plan/src/profile.rs`, `QUESTIONS`); l'interfaccia li riceve, non li hard-coda.

| ID | Dimensione | Domanda | Opzioni (punti) |
|---|---|---|---|
| q01 | capacità | Per quanto tempo puoi lasciare investito questo denaro senza averne bisogno? | Meno di 1 anno (0) · 1–3 anni (1) · 3–10 anni (2) · Oltre 10 anni (3) → anni rappresentativi 0 / 2 / 7 / 20 |
| q02 | capacità | Quanti mesi di spese hai in liquidità disponibile? | Meno di 1 mese (0) · 1–3 mesi (1) · 3–6 mesi (2) · Oltre 6 mesi (3) |
| q03 | capacità | Quale perdita sul patrimonio investito potresti sopportare senza cambiare i tuoi piani? | Nessuna (0) · Fino al 10 % (1) · Fino al 25 % (2) · Oltre il 25 % (3) → perdita sopportabile 0 % / 10 % / 25 % / 50 % del patrimonio netto |
| q04 | capacità | Quanto è stabile il tuo reddito? | Instabile o insufficiente (0) · Variabile (1) · Stabile (2) · Stabile, con risparmio regolare (3) |
| q05 | propensione | Se il tuo portafoglio perdesse il 10 % in un anno, cosa faresti? | Venderei tutto (0) · Venderei in parte (1) · Terrei tutto (2) · Comprerei ancora (3) |
| q06 | propensione | E se perdesse il 20 %? | Venderei tutto (0) · Venderei in parte (1) · Terrei tutto (2) · Comprerei ancora (3) |
| q07 | propensione | Quale coppia rendimento atteso / oscillazione sceglieresti? | 1 % con oscillazioni minime (0) · 3 % con oscillazioni moderate (1) · 5 % con oscillazioni ampie (2) · 7 % o più, con oscillazioni anche forti (3) |
| q08 | propensione | In un calo dei mercati in passato, come ti sei comportato? | Non ho mai investito (0) · Ho venduto (1) · Ho tenuto (2) · Ho comprato (3) |
| q09 | conoscenza | Quali strumenti hai già usato? | Nessuno (0) · Conto deposito o obbligazioni (1) · Fondi o ETF (2) · Azioni o derivati (3) |
| q10 | conoscenza | Da quanti anni investi? | Non ho mai investito (0) · Meno di 2 anni (1) · 2–5 anni (2) · Oltre 5 anni (3) |
| q11 | conoscenza | Quali nozioni conosci? | Nessuna (0) · Diversificazione (1) · Rischio/rendimento e inflazione (2) · Duration, volatilità, derivati (3) |
| q12 | obiettivo | Qual è l'obiettivo principale di questi investimenti? | Preservazione (tetto 2) · Reddito (tetto 4) · Crescita (tetto 6) · Speculazione (tetto 7) |

### Punteggi per dimensione
Per dimensione con `n` domande e massimo `3n` punti: `punteggio = 1 + arrotonda(6 × punti / massimo)`, arrotondamento half-away-from-zero, clamp 1–7. Capacità: q01–q04 (max 12). Propensione: q05–q08 (max 12). Conoscenza: q09–q11 (max 9). Livello di conoscenza `L` (0–4) = `arrotonda(4 × (q09+q10+q11) / 9)`; vale per azioni, obbligazioni e fondi; per gli strumenti complessi vale solo se q09 = 3 («Azioni o derivati»), altrimenti 0.

### Livello del profilo
Il questionario alimenta il motore MiFID esistente (`analyze_mifid`): orizzonte da q01, tolleranza = punteggio di propensione, perdita sopportabile = percentuale q03 × patrimonio netto (half-even), obiettivo da q12, conoscenze da `L`. Il livello (1–7) è il minimo fra tolleranza, capacità finanziaria, orizzonte, obiettivo e conoscenze. Etichette descrittive a 5 livelli: 1–2 **Prudente**, 3 **Conservatore**, 4–5 **Bilanciato**, 6 **Dinamico**, 7 **Aggressivo**.

### Fasce di volatilità compatibile (assunzioni dichiarate, non SRI del KID)
| Livello | Fascia di volatilità annua |
|---|---|
| 1 | [0 %, 3 %) |
| 2 | [3 %, 6 %) |
| 3 | [6 %, 9 %) |
| 4 | [9 %, 13 %) |
| 5 | [13 %, 17 %) |
| 6 | [17 %, 22 %) |
| 7 | [22 %, ∞) |

### Coerenza con il portafoglio reale
- **Volatilità:** volatilità annua effettiva da `market_risk` (§8, ultimi 36 mesi, almeno 6 campioni). Sotto 6 campioni è assente e lo stato è `non_calcolabile`. Altrimenti: sotto la fascia → `sotto_fascia`; dentro → `in_fascia`; sopra → `sopra_fascia`. Frase: «la volatilità storica del tuo portafoglio è X; il tuo profilo indica Y–Z».
- **Allocazione:** peso azionario effettivo = fetta `Azioni` della dimensione `asset_class` di `allocation_report` (§7); target = riga `Azioni` dell'allocazione target del motore MiFID. Scostamento = effettivo − target. `|scostamento| ≤ 5 pp` → `in_linea`; 5–15 pp → `sopra` / `sotto`; oltre 15 pp → `molto_sopra` / `molto_sotto`. Senza fetta `Azioni` il peso è 0 e la riga è nei dati mancanti (gli ETF senza classe dichiarata non contano come azioni: limite dichiarato, mai stimato).
- **Esito complessivo:** `coerente` (misure calcolabili in fascia/in linea), `scostamenti` (almeno una fuori), `non_verificabile` (portafoglio vuoto o nessuna misura calcolabile).

### Persistenza
Risposte datate e versionate (`investor_profile_response`, schema v16): una riga per compilazione con versione del questionario, data, risposte e livello calcolato alla data (istantanea storica, non ricalcolata). Promemoria di rivalutazione annuale: prossima revisione = ultima compilazione + 12 mesi.

### Golden 21.1 — questionario, livello e coerenza
Risposte (indici opzione): q01=3, q02=3, q03=3, q04=2, q05=2, q06=2, q07=2, q08=2, q09=2, q10=2, q11=2, q12=2. Fatti: patrimonio netto 190.861,53 €; reddito annuo 32.000,00 €; spese annue 23.960,25 €; riserva di liquidità 40.000,00 €. Portafoglio: un ETF azionario, 100 quote, prezzi di fine mese 100, 110, 99, 105, 96, 108, 112, 104, 118, 121, 117 (gen–nov 2026), valore finale 117.000,00 €.

| Voce | Valore |
|---|---:|
| Capacità (11/12) | **7** |
| Propensione (8/12) | **5** |
| Conoscenza (6/9) | **5** |
| Livello conoscenza L | **3** (media conoscenze 2,25 → tetto 5) |
| Perdita sopportabile (50 % × 190.861,53) | **95.430,76 €** (95.430,765 € → half-even 95.430,76 €; rapporto 0,49999997… < 0,50 → punteggio perdita 6) |
| Capacità finanziaria (ability_raw 6,40) | **6** (perdita 6, liquidità 7 con 20,03 mesi, reddito 6 con risparmio 25,12 %, orizzonte 7 con 20 anni) |
| **Livello del profilo** = min(5, 6, 6, 5, 7) | **5 — Bilanciato** |
| Fascia di volatilità del livello 5 | **[13 %, 17 %)** |
| Volatilità annua effettiva | **30,39 %** (rendimenti mensili +10,00 %, −10,00 %, +6,06 %, −8,57 %, +12,50 %, +3,70 %, −7,14 %, +13,46 %, +2,54 %, −3,31 %; media 1,92 %, sd campionaria 8,77 % × √12). Valore esatto 30,3918 %; mostrato come **30,4 %** (1 decimale, half-away). Nota: l'helper condiviso `percent()` tronca invece di arrotondare, quindi i campi di coerenza usano un arrotondamento esplicito a 1 decimale perché campo e frase devono coincidere. |
| Coerenza volatilità | **sopra_fascia** |
| Peso azionario effettivo | **100 %**; target livello 5 **65 %**; scostamento **+35 pp** → **molto_sopra** |
| Esito complessivo | **scostamenti** |

Verifica indipendente in Python (Decimal, precisione 28, + controllo float): stessi valori al centesimo e al punto. Passaggi volatilità: media mensile 1,9248 %; varianza campionaria con 9 gradi di libertà; sd 8,7733 %; × √12 = **30,3918 %**. Max drawdown della serie −12,73 %, peggior mese −10,00 % (coerenti col test di `risk.rs`).

## 22. Report ARC-1

La pagina «Report» (divisione Archivio) risponde a «Cosa posso stampare o inviare?» con cinque contenuti: trimestrale, annuale, patrimoniale, per il commercialista, personalizzato; PDF/Excel. Template T5 `Rendiconto`. La pagina è sola lettura: l'anteprima è tabellare, l'export scarica il file; nessun invio diretto, nessuna stampa diretta in v1.

### Formule

- **Conto economico del periodo** (`income_statement`, §7): `entrate = Σ importi (conto Income)` nel periodo; `uscite = Σ importi (conto Expense)`; `saldo = entrate − uscite`. I trasferimenti fra conti restano fuori (nessun posting Income/Expense). Gli storni conservano il segno: un rimborso riduce le uscite, uno storno di entrata riduce le entrate. `tasso_risparmio = saldo / entrate`, assente (non 0 %) se `entrate ≤ 0`. Intervallo inclusivo `[inizio, fine]` su `booked_on`; conversione in valuta base al giorno del movimento.
- **Confronto col periodo precedente** (`comparison_period`): mese intero → mese di calendario precedente; trimestre intero → trimestre precedente (Q1 → Q4 dell'anno prima); anno intero → anno precedente; intervallo libero → stessa durata immediatamente prima. `delta = corrente − precedente`; `delta% = delta / |precedente|`, assente se `precedente = 0`. Per il tasso di risparmio solo delta in punti percentuali, calcolato sulle frazioni non arrotondate e poi arrotondato.
- **Patrimoniale** (`net_worth_report`): `attività = liquidità + investito + altri_beni`; `patrimonio_netto = attività − passività` (passività esposte in positivo). `investito`: quantità lotti × ultimo prezzo noto alla data; senza prezzo si usa il costo unitario e la UI lo dichiara; lotti acquistati dopo `as_of` esclusi. `altri_beni`: valutazioni datate alla data. Confronto con la fine dell'anno precedente (`as_of` = 31/12 anno precedente); `delta` e `delta%` col criterio sopra. Quote: `quota_voce = voce / attività × 100`, assente se `attività = 0`. **La variazione del netto non è mai eguagliata al saldo del periodo**: comprende rivalutazioni, apporti e movimenti non economici; il report la mostra e la scompone, non la eguaglia al risparmio.
- **Per il commercialista**: riuso di `declaration_support` (§17), che riusa `annual_tax_report` e `realized_report` e non ricalcola. Il documento rende le stesse righe di FIS-4 (RL/RM/RW/IM), gli stessi riporti e la stessa regola con fonte e stato di verifica. Con regola seed non verificata (ADR 0006), imposte, IVAFE e compensazione restano assenti. Banner fisso: «stima di supporto, non una dichiarazione: verificare col commercialista».
- **Personalizzato**: intervallo libero `[inizio, fine]` con `inizio ≤ fine` (altrimenti rifiutato); sezioni selezionabili fra Riepilogo, Categorie, Beneficiari, Conti, Patrimoniale (alla fine dell'intervallo), Commercialista (solo se l'intervallo è un anno intero, altrimenti disabilitata con spiegazione). Almeno una sezione obbligatoria. Il confronto è la stessa durata immediatamente precedente.
- **Privacy Mode**: con importi oscurati l'export è spento (come FIS-4). **Raccordi**: i totali ATT-1/2/3/4 e FIS-1/2/4 restano quelli delle loro pagine; ARC-1 li dichiara, non somma cifre già totalizzate altrove. Da incassare e da pagare non si compensano mai.

### Golden 22.1 — trimestrale Q4 2026 vs Q3 2026

Entrate per mese Q4: 2.822,00 € × 3. Uscite Q4: 1.585,50 + 1.585,25 + 1.585,50 €. Q3: entrate 2.817,00 + 2.817,50 + 2.817,50 €; uscite 1.620,00 € × 3. Categorie Q4: Casa 2.850,00 €; Spesa 1.321,25 €; Stipendio 8.400,00 €. Giroconto 500,00 € escluso (trasferimento).

| Voce | Q4 2026 | Q3 2026 | Delta | Delta % |
|---|---:|---:|---:|---:|
| Entrate | **8.466,00 €** | 8.452,00 € | +14,00 € | +0,17 % |
| Uscite | **4.756,25 €** | 4.860,00 € | −103,75 € | −2,13 % |
| Saldo | **3.709,75 €** | 3.592,00 € | +117,75 € | +3,28 % |
| Tasso di risparmio | **43,82 %** | 42,50 % | +1,32 pp | — |

### Golden 22.2 — annuale 2026 vs 2025

Entrate 2026 per trimestre: 8.466,00 + 8.400,00 + 8.400,00 + 8.402,00 €. Uscite 2026: 4.756,25 + 4.780,00 + 4.790,00 + 4.800,00 €. Ottobre+novembre+dicembre = Q4 (8.466,00 / 4.756,25 €).

| Voce | 2026 | 2025 | Delta | Delta % |
|---|---:|---:|---:|---:|
| Entrate | **33.668,00 €** | 31.200,00 € | +2.468,00 € | +7,91 % |
| Uscite | **19.126,25 €** | 18.400,00 € | +726,25 € | +3,95 % |
| Saldo | **14.541,75 €** | 12.800,00 € | +1.741,75 € | +13,61 % |
| Tasso di risparmio | **43,19 %** | 41,03 % | +2,17 pp | — |

### Golden 22.3 — patrimoniale 31/12/2026 vs 31/12/2025

| Voce | 31/12/2026 | Quota | 31/12/2025 |
|---|---:|---:|---:|
| Liquidità | 42.350,75 € | 13,00 % | — |
| Investito | 98.400,00 € | 30,21 % | — |
| Altri beni | 185.000,00 € | 56,79 % | — |
| **Attività** | **325.750,75 €** | 100,00 % | 301.300,25 € |
| Passività | 142.300,50 € | — | — |
| **Patrimonio netto** | **183.450,25 €** | — | 169.120,00 € |

Delta netto: **+14.330,25 € (+8,47 %)**. Le quote sommano 100,00 % per costruzione dei valori.

### Golden 22.4 — personalizzato 15/11–15/12/2026 (31 giorni) vs 15/10–14/11/2026

| Voce | 15/11–15/12/2026 | 15/10–14/11/2026 | Delta | Delta % |
|---|---:|---:|---:|---:|
| Entrate | **2.900,00 €** | 2.850,00 € | +50,00 € | +1,75 % |
| Uscite | **1.234,56 €** | 1.100,00 € | +134,56 € | +12,23 % |
| Saldo | **1.665,44 €** | 1.750,00 € | −84,56 € | −4,83 % |
| Tasso di risparmio | **57,43 %** | — | — | — |

Confini: 14/11/2026 dentro il precedente e fuori dal libero; 15/11 e 15/12 dentro il libero; 16/12 fuori da entrambi. Durate: febbraio 2026 = 28 giorni; Q1 2026 = 90 giorni; Q4 2026 = 92 giorni.

### Golden 22.5 — caso vuoto

Entrate/uscite/saldo 0,00 €; tasso di risparmio assente (non 0 %); delta % con base zero assente; quota con denominatore zero assente; patrimonio netto 0,00 €.

### Golden 22.6 — per il commercialista

Riuso del Golden 17.1 (§17): RL saldo 100,00 €; RM proventi 0,00 €; RW prodotti 600,00 € (estero 0,00 €; IVAFE 0,00 €); IM imposta 26,00 €; bollo 1,20 €; totale 27,20 €. Raccordo FIS-2: saldo realizzato = RL saldo = 100,00 €. Con regola non verificata: imposte assenti, restano saldo e prodotti.

### Raccordi con ATT-1…ATT-4

I valori sono quelli dei golden §15, senza duplicarli: ATT-1 margine 4.100,00 € (64,06 %), outstanding 3.810,00 € = 1.850,00 + 1.960,00 €; ATT-2 emesso 9.190,00 € = incassato 3.900,00 € + residuo 5.290,00 €; residuo 5.290,00 € = scaduto 1.850,00 € + in scadenza 2.460,00 € + oltre 980,00 €; ATT-3/ATT-4 Σ residui 5.290,00 €, residuo medio 1.058,00 €. Le quote del residuo sul seed live sommano 100,01 % per arrotondamento half-even per riga (48,56 + 32,55 + 18,90): dichiarato, non forzato.

Verifica indipendente in Python (Decimal, half-even): `~/workspace/cifra-work/arc01_golden_verifica_coordinatore.py`, **86 controlli, 86 PASS** (ricalcolo da liste grezze di G1/G2/G3/G5/G6/G7/G8/G9/G4). Script del preparatore: `arc01_golden_verifica.py`, 116/116 PASS.

## 23. Cassaforte documenti (ARC-2)

La cassaforte conserva i file che non sono movimenti: contratti, polizze, rogiti, certificati, documenti fiscali. Ogni documento ha metadati dichiarati dall'utente (titolo, tipo, collegamento, data, scadenza, nota) e **un contenuto obbligatorio**. Il contenuto non viene mai mostrato nella pagina: si scarica su richiesta.

### 23.1 Modello e decisioni

- **Tipi** (elenco chiuso): `contract`, `policy`, `deed`, `certificate`, `tax`, `other`. I conteggi per tipo esistono anche a zero, così la tavola non cambia forma (E3).
- **Collegamento**: `none`, `account` (identificativo del conto), `property` (descrizione con cui l'immobile compare in archivio fra le valutazioni `Property`), `policy` (identificativo della polizza). Il collegamento è un riferimento reale, non testo libero (E1).
- **Date**: `issued_on` e `expires_on` sono facoltative; se entrambe presenti, la scadenza non può precedere la data del documento (E2).
- **Cifratura**: il contenuto è sigillato con la DEK dell'archivio, XChaCha20-Poly1305, nonce casuale di 24 byte. AAD = `cifra-vault-v1:<id>:<sha256>`: uno scambio di allegati fra due documenti viene rifiutato in apertura (E4).
- **Dimensione e impronta**: `size_bytes` e `sha256` sono calcolati sui byte reali dallo store, mai dichiarati (E5). Limite per file: **5 MiB** (`5.242.880` byte); un file vuoto è rifiutato.
- **Cancellazione**: metadati e contenuto spariscono insieme (`vault_blob` con `ON DELETE CASCADE`) (E6).

Formule:

```
giorni_alla_scadenza = expires_on − as_of                (assente senza scadenza)
stato = "expired"  se expires_on < as_of
      = "expiring" se 0 ≤ giorni_alla_scadenza ≤ 60
      = "current"  se giorni_alla_scadenza > 60
      = "undated"  se expires_on assente
ordine = stato (expired, expiring, current, undated)
       → giorni_alla_scadenza crescenti (i senza data in fondo)
       → titolo in minuscolo
```

Totali: numero di documenti, scaduti, in scadenza, correnti, senza data, senza collegamento, collegamenti non trovati, somma di `size_bytes`. Un documento con scadenza al giorno `as_of` è **in scadenza**, non scaduto.

### 23.2 Golden 23.1 — quattro documenti, quattro stati (as_of 10/12/2026)

| Documento | Tipo | Collegamento | Scadenza | Giorni | Stato | Byte |
|---|---|---|---|---:|---|---:|
| Contratto luce | contract | Conto `IT00-0000` | 30/11/2026 | −10 | scaduto | 3.000 |
| Certificato energia | certificate | nessuno | 15/01/2027 | +36 | in scadenza | 4.000 |
| Polizza vita | policy | Polizza `1111…1111` | 30/06/2027 | +202 | corrente | 2.000 |
| Rogito casa | deed | Immobile «Casa di Via Roma» | — | — | senza data | 1.000 |

Totali: **4 documenti**, 1 scaduto, 1 in scadenza, 1 corrente, 1 senza data, **1 senza collegamento**, 0 collegamenti mancanti, **10.000 byte**. L'ordine delle righe è quello della tabella; le righe per tipo sommano 4 documenti e 10.000 byte. Il collegamento all'immobile si risolve ignorando maiuscole e spazi («casa di via roma» → «Casa di Via Roma»).

### 23.3 Golden 23.2 — cassaforte vuota

`count` 0, tutti i totali 0, sei righe per tipo a zero, `empty` vero, `missing` = «La cassaforte è vuota: nessun contratto, polizza o rogito è stato allegato.» La pagina non mostra una tavola vuota ma la frase di vuoto con l'invito ad allegare.

### 23.4 Golden 23.3 — collegamento che non esiste più

Un documento collegato al conto `IT99-9999` (assente) resta in elenco: `link_missing` vero, `link_label` assente, `dangling` = 1, `missing` contiene «Collegamenti non trovati nell'archivio: 1 documenti restano senza nome.» Il documento non viene mai cancellato dal motore.

### 23.5 Verifica indipendente

I valori dei golden 23.1–23.3 sono ricalcolati a mano dai giorni di calendario (2026-12-10 → 2027-06-30 = 21 + 31 + 28 + 31 + 30 + 31 + 30 = **202 giorni**) e confermati dai test `cargo test -p cifra-plan --lib vault` (5 test), `-p cifra-store --lib vault` (6 test), `-p cifra-api --lib vault` (2 test) e dai 4 test del codec base64. La fixture della pagina (`DocumentVaultFixtures.ts`) usa cinque documenti con gli stessi stati, per coprire anche un tipo a zero.
## 24. Esporta e importa (ARC-3)

La pagina produce un **pacchetto** dell'archivio — un file `.cifraexp` sigillato — e lo reimporta in un altro archivio dopo un'anteprima che dice, prima di applicare, che cosa entra, che cosa resta com'è e che cosa viene saltato. Non è un backup: è un trasferimento dei dati, con i loro identificativi.

### 24.1 Modello e decisioni

- **Sezioni** (ordine fisso, anche a zero): `accounts` conti, `categories` categorie, `payees` beneficiari, `entries` movimenti con le loro righe, `securities` strumenti, `lots` lotti, `valuations` valutazioni del patrimonio, `policies` polizze. Il registro delle esportazioni **non** entra nel pacchetto (E1).
- **Formato del contenuto**: JSON con i tipi di dominio già serializzati, ogni sezione ordinata per identificativo. Due esportazioni degli stessi dati hanno lo stesso payload, quindi la stessa impronta (E2).
- **Contenitore** `CIFRAEXP`: marca (8 byte), versione (1 byte), lunghezza dell'intestazione (4 byte, little-endian), intestazione JSON **in chiaro** — formato, versione, modalità della chiave, data, valuta base, SHA-256 del payload, conteggi per sezione — e corpo sigillato con XChaCha20-Poly1305. L'intestazione dichiara i conteggi, mai il contenuto (E3).
- **Chiavi**: `archive` = DEK dell'archivio, AAD `cifra-export:archive:<sha256>`; il file si apre solo su **quello** archivio. `passphrase` = Argon2id (parametri salvati nell'intestazione, sale casuale) e stessa AEAD, AAD `cifra-export:passphrase:<sha256>`; serve almeno 8 caratteri. Nessun dato in chiaro arriva su disco (E4).
- **Importazione solo aggiuntiva** (E5): un identificativo già presente non viene toccato; un nome naturale già usato con un altro identificativo è un **conflitto di nome** e viene saltato, mai fuso.
- **Riferimenti mancanti** (E6): un movimento i cui conti non entrano (perché saltati o assenti) resta fuori; un lotto senza conto o strumento resta fuori. L'anteprima li conta in `orphan`, così `new` è esattamente ciò che verrà applicato.
- **Reversibilità** (E7): l'applicazione passa dalla foto dell'archivio (`snapshot_command`), quindi è **un solo passo di annullamento**.
- **Limite** (E8): 16 MiB di file (≈21 MiB in base64, dentro il tetto di 24 MiB di una richiesta del server di sviluppo). Registro: tabella `export_job` (migrazione schema **v20**) con data, modalità, nome, dimensione, SHA-256 del file completo e conteggi in JSON; nessun contenuto e nessuna passphrase.

Formule:

```
sezione.new      = |{e ∈ pacchetto : e.id ∉ archivio ∧ nome(e) ∉ nomi(archivio)}|
sezione.existing = |{e : e.id ∈ archivio}|
sezione.by_name  = |{e : e.id ∉ archivio ∧ nome(e) ∈ nomi(archivio)}|
orphan(movimenti) = |{e : ∃ riga con conto ∉ conti_disponibili}|
conti_disponibili = conti(archivio) ∪ conti_nuovi(pacchetto)
nuovi_effettivi   = Σ (sezione.new − orphan)
conflitti         = Σ sezione.by_name
impronta          = SHA-256(payload JSON in chiaro)
```

`nome` è confrontato dopo `trim` e in minuscolo; i movimenti e i lotti non hanno nome. Il piano non calcola saldi né patrimoni: conta soltanto.

### 24.2 Golden 24.1 — giro completo (as_of 10/12/2026)

Archivio di partenza: 2 conti, 1 categoria, 1 beneficiario, 2 movimenti, 1 strumento, 1 lotto, 1 valutazione, 1 polizza = **10 elementi**. Export con passphrase → file `prova-esportazione.cifraexp`; un secondo export produce la **stessa impronta**. Import su un archivio vuoto: `new` 10, `existing` 0, `conflicts` 0, `orphan` 0, applicati 10. Riesportando dall'archivio di arrivo si ottiene **la stessa impronta** del primo export e gli stessi conteggi: i dati sono tornati identici. Il registro dell'archivio di arrivo ha 1 esportazione, con il nome ripulito `prova-esportazione.cifraexp` e la stessa impronta.

### 24.3 Golden 24.2 — conflitto di nome e riferimenti fuori

La fixture della pagina (archivio di arrivo con un conto chiamato «conto CORRENTE», identificativo diverso da quello del pacchetto):

| Sezione | Totali | Nuovi | Già presenti | Nomi in conflitto | Fuori per riferimenti |
|---|---:|---:|---:|---:|---:|
| Conti | 6 | 4 | 1 | 1 | 0 |
| Categorie | 24 | 24 | 0 | 0 | 0 |
| Beneficiari | 12 | 11 | 1 | 0 | 0 |
| Movimenti | 358 | 350 | 4 | 0 | 4 |
| Strumenti | 8 | 8 | 0 | 0 | 0 |
| Lotti | 11 | 9 | 0 | 0 | 2 |
| Valutazioni | 3 | 3 | 0 | 0 | 0 |
| Polizze | 2 | 2 | 0 | 0 | 0 |

Totale **424 elementi, 411 nuovi, 6 presenti, 1 conflitto, 6 fuori**. Nel caso minimo dei test API (10 elementi, un conto omonimo con identificativo diverso): `conflicts` 1, `new` **6**, applicati **6** — il conto duplicato resta fuori, e con lui i 2 movimenti e il lotto che lo citavano; gli avvisi lo dicono riga per riga. `plan.new == total_applied` sempre: l'anteprima non promette ciò che l'applicazione non fa.

### 24.4 Golden 24.3 — pacchetto vuoto e pacchetto illeggibile

- Pacchetto senza elementi: `total` 0, `new` 0, `empty` vero, avviso «Il pacchetto non contiene elementi: non c'è nulla da importare.» e pulsante **Applica importazione** spento.
- Pacchetto tutto già presente: `new` 0, avviso «Nessun elemento nuovo…», il piano resta consultabile.
- Passphrase errata: «passphrase errata per questo pacchetto»; file senza marca `CIFRAEXP`: «il file non è un pacchetto di esportazione Cifra»; versione diversa: «versione del pacchetto non supportata»; impronta che non torna: «l'impronta del contenuto non corrisponde all'intestazione»; passphrase sotto 8 caratteri: rifiutata già in esportazione.

### 24.5 Golden 24.4 — chiave dell'archivio

Un pacchetto sigillato con `archive` si apre **solo** nell'archivio che l'ha prodotto (stessa DEK); su un altro archivio l'apertura fallisce e la pagina lo dice. Per portare i dati altrove serve la modalità `passphrase`. È il motivo per cui la pagina scrive, sotto il selettore, che la chiave dell'archivio vale solo qui.

### 24.6 Verifica indipendente

I golden 24.1–24.4 sono prodotti dai test `cargo test -p cifra-api --lib transfer_tests` (6 test: giro completo, conflitto di nome, chiave dell'archivio, errori dichiarati, annullamento in un passo, registro fuori dal pacchetto), dai 3 test di `cifra-plan::transfer` (nuovo/esistente/conflitto, tutto presente e vuoto, sezioni a zero) e dai 2 test di `cifra-store::transfer` (registro, sigillo con la DEK). Il giro reale è provato da `e2e/esporta-importa.spec.ts`: esportazione dalla pagina con download del file, lettura dell'intestazione in chiaro (marca, versione, modalità, conteggi), controllo che il corpo sigillato non contenga «Conto corrente», anteprima sul secondo archivio (8789, vuoto), importazione, confronto dei conteggi con l'archivio di partenza e **confronto dell'impronta** del riesportato, più la reimportazione dello stesso pacchetto che non aggiunge nulla.

## 25. Cronologia modifiche (ARC-4)

### 25.1 Modello e decisioni

- **Fonte**: `change_log(seq, id, device_id, hlc, entity, entity_id, op, payload, schema_version, created_at)`, il registro che lo store scrive già dal v1 in sola aggiunta (trigger `BEFORE UPDATE`/`BEFORE DELETE` che rifiutano). ARC-4 **legge** questo registro: nessuna tabella nuova, nessun evento nuovo. La migrazione **v21** aggiunge solo `CREATE INDEX idx_change_log_created ON change_log (created_at)`, che serve al filtro di periodo; non cambia righe né colonne.
- **Copertura reale**: scrivono una riga `journal_entry`, `account`, `lot`, `lot_transfer`, `lot_split`, `lot_disposal`, `investor_profile_response`. Categorie, beneficiari, valutazioni, polizze, scadenze e cassaforte **non** scrivono ancora righe: la pagina lo dichiara in `missing` invece di fingere una copertura che non ha.
- **Chi**: `device_id`, l'identificativo del dispositivo che ha scritto la riga (uuid; in tavola primi 8 caratteri, per la larghezza della colonna).
- **Cosa**: entità (`entity`, con etichetta italiana) + operazione (`insert`/`update`/`delete`) + `subject`. Il `subject` si estrae dal payload JSON nella prima chiave presente fra `memo`, `name`, `title`, `label`, `file_name`, `insurer`, `description`, al massimo 80 caratteri; se nessuna è presente si usa `entity_id` troncato a 8 caratteri. Il payload intero non compare mai in pagina.
- **Quando**: `created_at` in RFC 3339 UTC, mostrato come data `gg/mm/aaaa` e ora `hh:mm` UTC.
- **Lettera di lettura**: il motore ordina dal più recente (`seq DESC` nello store, `at` decrescente nel motore), limita la tavola a 200 righe e i totali a tutte le righe del periodo.

**Decisioni (E)**:

- **E1 — finestra dall'ultima modifica.** Il periodo scelto (7, 30, 90 giorni) si conta **dall'ultima modifica registrata**, non da «adesso». Una pagina che contasse da oggi sembrerebbe vuota su un archivio vecchio di un mese, pur avendo dati: quel risultato sarebbe vero solo di sfuggita e mai riproducibile nei test. Con E1 il risultato è deterministico.
- **E2 — etichette e chiavi grezze.** Le entità note hanno etichette italiane (`Movimento`, `Conto`, `Lotto`, `Trasferimento di lotti`, `Divisione di lotti`, `Vendita di lotti`, `Profilo investitore`). Un'entità o un'operazione sconosciuta non viene nascosta: si mostra la chiave grezza, così una novità del registro è visibile invece di sparire.
- **E3 — tavola di forma fissa.** Il riepilogo per entità elenca **tutte** le sette entità note, anche a zero; le entità sconosciute compaiono solo se hanno almeno una riga. La tavola non cambia forma quando l'archivio è vuoto.
- **E4 — taglio dichiarato.** Le righe in tavola sono al massimo `CHRONOLOGY_PAGE_LIMIT = 200`: i totali, i giorni e le entità contano **tutte** le righe filtrate, e `truncated` dice che l'elenco mostrato è più corto del periodo. Nessun numero è inventato per far tornare la somma delle righe visibili.
- **E5 — sola lettura.** La lettura non scrive nel registro (test `golden_la_lettura_non_scrive_nel_registro`). Un «ripristino di una versione» non è in questa pagina: l'annullamento resta quello della sessione corrente (Annulla), e la pagina lo dichiara.

### 25.2 Formule

Con `R` l'insieme delle righe del registro con `created_at` leggibile, `L = max(created_at)` su `R` (ultima modifica) e `g` la finestra in giorni:

- soglia: `T = g = 0 ? nessuna : L − g giorni`;
- filtro di periodo: si tiene `r ∈ R` con `r.created_at ≥ T`;
- filtro di entità: `r.entity = «all»` oppure `r.entity = x`;
- filtro di operazione: `r.op = «all»` oppure `r.op = o`;
- ricerca: con `q` il testo in minuscolo senza spazi ai bordi, si tiene `r` se `q ⊆ lower(entity ‖ ' ' ‖ subject ‖ ' ' ‖ op ‖ ' ' ‖ device)`;
- totali: `records = |F|`, `inserts = |{r ∈ F : op = insert}|`, `updates`, `deletes` in modo analogo, `days = |{g(mese/anno di r) : r ∈ F}|`, `devices = |{device(r) : r ∈ F}|`;
- giornata: per ogni data presente, `total = inserts + updates + deletes` (le operazioni sconosciute contano nel totale ma non in nessuna delle tre);
- entità: come la giornata, per entità, con le sette note a zero garantite (E3);
- righe mostrate: le prime `min(|F|, 200)` righe in ordine decrescente di data, `truncated = |F| > 200`.

### 25.3 Golden 25.1 — archivio con due conti e un movimento (as_of 10/12/2026)

Archivio in memoria con due conti (`Conto corrente`, `Risparmio`) e un trasferimento di 500,00 € datato 09/12/2026 con descrizione «Spesa di prova». Il registro contiene **3 righe**, tutte `insert`: 1 `journal_entry`, 2 `account`. Totali: **modifiche 3**, inserimenti 3, modifiche 0, cancellazioni 0, **giorni 1**, dispositivi 1. La riga del movimento ha entità `Movimento`, operazione `Inserimento`, oggetto **«Spesa di prova»**; le righe dei conti hanno oggetto «Conto corrente» e «Risparmio». Filtro entità `journal_entry` → 1 riga; filtro operazione `delete` → 0 righe e `filtered_empty` con la frase «Nessuna modifica corrisponde ai filtri scelti.»; ricerca «spesa» → 1 riga, la stessa. La tavola per entità ha 7 righe: `Movimento` 1, `Conto` 2, le altre cinque a zero. Test: `chronology_tests::golden_la_cronologia_mostra_le_modifiche_vere`.

### 25.4 Golden 25.2 — archivio vuoto

Archivio senza scritture: `empty = true`, `filtered_empty = true`, totali tutti a zero, `first_day`/`last_day` assenti, 7 righe di entità tutte a zero, `missing` con la frase sulla copertura («categorie, beneficiari, valutazioni, polizze e documenti della cassaforte non scrivono ancora una riga») e quella sul ripristino. La pagina scrive «Il registro è vuoto: nessuna modifica è stata ancora scritta in questo archivio.» Test: `chronology_tests::golden_archivio_vuoto_e_ultima_modifica`.

### 25.5 Golden 25.3 — finestra, filtri e taglio (motore puro)

Con quattro righe a 40, 20, 5 e 1 giorno prima dell'ultima modifica: finestra `7` → 2 righe, `30` → 3 righe, `90` → 4, `0` → 4; la riga a 40 giorni resta fuori da 30 e 7. Con 205 righe nel periodo: totali 205, righe mostrate 200, `truncated = true`, e la somma per giorno resta 205 (E4). Le entità sconosciute con righe compaiono in coda in ordine alfabetico. Test: `golden_a_finestra_di_trenta_giorni`, `golden_b_tutto_e_filtri`, `golden_c_vuoto_e_filtro_senza_risultati`, `golden_d_elenco_tagliato` in `cifra-plan::chronology`.

### 25.6 Golden 25.4 — lettura che non scrive

Tre letture consecutive con filtri diversi non aggiungono righe: `recorded` prima e dopo è lo stesso numero. Test: `chronology_tests::golden_la_lettura_non_scrive_nel_registro`.

### 25.7 Verifica indipendente

I golden 25.1–25.4 sono prodotti dai 3 test di `cifra-api::chronology_tests`, dai 4 test di `cifra-plan::chronology` e dai 2 test di `cifra-store::chronology` (query con filtri, `change_span` su registro vuoto e pieno). Il giro reale è provato da `e2e/cronologia.spec.ts`: la pagina aperta sull'archivio e2e dichiara gli stessi totali del motore, poi il test aggiunge un movimento vero con `memo` «Prova ARC-4» via `POST /api/transactions/add`, ricarica e trova la riga nuova con entità `journal_entry` e oggetto «Prova ARC-4»; il filtro di ricerca portato a «Prova ARC-4» riduce la tavola a una riga passando dal motore; la cancellazione del movimento aggiunge una riga `delete` sul medesimo oggetto, e il registro **non perde** la riga di inserimento.
## 26. Ricerca globale (GLO-8)

### 26.1 Modello e decisioni

- **Un testo, cinque gruppi**: movimenti (`journal_entry`, cercati su nota, beneficiario e nome della categoria), beneficiari (`payee`), titoli (`security`, su nome, ticker e ISIN), documenti della cassaforte (`vault_document`, su titolo, nome del file e nota), scadenze (`scheduled_item`, sul nome).
- **Nessuna tabella nuova**: la ricerca legge le tabelle esistenti. Nessuna migrazione di schema.
- **Importo di un movimento**: somma delle scritture con categoria (la parte economica). La somma di tutte le scritture di un movimento è zero per costruzione, quindi non si usa.
- **E1 — il testo vuoto non è una ricerca**: la pagina invita a scrivere e mostra i cinque gruppi a zero. Cercare «tutto» non ha senso e non è offerto.
- **E2 — gruppi a forma fissa**: i cinque gruppi restano in tavola anche a zero, così la pagina non cambia forma.
- **E3 — totale vero, righe limitate**: ogni gruppo dichiara il totale reale (query di conteggio separata) e mostra al massimo 20 righe; quando il totale supera le righe la pagina lo scrive.
- **E4 — nessun jolly**: `%` e `_` scritti dall'utente sono testo, non caratteri jolly (escape esplicito nella query). Il confronto ignora maiuscole e spazi ai bordi.
- **E5 — sola lettura**: la ricerca non scrive nel registro delle modifiche e non esce dalla macchina.

### 26.2 Formule

Con `q` il testo normalizzato (minuscolo, senza spazi ai bordi, con `\`, `%` e `_` protetti) e `n = 20`:

- corrispondenza di un campo: `lower(campo) LIKE '%q%' ESCAPE ''`;
- gruppo `g`: `T_g = |{righe di g che corrispondono}|` (conteggio vero), `R_g = min(T_g, n)` righe mostrate;
- totale: `T = Σ T_g`; tagliato: `∃ g : T_g > R_g`;
- movimento: titolo = `memo` non vuota, altrimenti nome del beneficiario, altrimenti nome della categoria, altrimenti l'identificativo; sottotitolo = categoria e beneficiario; importo = `Σ amount_minor` delle scritture con categoria.

### 26.3 Golden 26.1 — un movimento trovato, gli altri gruppi a zero (as_of 10/12/2026)

Archivio in memoria con due conti e un trasferimento di 500,00 € con nota «Bolletta luce». Ricerca «bolletta»: totale **1**, primo gruppo `Movimenti` con una riga, titolo **«Bolletta luce»**, nessun sottotitolo (niente categoria, niente beneficiario); gli altri quattro gruppi a **0**. Ricerca «  BOLLETTA » → stesso risultato (E4). Ricerca di soli spazi → `empty = true`, totale 0. Ricerca «zzz» → `no_results = true`. Test: `search_tests::golden_la_ricerca_trova_il_movimento_e_dichiara_i_gruppi_vuoti`.

### 26.4 Golden 26.2 — i caratteri speciali restano testo

Ricerca «%» e «_» → **0 risultati** (nessun jolly). Ricerca «conto» → 0 risultati: i nomi dei conti non sono un gruppo di ricerca, e questo è dichiarato. Test: `search_tests::golden_i_wildcard_scritti_dall_utente_non_sono_jolly`.

### 26.5 Golden 26.3 — gruppi, ordine e taglio (motore puro)

Con tre righe (scadenza, movimento, beneficiario): ordine dei gruppi **Movimenti, Beneficiari, Titoli, Documenti, Scadenze**; il gruppo vuoto resta con totale 0 e nessuna riga. Con 20 righe mostrate e 25 trovate: `truncated = true`, `T_g = 25`, righe mostrate 20, e la pagina scrive «Mostrate 20 righe su 25». Test: i tre golden in `cifra-plan::search`.

### 26.6 Verifica indipendente

Goldens 26.1–26.3 dai 2 test di `cifra-api::search_tests`, dai 3 test di `cifra-plan::search` e dal test di `cifra-store::search`. Il giro reale è provato da `e2e/ricerca.spec.ts`: la pagina parte dall'invito a scrivere, poi il testo «Dividendo» porta gli stessi totali del motore (`POST /api/search`), il gruppo dei movimenti mostra le righe, un gruppo vuoto resta in tavola con lo zero, un testo senza riscontri mostra la frase dedicata e **Azzera** riporta all'invito.

## 27. Regole in vigore (FIS-7)

Catalogo chiuso delle regole fiscali che il motore conosce, con la fonte ufficiale accanto a ogni
numero. Modulo: `cifra/crates/cifra-plan/src/tax_rules.rs` (`TAX_RULES`, `TAX_RULE_AREAS`,
`tax_rules_report`). Nessuna tabella, nessuna migrazione: è una costante compilata.

### 27.1 Formule

- `Aree = [IRPEF, Plusvalenze, Detrazioni e deduzioni, Cripto-attività]` — sempre quattro, anche con zero righe.
- `Righe(a) = { r ∈ TAX_RULES : area(r) = a }` — ordine di dichiarazione nel catalogo.
- `T = |TAX_RULES|` = 10; `Anni = sort(unique(year(r)))`.
- Ogni riga porta `source`, `source_url` (https) e `source_date`: una regola senza fonte non entra.
- `imposte_calcolate = 0`: la pagina non calcola nulla, racconta.

### 27.2 Golden 27.1 — quattro aree, una corta

Con il catalogo corrente: `T = 10`, aree 4, righe per area `3, 2, 4, 1`, `Anni = [2025, 2026]`.
L'area Cripto-attività ha una riga e resta in tavola. Test: `golden_catalogo_con_aree_a_forma_fissa_e_fonti`.

### 27.3 Golden 27.2 — il numero 2026 è il 33%

La regola «Secondo scaglione al 33% per il 2026» dice `33%` e `13.700 € + 43%`: il catalogo non
ripete il 35% del 2025. Test: `golden_regola_e_lacune_sono_dichiarate`.

### 27.4 Golden 27.3 — le lacune sono parole

`missing` ha due righe: le regole non verificate restano fuori («non verificate») e il catalogo non
dice quanto si paga («solo dove la regola è verificata»). Test: i 2 test di `cifra-api::tax_rules_tests`.

### 27.5 Verifica indipendente

Goldens 27.1–27.3 dalla libreria `cifra-plan::tax_rules` e da `cifra-api::tax_rules_tests`; il giro
reale è provato da `e2e/regole-fiscali.spec.ts` (dieci regole, quattro aree, `33%`, fonte in pagina,
lacune visibili) e dalla storia su fixture.

## 28. Scadenze fiscali (FIS-6)

Calendario chiuso delle scadenze fiscali 2026 con la fonte ufficiale accanto. Modulo:
`cifra/crates/cifra-plan/src/tax_calendar.rs` (`TAX_DEADLINES`, `tax_deadlines_report`). Nessuna
tabella, nessuna migrazione: è una costante compilata.

### 28.1 Formule

- `Righe = TAX_DEADLINES` ordinate per data reale (non per testo).
- `days(r) = data(r) − as_of` in giorni; `state = future` se `days > 0`, `today` se `days = 0`, `past` se `days < 0`.
- `next = prima riga con days ≥ 0`; `days_to_next = days(next)`; assente se tutte le date sono passate.
- `future = |{r : days ≥ 0}|`, `past = |{r : days < 0}|`.
- La pagina non calcola importi: `importo = 0` per costruzione.

### 28.2 Golden 28.1 — ordine e prossima scadenza al 10/12/2026

Sei righe in ordine `16/06, 30/06, 30/09, 02/11, 30/11, 16/12`; `next = imu-saldo` (16/12/2026),
`days_to_next = 6`, `future = 1`, `past = 5`. Test: `golden_il_calendario_e_ordinato_e_la_prossima_e_quella_giusta`.

### 28.3 Golden 28.2 — il giorno stesso e il dopo calendario

Al 30/06/2026 la riga `saldo-e-acconto` ha `state = today`, `days_to_next = 0`, `future = 5`,
`past = 1`. Al 31/01/2027 non c'è una prossima scadenza: `next_id = None`, `days_to_next = None`,
`future = 0`. Test: `golden_ogni_giorno_ha_uno_stato_e_la_regola_dichiara_i_limiti` e
`golden_il_giorno_della_scadenza_e_oggi_e_una_data_storta_e_un_errore`.

### 28.4 Verifica indipendente

I golden 28.1–28.3 vengono dai 2 test di `cifra-plan::tax_calendar` e dai 2 di
`cifra-api::tax_deadlines_tests`. Il giro reale è provato da `e2e/scadenze-fiscali.spec.ts`: sei righe
in ordine, la prima è l'acconto IMU, la fonte è in pagina, `past` e `future` coesistono con il conto
dei giorni, e la storia su fixture dichiara la prossima scadenza con «tra 6 giorni».

## 29. Spese detraibili e deducibili (FIS-5)

Un tag per movimento, salvato in `entry_deductible_tag` (schema v22), e un prospetto per anno
d'imposta calcolato con le regole verificate di §27. Moduli: `cifra-store::deductible` (tag e lettura)
e `cifra-plan::deductible` (prospetto puro).

### 29.1 Formule

- `spesa(r) = −Σ amount_minor` delle scritture di `r` sui conti di tipo `expense`. Un giro fra due
  conti non ha importo economico e vale 0.
- Catalogo dei tag (uno per tag): `health` 19% con franchigia 12.911 centesimi e nessun tetto;
  `mortgage_interest` 19% con tetto 400.000; `insurance` 19% con tetto 53.000; `pension` deduzione
  con tetto 516.457; `other` senza regola.
- `ammesso = min(max(spesa − franchigia, 0), tetto)` per le detrazioni; `min(spesa, tetto)` per la deduzione.
- `riconosciuto = round(ammesso × 19 / 100)` in centesimi per le detrazioni; `= ammesso` per la
  deduzione; `= assente` per un tag senza regola (nessun numero inventato).
- Totali solo sui movimenti con un tag che ha una regola. Il movimento senza tag resta in tavola e
  fuori da ogni somma.
- Un tag per movimento: `entry_id` è chiave primaria; riassegnare sostituisce, e ogni scrittura entra
  nel registro (`entity = deductible_tag`).

### 29.2 Golden 29.1 — sanitarie con franchigia e senza tetto

Spesa 300,00 € con tag `health`: ammesso 170,89 €, riconosciuto **32,47 €**. Una spesa di 10.000 €
non è tagliata: il tetto non esiste per questa voce. Test: `golden_sanitarie_franchigia_e_nessun_tetto`.

### 29.3 Golden 29.2 — mutuo al tetto e premi sotto il tetto

Interessi 5.000,00 €: ammesso 4.000,00 €, riconosciuto **760,00 €**, rigo `E7`. Premi 600,00 €:
ammesso 530,00 €, riconosciuto **100,70 €**. Test: `golden_mutuo_col_tetto_e_premi_sotto_il_tetto`.

### 29.4 Golden 29.3 — deduzione, regola assente e movimento senza tag

Previdenza 6.000,00 €: riconosciuto **5.164,57 €** come onere deducibile, rigo `E27`. «Altro onere»
120,00 €: speso in tavola, riconosciuto **assente**. Movimento senza tag: in tavola, fuori dai
totali. Totali del caso: speso 6.120,00 €, riconosciuto 5.164,57 €. Test:
`golden_previdenza_e_deduzione_altro_e_nessun_importo`.

### 29.5 Verifica indipendente

I golden 29.1–29.4 vengono dai 3 test di `cifra-plan::deductible`, dai 2 di `cifra-store::deductible`
e dai 2 di `cifra-api::deductible_tests` (che confrontano il prospetto con i totali attesi su un
archivio vero). Il giro reale è provato da `e2e/spese-detraibili.spec.ts`: la pagina legge gli stessi
movimenti del motore, un tag scelto in pagina compare nell'API (`POST /api/tax/deductible`), il
gruppo compare nel prospetto, e togliendo il tag l'archivio torna com'era.

## 30. Prova sulla storia (PIA-4a)

Il portafoglio dichiarato attraverso gli anni veri, dal 1990 al 2025, con due benchmark. Modulo:
`cifra-plan::backtest` (puro, nessun accesso all'archivio e **nessuna rete**). Il dataset è compilato
nel programma: S&P 500 e Treasury 10 anni da `cifra-plan::historical` (Damodaran, NYU Stern, 1928-2025),
MSCI World gross total return in USD 1990-2025 nella costante `MSCI_WORLD_ANNUAL_RETURNS`, con fonte
(`MSCI_SOURCE`, `MSCI_SOURCE_URL`) e licenza (`MSCI_LICENSE`) accanto alla serie. La pagina dice che
sono **dati storici incorporati, non un download**.

### 30.1 Formule

- Portafoglio dell'anno `t`: `r_p = q · r_sp500 + (1 − q) · r_10y`, con `q` la quota azionaria in punti
  base (6000 = 60%) e ribilanciamento ogni anno. Niente costi, imposte o inflazione: deviazione
  dichiarata in pagina e nel verbale.
- Indice: `I_1990 = 100` e `I_t = I_{t−1} · (1 + r_p,t)`.
- Calo dal massimo: `dd_t = I_t / max(I_1990..I_t) − 1`, zero quando l'indice è al massimo.
- CAGR: `(I_fine / I_inizio)^(1 / anni) − 1`.
- Finestre scorrevoli di `BACKTEST_WINDOW_YEARS = 30` anni: `36 − 30 + 1 = 7` partenze (1990-1996).
  Peggiore, migliore e mediana per CAGR del portafoglio; il confronto con le due serie usa la stessa
  finestra.
- Peggior e miglior anno: minimo e massimo di `r_p` fra il 1990 e il 2025.
- La quota è fermata a 0-100%: oltre 100% non esiste leva in questa pagina.

### 30.2 Golden 30.1 — portafoglio 60/40, 1990-2025

100 € diventano **2.112,12 €**, cioè **8,84% all'anno**. Peggior anno **2022 (−17,96%)**, miglior anno
**1995 (+31,71%)**, calo massimo **−17,96% nel 2022**. Il 2008 vale **−13,89%** (S&P 500 −36,55%,
MSCI World −40,33%). Il 2022 batte il 2008 perché quell'anno caddero anche le obbligazioni. Test:
`golden_portafoglio_60_40_dal_1990_al_2025`.

### 30.3 Golden 30.2 — finestre di 30 anni ed estremi di quota

Peggior partenza **1993-2022**: 8,07% all'anno (S&P 500 9,55%, MSCI World 8,07%); miglior partenza
**1991-2020**: 9,34%; finestra mediana **8,81%**. Tutto azioni: CAGR 10,70%, calo massimo −37,43%,
indice finale 3.883,19. Tutto obbligazioni: CAGR 4,79%, indice finale 539,80, calo massimo **−21,46%**,
più profondo del 60/40: le obbligazioni non sono una rete gratis. Test:
`golden_la_peggior_partenza_e_una_finestra_di_30_anni`.

### 30.4 Verifica indipendente

I golden 30.1-30.3 vengono dai 3 test di `cifra-plan::backtest` e dai 2 di `cifra-api::backtest_tests`
(che confrontano il DTO con la serie e con le fonti su un archivio vero). Il giro reale è provato da
`e2e/prova-storia.spec.ts`: la pagina mostra gli stessi anni, lo stesso peggior anno e lo stesso calo
massimo della risposta `POST /api/plan/backtest`, il 2008 stampa −40,33% per l'MSCI World, cambiare la
quota azionaria cambia rendimento e calo, e la provenienza (Damodaran, Wikipedia/MSCI, CC BY-SA 4.0) è
in pagina.## 31. Valute e cambi (IMP-3)

Le posizioni in valuta estera del portafoglio, convertite nella valuta base della famiglia, con
l'effetto cambio separato dal rendimento dell'attività. Modulo: `cifra-plan::currency` (puro).
I tassi sono **medie annuali incorporate** 2000-2025 dei tassi di riferimento della BCE, pubblicate da
Eurostat nel dataset `ert_bil_eur_a` (`RATE_SOURCE`, `RATE_SOURCE_URL`, `RATE_LICENSE`): nessuna rete
in pagina, nei test o nella build.

### 31.1 Formule

- Cambio unitario: `rate(base, X, a) = unità di X per 1 EUR nell'anno a / unità di base per 1 EUR
  nell'anno a`. L'euro è il perno: `rate(EUR, EUR, a) = 1`.
- Valore in valuta base: `v_base = round(v_nativa · rate(base, X, anno_tasso))`. Una valuta senza tasso
  non ha `v_base`: la riga resta e la lacuna è dichiarata.
- Anno del tasso: `anno_tasso = min(anno_della_pagina, 2025)`; se l'anno richiesto è più avanti,
  la pagina lo dice.
- Rendimento in valuta: `r_valuta = v_nativa / costo_nativo − 1`.
- Rendimento in valuta base: `r_base = (v_nativa · rate_oggi) / (costo_nativo · rate_acquisizione) − 1`,
  con l'anno di acquisizione pari alla media ponderata dei lotti aperti.
- Effetto cambio (scomposto, non sottratto a mano): `r_cambio = (1 + r_base) / (1 + r_valuta) − 1`.
- Esposizione per valuta e quota estera sul valore totale del portafoglio.
- Copertura: quota delle posizioni estere per cui esiste un tasso dell'anno. Si conta sulle posizioni, non
  sui valori: sommare valori in valute diverse senza cambio darebbe un numero inventato.
- Andamento: cambio `base` per una unità di valuta estera, dal 2000 all'anno del tasso; variazione a
  1 anno e a 5 anni.

### 31.2 Golden 31.1 — dollari comprati nel 2015

Titolo in USD: 100 quote a 11 dollari (1.100 USD) su un costo di 1.000 USD. Rendimento in valuta
**+10,00%**; con il cambio 2015 (1,1095 USD per euro) e 2025 (1,13) il rendimento in euro è **+8,00%** e
l'effetto cambio **−1,81%**. Valore in euro: **973,45 €**. Test:
`golden_effetto_cambio_scomposto_dal_rendimento`.

### 31.3 Golden 31.2 — franchi, esposizione e andamento

Titolo in CHF: 2.000 franchi su un costo di 1.800. Rendimento in valuta **+11,11%**, in euro
**+36,96%**, effetto cambio **+23,27%**. Il cambio 1 anno dell'USD è **−4,21%**, del CHF **+1,66%**; a
5 anni **+1,08%** e **+14,25%**. Test: `golden_copertura_esposizione_e_andamento`.

### 31.4 Una valuta senza tasso

Un'obbligazione in yen resta in tavola senza valore in euro, senza rendimento e senza effetto cambio;
la copertura scende a **3/4** e la lacuna è in pagina. Una valuta base fuori tabella non converte niente
e lo dichiara. Test: `golden_una_valuta_senza_tasso_non_inventa_un_valore`.

### 31.5 Verifica indipendente

I golden 31.2-31.4 vengono dai 4 test di `cifra-plan::currency` e dai 3 di `cifra-api::currency_tests`
(archivio vero: un ETF in USD con lotto del 2015, un conto in CHF con saldo vero, un archivio vuoto).
Il giro reale è provato da `e2e/cambi.spec.ts`: la pagina mostra la valuta base, l'anno del tasso, il
numero di righe e le quote della risposta `POST /api/settings/currency`, dichiara «tassi incorporati, non
un download live», cita Eurostat, l'URL e la licenza CC BY 4.0, e la storia su fixture mostra effetto
cambio, esposizione a 1 e 5 anni e il grafico.
## 32. Rete e provider (IMP-4)

I consensi per scopo, l'elenco dei simboli che una richiesta chiederebbe e il registro delle
chiamate. Modulo: `cifra-plan::network` (puro). La rete resta spenta: la pagina legge lo store e non
contatta nessun provider.

### 32.1 Regole

- Quattro scopi separati: `quotes` (quotazioni), `fx` (cambi), `benchmark` (indici), `ladder`
  (obbligazioni). Il consenso di uno scopo non vale per gli altri (N1).
- Il consenso vive in `app_meta` (`network_consent_<scopo>`) e il default è **negato**. Concederlo non
  fa partire niente: abilita solo quello che un comando chiederebbe.
- **Elenco dei simboli** (N2): si deduce dall'archivio — ticker dei titoli ancora aperti, coppie di
  cambio per le valute estere dei conti e dei titoli, indici di confronto, ISIN delle obbligazioni.
  Ogni riga dice perché servirebbe e in che stato è:
  - `coperto`: i dati locali bastano (prezzo o cambio degli ultimi 7 giorni), nessuna richiesta;
  - `bloccato`: manca il dato e il consenso dello scopo è spento;
  - `richiedibile`: manca il dato e il consenso è concesso.
- Un titolo venduto per intero non entra in elenco: non ha un prezzo da chiedere.
- **Registro** (`network_call`, schema **v23**, in sola aggiunta con trigger che rifiutano UPDATE e
  DELETE): una riga per tentativo con data, provider, scopo, simboli, esito, dettaglio e provenienza
  (`live` o `demo`). Le chiamate **negate** vengono scritte prima dello snapshot che annulla l'errore,
  quindi restano: il registro dice anche quello che l'app ha rifiutato di fare.
- Finestre di periodo (30, 90, tutto) contate dall'ultima chiamata registrata, non da oggi (N3).
- Esiti: `ok`, `cached` (dalla cache), `denied` (negata dal consenso), `error`.

### 32.2 Golden 32.1 — archivio dimostrativo

Consensi tutti spenti; simboli: `EURUSD=X` (coperto dal cambio dimostrativo), `USDEMO` e `WORLD`
(bloccati, prezzo mensile più vecchio di una settimana), `IT0001234567` (bloccato); quattro chiamate
dimostrative, una per esito (`ok`, `cached`, `denied`, `error`), tutte con origine «Dimostrativa».
Test: `cifra-plan::network::golden_a_consensi_spenti_bloccano_i_simboli`,
`cifra-api::network_tests::golden_consensi_spenti_simboli_e_registro`.

### 32.3 Golden 32.2 — consenso per scopo

Con `quotes` concesso, i simboli di quotazione passano a «Richiedibile» e `fx` resta bloccato;
togliendo il consenso tutto torna «Bloccato». Test:
`golden_consenso_per_scopo_sblocca_solo_quello`.

### 32.4 Golden 32.3 — tentativo negato

`fetch_yahoo_rates` senza consenso restituisce `Conflict` e scrive una riga `denied` nel registro
(«consenso di rete assente: nessuna richiesta effettuata»); uno scopo sconosciuto viene rifiutato con
`Invalid`. Test: `golden_un_tentativo_negato_finisce_nel_registro`.

### 32.5 Golden 32.4 — filtri

Filtro per esito (`denied` → una riga, simbolo `EURUSD=X`), ricerca nel provider e nel dettaglio
(«borsa» → la riga d'errore della scaletta) e finestra di 7 giorni dall'ultima chiamata (2 righe su 4).
Test: `golden_filtri_del_registro`.

### 32.6 Verifica indipendente

I 4 test di `cifra-plan::network` e i 4 di `cifra-api::network_tests` girano su archivi veri (demo e
vuoto). Il giro reale è provato da `e2e/rete-provider.spec.ts`: la pagina confronta consensi, simboli
e totali con `POST /api/settings/network`, concede e toglie il consenso su uno scopo solo controllando
la risposta dell'API, e la storia su fixture mostra il registro con la chiamata negata.

## 33. Archivio dimostrativo: la posizione in dollari

L'archivio dimostrativo conteneva solo euro: la pagina «Valute e cambi» mostrava zeri e la copertura
«non applicabile». Ora include «ETF globale USA» (`USDEMO`, USD) nel conto «Conto titoli USA»: 40
quote comprate a 92,50 USD il 1° dicembre 2024, prezzo mensile da 94,50 a 103,70 USD. Con i tassi
incorporati 2024-2025 la posizione vale 4.148,00 USD = 3.670,80 EUR, resa in valuta **+12,11 %**, in
euro **+7,39 %** ed effetto cambio **−4,21 %**; l'esposizione estera è **12,10 %** del portafoglio e la
copertura dei tassi **100,00 %**. Il titolo ha TER, area e settore, quindi le altre pagine restano
complete; il totale del portafoglio passa a **30.499,04 EUR** e il patrimonio netto a **20.895,84 EUR**.
Nessun tasso nuovo: la posizione usa il dataset Eurostat già presente e il cambio dimostrativo
EUR/USD 1,085 per le conversioni dell'app.
