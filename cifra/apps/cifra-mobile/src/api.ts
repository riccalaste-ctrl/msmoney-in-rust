// Unico punto in cui il webview parla con il core Rust tramite i comandi Tauri.
// Fuori da Tauri (anteprima nel browser di sviluppo) risponde il mock in
// memoria: la build di produzione non lo contiene.
import { invoke as tauriInvoke } from "@tauri-apps/api/core";
import { mockInvoke } from "./mock";

const demo = import.meta.env.DEV && !("__TAURI_INTERNALS__" in window);
const invoke: typeof tauriInvoke = demo ? (mockInvoke as typeof tauriInvoke) : tauriInvoke;

export const demoMode = demo;

export interface VaultStatus {
  exists: boolean;
  unlocked: boolean;
  path: string;
  capture_public: string | null;
}

export interface EventView {
  id: string;
  amount_minor: number;
  currency: string;
  merchant: string | null;
  source: string;
  state: string;
  occurred_at: string;
}

export interface IssueView {
  file: string;
  reason: string;
}

export interface QueueView {
  events: EventView[];
  issues: IssueView[];
}

export interface Account {
  id: string;
  name: string;
  kind: string;
  currency: string;
  balance_minor: number;
}

export interface Category {
  id: string;
  name: string;
  kind: string;
  total_minor: number;
}

export type TxKind = "expense" | "income" | "transfer" | "opening";

export interface Tx {
  id: string;
  date: string;
  amount_minor: number;
  currency: string;
  merchant: string | null;
  memo: string;
  account_id: string;
  account_name: string;
  category_id: string | null;
  category_name: string | null;
  kind: TxKind;
  transfer_account_id: string | null;
  transfer_account_name: string | null;
}

export interface TxInput {
  date: string;
  amount_minor: number;
  account_id: string;
  category_id?: string | null;
  merchant?: string | null;
  memo?: string | null;
  kind: "expense" | "income" | "transfer" | "opening";
  transfer_account_id?: string | null;
}

export interface Summary {
  income_minor: number;
  expense_minor: number;
  net_minor: number;
  categories: Category[];
}

export interface TrendPoint {
  month: string;
  income_minor: number;
  expense_minor: number;
}

export interface Budget {
  category_id: string;
  category_name: string;
  amount_minor: number;
  spent_minor: number;
}

/** Tutto il mese in una sola risposta: un solo viaggio webview ↔ Rust. */
export interface MonthView {
  transactions: Tx[];
  summary: Summary;
  categories: Category[];
  budgets: Budget[];
}

export function vaultStatus(): Promise<VaultStatus> {
  return invoke<VaultStatus>("vault_status");
}

export function createVault(password: string): Promise<string> {
  return invoke<string>("create_vault", { password });
}

export function unlockVault(password: string): Promise<void> {
  return invoke<void>("unlock_vault", { password });
}

export function lockVault(): Promise<void> {
  return invoke<void>("lock_vault");
}

export function pendingEvents(): Promise<QueueView> {
  return invoke<QueueView>("pending_events");
}

export function ackEvent(id: string): Promise<void> {
  return invoke<void>("ack_event", { id });
}

export function accounts(): Promise<Account[]> {
  return invoke<Account[]>("ledger_accounts");
}

export function accountAdd(name: string, openingMinor: number): Promise<void> {
  return invoke<void>("ledger_account_add", { name, openingMinor });
}

export function accountRename(id: string, name: string): Promise<void> {
  return invoke<void>("ledger_account_rename", { id, name });
}

export function accountDelete(id: string): Promise<void> {
  return invoke<void>("ledger_account_delete", { id });
}

export function categoryAdd(name: string, kind: "expense" | "income"): Promise<void> {
  return invoke<void>("ledger_category_add", { name, kind });
}

export function categoryDelete(id: string): Promise<void> {
  return invoke<void>("ledger_category_delete", { id });
}

export function month(
  from: string,
  to: string,
  search?: string,
  accountId?: string,
): Promise<MonthView> {
  return invoke<MonthView>("ledger_month", {
    from,
    to,
    search: search?.trim() ? search : null,
    accountId: accountId ?? null,
  });
}

/** Cerca in tutto l'archivio, non solo nel mese aperto. */
export function searchTransactions(query: string, accountId?: string): Promise<Tx[]> {
  return invoke<Tx[]>("ledger_search", { query, accountId: accountId || null });
}

