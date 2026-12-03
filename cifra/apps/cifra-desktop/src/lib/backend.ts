/**
 * Ponte applicativo. In Tauri i comandi passano dall'invoke; nella preview web
 * chiamano il server Rust di sviluppo su /api. Nessun calcolo in TypeScript.
 */
import type { BackupExportDto } from "../bindings/BackupExportDto";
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
import type { ReconciliationDto } from "../bindings/ReconciliationDto";
import type { ReconciliationRequest } from "../bindings/ReconciliationRequest";
import type { ReconciliationUpdateRequest } from "../bindings/ReconciliationUpdateRequest";
import type { RuleInputDto } from "../bindings/RuleInputDto";
import type { NewAccountDto } from "../bindings/NewAccountDto";
import type { PasswordChangeRequest } from "../bindings/PasswordChangeRequest";
import type { RecoveryKeyDto } from "../bindings/RecoveryKeyDto";
import type { RecoveryUnlockRequest } from "../bindings/RecoveryUnlockRequest";
import type { SecurityStateDto } from "../bindings/SecurityStateDto";
import { demo } from "./demo";
import { messageForPayload } from "./errors";
import { tr } from "./i18n";
import { desktop, isDesktop } from "./tauri";

export interface ImportRequest {
  account_id: string;
  file_name: string;
  content: string;
  mapping: ImportMappingDto | null;
}

export interface ImportCommitRequest extends ImportRequest {
  profile_name: string | null;
}

export class BackendError extends Error {}

async function post<T>(path: string, body: unknown): Promise<T> {
  let response: Response;
  try {
    response = await fetch(path, {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify(body),
    });
  } catch {
    throw new BackendError(
      tr(
        "Server di anteprima non raggiungibile. Avvia `cargo run -p cifra-api --bin dev_server` e riprova.",
      ),
    );
  }
  const payload = (await response.json().catch(() => null)) as
    | { code?: string; error?: string }
    | T
    | null;
  if (!response.ok) {
    throw new BackendError(messageForPayload(payload));
  }
  return payload as T;
}

/** Carica lo stato persistente della preview; se il server manca, usa il JSON demo. */
export async function loadBundle(): Promise<DemoBundle> {
  if (isDesktop()) return demo;
  try {
    const response = await fetch("/api/bundle");
    if (!response.ok) return demo;
    return (await response.json()) as DemoBundle;
  } catch {
    return demo;
  }
}

export async function previewImport(request: ImportRequest): Promise<ImportPreviewDto> {
  if (isDesktop()) return desktop.importPreview(request);
  return post<ImportPreviewDto>("/api/import/preview", request);
}

export async function commitImport(request: ImportCommitRequest): Promise<ImportResultDto> {
  if (isDesktop()) return desktop.importCommit(request);
  return post<ImportResultDto>("/api/import/commit", request);
}

export async function listImportBatches(): Promise<ImportBatchDto[]> {
  if (isDesktop()) return desktop.importBatches();
  try {
    const response = await fetch("/api/import/batches");
    if (!response.ok) return [];
    return (await response.json()) as ImportBatchDto[];
  } catch {
    return [];
  }
}

export async function undoImport(batchId: string): Promise<ImportUndoResultDto> {
  if (isDesktop()) return desktop.importUndo({ batch_id: batchId });
  return post<ImportUndoResultDto>("/api/import/undo", { batch_id: batchId });
}

export async function listRules(): Promise<CategoryRuleDto[]> {
  if (isDesktop()) return desktop.rules();
  try {
    const response = await fetch("/api/rules");
    if (!response.ok) return [];
    return (await response.json()) as CategoryRuleDto[];
  } catch {
    return [];
  }
}

export async function saveRule(request: RuleInputDto): Promise<CategoryRuleDto[]> {
  if (isDesktop()) return desktop.ruleSave(request);
  return post<CategoryRuleDto[]>("/api/rules/save", request);
}

export async function deleteRule(id: string): Promise<CategoryRuleDto[]> {
  if (isDesktop()) return desktop.ruleDelete({ id });
  return post<CategoryRuleDto[]>("/api/rules/delete", { id });
}

export async function loadReconciliation(
  request: ReconciliationRequest,
): Promise<ReconciliationDto> {
  if (isDesktop()) return desktop.reconciliation(request);
  return post<ReconciliationDto>("/api/reconciliation", request);
}

export async function updateReconciliation(
  request: ReconciliationUpdateRequest,
): Promise<ReconciliationDto> {
  if (isDesktop()) return desktop.reconciliationStatus(request);
  return post<ReconciliationDto>("/api/reconciliation/status", request);
}

