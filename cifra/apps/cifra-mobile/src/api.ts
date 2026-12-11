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