export function transactionAdd(input: TxInput): Promise<void> {
  return invoke<void>("ledger_transaction_add", { input });
}

export function transactionUpdate(id: string, input: TxInput): Promise<void> {
  return invoke<void>("ledger_transaction_update", { id, input });
}

export function transactionDelete(id: string): Promise<void> {
  return invoke<void>("ledger_transaction_delete", { id });
}

export function transactionImport(inputs: TxInput[]): Promise<number> {
  return invoke<number>("ledger_transaction_import", { inputs });
}

export function trend(months: number): Promise<TrendPoint[]> {
  return invoke<TrendPoint[]>("ledger_trend", { months });
}

export function budgetSet(categoryId: string, month: string, amountMinor: number): Promise<void> {
  return invoke<void>("ledger_budget_set", { categoryId, month, amountMinor });
}

/* ---------- analisi (stessi motori del desktop) ---------- */

export interface FireInput {
  current_age: number;
  independence_age: number;
  final_age: number;
  initial_minor: number;
  annual_contribution_minor: number;
  annual_expenses_minor: number;
  pension_monthly_minor: number;
  pension_age: number;
  buffer_years: number;
  equity_share: number;
  cost_basis_share: number;
  capital_gain_tax: number;
  annual_wealth_tax: number;
  withdrawal_fee: number;
  pension_tax: number;
  inflation: number;
  expected_equity_return: number;
  equity_volatility: number;
  expected_bond_return: number;
  bond_volatility: number;
  withdrawal_rate: number;
  scenarios: number;
  seed: number;
}

export interface FirePath {
  age: number;
  median_minor: number;
  p10_minor: number;
  p90_minor: number;
  survival: number;
}

export interface FireResult {
  success_probability: number;
  success_ci95_low: number;
  success_ci95_high: number;
  fire_number_minor: number;
  fire_reached_probability: number;
  p10_final_nominal_minor: number;
  p50_final_nominal_minor: number;
  p90_final_nominal_minor: number;
  p10_final_minor: number;
  p50_final_minor: number;
  p90_final_minor: number;
  p10_at_independence_minor: number;
  p50_at_independence_minor: number;
  p90_at_independence_minor: number;
  fire_number_at_independence_minor: number;
  sustainable_monthly_withdrawal_minor: number;
  required_capital_at_independence_minor: number;
  funding_gap_minor: number;
  median_years_to_fire: number | null;
  median_fire_age: number | null;
  median_depletion_age: number | null;
  years_to_independence: number;
  paths: FirePath[];
  scenarios: number;
  seed: number;
  disclaimer: string;
}

export interface MonteCarloInput {
  initial_minor: number;
  monthly_contribution_minor: number;
  years: number;
  expected_return: number;
  volatility: number;
  inflation: number;
  target_minor: number;
  scenarios: number;
  seed: number;
}

export interface MonteCarloResult {
  p10_minor: number;
  p50_minor: number;
  p90_minor: number;
  success_probability: number;
  success_ci95_low: number;
  success_ci95_high: number;
  scenarios: number;
  seed: number;
  disclaimer: string;
}

export interface BondInput {
  name: string;
  isin: string | null;
  nominal_minor: number;
  purchase_price_per_100: number;
  coupon_rate: number;
  frequency: number;
  ytm: number;
  maturity: string;
}

export interface BondLadderInput {
  settlement: string;
  positions: BondInput[];
  shock_bp: number;
}

export interface BondRow {
  name: string;
  isin: string | null;
  maturity: string;
  nominal_minor: number;
  book_value_minor: number;
  market_value_minor: number;
  clean_market_value_minor: number;
  accrued_interest_minor: number;
  market_value_after_shock_minor: number;
  pnl_minor: number;
  pnl_percent: number;
  macaulay_duration: number;
  modified_duration: number;
}

export interface BondRung {
  year: number;
  positions: number;
  nominal_minor: number;
  market_value_minor: number;
  nominal_share: number;
}

export interface BondLadderResult {
  rows: BondRow[];
  nominal_total_minor: number;
  book_total_minor: number;
  market_total_minor: number;
  monthly_coupon_minor: number;
  forward_coupon_minor: number;
  weighted_duration: number;
  weighted_modified_duration: number;
  dv01_minor: number;
  rungs: BondRung[];
  missing_years: number[];
  warnings: string[];
  shock_bp: number;
  disclaimer: string;
}

