/**
 * Ponte applicativo. In Tauri i comandi passano dall'invoke; nella preview web
 * chiamano il server Rust di sviluppo su /api. Nessun calcolo in TypeScript.
 */
import type { BackupExportDto } from "../bindings.specta";
import type { ArchiveReportDto, ArchiveReportRequest } from "../bindings.specta";
import type { AmountParseRequest } from "../bindings.specta";
import type { BackupRestoreDto } from "../bindings.specta";
import type { BackupRestoreRequest } from "../bindings.specta";
import type { ComparisonDto, ComparisonRequest } from "../bindings.specta";
import type { SavingsDto, SavingsRequest } from "../bindings.specta";
import type { CashflowDto, CashflowRequest } from "../bindings.specta";
import type {
  ActivitySummaryDto,
  ActivitySummaryRequest,
} from "../bindings.specta";
import type {
  CounterpartiesOverviewDto,
  CreateCustomerRequest,
  CreateCustomerResponse,
  DocumentOverviewDto,
  DocumentsRequest,
  OpenItemsOverviewDto,
} from "../bindings.specta";
import type {
  BenchmarkComparisonDto,
  BenchmarkComparisonRequest,
  BenchmarkDto,
  BenchmarkImportRequest,
  BenchmarkYahooRequest,
} from "../bindings.specta";
import type {
  BondLadderConfigDto,
  BondLadderDto,
  BondLadderRequest,
  BondLadderPlanDto,
  BondLadderPlanRequest,
  FireMonteCarloDto,
  FireMonteCarloRequest,
  MonteCarloDto,
  MonteCarloRequest,
  PortfolioRegisterDto,
  PortfolioRegisterRequest,
  AllocationReportDto,
  AllocationRequest,
  PolicyDeleteRequest,
  PolicySaveRequest,
  RiskDto,
  RiskRequest,
  VaultDeleteRequest,
  VaultDownloadRequest,
  VaultDto,
  VaultFileDto,
  VaultRequest,
  VaultSaveRequest,
  ChronologyDto,
  ChronologyRequest,
  SearchDto,
  SearchRequest,
  BacktestDto,
  BacktestRequest,
  CurrencyDto,
  CurrencyReportRequest,
  NetworkConsentRequest,
  NetworkDto,
  NetworkRequest,
  ClearDeductibleTagRequest,
  DeductibleDto,
  DeductibleRequest,
  SetDeductibleTagRequest,
  TaxDeadlinesDto,
  TaxDeadlinesRequest,
  TaxRulesDto,
  TaxRulesRequest,
  ExportArchiveDto,
  TransferDto,
  TransferExportRequest,
  TransferFileRequest,
  TransferImportDto,
  TransferPreviewDto,
  TransferRequest,
  CostsDto,
  CostsRequest,
  EvolutionDto,
  EvolutionRequest,
  VehiclesDto,
  VehiclesRequest,
  PensionDto,
  PensionRequest,
  CreditsDto,
  CreditsRequest,
  DecumulationDto,
  DecumulationRequest,
  MortgageSimulatorDto,
  MortgageSimulatorRequest,
  LifeLineDto,
  LifeLineRequest,
  LifeEventSaveRequest,
  LifeEventDeleteRequest,
  ScenarioCompareDto,
  ScenarioCompareRequest,
  ScenarioDeleteRequest,
  ScenarioListDto,
  ScenarioSaveRequest,
  AnnualTaxDto,
  AnnualTaxRequest,
  DeclarationDto,
  DeclarationRequest,
  DebtsDto,
  DebtsRequest,
  RealizedDto,
  RealizedRequest,
  SellSimulatorDto,
  SellSimulatorRequest,
  PassiveIncomeDto,
  PassiveIncomeRequest,
  LotsRegisterDto,
  LotsRequest,
  PerformanceReportDto,
  PerformanceRequest,
  SecurityCardDto,
  SecurityCardRequest,
  SecurityOperationsDto,
  SecurityOperationsRequest,
  PropertyAnalysisDto,
  PropertyAnalysisRequest,
  PropertyConfigDto,
  PropertyPortfolioDto,
  PropertyPortfolioRequest,
} from "../bindings.specta";
import type { InsightSettingsDto } from "../bindings.specta";
import type {
  EnvelopeDeleteRequest,
  EnvelopeSaveRequest,
  EnvelopesDto,
  EnvelopesRequest,
  InsightsDto,
  InsightsRequest,
} from "../bindings.specta";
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
import type { MnyPreviewDto } from "../bindings.specta";
import type { MifidBankHistoryDto } from "../bindings.specta";
import type { RendicontiPreviewDto } from "../bindings.specta";
import type { HistoryActionDto } from "../bindings.specta";
import type { InsightSilenceRequest } from "../bindings.specta";
import type { InvoicePayDto } from "../bindings.specta";
import type { NewInvoiceDto } from "../bindings.specta";
import type { ReconciliationDto } from "../bindings.specta";
import type { ReconciliationRequest } from "../bindings.specta";
import type { ReconciliationUpdateRequest } from "../bindings.specta";
import type { RuleInputDto } from "../bindings.specta";
import type { CategoriesOverviewDto } from "../bindings.specta";
import type { FlowEntriesDto } from "../bindings.specta";
import type { FlowEntriesRequest } from "../bindings.specta";
import type { FlowsDto } from "../bindings.specta";
import type { FlowsRequest } from "../bindings.specta";
import type { BudgetDto } from "../bindings.specta";
import type { AgendaDto, AgendaRequest } from "../bindings.specta";
import type { ScheduleDeleteRequest } from "../bindings.specta";
import type { ScheduleDto } from "../bindings.specta";
import type { ScheduleRequest } from "../bindings.specta";
import type { ScheduleSetRequest } from "../bindings.specta";
import type { BudgetRequest } from "../bindings.specta";
import type { BudgetSetRequest } from "../bindings.specta";
import type { ExpensesDto } from "../bindings.specta";
import type { ExpensesRequest } from "../bindings.specta";
import type { IncomeOverviewDto } from "../bindings.specta";
import type { IncomeOverviewRequest } from "../bindings.specta";
import type { CategoriesRequest } from "../bindings.specta";
import type { CategoryEssentialRequest } from "../bindings.specta";
import type { CategoryTagRequest } from "../bindings.specta";
import type { PayeeMergeDto } from "../bindings.specta";
import type { PayeeMergeRequest } from "../bindings.specta";
import type { PayeesDto } from "../bindings.specta";
import type { PayeesRequest } from "../bindings.specta";
import type { RuleTestsDto } from "../bindings.specta";
import type { RuleTestsRequest } from "../bindings.specta";
import type { SavedLedgerFilterDto } from "../bindings.specta";
import type { SavedLedgerFilterInput } from "../bindings.specta";
import type {
  MifidAdequacyDto,
  MifidAdequacyRequest,
  MifidHistoryDto,
  MifidLiveDto,
  MifidReportDto,
  MoneyDto,
  ProfileDto,
  ProfileHistoryDto,
  ProfileHistoryRequest,
  ProfileRequest,
  RebalanceDto,
  RebalanceRequest,
  RebalanceTargetsSetRequest,
} from "../bindings.specta";
import type { LedgerSelectionDto, LedgerSelectionRequest } from "../bindings.specta";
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
import type { VaultStateDto } from "../bindings.specta";
import type { SecurityOperationInput } from "../bindings.specta";
import type { UpdateTransaction } from "../bindings.specta";
import type { YahooPriceImportDto, YahooPriceImportRequest } from "../bindings.specta";
import type { YahooSeriesDto, YahooSeriesRequest } from "../bindings.specta";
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

