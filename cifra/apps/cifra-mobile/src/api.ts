// Unico punto in cui il webview parla con il core Rust tramite i comandi Tauri.
// In sviluppo e fuori da Tauri (browser normale) usa l'anteprima finta: la
// build di produzione elimina quel ramo perché import.meta.env.DEV è false.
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
  account: string | null;
  category: string | null;
}

export interface IssueView {
  file: string;
  reason: string;
}

export interface QueueView {
  events: EventView[];
  issues: IssueView[];
}

export interface CaptureInput {
  amount_minor: number;
  currency: string;
  merchant: string | null;
  source: string;
  final_now: boolean;
  occurred_at?: string;
  account_id?: string | null;
  category?: string | null;
}

export interface ParsedCapture {
  amount_minor: number;
  currency: string;
  merchant: string | null;
  account_hint: string | null;
  category_hint: string | null;
  occurred_at: string;
  income: boolean;
  raw: string;
}

export type ChannelId = "widget" | "voice" | "text" | "receipt" | "share" | "import" | "watch";

export interface Account {
  id: string;
  name: string;
  detail: string;
}

export interface Mapping {
  source: string;
  account_id: string | null;
}

export interface Favorite {
  id: string;
  label: string;
  amount_minor: number;
  currency: string;
  merchant: string | null;
  account_id: string | null;
  category: string | null;
}

export interface Settings {
  channels: Record<ChannelId, boolean>;
  direct_save: boolean;
  show_widget_data: boolean;
}

export interface LogEntry {
  id: string;
  at: string;
  text: string;
}

export interface ImportRow {
  id: string;
  date: string;
  amount_minor: number;
  currency: string;
  merchant: string;
  duplicate: boolean;
  suspicious: boolean;
}

export interface RecurringItem {
  id: string;
  label: string;
  amount_minor: number;
  cadence: string;
  next_date: string;
}

function previewOnly<T>(what: string): Promise<T> {
  return Promise.reject(new Error(`${what}: funzione non ancora esposta dal core Rust (M2/M3).`));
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

export function capturePublicKey(): Promise<string> {
  return invoke<string>("capture_public_key");
}

export function enqueueEvent(input: CaptureInput): Promise<void> {
  return invoke<void>("enqueue_event", { input });
}

export function pendingEvents(): Promise<QueueView> {
  return invoke<QueueView>("pending_events");
}

export function ackEvent(id: string): Promise<void> {
  return invoke<void>("ack_event", { id });
}

export function parseText(text: string): Promise<ParsedCapture> {
  return invoke<ParsedCapture>("parse_text", { text });
}

export function accounts(): Promise<Account[]> {
  return demo ? invoke<Account[]>("accounts_list") : previewOnly("Elenco conti");
}

export function addAccount(name: string, detail: string): Promise<Account> {
  return demo ? invoke<Account>("account_add", { name, detail }) : previewOnly("Nuovo conto");
}

export function mappings(): Promise<Mapping[]> {
  return demo ? invoke<Mapping[]>("source_map") : previewOnly("Mappa sorgenti");
}

export function assignSource(source: string, accountId: string | null): Promise<Mapping[]> {
  return demo
    ? invoke<Mapping[]>("source_assign", { source, accountId })
    : previewOnly("Assegnazione sorgente");
}

export function favorites(): Promise<Favorite[]> {
  return demo ? invoke<Favorite[]>("favorites_list") : previewOnly("Preferiti");
}

export function addFavorite(favorite: Omit<Favorite, "id">): Promise<Favorite[]> {
  return demo ? invoke<Favorite[]>("favorite_add", { favorite }) : previewOnly("Salva preferito");
}

export function removeFavorite(id: string): Promise<Favorite[]> {
  return demo ? invoke<Favorite[]>("favorite_remove", { id }) : previewOnly("Elimina preferito");
}

export function settings(): Promise<Settings> {
  return demo ? invoke<Settings>("settings_get") : previewOnly("Impostazioni canali");
}

export function saveSettings(next: Settings): Promise<Settings> {
  return demo ? invoke<Settings>("settings_set", { settings: next }) : previewOnly("Salvataggio impostazioni");
}

export function eventLog(): Promise<LogEntry[]> {
  return demo ? invoke<LogEntry[]>("event_log") : previewOnly("Registro eventi");
}

export function importPreview(csv?: string): Promise<ImportRow[]> {
  return demo ? invoke<ImportRow[]>("import_preview", { csv }) : previewOnly("Anteprima importazione");
}

export function importCommit(ids: string[]): Promise<number> {
  return demo ? invoke<number>("import_commit", { ids }) : previewOnly("Importazione");
}

export function recurring(): Promise<RecurringItem[]> {
  return demo ? invoke<RecurringItem[]>("recurring_list") : previewOnly("Ricorrenze");
}

export function clearQueue(): Promise<void> {
  return demo ? invoke<void>("queue_clear") : previewOnly("Svuota coda");
}

export function scanReceipt(): Promise<string> {
  return demo ? invoke<string>("receipt_scan") : previewOnly("OCR sul dispositivo");
}
