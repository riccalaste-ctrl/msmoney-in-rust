import { useState } from "react";
import type { Story } from "@ladle/react";

import { App, type ScreenId, type Theme } from "../App";
import { BudgetPreview } from "./Budget";
import { ComparePreview } from "./Compare";
import { SavingsPreview } from "./Savings";
import { CashflowPreview } from "./Cashflow";
import { InsightsPreview } from "./Insights";
import { EMPTY_DRAFT, EnvelopesPreview } from "./Envelopes";
import { SchedulePreview } from "./Schedule";
import { AgendaPreview } from "./Agenda";
import { PortfolioRegisterPreview } from "./PortfolioRegister";
import { SecurityCardPreview } from "./SecurityCard";
import { OperationsPreview } from "./Operations";
import { LotsPreview } from "./Lots";
import { PerformancePreview } from "./Performance";
import { AllocationPreview } from "./Allocation";
import { RiskPreview } from "./Risk";
import { CostsPreview } from "./Costs";
import { EvolutionPreview } from "./Evolution";
import { VehiclesPreview } from "./Vehicles";
import { PensionPreview } from "./Pension";
import { CreditsPreview } from "./Credits";
import { DecumulationPreview } from "./Decumulation";
import { MortgageSimulatorPreview } from "./MortgageSimulator";
import { LifeLinePreview } from "./LifeLine";
import { ScenariosPreview } from "./Scenarios";
import {
  DECUMULATION_DEPLETION,
  DECUMULATION_EMPTY,
  DECUMULATION_FORM_GOLDEN_A,
  DECUMULATION_GOLDEN_A,
} from "./DecumulationFixtures";
import {
  MORTGAGE_FORM_GOLDEN_A,
  MORTGAGE_FORM_SURROGA,
  MORTGAGE_FORM_VUOTO,
  MORTGAGE_GOLDEN_A,
  MORTGAGE_SURROGA,
  MORTGAGE_VUOTO,
} from "./MortgageSimulatorFixtures";
import {
  LIFELINE_AZZERAMENTO,
  LIFELINE_GOLDEN_A,
  LIFELINE_VUOTO,
} from "./LifeLineFixtures";
import {
  SCENARIO_CROLLO,
  SCENARIO_GOLDEN_A,
  SCENARIO_VUOTO,
} from "./ScenariosFixtures";
import {
  ACTIVITY_GOLDEN_A,
  ACTIVITY_IN_PERDITA,
  ACTIVITY_VUOTO,
} from "./ActivitySummaryFixtures";
import { DOCUMENTS_GOLDEN_A, DOCUMENTS_VUOTO } from "./DocumentsFixtures";
import {
  COUNTERPARTIES_GOLDEN_A,
  COUNTERPARTIES_VUOTO,
} from "./CounterpartiesFixtures";
import { OPEN_ITEMS_GOLDEN_A, OPEN_ITEMS_VUOTO } from "./OpenItemsFixtures";
import { VAULT_PIENA, VAULT_VUOTA } from "./DocumentVaultFixtures";
import { DocumentVaultPreview } from "./DocumentVault";
import { ArchiveTransferPreview } from "./ArchiveTransfer";
import { ChronologyPreview } from "./Chronology";
import { CRONOLOGIA_PIENA, CRONOLOGIA_VUOTA } from "./ChronologyFixtures";
import { SearchPreview } from "./Search";
import { BacktestPreview } from "./Backtest";
import { CurrencyPreview } from "./Currency";
import { NetworkPreview } from "./Network";
import { Security } from "./Security";
import { Appearance } from "./Appearance";
import { Shortcuts } from "./Shortcuts";
import { About } from "./About";
import { DEFAULT_SHORTCUTS } from "../lib/shortcuts";
import { RETE_PIENA } from "./NetworkFixtures";
import { CAMBI_PIENO } from "./CurrencyFixtures";
import { PROVA_STORICA } from "./BacktestFixtures";
import { DeductiblePreview } from "./Deductible";
import { DEDUCIBILI_PIENO, DEDUCIBILI_VUOTO } from "./DeductibleFixtures";
import { TaxDeadlinesPreview } from "./TaxDeadlines";
import { SCADENZE_FISCALI } from "./TaxDeadlinesFixtures";
import { TaxRulesPreview } from "./TaxRules";
import { REGOLE_IN_VIGORE } from "./TaxRulesFixtures";
import { RICERCA_PIENA, RICERCA_SENZA_RISULTATI, RICERCA_VUOTA } from "./SearchFixtures";
import {
  ATTEPRIMA_PIENA,
  ATTEPRIMA_VUOTA,
  TRASFERIMENTO_PIENO,
  TRASFERIMENTO_VUOTO,
} from "./ArchiveTransferFixtures";
import { ActivitySummaryPreview } from "./ActivitySummary";
import { DocumentsPreview } from "./Documents";
import { CounterpartiesPreview } from "./Counterparties";
import { OpenItemsPreview } from "./OpenItems";
import { ArchiveReportsPieno, ArchiveReportsVuoto } from "./ArchiveReports";
import { ProfilePreview } from "./Profile";
import { RebalancePreview } from "./Rebalance";
import { InvestmentIncomePreview } from "./InvestmentIncome";
import { AnnualTaxPreview } from "./AnnualTax";
import { RealizedPreview } from "./Realized";
import { DeclarationPreview } from "./Declaration";
import { SellSimulatorPreview } from "./SellSimulator";
import { WealthPreview } from "./Wealth";
import { DebtsView } from "./Debts";
import type {
  BudgetDto,
  BudgetRowDto,
  CashflowDto,
  CashflowMonthDto,
  ComparisonDto,
  ComparisonRowDto,
  DemoBundle,
  EnvelopeDto,
  EnvelopesDto,
  InsightDto,
  InsightsDto,
  AgendaDto,
  MoneyDto,
  PortfolioRegisterDto,
  SecurityCardDto,
  SecurityOperationsDto,
  LotsRegisterDto,
  OverviewDto,
  PerformanceReportDto,
  AllocationReportDto,
  RiskDto,
  CostsDto,
  EvolutionDto,
  VehiclesDto,
  PensionDto,
  CreditsDto,
  ProfileDto,
  ProfileHistoryDto,
  RebalanceDto,
  AnnualTaxDto,
  DeclarationDto,
  DeclarationRowDto,
  SellSimulatorDto,
  RealizedDto,
  DebtsDto,
  WealthDto,
  PassiveIncomeDto,
  SavingsDto,
  SavingsPointDto,
} from "../bindings.specta";
import type {
  ScheduleDto,
  ScheduleEntryDto,
  ScheduleKindTotalDto,
  ScheduleMonthDto,
} from "../bindings.specta";
import { demo } from "../lib/demo";

export default {
  title: "Schermate",
};

function screenStory(screen: ScreenId, leaf?: string): Story {
  return function ScreenStory() {
    const params = new URLSearchParams(window.location.search);
    const theme: Theme = params.get("theme") === "dark" ? "dark" : "light";
    const density = params.get("density") === "compact" ? "compact" : "comfortable";
    return (
      <App
        initialUnlocked
        initialScreen={screen}
        initialLeaf={leaf}
        initialTheme={theme}
        initialDensity={density}
      />
    );
  };
}

export const Panoramica = screenStory("overview");
export const Agenda = screenStory("agenda");
export const Conti = screenStory("accounts");
export const Importazione = screenStory("import");
export const Registro = screenStory("ledger");
export const Regole = screenStory("rules");
export const Beneficiari = screenStory("payees");
export const Categorie = screenStory("categories");
export const Flussi = screenStory("flows");
export const Entrate = screenStory("income");
export const Uscite = screenStory("expenses");
export const Budget = screenStory("budget");
export const Scadenze = screenStory("schedule");
export const Confronti = screenStory("compare");
export const Risparmio = screenStory("savings");
export const PrevisioneCassa = screenStory("cashflow");
export const Insight = screenStory("insights");
export const Salvadanai = screenStory("envelopes");
export const Riconciliazione = screenStory("reconciliation");
export const Portafoglio = screenStory("portfolio");
export const SchedaStrumento = screenStory("portfolio", "portfolio-card");
export const Operazioni = screenStory("portfolio", "portfolio-operations");
export const Lotti = screenStory("portfolio", "portfolio-lots");
export const Performance = screenStory("portfolio", "portfolio-performance");
export const Allocazione = screenStory("portfolio", "portfolio-allocation");
export const Rischio = screenStory("portfolio", "portfolio-risk");
export const Costi = screenStory("portfolio", "portfolio-costs");
export const Profilo = screenStory("portfolio", "portfolio-profile");
export const Ribilanciamento = screenStory("portfolio", "portfolio-rebalance");
export const RedditoInvestimenti = screenStory("portfolio", "portfolio-income");
export const Patrimonio = screenStory("wealth");
export const Evoluzione = screenStory("evolution");
export const Veicoli = screenStory("vehicles");
export const Previdenza = screenStory("pension");
export const Crediti = screenStory("credits");
export const Debiti = screenStory("debts");
export const Rendiconti = screenStory("reports");
export const Analisi = screenStory("analysis");
export const Pianificazione = screenStory("planning");
export const Decumulo = screenStory("decumulation");
export const SimulatoreMutui = screenStory("mortgage-simulator");
export const LineaVita = screenStory("lifeline");
export const Scenari = screenStory("scenarios");
export const Attivita = screenStory("activity-summary");
export const Documenti = screenStory("documents");
export const Controparti = screenStory("counterparties");
export const IncassiPagamenti = screenStory("open-items");
export const ArchivioReport = screenStory("archive-reports");
export const ArchivioCassaforte = screenStory("vault");
export const ArchivioEsportaImporta = screenStory("transfer");
export const ArchivioCronologia = screenStory("chronology");
export const Ricerca = screenStory("search");
export const RegoleInVigore = screenStory("tax-rules");
export const ScadenzeFiscali = screenStory("tax-deadlines");
export const SpeseDetraibili = screenStory("deductible");
export const ProvaSullaStoria = screenStory("backtest");
export const Cambi = screenStory("currency");
export const Rete = screenStory("network");
export const Sicurezza = screenStory("security");
export const Aspetto = screenStory("appearance");
export const Scorciatoie = screenStory("shortcuts");
export const Informazioni = screenStory("about");
export const Impostazioni = screenStory("settings");

/** Banco di prova per il requisito M1-06a: 100.000 righe nel Registro. */
function stressBundle(): DemoBundle {
  const base = demo.periods[0]?.ledger ?? [];
  if (base.length === 0) return demo;
  const ledger = Array.from({ length: 100_000 }, (_, index) => {
    const row = base[index % base.length]!;
    return {
      ...row,
      id: `stress-${index}`,
      posting_id: `stress-posting-${index}`,
      memo: `${row.memo} · ${index}`,
    };
  });
  return {
    ...demo,
    periods: demo.periods.map((period, index) =>
      index === 0 ? { ...period, ledger } : period,
    ),
  };
}

function money(minor: number, text: string) {
  return { minor, currency: "EUR", text };
}

/** Testo italiano da un importo in centesimi: solo per i totali delle storie. */
function sumMoney(minor: number) {
  const sign = minor < 0 ? "-" : "";
  const abs = Math.abs(minor);
  const euros = Math.floor(abs / 100).toLocaleString("it-IT");
  return money(minor, `${sign}${euros},${String(abs % 100).padStart(2, "0")} €`);
}

/** Un budget di prova: gli importi sono già calcolati, come dal motore. */
function budgetRow(overrides: Partial<BudgetRowDto> = {}): BudgetRowDto {
  return {
    category_id: "cat-dentro",
    name: "Spesa alimentare",
    budget: money(40000, "400,00 €"),
    carry: money(0, "0,00 €"),
    available: money(40000, "400,00 €"),
    spent: money(18000, "180,00 €"),
    remaining: money(22000, "220,00 €"),
    usage: "45,0%",
    usage_ratio: 0.45,
    state: "within",
    state_label: "dentro il limite",
    months: 1,
    months_label: "mensile",
    carry_over: false,
    over: false,
    ...overrides,
  };
}

function budgetReport(rows: BudgetRowDto[], window: "monthly" | "annual" = "monthly"): BudgetDto {
  const total = (pick: (row: BudgetRowDto) => number) =>
    rows.reduce((sum, row) => sum + pick(row), 0);
  const within = rows.filter((row) => row.state === "within").length;
  const warning = rows.filter((row) => row.state === "warning").length;
  const over = rows.filter((row) => row.state === "over").length;
  return {
    start: "2026-11-01",
    end: "2026-11-30",
    window,
    window_label: window === "monthly" ? "mensile" : "annuale",
    months: window === "monthly" ? 1 : 12,
    rows,
    budget_total: sumMoney(total((row) => row.budget.minor)),
    carry_total: sumMoney(total((row) => row.carry.minor)),
    available_total: sumMoney(total((row) => row.available.minor)),
    spent_total: sumMoney(total((row) => row.spent.minor)),
    remaining_total: sumMoney(total((row) => row.remaining.minor)),
    within,
    warning,
    over,
    alerts: rows
      .filter((row) => row.state !== "within")
      .map((row) => ({
        category_id: row.category_id,
        name: row.name,
        state: row.state,
        state_label: row.state_label,
        amount:
          row.state === "over" ? sumMoney(-row.remaining.minor) : row.remaining,
      })),
    warning_at: "80%",
  };
}

/** Stati rilevanti del budget, con dati fissi: dentro, soglia, superato, riporto, vuoto. */
export const BudgetDentro: Story = () => (
  <BudgetPreview data={budgetReport([budgetRow()])} />
);

export const BudgetSoglia: Story = () => (
  <BudgetPreview
    data={budgetReport([
      budgetRow({
        category_id: "cat-soglia",
        name: "Ristoranti",
        spent: money(34000, "340,00 €"),
        remaining: money(6000, "60,00 €"),
        usage: "85,0%",
        usage_ratio: 0.85,
        state: "warning",
        state_label: "vicino al limite",
      }),
    ])}
  />
);

export const BudgetSuperato: Story = () => (
  <BudgetPreview
    data={budgetReport([
      budgetRow({
        category_id: "cat-superato",
        name: "Viaggi",
        spent: money(52000, "520,00 €"),
        remaining: money(-12000, "-120,00 €"),
        usage: "130,0%",
        usage_ratio: 1.3,
        state: "over",
        state_label: "superato",
        over: true,
      }),
    ])}
  />
);

export const BudgetConRiporto: Story = () => (
  <BudgetPreview
    data={budgetReport([
      budgetRow({
        category_id: "cat-riporto",
        name: "Bollette",
        budget: money(20000, "200,00 €"),
        carry: money(10000, "100,00 €"),
        available: money(30000, "300,00 €"),
        spent: money(24000, "240,00 €"),
        remaining: money(6000, "60,00 €"),
        usage: "80,0%",
        usage_ratio: 0.8,
        state: "warning",
        state_label: "vicino al limite",
        carry_over: true,
      }),
    ])}
  />
);

export const BudgetVuoto: Story = () => (
  <BudgetPreview data={budgetReport([], "annual")} activeWindow="annual" />
);

/** Una voce di calendario con importi già calcolati, come dal motore. */
function scheduleEntry(overrides: Partial<ScheduleEntryDto> = {}): ScheduleEntryDto {
  const date = overrides.date ?? "2026-12-12";
  const item = overrides.item_id ?? "sched-luce";
  return {
    id: `${item}:${date}`,
    item_id: item,
    name: "Bolletta luce",
    date,
    amount: money(-12000, "-120,00 €"),
    cadence: "mensile",
    cadence_label: "mensile",
    kind: "other",
    kind_label: "altro",
    state: "due",
    state_label: "imminente",
    category: "Utenze",
    source: "schedule",
    ...overrides,
  };
}

/** Calendario coerente coi propri totali: mesi anche vuoti, tipi e conteggi. */
function scheduleReport(entries: ScheduleEntryDto[], monthStarts: string[]): ScheduleDto {
  const months_detail: ScheduleMonthDto[] = monthStarts.map((month) => {
    const rows = entries.filter((entry) => entry.date.startsWith(month.slice(0, 7)));
    return {
      month,
      label: monthLabel(month),
      entries: rows,
      total: sumMoney(rows.reduce((sum, row) => sum + row.amount.minor, 0)),
    };
  });
  const kinds = new Map<string, { label: string; total: number; count: number }>();
  for (const entry of entries) {
    const current = kinds.get(entry.kind) ?? { label: entry.kind_label, total: 0, count: 0 };
    current.total += entry.amount.minor;
    current.count += 1;
    kinds.set(entry.kind, current);
  }
  const kind_totals: ScheduleKindTotalDto[] = [...kinds].map(([kind, value]) => ({
    kind,
    kind_label: value.label,
    total: sumMoney(value.total),
    count: value.count,
  }));
  return {
    as_of: monthStarts[0] ?? "2026-12-01",
    from: monthStarts[0] ?? "2026-12-01",
    to: monthStarts[monthStarts.length - 1] ?? "2026-12-31",
    months: months_detail.length,
    horizon_days: 7,
    entries,
    months_detail,
    kind_totals,
    total: sumMoney(entries.reduce((sum, entry) => sum + entry.amount.minor, 0)),
    overdue: entries.filter((entry) => entry.state === "overdue").length,
    due: entries.filter((entry) => entry.state === "due").length,
    future: entries.filter((entry) => entry.state === "future").length,
    kind_rule:
      "tributo se il nome o la categoria parla di IMU/F24/tasse o il tag è «tributo»; rata per rata/mutuo/prestito/finanziamento; abbonamento per abbonamento/netflix/spotify/palestra/canone; altrimenti altro",
    detection_rule:
      "abbonamento rilevato: stessa controparte, importo entro ±5%, almeno 3 movimenti in almeno 3 mesi; prossimo addebito = ultimo + 1 mese",
  };
}

function monthLabel(month: string): string {
  const names = [
    "Gennaio",
    "Febbraio",
    "Marzo",
    "Aprile",
    "Maggio",
    "Giugno",
    "Luglio",
    "Agosto",
    "Settembre",
    "Ottobre",
    "Novembre",
    "Dicembre",
  ];
  const [year, index] = month.split("-");
  return `${names[Number(index) - 1]} ${year}`;
}

/** Stati rilevanti delle scadenze: imminenti, mese vuoto, scaduta, una tantum, vuoto. */
export const ScadenzeImminenti: Story = () => (
  <SchedulePreview
    data={scheduleReport(
      [
        scheduleEntry(),
        scheduleEntry({
          item_id: "sched-affitto",
          name: "Affitto",
          date: "2027-01-01",
          amount: money(-95000, "-950,00 €"),
          state: "future",
          state_label: "futura",
          cadence: "mensile",
          cadence_label: "mensile",
          category: "Casa",
        }),
        scheduleEntry({
          item_id: "sched-palestra",
          name: "Palestra",
          date: "2026-12-20",
          amount: money(-4000, "-40,00 €"),
          kind: "subscription",
          kind_label: "abbonamento",
          source: "detected",
          category: null,
        }),
      ],
      ["2026-12-01", "2027-01-01", "2027-02-01"],
    )}
  />
);

export const ScadenzeMeseVuoto: Story = () => (
  <SchedulePreview
    data={scheduleReport(
      [
        scheduleEntry({
          item_id: "sched-affitto",
          name: "Affitto",
          date: "2027-01-01",
          amount: money(-95000, "-950,00 €"),
          state: "future",
          state_label: "futura",
          category: "Casa",
        }),
      ],
      ["2026-12-01", "2027-01-01", "2027-02-01"],
    )}
  />
);

export const ScadenzeScaduta: Story = () => (
  <SchedulePreview
    data={scheduleReport(
      [
        scheduleEntry({
          item_id: "sched-mutuo",
          name: "Rata mutuo",
          date: "2026-11-15",
          amount: money(-50000, "-500,00 €"),
          kind: "installment",
          kind_label: "rata",
          state: "overdue",
          state_label: "scaduta",
          category: "Casa",
        }),
      ],
      ["2026-11-01", "2026-12-01", "2027-01-01"],
    )}
  />
);

export const ScadenzeUnaTantum: Story = () => (
  <SchedulePreview
    data={scheduleReport(
      [
        scheduleEntry({
          item_id: "sched-imu",
          name: "IMU 2026",
          date: "2026-12-18",
          amount: money(-23000, "-230,00 €"),
          cadence: "una tantum",
          cadence_label: "una tantum",
          kind: "tax",
          kind_label: "tributo",
          state: "due",
          state_label: "imminente",
          category: null,
        }),
      ],
      ["2026-12-01", "2027-01-01", "2027-02-01"],
    )}
  />
);

export const ScadenzeVuoto: Story = () => (
  <SchedulePreview data={scheduleReport([], ["2026-12-01", "2027-01-01", "2027-02-01"])} />
);

/** Una riga di confronto con importi e percentuali già calcolati, come dal motore. */
function compareRow(overrides: Partial<ComparisonRowDto> = {}): ComparisonRowDto {
  const a = overrides.a ?? money(40000, "400,00 €");
  const b = overrides.b ?? money(46000, "460,00 €");
  const state = overrides.state ?? (a.minor === 0 ? "new" : b.minor === 0 ? "gone" : "both");
  const percent = a.minor === 0 ? null : (b.minor - a.minor) / Math.abs(a.minor);
  return {
    key: "cat-alimentari",
    name: "Spesa alimentare",
    a,
    b,
    delta: sumMoney(b.minor - a.minor),
    percent,
    percent_text:
      percent === null
        ? null
        : `${percent > 0 ? "+" : ""}${(percent * 100).toFixed(1).replace(".", ",")}%`,
    state,
    state_label:
      state === "new" ? "solo nel secondo" : state === "gone" ? "solo nel primo" : "in entrambi",
    ...overrides,
  };
}

/** Confronto coerente coi propri totali, come lo restituirebbe il motore. */
function compareReport(rows: ComparisonRowDto[]): ComparisonDto {
  const totalA = rows.reduce((sum, row) => sum + row.a.minor, 0);
  const totalB = rows.reduce((sum, row) => sum + row.b.minor, 0);
  const percent = totalA === 0 ? null : (totalB - totalA) / Math.abs(totalA);
  return {
    a: { from: "2026-11-01", to: "2026-11-30", label: "Novembre 2026", days: 30 },
    b: { from: "2026-12-01", to: "2026-12-31", label: "Dicembre 2026", days: 31 },
    mode: "previous",
    rows,
    total_a: sumMoney(totalA),
    total_b: sumMoney(totalB),
    delta: sumMoney(totalB - totalA),
    percent,
    percent_text:
      percent === null
        ? null
        : `${percent > 0 ? "+" : ""}${(percent * 100).toFixed(1).replace(".", ",")}%`,
    new_count: rows.filter((row) => row.state === "new").length,
    gone_count: rows.filter((row) => row.state === "gone").length,
    rule: "somme dei movimenti economici (entrate e uscite) per categoria in valuta base; differenza = B − A; percentuale rispetto ad A e assente se A è zero; righe ordinate per differenza assoluta",
  };
}

