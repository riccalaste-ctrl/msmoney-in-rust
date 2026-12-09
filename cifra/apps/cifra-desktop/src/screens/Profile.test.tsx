import { beforeEach, expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";
import type { ProfileDto, ProfileHistoryDto } from "../bindings.specta";
import { setLocale } from "../lib/i18n";
import { ProfilePreview } from "./Profile";

beforeEach(() => {
  setLocale("it");
});

const money = (minor: number, text: string) => ({ minor, currency: "EUR", text });

const RULE =
  "Questionario di autovalutazione in stile MiFID II, versione 1: 12 domande, 4 opzioni ciascuna (0–3 punti). Punteggio per dimensione = 1 + arrotondamento di (6 × punti / massimo), scala 1–7. Il livello del profilo è il minimo fra tolleranza (propensione), capacità finanziaria, orizzonte, obiettivo e conoscenze, calcolato dal motore MiFID esistente. Fasce di volatilità e soglie di scostamento sono assunzioni dichiarate del motore, non lo SRI del KID.";

const DISCLAIMER =
  "Autovalutazione, non valutazione di adeguatezza o appropriatezza svolta da un intermediario. Il profilo descrive, non consiglia: non contiene indicazioni di acquisto o vendita.";

const REPORT: ProfileDto = {
  as_of: "30/11/2026",
  questionnaire_version: 1,
  questions: [],
  dimensions: [
    { key: "capacita", label: "Capacità di sostenere perdite", points: 11, max_points: 12, score: 7 },
    { key: "propensione", label: "Propensione al rischio", points: 8, max_points: 12, score: 5 },
    { key: "conoscenza", label: "Conoscenza ed esperienza", points: 6, max_points: 9, score: 5 },
  ],
  objective_label: "Crescita",
  objective_cap: 6,
  knowledge_level: 3,
  profile_level: 5,
  profile_label: "Bilanciato",
  volatility_band: "13,0%–17,0%",
  coherence: {
    volatility: "20,2%",
    volatility_band: "13,0%–17,0%",
    volatility_state: "sopra_fascia",
    volatility_text:
      "La volatilità storica del portafoglio è 20,2%; il profilo indica 13,0–17,0%. Valore sopra la fascia.",
    equity_weight: "63,1%",
    equity_target: "65,0%",
    equity_drift: "-1,9%",
    allocation_state: "in_linea",
    outcome: "scostamenti",
    text: "Il portafoglio si discosta dal profilo dichiarato sulle misure calcolabili: vedi i confronti sopra.",
  },
  client_score_raw: "6,4",
  client_components: [
    {
      key: "capacita_perdita",
      label: "Capacità di sopportare perdite",
      score: 6,
      detail: "95.430,76 € su patrimonio netto 190.861,53 €.",
    },
    {
      key: "conoscenze",
      label: "Conoscenze/esperienze",
      score: 5,
      detail: "media 2,25/4; tetto al profilo 5/7.",
    },
    {
      key: "liquidita",
      label: "Riserva di liquidità",
      score: 7,
      detail: "20,0 mesi di spese correnti.",
    },
    { key: "obiettivo", label: "Obiettivo dichiarato", score: 6, detail: "Crescita; tetto 6/7." },
    { key: "orizzonte", label: "Orizzonte temporale", score: 7, detail: "20 anni dichiarati." },
    {
      key: "reddito",
      label: "Reddito e risparmio",
      score: 6,
      detail: "reddito 32.000,00 € e spese 23.960,25 €: tasso di risparmio 25,1%.",
    },
    {
      key: "tolleranza",
      label: "Tolleranza al rischio dichiarata",
      score: 5,
      detail: "5/7, usata come tetto di volontà.",
    },
  ],
  target_allocation: [
    {
      label: "Azioni",
      current_weight: "63,0%",
      target_weight: "65,0%",
      current_value: money(1682100, "16.821,00 €"),
      target_value: money(1733940, "17.339,40 €"),
      drift: "-1,9%",
    },
    {
      label: "Obbligazioni",
      current_weight: "36,9%",
      target_weight: "30,0%",
      current_value: money(985500, "9.855,00 €"),
      target_value: money(800280, "8.002,80 €"),
      drift: "6,9%",
    },
    {
      label: "Altro",
      current_weight: "0,0%",
      target_weight: "5,0%",
      current_value: money(0, "0,00 €"),
      target_value: money(133380, "1.333,80 €"),
      drift: "-5,0%",
    },
  ],
  max_theoretical_loss: money(806220, "8.062,20 €"),
  max_loss_ratio: "30,2%",
  loss_capacity: money(9543076, "95.430,76 €"),
  liquidity_months: "20,0 mesi",
  assumptions: [
    "Punteggio cliente = minimo fra tolleranza dichiarata, capacità finanziaria, orizzonte, obiettivo e conoscenze. Scala 1–7: assunzione del motore, non SRI del KID.",
  ],
  missing: [],
  rule: RULE,
  disclaimer: DISCLAIMER,
};

const HISTORY: ProfileHistoryDto = {
  latest: {
    id: "profilo-2026-11-30",
    questionnaire_version: 1,
    completed_on: "30/11/2026",
    answers: [],
    profile_level: 5,
    profile_label: "Bilanciato",
  },
  responses: [
    {
      id: "profilo-2026-11-30",
      questionnaire_version: 1,
      completed_on: "30/11/2026",
      answers: [],
      profile_level: 5,
      profile_label: "Bilanciato",
    },
  ],
  next_review_on: "30/11/2027",
  review_due: false,
};

const EMPTY: ProfileDto = {
  ...REPORT,
  dimensions: [
    { key: "capacita", label: "Capacità di sostenere perdite", points: 0, max_points: 12, score: 1 },
    { key: "propensione", label: "Propensione al rischio", points: 0, max_points: 12, score: 1 },
    { key: "conoscenza", label: "Conoscenza ed esperienza", points: 0, max_points: 9, score: 1 },
  ],
  objective_label: "Preservazione",
  objective_cap: 2,
  knowledge_level: 0,
  profile_level: 1,
  profile_label: "Prudente",
  volatility_band: "0,0%–3,0%",
  coherence: {
    volatility: null,
    volatility_band: "0,0%–3,0%",
    volatility_state: "non_calcolabile",
    volatility_text: "Volatilità non calcolabile: meno di 6 mesi di rendimenti.",
    equity_weight: null,
    equity_target: "10,0%",
    equity_drift: null,
    allocation_state: "non_calcolabile",
    outcome: "non_verificabile",
    text: "Coerenza non verificabile: portafoglio vuoto o misure non calcolabili.",
  },
  client_score_raw: "1,0",
  target_allocation: [
    {
      label: "Azioni",
      current_weight: "0,0%",
      target_weight: "10,0%",
      current_value: money(0, "0,00 €"),
      target_value: money(0, "0,00 €"),
      drift: "0,0%",
    },
    {
      label: "Obbligazioni",
      current_weight: "0,0%",
      target_weight: "85,0%",
      current_value: money(0, "0,00 €"),
      target_value: money(0, "0,00 €"),
      drift: "0,0%",
    },
    {
      label: "Altro",
      current_weight: "0,0%",
      target_weight: "5,0%",
      current_value: money(0, "0,00 €"),
      target_value: money(0, "0,00 €"),
      drift: "0,0%",
    },
  ],
  max_theoretical_loss: null,
  max_loss_ratio: null,
  loss_capacity: money(0, "0,00 €"),
  liquidity_months: "20,0 mesi",
  missing: [
    "Volatilità non calcolabile: meno di 6 mesi di rendimenti nel portafoglio.",
    "Peso azionario non calcolabile: nessuna fetta «Azioni» nell'allocazione per classe.",
    "Nessuna posizione valorizzata: l'allocazione non è calcolabile.",
  ],
};

test("il profilo mostra livello, etichetta, fascia e punteggi per dimensione", () => {
  const page = renderToStaticMarkup(<ProfilePreview data={REPORT} history={HISTORY} />);
  expect(page).toContain('data-profile-level="5"');
  expect(page).toContain("Bilanciato");
  expect(page).toContain('data-profile-band="13,0%–17,0%"');
  expect(page).toContain("13 %–17 %");
  expect(page).toContain('data-profile-dimension="capacita"');
  expect(page).toContain('data-profile-dimension-score="7"');
  expect(page).toContain('data-profile-dimension-points="11"');
  expect(page).toContain('data-profile-dimension-max="12"');
  expect(page).toContain('data-profile-dimension="propensione"');
  expect(page).toContain('data-profile-dimension-score="5"');
  expect(page).toContain('data-profile-dimension="conoscenza"');
  expect(page).toContain('data-profile-dimension-points="6"');
  expect(page).toContain("Crescita");
  expect(page).toContain('data-profile-knowledge-level="3"');
  expect(page).toContain('data-profile-client-score="6,4"');
});

test("la coerenza mostra volatilità, peso azionario e esito", () => {
  const page = renderToStaticMarkup(<ProfilePreview data={REPORT} history={HISTORY} />);
  expect(page).toContain('data-profile-volatility-state="sopra_fascia"');
  expect(page).toContain('data-profile-volatility="20,2%"');
  expect(page).toContain("20,2 %");
  expect(page).toContain("Sopra la fascia");
  expect(page).toContain("La volatilità storica del portafoglio è 20,2%");
  expect(page).toContain('data-profile-equity-weight="63,1%"');
  expect(page).toContain('data-profile-equity-target="65,0%"');
  expect(page).toContain('data-profile-equity-drift="-1,9%"');
  expect(page).toContain('data-profile-allocation-state="in_linea"');
  expect(page).toContain("In linea");
  expect(page).toContain('data-profile-outcome="scostamenti"');
  expect(page).toContain("Scostamenti");
  expect(page).toContain("Il portafoglio si discosta dal profilo dichiarato");
});

test("il peso azionario compare una sola volta: il troncato della tavola non è mostrato", () => {
  const page = renderToStaticMarkup(<ProfilePreview data={REPORT} history={HISTORY} />);
  expect(page).toContain("63,1 %");
  expect(page).not.toContain("63,0 %");
  expect(page).toContain('data-profile-allocation-row="Azioni"');
  expect(page).toContain('data-profile-allocation-target="65,0%"');
  expect(page).toContain('data-profile-allocation-current-minor="1682100"');
  expect(page).toContain('data-profile-allocation-target-minor="1733940"');
  expect(page).toContain('data-profile-allocation-drift="-1,9%"');
  expect(page).toContain('data-profile-allocation-row="Obbligazioni"');
  expect(page).toContain('data-profile-allocation-target="30,0%"');
});

test("perdita teorica, capacità, liquidità e componenti del punteggio", () => {
  const page = renderToStaticMarkup(<ProfilePreview data={REPORT} history={HISTORY} />);
  expect(page).toContain('data-profile-max-loss-minor="806220"');
  expect(page).toContain("8.062,20 €");
  expect(page).toContain('data-profile-max-loss-ratio="30,2%"');
  expect(page).toContain('data-profile-loss-capacity-minor="9543076"');
  expect(page).toContain("95.430,76 €");
  expect(page).toContain('data-profile-liquidity-months="20,0 mesi"');
  expect(page).toContain('data-profile-component="tolleranza"');
  expect(page).toContain('data-profile-component-score="5"');
  expect(page).toContain('data-profile-component="orizzonte"');
  expect(page).toContain('data-profile-component-score="7"');
  expect(page).toContain("20 anni dichiarati.");
  expect(page).toContain("Assunzione del motore, non SRI del KID.");
});

test("regola, ipotesi e disclaimer sono sempre mostrati", () => {
  const page = renderToStaticMarkup(<ProfilePreview data={REPORT} history={HISTORY} />);
  expect(page).toContain("Questionario di autovalutazione in stile MiFID II");
  expect(page).toContain("Autovalutazione, non valutazione di adeguatezza");
  expect(page).toContain("non contiene indicazioni di acquisto o vendita");
  expect(page).not.toContain("adatto");
  expect(page).not.toContain("Non adatto");
});

test("lo storico mostra ultima compilazione e prossima revisione", () => {
  const page = renderToStaticMarkup(<ProfilePreview data={REPORT} history={HISTORY} />);
  expect(page).toContain('data-profile-history-count="1"');
  expect(page).toContain('data-profile-next-review="30/11/2027"');
  expect(page).toContain('data-profile-review-due="0"');
  expect(page).toContain('data-profile-history-row="30/11/2026"');
  expect(page).toContain('data-profile-history-level="5"');
  expect(page).toContain("Prossima revisione il 30/11/2027.");
  expect(page).not.toContain("data-profile-review-reminder");
});

test("il promemoria compare quando la revisione è dovuta", () => {
  const due: ProfileHistoryDto = { ...HISTORY, next_review_on: "30/11/2027", review_due: true };
  const page = renderToStaticMarkup(<ProfilePreview data={REPORT} history={due} />);
  expect(page).toContain('data-profile-review-due="1"');
  expect(page).toContain('data-profile-review-reminder="1"');
  expect(page).toContain("È ora di rivalutare il profilo");
});

test("senza misure la coerenza è non verificabile e i dati mancanti sono dichiarati", () => {
  const page = renderToStaticMarkup(<ProfilePreview data={EMPTY} history={null} />);
  expect(page).toContain('data-profile-level="1"');
  expect(page).toContain("Prudente");
  expect(page).toContain('data-profile-volatility-state="non_calcolabile"');
  expect(page).toContain("Non calcolabile");
  expect(page).toContain('data-profile-equity-weight=""');
  expect(page).toContain('data-profile-allocation-state="non_calcolabile"');
  expect(page).toContain('data-profile-outcome="non_verificabile"');
  expect(page).toContain("Non verificabile");
  expect(page).toContain("Coerenza non verificabile");
  expect(page).toContain("Volatilità non calcolabile: meno di 6 mesi di rendimenti nel portafoglio.");
  expect(page).toContain("Peso azionario non calcolabile");
  expect(page).toContain('data-profile-history-count="0"');
  expect(page).toContain("Nessuna compilazione salvata.");
  expect(page).toContain('data-profile-max-loss-minor=""');
});

test("la Privacy Mode oscura gli importi anche nello stato della vista", () => {
  const page = renderToStaticMarkup(<ProfilePreview data={REPORT} history={HISTORY} privacy />);
  expect(page).toContain("•••••");
  expect(page).not.toContain("95.430,76 €");
  expect(page).not.toContain("8.062,20 €");
  expect(page).not.toContain("16.821,00 €");
  expect(page).toContain('data-profile-level="5"');
  expect(page).toContain("63,1 %");
  expect(page).toContain("20,2 %");
});