export interface MortgageInput {
  principal_minor: number;
  annual_rate: number;
  months: number;
  start: string;
}

export interface MortgageRow {
  index: number;
  due_on: string;
  payment_minor: number;
  interest_minor: number;
  principal_minor: number;
  balance_minor: number;
}

export interface MortgageResult {
  payment_minor: number;
  total_interest_minor: number;
  total_paid_minor: number;
  months: number;
  rows: MortgageRow[];
}

export function analyticsFire(input: FireInput): Promise<FireResult> {
  return invoke<FireResult>("analytics_fire", { input });
}

export function analyticsMonteCarlo(input: MonteCarloInput): Promise<MonteCarloResult> {
  return invoke<MonteCarloResult>("analytics_montecarlo", { input });
}

export function analyticsBondLadder(input: BondLadderInput): Promise<BondLadderResult> {
  return invoke<BondLadderResult>("analytics_bond_ladder", { input });
}

export function analyticsMortgage(input: MortgageInput): Promise<MortgageResult> {
  return invoke<MortgageResult>("analytics_mortgage", { input });
}

/* ---------- pianificazione e investimenti ---------- */

export interface GrowthInput {
  initial_minor: number;
  monthly_minor: number;
  annual_rate_pct: number;
  inflation_pct: number;
  years: number;
}

export interface GrowthRow {
  year: number;
  deposited_minor: number;
  balance_minor: number;
  real_balance_minor: number;
  interest_minor: number;
  real_interest_minor: number;
}

export interface GrowthResult {
  rows: GrowthRow[];
  final_minor: number;
  final_real_minor: number;
  deposited_minor: number;
  interest_minor: number;
  interest_real_minor: number;
  multiplier_nominal: number;
  multiplier_real: number;
  effective_annual_pct: number;
  doubling_years: number | null;
  doubling_years_real: number | null;
  purchasing_power_loss_pct: number;
  rule: string;
  missing: string[];
}

export interface PensionValuationInput {
  kind: "tfr" | "pension";
  label: string;
  valued_on: string;
  value_minor: number;
}

export interface PensionInput {
  as_of: string;
  valuations: PensionValuationInput[];
  public_pension_minor: number;
  public_pension_age: number;
}

export interface PensionPoint {
  valued_on: string;
  value_minor: number;
  change_minor: number | null;
}

export interface PensionHolding {
  label: string;
  section: string;
  initial_on: string;
  initial_minor: number;
  current_on: string;
  current_minor: number;
  growth_minor: number;
  growth_percent: number | null;
  points: PensionPoint[];
  days: number;
  years: number | null;
  average_linear_rate_per_year_minor: number | null;
  single_valuation: boolean;
}

export interface PensionTotalsDto {
  initial_minor: number;
  current_minor: number;
  growth_minor: number;
  growth_percent: number | null;
}

export interface PensionResult {
  tfr: PensionHolding[];
  pension_funds: PensionHolding[];
  totals: PensionTotalsDto;
  public_pension_monthly_minor: number | null;
  public_pension_age: number | null;
  rule: string;
  missing: string[];
  empty: boolean;
}

export interface LifeEventInput {
  name: string;
  effect: "income" | "spending" | "capital";
  recurrence: "once" | "recurring";
  amount_minor: number;
  starts_on: string;
  ends_on: string | null;
}

export interface LifeLineInput {
  as_of: string;
  initial_minor: number;
  income_minor: number;
  spending_minor: number;
  net_return: number;
  inflation: number;
  horizon_years: number;
  events: LifeEventInput[];
}

export interface LifeYear {
  year: number;
  calendar_year: number;
  start_minor: number;
  income_minor: number;
  spending_minor: number;
  total_return_minor: number;
  capital_events_minor: number;
  end_minor: number;
  shortfall_minor: number;
}

export interface LifeLineResult {
  years: LifeYear[];
  income_total_minor: number;
  spending_total_minor: number;
  return_total_minor: number;
  capital_events_total_minor: number;
  shortfall_total_minor: number;
  final_capital_minor: number;
  baseline_final_minor: number;
  impact_minor: number;
  first_below_baseline_year: number | null;
  depletion_year: number | null;
  excluded_count: number;
  rule: string;
  missing: string[];
  empty: boolean;
}

export interface ScenarioInput {
  base: LifeLineInput;
  preset: number;
}