/** Stati rilevanti del confronto: misti, solo aumento, solo calo, una volta sola, vuoto. */
export const ConfrontiMisti: Story = () => (
  <ComparePreview
    data={compareReport([
      compareRow({
        key: "cat-viaggi",
        name: "Viaggi",
        a: sumMoney(0),
        b: sumMoney(30000),
      }),
      compareRow({
        key: "cat-alimentari",
        name: "Spesa alimentare",
        a: sumMoney(40000),
        b: sumMoney(46000),
      }),
      compareRow({
        key: "cat-ristoranti",
        name: "Ristoranti",
        a: sumMoney(12000),
        b: sumMoney(6000),
      }),
      compareRow({
        key: "cat-palestra",
        name: "Palestra",
        a: sumMoney(4000),
        b: sumMoney(0),
      }),
    ])}
  />
);

export const ConfrontiSoloAumento: Story = () => (
  <ComparePreview
    data={compareReport([
      compareRow({
        key: "cat-alimentari",
        name: "Spesa alimentare",
        a: sumMoney(40000),
        b: sumMoney(46000),
      }),
      compareRow({
        key: "cat-bollette",
        name: "Bollette",
        a: sumMoney(18000),
        b: sumMoney(19500),
      }),
    ])}
  />
);

export const ConfrontiSoloCalo: Story = () => (
  <ComparePreview
    data={compareReport([
      compareRow({
        key: "cat-ristoranti",
        name: "Ristoranti",
        a: sumMoney(12000),
        b: sumMoney(5000),
      }),
      compareRow({
        key: "cat-viaggi",
        name: "Viaggi",
        a: sumMoney(9000),
        b: sumMoney(4000),
      }),
    ])}
  />
);

export const ConfrontiUnaSolaVolta: Story = () => (
  <ComparePreview
    data={compareReport([
      compareRow({
        key: "cat-assicurazione",
        name: "Assicurazione auto",
        a: sumMoney(0),
        b: sumMoney(28000),
      }),
      compareRow({
        key: "cat-palestra",
        name: "Palestra",
        a: sumMoney(4000),
        b: sumMoney(0),
      }),
    ])}
  />
);

export const ConfrontiVuoto: Story = () => <ComparePreview data={compareReport([])} />;

/** Un punto della tendenza con importi e tasso già calcolati, come dal motore. */
function savingsPoint(
  from: string,
  label: string,
  incomeMinor: number,
  expensesMinor: number,
): SavingsPointDto {
  const saved = incomeMinor - expensesMinor;
  const rate = incomeMinor > 0 ? saved / incomeMinor : null;
  return {
    from,
    to: from,
    label,
    income: sumMoney(incomeMinor),
    expenses: sumMoney(expensesMinor),
    saved: sumMoney(saved),
    rate,
    rate_text:
      rate === null
        ? null
        : `${rate > 0 ? "+" : ""}${(rate * 100).toFixed(1).replace(".", ",")}%`,
  };
}

/** Risparmio coerente coi propri totali: l'ultimo punto è il periodo scelto. */
function savingsReport(
  trend: SavingsPointDto[],
  reserveMinor: number,
  monthlyMinor: number,
): SavingsDto {
  const last = trend[trend.length - 1]!;
  const emergency = monthlyMinor > 0 ? reserveMinor / monthlyMinor : null;
  return {
    from: last.from,
    to: last.to,
    label: last.label,
    days: 30,
    months: trend.length,
    income: last.income,
    expenses: last.expenses,
    saved: last.saved,
    rate: last.rate,
    rate_text: last.rate_text,
    reserve: sumMoney(reserveMinor),
    monthly_expenses: sumMoney(monthlyMinor),
    emergency_months: emergency,
    emergency_text:
      emergency === null ? null : emergency.toFixed(1).replace(".", ","),
    trend,
    rule: "tasso di risparmio = (entrate − uscite) / entrate, assente quando le entrate non sono positive; fondo di emergenza = liquidità a fine periodo / uscite medie mensili effettive del periodo, assente senza uscite; tendenza = ultimi periodi dello stesso tipo del periodo scelto, dal più vecchio al riferimento",
  };
}

/** Stati rilevanti del risparmio: tendenza in crescita, negativo, senza entrate, riserva bassa, vuoto. */
export const RisparmioInCrescita: Story = () => (
  <SavingsPreview
    data={savingsReport(
      [
        savingsPoint("2026-06-01", "Giugno 2026", 290000, 240000),
        savingsPoint("2026-07-01", "Luglio 2026", 290000, 225000),
        savingsPoint("2026-08-01", "Agosto 2026", 295000, 210000),
        savingsPoint("2026-09-01", "Settembre 2026", 295000, 195000),
        savingsPoint("2026-10-01", "Ottobre 2026", 300000, 180000),
        savingsPoint("2026-11-01", "Novembre 2026", 300000, 165000),
      ],
      1560000,
      165000,
    )}
  />
);

export const RisparmioNegativo: Story = () => (
  <SavingsPreview
    data={savingsReport(
      [
        savingsPoint("2026-10-01", "Ottobre 2026", 300000, 305000),
        savingsPoint("2026-11-01", "Novembre 2026", 300000, 340000),
      ],
      420000,
      340000,
    )}
  />
);

export const RisparmioSenzaEntrate: Story = () => (
  <SavingsPreview
    data={savingsReport(
      [
        savingsPoint("2026-10-01", "Ottobre 2026", 0, 120000),
        savingsPoint("2026-11-01", "Novembre 2026", 0, 95000),
      ],
      300000,
      95000,
    )}
  />
);

export const RisparmioRiservaBassa: Story = () => (
  <SavingsPreview
    data={savingsReport(
      [
        savingsPoint("2026-10-01", "Ottobre 2026", 210000, 195000),
        savingsPoint("2026-11-01", "Novembre 2026", 210000, 200000),
      ],
      110000,
      200000,
    )}
  />
);

export const RisparmioVuoto: Story = () => (
  <SavingsPreview
    data={savingsReport(
      [
        savingsPoint("2026-09-01", "Settembre 2026", 0, 0),
        savingsPoint("2026-10-01", "Ottobre 2026", 0, 0),
        savingsPoint("2026-11-01", "Novembre 2026", 0, 0),
      ],
      0,
      0,
    )}
  />
);

/** I dodici mesi della finestra di previsione, dal mese dopo il riferimento. */
const CASHFLOW_MONTHS: Array<[string, string]> = [
  ["2026-12-01", "Dicembre 2026"],
  ["2027-01-01", "Gennaio 2027"],
  ["2027-02-01", "Febbraio 2027"],
  ["2027-03-01", "Marzo 2027"],
  ["2027-04-01", "Aprile 2027"],
  ["2027-05-01", "Maggio 2027"],
  ["2027-06-01", "Giugno 2027"],
  ["2027-07-01", "Luglio 2027"],
  ["2027-08-01", "Agosto 2027"],
  ["2027-09-01", "Settembre 2027"],
  ["2027-10-01", "Ottobre 2027"],
  ["2027-11-01", "Novembre 2027"],
];

type CashflowMonthSeed = [label: string, month: string, inflowMinor: number, outflowMinor: number];
type CashflowCriticalSeed = {
  month: string;
  date: string;
  causes: Array<[name: string, date: string, amountMinor: number]>;
};

function cashflowMonths(inflowMinor: number, outflowMinor: number): CashflowMonthSeed[] {
  return CASHFLOW_MONTHS.map(([month, label]) => [label, month, inflowMinor, outflowMinor]);
}

/** Previsione coerente coi propri totali: il saldo scorre mese per mese. */
function cashflowReport(
  openingMinor: number,
  thresholdMinor: number | null,
  months: CashflowMonthSeed[],
  critical: CashflowCriticalSeed[] = [],
): CashflowDto {
  let balance = openingMinor;
  const detail: CashflowMonthDto[] = months.map(([label, month, inflowMinor, outflowMinor]) => {
    balance += inflowMinor - outflowMinor;
    return {
      month,
      label,
      inflow: sumMoney(inflowMinor),
      outflow: sumMoney(outflowMinor),
      net: sumMoney(inflowMinor - outflowMinor),
      balance: sumMoney(balance),
      low: sumMoney(balance),
      critical: critical.some((entry) => entry.month === month),
    };
  });
  const inflowTotal = months.reduce((sum, entry) => sum + entry[2], 0);
  const outflowTotal = months.reduce((sum, entry) => sum + entry[3], 0);
  return {
    as_of: "2026-11-30",
    from: "2026-12-01",
    to: "2027-11-30",
    months: months.length,
    opening: sumMoney(openingMinor),
    threshold: thresholdMinor === null ? null : sumMoney(thresholdMinor),
    months_detail: detail,
    closing: sumMoney(balance),
    inflow: sumMoney(inflowTotal),
    outflow: sumMoney(outflowTotal),
    critical: critical.map((entry) => {
      const row = detail.find((month) => month.month === entry.month);
      return {
        month: entry.month,
        label: row?.label ?? "",
        date: entry.date,
        balance: row?.balance ?? sumMoney(balance),
        causes: entry.causes.map(([name, date, amountMinor]) => ({
          name,
          date,
          amount: sumMoney(amountMinor),
        })),
      };
    }),
    entries: months.length,
    missing:
      months.length === 0
        ? "nessuna scadenza né ricorrenza nella finestra: il saldo atteso resta quello attuale"
        : null,
    rule: "saldo atteso = liquidità a fine periodo + incassi e pagamenti di scadenze, ricorrenze e abbonamenti rilevati, mese per mese; soglia minima = un mese di uscite medie degli ultimi dodici mesi, assente senza uscite; un mese è critico quando il saldo scende sotto la soglia dopo esserle stato sopra, e le cause sono le uscite fino a quel giorno; nessuna stima dove il calendario non ha scadenze",
  };
}

/** Stati rilevanti della cassa: in crescita, critica, critica più volte, senza scadenze, senza soglia. */
export const PrevisioneCassaInCrescita: Story = () => (
  <CashflowPreview data={cashflowReport(1560000, 165000, cashflowMonths(300000, 165000))} />
);

export const PrevisioneCassaCritica: Story = () => (
  <CashflowPreview
    data={cashflowReport(
      200000,
      165000,
      [
        ["Dicembre 2026", "2026-12-01", 300000, 120000],
        ["Gennaio 2027", "2027-01-01", 300000, 620000],
        ...cashflowMonths(300000, 165000).slice(2),
      ],
      [
        {
          month: "2027-01-01",
          date: "2027-01-05",
          causes: [["Rata mutuo", "2027-01-05", -450000]],
        },
      ],
    )}
  />
);

export const PrevisioneCassaCriticaMultipla: Story = () => (
  <CashflowPreview
    data={cashflowReport(
      500000,
      200000,
      [
        ["Dicembre 2026", "2026-12-01", 300000, 350000],
        ["Gennaio 2027", "2027-01-01", 300000, 400000],
        ["Febbraio 2027", "2027-02-01", 900000, 250000],
        ["Marzo 2027", "2027-03-01", 300000, 280000],
        ["Aprile 2027", "2027-04-01", 300000, 700000],
        ...cashflowMonths(300000, 200000).slice(5),
      ],
      [
        {
          month: "2027-01-01",
          date: "2027-01-08",
          causes: [
            ["Rata mutuo", "2027-01-05", -260000],
            ["Assicurazione auto", "2027-01-08", -140000],
          ],
        },
        {
          month: "2027-04-01",
          date: "2027-04-12",
          causes: [
            ["Rata mutuo", "2027-04-05", -260000],
            ["IMU", "2027-04-10", -320000],
            ["Condominio", "2027-04-12", -120000],
          ],
        },
      ],
    )}
  />
);

export const PrevisioneCassaSenzaScadenze: Story = () => (
  <CashflowPreview data={cashflowReport(1200000, 165000, [])} />
);

export const PrevisioneCassaSenzaSoglia: Story = () => (
  <CashflowPreview data={cashflowReport(800000, null, cashflowMonths(300000, 200000))} />
);

/** Osservazione con importo e motivazione, come la restituisce il motore. */
function insightItem(
  id: string,
  kind: string,
  title: string,
  detail: string,
  because: string,
  minor: number,
): InsightDto {
  return {
    id,
    kind,
    title,
    detail,
    because,
    amount: sumMoney(minor),
  };
}

/** Report coerente coi propri totali: conteggi e somme dai singoli articoli. */
function insightsReport(
  items: InsightDto[],
  silenced: string[] = [],
  missing: string | null = null,
): InsightsDto {
  const totalOf = (kind: string) =>
    items.filter((item) => item.kind === kind).reduce((sum, item) => sum + item.amount.minor, 0);
  const kinds = ["subscription", "anomaly", "concentration"]
    .map((kind) => ({
      kind,
      count: items.filter((item) => item.kind === kind).length,
      total: sumMoney(totalOf(kind)),
    }))
    .filter((row) => row.count > 0);
  return {
    from: "2026-11-01",
    to: "2026-11-30",
    label: "Novembre 2026",
    items,
    kinds,
    subscriptions_monthly: sumMoney(totalOf("subscription")),
    anomalies_total: sumMoney(totalOf("anomaly")),
    concentration_total: sumMoney(totalOf("concentration")),
    total_amount: sumMoney(items.reduce((sum, item) => sum + item.amount.minor, 0)),
    total: items.length,
    silenced,
    missing: items.length === 0 ? missing : null,
    rule: "osservazioni calcolate dal motore sui movimenti dei dodici mesi fino alla fine del periodo: abbonamento = stessa controparte, importo entro ±5 % e almeno tre occorrenze in tre mesi; anomalia = categoria sopra la media dei mesi precedenti più due deviazioni standard; concentrazione = posizione sopra la soglia scelta nelle impostazioni; ogni osservazione cita i dati che la sostiene e le silenziate restano fuori dal conteggio finché non le ripristini",
  };
}

const SUBSCRIPTION_ROW = insightItem(
  "sub:Palestra",
  "subscription",
  "Addebito ricorrente: Palestra",
  "4 addebiti tra 05/08/2026 e 05/11/2026, importo medio -30,00 €",
  "stessa controparte, importo entro ±5 %, almeno 3 occorrenze",
  -3000,
);

const STREAMING_ROW = insightItem(
  "sub:Streaming",
  "subscription",
  "Addebito ricorrente: Streaming",
  "12 addebiti tra 03/12/2025 e 03/11/2026, importo medio -12,99 €",
  "stessa controparte, importo entro ±5 %, almeno 3 occorrenze",
  -1299,
);

const FOOD_ANOMALY = insightItem(
  "anomaly:food",
  "anomaly",
  "Spesa sopra la norma: Alimentari",
  "-420,00 € nel periodo contro una media di -180,00 €",
  "valore oltre media + 2 deviazioni standard degli ultimi 12 mesi",
  -42000,
);

const TRAVEL_ANOMALY = insightItem(
  "anomaly:travel",
  "anomaly",
  "Spesa sopra la norma: Viaggi",
  "-650,00 € nel periodo contro una media di -120,00 €",
  "valore oltre media + 2 deviazioni standard degli ultimi 12 mesi",
  -65000,
);

const CONCENTRATION_ROW = insightItem(
  "conc:etf-world",
  "concentration",
  "Concentrazione: ETF World",
  "38,4 % del portafoglio",
  "peso della posizione sopra la soglia di concentrazione configurata",
  1840000,
);

/** Stati rilevanti delle osservazioni: abbonamenti, anomalie, concentrazione, silenziate, vuoto. */
export const InsightAbbonamenti: Story = () => (
  <InsightsPreview data={insightsReport([SUBSCRIPTION_ROW, STREAMING_ROW, FOOD_ANOMALY])} />
);

export const InsightAnomalie: Story = () => (
  <InsightsPreview data={insightsReport([FOOD_ANOMALY, TRAVEL_ANOMALY])} />
);

export const InsightConcentrazione: Story = () => (
  <InsightsPreview data={insightsReport([CONCENTRATION_ROW, SUBSCRIPTION_ROW])} />
);

export const InsightSilenziate: Story = () => (
  <InsightsPreview
    data={insightsReport([SUBSCRIPTION_ROW], ["sub:Vecchia palestra", "anomaly:food"])}
  />
);

export const InsightVuoto: Story = () => (
  <InsightsPreview
    data={insightsReport(
      [],
      [],
      "nessuna osservazione sui movimenti del periodo e dei dodici mesi precedenti",
    )}
  />
);

const ENVELOPES_RULE_US = "mancante = obiettivo − riservato, mai negativo; mesi che restano = giorni alla data diviso trenta; versamento necessario = mancante diviso i mesi, arrotondato per eccesso al centesimo, con l'intero mancante a data passata o con meno di un mese; in ritardo sotto il versamento necessario, scaduta a data passata con importi mancanti; nessuna resa finanziaria ipotizzata";

/** Busta coerente: mancante, avanzamento e testo del form dai propri importi. */
function envelopeItem(
  id: string,
  name: string,
  target: number,
  allocated: number,
  monthly: number,
  required: number,
  targetOn: string,
  monthsLeft: number,
  status: string,
): EnvelopeDto {
  const gap = Math.max(0, target - allocated);
  const ratio = target === 0 ? 0 : Math.min(1, allocated / target);
  return {
    id,
    name,
    target: sumMoney(target),
    allocated: sumMoney(allocated),
    gap: sumMoney(gap),
    monthly: sumMoney(monthly),
    required: sumMoney(required),
    target_input: (target / 100).toFixed(2).replace(".", ","),
    allocated_input: (allocated / 100).toFixed(2).replace(".", ","),
    monthly_input: (monthly / 100).toFixed(2).replace(".", ","),
    target_on: targetOn.split("-").reverse().join("/"),
    target_on_input: targetOn,
    months_left: monthsLeft,
    progress: ratio,
    progress_label: `${(ratio * 100).toFixed(1).replace(".", ",")}%`,
    status,
    status_label:
      status === "reached"
        ? "Raggiunto"
        : status === "on_track"
          ? "In linea"
          : status === "behind"
            ? "In ritardo"
            : "Scaduta",
  };
}

/** Report coerente coi propri articoli: totali, copertura e scoperte. */
function envelopesReport(items: EnvelopeDto[], missing: string | null = null): EnvelopesDto {
  const totalOf = (pick: (item: EnvelopeDto) => number) =>
    items.reduce((sum, item) => sum + pick(item), 0);
  const targetTotal = totalOf((item) => item.target.minor);
  const allocatedTotal = totalOf((item) => item.allocated.minor);
  const coverage = targetTotal === 0 ? 0 : Math.min(1, allocatedTotal / targetTotal);
  return {
    as_of: "2026-12-03",
    items,
    target_total: sumMoney(targetTotal),
    allocated_total: sumMoney(allocatedTotal),
    gap_total: sumMoney(totalOf((item) => item.gap.minor)),
    monthly_total: sumMoney(totalOf((item) => item.monthly.minor)),
    required_total: sumMoney(totalOf((item) => item.required.minor)),
    coverage,
    coverage_label: `${(coverage * 100).toFixed(1).replace(".", ",")}%`,
    uncovered: items.filter(
      (item) => item.status === "behind" || item.status === "overdue",
    ).length,
    missing: items.length === 0 ? missing : null,
    rule: ENVELOPES_RULE_US,
  };
}

const JAPAN_ENVELOPE = envelopeItem(
  "goal:japan",
  "Viaggio in Giappone",
  450000,
  180000,
  25000,
  22500,
  "2027-12-03",
  12,
  "on_track",
);

const EMERGENCY_ENVELOPE = envelopeItem(
  "goal:emergency",
  "Fondo di emergenza",
  600000,
  100000,
  20000,
  83334,
  "2027-06-01",
  6,
  "behind",
);

const TAX_ENVELOPE = envelopeItem(
  "goal:tax",
  "Tasse 2026",
  300000,
  300000,
  0,
  0,
  "2027-06-30",
  6,
  "reached",
);

const CAR_ENVELOPE = envelopeItem(
  "goal:car",
  "Manutenzione auto",
  120000,
  40000,
  5000,
  80000,
  "2026-11-01",
  0,
  "overdue",
);

/** Stati delle buste: in corso, in ritardo, raggiunta, scaduta, vuoto. */
export const SalvadanaiInCorso: Story = () => (
  <EnvelopesPreview data={envelopesReport([JAPAN_ENVELOPE, TAX_ENVELOPE])} draft={EMPTY_DRAFT} />
);

export const SalvadanaiInRitardo: Story = () => (
  <EnvelopesPreview
    data={envelopesReport([EMERGENCY_ENVELOPE, JAPAN_ENVELOPE])}
    draft={EMPTY_DRAFT}
  />
);

export const SalvadanaiRaggiunto: Story = () => (
  <EnvelopesPreview data={envelopesReport([TAX_ENVELOPE])} draft={EMPTY_DRAFT} />
);

export const SalvadanaiScaduto: Story = () => (
  <EnvelopesPreview
    data={envelopesReport([CAR_ENVELOPE, EMERGENCY_ENVELOPE])}
    draft={EMPTY_DRAFT}
  />
);

export const SalvadanaiVuoto: Story = () => (
  <EnvelopesPreview
    data={envelopesReport(
      [],
      "nessuna busta: un obiettivo di spesa si apre con nome, importo, data e versamento mensile",
    )}
    draft={EMPTY_DRAFT}
  />
);

const QUADRO = demo.periods.find((entry) => entry.overview.statement.total_income.minor > 0)!
  .overview;

/** Quadro derivato da quello reale: cambia solo ciò che lo stato deve mostrare. */
function quadro(overrides: Partial<OverviewDto>): OverviewDto {
  return { ...QUADRO, ...overrides };
}

const QUADRO_NOTE = "misura del periodo scritta dal motore per la storia";

const QUADRO_EMPTY: OverviewDto = quadro({
  empty: true,
  annotations: [],
  statement: {
    income: [],
    expenses: [],
    total_income: sumMoney(0),
    total_expenses: sumMoney(0),
    net: sumMoney(0),
    savings_rate: "0,0%",
  },
  sankey: {
    ...QUADRO.sankey,
    nodes: [],
    links: [],
    total_income: sumMoney(0),
    total_expenses: sumMoney(0),
    savings: sumMoney(0),
    deficit: sumMoney(0),
  },
  upcoming: [],
  budgets: [],
  insights: [],
  year: {
    ...QUADRO.year,
    start_value: sumMoney(0),
    end_value: sumMoney(0),
    net_flows: sumMoney(0),
    return_rate: null,
    benchmark_name: null,
    benchmark_return: null,
    difference: null,
    note: QUADRO_NOTE,
  },
});

