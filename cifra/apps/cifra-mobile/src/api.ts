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
