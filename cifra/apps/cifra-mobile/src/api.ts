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

export function verifyVaultPassword(password: string): Promise<boolean> {
  return invoke<boolean>("verify_vault_password", { password });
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

/* ---------- patrimonio, debiti, protezione, mercati ---------- */

export interface PropertyInput {
  label: string;
  current_minor: number;
  purchase_minor: number;
  purchase_on: string;
  annual_rent_minor: number;
  annual_expenses_minor: number;
  mortgage_minor: number;
  net_worth_minor: number;
  liquid_minor: number;
  years: number;
  revaluation: number;
  inflation: number;
}

export interface PropertyResult {
  label: string;
  current_minor: number | null;
  projected_minor: number | null;
  real_projected_minor: number | null;
  equity_minor: number | null;
  noi_minor: number | null;
  gross_yield: number | null;
  net_yield: number | null;
  ltv: number | null;
  value_gain_minor: number | null;
  cagr: number | null;
  share_of_net_worth: number | null;
  warnings: string[];
  missing: string[];
}

export interface VehicleInput {
  as_of: string;
  label: string;
  purchase_on: string;
  purchase_minor: number;
  current_on: string;
  current_minor: number;
}

export interface VehicleResult {
  label: string;
  purchase_minor: number;
  current_minor: number;
  depreciation_minor: number;
  depreciation_percent: number | null;
  total_purchase_minor: number;
  total_current_minor: number;
  rule: string;
  missing: string[];
}

export interface CreditRowInput {
  label: string;
  valued_on: string;
  value_minor: number;
}

export interface CreditsInput {
  as_of: string;
  rows: CreditRowInput[];
}

export interface CreditsResult {
  initial_minor: number;
  current_minor: number;
  change_minor: number;
  change_percent: number | null;
  count: number;
  empty: boolean;
  rule: string;
  missing: string[];
}

export interface HoldingInput {
  label: string;
  value_minor: number;
  target_pct: number;
}

export interface PortfolioInput {
  holdings: HoldingInput[];
  contribution_minor: number;
}

export interface AllocationRow {
  label: string;
  value_minor: number;
  weight: number;
}

export interface RebalanceRowDto {
  label: string;
  current_minor: number;
  target_minor: number;
  drift_minor: number;
  add_minor: number;
  weight_after: number;
}

export interface PortfolioResult {
  total_minor: number;
  rows: AllocationRow[];
  hhi: number;
  effective_positions: number;
  rebalance: RebalanceRowDto[];
  contribution_minor: number;
  demo: boolean;
}

export interface FlowInput {
  on: string;
  amount_minor: number;
}

export interface ReturnsInput {
  flows: FlowInput[];
  monthly_returns: number[];
  risk_free: number;
  inflation: number;
  nominal: number;
}

export interface ReturnsResult {
  xirr: number | null;
  volatility: number;
  sharpe: number | null;
  max_drawdown: number;
  real_return: number;
  periods_per_year: number;
  missing: string[];
  demo: boolean;
}

export interface SalaryInput {
  gross_annual_minor: number;
  inps_pct: number;
  regional_pct: number;
  municipal_pct: number;
  months: number;
}

export interface SalaryResult {
  gross_minor: number;
  contributions_minor: number;
  taxable_minor: number;
  irpef_minor: number;
  regional_minor: number;
  municipal_minor: number;
  net_minor: number;
  net_monthly_minor: number;
  effective_rate_pct: number;
  rule: string;
  missing: string[];
}

export interface RentBuyInput {
  price_minor: number;
  down_payment_minor: number;
  mortgage_rate_pct: number;
  mortgage_years: number;
  purchase_costs_pct: number;
  maintenance_pct: number;
  property_growth_pct: number;
  rent_monthly_minor: number;
  rent_growth_pct: number;
  invest_return_pct: number;
  horizon_years: number;
}

export interface RentBuyResult {
  payment_minor: number;
  buyer_monthly_minor: number;
  buyer_final_minor: number;
  renter_final_minor: number;
  difference_minor: number;
  break_even_year: number | null;
  winner: string;
  rule: string;
  missing: string[];
}

export interface DtiInput {
  monthly_income_minor: number;
  installments_minor: number[];
  threshold_pct: number;
}

export interface DtiResult {
  total_minor: number;
  count: number;
  ratio_pct: number;
  state: string;
  threshold_pct: number;
  max_installment_minor: number;
  headroom_minor: number;
  rule: string;
  missing: string[];
}

export interface DebtRowInput {
  name: string;
  balance_minor: number;
  rate_pct: number;
  minimum_minor: number;
}

export interface PayoffInput {
  debts: DebtRowInput[];
  extra_minor: number;
}

export interface PayoffPlanDto {
  strategy: string;
  months: number;
  interest_minor: number;
  paid_minor: number;
  order: string[];
  closed: boolean;
}

export interface PayoffResultDto {
  snowball: PayoffPlanDto;
  avalanche: PayoffPlanDto;
  minimum_only: PayoffPlanDto;
  best: string;
  interest_saved_minor: number;
  months_saved: number;
  total_balance_minor: number;
  rule: string;
  missing: string[];
}

export interface PolicyInput {
  kind: string;
  insurer: string;
  capital_minor: number;
  premium_minor: number;
  starts_on: string;
}

export interface CoverageInput {
  as_of: string;
  essential_annual_minor: number;
  debts_minor: number;
  policies: PolicyInput[];
}

export interface CoverageRow {
  kind: string;
  need_minor: number;
  coverage_minor: number;
  gap_minor: number;
  status: string;
  premium_minor: number;
}

export interface CoverageResult {
  rows: CoverageRow[];
  total_premium_minor: number;
  gaps: number;
  rule: string;
}

export interface MifidInput {
  net_worth_minor: number;
  income_minor: number;
  expenses_minor: number;
  liquidity_minor: number;
  horizon_years: number;
  risk_tolerance: number;
  loss_capacity_minor: number;
  objective: string;
  equity_knowledge: number;
  bonds_knowledge: number;
  funds_knowledge: number;
  complex_knowledge: number;
  instrument_name: string;
  instrument_value_minor: number;
  instrument_risk: number;
}

export interface MifidResult {
  client_score: number;
  client_category: string;
  portfolio_class: number | null;
  adequacy: string;
  adequacy_label: string;
  classified_weight: number;
  max_loss_minor: number | null;
  max_loss_ratio: number | null;
  liquidity_months: number | null;
  reasons: string[];
}

export interface BacktestInput {
  equity_share_bp: number;
}

export interface BacktestRow {
  year: number;
  portfolio: number;
  sp500: number;
  msci_world: number;
  drawdown: number;
}

export interface BacktestResult {
  first_year: number;
  last_year: number;
  portfolio_cagr: number;
  sp500_cagr: number;
  msci_cagr: number;
  max_drawdown: number;
  max_drawdown_year: number;
  median_window_cagr: number;
  best_year: [number, number];
  worst_year: [number, number];
  rows: BacktestRow[];
  quote: string;
  missing: string[];
}

export interface CurrencyRowInput {
  name: string;
  kind: string;
  currency: string;
  native_value_minor: number;
  native_cost_minor: number | null;
}

export interface CurrencyInputDto {
  as_of_year: number;
  rows: CurrencyRowInput[];
}

export interface CurrencyRowDto {
  name: string;
  currency: string;
  base_value_minor: number | null;
  weight: number;
  rate: number | null;
  local_return: number | null;
}

export interface CurrencyResult {
  total_value_minor: number;
  foreign_value_minor: number;
  foreign_share: number;
  covered_share: number;
  weighted_fx_effect: number | null;
  rows: CurrencyRowDto[];
  rule: string;
  missing: string[];
}

export interface DebtInputDto {
  principal_minor: number;
  annual_rate: number;
  months: number;
  start: string;
  as_of: string;
  extra_minor: number;
  extra_mode: string;
  new_rate: number;
}

export interface DebtResult {
  payment_minor: number;
  paid: number;
  remaining: number;
  outstanding_minor: number;
  interest_remaining_minor: number;
  next_due: string | null;
  next_payment_minor: number | null;
  early_residual_minor: number;
  early_interest_saved_minor: number;
  early_new_months: number;
  rate_interest_delta_minor: number;
  rate_new_payment_minor: number;
}

export function analyticsProperty(input: PropertyInput): Promise<PropertyResult> {
  return invoke<PropertyResult>("analytics_property", { input });
}

export function analyticsVehicles(input: VehicleInput): Promise<VehicleResult> {
  return invoke<VehicleResult>("analytics_vehicles", { input });
}

export function analyticsCredits(input: CreditsInput): Promise<CreditsResult> {
  return invoke<CreditsResult>("analytics_credits", { input });
}

export function analyticsPortfolio(input: PortfolioInput): Promise<PortfolioResult> {
  return invoke<PortfolioResult>("analytics_portfolio", { input });
}

export function analyticsReturns(input: ReturnsInput): Promise<ReturnsResult> {
  return invoke<ReturnsResult>("analytics_returns", { input });
}

export function analyticsSalary(input: SalaryInput): Promise<SalaryResult> {
  return invoke<SalaryResult>("analytics_salary", { input });
}

export function analyticsRentBuy(input: RentBuyInput): Promise<RentBuyResult> {
  return invoke<RentBuyResult>("analytics_rentbuy", { input });
}

export function analyticsDti(input: DtiInput): Promise<DtiResult> {
  return invoke<DtiResult>("analytics_dti", { input });
}

export function analyticsPayoff(input: PayoffInput): Promise<PayoffResultDto> {
  return invoke<PayoffResultDto>("analytics_payoff", { input });
}

export function analyticsCoverage(input: CoverageInput): Promise<CoverageResult> {
  return invoke<CoverageResult>("analytics_coverage", { input });
}

export function analyticsMifid(input: MifidInput): Promise<MifidResult> {
  return invoke<MifidResult>("analytics_mifid", { input });
}

export function analyticsBacktest(input: BacktestInput): Promise<BacktestResult> {
  return invoke<BacktestResult>("analytics_backtest", { input });
}

export function analyticsCurrency(input: CurrencyInputDto): Promise<CurrencyResult> {
  return invoke<CurrencyResult>("analytics_currency", { input });
}

export function analyticsDebt(input: DebtInputDto): Promise<DebtResult> {
  return invoke<DebtResult>("analytics_debt", { input });
}

/* ---------- trasferimento cifrato dell'archivio ---------- */

export interface TransferExportView {
  file_name: string;
  sha256: string;
  size_bytes: number;
  data_base64: string;
}

export interface TransferImportView {
  sha256: string;
  size_bytes: number;
  accounts: number;
  documents: number;
  restored: boolean;
}

export interface TransferPreparedView {
  token: string;
  sha256: string;
  size_bytes: number;
  db_bytes: number;
  keys_bytes: number;
  replaces_existing: boolean;
}

export interface SyncOfferView {
  code: string;
  key: string;
  host: string;
  port: number;
  ttl_seconds: number;
}

export interface SyncStatusView {
  delivered: boolean;
  closed: boolean;
  error: string | null;
}

export function transferExport(password: string): Promise<TransferExportView> {
  return invoke<TransferExportView>("transfer_export", { password });
}

export function transferPrepare(
  dataBase64: string,
  password: string,
): Promise<TransferPreparedView> {
  return invoke<TransferPreparedView>("transfer_prepare", { dataBase64, password });
}

export function transferConfirm(token: string): Promise<TransferImportView> {
  return invoke<TransferImportView>("transfer_confirm", { token });
}

export function transferCancel(token: string): Promise<void> {
  return invoke<void>("transfer_cancel", { token });
}

export function syncStart(password: string): Promise<SyncOfferView> {
  return invoke<SyncOfferView>("sync_start", { password });
}

export function syncStatus(): Promise<SyncStatusView> {
  return invoke<SyncStatusView>("sync_status");
}

export function syncCancel(): Promise<void> {
  return invoke<void>("sync_cancel");
}

export function syncPrepare(
  host: string,
  port: number,
  code: string,
  key: string | null,
  password: string,
): Promise<TransferPreparedView> {
  return invoke<TransferPreparedView>("sync_prepare", { host, port, code, key, password });
}

/* ---------- documenti della cassaforte ---------- */

export interface VaultDocument {
  id: string;
  title: string;
  kind: string;
  kind_label: string;
  note: string;
  file_name: string;
  mime: string;
  size_bytes: number;
  sha256: string;
  created_at: string;
}

export interface VaultDocumentDownload {
  id: string;
  file_name: string;
  mime: string;
  size_bytes: number;
  sha256: string;
  data_base64: string;
}

export function vaultDocuments(): Promise<VaultDocument[]> {
  return invoke<VaultDocument[]>("vault_documents");
}

export function vaultDocumentDownload(id: string): Promise<VaultDocumentDownload> {
  return invoke<VaultDocumentDownload>("vault_document_download", { id });
}

/* ---------- investimenti (registro, allocazione, fiscalità) ---------- */

/** Importo formattato dal motore: il webview non fa mai conti sui soldi. */
export interface MoneyDto {
  minor: number;
  currency: string;
  text: string;
}

export interface LabelDto {
  id: string;
  label: string;
}

export interface InvestAccount {
  id: string;
  name: string;
  /** `asset` oppure `security_holding`. */
  kind: string;
}

export interface PortfolioLineAccountDto {
  id: string;
  name: string;
  quantity: string;
}

export interface PortfolioLineDto {
  security_id: string;
  name: string;
  kind: string;
  kind_label: string;
  currency: string;
  accounts: PortfolioLineAccountDto[];
  quantity: string;
  average_cost: string;
  price: string;
  cost: MoneyDto;
  market_value: MoneyDto;
  unrealized_gain: MoneyDto;
  realized_gain: MoneyDto;
  weight: string;
  priced: boolean;
  price_on: string | null;
}

export interface PortfolioRegisterDto {
  as_of: string;
  base: string;
  lines: PortfolioLineDto[];
  accounts: LabelDto[];
  kinds: LabelDto[];
  currencies: LabelDto[];
  total_value: MoneyDto;
  total_cost: MoneyDto;
  unrealized_gain: MoneyDto;
  realized_gain: MoneyDto;
  matching: number;
  limit: number;
  truncated: boolean;
  empty: string | null;
  rule: string;
}

export interface SecurityOperationRowDto {
  id: string;
  on: string;
  kind: string;
  kind_label: string;
  security_id: string;
  security_name: string;
  security_currency: string;
  account: string;
  quantity: string | null;
  unit_price: string | null;
  ratio: string | null;
  amount: MoneyDto;
  fees: MoneyDto | null;
  memo: string;
  entry_id: string | null;
}

export interface SecurityOperationsDto {
  from: string;
  to: string;
  base: string;
  rows: SecurityOperationRowDto[];
  kinds: LabelDto[];
  accounts: LabelDto[];
  securities: LabelDto[];
  range: string | null;
  ranges: { id: string; from: string; to: string }[];
  matching: number;
  limit: number;
  truncated: boolean;
  purchase_total: MoneyDto;
  sale_total: MoneyDto;
  income_total: MoneyDto;
  fees_total: MoneyDto;
  empty: string | null;
  rule: string;
  missing: string[];
}

export interface LotRowDto {
  id: string;
  security_id: string;
  security_name: string;
  account: string;
  acquired_on: string;
  quantity_open: string;
  quantity_disposed: string;
  unit_cost: string;
  cost_currency: string;
  cost: MoneyDto;
  market_value: MoneyDto;
  unrealized_gain: MoneyDto;
  realized_gain: MoneyDto;
  method: string;
  method_label: string;
  status: string;
  priced: boolean;
}

export interface LotsRegisterDto {
  as_of: string;
  base: string;
  rows: LotRowDto[];
  accounts: LabelDto[];
  securities: LabelDto[];
  matching: number;
  limit: number;
  truncated: boolean;
  open_count: number;
  closed_count: number;
  open_cost: MoneyDto;
  open_value: MoneyDto;
  unrealized_gain: MoneyDto;
  realized_gain: MoneyDto;
  empty: string | null;
  rule: string;
  missing: string[];
}

export interface AllocationShareDto {
  label: string;
  value: MoneyDto;
  weight: string;
}

export interface AllocationDimensionDto {
  dimension: string;
  label: string;
  method: string;
  slices: AllocationShareDto[];
}

export interface AllocationReportDto {
  as_of: string;
  base: string;
  total_value: MoneyDto;
  dimensions: AllocationDimensionDto[];
  concentration: { hhi: string; effective_positions: string; positions: number };
  missing: string[];
  empty: boolean;
  rule: string;
  issuer_note: string;
}

export interface RebalanceLineDto {
  label: string;
  current: MoneyDto;
  current_weight: string;
  target_weight: string;
  target_now: MoneyDto;
  drift: MoneyDto;
  drift_points: string;
  flagged: boolean;
  add: MoneyDto;
  weight_after: string;
  buy_full: MoneyDto;
  sell_full: MoneyDto;
}

export interface RebalanceDto {
  as_of: string;
  base: string;
  total_value: MoneyDto;
  total_after: MoneyDto;
  contribution: MoneyDto;
  lines: RebalanceLineDto[];
  targets: { label: string; weight: string }[];
  available_classes: string[];
  empty: boolean;
  targets_missing: boolean;
  rule: string;
  missing: string[];
}

export interface PerformanceMonthDto {
  start: string;
  end: string;
  twr: string | null;
  benchmark_return: string | null;
  difference: string | null;
}

export interface PerformanceReportDto {
  from: string;
  to: string;
  base: string;
  start_value: MoneyDto;
  end_value: MoneyDto;
  net_flows: MoneyDto;
  income: MoneyDto;
  fees: MoneyDto;
  twr: string | null;
  twr_annualized: string | null;
  mwr: string | null;
  mwr_period: string | null;
  net_return: string | null;
  net_return_period: string | null;
  inflation: string | null;
  real_return: string | null;
  cost_impact: string | null;
  attribution: {
    starting_value: MoneyDto;
    ending_value: MoneyDto;
    net_flows: MoneyDto;
    price_effect: MoneyDto;
    income: MoneyDto;
    fx_effect: MoneyDto;
    costs: MoneyDto;
    taxes: MoneyDto;
    residual: MoneyDto;
  };
  benchmark: { name: string; benchmark_return: string | null; difference: string | null; partial: boolean } | null;
  periods: PerformanceMonthDto[];
  rule: string;
  missing: string[];
}

export interface CarryLossDto {
  year: number;
  amount: MoneyDto;
  expiry_year: number | null;
  expiring: boolean;
}

export interface TaxRuleInfoDto {
  year: number;
  status: string;
  source: string | null;
  verified_on: string | null;
  verified_by: string | null;
  notes: string | null;
  capital_gains_rate: string | null;
  stamp_duty_rate: string | null;
  ivafe_rate: string | null;
}

export interface RealizedDto {
  year: number;
  as_of: string;
  base: string;
  realizations: { date: string; name: string; quantity: string; proceeds: MoneyDto; cost: MoneyDto; gain: MoneyDto }[];
  realized_gains: MoneyDto;
  realized_losses: MoneyDto;
  net_realized: MoneyDto;
  latent_gains: MoneyDto;
  latent_losses: MoneyDto;
  net_latent: MoneyDto;
  prior_losses: CarryLossDto[];
  remaining_losses: CarryLossDto[];
  compensable_loss: MoneyDto | null;
  taxable_gain: MoneyDto | null;
  tax_debit: MoneyDto | null;
  tax_credit: MoneyDto | null;
  carry_years: number | null;
  rule_info: TaxRuleInfoDto;
  rule: string;
  missing: string[];
  empty: boolean;
}

export interface AnnualTaxDto {
  year: number;
  as_of: string;
  base: string;
  realized_gains: MoneyDto;
  realized_losses: MoneyDto;
  net_realized: MoneyDto;
  income: MoneyDto;
  financial_assets: MoneyDto;
  foreign_financial_assets: MoneyDto;
  capital_gains_tax: MoneyDto | null;
  stamp_duty: MoneyDto | null;
  ivafe: MoneyDto | null;
  total_tax: MoneyDto | null;
  rule_info: TaxRuleInfoDto;
  rule: string;
  missing: string[];
  empty: boolean;
}

export interface SellSimulatorDto {
  year: number;
  as_of: string;
  base: string;
  lines: {
    name: string;
    account: string;
    acquired_on: string;
    quantity: string;
    market_value: MoneyDto;
    cost: MoneyDto;
    gain: MoneyDto;
    priced: boolean;
  }[];
  lots: number;
  total_value: MoneyDto;
  total_cost: MoneyDto;
  net_latent: MoneyDto;
  latent_gains: MoneyDto;
  latent_losses: MoneyDto;
  prior_losses: CarryLossDto[];
  compensable_loss: MoneyDto | null;
  taxable_gain: MoneyDto | null;
  tax_due: MoneyDto | null;
  net_after_tax: MoneyDto | null;
  rate: string | null;
  rule_info: TaxRuleInfoDto;
  rule: string;
  empty: boolean;
  missing: string[];
}

export interface SecurityOperationInput {
  kind: "buy" | "sell" | "dividend" | "coupon" | "fee" | "split" | "transfer" | "swap";
  date: string;
  security_id?: string | null;
  destination_security_id?: string | null;
  account_id: string;
  cash_account_id?: string | null;
  destination_account_id?: string | null;
  quantity?: string | null;
  destination_quantity?: string | null;
  unit_price?: string | null;
  fees_minor?: number | null;
  amount_minor?: number | null;
  category_id?: string | null;
  method?: string | null;
  ratio?: string | null;
  memo?: string;
}

export function investmentsAccounts(): Promise<InvestAccount[]> {
  return invoke<InvestAccount[]>("investments_accounts");
}

export function investmentsOverview(
  asOf: string,
  accountId?: string,
  kind?: string,
): Promise<PortfolioRegisterDto> {
  return invoke<PortfolioRegisterDto>("investments_overview", {
    asOf,
    accountId: accountId ?? null,
    kind: kind ?? null,
  });
}

export function investmentsOperations(
  from: string,
  to: string,
  kind?: string,
  securityId?: string,
): Promise<SecurityOperationsDto> {
  return invoke<SecurityOperationsDto>("investments_operations", {
    from,
    to,
    kind: kind ?? null,
    securityId: securityId ?? null,
  });
}

export function investmentsLots(asOf: string): Promise<LotsRegisterDto> {
  return invoke<LotsRegisterDto>("investments_lots", { asOf });
}

export function investmentsAllocation(asOf: string): Promise<AllocationReportDto> {
  return invoke<AllocationReportDto>("investments_allocation", { asOf });
}

export function investmentsRebalance(
  asOf: string,
  contributionMinor: number,
): Promise<RebalanceDto> {
  return invoke<RebalanceDto>("investments_rebalance", { asOf, contributionMinor });
}

export function investmentsTargetsSet(
  asOf: string,
  contributionMinor: number,
  targets: { label: string; weight: string }[],
): Promise<RebalanceDto> {
  return invoke<RebalanceDto>("investments_targets_set", { asOf, contributionMinor, targets });
}

export function investmentsPerformance(from: string, to: string): Promise<PerformanceReportDto> {
  return invoke<PerformanceReportDto>("investments_performance", { from, to });
}

export function investmentsRealized(asOf: string): Promise<RealizedDto> {
  return invoke<RealizedDto>("investments_realized", { asOf });
}

export function investmentsAnnualTax(asOf: string): Promise<AnnualTaxDto> {
  return invoke<AnnualTaxDto>("investments_annual_tax", { asOf });
}

export function investmentsSellToday(asOf: string): Promise<SellSimulatorDto> {
  return invoke<SellSimulatorDto>("investments_sell_today", { asOf });
}

export function investmentsSecurityAdd(
  name: string,
  kind: string,
  currency: string,
  ticker?: string,
  isin?: string,
  assetClass?: string,
): Promise<string> {
  return invoke<string>("investments_security_add", {
    name,
    kind,
    currency,
    ticker: ticker || null,
    isin: isin || null,
    assetClass: assetClass || null,
  });
}

export function investmentsPriceAdd(
  securityId: string,
  on: string,
  value: string,
): Promise<void> {
  return invoke<void>("investments_price_add", { securityId, on, value });
}

export function investmentsOperationAdd(input: SecurityOperationInput): Promise<void> {
  return invoke<void>("investments_operation_add", { input });
}

export function investmentsSecurityAccountAdd(name: string): Promise<string> {
  return invoke<string>("investments_security_account_add", { name });
}


/* ---------- widget di sistema e prezzi di mercato ---------- */

export interface WidgetAccount {
  id: string;
  name: string;
  balance_minor: number;
  balance_text: string;
}

export interface WidgetHolding {
  name: string;
  kind: string;
  value_minor: number;
  weight: string;
}

export interface WidgetPoint {
  date: string;
  value_minor: number;
}

export interface WidgetPortfolio {
  value_minor: number;
  value_text: string;
  cost_minor: number;
  gain_minor: number;
  gain_text: string;
  gain_pct: string;
  holdings: WidgetHolding[];
  series: WidgetPoint[];
  empty: boolean;
}

export interface WidgetSnapshot {
  version: number;
  generated_at: string;
  as_of: string;
  currency: string;
  liquidity_total_minor: number;
  liquidity_total_text: string;
  accounts: WidgetAccount[];
  selected: string[];
  portfolio: WidgetPortfolio;
}

export interface QuoteRefresh {
  allowed: boolean;
  updated: number;
  failed: number;
  skipped: number;
  messages: string[];
  fetched_at: string;
}

/// Scrive lo snapshot letto dai widget e restituisce gli stessi numeri.
export function widgetSnapshot(asOf: string): Promise<WidgetSnapshot> {
  return invoke<WidgetSnapshot>("widget_snapshot", { asOf });
}

export function widgetAccounts(): Promise<WidgetAccount[]> {
  return invoke<WidgetAccount[]>("widget_accounts");
}

export function widgetSelection(): Promise<string[]> {
  return invoke<string[]>("widget_selection");
}

export function widgetSelectionSet(ids: string[]): Promise<string[]> {
  return invoke<string[]>("widget_selection_set", { ids });
}

/* ---------- dati per Scriptable (iOS) ---------- */

export interface ScriptableView {
  enabled: boolean;
  running: boolean;
  level: "off" | "totali" | "saldi" | "completo";
  port: number;
  url: string;
  token: string;
  requests: number;
  last_request: string | null;
}

export function scriptableStatus(): Promise<ScriptableView> {
  return invoke<ScriptableView>("scriptable_status");
}

export function scriptableSetLevel(level: string): Promise<ScriptableView> {
  return invoke<ScriptableView>("scriptable_set_level", { level });
}

export function scriptableRotateToken(): Promise<ScriptableView> {
  return invoke<ScriptableView>("scriptable_rotate_token");
}

export function quotesConsent(): Promise<boolean> {
  return invoke<boolean>("quotes_consent");
}

export function quotesConsentSet(allowed: boolean, asOf: string): Promise<boolean> {
  return invoke<boolean>("quotes_consent_set", { allowed, asOf });
}

export function quotesRefresh(asOf: string): Promise<QuoteRefresh> {
  return invoke<QuoteRefresh>("quotes_refresh", { asOf });
}