/** Periodo in disavanzo: uscite sopra le entrate e patrimonio in calo. */
const QUADRO_DEFICIT: OverviewDto = quadro({
  statement: {
    income: QUADRO.statement.income,
    expenses: QUADRO.statement.expenses,
    total_income: sumMoney(300000),
    total_expenses: sumMoney(340000),
    net: sumMoney(-40000),
    savings_rate: "-13,3%",
  },
  annotations: [
    {
      kind: "top_expense",
      title: "Voce più pesante",
      text: "Casa: 1.100,00 € (32,4% delle uscite)",
    },
    {
      kind: "expense_share",
      title: "Uscite sulle entrate",
      text: "3.400,00 € su 3.000,00 € (113,3% delle entrate)",
    },
    {
      kind: "net_worth_change",
      title: "Patrimonio netto",
      text: "Da 49.950,00 € a 49.550,00 €: -400,00 € nel periodo",
    },
  ],
  upcoming: [],
  budgets: [],
});

/** Anno con benchmark e scostamento negativo: l'unico caso in cui il colore conta. */
const QUADRO_BENCHMARK: OverviewDto = quadro({
  year: {
    ...QUADRO.year,
    return_rate: "7,4%",
    benchmark_name: "MSCI World (demo)",
    benchmark_return: "9,1%",
    difference: "-1,7%",
    note: QUADRO_NOTE,
  },
});

/**
 * Stati del quadro dentro la shell vera: lo stato cambia solo i dati del
 * periodo che la shell apre da sola, così testata, navigazione e piè di pagina
 * restano quelli di produzione.
 */
function quadroStory(overview: OverviewDto): Story {
  return function QuadroStateStory() {
    const params = new URLSearchParams(window.location.search);
    const theme: Theme = params.get("theme") === "dark" ? "dark" : "light";
    const density = params.get("density") === "compact" ? "compact" : "comfortable";
    const latest = demo.periods.findIndex((entry) => entry.ledger.length > 0);
    const index = latest > 0 ? latest : 0;
    const bundle = {
      ...demo,
      periods: demo.periods.map((entry, position) =>
        position === index ? { ...entry, overview } : entry,
      ),
    };
    return (
      <App
        initialUnlocked
        initialScreen="overview"
        initialTheme={theme}
        initialDensity={density}
        initialBundle={bundle}
      />
    );
  };
}

export const QuadroVuoto = quadroStory(QUADRO_EMPTY);
export const QuadroDisavanzo = quadroStory(QUADRO_DEFICIT);
export const QuadroBenchmark = quadroStory(QUADRO_BENCHMARK);

export const Registro100k: Story = function Registro100kStory() {
  const [bundle] = useState(stressBundle);
  const params = new URLSearchParams(window.location.search);
  const theme: Theme = params.get("theme") === "dark" ? "dark" : "light";
  const density = params.get("density") === "compact" ? "compact" : "comfortable";
  return (
    <App
      initialUnlocked
      initialScreen="ledger"
      initialTheme={theme}
      initialDensity={density}
      initialBundle={bundle}
    />
  );
};

const AGENDA_RULE =
  "agenda = scadenze e ricorrenze entro trenta giorni (le scadute restano in cima), conti con movimenti non riconciliati, import in bozza, posizioni e cambi più vecchi di trenta giorni; le sezioni senza nulla da fare e il calendario fiscale assente sono dichiarati; nessun valore è calcolato nell'interfaccia";
const AGENDA_FISCAL =
  "Il calendario fiscale non è ancora nel motore (M3-11): nessuna azione fiscale da mostrare.";
const AGENDA_EMPTY_NOTES = [
  "Nessuna scadenza o ricorrenza nei prossimi trenta giorni.",
  "Nessun conto con movimenti da riconciliare.",
  "Nessun import in sospeso.",
  "Nessun prezzo o cambio più vecchio di 30 giorni.",
];

function euros(minor: number, text: string): MoneyDto {
  return { minor, currency: "EUR", text };
}

const AGENDA_EMPTY: AgendaDto = {
  as_of: "2026-12-03",
  horizon_days: 30,
  stale_after_days: 30,
  counts: { due: 0, overdue: 0, due_soon: 0, due_later: 0, accounts: 0, imports: 0, stale: 0 },
  due: [],
  accounts: [],
  imports: [],
  stale: [],
  fiscal: { available: false, note: AGENDA_FISCAL },
  missing: AGENDA_EMPTY_NOTES,
  rule: AGENDA_RULE,
};

const AGENDA_WITH_DUE: AgendaDto = {
  as_of: "2026-12-03",
  horizon_days: 30,
  stale_after_days: 30,
  counts: { due: 3, overdue: 1, due_soon: 1, due_later: 1, accounts: 1, imports: 1, stale: 1 },
  due: [
    {
      id: "due-affitto",
      name: "Affitto novembre",
      date: "2026-11-30",
      amount: euros(-78000, "−780,00 €"),
      days: -3,
      kind: "other",
      kind_label: "altro",
      cadence: "mensile",
      cadence_label: "mensile",
      state: "overdue",
      state_label: "scaduta",
      category: "Casa",
      source: "schedule",
    },
    {
      id: "due-luce",
      name: "Bolletta luce",
      date: "2026-12-07",
      amount: euros(-6450, "−64,50 €"),
      days: 4,
      kind: "subscription",
      kind_label: "abbonamento",
      cadence: "mensile",
      cadence_label: "mensile",
      state: "due",
      state_label: "imminente",
      category: "Casa",
      source: "detected",
    },
    {
      id: "due-auto",
      name: "Assicurazione auto",
      date: "2026-12-21",
      amount: euros(-54000, "−540,00 €"),
      days: 18,
      kind: "other",
      kind_label: "altro",
      cadence: "annuale",
      cadence_label: "annuale",
      state: "future",
      state_label: "futura",
      category: "Trasporti",
      source: "schedule",
    },
  ],
  accounts: [
    { id: "conto-corrente", name: "Conto corrente", unreconciled: 4, last: "2026-12-02" },
  ],
  imports: [
    {
      id: "batch-novembre",
      source: "estratto-novembre.csv",
      rows: 42,
      imported_on: "2026-12-02T09:15:00Z",
    },
  ],
  stale: [
    { kind: "price", label: "ETF World", date: "2026-10-01", days: 63 },
  ],
  fiscal: { available: false, note: AGENDA_FISCAL },
  missing: [],
  rule: AGENDA_RULE,
};

const AGENDA_STALE: AgendaDto = {
  as_of: "2026-12-03",
  horizon_days: 30,
  stale_after_days: 30,
  counts: { due: 0, overdue: 0, due_soon: 0, due_later: 0, accounts: 1, imports: 1, stale: 2 },
  due: [],
  accounts: [
    { id: "conto-deposito", name: "Conto deposito", unreconciled: 2, last: "2026-11-28" },
  ],
  imports: [
    { id: "batch-vecchio", source: "movimenti-q3.ofx", rows: 118, imported_on: "2026-11-20T18:40:00Z" },
  ],
  stale: [
    { kind: "price", label: "BTP 2037", date: "2026-09-12", days: 82 },
    { kind: "fx", label: "USD/EUR", date: "2026-10-20", days: 44 },
  ],
  fiscal: { available: false, note: AGENDA_FISCAL },
  missing: ["Nessuna scadenza o ricorrenza nei prossimi trenta giorni."],
  rule: AGENDA_RULE,
};

export const AgendaVuota = () => <AgendaPreview data={AGENDA_EMPTY} />;
export const AgendaScaduta = () => <AgendaPreview data={AGENDA_WITH_DUE} />;
export const AgendaDatiVecchi = () => <AgendaPreview data={AGENDA_STALE} />;

const PORTOFOLIO_RULE =
  "Valore al prezzo più recente alla data, costo al PMC del conto quando presente e al costo dei lotti altrimenti; il realizzato è ricavo meno costo dei lotti scaricati, al lordo di imposte e commissioni, e comprende le posizioni chiuse. I pesi sono sul valore filtrato, il registro si ferma a cento righe. Nessun valore è calcolato nell'interfaccia.";

const PORTOFOLIO_ACCOUNTS = [
  { id: "conto-titoli", label: "Conto titoli" },
  { id: "conto-risparmio", label: "Conto risparmio" },
];

const PORTOFOLIO_KINDS = [
  { id: "etf", label: "ETF" },
  { id: "bond", label: "Obbligazioni" },
];

const PORTOFOLIO_LINES: PortfolioRegisterDto["lines"] = [
  {
    security_id: "vwce",
    name: "Vanguard FTSE All-World",
    kind: "etf",
    kind_label: "ETF",
    currency: "EUR",
    accounts: [{ id: "conto-titoli", name: "Conto titoli", quantity: "120" }],
    quantity: "120",
    average_cost: "95.40",
    price: "112.80",
    cost: sumMoney(1_144_800),
    market_value: sumMoney(1_353_600),
    unrealized_gain: sumMoney(208_800),
    realized_gain: sumMoney(12_000),
    weight: "0.5613",
    priced: true,
    price_on: "2026-11-28",
  },
  {
    security_id: "btp-2037",
    name: "BTP 4,00% 2037",
    kind: "bond",
    kind_label: "Obbligazioni",
    currency: "EUR",
    accounts: [{ id: "conto-risparmio", name: "Conto risparmio", quantity: "45" }],
    quantity: "45",
    average_cost: "101.20",
    price: "98.60",
    cost: sumMoney(455_400),
    market_value: sumMoney(443_700),
    unrealized_gain: sumMoney(-11_700),
    realized_gain: sumMoney(0),
    weight: "0.1840",
    priced: true,
    price_on: "2026-11-27",
  },
  {
    security_id: "fondo-obbligazionario",
    name: "Fondo obbligazionario breve termine",
    kind: "bond",
    kind_label: "Obbligazioni",
    currency: "EUR",
    accounts: [
      { id: "conto-titoli", name: "Conto titoli", quantity: "300" },
      { id: "conto-risparmio", name: "Conto risparmio", quantity: "120" },
    ],
    quantity: "420",
    average_cost: "100.00",
    price: "100.00",
    cost: sumMoney(420_000),
    market_value: sumMoney(420_000),
    unrealized_gain: sumMoney(0),
    realized_gain: sumMoney(-3_500),
    weight: "0.1742",
    priced: false,
    price_on: null,
  },
];

const PORTOFOLIO_FULL: PortfolioRegisterDto = {
  as_of: "2026-11-30",
  base: "EUR",
  lines: PORTOFOLIO_LINES,
  accounts: PORTOFOLIO_ACCOUNTS,
  kinds: PORTOFOLIO_KINDS,
  currencies: [{ id: "EUR", label: "EUR" }],
  total_value: sumMoney(2_217_300),
  total_cost: sumMoney(2_020_200),
  unrealized_gain: sumMoney(197_100),
  realized_gain: sumMoney(8_500),
  matching: 3,
  limit: 100,
  truncated: false,
  empty: null,
  rule: PORTOFOLIO_RULE,
};

const PORTOFOLIO_EMPTY: PortfolioRegisterDto = {
  ...PORTOFOLIO_FULL,
  lines: [],
  accounts: [],
  kinds: [],
  currencies: [],
  total_value: sumMoney(0),
  total_cost: sumMoney(0),
  unrealized_gain: sumMoney(0),
  realized_gain: sumMoney(0),
  matching: 0,
  empty: "Nessuna posizione registrata: il registro è vuoto.",
};

const PORTOFOLIO_LIMIT: PortfolioRegisterDto = {
  ...PORTOFOLIO_FULL,
  matching: 137,
  truncated: true,
  empty: null,
};

const PORTOFOLIO_FILTERED: PortfolioRegisterDto = {
  ...PORTOFOLIO_FULL,
  lines: [],
  matching: 0,
  empty: "Nessuna posizione corrisponde ai filtri scelti.",
};

export const PortafoglioPieno = () => <PortfolioRegisterPreview data={PORTOFOLIO_FULL} />;
export const PortafoglioVuoto = () => <PortfolioRegisterPreview data={PORTOFOLIO_EMPTY} />;
export const PortafoglioLimite = () => <PortfolioRegisterPreview data={PORTOFOLIO_LIMIT} />;
export const PortafoglioFiltri = () => <PortfolioRegisterPreview data={PORTOFOLIO_FILTERED} />;

const SECURITY_CARD_RULE_TEXT =
  "Valore all'ultimo prezzo disponibile alla data, costo al PMC del conto quando presente e al costo dei lotti altrimenti. Il realizzato è per lotto (ricavo meno costo dei lotti scaricati), al lordo di imposte e commissioni: è la stessa definizione dichiarata nel registro del portafoglio. I contributi sommano latente, realizzato e proventi incassati: non sono un rendimento di periodo. Nessun valore è calcolato nell'interfaccia.";

const SECURITY_OPTIONS = [
  { id: "etf-vwce", label: "Vanguard FTSE All-World" },
  { id: "btp-2037", label: "BTP 4,00% 2037" },
];

const SECURITY_CARD_FULL: SecurityCardDto = {
  as_of: "2026-11-30",
  base: "EUR",
  security: {
    id: "etf-vwce",
    name: "Vanguard FTSE All-World",
    kind: "etf",
    kind_label: "ETF",
    ticker: "VWCE",
    isin: "IE00BK5BQT80",
    currency: "EUR",
    ter: "0.0022",
  },
  position: {
    quantity: "120",
    average_cost: "95.40",
    price: "112.80",
    price_on: "2026-11-28",
    priced: true,
    cost: sumMoney(1_144_800),
    market_value: sumMoney(1_353_600),
    unrealized_gain: sumMoney(208_800),
    weight: "0.5613",
  },
  contributions: {
    unrealized_gain: sumMoney(208_800),
    realized_gain: sumMoney(12_000),
    income: sumMoney(3_450),
    total: sumMoney(224_250),
  },
  lots: [
    {
      id: "lotto-2024",
      account: "Conto titoli",
      acquired_on: "2024-03-12",
      quantity_open: "120",
      quantity_disposed: "0",
      unit_cost: "95.40",
      cost_currency: "EUR",
      cost: sumMoney(1_144_800),
      market_value: sumMoney(1_353_600),
      unrealized_gain: sumMoney(208_800),
      realized_gain: sumMoney(0),
      status: "open",
    },
    {
      id: "lotto-2022",
      account: "Conto risparmio",
      acquired_on: "2022-06-01",
      quantity_open: "0",
      quantity_disposed: "40",
      unit_cost: "88.00",
      cost_currency: "EUR",
      cost: sumMoney(0),
      market_value: sumMoney(0),
      unrealized_gain: sumMoney(0),
      realized_gain: sumMoney(8_200),
      status: "closed",
    },
  ],
  movements: [
    {
      on: "2026-06-20",
      kind: "dividend",
      quantity: null,
      unit_price: null,
      amount: sumMoney(1_725),
      memo: "Dividendo trimestrale",
    },
    {
      on: "2026-02-01",
      kind: "sell",
      quantity: "40",
      unit_price: null,
      amount: sumMoney(448_000),
      memo: "",
    },
    {
      on: "2024-03-12",
      kind: "buy",
      quantity: "120",
      unit_price: "95.40",
      amount: sumMoney(1_144_800),
      memo: "",
    },
    {
      on: "2022-06-01",
      kind: "buy",
      quantity: "40",
      unit_price: "88.00",
      amount: sumMoney(352_000),
      memo: "",
    },
  ],
  prices: [
    { on: "2026-11-28", value: "112.80" },
    { on: "2026-10-31", value: "110.40" },
    { on: "2026-09-30", value: "108.15" },
  ],
  securities: SECURITY_OPTIONS,
  rule: SECURITY_CARD_RULE_TEXT,
  missing: [],
};

const SECURITY_CARD_CLOSED: SecurityCardDto = {
  ...SECURITY_CARD_FULL,
  position: {
    ...SECURITY_CARD_FULL.position,
    quantity: "0",
    priced: true,
    cost: sumMoney(0),
    market_value: sumMoney(0),
    unrealized_gain: sumMoney(0),
    weight: "0",
  },
  contributions: {
    unrealized_gain: sumMoney(0),
    realized_gain: sumMoney(20_200),
    income: sumMoney(3_450),
    total: sumMoney(23_650),
  },
  lots: [
    {
      ...SECURITY_CARD_FULL.lots[1]!,
      quantity_open: "0",
    },
  ],
  missing: ["Nessuna quota aperta alla data."],
};

const SECURITY_CARD_EMPTY: SecurityCardDto = {
  ...SECURITY_CARD_FULL,
  security: {
    id: "strumento-nuovo",
    name: "Strumento nuovo",
    kind: "etf",
    kind_label: "ETF",
    ticker: null,
    isin: null,
    currency: "EUR",
    ter: null,
  },
  position: {
    quantity: "0",
    average_cost: "0",
    price: "0",
    price_on: null,
    priced: false,
    cost: sumMoney(0),
    market_value: sumMoney(0),
    unrealized_gain: sumMoney(0),
    weight: "0",
  },
  contributions: {
    unrealized_gain: sumMoney(0),
    realized_gain: sumMoney(0),
    income: sumMoney(0),
    total: sumMoney(0),
  },
  lots: [],
  movements: [],
  prices: [],
  missing: [
    "Nessun lotto registrato per questo strumento.",
    "Nessuna quota aperta alla data.",
    "Nessun prezzo registrato: nessuna valorizzazione di mercato.",
    "Nessun dividendo o cedola registrato.",
    "Nessun movimento registrato.",
  ],
};

export const SchedaStrumentoPiena = () => (
  <SecurityCardPreview data={SECURITY_CARD_FULL} />
);
export const SchedaStrumentoChiusa = () => (
  <SecurityCardPreview data={SECURITY_CARD_CLOSED} />
);
export const SchedaStrumentoVuota = () => (
  <SecurityCardPreview data={SECURITY_CARD_EMPTY} />
);

const OPERATIONS_RULE =
  "Operazioni del periodo ricostruite dai dati dello strumento: acquisti dai lotti, vendite dagli scarichi, dividendi e cedole dai proventi registrati, split e trasferimenti dagli eventi dei lotti. Gli importi sono convertiti nella valuta base al giorno dell'operazione; il prezzo unitario resta nella valuta dello strumento. Le commissioni note sono quelle registrate sui lotti di acquisto; le vendite non le portano con sé e le commissioni inserite come operazione a sé non sono attribuite a uno strumento. Nessun valore è calcolato nell'interfaccia.";

const OPERATIONS_OPTIONS = [
  { id: "buy", label: "Acquisti" },
  { id: "sell", label: "Vendite" },
  { id: "dividend", label: "Dividendi" },
  { id: "coupon", label: "Cedole" },
];

const OPERATIONS_ROWS: SecurityOperationsDto["rows"] = [
  {
    id: "op-1",
    on: "2026-11-18",
    kind: "dividend",
    kind_label: "Dividendo",
    security_id: "etf-vwce",
    security_name: "Vanguard FTSE All-World",
    security_currency: "EUR",
    account: "Conto titoli",
    quantity: null,
    unit_price: null,
    ratio: null,
    amount: sumMoney(1_725),
    fees: null,
    memo: "Dividendo trimestrale",
    entry_id: null,
  },
  {
    id: "op-2",
    on: "2026-11-12",
    kind: "sell",
    kind_label: "Vendita",
    security_id: "btp-2037",
    security_name: "BTP 4,00% 2037",
    security_currency: "EUR",
    account: "Conto risparmio",
    quantity: "20",
    unit_price: null,
    ratio: null,
    amount: sumMoney(197_200),
    fees: null,
    memo: "",
    entry_id: null,
  },
  {
    id: "op-3",
    on: "2026-11-05",
    kind: "buy",
    kind_label: "Acquisto",
    security_id: "etf-vwce",
    security_name: "Vanguard FTSE All-World",
    security_currency: "EUR",
    account: "Conto titoli",
    quantity: "10",
    unit_price: "112.40",
    ratio: null,
    amount: sumMoney(112_400),
    fees: sumMoney(950),
    memo: "",
    entry_id: null,
  },
  {
    id: "op-4",
    on: "2026-11-03",
    kind: "split",
    kind_label: "Split",
    security_id: "etf-vwce",
    security_name: "Vanguard FTSE All-World",
    security_currency: "EUR",
    account: "Conto titoli",
    quantity: null,
    unit_price: null,
    ratio: "2",
    amount: sumMoney(0),
    fees: null,
    memo: "",
    entry_id: null,
  },
];

const OPERATIONS_FULL: SecurityOperationsDto = {
  from: "2026-11-01",
  to: "2026-11-30",
  base: "EUR",
  rows: OPERATIONS_ROWS,
  kinds: OPERATIONS_OPTIONS,
  accounts: [
    { id: "conto-titoli", label: "Conto titoli" },
    { id: "conto-risparmio", label: "Conto risparmio" },
  ],
  securities: [
    { id: "etf-vwce", label: "Vanguard FTSE All-World" },
    { id: "btp-2037", label: "BTP 4,00% 2037" },
  ],
  range: "last12",
  ranges: [
    { id: "year", from: "2026-01-01", to: "2026-11-30" },
    { id: "last12", from: "2025-12-01", to: "2026-11-30" },
    { id: "previous", from: "2025-01-01", to: "2025-12-31" },
  ],
  matching: 4,
  limit: 200,
  truncated: false,
  purchase_total: sumMoney(112_400),
  sale_total: sumMoney(197_200),
  income_total: sumMoney(1_725),
  fees_total: sumMoney(950),
  empty: null,
  rule: OPERATIONS_RULE,
  missing: [
    "Le commissioni delle vendite non sono registrate nello scarico: la colonna resta vuota per quelle righe.",
    "Le commissioni inserite come operazione a sé non hanno uno strumento e non compaiono in questo registro.",
  ],
};

const OPERATIONS_EMPTY: SecurityOperationsDto = {
  ...OPERATIONS_FULL,
  rows: [],
  matching: 0,
  empty: "Nessuna operazione registrata nel periodo.",
  missing: [],
};

const OPERATIONS_FILTERED: SecurityOperationsDto = {
  ...OPERATIONS_FULL,
  rows: [],
  matching: 0,
  empty: "Nessuna operazione corrisponde ai filtri scelti.",
  missing: [],
};

const OPERATIONS_LIMIT: SecurityOperationsDto = {
  ...OPERATIONS_FULL,
  matching: 245,
  truncated: true,
};

export const OperazioniVuote = () => (
  <OperationsPreview data={OPERATIONS_EMPTY} />
);
export const OperazioniFiltri = () => (
  <OperationsPreview data={OPERATIONS_FILTERED} />
);
export const OperazioniLimite = () => (
  <OperationsPreview data={OPERATIONS_LIMIT} />
);

