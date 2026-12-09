import { beforeEach, expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";
import type { RebalanceDto } from "../bindings.specta";
import { setLocale } from "../lib/i18n";
import { RebalancePreview, targetsFromDto, validateTargets } from "./Rebalance";

beforeEach(() => {
  setLocale("it");
});

const money = (minor: number, text: string) => ({ minor, currency: "EUR", text });

const RULE =
  "Valori attuali per classe dall'allocazione alla data (look-through dove dichiarato). Scostamento = valore attuale − target sul totale attuale, in euro e in punti percentuali. «Dove destinare i prossimi X €» riempie progressivamente i sottopesi con il solo versamento, senza vendere; il ribilanciamento completo mostra quanto comprare o vendere per tornare al target sul totale attuale. Le classi senza target hanno peso target zero; le classi con target ma senza posizioni compaiono con valore zero. Solo calcolo: non è un ordine di acquisto o vendita.";

/** Golden DOMAIN §9.1/9.2: 70.000/30.000, target 60/40, versamento 10.000. */
const REPORT: RebalanceDto = {
  as_of: "30/11/2026",
  base: "EUR",
  total_value: money(10000000, "100.000,00 €"),
  total_after: money(11000000, "110.000,00 €"),
  contribution: money(1000000, "10.000,00 €"),
  lines: [
    {
      label: "Azioni",
      current: money(7000000, "70.000,00 €"),
      current_weight: "0.7",
      target_weight: "0.6",
      target_now: money(6000000, "60.000,00 €"),
      drift: money(1000000, "10.000,00 €"),
      drift_points: "0.1",
      flagged: true,
      add: money(0, "0,00 €"),
      weight_after: "0.6363636363636363636363636364",
      buy_full: money(0, "0,00 €"),
      sell_full: money(1000000, "10.000,00 €"),
    },
    {
      label: "Obbligazioni",
      current: money(3000000, "30.000,00 €"),
      current_weight: "0.3",
      target_weight: "0.4",
      target_now: money(4000000, "40.000,00 €"),
      drift: money(-1000000, "-10.000,00 €"),
      drift_points: "-0.1",
      flagged: true,
      add: money(1000000, "10.000,00 €"),
      weight_after: "0.3636363636363636363636363636",
      buy_full: money(1000000, "10.000,00 €"),
      sell_full: money(0, "0,00 €"),
    },
  ],
  targets: [
    { label: "Azioni", weight: "0.6" },
    { label: "Obbligazioni", weight: "0.4" },
  ],
  available_classes: ["Azioni", "Obbligazioni"],
  empty: false,
  targets_missing: false,
  rule: RULE,
  missing: [],
};

const MISSING: RebalanceDto = {
  ...REPORT,
  total_value: money(2667600, "26.676,00 €"),
  total_after: money(3667600, "36.676,00 €"),
  lines: [],
  targets: [],
  targets_missing: false,
  rule: RULE,
  missing: [],
};
// Stato iniziale reale: nessun target salvato, righe vuote, classi dichiarate.
const MISSING_TARGETS: RebalanceDto = { ...MISSING, targets_missing: true };

/** Portafoglio vuoto con versamento 10.000 e target 60/40 (test del motore). */
const EMPTY: RebalanceDto = {
  as_of: "30/11/2026",
  base: "EUR",
  total_value: money(0, "0,00 €"),
  total_after: money(1000000, "10.000,00 €"),
  contribution: money(1000000, "10.000,00 €"),
  lines: [
    {
      label: "Azioni",
      current: money(0, "0,00 €"),
      current_weight: "0",
      target_weight: "0.6",
      target_now: money(0, "0,00 €"),
      drift: money(0, "0,00 €"),
      drift_points: "-0.6",
      flagged: true,
      add: money(600000, "6.000,00 €"),
      weight_after: "0.6",
      buy_full: money(0, "0,00 €"),
      sell_full: money(0, "0,00 €"),
    },
    {
      label: "Obbligazioni",
      current: money(0, "0,00 €"),
      current_weight: "0",
      target_weight: "0.4",
      target_now: money(0, "0,00 €"),
      drift: money(0, "0,00 €"),
      drift_points: "-0.4",
      flagged: true,
      add: money(400000, "4.000,00 €"),
      weight_after: "0.4",
      buy_full: money(0, "0,00 €"),
      sell_full: money(0, "0,00 €"),
    },
  ],
  targets: [
    { label: "Azioni", weight: "0.6" },
    { label: "Obbligazioni", weight: "0.4" },
  ],
  available_classes: [],
  empty: true,
  targets_missing: false,
  rule: RULE,
  missing: [],
};

test("la tavola mostra scostamenti, quota del versamento e ribilanciamento completo", () => {
  const page = renderToStaticMarkup(<RebalancePreview data={REPORT} />);
  expect(page).toContain('data-rebalance-total-minor="10000000"');
  expect(page).toContain('data-rebalance-total-after-minor="11000000"');
  expect(page).toContain('data-rebalance-contribution-minor="1000000"');
  expect(page).toContain('data-rebalance-lines="2"');
  expect(page).toContain("100.000,00 €");
  expect(page).toContain("110.000,00 €");
  expect(page).toContain('data-rebalance-line="Azioni"');
  expect(page).toContain('data-rebalance-flagged="1"');
  expect(page).toContain('data-rebalance-current-minor="7000000"');
  expect(page).toContain('data-rebalance-current-weight="0.7"');
  expect(page).toContain('data-rebalance-target-weight="0.6"');
  expect(page).toContain('data-rebalance-target-minor="6000000"');
  expect(page).toContain('data-rebalance-drift-minor="1000000"');
  expect(page).toContain('data-rebalance-drift-points="0.1"');
  expect(page).toContain('data-rebalance-add-minor="0"');
  expect(page).toContain('data-rebalance-buy-minor="0"');
  expect(page).toContain('data-rebalance-sell-minor="1000000"');
  expect(page).toContain("+10 pp");
  expect(page).toContain("63,64 %");
  expect(page).toContain('data-rebalance-line="Obbligazioni"');
  expect(page).toContain('data-rebalance-drift-minor="-1000000"');
  expect(page).toContain('data-rebalance-drift-points="-0.1"');
  expect(page).toContain('data-rebalance-add-minor="1000000"');
  expect(page).toContain('data-rebalance-buy-minor="1000000"');
  expect(page).toContain('data-rebalance-sell-minor="0"');
  expect(page).toContain("-10 pp");
  expect(page).toContain("36,36 %");
  expect(page).toContain("Oltre 5 pp");
  expect(page).toContain("Solo calcolo: non è un ordine di acquisto o vendita");
  expect(page).toContain("Ribilanciamento completo");
});

test("senza target salvati la pagina chiede di impostarli e non inventa righe", () => {
  const page = renderToStaticMarkup(<RebalancePreview data={MISSING_TARGETS} />);
  expect(page).toContain('data-rebalance-targets-missing="1"');
  expect(page).toContain('data-rebalance-lines="0"');
  expect(page).toContain(
    "Nessun target salvato: imposta i pesi target per classe prima di calcolare il ribilanciamento.",
  );
  expect(page).toContain('data-rebalance-available-classes="Azioni|Obbligazioni"');
  expect(page).toContain("Classi disponibili: Azioni, Obbligazioni");
  expect(page).not.toContain('data-rebalance-line="');
  expect(page).toContain('data-rebalance-target="Azioni"');
  expect(page).toContain('data-rebalance-target="Obbligazioni"');
});

test("il portafoglio vuoto dichiara l'assenza di posizioni e alloca il versamento", () => {
  const page = renderToStaticMarkup(<RebalancePreview data={EMPTY} />);
  expect(page).toContain('data-rebalance-empty="1"');
  expect(page).toContain(
    "Nessuna posizione valorizzata: il ribilanciamento è calcolabile solo con un versamento e i target salvati.",
  );
  expect(page).toContain('data-rebalance-total-minor="0"');
  expect(page).toContain('data-rebalance-total-after-minor="1000000"');
  expect(page).toContain('data-rebalance-add-minor="600000"');
  expect(page).toContain('data-rebalance-add-minor="400000"');
  expect(page).toContain('data-rebalance-weight-after="0.6"');
  expect(page).toContain('data-rebalance-weight-after="0.4"');
  expect(page).toContain('data-rebalance-buy-minor="0"');
  expect(page).toContain('data-rebalance-sell-minor="0"');
  expect(page).toContain("6.000,00 €");
});

test("lo stato d'errore mostra il messaggio e Riprova, senza tavola", () => {
  const page = renderToStaticMarkup(
    <RebalancePreview data={REPORT} error="motore non raggiungibile" />,
  );
  expect(page).toContain("Ribilanciamento non calcolato: motore non raggiungibile");
  expect(page).toContain("Riprova");
  expect(page).not.toContain('data-rebalance-line="Azioni"');
  expect(page).not.toContain('data-rebalance-line="Obbligazioni"');
});

test("la Privacy Mode oscura gli importi anche nello stato della vista", () => {
  const page = renderToStaticMarkup(<RebalancePreview data={REPORT} privacy />);
  expect(page).toContain("•••••");
  expect(page).not.toContain("100.000,00 €");
  expect(page).not.toContain("70.000,00 €");
  expect(page).not.toContain("10.000,00 €");
  expect(page).toContain('data-rebalance-total-minor="10000000"');
  expect(page).toContain('data-rebalance-drift-minor="1000000"');
  expect(page).toContain("+10 pp");
  expect(page).toContain("60 %");
});

test("il modulo target mostra i pesi salvati e la somma", () => {
  const page = renderToStaticMarkup(<RebalancePreview data={REPORT} />);
  expect(page).toContain('data-rebalance-target="Azioni"');
  expect(page).toContain('value="60"');
  expect(page).toContain('data-rebalance-target="Obbligazioni"');
  expect(page).toContain('value="40"');
  expect(page).toContain("Somma dei target");
  expect(page).toContain("100 %");
  expect(page).toContain("Salva target");
});

test("i target orfani restano visibili con il loro peso e dichiarati tali", () => {
  const rows = targetsFromDto({
    ...REPORT,
    targets: [
      { label: "Azioni", weight: "0.5" },
      { label: "Obbligazioni", weight: "0.3" },
      { label: "Liquidità", weight: "0.2" },
    ],
  });
  expect(rows.map((row) => row.label)).toEqual(["Azioni", "Obbligazioni", "Liquidità"]);
  expect(rows[2]?.orphan).toBe(true);
  expect(rows[2]?.weight).toBe("20");
  expect(rows[0]?.orphan).toBe(false);
  expect(rows[0]?.weight).toBe("50");
  const page = renderToStaticMarkup(
    <RebalancePreview
      data={{
        ...REPORT,
        targets: [
          { label: "Azioni", weight: "0.5" },
          { label: "Obbligazioni", weight: "0.3" },
          { label: "Liquidità", weight: "0.2" },
        ],
      }}
    />,
  );
  expect(page).toContain('data-rebalance-target="Liquidità"');
  expect(page).toContain('value="20"');
  expect(page).toContain("Classe non presente in portafoglio.");
});

test("la validazione dei target rifiuta pesi fuori intervallo e somma diversa da 100", () => {
  expect(validateTargets(targetsFromDto(REPORT))).toBeNull();
  expect(
    validateTargets([
      { label: "Azioni", weight: "60", orphan: false },
      { label: "Obbligazioni", weight: "30", orphan: false },
    ]),
  ).toBe("I pesi target devono sommare al 100%.");
  expect(
    validateTargets([
      { label: "Azioni", weight: "120", orphan: false },
      { label: "Obbligazioni", weight: "-20", orphan: false },
    ]),
  ).toBe("Ogni peso target deve essere un numero tra 0 e 100.");
  expect(
    validateTargets([
      { label: "Azioni", weight: "abc", orphan: false },
      { label: "Obbligazioni", weight: "40", orphan: false },
    ]),
  ).toBe("Ogni peso target deve essere un numero tra 0 e 100.");
});
