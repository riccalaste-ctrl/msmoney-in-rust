/**
 * Ponte verso l'app desktop. In anteprima web le funzioni che richiedono
 * l'archivio reale sono disattivate: nessun calcolo viene simulato in TS.
 */
import type { BackupExportDto } from "../bindings/BackupExportDto";

import { messageForPayload } from "./errors";
import { tr } from "./i18n";
import type { BackupExportRequest } from "../bindings/BackupExportRequest";
import type { BackupRestoreDto } from "../bindings/BackupRestoreDto";
import type { BackupRestoreRequest } from "../bindings/BackupRestoreRequest";
import type { DemoBundle } from "../bindings/DemoBundle";
import type { ConversionInputDto } from "../bindings/ConversionInputDto";
import type { ConversionOutcomeDto } from "../bindings/ConversionOutcomeDto";
import type { CurrencyStateDto } from "../bindings/CurrencyStateDto";
import type { FxFetchResultDto } from "../bindings/FxFetchResultDto";
import type { FxRateInputDto } from "../bindings/FxRateInputDto";
import type { CategoryRuleDto } from "../bindings/CategoryRuleDto";
import type { ImportBatchDto } from "../bindings/ImportBatchDto";
import type { ImportMappingDto } from "../bindings/ImportMappingDto";
import type { ImportPreviewDto } from "../bindings/ImportPreviewDto";
import type { ImportResultDto } from "../bindings/ImportResultDto";
import type { ImportUndoResultDto } from "../bindings/ImportUndoResultDto";
import type { InsightSilenceRequest } from "../bindings/InsightSilenceRequest";
import type { InvoicePayDto } from "../bindings/InvoicePayDto";
import type { NewInvoiceDto } from "../bindings/NewInvoiceDto";
import type { NewTransaction } from "../bindings/NewTransaction";
import type { NewAccountDto } from "../bindings/NewAccountDto";
import type { AutoLockRequest } from "../bindings/AutoLockRequest";
import type { PasswordChangeRequest } from "../bindings/PasswordChangeRequest";
import type { PrivacyModeRequest } from "../bindings/PrivacyModeRequest";
import type { ReconciliationDto } from "../bindings/ReconciliationDto";
import type { ReconciliationRequest } from "../bindings/ReconciliationRequest";
import type { ReconciliationUpdateRequest } from "../bindings/ReconciliationUpdateRequest";
import type { RuleInputDto } from "../bindings/RuleInputDto";
import type { RecoveryKeyDto } from "../bindings/RecoveryKeyDto";
import type { RecoveryUnlockDto } from "../bindings/RecoveryUnlockDto";
import type { RecoveryUnlockRequest } from "../bindings/RecoveryUnlockRequest";
import type { SecurityStateDto } from "../bindings/SecurityStateDto";

type Invoke = <T>(command: string, args?: Record<string, unknown>) => Promise<T>;

declare global {
  interface Window {
    __TAURI_INTERNALS__?: unknown;
  }
}

export function isDesktop(): boolean {
  return typeof window !== "undefined" && Boolean(window.__TAURI_INTERNALS__);
}

async function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  if (!isDesktop()) {
    throw new Error(tr("Comando disponibile solo nell'app desktop"));
  }
  const { invoke } = (await import("@tauri-apps/api/core")) as { invoke: Invoke };
  try {
    return await invoke<T>(command, args);
  } catch (cause) {
    // Il ponte desktop restituisce testo, non un payload: solo le frasi note
    // passano dal catalogo, il resto usa il fallback localizzato.
    throw new Error(messageForPayload(cause));
  }
}

interface ImportRequestPayload {
  account_id: string;
  file_name: string;
  content: string;
  mapping: ImportMappingDto | null;
}

interface ImportCommitPayload extends ImportRequestPayload {
  profile_name: string | null;
}

interface ImportUndoPayload {
  batch_id: string;
}

interface DeleteRulePayload {
  id: string;
}

interface RotateRecoveryPayload {
  current_password: string;
}

export const desktop = {
  unlock: (password: string) => call<DemoBundle>("unlock", { password }),
  takeRecoveryKey: () => call<string | null>("take_recovery_key"),
  importPreview: (request: ImportRequestPayload) =>
    call<ImportPreviewDto>("import_preview", { request }),
  importCommit: (request: ImportCommitPayload) =>
    call<ImportResultDto>("import_commit", { request }),
  importBatches: () => call<ImportBatchDto[]>("import_batches"),
  importUndo: (request: ImportUndoPayload) =>
    call<ImportUndoResultDto>("import_undo", { request }),
  rules: () => call<CategoryRuleDto[]>("rules"),
  ruleSave: (request: RuleInputDto) => call<CategoryRuleDto[]>("rule_save", { request }),
  ruleDelete: (request: DeleteRulePayload) =>
    call<CategoryRuleDto[]>("rule_delete", { request }),
  reconciliation: (request: ReconciliationRequest) =>
    call<ReconciliationDto>("reconciliation", { request }),
  reconciliationStatus: (request: ReconciliationUpdateRequest) =>
    call<ReconciliationDto>("reconciliation_status", { request }),
  currencyState: () => call<CurrencyStateDto>("currency_state"),
  currencyBase: (request: { currency: string }) =>
    call<DemoBundle>("currency_base", { request }),
  fxRateSave: (request: FxRateInputDto) =>
    call<CurrencyStateDto>("fx_rate_save", { request }),
  fxFetch: (request: { consent: boolean }) =>
    call<FxFetchResultDto>("fx_fetch", { request }),
  accountCreate: (request: NewAccountDto) =>
    call<DemoBundle>("account_create", { request }),
  currencyConvert: (request: ConversionInputDto) =>
    call<ConversionOutcomeDto>("currency_convert", { request }),
  insightSilence: (request: InsightSilenceRequest) =>
    call<DemoBundle>("insight_silence", { request }),
  invoiceCreate: (request: NewInvoiceDto) =>
    call<DemoBundle>("invoice_create", { request }),
  invoicePay: (request: InvoicePayDto) => call<DemoBundle>("invoice_pay", { request }),
  securityState: () => call<SecurityStateDto>("security_state"),
  privacySet: (request: PrivacyModeRequest) =>
    call<SecurityStateDto>("privacy_set", { request }),
  autoLockSet: (request: AutoLockRequest) =>
    call<SecurityStateDto>("auto_lock_set", { request }),
  passwordChange: (request: PasswordChangeRequest) =>
    call<SecurityStateDto>("password_change", { request }),
  recoveryRotate: (request: RotateRecoveryPayload) =>
    call<RecoveryKeyDto>("recovery_rotate", { request }),
  recoveryUnlock: (request: RecoveryUnlockRequest) =>
    call<RecoveryUnlockDto>("recovery_unlock", { request }),
  lock: () => call<void>("lock"),
  addTransaction: (input: NewTransaction) => call<string>("add_transaction", { input }),
  undo: () => call<boolean>("undo"),
  redo: () => call<boolean>("redo"),
  save: () => call<void>("save"),
  backupExport: (request: BackupExportRequest) =>
    call<BackupExportDto>("backup_export", { request }),
  backupRestore: (request: BackupRestoreRequest) =>
    call<BackupRestoreDto>("backup_restore", { request }),
  exportCsv: (label: string) => call<string>("export_csv", { label }),
};