const LOTS_RULE =
  "Lotti ricostruiti dai dati dello strumento: quantità aperta e scaricata alla data, costo unitario rettificato dagli split, costo e valore convertiti nella valuta base alla data di valutazione, realizzato (ricavo meno costo del lotto scaricato) convertito al giorno dello scarico, al lordo di imposte e commissioni. Senza prezzo il lotto aperto è valutato al costo. Il metodo è quello registrato sugli scarichi del lotto: FIFO, LIFO, costo medio o lotto specifico; per i lotti aperti non c'è ancora un metodo e la scelta del metodo fiscale dipende dalle regole dell'anno, non da questa pagina. I totali sommano tutti i lotti che corrispondono ai filtri, anche oltre le righe mostrate. Nessun valore è calcolato nell'interfaccia.";

const LOTS_FULL: LotsRegisterDto = {
  as_of: "2026-11-30",
  base: "EUR",
  rows: [
    {
      id: "lot-etf-2",
      security_id: "etf-vwce",
      security_name: "ETF globale azionario",
      account: "Conto titoli",
      acquired_on: "2026-03-01",
      quantity_open: "60",
      quantity_disposed: "0",
      unit_cost: "91.2",
      cost_currency: "EUR",
      cost: sumMoney(547_200),
      market_value: sumMoney(560_700),
      unrealized_gain: sumMoney(13_500),
      realized_gain: sumMoney(0),
      method: "",
      method_label: "",
      status: "open",
      priced: true,
    },
    {
      id: "lot-bond-1",
      security_id: "btp-2037",
      security_name: "Obbligazione governativa",
      account: "Conto titoli",
      acquired_on: "2025-06-01",
      quantity_open: "100",
      quantity_disposed: "0",
      unit_cost: "98.1",
      cost_currency: "EUR",
      cost: sumMoney(981_000),
      market_value: sumMoney(985_500),
      unrealized_gain: sumMoney(4_500),
      realized_gain: sumMoney(0),
      method: "",
      method_label: "",
      status: "open",
      priced: true,
    },
    {
      id: "lot-etf-1",
      security_id: "etf-vwce",
      security_name: "ETF globale azionario",
      account: "Conto titoli",
      acquired_on: "2025-03-01",
      quantity_open: "120",
      quantity_disposed: "0",
      unit_cost: "78.5",
      cost_currency: "EUR",
      cost: sumMoney(942_000),
      market_value: sumMoney(1_121_400),
      unrealized_gain: sumMoney(179_400),
      realized_gain: sumMoney(0),
      method: "",
      method_label: "",
      status: "open",
      priced: true,
    },
    {
      id: "lot-sold-1",
      security_id: "azione-europea",
      security_name: "Azione europea",
      account: "Conto titoli",
      acquired_on: "2025-02-01",
      quantity_open: "0",
      quantity_disposed: "10",
      unit_cost: "50",
      cost_currency: "EUR",
      cost: sumMoney(0),
      market_value: sumMoney(0),
      unrealized_gain: sumMoney(0),
      realized_gain: sumMoney(10_000),
      method: "fifo",
      method_label: "FIFO",
      status: "closed",
      priced: true,
    },
  ],
  accounts: [{ id: "conto-titoli", label: "Conto titoli" }],
  securities: [
    { id: "etf-vwce", label: "ETF globale azionario" },
    { id: "btp-2037", label: "Obbligazione governativa" },
    { id: "azione-europea", label: "Azione europea" },
  ],
  matching: 4,
  limit: 500,
  truncated: false,
  open_count: 3,
  closed_count: 1,
  open_cost: sumMoney(2_470_200),
  open_value: sumMoney(2_667_600),
  unrealized_gain: sumMoney(197_400),
  realized_gain: sumMoney(10_000),
  empty: null,
  rule: LOTS_RULE,
  missing: [],
};

const LOTS_EMPTY: LotsRegisterDto = {
  ...LOTS_FULL,
  rows: [],
  matching: 0,
  open_count: 0,
  closed_count: 0,
  open_cost: sumMoney(0),
  open_value: sumMoney(0),
  unrealized_gain: sumMoney(0),
  realized_gain: sumMoney(0),
  empty: "Nessun lotto registrato nell'archivio.",
  missing: [],
};

const LOTS_FILTERED: LotsRegisterDto = {
  ...LOTS_EMPTY,
  empty: "Nessun lotto corrisponde ai filtri scelti.",
};

export const LottiVuoti = () => <LotsPreview data={LOTS_EMPTY} />;
export const LottiFiltri = () => <LotsPreview data={LOTS_FILTERED} />;

const PERFORMANCE_MONEY = (minor: number, text: string): MoneyDto => ({
  minor,
  currency: "EUR",
  text,
});

/** Report con indice importato: mostra il confronto e i mesi. */
const PERFORMANCE_INDEX: PerformanceReportDto = {
  from: "2026-09-01",
  to: "2026-11-30",
  base: "EUR",
  start_value: PERFORMANCE_MONEY(2400000, "24.000,00 €"),
  end_value: PERFORMANCE_MONEY(2667600, "26.676,00 €"),
  net_flows: PERFORMANCE_MONEY(180000, "1.800,00 €"),
  income: PERFORMANCE_MONEY(8000, "80,00 €"),
  fees: PERFORMANCE_MONEY(400, "4,00 €"),
  twr: "0.0532",
  twr_annualized: "0.2249",
  mwr: "0.0481",
  mwr_period: "0.0121",
  net_return: "0.0465",
  net_return_period: "0.0117",
  inflation: "0.0120",
  real_return: "0.0340",
  cost_impact: "0.0017",
  attribution: {
    starting_value: PERFORMANCE_MONEY(2400000, "24.000,00 €"),
    ending_value: PERFORMANCE_MONEY(2667600, "26.676,00 €"),
    net_flows: PERFORMANCE_MONEY(180000, "1.800,00 €"),
    price_effect: PERFORMANCE_MONEY(80000, "800,00 €"),
    income: PERFORMANCE_MONEY(8000, "80,00 €"),
    fx_effect: PERFORMANCE_MONEY(0, "0,00 €"),
    costs: PERFORMANCE_MONEY(400, "4,00 €"),
    taxes: PERFORMANCE_MONEY(0, "0,00 €"),
    residual: PERFORMANCE_MONEY(0, "0,00 €"),
  },
  benchmark: {
    name: "Indice globale demo",
    benchmark_return: "0.0342",
    difference: "0.0190",
    partial: false,
  },
  periods: [
    {
      start: "2026-10-01",
      end: "2026-10-31",
      twr: "0.0215",
      benchmark_return: "0.0150",
      difference: "0.0065",
    },
    {
      start: "2026-11-01",
      end: "2026-11-30",
      twr: "0.0180",
      benchmark_return: "0.0120",
      difference: "0.0060",
    },
  ],
  rule: "Rendimenti calcolati dal motore su movimenti e prezzi dell'archivio; attribuzione con l'identità di DOMAIN.md §6.",
  missing: ["Imposte e ritenute non calcolate: l'attribuzione le mostra a zero."],
};

/** Archivio senza indice importato: il confronto è dichiarato assente. */
const PERFORMANCE_EMPTY: PerformanceReportDto = {
  from: "2026-09-01",
  to: "2026-11-30",
  base: "EUR",
  start_value: PERFORMANCE_MONEY(0, "0,00 €"),
  end_value: PERFORMANCE_MONEY(0, "0,00 €"),
  net_flows: PERFORMANCE_MONEY(0, "0,00 €"),
  income: PERFORMANCE_MONEY(0, "0,00 €"),
  fees: PERFORMANCE_MONEY(0, "0,00 €"),
  twr: null,
  twr_annualized: null,
  mwr: null,
  mwr_period: null,
  net_return: null,
  net_return_period: null,
  inflation: null,
  real_return: null,
  cost_impact: null,
  attribution: {
    starting_value: PERFORMANCE_MONEY(0, "0,00 €"),
    ending_value: PERFORMANCE_MONEY(0, "0,00 €"),
    net_flows: PERFORMANCE_MONEY(0, "0,00 €"),
    price_effect: PERFORMANCE_MONEY(0, "0,00 €"),
    income: PERFORMANCE_MONEY(0, "0,00 €"),
    fx_effect: PERFORMANCE_MONEY(0, "0,00 €"),
    costs: PERFORMANCE_MONEY(0, "0,00 €"),
    taxes: PERFORMANCE_MONEY(0, "0,00 €"),
    residual: PERFORMANCE_MONEY(0, "0,00 €"),
  },
  benchmark: null,
  periods: [],
  rule: "Rendimenti calcolati dal motore su movimenti e prezzi dell'archivio; attribuzione con l'identità di DOMAIN.md §6.",
  missing: [
    "Nessun indice importato: il confronto con il mercato non è calcolato.",
    "Capitale iniziale nullo: TWR e XIRR non calcolabili per il periodo.",
    "Imposte e ritenute non calcolate: l'attribuzione le mostra a zero.",
  ],
};

export const PerformanceIndice = () => <PerformancePreview data={PERFORMANCE_INDEX} />;
export const PerformanceVuota = () => <PerformancePreview data={PERFORMANCE_EMPTY} />;

/** Regola del 2026 non verificata: il motore espone le basi e nessuna imposta. */
const ANNUAL_TAX_UNVERIFIED: AnnualTaxDto = {
  year: 2026,
  as_of: "30/11/2026",
  base: "EUR",
  realized_gains: PERFORMANCE_MONEY(184520, "1.845,20 €"),
  realized_losses: PERFORMANCE_MONEY(32000, "320,00 €"),
  net_realized: PERFORMANCE_MONEY(152520, "1.525,20 €"),
  income: PERFORMANCE_MONEY(12750, "127,50 €"),
  financial_assets: PERFORMANCE_MONEY(2667600, "26.676,00 €"),
  foreign_financial_assets: PERFORMANCE_MONEY(0, "0,00 €"),
  capital_gains_tax: null,
  stamp_duty: null,
  ivafe: null,
  total_tax: null,
  rule_info: {
    year: 2026,
    status: "unverified",
    source: "rules/IT/2026.toml (seed non verificato)",
    verified_on: null,
    verified_by: null,
    notes: "Aliquote seed: da confermare prima di versare.",
    capital_gains_rate: "0.26",
    stamp_duty_rate: "0.002",
    ivafe_rate: "0.002",
  },
  rule: "Basi dichiarate dal motore sui movimenti dell'archivio; imposte solo con regola verificata.",
  missing: [
    "Regola fiscale 2026 non verificata: nessuna imposta calcolata.",
    "IVIE non calcolata: richiede il valore degli immobili esteri.",
    "IMU non calcolata: arriva dalle voci patrimoniali, non dal portafoglio.",
  ],
  empty: false,
};

/** Regola verificata: il quadro mostra le imposte calcolate dal motore. */
const ANNUAL_TAX_CALCULATED: AnnualTaxDto = {
  ...ANNUAL_TAX_UNVERIFIED,
  capital_gains_tax: PERFORMANCE_MONEY(39655, "396,55 €"),
  stamp_duty: PERFORMANCE_MONEY(5335, "53,35 €"),
  ivafe: PERFORMANCE_MONEY(0, "0,00 €"),
  total_tax: PERFORMANCE_MONEY(44990, "449,90 €"),
  rule_info: {
    ...ANNUAL_TAX_UNVERIFIED.rule_info,
    status: "verified",
    source: "rules/IT/2026.toml",
    verified_on: "2026-03-02",
    verified_by: "commercialista",
    notes: null,
  },
  missing: [
    "IVIE non calcolata: richiede il valore degli immobili esteri.",
    "IMU non calcolata: arriva dalle voci patrimoniali, non dal portafoglio.",
  ],
};

const ANNUAL_TAX_EMPTY: AnnualTaxDto = {
  ...ANNUAL_TAX_UNVERIFIED,
  realized_gains: PERFORMANCE_MONEY(0, "0,00 €"),
  realized_losses: PERFORMANCE_MONEY(0, "0,00 €"),
  net_realized: PERFORMANCE_MONEY(0, "0,00 €"),
  income: PERFORMANCE_MONEY(0, "0,00 €"),
  financial_assets: PERFORMANCE_MONEY(0, "0,00 €"),
  foreign_financial_assets: PERFORMANCE_MONEY(0, "0,00 €"),
  empty: true,
};

export const QuadroFiscale = screenStory("tax");
export const QuadroFiscaleCalcolato = () => <AnnualTaxPreview data={ANNUAL_TAX_CALCULATED} />;
export const QuadroFiscaleVuoto = () => <AnnualTaxPreview data={ANNUAL_TAX_EMPTY} />;

/** Regola del 2025 non verificata: righe e saldi sì, debito e credito no. */
const REALIZED_UNVERIFIED: RealizedDto = {
  year: 2025,
  as_of: "31/12/2025",
  base: "EUR",
  realizations: [
    {
      date: "01/08/2025",
      name: "Azione europea",
      quantity: "10",
      proceeds: PERFORMANCE_MONEY(60000, "600,00 €"),
      cost: PERFORMANCE_MONEY(50000, "500,00 €"),
      gain: PERFORMANCE_MONEY(10000, "100,00 €"),
    },
    {
      date: "14/03/2025",
      name: "Obbligazione globale",
      quantity: "20",
      proceeds: PERFORMANCE_MONEY(18400, "184,00 €"),
      cost: PERFORMANCE_MONEY(20100, "201,00 €"),
      gain: PERFORMANCE_MONEY(-1700, "-17,00 €"),
    },
  ],
  realized_gains: PERFORMANCE_MONEY(10000, "100,00 €"),
  realized_losses: PERFORMANCE_MONEY(1700, "17,00 €"),
  net_realized: PERFORMANCE_MONEY(8300, "83,00 €"),
  latent_gains: PERFORMANCE_MONEY(45000, "450,00 €"),
  latent_losses: PERFORMANCE_MONEY(12000, "120,00 €"),
  net_latent: PERFORMANCE_MONEY(33000, "330,00 €"),
  prior_losses: [{ year: 2022, amount: PERFORMANCE_MONEY(0, "0,00 €"), expiry_year: null, expiring: false }],
  remaining_losses: [],
  compensable_loss: null,
  taxable_gain: null,
  tax_debit: null,
  tax_credit: null,
  carry_years: null,
  rule_info: {
    year: 2025,
    status: "unverified",
    source: "rules/IT/2025.toml (seed non verificato)",
    verified_on: null,
    verified_by: null,
    notes: "Aliquote seed: da confermare prima di versare.",
    capital_gains_rate: "0.26",
    stamp_duty_rate: "0.002",
    ivafe_rate: "0.002",
  },
  rule: "Righe, saldi e riporto dal motore; debito e credito solo con regola verificata.",
  missing: [
    "Regola fiscale 2025 non verificata: nessun debito o credito calcolato.",
    "Scadenze delle minusvalenze non dichiarate: manca la regola dell'anno di origine.",
  ],
  empty: false,
};

/** Regola verificata: il registro mostra debito, credito e riporto del motore. */
const REALIZED_CALCULATED: RealizedDto = {
  ...REALIZED_UNVERIFIED,
  prior_losses: [
    { year: 2022, amount: PERFORMANCE_MONEY(1700, "17,00 €"), expiry_year: 2026, expiring: true },
  ],
  remaining_losses: [
    { year: 2022, amount: PERFORMANCE_MONEY(0, "0,00 €"), expiry_year: 2026, expiring: false },
  ],
  compensable_loss: PERFORMANCE_MONEY(1700, "17,00 €"),
  taxable_gain: PERFORMANCE_MONEY(8300, "83,00 €"),
  tax_debit: PERFORMANCE_MONEY(2158, "21,58 €"),
  tax_credit: PERFORMANCE_MONEY(442, "4,42 €"),
  carry_years: 4,
  rule_info: {
    ...REALIZED_UNVERIFIED.rule_info,
    status: "verified",
    source: "rules/IT/2025.toml",
    verified_on: "2025-03-02",
    verified_by: "commercialista",
    notes: null,
  },
  missing: [],
};

const REALIZED_EMPTY: RealizedDto = {
  ...REALIZED_UNVERIFIED,
  realizations: [],
  realized_gains: PERFORMANCE_MONEY(0, "0,00 €"),
  realized_losses: PERFORMANCE_MONEY(0, "0,00 €"),
  net_realized: PERFORMANCE_MONEY(0, "0,00 €"),
  missing: [],
  empty: true,
};

export const PlusEMinusvalenze = screenStory("realized");
export const PlusEMinusvalenzeCalcolato = () => <RealizedPreview data={REALIZED_CALCULATED} />;
export const PlusEMinusvalenzeVuoto = () => <RealizedPreview data={REALIZED_EMPTY} />;

/** FIS-3: simulazione con regola verificata, due lotti e un riporto usato. */
const SELL_VERIFIED: SellSimulatorDto = {
  year: 2026,
  as_of: "30/11/2026",
  base: "EUR",
  lines: [
    {
      name: "ETF globale",
      account: "Titoli",
      acquired_on: "10/03/2025",
      quantity: "10",
      market_value: PERFORMANCE_MONEY(60000, "600,00 €"),
      cost: PERFORMANCE_MONEY(50000, "500,00 €"),
      gain: PERFORMANCE_MONEY(10000, "100,00 €"),
      priced: true,
    },
    {
      name: "ETF emergente",
      account: "Titoli",
      acquired_on: "01/04/2025",
      quantity: "5",
      market_value: PERFORMANCE_MONEY(50000, "500,00 €"),
      cost: PERFORMANCE_MONEY(60000, "600,00 €"),
      gain: PERFORMANCE_MONEY(-10000, "-100,00 €"),
      priced: true,
    },
  ],
  lots: 2,
  total_value: PERFORMANCE_MONEY(110000, "1.100,00 €"),
  total_cost: PERFORMANCE_MONEY(110000, "1.100,00 €"),
  net_latent: PERFORMANCE_MONEY(0, "0,00 €"),
  latent_gains: PERFORMANCE_MONEY(10000, "100,00 €"),
  latent_losses: PERFORMANCE_MONEY(10000, "100,00 €"),
  prior_losses: [
    {
      year: 2024,
      amount: PERFORMANCE_MONEY(3000, "30,00 €"),
      expiry_year: 2028,
      expiring: false,
    },
  ],
  compensable_loss: PERFORMANCE_MONEY(3000, "30,00 €"),
  taxable_gain: PERFORMANCE_MONEY(7000, "70,00 €"),
  tax_due: PERFORMANCE_MONEY(1820, "18,20 €"),
  net_after_tax: PERFORMANCE_MONEY(108180, "1.081,80 €"),
  rate: "0.26",
  rule_info: {
    year: 2026,
    status: "verified",
    source: "fixture della storia",
    verified_on: "2026-01-15",
    verified_by: "fixture",
    notes: null,
    capital_gains_rate: "0.26",
    stamp_duty_rate: "0.002",
    ivafe_rate: "0.002",
  },
  rule: "Lotti aperti alla data, con valore di mercato, costo residuo e risultato latente dal registro dei lotti. Base imponibile = sole plusvalenze latenti dopo la compensazione dei riporti; imposta = aliquota per base; netto = valore meno imposta.",
  empty: false,
  missing: [],
};

/** FIS-3: stesse righe senza regola verificata, nessuna imposta stimata. */
const SELL_UNVERIFIED: SellSimulatorDto = {
  ...SELL_VERIFIED,
  prior_losses: [],
  compensable_loss: null,
  taxable_gain: null,
  tax_due: null,
  net_after_tax: null,
  rule_info: {
    ...SELL_VERIFIED.rule_info,
    status: "unverified",
    verified_on: null,
    verified_by: null,
  },
  missing: [
    "Regola fiscale non verificata: compensazione, imposta e netto non calcolati.",
  ],
};

/** FIS-3: archivio senza lotti aperti alla data. */
const SELL_EMPTY: SellSimulatorDto = {
  ...SELL_UNVERIFIED,
  lines: [],
  lots: 0,
  total_value: PERFORMANCE_MONEY(0, "0,00 €"),
  total_cost: PERFORMANCE_MONEY(0, "0,00 €"),
  net_latent: PERFORMANCE_MONEY(0, "0,00 €"),
  latent_gains: PERFORMANCE_MONEY(0, "0,00 €"),
  latent_losses: PERFORMANCE_MONEY(0, "0,00 €"),
  empty: true,
  missing: [],
};

export const SeVendoOggi = screenStory("sell");
export const SeVendoOggiCalcolato = () => <SellSimulatorPreview data={SELL_VERIFIED} />;
export const SeVendoOggiSenzaRegola = () => <SellSimulatorPreview data={SELL_UNVERIFIED} />;
export const SeVendoOggiVuoto = () => <SellSimulatorPreview data={SELL_EMPTY} />;

/** FIS-4: righe del prospetto per quadro. */
function declarationRow(
  quadro: string,
  label: string,
  minor: number | null,
  text: string,
  note: string | null = null,
): DeclarationRowDto {
  return {
    quadro,
    label,
    amount: minor === null ? null : PERFORMANCE_MONEY(minor, text),
    note,
  };
}

/** FIS-4: regola dell'anno non verificata, quindi imposte e compensazione assenti. */
const DECLARATION_UNVERIFIED: DeclarationDto = {
  year: 2026,
  as_of: "30/11/2026",
  base: "EUR",
  rows: [
    declarationRow("RL", "Plusvalenze realizzate nell'anno", 124000, "1.240,00 €"),
    declarationRow("RL", "Minusvalenze realizzate nell'anno", 38000, "380,00 €"),
    declarationRow("RL", "Saldo realizzato", 86000, "860,00 €"),
    declarationRow(
      "RL",
      "Minusvalenze degli anni precedenti compensate",
      null,
      "",
      "Serve una regola fiscale verificata.",
    ),
    declarationRow("RM", "Proventi da capitale incassati", 21000, "210,00 €"),
    declarationRow("RW", "Prodotti finanziari al 31 dicembre", 2667600, "26.676,00 €"),
    declarationRow("RW", "di cui con domicilio fiscale estero", 985500, "9.855,00 €"),
    declarationRow("RW", "IVAFE stimata", null, ""),
    declarationRow("IM", "Imposta sulle plusvalenze", null, ""),
    declarationRow("IM", "Imposta di bollo", null, ""),
    declarationRow("IM", "Totale imposte stimate", null, ""),
  ],
  carry: [
    { year: 2024, amount: PERFORMANCE_MONEY(64000, "640,00 €"), expiry_year: 2028 },
  ],
  rule_info: {
    year: 2026,
    status: "unverified",
    source: "rules/IT/2026.toml",
    verified_on: null,
    verified_by: null,
    notes: "Regola seed: aliquote e compensazioni non verificate.",
    capital_gains_rate: "0.26",
    stamp_duty_rate: "0.002",
    ivafe_rate: "0.002",
  },
  rule:
    "Prospetto dei numeri dell'anno disposti per quadro: RL redditi diversi, RM redditi di capitale, RW attività finanziarie con la quota estera e l'IVAFE, imposte. Ogni importo viene dai report del quadro dell'anno e delle plusvalenze realizzate: nessun calcolo nuovo. Senza regola fiscale verificata le imposte restano assenti. I quadri sono un orientamento, non un modello: la compilazione spetta al contribuente o al commercialista.",
  empty: false,
  missing: [
    "Ritenute su dividendi e cedole non calcolate.",
    "IVIE e IMU non calcolate: manca il valore catastale degli immobili e la regola dedicata.",
    "Regola fiscale dell'anno non verificata: imposte e compensazioni non stimate.",
  ],
};

