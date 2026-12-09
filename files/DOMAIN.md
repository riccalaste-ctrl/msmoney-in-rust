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

### Minusvalenze
Registro per anno e per categoria di reddito; riporto e scadenza secondo regola dell'anno (seed: riportabili per i quattro anni successivi, **da verificare**); compensazione solo tra categorie compatibili. Mostra residuo disponibile e anno di scadenza.

## 6. Attribuzione della performance
Identità da rispettare (test): `ΔValore = Versamenti netti + Effetto prezzo + Proventi + Effetto cambio − Costi − Imposte`.
Effetto cambio: variazione del tasso applicata al valore in valuta estera, separata dall'effetto prezzo locale. Benchmark: confronto con indice scelto dall'utente (dati importati), stesso periodo e stessi flussi (benchmark replicato con i versamenti dell'utente).

## 7. Asset allocation e concentrazione
- Pesi `w_i = valore_i / totale`; viste per classe, area geografica, valuta, settore, strumento.
- **HHI** = Σ w_i²; **N effettivo** = 1/HHI. Esempio pesi 50/30/20 % → HHI = **0,38**, N effettivo = **2,63**.
- Look-through ETF solo con dati di composizione disponibili; altrimenti dichiararlo.

## 8. Rischio
- **Volatilità annua** = dev. standard dei rendimenti periodici × √(periodi/anno) (252 giornalieri, 52 settimanali, 12 mensili).
- **Max drawdown** = min su t di `(V_t − picco_t)/picco_t`. Esempio serie 100, 120, 90, 110 → **−25,00 %**.
- **Sharpe** = (rendimento medio − tasso privo di rischio)/volatilità, annualizzati. Mostrare sempre l'intervallo e il tasso usato.
- **Correlazioni** (Pearson) su rendimenti allineati per data. **Stress test storici** (2008, 2020, 2022): applicare shock di classe di attivo a una tabella di scenari versionata, mostrando il risultato come *scenario*, non previsione.

## 9. Ribilanciamento (calcolo, non raccomandazione)
Dati: pesi target scelti dall'utente. Output: scostamento per classe e **"dove destinare i prossimi X €"** (solo versamenti, senza vendere) o "ribilanciamento completo".

### Golden 9.1
Target 60/40; portafoglio 70.000 azioni / 30.000 obbligazioni (tot 100.000); versamento 10.000.
Nuovo totale 110.000 → target azioni 66.000 (già a 70.000: sovrappeso), obbligazioni 44.000 (servirebbero +14.000).
Solo versamenti: tutti i 10.000 vanno alle obbligazioni → pesi finali **63,64 % / 36,36 %**.
Algoritmo: riempimento progressivo dei sottopesi (water-filling), nessuna vendita; arrotondamento ai lotti minimi/quote intere configurabile.

## 10. Pianificazione
- **Tasso di risparmio** = (entrate − uscite)/entrate. Esempio 3.000 e 2.400 → **20,00 %**.
- **Fondo di emergenza (mesi)** = liquidità / spesa mensile essenziale media (ultimi 12 mesi, categorie marcate "essenziali").
- **Numero FIRE** = spesa annua / tasso di prelievo. Esempio 30.000 / 4 % = **750.000**. Il tasso è parametro dell'utente; mostrare sensibilità (3 %, 3,5 %, 4 %).
- **Monte Carlo:** generatore `ChaCha8` con **seme esplicito** (riproducibile); parametri: rendimento atteso, volatilità, inflazione, contributi, prelievi, orizzonte; output: percentili 10/50/90, probabilità di successo con intervallo. Test: stessa semente ⇒ stesso risultato; proprietà statistiche entro tolleranza. Etichetta fissa: "Scenario simulato, non previsione".
- **Obiettivi** (casa, pensione, studi): importo, data, risorse assegnate, gap, contributo mensile necessario.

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