export async function loadCurrency(): Promise<CurrencyStateDto> {
  if (isDesktop()) return desktop.currencyState();
  const response = await fetch("/api/currency");
  if (!response.ok) {
    throw new BackendError(messageForPayload(await response.json().catch(() => null)));
  }
  return (await response.json()) as CurrencyStateDto;
}

export async function setBaseCurrency(currency: string): Promise<DemoBundle> {
  if (isDesktop()) return desktop.currencyBase({ currency });
  return post<DemoBundle>("/api/currency/base", { currency });
}

export async function saveFxRate(request: FxRateInputDto): Promise<CurrencyStateDto> {
  if (isDesktop()) return desktop.fxRateSave(request);
  return post<CurrencyStateDto>("/api/currency/rate", request);
}

export async function fetchEcbRates(consent: boolean): Promise<FxFetchResultDto> {
  if (isDesktop()) return desktop.fxFetch({ consent });
  return post<FxFetchResultDto>("/api/currency/fetch", { consent });
}

export async function createCurrencyAccount(request: NewAccountDto): Promise<DemoBundle> {
  if (isDesktop()) return desktop.accountCreate(request);
  return post<DemoBundle>("/api/account/create", request);
}

export async function convertCurrency(request: ConversionInputDto): Promise<ConversionOutcomeDto> {
  if (isDesktop()) return desktop.currencyConvert(request);
  return post<ConversionOutcomeDto>("/api/currency/convert", request);
}

export async function loadSecurity(): Promise<SecurityStateDto> {
  if (isDesktop()) return desktop.securityState();
  const response = await fetch("/api/security");
  if (!response.ok) {
    throw new BackendError(messageForPayload(await response.json().catch(() => null)));
  }
  return (await response.json()) as SecurityStateDto;
}

export async function setPrivacyMode(enabled: boolean): Promise<SecurityStateDto> {
  if (isDesktop()) return desktop.privacySet({ enabled });
  return post<SecurityStateDto>("/api/security/privacy", { enabled });
}

export async function setAutoLock(minutes: number): Promise<SecurityStateDto> {
  if (isDesktop()) return desktop.autoLockSet({ minutes });
  return post<SecurityStateDto>("/api/security/auto-lock", { minutes });
}

export async function changePassword(request: PasswordChangeRequest): Promise<SecurityStateDto> {
  if (isDesktop()) return desktop.passwordChange(request);
  return post<SecurityStateDto>("/api/security/password", request);
}

export async function rotateRecovery(currentPassword: string): Promise<RecoveryKeyDto> {
  if (isDesktop()) return desktop.recoveryRotate({ current_password: currentPassword });
  return post<RecoveryKeyDto>("/api/security/recovery/rotate", { current_password: currentPassword });
}

export async function recoverWithRecoveryKey(
  request: RecoveryUnlockRequest,
): Promise<{ recovery_key: string; bundle?: DemoBundle }> {
  if (isDesktop()) return desktop.recoveryUnlock(request);
  const result = await post<RecoveryKeyDto>("/api/security/recover", request);
  return { recovery_key: result.recovery_key };
}

export async function verifyPassword(password: string): Promise<void> {
  if (isDesktop()) return;
  await post<{ ok: boolean }>("/api/security/verify", { password });
}

export async function exportBackup(password: string): Promise<BackupExportDto> {
  if (isDesktop()) return desktop.backupExport({ password });
  return post<BackupExportDto>("/api/backup/export", { password });
}

export async function restoreBackup(
  request: BackupRestoreRequest,
): Promise<BackupRestoreDto> {
  if (isDesktop()) return desktop.backupRestore(request);
  return post<BackupRestoreDto>("/api/backup/restore", request);
}

export async function setInsightSilenced(
  request: InsightSilenceRequest,
): Promise<DemoBundle> {
  if (isDesktop()) return desktop.insightSilence(request);
  return post<DemoBundle>("/api/insights/silence", request);
}

export async function createInvoice(request: NewInvoiceDto): Promise<DemoBundle> {
  if (isDesktop()) return desktop.invoiceCreate(request);
  return post<DemoBundle>("/api/billing/create", request);
}

export async function payInvoice(request: InvoicePayDto): Promise<DemoBundle> {
  if (isDesktop()) return desktop.invoicePay(request);
  return post<DemoBundle>("/api/billing/pay", request);
}

export async function lockSession(): Promise<void> {
  if (isDesktop()) {
    await desktop.lock();
  }
}