/** FIS-4: regola verificata, imposte e compensazione presenti. */
const DECLARATION_VERIFIED: DeclarationDto = {
  ...DECLARATION_UNVERIFIED,
  rows: DECLARATION_UNVERIFIED.rows.map((row) => {
    switch (row.label) {
      case "Minusvalenze degli anni precedenti compensate":
        return declarationRow("RL", row.label, 38000, "380,00 €");
      case "IVAFE stimata":
        return declarationRow("RW", row.label, 1971, "19,71 €");
      case "Imposta sulle plusvalenze":
        return declarationRow("IM", row.label, 12480, "124,80 €");
      case "Imposta di bollo":
        return declarationRow("IM", row.label, 5335, "53,35 €");
      case "Totale imposte stimate":
        return declarationRow("IM", row.label, 19786, "197,86 €");
      default:
        return row;
    }
  }),
  carry: [],
  rule_info: {
    ...DECLARATION_UNVERIFIED.rule_info,
    status: "verified",
    verified_on: "2026-01-15",
    verified_by: "commercialista",
    notes: null,
  },
  missing: ["Ritenute su dividendi e cedole non calcolate."],
};

/** FIS-4: archivio senza movimento fiscale nell'anno. */
const DECLARATION_EMPTY: DeclarationDto = {
  ...DECLARATION_UNVERIFIED,
  rows: DECLARATION_UNVERIFIED.rows.map((row) => ({ ...row, amount: null, note: null })),
  carry: [],
  empty: true,
  missing: [],
};

export const SupportoDichiarazione = screenStory("declaration");
export const SupportoDichiarazioneCalcolato = () => (
  <DeclarationPreview data={DECLARATION_VERIFIED} />
);
export const SupportoDichiarazioneSenzaRegola = () => (
  <DeclarationPreview data={DECLARATION_UNVERIFIED} />
);
export const SupportoDichiarazioneVuoto = () => <DeclarationPreview data={DECLARATION_EMPTY} />;

/** Allocazione demo con look-through su area e settore ed emittente. */
const ALLOCATION_REPORT: AllocationReportDto = {
  as_of: "30/11/2026",
  base: "EUR",
  total_value: PERFORMANCE_MONEY(2667600, "26.676,00 €"),
  dimensions: [
    {
      dimension: "asset_class",
      label: "Per classe",
      method: "diretto",
      slices: [
        { label: "Azioni", value: PERFORMANCE_MONEY(1682100, "16.821,00 €"), weight: "0.6306" },
        {
          label: "Obbligazioni",
          value: PERFORMANCE_MONEY(985500, "9.855,00 €"),
          weight: "0.3694",
        },
      ],
    },
    {
      dimension: "region",
      label: "Per area",
      method: "look-through",
      slices: [
        {
          label: "Nord America",
          value: PERFORMANCE_MONEY(1009260, "10.092,60 €"),
          weight: "0.3784",
        },
        { label: "Europa", value: PERFORMANCE_MONEY(420525, "4.205,25 €"), weight: "0.1576" },
        { label: "Asia", value: PERFORMANCE_MONEY(252315, "2.523,15 €"), weight: "0.0946" },
        { label: "Italia", value: PERFORMANCE_MONEY(985500, "9.855,00 €"), weight: "0.3694" },
      ],
    },
    {
      dimension: "currency",
      label: "Per valuta",
      method: "diretto",
      slices: [
        { label: "EUR", value: PERFORMANCE_MONEY(2667600, "26.676,00 €"), weight: "1" },
      ],
    },
    {
      dimension: "sector",
      label: "Per settore",
      method: "look-through",
      slices: [
        { label: "Tecnologia", value: PERFORMANCE_MONEY(420525, "4.205,25 €"), weight: "0.1576" },
        { label: "Finanza", value: PERFORMANCE_MONEY(302778, "3.027,78 €"), weight: "0.1135" },
        { label: "Salute", value: PERFORMANCE_MONEY(252315, "2.523,15 €"), weight: "0.0946" },
        { label: "Governativo", value: PERFORMANCE_MONEY(985500, "9.855,00 €"), weight: "0.3694" },
        { label: "Altri settori", value: PERFORMANCE_MONEY(706482, "7.064,82 €"), weight: "0.2649" },
      ],
    },
    {
      dimension: "issuer",
      label: "Per emittente",
      method: "diretto",
      slices: [
        { label: "iShares", value: PERFORMANCE_MONEY(1682100, "16.821,00 €"), weight: "0.6306" },
        {
          label: "Repubblica Italiana",
          value: PERFORMANCE_MONEY(985500, "9.855,00 €"),
          weight: "0.3694",
        },
      ],
    },
  ],
  concentration: { hhi: "0,5633", effective_positions: "1,7754", positions: 2 },
  missing: [],
  empty: false,
  rule: "Pesi sul valore di mercato delle posizioni alla data. Classe, area e settore usano le quote look-through dichiarate quando ci sono; il resto è dato diretto. L'emittente è quello dello strumento, non le partecipazioni dei fondi. HHI = somma dei pesi al quadrato; numero effettivo = 1/HHI.",
  issuer_note:
    "Emittente dello strumento: per un fondo è la società di gestione, non gli emittenti dei titoli in portafoglio.",
};

const ALLOCATION_EMPTY: AllocationReportDto = {
  ...ALLOCATION_REPORT,
  total_value: PERFORMANCE_MONEY(0, "0,00 €"),
  dimensions: ALLOCATION_REPORT.dimensions.map((group) => ({ ...group, slices: [] })),
  concentration: { hhi: "0", effective_positions: "0", positions: 0 },
  missing: ["ETF globale azionario · emittente"],
  empty: true,
};

export const AllocazionePiena = () => <AllocationPreview data={ALLOCATION_REPORT} />;
export const AllocazioneVuota = () => <AllocationPreview data={ALLOCATION_EMPTY} />;

/** Rischio demo: misure, concentrazione e una polizza vita attiva. */
const RISK_REPORT: RiskDto = {
  as_of: "30/11/2026",
  base: "EUR",
  value: PERFORMANCE_MONEY(2667600, "26.676,00 €"),
  metrics: {
    window_months: 36,
    samples: 23,
    mean_month: "0.0084",
    annual_mean: "0.1054",
    volatility: "0.1421",
    sharpe: "0.7418",
    max_drawdown: "-0.1187",
    var95: "-0.0321",
    cvar95: "-0.0458",
    worst_month: "-0.0642",
    worst_quarter: "-0.0928",
  },
  stress: {
    worst_month_loss: PERFORMANCE_MONEY(-171300, "-1.713,00 €"),
    worst_quarter_loss: PERFORMANCE_MONEY(-247600, "-2.476,00 €"),
  },
  series: [
    { start: "01/09/2026", end: "30/09/2026", twr: "0.0121" },
    { start: "01/10/2026", end: "31/10/2026", twr: "-0.0642" },
    { start: "01/11/2026", end: "30/11/2026", twr: "0.0187" },
  ],
  concentration: [
    {
      dimension: "issuer",
      label: "Per emittente",
      top: [
        { label: "iShares", value: PERFORMANCE_MONEY(1682100, "16.821,00 €"), weight: "0.6306" },
        {
          label: "Repubblica Italiana",
          value: PERFORMANCE_MONEY(985500, "9.855,00 €"),
          weight: "0.3694",
        },
      ],
      hhi: "0.5341",
      effective: "1.8723",
      warning: true,
    },
    {
      dimension: "sector",
      label: "Per settore",
      top: [
        {
          label: "Governativo",
          value: PERFORMANCE_MONEY(985500, "9.855,00 €"),
          weight: "0.3694",
        },
        {
          label: "Tecnologia",
          value: PERFORMANCE_MONEY(420525, "4.205,25 €"),
          weight: "0.1576",
        },
        { label: "Finanza", value: PERFORMANCE_MONEY(302778, "3.027,78 €"), weight: "0.1135" },
      ],
      hhi: "0.1815",
      effective: "5.5096",
      warning: false,
    },
    {
      dimension: "currency",
      label: "Per valuta",
      top: [
        { label: "EUR", value: PERFORMANCE_MONEY(2667600, "26.676,00 €"), weight: "1" },
      ],
      hhi: "1",
      effective: "1",
      warning: true,
    },
  ],
  coverage: [
    {
      kind: "disability",
      label: "Invalidità",
      need: PERFORMANCE_MONEY(7200000, "72.000,00 €"),
      coverage: PERFORMANCE_MONEY(0, "0,00 €"),
      gap: PERFORMANCE_MONEY(7200000, "72.000,00 €"),
      status: "scoperto",
      active_policies: 0,
      premium: PERFORMANCE_MONEY(0, "0,00 €"),
    },
    {
      kind: "life",
      label: "Vita",
      need: PERFORMANCE_MONEY(19500000, "195.000,00 €"),
      coverage: PERFORMANCE_MONEY(15000000, "150.000,00 €"),
      gap: PERFORMANCE_MONEY(4500000, "45.000,00 €"),
      status: "parziale",
      active_policies: 1,
      premium: PERFORMANCE_MONEY(36000, "360,00 €"),
    },
    {
      kind: "liability",
      label: "Responsabilità civile",
      need: PERFORMANCE_MONEY(100000000, "1.000.000,00 €"),
      coverage: PERFORMANCE_MONEY(0, "0,00 €"),
      gap: PERFORMANCE_MONEY(100000000, "1.000.000,00 €"),
      status: "scoperto",
      active_policies: 0,
      premium: PERFORMANCE_MONEY(0, "0,00 €"),
    },
  ],
  policies: [
    {
      id: "polizza-vita-demo",
      kind: "life",
      kind_label: "Vita",
      insurer: "Prova Vita",
      capital: PERFORMANCE_MONEY(15000000, "150.000,00 €"),
      premium: PERFORMANCE_MONEY(36000, "360,00 €"),
      starts_on: "01/01/2026",
      expires_on: null,
      active: true,
      note: "temporanea caso morte",
    },
  ],
  total_premium: PERFORMANCE_MONEY(36000, "360,00 €"),
  gaps: 2,
  missing: [],
  empty: false,
  rule: "Rendimenti mensili TWR del perimetro titoli sugli ultimi 36 mesi. Volatilità = deviazione standard dei rendimenti mensili × √12; Sharpe = (rendimento medio annuo − tasso privo di rischio) / volatilità, con tasso 0. Max drawdown = perdita massima dal picco. VaR e CVaR al 95% sono storici sui rendimenti mensili.",
  coverage_rule:
    "Invalidità = 5 anni di spese essenziali; vita = debiti residui + 1 anno di spese essenziali; responsabilità civile = massimale di riferimento 1.000.000 €. La copertura usa le polizze attive alla data; la lacuna è la parte scoperta.",
};

const RISK_EMPTY: RiskDto = {
  ...RISK_REPORT,
  value: PERFORMANCE_MONEY(0, "0,00 €"),
  metrics: {
    window_months: 36,
    samples: 0,
    mean_month: null,
    annual_mean: null,
    volatility: null,
    sharpe: null,
    max_drawdown: null,
    var95: null,
    cvar95: null,
    worst_month: null,
    worst_quarter: null,
  },
  stress: { worst_month_loss: null, worst_quarter_loss: null },
  series: [],
  concentration: RISK_REPORT.concentration.map((dimension) => ({
    ...dimension,
    top: [],
    hhi: "0",
    effective: "0",
    warning: false,
  })),
  coverage: RISK_REPORT.coverage.map((need) => ({
    ...need,
    coverage: PERFORMANCE_MONEY(0, "0,00 €"),
    gap: need.need,
    status: "scoperto",
    active_policies: 0,
    premium: PERFORMANCE_MONEY(0, "0,00 €"),
  })),
  policies: [],
  total_premium: PERFORMANCE_MONEY(0, "0,00 €"),
  gaps: 3,
  missing: ["Meno di 6 mesi di rendimenti mensili: misure non calcolabili."],
  empty: true,
};

export const RischioPiena = () => <RiskPreview data={RISK_REPORT} />;
export const RischioVuoto = () => <RiskPreview data={RISK_EMPTY} />;

/** Costi demo: ETF con TER 0,20 % e obbligazione senza TER; bollo non disponibile. */
const COSTS_REPORT: CostsDto = {
  as_of: "30/11/2026",
  base: "EUR",
  total_value: PERFORMANCE_MONEY(2667600, "26.676,00 €"),
  lines: [
    {
      name: "ETF globale azionario",
      value: PERFORMANCE_MONEY(1682100, "16.821,00 €"),
      ter: "0.0020",
      annual_cost: PERFORMANCE_MONEY(3364, "33,64 €"),
      covered: true,
    },
    {
      name: "Obbligazione governativa",
      value: PERFORMANCE_MONEY(985500, "9.855,00 €"),
      ter: null,
      annual_cost: null,
      covered: false,
    },
  ],
  ter_weighted: "0,2%",
  ter_annual_cost: PERFORMANCE_MONEY(3364, "33,64 €"),
  coverage: "63,0%",
  uncovered_value: PERFORMANCE_MONEY(985500, "9.855,00 €"),
  fees_annual: PERFORMANCE_MONEY(0, "0,00 €"),
  fees_period_start: "01/12/2025",
  fees_period_end: "30/11/2026",
  fees_operations: 0,
  stamp_duty_base: PERFORMANCE_MONEY(2667600, "26.676,00 €"),
  stamp_duty: null,
  stamp_duty_rate: null,
  stamp_duty_status: "unverified",
  total_annual_cost: PERFORMANCE_MONEY(3364, "33,64 €"),
  total_is_partial: true,
  annual_cost_rate: "0.0012610586294796821112610586",
  impact: [
    {
      years: 10,
      gross_final: PERFORMANCE_MONEY(4345239, "43.452,39 €"),
      net_final: PERFORMANCE_MONEY(4293334, "42.933,34 €"),
      drag: PERFORMANCE_MONEY(51905, "519,05 €"),
      simple_cumulative_cost: PERFORMANCE_MONEY(33640, "336,40 €"),
    },
    {
      years: 20,
      gross_final: PERFORMANCE_MONEY(7077937, "70.779,37 €"),
      net_final: PERFORMANCE_MONEY(6909850, "69.098,50 €"),
      drag: PERFORMANCE_MONEY(168087, "1.680,87 €"),
      simple_cumulative_cost: PERFORMANCE_MONEY(67280, "672,80 €"),
    },
    {
      years: 30,
      gross_final: PERFORMANCE_MONEY(11529213, "115.292,13 €"),
      net_final: PERFORMANCE_MONEY(11120967, "111.209,67 €"),
      drag: PERFORMANCE_MONEY(408246, "4.082,46 €"),
      simple_cumulative_cost: PERFORMANCE_MONEY(100920, "1.009,20 €"),
    },
  ],
  impact_absent_reason: null,
  missing: [
    "Obbligazione governativa · senza TER.",
    "Bollo non disponibile: regola fiscale non verificata (ADR 0006).",
  ],
  empty: null,
  rule: "Costo TER annuo = valore × TER per gli strumenti con TER; gli strumenti senza TER sono esclusi da media ponderata e totale e dichiarati. Commissioni annue = commissioni registrate negli ultimi 12 mesi che terminano alla data, una sola volta per scrittura. Bollo = valore dei prodotti finanziari × aliquota, solo con regola fiscale verificata (ADR 0006); senza regola il totale è parziale. Impatto composto = capitalizzazione annua con costi a fine anno: il costo annuo riduce il rendimento lordo (g − c). Scenario simulato, non previsione: nessuna inflazione, nessuna imposta sulle plusvalenze, TER costante nel tempo.",
};

const COSTS_EMPTY: CostsDto = {
  ...COSTS_REPORT,
  total_value: PERFORMANCE_MONEY(0, "0,00 €"),
  lines: [],
  ter_weighted: null,
  ter_annual_cost: PERFORMANCE_MONEY(0, "0,00 €"),
  coverage: "0,0%",
  uncovered_value: PERFORMANCE_MONEY(0, "0,00 €"),
  fees_annual: PERFORMANCE_MONEY(0, "0,00 €"),
  stamp_duty_base: PERFORMANCE_MONEY(0, "0,00 €"),
  total_annual_cost: PERFORMANCE_MONEY(0, "0,00 €"),
  annual_cost_rate: null,
  impact: [],
  impact_absent_reason: "Nessuna posizione in portafoglio alla data.",
  missing: ["Bollo non disponibile: regola fiscale non verificata (ADR 0006)."],
  empty: "Nessuna posizione in portafoglio alla data.",
};

export const CostiPieno = () => <CostsPreview data={COSTS_REPORT} />;
export const CostiVuoto = () => <CostsPreview data={COSTS_EMPTY} />;

function EVOLUTION_MONEY(minor: number, text: string) {
  return { minor, currency: "EUR", text };
}

/**
 * Evoluzione demo: 23 mesi letti dal vivo dal dev server (2026-11-30).
 * Iniziale 129.284,60 €, finale 205.135,41 €, variazione +75.850,81 € (+58,67 %);
 * totali risparmio 13.174,81 / mercato 26.676,00 / cambio 0,00 / rivalutazioni
 * 36.000,00 / residuo 0,00; nessuna pietra miliare nella finestra (il netto
 * iniziale supera già 100.000 €).
 */