export interface MnyImportRequest {
  file_name: string;
  content_base64: string;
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

async function get<T>(path: string): Promise<T> {
  let response: Response;
  try {
    response = await fetch(path);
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

export async function previewMnyImport(request: MnyImportRequest): Promise<MnyPreviewDto> {
  if (isDesktop()) return desktop.mnyImportPreview(request);
  return post<MnyPreviewDto>("/api/import/mny/preview", request);
}

export async function commitMnyImport(request: MnyImportRequest): Promise<ImportResultDto> {
  if (isDesktop()) return desktop.mnyImportCommit(request);
  return post<ImportResultDto>("/api/import/mny/commit", request);
}

export async function previewRendicontiImport(
  request: MnyImportRequest,
): Promise<RendicontiPreviewDto> {
  if (isDesktop()) return desktop.rendicontiImportPreview(request);
  return post<RendicontiPreviewDto>("/api/import/rendiconti/preview", request);
}

export async function commitRendicontiImport(
  request: MnyImportRequest,
): Promise<ImportResultDto> {
  if (isDesktop()) return desktop.rendicontiImportCommit(request);
  return post<ImportResultDto>("/api/import/rendiconti/commit", request);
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

/** Anagrafica dei beneficiari con totali e duplicati suggeriti dal motore. */
export async function payees(request: PayeesRequest): Promise<PayeesDto> {
  if (isDesktop()) return desktop.payees(request);
  return post<PayeesDto>("/api/payees", request);
}

/** Unisce due beneficiari: le scritture passano a quello tenuto. */
export async function payeeMerge(request: PayeeMergeRequest): Promise<PayeeMergeDto> {
  if (isDesktop()) return desktop.payeeMerge(request);
  return post<PayeeMergeDto>("/api/payees/merge", request);
}

/** Calendario di scadenze e ricorrenze: voci, mesi con totali, tipi e stati. */
export async function schedule(request: ScheduleRequest): Promise<ScheduleDto> {
  if (isDesktop()) return desktop.schedule(request);
  return post<ScheduleDto>("/api/schedule", request);
}

/**
 * L'Agenda del giorno: scadenze entro trenta giorni, conti da riconciliare,
 * import in bozza e dati vecchi, con conteggi e dichiarazioni del motore.
 */
export async function agenda(request: AgendaRequest): Promise<AgendaDto> {
  if (isDesktop()) return desktop.agenda(request);
  return post<AgendaDto>("/api/agenda", request);
}

/**
 * Il registro del portafoglio alla data: righe, pesi, P/L e filtri applicati
 * dal motore, con la dichiarazione del registro vuoto e del limite di righe.
 */
export async function portfolioRegister(
  request: PortfolioRegisterRequest,
): Promise<PortfolioRegisterDto> {
  if (isDesktop()) return desktop.portfolioRegister(request);
  return post<PortfolioRegisterDto>("/api/portfolio/register", request);
}

export async function securityCard(
  request: SecurityCardRequest,
): Promise<SecurityCardDto> {
  if (isDesktop()) return desktop.securityCard(request);
  return post<SecurityCardDto>("/api/securities/card", request);
}

export async function investmentIncome(
  request: PassiveIncomeRequest,
): Promise<PassiveIncomeDto> {
  if (isDesktop()) return desktop.investmentIncome(request);
  return post<PassiveIncomeDto>("/api/portfolio/income", request);
}

export async function annualTax(
  request: AnnualTaxRequest,
): Promise<AnnualTaxDto> {
  if (isDesktop()) return desktop.annualTax(request);
  return post<AnnualTaxDto>("/api/tax/annual", request);
}

/**
 * FIS-2 — Plus e minusvalenze: righe di scarico, risultato latente e
 * minusvalenze riportabili con scadenza dal motore.
 */
export async function realized(request: RealizedRequest): Promise<RealizedDto> {
  if (isDesktop()) return desktop.realized(request);
  return post<RealizedDto>("/api/tax/realized", request);
}

/**
 * FIS-3 — Simulatore «se vendo oggi»: lotti aperti, imposta stimata e netto
 * arrivano dal motore, così come la compensazione dei riporti.
 */
export async function sellSimulator(
  request: SellSimulatorRequest,
): Promise<SellSimulatorDto> {
  if (isDesktop()) return desktop.sellSimulator(request);
  return post<SellSimulatorDto>("/api/tax/sell-simulator", request);
}

/**
 * PAT-6 — Debiti e prestiti: stato, piano e simulazioni dal motore.
 */
export async function debts(request: DebtsRequest): Promise<DebtsDto> {
  if (isDesktop()) return desktop.debts(request);
  return post<DebtsDto>("/api/debts", request);
}

/**
 * FIS-4 — Prospetto di supporto alla dichiarazione: righe per quadro,
 * riporti e dati mancanti arrivano dal motore.
 */
export async function declaration(
  request: DeclarationRequest,
): Promise<DeclarationDto> {
  if (isDesktop()) return desktop.declaration(request);
  return post<DeclarationDto>("/api/tax/declaration", request);
}

export async function allocationReport(
  request: AllocationRequest,
): Promise<AllocationReportDto> {
  if (isDesktop()) return desktop.allocation(request);
  return post<AllocationReportDto>("/api/portfolio/allocation", request);
}

/** INV-6 — Rischio: misure di mercato, concentrazione, copertura. */
export async function riskReport(request: RiskRequest): Promise<RiskDto> {
  if (isDesktop()) return desktop.risk(request);
  return post<RiskDto>("/api/risk", request);
}

/** INV-7 — Costi: TER, commissioni, bollo e impatto composto. */
export async function costsReport(request: CostsRequest): Promise<CostsDto> {
  if (isDesktop()) return desktop.costs(request);
  return post<CostsDto>("/api/costs", request);
}

/** PAT-2 — Evoluzione: serie mensile scomposta, totali e pietre miliari. */
export async function evolutionReport(request: EvolutionRequest): Promise<EvolutionDto> {
  if (isDesktop()) return desktop.evolution(request);
  return post<EvolutionDto>("/api/wealth/evolution", request);
}

/** PAT-4 — Veicoli e beni durevoli: deprezzamento da valutazioni datate. */
export async function vehiclesReport(request: VehiclesRequest): Promise<VehiclesDto> {
  if (isDesktop()) return desktop.vehicles(request);
  return post<VehiclesDto>("/api/wealth/vehicles", request);
}

/** PAT-5 — Previdenza e TFR: crescita da valutazioni datate, pensione pubblica stimata. */
export async function pensionReport(request: PensionRequest): Promise<PensionDto> {
  if (isDesktop()) return desktop.pension(request);
  return post<PensionDto>("/api/wealth/pension", request);
}

/** PAT-8 — Crediti e altri beni: variazione dei crediti da valutazioni datate. */
export async function creditsReport(request: CreditsRequest): Promise<CreditsDto> {
  if (isDesktop()) return desktop.credits(request);
  return post<CreditsDto>("/api/wealth/credits", request);
}

export async function runDecumulation(
  request: DecumulationRequest,
): Promise<DecumulationDto> {
  if (isDesktop()) return desktop.decumulation(request);
  return post<DecumulationDto>("/api/planning/decumulation", request);
}

/** PIA-7 — Mutui e debiti: simulatore. Confronto fra scenari sullo stesso debito. */
export async function runMortgageSimulator(
  request: MortgageSimulatorRequest,
): Promise<MortgageSimulatorDto> {
  if (isDesktop()) return desktop.mortgageSimulator(request);
  return post<MortgageSimulatorDto>("/api/planning/mortgage-simulator", request);
}

/** PIA-8 — Linea della vita: proiezione deterministica anno per anno con eventi pianificati. */
export async function runLifeLine(request: LifeLineRequest): Promise<LifeLineDto> {
  if (isDesktop()) return desktop.lifeline(request);
  return post<LifeLineDto>("/api/planning/lifeline", request);
}

/** PIA-8 — Salva un evento della linea della vita (inserimento o modifica) e restituisce la linea della vita aggiornata. */
export async function saveLifeEvent(request: LifeEventSaveRequest): Promise<LifeLineDto> {
  if (isDesktop()) return desktop.lifeEventSave(request);
  return post<LifeLineDto>("/api/planning/life-events", request);
}

/** PIA-8 — Cancella un evento della linea della vita e restituisce la linea della vita aggiornata. */
export async function deleteLifeEvent(
  request: LifeEventDeleteRequest,
): Promise<LifeLineDto> {
  if (isDesktop()) return desktop.lifeEventDelete(request);
  return post<LifeLineDto>("/api/planning/life-events/delete", request);
}

/** PIA-9 — Scenari «e se…»: confronto fra due corse (piano o scenario) sulla stessa base, con Monte Carlo appaiato facoltativo. */
export async function runScenarioCompare(
  request: ScenarioCompareRequest,
): Promise<ScenarioCompareDto> {
  if (isDesktop()) return desktop.scenarioCompare(request);
  return post<ScenarioCompareDto>("/api/planning/scenarios/compare", request);
}

/** PIA-9 — Salva uno scenario «e se…» (inserimento o modifica) e restituisce l'elenco aggiornato. */
export async function saveScenario(request: ScenarioSaveRequest): Promise<ScenarioListDto> {
  if (isDesktop()) return desktop.scenarioSave(request);
  return post<ScenarioListDto>("/api/planning/scenarios", request);
}

/** PIA-9 — Cancella uno scenario «e se…» e restituisce l'elenco aggiornato. */
export async function deleteScenario(
  request: ScenarioDeleteRequest,
): Promise<ScenarioListDto> {
  if (isDesktop()) return desktop.scenarioDelete(request);
  return post<ScenarioListDto>("/api/planning/scenarios/delete", request);
}

/** ATT-1 — Riepilogo dell'attività: ricavi, costi, incassi attesi, scadenze in arrivo e andamento. */
export async function runActivitySummary(
  request: ActivitySummaryRequest,
): Promise<ActivitySummaryDto> {
  if (isDesktop()) return desktop.activitySummary(request);
  return post<ActivitySummaryDto>("/api/activity/summary", request);
}

/** ATT-2 — Registro dei documenti emessi: totali, righe, mese, regola e `missing`. */
export async function runDocumentsOverview(
  request: DocumentsRequest,
): Promise<DocumentOverviewDto> {
  if (isDesktop()) return desktop.activityDocuments(request);
  return post<DocumentOverviewDto>("/api/activity/documents", request);
}

/** ATT-3 — Registro delle controparti: totali, righe, mese, regola e `missing`. */
export async function runCounterpartiesOverview(
  request: DocumentsRequest,
): Promise<CounterpartiesOverviewDto> {
  if (isDesktop()) return desktop.activityCounterparties(request);
  return post<CounterpartiesOverviewDto>("/api/activity/counterparties", request);
}

/** ATT-3 — Creazione di un cliente (nome-solo, v1). */
export async function createCustomer(
  request: CreateCustomerRequest,
): Promise<CreateCustomerResponse> {
  if (isDesktop()) return desktop.activityCustomerCreate(request);
  return post<CreateCustomerResponse>("/api/activity/customers/create", request);
}

/** ARC-1 — Anteprima di un report dell'Archivio. */
export async function runArchiveReport(
  request: ArchiveReportRequest,
): Promise<ArchiveReportDto> {
  if (isDesktop()) return desktop.archiveReport(request);
  return post<ArchiveReportDto>("/api/archive/report", request);
}

/** ATT-4 — Registro delle partite aperte: graduatoria, scadenzario, chiuse nel mese. */
export async function runOpenItemsOverview(
  request: DocumentsRequest,
): Promise<OpenItemsOverviewDto> {
  if (isDesktop()) return desktop.activityOpenItems(request);
  return post<OpenItemsOverviewDto>("/api/activity/open-items", request);
}

/**
 * INV-11 — Profilo investitore: questionario, punteggi per dimensione,
 * livello descrittivo e coerenza con volatilità e allocazione effettive.
 * Calcolo senza salvataggio.
 */
export async function profileReport(request: ProfileRequest): Promise<ProfileDto> {
  if (isDesktop()) return desktop.profile(request);
  return post<ProfileDto>("/api/profile", request);
}

/** INV-11 — Salva le risposte del questionario e restituisce il profilo calcolato. */
export async function profileSave(request: ProfileRequest): Promise<ProfileDto> {
  if (isDesktop()) return desktop.profileSave(request);
  return post<ProfileDto>("/api/profile/save", request);
}

/**
 * INV-11 — Storico delle compilazioni e promemoria di rivalutazione annuale.
 * La rotta del dev server è POST (come le altre letture con corpo), non GET.
 */
export async function profileHistory(
  request: ProfileHistoryRequest,
): Promise<ProfileHistoryDto> {
  if (isDesktop()) return desktop.profileHistory(request);
  return post<ProfileHistoryDto>("/api/profile/history", request);
}

/**
 * INV-10 — Ribilanciamento: scostamenti per classe, quota del versamento e
 * ribilanciamento completo, calcolati dal motore.
 */
export async function rebalanceReport(request: RebalanceRequest): Promise<RebalanceDto> {
  if (isDesktop()) return desktop.rebalance(request);
  return post<RebalanceDto>("/api/portfolio/rebalance", request);
}

/** INV-10 — Salva i pesi target per classe e restituisce il report aggiornato. */
export async function rebalanceTargetsSet(
  request: RebalanceTargetsSetRequest,
): Promise<RebalanceDto> {
  if (isDesktop()) return desktop.rebalanceTargetsSet(request);
  return post<RebalanceDto>("/api/portfolio/rebalance/targets", request);
}

export async function riskPolicySave(request: PolicySaveRequest): Promise<RiskDto> {
  if (isDesktop()) return desktop.riskPolicySave(request);
  return post<RiskDto>("/api/risk/policy/save", request);
}

export async function riskPolicyDelete(request: PolicyDeleteRequest): Promise<RiskDto> {
  if (isDesktop()) return desktop.riskPolicyDelete(request);
  return post<RiskDto>("/api/risk/policy/delete", request);
}

export async function performanceReport(
  request: PerformanceRequest,
): Promise<PerformanceReportDto> {
  if (isDesktop()) return desktop.performance(request);
  return post<PerformanceReportDto>("/api/portfolio/performance", request);
}

export async function securityLots(
  request: LotsRequest,
): Promise<LotsRegisterDto> {
  if (isDesktop()) return desktop.securityLots(request);
  return post<LotsRegisterDto>("/api/securities/lots", request);
}

export async function securityOperations(
  request: SecurityOperationsRequest,
): Promise<SecurityOperationsDto> {
  if (isDesktop()) return desktop.securityOperations(request);
  return post<SecurityOperationsDto>("/api/securities/operations", request);
}

export async function securityLotsDesktop(
  request: LotsRequest,
): Promise<LotsRegisterDto> {
  return desktop.securityLots(request);
}

/** Aggiunge una scadenza e restituisce il calendario aggiornato. */
export async function scheduleSet(request: ScheduleSetRequest): Promise<ScheduleDto> {
  if (isDesktop()) return desktop.scheduleSet(request);
  return post<ScheduleDto>("/api/schedule/set", request);
}

/** Cancella una scadenza e restituisce il calendario aggiornato. */
export async function scheduleDelete(request: ScheduleDeleteRequest): Promise<ScheduleDto> {
  if (isDesktop()) return desktop.scheduleDelete(request);
  return post<ScheduleDto>("/api/schedule/delete", request);
}

/** Confronto fra due periodi per categoria: somme, differenze e percentuali dal motore. */
export async function compare(request: ComparisonRequest): Promise<ComparisonDto> {
  if (isDesktop()) return desktop.compare(request);
  return post<ComparisonDto>("/api/compare", request);
}

/** Risparmio del periodo, riserva in mesi e tendenza, calcolati dal motore. */
export async function cashflow(request: CashflowRequest): Promise<CashflowDto> {
  if (isDesktop()) return desktop.cashflow(request);
  return post<CashflowDto>("/api/cashflow", request);
}

export async function savings(request: SavingsRequest): Promise<SavingsDto> {
  if (isDesktop()) return desktop.savings(request);
  return post<SavingsDto>("/api/savings", request);
}

/** Riepilogo budget mensile o annuale: righe, totali, conteggi e avvisi. */
export async function budget(request: BudgetRequest): Promise<BudgetDto> {
  if (isDesktop()) return desktop.budget(request);
  return post<BudgetDto>("/api/budget", request);
}

/** Inserisce o aggiorna un budget e restituisce il riepilogo aggiornato. */
export async function budgetSet(request: BudgetSetRequest): Promise<BudgetDto> {
  if (isDesktop()) return desktop.budgetSet(request);
  return post<BudgetDto>("/api/budget/set", request);
}

/** Uscite del periodo: categorie, essenziali, fisse e beneficiari dal motore. */
export async function expenses(request: ExpensesRequest): Promise<ExpensesDto> {
  if (isDesktop()) return desktop.expenses(request);
  return post<ExpensesDto>("/api/expenses/overview", request);
}

/** Entrate per fonte e stagionalità: fonti, serie e ricorrenza dal motore. */
export async function incomeOverview(
  request: IncomeOverviewRequest,
): Promise<IncomeOverviewDto> {
  if (isDesktop()) return desktop.incomeOverview(request);
  return post<IncomeOverviewDto>("/api/income/overview", request);
}

/** Sankey del periodo e confronto col periodo precedente, dal motore. */
export async function flows(request: FlowsRequest): Promise<FlowsDto> {
  if (isDesktop()) return desktop.flows(request);
  return post<FlowsDto>("/api/flows", request);
}

/** Movimenti che compongono un nodo del Sankey: drill-down dal grafico. */
export async function flowEntries(request: FlowEntriesRequest): Promise<FlowEntriesDto> {
  if (isDesktop()) return desktop.flowEntries(request);
  return post<FlowEntriesDto>("/api/flows/entries", request);
}

/** Albero delle categorie, totali e suggerimenti calcolati dal motore. */
export async function categoriesOverview(
  request: CategoriesRequest,
): Promise<CategoriesOverviewDto> {
  if (isDesktop()) return desktop.categoriesOverview(request);
  return post<CategoriesOverviewDto>("/api/categories/overview", request);
}

/** Essenziale o discrezionale: la modifica la applica il motore. */
export async function categoryEssential(
  request: CategoryEssentialRequest,
): Promise<CategoriesOverviewDto> {
  if (isDesktop()) return desktop.categoryEssential(request);
  return post<CategoriesOverviewDto>("/api/categories/essential", request);
}

/** Assegna o toglie un tag: il tag si crea per nome nel motore. */
export async function categoryTag(request: CategoryTagRequest): Promise<CategoriesOverviewDto> {
  if (isDesktop()) return desktop.categoryTag(request);
  return post<CategoriesOverviewDto>("/api/categories/tag", request);
}

/**
 * Mette le regole alla prova sui movimenti reali: esiti, spiegazioni e
 * conteggi li calcola il motore.
 */
export async function ruleTests(request: RuleTestsRequest): Promise<RuleTestsDto> {
  if (isDesktop()) return desktop.ruleTests(request);
  return post<RuleTestsDto>("/api/rules/tests", request);
}

/** Somma di una selezione di righe: la calcola il motore, non il front-end. */
export async function ledgerSelection(
  request: LedgerSelectionRequest,
): Promise<LedgerSelectionDto> {
  if (isDesktop()) return desktop.ledgerSelection(request);
  return post<LedgerSelectionDto>("/api/ledger/selection", request);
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

export async function runYahooSeries(request: YahooSeriesRequest): Promise<YahooSeriesDto> {
  if (isDesktop()) return desktop.yahooSeries(request);
  return post<YahooSeriesDto>("/api/market/yahoo-series", request);
}

export async function importYahooPrices(
  request: YahooPriceImportRequest,
): Promise<YahooPriceImportDto> {
  if (isDesktop()) return desktop.importYahooPrices(request);
  return post<YahooPriceImportDto>("/api/market/yahoo-prices", request);
}

export async function runMifidReport(year: number): Promise<MifidReportDto> {
  if (isDesktop()) return desktop.mifidReport(year);
  return post<MifidReportDto>("/api/reports/mifid", { year });
}

export async function runMifidHistory(asOf: string): Promise<MifidHistoryDto> {
  if (isDesktop()) return desktop.mifidHistory(asOf);
  return post<MifidHistoryDto>("/api/reports/mifid-history", { as_of: asOf });
}

/** Confronto MiFID con la banca, persistito nell'archivio (non nel webview). */
export async function loadMifidBankHistory(): Promise<MifidBankHistoryDto | null> {
  if (isDesktop()) return desktop.mifidBankHistory();
  return get<MifidBankHistoryDto>("/api/reports/mifid-bank");
}

export async function saveMifidBankHistory(
  request: MifidBankHistoryDto,
): Promise<MifidBankHistoryDto> {
  if (isDesktop()) return desktop.setMifidBankHistory(request);
  return post<MifidBankHistoryDto>("/api/reports/mifid-bank", request);
}

export async function runMifidAdequacy(
  request: MifidAdequacyRequest,
): Promise<MifidAdequacyDto> {
  if (isDesktop()) return desktop.mifidAdequacy(request);
  return post<MifidAdequacyDto>("/api/planning/mifid-adequacy", request);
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

export async function importBenchmarkFromYahoo(
  request: BenchmarkYahooRequest,
): Promise<BenchmarkDto> {
  if (isDesktop()) return desktop.benchmarkImportYahoo(request);
  return post<BenchmarkDto>("/api/benchmarks/yahoo", request);
}

export async function compareBenchmark(
  request: BenchmarkComparisonRequest,
): Promise<BenchmarkComparisonDto> {
  if (isDesktop()) return desktop.benchmarkCompare(request);
  return post<BenchmarkComparisonDto>("/api/benchmarks/compare", request);
}

export async function runBondLadder(
  request: BondLadderRequest,
): Promise<BondLadderDto> {
  if (isDesktop()) return desktop.bondLadder(request);
  return post<BondLadderDto>("/api/bonds/ladder", request);
}

export async function runMonteCarlo(
  request: MonteCarloRequest,
): Promise<MonteCarloDto> {
  if (isDesktop()) return desktop.monteCarlo(request);
  return post<MonteCarloDto>("/api/planning/monte-carlo", request);
}

export async function runFireMonteCarlo(
  request: FireMonteCarloRequest,
): Promise<FireMonteCarloDto> {
  if (isDesktop()) return desktop.fireMonteCarlo(request);
  return post<FireMonteCarloDto>("/api/planning/fire", request);
}

/** Configurazione FIRE salvata nell'archivio, non nel webview. */
export async function loadFireConfig(): Promise<FireMonteCarloRequest | null> {
  if (isDesktop()) return desktop.fireConfig();
  return get<FireMonteCarloRequest | null>("/api/planning/fire-config");
}

export async function saveFireConfig(
  request: FireMonteCarloRequest,
): Promise<FireMonteCarloRequest> {
  if (isDesktop()) return desktop.setFireConfig(request);
  return post<FireMonteCarloRequest>("/api/planning/fire-config", request);
}

export async function runMifidLive(asOf: string): Promise<MifidLiveDto> {
  if (isDesktop()) return desktop.mifidLive(asOf);
  return post<MifidLiveDto>("/api/reports/mifid-live", { as_of: asOf });
}

export async function runPropertyAnalysis(
  request: PropertyAnalysisRequest,
): Promise<PropertyAnalysisDto> {
  if (isDesktop()) return desktop.propertyAnalysis(request);
  return post<PropertyAnalysisDto>("/api/property/analysis", request);
}

export async function runPropertyPortfolioAnalysis(
  request: PropertyPortfolioRequest,
): Promise<PropertyPortfolioDto> {
  if (isDesktop()) return desktop.propertyPortfolioAnalysis(request);
  return post<PropertyPortfolioDto>("/api/property/portfolio-analysis", request);
}

/** Assunzioni immobiliari salvate nell'archivio, non nel webview. */
export async function loadPropertyConfig(): Promise<PropertyConfigDto | null> {
  if (isDesktop()) return desktop.propertyConfig();
  return get<PropertyConfigDto | null>("/api/property/config");
}

export async function savePropertyConfig(
  request: PropertyConfigDto,
): Promise<PropertyConfigDto> {
  if (isDesktop()) return desktop.setPropertyConfig(request);
  return post<PropertyConfigDto>("/api/property/config", request);
}

export async function runBondLadderPlan(
  request: BondLadderPlanRequest,
): Promise<BondLadderPlanDto> {
  if (isDesktop()) return desktop.bondLadderPlan(request);
  return post<BondLadderPlanDto>("/api/bonds/plan", request);
}

/** Scelte della scala salvate nell'archivio, non nel webview. */
export async function loadBondLadderConfig(): Promise<BondLadderConfigDto | null> {
  if (isDesktop()) return desktop.bondLadderConfig();
  return get<BondLadderConfigDto | null>("/api/bonds/plan-config");
}

export async function saveBondLadderConfig(
  request: BondLadderConfigDto,
): Promise<BondLadderConfigDto> {
  if (isDesktop()) return desktop.setBondLadderConfig(request);
  return post<BondLadderConfigDto>("/api/bonds/plan-config", request);
}

export async function createCurrencyAccount(request: NewAccountDto): Promise<DemoBundle> {
  if (isDesktop()) return desktop.accountCreate(request);
  return post<DemoBundle>("/api/account/create", request);
}

export async function convertCurrency(request: ConversionInputDto): Promise<ConversionOutcomeDto> {
  if (isDesktop()) return desktop.currencyConvert(request);
  return post<ConversionOutcomeDto>("/api/currency/convert", request);
}

export async function loadVaultState(): Promise<VaultStateDto> {
  if (isDesktop()) return desktop.vaultState();
  return { exists: false, encrypted: true };
}

export async function disableEncryption(): Promise<SecurityStateDto> {
  if (isDesktop()) return desktop.disableEncryption();
  throw new BackendError(tr("Comando disponibile solo nell'app desktop"));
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

export async function insights(request: InsightsRequest): Promise<InsightsDto> {
  if (isDesktop()) return desktop.insights(request);
  return post<InsightsDto>("/api/insights", request);
}

export async function setInsightSilenced(
  request: InsightSilenceRequest,
): Promise<DemoBundle> {
  if (isDesktop()) return desktop.insightSilence(request);
  return post<DemoBundle>("/api/insights/silence", request);
}

export async function envelopes(request: EnvelopesRequest): Promise<EnvelopesDto> {
  if (isDesktop()) return desktop.envelopes(request);
  return post<EnvelopesDto>("/api/envelopes", request);
}

export async function saveEnvelope(request: EnvelopeSaveRequest): Promise<EnvelopesDto> {
  if (isDesktop()) return desktop.envelopeSave(request);
  return post<EnvelopesDto>("/api/envelopes/save", request);
}

export async function deleteEnvelope(request: EnvelopeDeleteRequest): Promise<EnvelopesDto> {
  if (isDesktop()) return desktop.envelopeDelete(request);
  return post<EnvelopesDto>("/api/envelopes/delete", request);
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

/** ARC-2 — Cassaforte documenti: righe, scadenze e collegamenti. */
export async function runVault(request: VaultRequest): Promise<VaultDto> {
  if (isDesktop()) return desktop.vault(request);
  return post<VaultDto>("/api/archive/vault", request);
}

/** ARC-2 — Salva un documento con il suo contenuto in base64. */
export async function runVaultSave(request: VaultSaveRequest): Promise<VaultDto> {
  if (isDesktop()) return desktop.vaultSave(request);
  return post<VaultDto>("/api/archive/vault/save", request);
}

/** ARC-2 — Cancella un documento e il suo contenuto. */
export async function runVaultDelete(request: VaultDeleteRequest): Promise<VaultDto> {
  if (isDesktop()) return desktop.vaultDelete(request);
  return post<VaultDto>("/api/archive/vault/delete", request);
}

/** ARC-2 — Contenuto in chiaro di un documento, per il salvataggio su disco. */
export async function runVaultDownload(request: VaultDownloadRequest): Promise<VaultFileDto> {
  if (isDesktop()) return desktop.vaultDownload(request);
  return post<VaultFileDto>("/api/archive/vault/download", request);
}

/** IMP-3 — Valute e cambi: posizioni estere, conversione ed effetto cambio. */
export async function runCurrency(request: CurrencyReportRequest): Promise<CurrencyDto> {
  if (isDesktop()) return desktop.currency(request);
  return post<CurrencyDto>("/api/settings/currency", request);
}

/** IMP-4 — Rete e provider: consensi, simboli, registro delle chiamate. */
export async function runNetwork(request: NetworkRequest): Promise<NetworkDto> {
  if (isDesktop()) return desktop.network(request);
  return post<NetworkDto>("/api/settings/network", request);
}

/** Cambia il consenso di uno scopo: non fa partire nessuna richiesta. */
export async function setNetworkConsent(
  request: NetworkConsentRequest,
): Promise<NetworkDto> {
  if (isDesktop()) return desktop.networkConsent(request);
  return post<NetworkDto>("/api/settings/network/consent", request);
}

/** PIA-4a — Prova sulla storia: rendimenti veri dal 1990 al 2025. */
export async function runBacktest(request: BacktestRequest): Promise<BacktestDto> {
  if (isDesktop()) return desktop.backtest(request);
  return post<BacktestDto>("/api/plan/backtest", request);
}

/** FIS-5 — Prospetto delle spese taggate per anno d'imposta. */
export async function runDeductible(request: DeductibleRequest): Promise<DeductibleDto> {
  if (isDesktop()) return desktop.deductible(request);
  return post<DeductibleDto>("/api/tax/deductible", request);
}

/** FIS-5 — Assegna o sostituisce il tag di un movimento. */
export async function runDeductibleSet(
  request: SetDeductibleTagRequest,
): Promise<DeductibleDto> {
  if (isDesktop()) return desktop.deductibleSet(request);
  return post<DeductibleDto>("/api/tax/deductible/set", request);
}

/** FIS-5 — Toglie il tag a un movimento. */
export async function runDeductibleClear(
  request: ClearDeductibleTagRequest,
): Promise<DeductibleDto> {
  if (isDesktop()) return desktop.deductibleClear(request);
  return post<DeductibleDto>("/api/tax/deductible/clear", request);
}

/** FIS-6 — Scadenze fiscali: calendario con la fonte accanto a ogni data. */
export async function runTaxDeadlines(
  request: TaxDeadlinesRequest,
): Promise<TaxDeadlinesDto> {
  if (isDesktop()) return desktop.taxDeadlines(request);
  return post<TaxDeadlinesDto>("/api/tax/deadlines", request);
}

/** FIS-7 — Regole in vigore: catalogo con la fonte accanto a ogni numero. */
export async function runTaxRules(request: TaxRulesRequest): Promise<TaxRulesDto> {
  if (isDesktop()) return desktop.taxRules(request);
  return post<TaxRulesDto>("/api/tax/rules", request);
}

/** GLO-8 — Ricerca globale in cinque gruppi. */
export async function runArchiveSearch(request: SearchRequest): Promise<SearchDto> {
  if (isDesktop()) return desktop.archiveSearch(request);
  return post<SearchDto>("/api/search", request);
}

/** ARC-4 — Cronologia delle modifiche: sola lettura del registro. */
export async function runChronology(request: ChronologyRequest): Promise<ChronologyDto> {
  if (isDesktop()) return desktop.chronology(request);
  return post<ChronologyDto>("/api/archive/chronology", request);
}

/** ARC-3 — Stato della pagina: conteggi dell'archivio e registro export. */
export async function runTransfer(request: TransferRequest): Promise<TransferDto> {
  if (isDesktop()) return desktop.transfer(request);
  return post<TransferDto>("/api/archive/transfer", request);
}

/** ARC-3 — Produce il pacchetto sigillato, base64 per il salvataggio. */
export async function runTransferExport(
  request: TransferExportRequest,
): Promise<ExportArchiveDto> {
  if (isDesktop()) return desktop.transferExport(request);
  return post<ExportArchiveDto>("/api/archive/transfer/export", request);
}

/** ARC-3 — Anteprima del pacchetto: nessuna scrittura sull'archivio. */
export async function runTransferPreview(
  request: TransferFileRequest,
): Promise<TransferPreviewDto> {
  if (isDesktop()) return desktop.transferPreview(request);
  return post<TransferPreviewDto>("/api/archive/transfer/preview", request);
}

/** ARC-3 — Applica l'importazione: solo aggiunte, reversibile con Annulla. */
export async function runTransferImport(
  request: TransferFileRequest,
): Promise<TransferImportDto> {
  if (isDesktop()) return desktop.transferImport(request);
  return post<TransferImportDto>("/api/archive/transfer/import", request);
}

export async function lockSession(): Promise<void> {
  if (isDesktop()) {
    await desktop.lock();
  }
}