export interface ScenarioYear {
  year: number;
  start_minor: number;
  end_minor: number;
  plan_end_minor: number;
  shortfall_minor: number;
}

export interface ShockImpact {
  label: string;
  impact_minor: number;
}

export interface ScenarioResult {
  preset_name: string;
  years: ScenarioYear[];
  final_capital_minor: number;
  plan_final_minor: number;
  impact_minor: number;
  final_real_minor: number;
  plan_final_real_minor: number;
  shortfall_total_minor: number;
  first_below_plan_year: number | null;
  depletion_year: number | null;
  decomposition: ShockImpact[];
  interaction_minor: number;
  excluded_count: number;
  rule: string;
  missing: string[];
}

export interface DecumulationInput {
  liquid_minor: number;
  invested_minor: number;
  pension_minor: number;
  annual_expenses_minor: number;
  pension_monthly_minor: number;
  pension_start_year: number | null;
  net_return: number;
  inflation: number;
  horizon_years: number;
  guard_high: number;
  guard_low: number;
  cut: number;
  boost: number;
  annuity_rate: number | null;
  current_age: number | null;
}

export interface DecumulationYear {
  year: number;
  age: number | null;
  start_minor: number;
  target_spending_minor: number;
  withdrawal_rate: number | null;
  guardrail: string;
  effective_spending_minor: number;
  pension_minor: number;
  need_minor: number;
  total_return_minor: number;
  withdrawal_minor: number;
  end_minor: number;
  shortfall_minor: number;
}

export interface DecumulationResult {
  years: DecumulationYear[];
  effective_spending_total_minor: number;
  pension_total_minor: number;
  withdrawal_total_minor: number;
  return_total_minor: number;
  final_capital_minor: number;
  average_withdrawal_minor: number;
  average_effective_spending_minor: number;
  depletion_year: number | null;
  guard_high_years: number;
  guard_low_years: number;
  annuity_annual_minor: number | null;
  annuity_average_withdrawal_minor: number | null;
  rule: string;
  missing: string[];
  empty: boolean;
}

export interface LotInput {
  id: string;
  acquired_on: string;
  qty: number;
  unit_cost: number;
}

export interface DisposalInput {
  lots: LotInput[];
  method: "fifo" | "lifo" | "average" | "specific";
  specific_lot: string | null;
  sale_qty: number;
  proceeds_minor: number;
}

export interface LotSliceDto {
  lot_id: string;
  qty: number;
  unit_cost: number;
}

export interface DisposalResult {
  method: string;
  qty: number;
  cost_minor: number;
  proceeds_minor: number;
  gain_minor: number;
  gain_percent: number;
  slices: LotSliceDto[];
  remaining_qty: number;
  disclaimer: string;
}

export interface LossInput {
  year: number;
  amount_minor: number;
}

export interface TaxInput {
  gain_minor: number;
  losses: LossInput[];
  tax_year: number;
  carry_years: number;
  rate: number;
  sold_value_minor: number;
  cost_minor: number;
}

export interface LossDto {
  year: number;
  amount_minor: number;
}

export interface TaxResult {
  gross_gain_minor: number;
  compensable_loss_minor: number;
  taxable_gain_minor: number;
  tax_minor: number;
  net_gain_minor: number;
  effective_rate: number;
  remaining_losses: LossDto[];
  expiring: LossDto[];
  disclaimer: string;
}

export function analyticsGrowth(input: GrowthInput): Promise<GrowthResult> {
  return invoke<GrowthResult>("analytics_growth", { input });
}

export function analyticsPension(input: PensionInput): Promise<PensionResult> {
  return invoke<PensionResult>("analytics_pension", { input });
}

export function analyticsLifeLine(input: LifeLineInput): Promise<LifeLineResult> {
  return invoke<LifeLineResult>("analytics_lifeline", { input });
}

export function analyticsScenario(input: ScenarioInput): Promise<ScenarioResult> {
  return invoke<ScenarioResult>("analytics_scenario", { input });
}

export function analyticsDecumulation(input: DecumulationInput): Promise<DecumulationResult> {
  return invoke<DecumulationResult>("analytics_decumulation", { input });
}

export function analyticsDisposal(input: DisposalInput): Promise<DisposalResult> {
  return invoke<DisposalResult>("analytics_disposal", { input });
}

export function analyticsTaxes(input: TaxInput): Promise<TaxResult> {
  return invoke<TaxResult>("analytics_taxes", { input });
}