const EVOLUTION_REPORT: EvolutionDto = {
  as_of: "30/11/2026",
  base: "EUR",
  starting_net: EVOLUTION_MONEY(12928460, "129.284,60 €"),
  ending_net: EVOLUTION_MONEY(20513541, "205.135,41 €"),
  total_change: EVOLUTION_MONEY(7585081, "75.850,81 €"),
  total_change_percent: "0.5866964046761949992497172904",
  months: [
    {
      month: "2025-01",
      label: "gen 2025",
      end: "31/01/2025",
      savings: EVOLUTION_MONEY(47043, "470,43 €"),
      market: EVOLUTION_MONEY(50000, "500,00 €"),
      fx: EVOLUTION_MONEY(0, "0,00 €"),
      revaluations: EVOLUTION_MONEY(0, "0,00 €"),
      delta_net: EVOLUTION_MONEY(97043, "970,43 €"),
      residual: EVOLUTION_MONEY(0, "0,00 €"),
      net_end: EVOLUTION_MONEY(13025503, "130.255,03 €"),
      savings_share: "0.4847644858464804262028173078",
      market_share: "0.5152355141535195737971826922",
      fx_share: "0",
      revaluations_share: "0",
    },
    {
      month: "2025-02",
      label: "feb 2025",
      end: "28/02/2025",
      savings: EVOLUTION_MONEY(53326, "533,26 €"),
      market: EVOLUTION_MONEY(957600, "9.576,00 €"),
      fx: EVOLUTION_MONEY(0, "0,00 €"),
      revaluations: EVOLUTION_MONEY(0, "0,00 €"),
      delta_net: EVOLUTION_MONEY(1010926, "10.109,26 €"),
      residual: EVOLUTION_MONEY(0, "0,00 €"),
      net_end: EVOLUTION_MONEY(14036429, "140.364,29 €"),
      savings_share: "0.0527496572449417662618233184",
      market_share: "0.9472503427550582337381766816",
      fx_share: "0",
      revaluations_share: "0",
    },
    {
      month: "2025-03",
      label: "mar 2025",
      end: "31/03/2025",
      savings: EVOLUTION_MONEY(47610, "476,10 €"),
      market: EVOLUTION_MONEY(7800, "78,00 €"),
      fx: EVOLUTION_MONEY(0, "0,00 €"),
      revaluations: EVOLUTION_MONEY(0, "0,00 €"),
      delta_net: EVOLUTION_MONEY(55410, "554,10 €"),
      residual: EVOLUTION_MONEY(0, "0,00 €"),
      net_end: EVOLUTION_MONEY(14091839, "140.918,39 €"),
      savings_share: "0.8592311857065511640498105035",
      market_share: "0.1407688142934488359501894965",
      fx_share: "0",
      revaluations_share: "0",
    },
    {
      month: "2025-04",
      label: "apr 2025",
      end: "30/04/2025",
      savings: EVOLUTION_MONEY(49394, "493,94 €"),
      market: EVOLUTION_MONEY(7800, "78,00 €"),
      fx: EVOLUTION_MONEY(0, "0,00 €"),
      revaluations: EVOLUTION_MONEY(0, "0,00 €"),
      delta_net: EVOLUTION_MONEY(57194, "571,94 €"),
      residual: EVOLUTION_MONEY(0, "0,00 €"),
      net_end: EVOLUTION_MONEY(14149033, "141.490,33 €"),
      savings_share: "0.8636220582578592160016784977",
      market_share: "0.1363779417421407839983215023",
      fx_share: "0",
      revaluations_share: "0",
    },
    {
      month: "2025-05",
      label: "mag 2025",
      end: "31/05/2025",
      savings: EVOLUTION_MONEY(13679, "136,79 €"),
      market: EVOLUTION_MONEY(990300, "9.903,00 €"),
      fx: EVOLUTION_MONEY(0, "0,00 €"),
      revaluations: EVOLUTION_MONEY(0, "0,00 €"),
      delta_net: EVOLUTION_MONEY(1003979, "10.039,79 €"),
      residual: EVOLUTION_MONEY(0, "0,00 €"),
      net_end: EVOLUTION_MONEY(15153012, "151.530,12 €"),
      savings_share: "0.0136247869726358818262134965",
      market_share: "0.9863752130273641181737865035",
      fx_share: "0",
      revaluations_share: "0",
    },
    {
      month: "2025-06",
      label: "giu 2025",
      end: "30/06/2025",
      savings: EVOLUTION_MONEY(46764, "467,64 €"),
      market: EVOLUTION_MONEY(9300, "93,00 €"),
      fx: EVOLUTION_MONEY(0, "0,00 €"),
      revaluations: EVOLUTION_MONEY(0, "0,00 €"),
      delta_net: EVOLUTION_MONEY(56064, "560,64 €"),
      residual: EVOLUTION_MONEY(0, "0,00 €"),
      net_end: EVOLUTION_MONEY(15209076, "152.090,76 €"),
      savings_share: "0.8341181506849315068493150685",
      market_share: "0.1658818493150684931506849315",
      fx_share: "0",
      revaluations_share: "0",
    },
    {
      month: "2025-07",
      label: "lug 2025",
      end: "31/07/2025",
      savings: EVOLUTION_MONEY(48549, "485,49 €"),
      market: EVOLUTION_MONEY(9300, "93,00 €"),
      fx: EVOLUTION_MONEY(0, "0,00 €"),
      revaluations: EVOLUTION_MONEY(0, "0,00 €"),
      delta_net: EVOLUTION_MONEY(57849, "578,49 €"),
      residual: EVOLUTION_MONEY(0, "0,00 €"),
      net_end: EVOLUTION_MONEY(15266925, "152.669,25 €"),
      savings_share: "0.8392366333039464813566353783",
      market_share: "0.1607633666960535186433646217",
      fx_share: "0",
      revaluations_share: "0",
    },
    {
      month: "2025-08",
      label: "ago 2025",
      end: "31/08/2025",
      savings: EVOLUTION_MONEY(54835, "548,35 €"),
      market: EVOLUTION_MONEY(-46700, "-467,00 €"),
      fx: EVOLUTION_MONEY(0, "0,00 €"),
      revaluations: EVOLUTION_MONEY(0, "0,00 €"),
      delta_net: EVOLUTION_MONEY(8135, "81,35 €"),
      residual: EVOLUTION_MONEY(0, "0,00 €"),
      net_end: EVOLUTION_MONEY(15275060, "152.750,60 €"),
      savings_share: "6.7406269207129686539643515673",
      market_share: "-5.7406269207129686539643515673",
      fx_share: "0",
      revaluations_share: "0",
    },
    {
      month: "2025-09",
      label: "set 2025",
      end: "30/09/2025",
      savings: EVOLUTION_MONEY(49121, "491,21 €"),
      market: EVOLUTION_MONEY(9300, "93,00 €"),
      fx: EVOLUTION_MONEY(0, "0,00 €"),
      revaluations: EVOLUTION_MONEY(0, "0,00 €"),
      delta_net: EVOLUTION_MONEY(58421, "584,21 €"),
      residual: EVOLUTION_MONEY(0, "0,00 €"),
      net_end: EVOLUTION_MONEY(15333481, "153.334,81 €"),
      savings_share: "0.8408106673969976549528422999",
      market_share: "0.1591893326030023450471577001",
      fx_share: "0",
      revaluations_share: "0",
    },
    {
      month: "2025-10",
      label: "ott 2025",
      end: "31/10/2025",
      savings: EVOLUTION_MONEY(50908, "509,08 €"),
      market: EVOLUTION_MONEY(9300, "93,00 €"),
      fx: EVOLUTION_MONEY(0, "0,00 €"),
      revaluations: EVOLUTION_MONEY(0, "0,00 €"),
      delta_net: EVOLUTION_MONEY(60208, "602,08 €"),
      residual: EVOLUTION_MONEY(0, "0,00 €"),
      net_end: EVOLUTION_MONEY(15393689, "153.936,89 €"),
      savings_share: "0.8455354770130215253786872176",
      market_share: "0.1544645229869784746213127824",
      fx_share: "0",
      revaluations_share: "0",
    },
    {
      month: "2025-11",
      label: "nov 2025",
      end: "30/11/2025",
      savings: EVOLUTION_MONEY(11995, "119,95 €"),
      market: EVOLUTION_MONEY(9300, "93,00 €"),
      fx: EVOLUTION_MONEY(0, "0,00 €"),
      revaluations: EVOLUTION_MONEY(1650000, "16.500,00 €"),
      delta_net: EVOLUTION_MONEY(1671295, "16.712,95 €"),
      residual: EVOLUTION_MONEY(0, "0,00 €"),
      net_end: EVOLUTION_MONEY(17064984, "170.649,84 €"),
      savings_share: "0.0071770692786132908911951511",
      market_share: "0.0055645472522804172812100796",
      fx_share: "0",
      revaluations_share: "0.9872583834691062918275947693",
    },
    {
      month: "2025-12",
      label: "dic 2025",
      end: "31/12/2025",
      savings: EVOLUTION_MONEY(90282, "902,82 €"),
      market: EVOLUTION_MONEY(3300, "33,00 €"),
      fx: EVOLUTION_MONEY(0, "0,00 €"),
      revaluations: EVOLUTION_MONEY(0, "0,00 €"),
      delta_net: EVOLUTION_MONEY(93582, "935,82 €"),
      residual: EVOLUTION_MONEY(0, "0,00 €"),
      net_end: EVOLUTION_MONEY(17158566, "171.585,66 €"),
      savings_share: "0.9647368083605821632365198436",
      market_share: "0.0352631916394178367634801564",
      fx_share: "0",
      revaluations_share: "0",
    },
    {
      month: "2026-01",
      label: "gen 2026",
      end: "31/01/2026",
      savings: EVOLUTION_MONEY(110070, "1.100,70 €"),
      market: EVOLUTION_MONEY(9300, "93,00 €"),
      fx: EVOLUTION_MONEY(0, "0,00 €"),
      revaluations: EVOLUTION_MONEY(0, "0,00 €"),
      delta_net: EVOLUTION_MONEY(119370, "1.193,70 €"),
      residual: EVOLUTION_MONEY(0, "0,00 €"),
      net_end: EVOLUTION_MONEY(17277936, "172.779,36 €"),
      savings_share: "0.9220909776325709977381251571",
      market_share: "0.0779090223674290022618748429",
      fx_share: "0",
      revaluations_share: "0",
    },
    {
      month: "2026-02",
      label: "feb 2026",
      end: "28/02/2026",
      savings: EVOLUTION_MONEY(56358, "563,58 €"),
      market: EVOLUTION_MONEY(534900, "5.349,00 €"),
      fx: EVOLUTION_MONEY(0, "0,00 €"),
      revaluations: EVOLUTION_MONEY(0, "0,00 €"),
      delta_net: EVOLUTION_MONEY(591258, "5.912,58 €"),
      residual: EVOLUTION_MONEY(0, "0,00 €"),
      net_end: EVOLUTION_MONEY(17869194, "178.691,94 €"),
      savings_share: "0.095318794840830906304861837",
      market_share: "0.904681205159169093695138163",
      fx_share: "0",
      revaluations_share: "0",
    },
    {
      month: "2026-03",
      label: "mar 2026",
      end: "31/03/2026",
      savings: EVOLUTION_MONEY(95646, "956,46 €"),
      market: EVOLUTION_MONEY(13200, "132,00 €"),
      fx: EVOLUTION_MONEY(0, "0,00 €"),
      revaluations: EVOLUTION_MONEY(0, "0,00 €"),
      delta_net: EVOLUTION_MONEY(108846, "1.088,46 €"),
      residual: EVOLUTION_MONEY(0, "0,00 €"),
      net_end: EVOLUTION_MONEY(17978040, "179.780,40 €"),
      savings_share: "0.8787277437847968689708395348",
      market_share: "0.1212722562152031310291604652",
      fx_share: "0",
      revaluations_share: "0",
    },
    {
      month: "2026-04",
      label: "apr 2026",
      end: "30/04/2026",
      savings: EVOLUTION_MONEY(49235, "492,35 €"),
      market: EVOLUTION_MONEY(7200, "72,00 €"),
      fx: EVOLUTION_MONEY(0, "0,00 €"),
      revaluations: EVOLUTION_MONEY(0, "0,00 €"),
      delta_net: EVOLUTION_MONEY(56435, "564,35 €"),
      residual: EVOLUTION_MONEY(0, "0,00 €"),
      net_end: EVOLUTION_MONEY(18034475, "180.344,75 €"),
      savings_share: "0.8724195977673429609285018162",
      market_share: "0.1275804022326570390714981838",
      fx_share: "0",
      revaluations_share: "0",
    },
    {
      month: "2026-05",
      label: "mag 2026",
      end: "31/05/2026",
      savings: EVOLUTION_MONEY(13524, "135,24 €"),
      market: EVOLUTION_MONEY(13200, "132,00 €"),
      fx: EVOLUTION_MONEY(0, "0,00 €"),
      revaluations: EVOLUTION_MONEY(0, "0,00 €"),
      delta_net: EVOLUTION_MONEY(26724, "267,24 €"),
      residual: EVOLUTION_MONEY(0, "0,00 €"),
      net_end: EVOLUTION_MONEY(18061199, "180.611,99 €"),
      savings_share: "0.5060619667714414009878760665",
      market_share: "0.4939380332285585990121239335",
      fx_share: "0",
      revaluations_share: "0",
    },
    {
      month: "2026-06",
      label: "giu 2026",
      end: "30/06/2026",
      savings: EVOLUTION_MONEY(96814, "968,14 €"),
      market: EVOLUTION_MONEY(13200, "132,00 €"),
      fx: EVOLUTION_MONEY(0, "0,00 €"),
      revaluations: EVOLUTION_MONEY(0, "0,00 €"),
      delta_net: EVOLUTION_MONEY(110014, "1.100,14 €"),
      residual: EVOLUTION_MONEY(0, "0,00 €"),
      net_end: EVOLUTION_MONEY(18171213, "181.712,13 €"),
      savings_share: "0.8800152707837184358354391259",
      market_share: "0.1199847292162815641645608741",
      fx_share: "0",
      revaluations_share: "0",
    },
    {
      month: "2026-07",
      label: "lug 2026",
      end: "31/07/2026",
      savings: EVOLUTION_MONEY(111604, "1.116,04 €"),
      market: EVOLUTION_MONEY(13200, "132,00 €"),
      fx: EVOLUTION_MONEY(0, "0,00 €"),
      revaluations: EVOLUTION_MONEY(0, "0,00 €"),
      delta_net: EVOLUTION_MONEY(124804, "1.248,04 €"),
      residual: EVOLUTION_MONEY(0, "0,00 €"),
      net_end: EVOLUTION_MONEY(18296017, "182.960,17 €"),
      savings_share: "0.8942341591615653344444088331",
      market_share: "0.1057658408384346655555911669",
      fx_share: "0",
      revaluations_share: "0",
    },
    {
      month: "2026-08",
      label: "ago 2026",
      end: "31/08/2026",
      savings: EVOLUTION_MONEY(57894, "578,94 €"),
      market: EVOLUTION_MONEY(7200, "72,00 €"),
      fx: EVOLUTION_MONEY(0, "0,00 €"),
      revaluations: EVOLUTION_MONEY(0, "0,00 €"),
      delta_net: EVOLUTION_MONEY(65094, "650,94 €"),
      residual: EVOLUTION_MONEY(0, "0,00 €"),
      net_end: EVOLUTION_MONEY(18361111, "183.611,11 €"),
      savings_share: "0.8893907272559682920084800442",
      market_share: "0.1106092727440317079915199558",
      fx_share: "0",
      revaluations_share: "0",
    },
    {
      month: "2026-09",
      label: "set 2026",
      end: "30/09/2026",
      savings: EVOLUTION_MONEY(96985, "969,85 €"),
      market: EVOLUTION_MONEY(13200, "132,00 €"),
      fx: EVOLUTION_MONEY(0, "0,00 €"),
      revaluations: EVOLUTION_MONEY(0, "0,00 €"),
      delta_net: EVOLUTION_MONEY(110185, "1.101,85 €"),
      residual: EVOLUTION_MONEY(0, "0,00 €"),
      net_end: EVOLUTION_MONEY(18471296, "184.712,96 €"),
      savings_share: "0.8802014793302173617098516132",
      market_share: "0.1197985206697826382901483868",
      fx_share: "0",
      revaluations_share: "0",
    },
    {
      month: "2026-10",
      label: "ott 2026",
      end: "31/10/2026",
      savings: EVOLUTION_MONEY(50777, "507,77 €"),
      market: EVOLUTION_MONEY(13200, "132,00 €"),
      fx: EVOLUTION_MONEY(0, "0,00 €"),
      revaluations: EVOLUTION_MONEY(0, "0,00 €"),
      delta_net: EVOLUTION_MONEY(63977, "639,77 €"),
      residual: EVOLUTION_MONEY(0, "0,00 €"),
      net_end: EVOLUTION_MONEY(18535273, "185.352,73 €"),
      savings_share: "0.7936758522594057239320380762",
      market_share: "0.2063241477405942760679619238",
      fx_share: "0",
      revaluations_share: "0",
    },
    {
      month: "2026-11",
      label: "nov 2026",
      end: "30/11/2026",
      savings: EVOLUTION_MONEY(15068, "150,68 €"),
      market: EVOLUTION_MONEY(13200, "132,00 €"),
      fx: EVOLUTION_MONEY(0, "0,00 €"),
      revaluations: EVOLUTION_MONEY(1950000, "19.500,00 €"),
      delta_net: EVOLUTION_MONEY(1978268, "19.782,68 €"),
      residual: EVOLUTION_MONEY(0, "0,00 €"),
      net_end: EVOLUTION_MONEY(20513541, "205.135,41 €"),
      savings_share: "0.007616763754961410688541694",
      market_share: "0.0066725034221854672875464801",
      fx_share: "0",
      revaluations_share: "0.9857107328228531220239118259",
    },
  ],
  totals: {
    savings: EVOLUTION_MONEY(1317481, "13.174,81 €"),
    market: EVOLUTION_MONEY(2667600, "26.676,00 €"),
    fx: EVOLUTION_MONEY(0, "0,00 €"),
    revaluations: EVOLUTION_MONEY(3600000, "36.000,00 €"),
    delta_net: EVOLUTION_MONEY(7585081, "75.850,81 €"),
    residual: EVOLUTION_MONEY(0, "0,00 €"),
    savings_share: "0.1736937285178628942789140947",
    market_share: "0.3516903774659756435033455806",
    fx_share: "0",
    revaluations_share: "0.4746158940161614622177403247",
  },
  milestones: [],
  max_net: EVOLUTION_MONEY(20513541, "205.135,41 €"),
  max_on: "30/11/2026",
  window_months: 23,
  window_shortened: true,
  rule: "Evoluzione del patrimonio netto: variazione mensile scomposta in risparmio (entrate − uscite), mercato (prezzo + proventi − commissioni del portafoglio), cambio (effetto dei cambi su posizioni investite e liquidità in valuta estera) e rivalutazioni (altri beni). Il residuo è la differenza fra variazione effettiva e componenti: zero per costruzione; se diverso da zero, i dati sono incompleti.",
  missing: [
    "Finestra accorciata a 23 mesi: i mesi senza dati non sono mostrati.",
  ],
  empty: false,
};

const EVOLUTION_EMPTY: EvolutionDto = {
  as_of: "30/11/2026",
  base: "EUR",
  starting_net: EVOLUTION_MONEY(0, "0,00 €"),
  ending_net: EVOLUTION_MONEY(0, "0,00 €"),
  total_change: EVOLUTION_MONEY(0, "0,00 €"),
  total_change_percent: null,
  months: [],
  totals: {
    savings: EVOLUTION_MONEY(0, "0,00 €"),
    market: EVOLUTION_MONEY(0, "0,00 €"),
    fx: EVOLUTION_MONEY(0, "0,00 €"),
    revaluations: EVOLUTION_MONEY(0, "0,00 €"),
    delta_net: EVOLUTION_MONEY(0, "0,00 €"),
    residual: EVOLUTION_MONEY(0, "0,00 €"),
    savings_share: null,
    market_share: null,
    fx_share: null,
    revaluations_share: null,
  },
  milestones: [],
  max_net: EVOLUTION_MONEY(0, "0,00 €"),
  max_on: "30/11/2026",
  window_months: 0,
  window_shortened: true,
  rule: "Evoluzione del patrimonio netto: variazione mensile scomposta in risparmio (entrate − uscite), mercato (prezzo + proventi − commissioni del portafoglio), cambio (effetto dei cambi su posizioni investite e liquidità in valuta estera) e rivalutazioni (altri beni). Il residuo è la differenza fra variazione effettiva e componenti: zero per costruzione; se diverso da zero, i dati sono incompleti.",
  missing: ["Nessun dato nel periodo: l'evoluzione è vuota."],
  empty: true,
};

export const EvoluzionePieno = () => <EvolutionPreview data={EVOLUTION_REPORT} />;
export const EvoluzioneVuoto = () => <EvolutionPreview data={EVOLUTION_EMPTY} />;

function VEHICLES_MONEY(minor: number, text: string) {
  return { minor, currency: "EUR", text };
}

/**
 * Veicoli demo: golden §3 di `vehicles.rs` al 30/11/2026. Auto 20.000,00 €
 * (01/01/2024) → 14.000,00 €, deprezzamento 6.000,00 € (−30,00 %), tasso
 * 2.059,68 €/anno su 1.064 giorni; Moto 5.000,00 € → 3.800,00 €,
 * deprezzamento 1.200,00 € (−24,00 %); totali 25.000,00 / 17.800,00 /
 * 7.200,00 € (−28,80 %).
 */
const VEHICLES_REPORT: VehiclesDto = {
  as_of: "30/11/2026",
  base: "EUR",
  vehicles: [
    {
      label: "Auto",
      section: "veicolo",
      purchase_on: "01/01/2024",
      purchase_value: VEHICLES_MONEY(2000000, "20.000,00 €"),
      current_on: "30/11/2026",
      current_value: VEHICLES_MONEY(1400000, "14.000,00 €"),
      points: [
        {
          valued_on: "01/01/2024",
          value: VEHICLES_MONEY(2000000, "20.000,00 €"),
          change: null,
          days_since_previous: null,
        },
        {
          valued_on: "31/12/2024",
          value: VEHICLES_MONEY(1800000, "18.000,00 €"),
          change: VEHICLES_MONEY(-200000, "-2.000,00 €"),
          days_since_previous: 365,
        },
        {
          valued_on: "31/12/2025",
          value: VEHICLES_MONEY(1550000, "15.500,00 €"),
          change: VEHICLES_MONEY(-250000, "-2.500,00 €"),
          days_since_previous: 365,
        },
        {
          valued_on: "30/11/2026",
          value: VEHICLES_MONEY(1400000, "14.000,00 €"),
          change: VEHICLES_MONEY(-150000, "-1.500,00 €"),
          days_since_previous: 334,
        },
      ],
      depreciation: VEHICLES_MONEY(600000, "6.000,00 €"),
      depreciation_percent: "-0.30",
      days: 1064,
      years: "2.913073237508555783709787817",
      average_linear_rate_per_year: VEHICLES_MONEY(205968, "2.059,68 €"),
      expected_sale: VEHICLES_MONEY(1400000, "14.000,00 €"),
      ownership_cost: VEHICLES_MONEY(600000, "6.000,00 €"),
      single_valuation: false,
    },
    {
      label: "Moto",
      section: "veicolo",
      purchase_on: "01/01/2024",
      purchase_value: VEHICLES_MONEY(500000, "5.000,00 €"),
      current_on: "30/11/2026",
      current_value: VEHICLES_MONEY(380000, "3.800,00 €"),
      points: [
        {
          valued_on: "01/01/2024",
          value: VEHICLES_MONEY(500000, "5.000,00 €"),
          change: null,
          days_since_previous: null,
        },
        {
          valued_on: "30/11/2026",
          value: VEHICLES_MONEY(380000, "3.800,00 €"),
          change: VEHICLES_MONEY(-120000, "-1.200,00 €"),
          days_since_previous: 1064,
        },
      ],
      depreciation: VEHICLES_MONEY(120000, "1.200,00 €"),
      depreciation_percent: "-0.24",
      days: 1064,
      years: "2.913073237508555783709787817",
      average_linear_rate_per_year: VEHICLES_MONEY(41194, "411,94 €"),
      expected_sale: VEHICLES_MONEY(380000, "3.800,00 €"),
      ownership_cost: VEHICLES_MONEY(120000, "1.200,00 €"),
      single_valuation: false,
    },
  ],
  other_goods: [],
  totals: {
    purchase: VEHICLES_MONEY(2500000, "25.000,00 €"),
    current: VEHICLES_MONEY(1780000, "17.800,00 €"),
    depreciation: VEHICLES_MONEY(720000, "7.200,00 €"),
    depreciation_percent: "-0.2880",
  },
  rule: "Deprezzamento da valutazioni datate inserite dall'utente: la curva unisce i soli valori registrati, senza stime di mercato. Il costo di possesso è il solo deprezzamento finora; i costi di gestione non sono collegabili a un bene e non sono inclusi. La vendita attesa è l'ultimo valore registrato, non una stima di mercato.",
  missing: [
    "I beni sono raggruppati per nome esatto: due beni con lo stesso nome si fondono in un'unica riga.",
    "Costi di gestione (carburante, assicurazione, manutenzione, bollo) non collegabili a un bene: il costo di possesso è il solo deprezzamento.",
  ],
  empty: false,
};

const VEHICLES_EMPTY: VehiclesDto = {
  as_of: "30/11/2026",
  base: "EUR",
  vehicles: [],
  other_goods: [],
  totals: {
    purchase: VEHICLES_MONEY(0, "0,00 €"),
    current: VEHICLES_MONEY(0, "0,00 €"),
    depreciation: VEHICLES_MONEY(0, "0,00 €"),
    depreciation_percent: null,
  },
  rule: "Deprezzamento da valutazioni datate inserite dall'utente: la curva unisce i soli valori registrati, senza stime di mercato. Il costo di possesso è il solo deprezzamento finora; i costi di gestione non sono collegabili a un bene e non sono inclusi. La vendita attesa è l'ultimo valore registrato, non una stima di mercato.",
  missing: ["Nessuna valutazione di veicoli o altri beni durevoli registrata."],
  empty: true,
};

export const VeicoliPieno = () => <VehiclesPreview data={VEHICLES_REPORT} />;
export const VeicoliVuoto = () => <VehiclesPreview data={VEHICLES_EMPTY} />;

function PENSION_MONEY(minor: number, text: string) {
  return { minor, currency: "EUR", text };
}

/**
 * Previdenza demo: golden §3 di `pension.rs` al 30/11/2026. TFR «TFR
 * maturato» 10.000,00 € (01/01/2024) → 17.300,00 €, crescita 7.300,00 €
 * (+73,00 %), tasso 2.505,94 €/anno su 1.064 giorni, variazioni
 * +2.400 / +2.700 / +2.200; fondo «Fondo pensione» 8.000,00 € → 10.400,00 €,
 * crescita 2.400,00 € (+30,00 %), tasso 823,87 €/anno; totali 18.000,00 /
 * 27.700,00 / 9.700,00 € (+53,89 %); pensione pubblica stimata 1.800,00
 * €/mese da 67 anni, inserita dall'utente nella simulazione FIRE.
 */
