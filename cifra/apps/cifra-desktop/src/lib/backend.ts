/**
 * Ponte applicativo. In Tauri i comandi passano dall'invoke; nella preview web
 * chiamano il server Rust di sviluppo su /api. Nessun calcolo in TypeScript.
 */
import type { BackupExportDto } from "../bindings.specta";
import type { AmountParseRequest } from "../bindings.specta";
import type { BackupRestoreDto } from "../bindings.specta";
import type { BackupRestoreRequest } from "../bindings.specta";
import type {
  BenchmarkComparisonDto,
  BenchmarkComparisonRequest,
  BenchmarkDto,
  BenchmarkImportRequest,
} from "../bindings.specta";
import type { InsightSettingsDto } from "../bindings.specta";
import type { DemoBundle } from "../bindings.specta";
import type { ExportFileDto } from "../bindings.specta";
import type { ConversionInputDto } from "../bindings.specta";
import type { ConversionOutcomeDto } from "../bindings.specta";
import type { CurrencyStateDto } from "../bindings.specta";
import type { FxFetchResultDto } from "../bindings.specta";
import type { FxHistoryResultDto } from "../bindings.specta";
import type { FxRateInputDto } from "../bindings.specta";
import type { CategoryRuleDto } from "../bindings.specta";
import type { ImportBatchDto } from "../bindings.specta";
import type { ImportMappingDto } from "../bindings.specta";
import type { ImportPreviewDto } from "../bindings.specta";
import type { ImportResultDto } from "../bindings.specta";
import type { ImportUndoResultDto } from "../bindings.specta";
import type { HistoryActionDto } from "../bindings.specta";
import type { InsightSilenceRequest } from "../bindings.specta";
import type { InvoicePayDto } from "../bindings.specta";
import type { NewInvoiceDto } from "../bindings.specta";
import type { ReconciliationDto } from "../bindings.specta";
import type { ReconciliationRequest } from "../bindings.specta";
import type { ReconciliationUpdateRequest } from "../bindings.specta";
import type { RuleInputDto } from "../bindings.specta";
import type { SavedLedgerFilterDto } from "../bindings.specta";
import type { SavedLedgerFilterInput } from "../bindings.specta";
import type { MoneyDto } from "../bindings.specta";
import type { NewAccountDto } from "../bindings.specta";
import type { NewTransaction } from "../bindings.specta";
import type { PriceImportOutcomeDto } from "../bindings.specta";
import type { PriceImportRequest } from "../bindings.specta";
import type { PriceInputDto } from "../bindings.specta";
import type { PasswordChangeRequest } from "../bindings.specta";
import type { RecoveryKeyDto } from "../bindings.specta";
import type { RecoveryUnlockRequest } from "../bindings.specta";
import type { ReportExportRequest } from "../bindings.specta";
import type { SecurityStateDto } from "../bindings.specta";
import type { SecurityOperationInput } from "../bindings.specta";
import type { UpdateTransaction } from "../bindings.specta";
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

export async function loadLedgerFilters(): Promise<SavedLedgerFilterDto[]> {
  if (isDesktop()) return desktop.ledgerFilters();
  const response = await fetch("/api/filters");
  if (!response.ok) {
    throw new BackendError(messageForPayload(await response.json().catch(() => null)));
  }
  return (await response.json()) as SavedLedgerFilterDto[];
}

export async function saveLedgerFilter(
  request: SavedLedgerFilterInput,
): Promise<SavedLedgerFilterDto[]> {
  if (isDesktop()) return desktop.ledgerFilterSave(request);
  return post<SavedLedgerFilterDto[]>("/api/filters/save", request);
}

export async function deleteLedgerFilter(id: string): Promise<SavedLedgerFilterDto[]> {
  if (isDesktop()) return desktop.ledgerFilterDelete(id);
  return post<SavedLedgerFilterDto[]>("/api/filters/delete", { id });
}

export async function parseAmountInput(request: AmountParseRequest): Promise<MoneyDto> {
  if (isDesktop()) return desktop.amountParse(request);
  return post<MoneyDto>("/api/amount/parse", request);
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

export async function addTransaction(request: NewTransaction): Promise<DemoBundle> {
  if (isDesktop()) return desktop.addTransaction(request);
  return post<DemoBundle>("/api/transactions/add", request);
}

export async function executeSecurityOperation(
  request: SecurityOperationInput,
): Promise<DemoBundle> {
  if (isDesktop()) return desktop.securityOperation(request);
  return post<DemoBundle>("/api/securities/operation", request);
}

export async function updateTransaction(request: UpdateTransaction): Promise<DemoBundle> {
  if (isDesktop()) return desktop.updateTransaction(request);
  return post<DemoBundle>("/api/transactions/update", request);
}

export async function deleteTransaction(id: string): Promise<DemoBundle> {
  if (isDesktop()) return desktop.deleteTransaction(id);
  return post<DemoBundle>("/api/transactions/delete", { id });
}

export async function undoTransaction(): Promise<HistoryActionDto> {
  if (isDesktop()) return desktop.undo();
  return post<HistoryActionDto>("/api/transactions/undo", {});
}

export async function redoTransaction(): Promise<HistoryActionDto> {
  if (isDesktop()) return desktop.redo();
  return post<HistoryActionDto>("/api/transactions/redo", {});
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

export async function fetchYahooRates(
  consent: boolean,
  from: string,
  to: string,
): Promise<FxHistoryResultDto> {
  const request = { consent, from, to };
  if (isDesktop()) return desktop.fxHistoryFetch(request);
  return post<FxHistoryResultDto>("/api/currency/fetch-yahoo", request);
}

export async function saveSecurityPrice(input: PriceInputDto): Promise<DemoBundle> {
  if (isDesktop()) return desktop.securityPrice(input);
  return post<DemoBundle>("/api/securities/price", input);
}

export async function importSecurityPrices(
  request: PriceImportRequest,
): Promise<PriceImportOutcomeDto> {
  if (isDesktop()) return desktop.securityPricesImport(request);
  return post<PriceImportOutcomeDto>("/api/securities/prices/import", request);
}

export async function listBenchmarks(): Promise<BenchmarkDto[]> {
  if (isDesktop()) return desktop.benchmarks();
  try {
    const response = await fetch("/api/benchmarks");
    if (!response.ok) return [];
    return (await response.json()) as BenchmarkDto[];
  } catch {
    return [];
  }
}

export async function importBenchmark(
  request: BenchmarkImportRequest,
): Promise<BenchmarkDto> {
  if (isDesktop()) return desktop.benchmarkImport(request);
  return post<BenchmarkDto>("/api/benchmarks/import", request);
}

export async function compareBenchmark(
  request: BenchmarkComparisonRequest,
): Promise<BenchmarkComparisonDto> {
  if (isDesktop()) return desktop.benchmarkCompare(request);
  return post<BenchmarkComparisonDto>("/api/benchmarks/compare", request);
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

export async function exportReport(request: ReportExportRequest): Promise<ExportFileDto> {
  if (isDesktop()) return desktop.reportExport(request);
  return post<ExportFileDto>("/api/report/export", request);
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

export async function setInsightSettings(
  request: InsightSettingsDto,
): Promise<DemoBundle> {
  if (isDesktop()) return desktop.insightSettingsSet(request);
  return post<DemoBundle>("/api/insights/settings", request);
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