const PENSION_REPORT: PensionDto = {
  as_of: "30/11/2026",
  base: "EUR",
  tfr: [
    {
      label: "TFR maturato",
      section: "tfr",
      initial_on: "01/01/2024",
      initial_value: PENSION_MONEY(1000000, "10.000,00 €"),
      current_on: "30/11/2026",
      current_value: PENSION_MONEY(1730000, "17.300,00 €"),
      points: [
        {
          valued_on: "01/01/2024",
          value: PENSION_MONEY(1000000, "10.000,00 €"),
          change: null,
          days_since_previous: null,
        },
        {
          valued_on: "31/12/2024",
          value: PENSION_MONEY(1240000, "12.400,00 €"),
          change: PENSION_MONEY(240000, "2.400,00 €"),
          days_since_previous: 365,
        },
        {
          valued_on: "31/12/2025",
          value: PENSION_MONEY(1510000, "15.100,00 €"),
          change: PENSION_MONEY(270000, "2.700,00 €"),
          days_since_previous: 365,
        },
        {
          valued_on: "30/11/2026",
          value: PENSION_MONEY(1730000, "17.300,00 €"),
          change: PENSION_MONEY(220000, "2.200,00 €"),
          days_since_previous: 334,
        },
      ],
      growth: PENSION_MONEY(730000, "7.300,00 €"),
      growth_percent: "0.73",
      days: 1064,
      years: "2.913073237508555783709787817",
      average_linear_rate_per_year: PENSION_MONEY(250594, "2.505,94 €"),
      single_valuation: false,
    },
  ],
  pension_funds: [
    {
      label: "Fondo pensione",
      section: "fondo_pensione",
      initial_on: "01/01/2024",
      initial_value: PENSION_MONEY(800000, "8.000,00 €"),
      current_on: "30/11/2026",
      current_value: PENSION_MONEY(1040000, "10.400,00 €"),
      points: [
        {
          valued_on: "01/01/2024",
          value: PENSION_MONEY(800000, "8.000,00 €"),
          change: null,
          days_since_previous: null,
        },
        {
          valued_on: "31/12/2025",
          value: PENSION_MONEY(960000, "9.600,00 €"),
          change: PENSION_MONEY(160000, "1.600,00 €"),
          days_since_previous: 730,
        },
        {
          valued_on: "30/11/2026",
          value: PENSION_MONEY(1040000, "10.400,00 €"),
          change: PENSION_MONEY(80000, "800,00 €"),
          days_since_previous: 334,
        },
      ],
      growth: PENSION_MONEY(240000, "2.400,00 €"),
      growth_percent: "0.30",
      days: 1064,
      years: "2.913073237508555783709787817",
      average_linear_rate_per_year: PENSION_MONEY(82387, "823,87 €"),
      single_valuation: false,
    },
  ],
  totals: {
    initial: PENSION_MONEY(1800000, "18.000,00 €"),
    current: PENSION_MONEY(2770000, "27.700,00 €"),
    growth: PENSION_MONEY(970000, "9.700,00 €"),
    growth_percent: "0.5388888888888888888888888889",
  },
  public_pension: {
    monthly: PENSION_MONEY(180000, "1.800,00 €"),
    from_age: 67,
    source: "inserita dall'utente nella simulazione FIRE",
  },
  rule: "Previdenza e TFR da valutazioni datate inserite dall'utente: la curva unisce i soli valori registrati, senza stime né proiezioni. La crescita è la differenza fra l'ultimo e il primo valore registrato. La rivalutazione legale del TFR non è calcolata in questa versione. La pensione pubblica stimata, se presente, è il valore inserito dall'utente nella simulazione FIRE, mai un calcolo.",
  missing: [
    "I beni sono raggruppati per nome esatto: due beni con lo stesso nome si fondono in un'unica riga.",
    "Versamenti, rendimento e costi del fondo pensione non calcolabili in questa versione: non esiste alcuna fonte dati che li colleghi al fondo.",
    "Contributi pubblici non disponibili in questa versione: nessuna fonte dati.",
    "Rivalutazione legale del TFR non calcolata in questa versione: si mostrano solo i valori registrati e le variazioni fra punti.",
  ],
  empty: false,
};

const PENSION_EMPTY: PensionDto = {
  as_of: "30/11/2026",
  base: "EUR",
  tfr: [],
  pension_funds: [],
  totals: {
    initial: PENSION_MONEY(0, "0,00 €"),
    current: PENSION_MONEY(0, "0,00 €"),
    growth: PENSION_MONEY(0, "0,00 €"),
    growth_percent: null,
  },
  public_pension: null,
  rule: "Previdenza e TFR da valutazioni datate inserite dall'utente: la curva unisce i soli valori registrati, senza stime né proiezioni. La crescita è la differenza fra l'ultimo e il primo valore registrato. La rivalutazione legale del TFR non è calcolata in questa versione. La pensione pubblica stimata, se presente, è il valore inserito dall'utente nella simulazione FIRE, mai un calcolo.",
  missing: [
    "Nessuna valutazione di TFR o fondo pensione registrata.",
    "Pensione pubblica stimata non inserita: inserirla nella simulazione FIRE per vederla qui.",
  ],
  empty: true,
};

export const PrevidenzaPieno = () => <PensionPreview data={PENSION_REPORT} />;
export const PrevidenzaVuoto = () => <PensionPreview data={PENSION_EMPTY} />;

function CREDITS_MONEY(minor: number, text: string) {
  return { minor, currency: "EUR", text };
}

/**
 * Crediti demo: golden §3 di `credits.rs` al 30/11/2026. «Prestito a Marco»
 * 5.000,00 € (01/01/2025) → 1.000,00 €, variazione −4.000,00 € (−80,00 %),
 * tasso −2.093,12 €/anno su 698 giorni, variazioni −1.000 / −1.500 / −1.500;
 * «Anticipo fornitore» 2.000,00 € → 2.000,00 €, variazione 0 su 639 giorni;
 * totali 7.000,00 / 3.000,00 / −4.000,00 € (−57,14 %).
 */
const CREDITS_REPORT: CreditsDto = {
  as_of: "30/11/2026",
  base: "EUR",
  credits: [
    {
      label: "Anticipo fornitore",
      initial_on: "01/03/2025",
      initial_value: CREDITS_MONEY(200000, "2.000,00 €"),
      current_on: "30/11/2026",
      current_value: CREDITS_MONEY(200000, "2.000,00 €"),
      points: [
        {
          valued_on: "01/03/2025",
          value: CREDITS_MONEY(200000, "2.000,00 €"),
          change: null,
          days_since_previous: null,
        },
        {
          valued_on: "30/11/2026",
          value: CREDITS_MONEY(200000, "2.000,00 €"),
          change: CREDITS_MONEY(0, "0,00 €"),
          days_since_previous: 639,
        },
      ],
      change: CREDITS_MONEY(0, "0,00 €"),
      change_percent: "0",
      days: 639,
      years: "1.749486652977412731006160164",
      average_linear_rate_per_year: CREDITS_MONEY(0, "0,00 €"),
      single_valuation: false,
    },
    {
      label: "Prestito a Marco",
      initial_on: "01/01/2025",
      initial_value: CREDITS_MONEY(500000, "5.000,00 €"),
      current_on: "30/11/2026",
      current_value: CREDITS_MONEY(100000, "1.000,00 €"),
      points: [
        {
          valued_on: "01/01/2025",
          value: CREDITS_MONEY(500000, "5.000,00 €"),
          change: null,
          days_since_previous: null,
        },
        {
          valued_on: "30/06/2025",
          value: CREDITS_MONEY(400000, "4.000,00 €"),
          change: CREDITS_MONEY(-100000, "-1.000,00 €"),
          days_since_previous: 180,
        },
        {
          valued_on: "31/12/2025",
          value: CREDITS_MONEY(250000, "2.500,00 €"),
          change: CREDITS_MONEY(-150000, "-1.500,00 €"),
          days_since_previous: 184,
        },
        {
          valued_on: "30/11/2026",
          value: CREDITS_MONEY(100000, "1.000,00 €"),
          change: CREDITS_MONEY(-150000, "-1.500,00 €"),
          days_since_previous: 334,
        },
      ],
      change: CREDITS_MONEY(-400000, "-4.000,00 €"),
      change_percent: "-0.8",
      days: 698,
      years: "1.911019849418206707734428474",
      average_linear_rate_per_year: CREDITS_MONEY(-209312, "-2.093,12 €"),
      single_valuation: false,
    },
  ],
  totals: {
    initial: CREDITS_MONEY(700000, "7.000,00 €"),
    current: CREDITS_MONEY(300000, "3.000,00 €"),
    change: CREDITS_MONEY(-400000, "-4.000,00 €"),
    change_percent: "-0.5714285714285714285714285714",
  },
  rule: "Crediti da valutazioni datate inserite dall'utente: la curva unisce i soli valori registrati, senza stime di recuperabilità né proiezioni. La variazione è la differenza fra l'ultimo e il primo valore registrato; il rimborso si vede come riduzione del valore registrato. Oro, arte, collezioni, quote societarie e altri beni con valutazioni datate sono mostrati in Veicoli e beni durevoli.",
  missing: [
    "Oro, arte, collezioni, quote societarie e altri beni con valutazioni datate sono mostrati in Veicoli e beni durevoli; la distinzione fra queste categorie richiede una classificazione esplicita.",
    "Nessuna stima di recuperabilità: nessuna probabilità di incasso, nessuna svalutazione calcolata e nessuna scadenza attesa, perché il modello dati non registra debitore né scadenza.",
    "I crediti sono raggruppati per nome esatto: due crediti con lo stesso nome si fondono in un'unica riga.",
  ],
  empty: false,
};

const CREDITS_EMPTY: CreditsDto = {
  as_of: "30/11/2026",
  base: "EUR",
  credits: [],
  totals: {
    initial: CREDITS_MONEY(0, "0,00 €"),
    current: CREDITS_MONEY(0, "0,00 €"),
    change: CREDITS_MONEY(0, "0,00 €"),
    change_percent: null,
  },
  rule: "Crediti da valutazioni datate inserite dall'utente: la curva unisce i soli valori registrati, senza stime di recuperabilità né proiezioni. La variazione è la differenza fra l'ultimo e il primo valore registrato; il rimborso si vede come riduzione del valore registrato. Oro, arte, collezioni, quote societarie e altri beni con valutazioni datate sono mostrati in Veicoli e beni durevoli.",
  missing: [
    "Oro, arte, collezioni, quote societarie e altri beni con valutazioni datate sono mostrati in Veicoli e beni durevoli; la distinzione fra queste categorie richiede una classificazione esplicita.",
    "Nessuna stima di recuperabilità: nessuna probabilità di incasso, nessuna svalutazione calcolata e nessuna scadenza attesa, perché il modello dati non registra debitore né scadenza.",
    "Nessun credito registrato.",
  ],
  empty: true,
};

export const CreditiPieno = () => <CreditsPreview data={CREDITS_REPORT} />;
export const CreditiVuoto = () => <CreditsPreview data={CREDITS_EMPTY} />;

/**
 * Decumulo demo: golden A §3.1 della preparazione PIA-6 (capitale 300.000 €,
 * spesa 24.000 €, rendimento 4 %, inflazione 2 %, pensione 1.500 €/mese da
 * anno 6, orizzonte 30 anni): capitale finale 445.163,88 €, nessun
 * esaurimento; mini C (esaurimento anno 10); capitale vuoto.
 */
export const DecumuloPieno = () => (
  <DecumulationPreview data={DECUMULATION_GOLDEN_A} form={DECUMULATION_FORM_GOLDEN_A} />
);
export const DecumuloEsaurimento = () => (
  <DecumulationPreview
    data={DECUMULATION_DEPLETION}
    form={{
      ...DECUMULATION_FORM_GOLDEN_A,
      liquid: "20000,00",
      invested: "160000,00",
      pension: "20000,00",
      pension_monthly: "",
      pension_start_year: "",
      net_return_percent: "2",
      annuity_rate_percent: "",
    }}
  />
);
export const DecumuloVuoto = () => (
  <DecumulationPreview
    data={DECUMULATION_EMPTY}
    form={{
      ...DECUMULATION_FORM_GOLDEN_A,
      liquid: "0,00",
      invested: "0,00",
      pension: "0,00",
      pension_monthly: "",
      pension_start_year: "",
      horizon_years: 5,
      annuity_rate_percent: "",
    }}
  />
);

/**
 * Simulatore mutui demo: golden A §3.1 della preparazione PIA-7 (mutuo
 * 180.000 €, TAN 3,2 %, 240 mesi, posizione a 2026-11-30: residuo
 * 166.724,03 €, interessi che restano 52.817,23 €): estinzione parziale
 * 20.000 € a durata più corta (183 mesi, risparmio 14.034,32 €), surroga
 * 2,4 % a 216 mesi (risparmio netto 12.555,79 €, pareggio mese 24),
 * investire al 4 % (guadagno 21.039,50 €); mini D (surroga a 240 mesi:
 * rata più bassa ma risparmio netto solo 7.951,38 €); archivio vuoto.
 */
export const SimulatoreMutuiPieno = () => (
  <MortgageSimulatorPreview data={MORTGAGE_GOLDEN_A} form={MORTGAGE_FORM_GOLDEN_A} />
);
export const SimulatoreMutuiSurroga = () => (
  <MortgageSimulatorPreview data={MORTGAGE_SURROGA} form={MORTGAGE_FORM_SURROGA} />
);
export const SimulatoreMutuiVuoto = () => (
  <MortgageSimulatorPreview data={MORTGAGE_VUOTO} form={MORTGAGE_FORM_VUOTO} />
);

/**
 * Linea della vita demo: golden A §3.1 della preparazione PIA-8 (15 anni,
 * capitale 200.000 €, reddito 48.000 €, spesa 36.000 €, rendimento 4 %,
 * inflazione 2 %: pensionamento −30.000 €/anno da t=11, acquisto casa
 * −60.000 € a t=3, nascita figlio +6.000 €/anno da t=2, eredità +40.000 €
 * a t=8: finale 257.839,48 €, baseline 633.233,79 €, impatto −375.394,31 €);
 * mini D (capitale −250.000 € a t=1: scoperto 30.000,00 €, ricostruzione a
 * 53.504,95 € a t=5); archivio vuoto (baseline).
 */
export const LineaVitaPiena = () => <LifeLinePreview data={LIFELINE_GOLDEN_A} />;
export const LineaVitaAzzeramento = () => (
  <LifeLinePreview data={LIFELINE_AZZERAMENTO} />
);
export const LineaVitaVuota = () => <LifeLinePreview data={LIFELINE_VUOTO} />;

/**
 * Scenari «e se…» demo: golden A §3.1 della preparazione PIA-9 (tre shock
 * sul piano del golden A PIA-8: perdita di reddito −12.000 €/anno da t=5
 * per 3 anni, crollo −20 % a t=6 con recupero +50 % a t=8, inflazione +2 pp
 * da t=1: finale 127.153,89 € contro piano 257.839,48 €, impatto
 * −130.685,59 €, interazione +0,02 €); golden B (crollo −30 % a t=5 con
 * recupero +40 % a t=7 su base senza eventi: finale 553.078,47 €, impatto
 * −80.155,32 €); archivio vuoto (nessuno scenario salvato).
 */
export const ScenariPieni = () => <ScenariosPreview data={SCENARIO_GOLDEN_A} />;
export const ScenariCrollo = () => <ScenariosPreview data={SCENARIO_CROLLO} />;
export const ScenariVuoti = () => <ScenariosPreview data={SCENARIO_VUOTO} />;

/**
 * Riepilogo attività demo: golden A §15.1 (novembre 2026: ricavi 6.400,00 €,
 * costi 2.300,00 €, margine 4.100,00 €, margine % 64,06 %; incassi attesi
 * 3.810,00 € di cui 1.850,00 € scaduti; scadenze in arrivo saldo +1.190,00 €;
 * andamento 6 mesi totale margine 21.500,00 €); mese in perdita (golden D:
 * gennaio 2027, margine −650,00 €, margine % −54,17 %); archivio vuoto
 * (golden B: nessuna categoria taggata).
 */
export const AttivitaPiena = () => <ActivitySummaryPreview data={ACTIVITY_GOLDEN_A} />;
export const AttivitaInPerdita = () => <ActivitySummaryPreview data={ACTIVITY_IN_PERDITA} />;
export const AttivitaVuota = () => <ActivitySummaryPreview data={ACTIVITY_VUOTO} />;

/**
 * Registro documenti demo: golden A §15.2 (as_of 2026-11-30: emesso
 * 9.190,00 €, incassato 3.900,00 €, residuo 5.290,00 €, scaduto 1.850,00 €,
 * in scadenza 30 giorni 2.460,00 €, oltre 30 giorni 980,00 €; emesse in
 * novembre 3.440,00 €, incassate in novembre 2.400,00 €); archivio vuoto
 * (golden B: tutti 0).
 */
export const DocumentiPieni = () => <DocumentsPreview data={DOCUMENTS_GOLDEN_A} />;
export const DocumentiVuoti = () => <DocumentsPreview data={DOCUMENTS_VUOTO} />;

/**
 * Registro controparti demo: golden A §15.3 (as_of 2026-11-30: 6 clienti in
 * anagrafica, emesso 9.190,00 €, incassato 3.900,00 €, residuo 5.290,00 €,
 * scaduto 1.850,00 €, in scadenza 30 giorni 2.460,00 €, oltre 30 giorni
 * 980,00 €; quote del residuo Rossi 34,97 %, Bianchi 13,61 %, Verdi 23,44 %,
 * Azzurra 18,53 %, privato 9,45 %; anagrafica vuota (golden B: tutti 0).
 */
export const ClientiFornitoriPieni = () => (
  <CounterpartiesPreview data={COUNTERPARTIES_GOLDEN_A} />
);
export const ClientiFornitoriVuoti = () => (
  <CounterpartiesPreview data={COUNTERPARTIES_VUOTO} />
);

/**
 * Registro partite aperte demo: golden A §15.4 (as_of 2026-11-30: da
 * incassare 5.290,00 € su 5 partite, scaduto 1.850,00 €, in scadenza 30 giorni
 * 2.460,00 €, oltre 30 giorni 980,00 €; graduatoria Rossi 1.850,00 €
 * (34,97 %), Verdi 1.240,00 € (23,44 %), Azzurra 980,00 € (18,53 %), Bianchi
 * 720,00 € (13,61 %), privato 500,00 € (9,45 %); scadenzario 5 date, somma
 * 5.290,00 €; chiuse nel mese 1 (2026-0009, 2.400,00 €); lato da pagare 0;
 * archivio vuoto (golden B: tutti 0).
 */
export const IncassiPagamentiPieni = () => (
  <OpenItemsPreview data={OPEN_ITEMS_GOLDEN_A} />
);
export const IncassiPagamentiVuoti = () => (
  <OpenItemsPreview data={OPEN_ITEMS_VUOTO} />
);

/**
 * Report dell'Archivio demo: golden §22 — personalizzato 15/11–15/12/2026
 * (entrate 2.900,00 €, uscite 1.234,56 €, saldo 1.665,44 €, tasso 57,4 %;
 * patrimoniale 31/12/2026 netto 183.450,25 €, delta +14.330,25 € +8,47 %;
 * commercialista 2026: RL 100,00 €, RM 0,00 €, RW 600,00 €, imposte stimate
 * 27,20 € con regola non verificata); archivio vuoto (golden G6: tutti 0).
 */
export const ArchivioCassafortePiena = () => <DocumentVaultPreview data={VAULT_PIENA} />;
export const ArchivioCassaforteVuota = () => <DocumentVaultPreview data={VAULT_VUOTA} />;

export const ArchivioTrasferimentoPieno = () => (
  <ArchiveTransferPreview data={TRASFERIMENTO_PIENO} preview={ATTEPRIMA_PIENA} />
);
export const ArchivioTrasferimentoVuoto = () => (
  <ArchiveTransferPreview data={TRASFERIMENTO_VUOTO} preview={ATTEPRIMA_VUOTA} />
);

export const ArchivioCronologiaPiena = () => <ChronologyPreview data={CRONOLOGIA_PIENA} />;
export const ArchivioCronologiaVuota = () => <ChronologyPreview data={CRONOLOGIA_VUOTA} />;

export const RegoleInVigoreCatalogo = () => <TaxRulesPreview data={REGOLE_IN_VIGORE} />;

export const ScadenzeFiscaliPiene = () => <TaxDeadlinesPreview data={SCADENZE_FISCALI} />;

export const SpeseDetraibiliPiene = () => <DeductiblePreview data={DEDUCIBILI_PIENO} />;

export const ProvaSullaStoriaPiena = () => <BacktestPreview data={PROVA_STORICA} />;

export const CambiPieno = () => <CurrencyPreview data={CAMBI_PIENO} />;

export const RetePiena = () => <NetworkPreview data={RETE_PIENA} />;

/** Aspetto con scelte diverse dal predefinito: data ISO, numeri inglesi, testo grande. */
/** Archivio in chiaro, Privacy Mode accesa: la pagina dichiara cosa resta spento. */
export const SicurezzaInChiaro = () => (
  <Security
    security={{
      auto_lock_minutes: 15,
      privacy_mode: true,
      password_min_length: 8,
      encrypted: false,
      last_unlock_at: "2026-12-03T09:41:00Z",
    }}
    onSecurity={() => {}}
    privacy
    onPrivacy={() => {}}
    onLock={() => {}}
  />
);

export const AspettoAnteprima = () => (
  <Appearance
    theme="dark"
    onTheme={() => {}}
    density="compact"
    onDensity={() => {}}
    textSize="large"
    onTextSize={() => {}}
    dateStyle="iso"
    onDateStyle={() => {}}
    numberStyle="en"
    onNumberStyle={() => {}}
    locale="it"
  />
);

/** Scorciatoie con un tasto cambiato: il registro mostra la personalizzazione. */
export const ScorciatoieModificate = () => (
  <Shortcuts
    shortcuts={{ ...DEFAULT_SHORTCUTS, theme: "Ctrl+Shift+Y" }}
    onShortcuts={() => {}}
  />
);

export const InformazioniScheda = () => <About />;

export const SpeseDetraibiliVuote = () => <DeductiblePreview data={DEDUCIBILI_VUOTO} />;

export const RicercaPiena = () => <SearchPreview data={RICERCA_PIENA} />;
export const RicercaVuota = () => <SearchPreview data={RICERCA_VUOTA} />;
export const RicercaSenzaRisultati = () => <SearchPreview data={RICERCA_SENZA_RISULTATI} />;

export const ArchivioReportPieno = () => <ArchiveReportsPieno />;
export const ArchivioReportVuoto = () => <ArchiveReportsVuoto />;

/**
 * Profilo demo: risposte del golden DOMAIN §21.1 sul portafoglio demo
 * (verifica live del verbale INV-11: livello 5 Bilanciato, volatilità 20,2 %
 * sopra la fascia 13,0 %–17,0 %, peso azionario 63,1 % contro target 65,0 %,
 * scostamento −1,9 pp, esito scostamenti). La riga Azioni della tavola
 * riporta `current_weight` «63,0 %» (troncato): la pagina mostra il peso
 * effettivo una sola volta, nella sezione Coerenza («63,1 %», arrotondato).
 */
const PROFILE_QUESTIONS: ProfileDto["questions"] = [
  {
    id: "q01",
    dimension: "capacita",
    dimension_label: "Capacità di sostenere perdite",
    text: "Per quanto tempo puoi lasciare investito questo denaro senza averne bisogno?",
    options: [
      { text: "Meno di 1 anno", points: 0 },
      { text: "1–3 anni", points: 1 },
      { text: "3–10 anni", points: 2 },
      { text: "Oltre 10 anni", points: 3 },
    ],
  },
  {
    id: "q02",
    dimension: "capacita",
    dimension_label: "Capacità di sostenere perdite",
    text: "Quanti mesi di spese hai in liquidità disponibile?",
    options: [
      { text: "Meno di 1 mese", points: 0 },
      { text: "1–3 mesi", points: 1 },
      { text: "3–6 mesi", points: 2 },
      { text: "Oltre 6 mesi", points: 3 },
    ],
  },
  {
    id: "q03",
    dimension: "capacita",
    dimension_label: "Capacità di sostenere perdite",
    text: "Quale perdita sul patrimonio investito potresti sopportare senza cambiare i tuoi piani?",
    options: [
      { text: "Nessuna", points: 0 },
      { text: "Fino al 10 %", points: 1 },
      { text: "Fino al 25 %", points: 2 },
      { text: "Oltre il 25 %", points: 3 },
    ],
  },
  {
    id: "q04",
    dimension: "capacita",
    dimension_label: "Capacità di sostenere perdite",
    text: "Quanto è stabile il tuo reddito?",
    options: [
      { text: "Instabile o insufficiente", points: 0 },
      { text: "Variabile", points: 1 },
      { text: "Stabile", points: 2 },
      { text: "Stabile, con risparmio regolare", points: 3 },
    ],
  },
  {
    id: "q05",
    dimension: "propensione",
    dimension_label: "Propensione al rischio",
    text: "Se il tuo portafoglio perdesse il 10 % in un anno, cosa faresti?",
    options: [
      { text: "Venderei tutto", points: 0 },
      { text: "Venderei in parte", points: 1 },
      { text: "Terrei tutto", points: 2 },
      { text: "Comprerei ancora", points: 3 },
    ],
  },
  {
    id: "q06",
    dimension: "propensione",
    dimension_label: "Propensione al rischio",
    text: "E se perdesse il 20 %?",
    options: [
      { text: "Venderei tutto", points: 0 },
      { text: "Venderei in parte", points: 1 },
      { text: "Terrei tutto", points: 2 },
      { text: "Comprerei ancora", points: 3 },
    ],
  },
  {
    id: "q07",
    dimension: "propensione",
    dimension_label: "Propensione al rischio",
    text: "Quale coppia rendimento atteso / oscillazione sceglieresti?",
    options: [
      { text: "1 % con oscillazioni minime", points: 0 },
      { text: "3 % con oscillazioni moderate", points: 1 },
      { text: "5 % con oscillazioni ampie", points: 2 },
      { text: "7 % o più, con oscillazioni anche forti", points: 3 },
    ],
  },
  {
    id: "q08",
    dimension: "propensione",
    dimension_label: "Propensione al rischio",
    text: "In un calo dei mercati in passato, come ti sei comportato?",
    options: [
      { text: "Non ho mai investito", points: 0 },
      { text: "Ho venduto", points: 1 },
      { text: "Ho tenuto", points: 2 },
      { text: "Ho comprato", points: 3 },
    ],
  },
  {
    id: "q09",
    dimension: "conoscenza",
    dimension_label: "Conoscenza ed esperienza",
    text: "Quali strumenti hai già usato?",
    options: [
      { text: "Nessuno", points: 0 },
      { text: "Conto deposito o obbligazioni", points: 1 },
      { text: "Fondi o ETF", points: 2 },
      { text: "Azioni o derivati", points: 3 },
    ],
  },
  {
    id: "q10",
    dimension: "conoscenza",
    dimension_label: "Conoscenza ed esperienza",
    text: "Da quanti anni investi?",
    options: [
      { text: "Non ho mai investito", points: 0 },
      { text: "Meno di 2 anni", points: 1 },
      { text: "2–5 anni", points: 2 },
      { text: "Oltre 5 anni", points: 3 },
    ],
  },
  {
    id: "q11",
    dimension: "conoscenza",
    dimension_label: "Conoscenza ed esperienza",
    text: "Quali nozioni conosci?",
    options: [
      { text: "Nessuna", points: 0 },
      { text: "Diversificazione", points: 1 },
      { text: "Rischio/rendimento e inflazione", points: 2 },
      { text: "Duration, volatilità, derivati", points: 3 },
    ],
  },
  {
    id: "q12",
    dimension: "obiettivo",
    dimension_label: "Obiettivo",
    text: "Qual è l'obiettivo principale di questi investimenti?",
    options: [
      { text: "Preservazione", points: 0 },
      { text: "Reddito", points: 1 },
      { text: "Crescita", points: 2 },
      { text: "Speculazione", points: 3 },
    ],
  },
];

const PROFILE_ASSUMPTIONS = [
  "Punteggio cliente = minimo fra tolleranza dichiarata, capacità finanziaria, orizzonte, obiettivo e conoscenze. Scala 1–7: assunzione del motore, non SRI del KID.",
  "Capacità finanziaria = 45% perdita sopportabile/patrimonio, 20% mesi di liquidità, 15% tasso di risparmio, 20% orizzonte. Soglie: 5/10/15/25/35/50%, 1/3/6/9/12 mesi e tasso di risparmio 0/10/20/30%.",
  "Allocazione target per classe: 1) 10/85/5, 2) 20/75/5, 3) 35/60/5, 4) 50/45/5, 5) 65/30/5, 6) 80/15/5, 7) 95/0/5 (Azioni/Obbligazioni/Altro). Assunzione dichiarata.",
  "Perdita teorica = perdita di scenario per classe di rischio (1%–100%) applicata ai valori reali; a orizzonte 0 è 0. Non è una perdita massima legale né una previsione.",
  "Le classi di rischio degli strumenti derivano dall'anagrafica: asset_class, poi nome anagrafico solo per parole esplicite (azionario/obbligazionario/monetario), poi il tipo se sufficiente. Una classe non riconosciuta resta non classificata.",
  "Riferimenti: Direttiva 2014/65/UE art. 25(2); Reg. delegato (UE) 2017/565 artt. 54–55; ESMA35-43-3172.",
];

const PROFILE_RULE =
  "Questionario di autovalutazione in stile MiFID II, versione 1: 12 domande, 4 opzioni ciascuna (0–3 punti). Punteggio per dimensione = 1 + arrotondamento di (6 × punti / massimo), scala 1–7. Il livello del profilo è il minimo fra tolleranza (propensione), capacità finanziaria, orizzonte, obiettivo e conoscenze, calcolato dal motore MiFID esistente. Fasce di volatilità e soglie di scostamento sono assunzioni dichiarate del motore, non lo SRI del KID.";

const PROFILE_DISCLAIMER =
  "Autovalutazione, non valutazione di adeguatezza o appropriatezza svolta da un intermediario. Il profilo descrive, non consiglia: non contiene indicazioni di acquisto o vendita.";

const PROFILE_REPORT: ProfileDto = {
  as_of: "30/11/2026",
  questionnaire_version: 1,
  questions: PROFILE_QUESTIONS,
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
      current_value: PERFORMANCE_MONEY(1682100, "16.821,00 €"),
      target_value: PERFORMANCE_MONEY(1733940, "17.339,40 €"),
      drift: "-1,9%",
    },
    {
      label: "Obbligazioni",
      current_weight: "36,9%",
      target_weight: "30,0%",
      current_value: PERFORMANCE_MONEY(985500, "9.855,00 €"),
      target_value: PERFORMANCE_MONEY(800280, "8.002,80 €"),
      drift: "6,9%",
    },
    {
      label: "Altro",
      current_weight: "0,0%",
      target_weight: "5,0%",
      current_value: PERFORMANCE_MONEY(0, "0,00 €"),
      target_value: PERFORMANCE_MONEY(133380, "1.333,80 €"),
      drift: "-5,0%",
    },
  ],
  max_theoretical_loss: PERFORMANCE_MONEY(806220, "8.062,20 €"),
  max_loss_ratio: "30,2%",
  loss_capacity: PERFORMANCE_MONEY(9543076, "95.430,76 €"),
  liquidity_months: "20,0 mesi",
  assumptions: PROFILE_ASSUMPTIONS,
  missing: [],
  rule: PROFILE_RULE,
  disclaimer: PROFILE_DISCLAIMER,
};

const PROFILE_HISTORY: ProfileHistoryDto = {
  latest: {
    id: "profilo-2026-11-30",
    questionnaire_version: 1,
    completed_on: "30/11/2026",
    answers: [3, 3, 3, 2, 2, 2, 2, 2, 2, 2, 2, 2].map((option_index, index) => ({
      question_id: `q${String(index + 1).padStart(2, "0")}`,
      option_index,
    })),
    profile_level: 5,
    profile_label: "Bilanciato",
  },
  responses: [
    {
      id: "profilo-2026-11-30",
      questionnaire_version: 1,
      completed_on: "30/11/2026",
      answers: [3, 3, 3, 2, 2, 2, 2, 2, 2, 2, 2, 2].map((option_index, index) => ({
        question_id: `q${String(index + 1).padStart(2, "0")}`,
        option_index,
      })),
      profile_level: 5,
      profile_label: "Bilanciato",
    },
  ],
  next_review_on: "30/11/2027",
  review_due: false,
};

/**
 * Profilo vuoto: questionario tutto a 0 (livello 1 Prudente) e portafoglio
 * senza misure calcolabili — coerenza non verificabile, storico assente.
 * Stato sintetico per la matrice visuale, non un golden del motore.
 */
const PROFILE_EMPTY: ProfileDto = {
  ...PROFILE_REPORT,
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
  client_components: [
    {
      key: "capacita_perdita",
      label: "Capacità di sopportare perdite",
      score: 2,
      detail: "0,00 € su patrimonio netto 190.861,53 €.",
    },
    {
      key: "conoscenze",
      label: "Conoscenze/esperienze",
      score: 3,
      detail: "media 0,00/4; tetto al profilo 3/7.",
    },
    {
      key: "liquidita",
      label: "Riserva di liquidità",
      score: 7,
      detail: "20,0 mesi di spese correnti.",
    },
    { key: "obiettivo", label: "Obiettivo dichiarato", score: 2, detail: "Preservazione; tetto 2/7." },
    { key: "orizzonte", label: "Orizzonte temporale", score: 1, detail: "0 anni dichiarati." },
    {
      key: "reddito",
      label: "Reddito e risparmio",
      score: 6,
      detail: "reddito 32.000,00 € e spese 23.960,25 €: tasso di risparmio 25,1%.",
    },
    {
      key: "tolleranza",
      label: "Tolleranza al rischio dichiarata",
      score: 1,
      detail: "1/7, usata come tetto di volontà.",
    },
  ],
  target_allocation: [
    {
      label: "Azioni",
      current_weight: "0,0%",
      target_weight: "10,0%",
      current_value: PERFORMANCE_MONEY(0, "0,00 €"),
      target_value: PERFORMANCE_MONEY(0, "0,00 €"),
      drift: "0,0%",
    },
    {
      label: "Obbligazioni",
      current_weight: "0,0%",
      target_weight: "85,0%",
      current_value: PERFORMANCE_MONEY(0, "0,00 €"),
      target_value: PERFORMANCE_MONEY(0, "0,00 €"),
      drift: "0,0%",
    },
    {
      label: "Altro",
      current_weight: "0,0%",
      target_weight: "5,0%",
      current_value: PERFORMANCE_MONEY(0, "0,00 €"),
      target_value: PERFORMANCE_MONEY(0, "0,00 €"),
      drift: "0,0%",
    },
  ],
  max_theoretical_loss: null,
  max_loss_ratio: null,
  loss_capacity: PERFORMANCE_MONEY(0, "0,00 €"),
  liquidity_months: "20,0 mesi",
  missing: [
    "Volatilità non calcolabile: meno di 6 mesi di rendimenti nel portafoglio.",
    "Peso azionario non calcolabile: nessuna fetta «Azioni» nell'allocazione per classe.",
    "Nessuna posizione valorizzata: l'allocazione non è calcolabile.",
  ],
};

export const ProfiloPieno = () => <ProfilePreview data={PROFILE_REPORT} history={PROFILE_HISTORY} />;
export const ProfiloVuoto = () => <ProfilePreview data={PROFILE_EMPTY} history={null} />;

/**
 * Ribilanciamento demo: valori letti dal vivo dal dev server (archivio demo,
 * `as_of` 30/11/2026, target 60/40 salvati, versamento 10.000 €) e
 * trascritti tali e quali — stessi numeri della verifica del verbale INV-10.
 * Scostamenti di ±3,06 punti: nessuna riga oltre la soglia di 5 punti.
 */
const REBALANCE_REPORT: RebalanceDto = {
  as_of: "30/11/2026",
  base: "EUR",
  total_value: PERFORMANCE_MONEY(2667600, "26.676,00 €"),
  total_after: PERFORMANCE_MONEY(3667600, "36.676,00 €"),
  contribution: PERFORMANCE_MONEY(1000000, "10.000,00 €"),
  lines: [
    {
      label: "Azioni",
      current: PERFORMANCE_MONEY(1682100, "16.821,00 €"),
      current_weight: "0.6305668016194331983805668016",
      target_weight: "0.6",
      target_now: PERFORMANCE_MONEY(1600560, "16.005,60 €"),
      drift: PERFORMANCE_MONEY(81540, "815,40 €"),
      drift_points: "0.0305668016194331983805668016",
      flagged: false,
      add: PERFORMANCE_MONEY(518460, "5.184,60 €"),
      weight_after: "0.60",
      buy_full: PERFORMANCE_MONEY(0, "0,00 €"),
      sell_full: PERFORMANCE_MONEY(81540, "815,40 €"),
    },
    {
      label: "Obbligazioni",
      current: PERFORMANCE_MONEY(985500, "9.855,00 €"),
      current_weight: "0.3694331983805668016194331984",
      target_weight: "0.4",
      target_now: PERFORMANCE_MONEY(1067040, "10.670,40 €"),
      drift: PERFORMANCE_MONEY(-81540, "-815,40 €"),
      drift_points: "-0.0305668016194331983805668016",
      flagged: false,
      add: PERFORMANCE_MONEY(481540, "4.815,40 €"),
      weight_after: "0.40",
      buy_full: PERFORMANCE_MONEY(81540, "815,40 €"),
      sell_full: PERFORMANCE_MONEY(0, "0,00 €"),
    },
  ],
  targets: [
    { label: "Azioni", weight: "0.6" },
    { label: "Obbligazioni", weight: "0.4" },
  ],
  available_classes: ["Azioni", "Obbligazioni"],
  empty: false,
  targets_missing: false,
  rule: "Valori attuali per classe dall'allocazione alla data (look-through dove dichiarato). Scostamento = valore attuale − target sul totale attuale, in euro e in punti percentuali. «Dove destinare i prossimi X €» riempie progressivamente i sottopesi con il solo versamento, senza vendere; il ribilanciamento completo mostra quanto comprare o vendere per tornare al target sul totale attuale. Le classi senza target hanno peso target zero; le classi con target ma senza posizioni compaiono con valore zero. Solo calcolo: non è un ordine di acquisto o vendita.",
  missing: [],
};

/**
 * Ribilanciamento vuoto: portafoglio vuoto con versamento 10.000 € e target
 * 60/40 salvati — il versamento si alloca 6.000/4.000 verso i target, il
 * ribilanciamento completo resta zero. Numeri del test del motore
 * `empty_portfolio_allocates_only_the_contribution`, non un golden di
 * dominio.
 */
const REBALANCE_EMPTY: RebalanceDto = {
  as_of: "30/11/2026",
  base: "EUR",
  total_value: PERFORMANCE_MONEY(0, "0,00 €"),
  total_after: PERFORMANCE_MONEY(1000000, "10.000,00 €"),
  contribution: PERFORMANCE_MONEY(1000000, "10.000,00 €"),
  lines: [
    {
      label: "Azioni",
      current: PERFORMANCE_MONEY(0, "0,00 €"),
      current_weight: "0",
      target_weight: "0.6",
      target_now: PERFORMANCE_MONEY(0, "0,00 €"),
      drift: PERFORMANCE_MONEY(0, "0,00 €"),
      drift_points: "-0.6",
      flagged: true,
      add: PERFORMANCE_MONEY(600000, "6.000,00 €"),
      weight_after: "0.6",
      buy_full: PERFORMANCE_MONEY(0, "0,00 €"),
      sell_full: PERFORMANCE_MONEY(0, "0,00 €"),
    },
    {
      label: "Obbligazioni",
      current: PERFORMANCE_MONEY(0, "0,00 €"),
      current_weight: "0",
      target_weight: "0.4",
      target_now: PERFORMANCE_MONEY(0, "0,00 €"),
      drift: PERFORMANCE_MONEY(0, "0,00 €"),
      drift_points: "-0.4",
      flagged: true,
      add: PERFORMANCE_MONEY(400000, "4.000,00 €"),
      weight_after: "0.4",
      buy_full: PERFORMANCE_MONEY(0, "0,00 €"),
      sell_full: PERFORMANCE_MONEY(0, "0,00 €"),
    },
  ],
  targets: [
    { label: "Azioni", weight: "0.6" },
    { label: "Obbligazioni", weight: "0.4" },
  ],
  available_classes: [],
  empty: true,
  targets_missing: false,
  rule: "Valori attuali per classe dall'allocazione alla data (look-through dove dichiarato). Scostamento = valore attuale − target sul totale attuale, in euro e in punti percentuali. «Dove destinare i prossimi X €» riempie progressivamente i sottopesi con il solo versamento, senza vendere; il ribilanciamento completo mostra quanto comprare o vendere per tornare al target sul totale attuale. Le classi senza target hanno peso target zero; le classi con target ma senza posizioni compaiono con valore zero. Solo calcolo: non è un ordine di acquisto o vendita.",
  missing: [],
};

export const RibilanciamentoPieno = () => <RebalancePreview data={REBALANCE_REPORT} />;
export const RibilanciamentoVuoto = () => <RebalancePreview data={REBALANCE_EMPTY} />;

const INCOME_REPORT: PassiveIncomeDto = {
  trailing: money(320_000, "3.200,00 €"),
  monthly_average: money(26_666, "266,66 €"),
  forecast_12m: money(320_000, "3.200,00 €"),
  forecast_basis: "history",
  yield_on_cost: "12,9%",
  current_yield: "11,9%",
  instruments: [
    {
      security_id: "etf",
      name: "ETF globale azionario",
      kind_label: "ETF",
      trailing_income: money(182_000, "1.820,00 €"),
      cost: money(1_494_000, "14.940,00 €"),
      market_value: money(1_682_100, "16.821,00 €"),
      yield_on_cost: "12,2%",
      current_yield: "10,8%",
      event_count: 4,
    },
    {
      security_id: "bond",
      name: "Obbligazione governativa",
      kind_label: "Obbligazione",
      trailing_income: money(120_000, "1.200,00 €"),
      cost: money(985_500, "9.855,00 €"),
      market_value: money(985_500, "9.855,00 €"),
      yield_on_cost: "12,2%",
      current_yield: "12,2%",
      event_count: 2,
    },
  ],
  calendar: [
    {
      date: "2026-02-15",
      label: "ETF globale azionario",
      kind: "dividend",
      kind_label: "Dividendo",
      gross: money(48_000, "480,00 €"),
      scheduled: false,
      security_id: "etf",
    },
    {
      date: "2026-04-15",
      label: "Obbligazione governativa",
      kind: "coupon",
      kind_label: "Cedola",
      gross: money(60_000, "600,00 €"),
      scheduled: false,
      security_id: "bond",
    },
    {
      date: "2027-06-15",
      label: "Obbligazione governativa",
      kind: "coupon",
      kind_label: "Cedola",
      gross: money(60_000, "600,00 €"),
      scheduled: true,
      security_id: "bond",
    },
    {
      date: "2027-11-15",
      label: "ETF globale azionario",
      kind: "dividend",
      kind_label: "Dividendo",
      gross: money(50_000, "500,00 €"),
      scheduled: true,
      security_id: "etf",
    },
  ],
  missing_fx: [],
};

const INCOME_SCHEDULED: PassiveIncomeDto = {
  ...INCOME_REPORT,
  forecast_12m: money(385_000, "3.850,00 €"),
  forecast_basis: "scheduled",
};

const INCOME_EMPTY: PassiveIncomeDto = {
  trailing: money(0, "0,00 €"),
  monthly_average: money(0, "0,00 €"),
  forecast_12m: money(0, "0,00 €"),
  forecast_basis: "history",
  yield_on_cost: null,
  current_yield: null,
  instruments: [],
  calendar: [],
  missing_fx: [],
};

export const RedditoProgrammato = () => <InvestmentIncomePreview data={INCOME_SCHEDULED} />;
export const RedditoVuoto = () => <InvestmentIncomePreview data={INCOME_EMPTY} />;

/** PAT-1 senza attività né passività: la pagina dichiara il vuoto. */
export const PatrimonioVuoto = () => {
  const zero = money(0, "0,00 €");
  const wealth: WealthDto = {
    ...demo.wealth,
    net_worth: {
      ...demo.wealth.net_worth,
      liquid: zero,
      invested: zero,
      other_assets: zero,
      assets: zero,
      liabilities: zero,
      net: zero,
    },
    assets: [],
    history: demo.wealth.history.map((point) => ({
      ...point,
      net: zero,
      real_net: zero,
      liquid: zero,
      invested: zero,
      other_assets: zero,
      assets: zero,
      liabilities: zero,
      asset_items: [],
    })),
  };
  return <WealthPreview wealth={wealth} />;
};

/** PAT-6 senza prestiti in archivio: la pagina dichiara il vuoto. */
export const DebitiVuoto = () => {
  const zero = money(0, "0,00 €");
  const debts: DebtsDto = {
    as_of: "2026-11-30",
    debts: [],
    total_outstanding: zero,
    total_monthly: zero,
    total_interest_remaining: zero,
    open_count: 0,
    closed_count: 0,
    selected: null,
    empty: true,
    rule: "residuo = capitale meno la quota capitale delle rate scadute; rata pagata quando la scadenza non supera la data scelta",
    missing: [],
  };
  return <DebtsView data={debts} embedded={false} />;
};
