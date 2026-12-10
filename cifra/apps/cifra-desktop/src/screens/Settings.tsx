import { useEffect, useState } from "react";
import type { ScreenProps, Theme } from "../App";
import type { CategoryRuleDto } from "../bindings.specta";
import type { ConversionInputDto } from "../bindings.specta";
import type { ConversionOutcomeDto } from "../bindings.specta";
import type { CurrencyStateDto } from "../bindings.specta";
import type { FxRateInputDto } from "../bindings.specta";
import type { NewAccountDto } from "../bindings.specta";
import type { RuleInputDto } from "../bindings.specta";
import { Card } from "../components/Card";
import { ExchangePanel } from "../components/ExchangePanel";
import { Icon } from "../components/Icons";
import {
  convertCurrency,
  changePassword,
  disableEncryption,
  createCurrencyAccount,
  deleteRule,
  exportBackup,
  fetchEcbRates,
  fetchYahooRates,
  listRules,
  loadCurrency,
  loadSecurity,
  restoreBackup,
  saveFxRate,
  saveRule,
  setInsightSettings,
  rotateRecovery,
  setAutoLock,
  setBaseCurrency,
} from "../lib/backend";
import { formatDate, formatMoney, formatNumber } from "../lib/format";
import { it, LOCALES, tr } from "../lib/i18n";

function emptyRule(bundle: ScreenProps["bundle"]): RuleInputDto {
  const category = bundle.categories.find((item) => item.kind === "expense") ?? bundle.categories[0];
  return {
    id: null,
    priority: 10,
    kind: "contains",
    pattern: "",
    category_id: category?.id ?? "",
    min_minor: null,
    max_minor: null,
    enabled: true,
  };
}

function amountText(minor: number | null): string {
  return minor === null ? "" : formatNumber(minor / 100, undefined, 2);
}

function parseAmount(text: string): number | null | undefined {
  const trimmed = text.trim().replace(/\s/g, "");
  if (!trimmed) return null;
  let normalized = trimmed;
  if (normalized.includes(",")) {
    normalized = normalized.replace(/\./g, "").replace(",", ".");
  } else if ((normalized.match(/\./g) ?? []).length > 1) {
    normalized = normalized.replace(/\./g, "");
  }
  if (!/^-?\d+(\.\d{1,2})?$/.test(normalized)) return undefined;
  const value = Number(normalized);
  return Number.isFinite(value) ? Math.round(value * 100) : undefined;
}

function toInput(rule: CategoryRuleDto): RuleInputDto {
  return {
    id: rule.id,
    priority: rule.priority,
    kind: rule.kind,
    pattern: rule.pattern,
    category_id: rule.category_id,
    min_minor: rule.min_minor,
    max_minor: rule.max_minor,
    enabled: rule.enabled,
  };
}

function isoDate(text: string): string {
  const [day, month, year] = text.split("/");
  return year && month && day ? `${year}-${month}-${day}` : text;
}

function previousYearIso(text: string): string {
  const date = new Date(`${text}T00:00:00Z`);
  if (Number.isNaN(date.getTime())) return text;
  date.setUTCFullYear(date.getUTCFullYear() - 1);
  return date.toISOString().slice(0, 10);
}

function latestDirectRate(state: CurrencyStateDto | null, from: string, to: string): string {
  return state?.rates.find((rate) => rate.base === from && rate.quote === to)?.rate ?? "";
}

interface RestoreFile {
  name: string;
  base64: string;
  size: number;
}

const MAX_BACKUP_BYTES = 16 * 1024 * 1024;

function bytesToBase64(bytes: Uint8Array): string {
  let binary = "";
  const chunk = 0x8000;
  for (let offset = 0; offset < bytes.length; offset += chunk) {
    binary += String.fromCharCode(...bytes.subarray(offset, offset + chunk));
  }
  return btoa(binary);
}

function downloadBackup(fileName: string, contentBase64: string): void {
  const binary = atob(contentBase64);
  const bytes = new Uint8Array(binary.length);
  for (let index = 0; index < binary.length; index += 1) {
    bytes[index] = binary.charCodeAt(index);
  }
  const url = URL.createObjectURL(new Blob([bytes], { type: "application/octet-stream" }));
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = fileName;
  document.body.appendChild(anchor);
  anchor.click();
  anchor.remove();
  // Alcuni webview aprono il salvataggio solo dopo aver letto tutto il blob.
  window.setTimeout(() => URL.revokeObjectURL(url), 60_000);
}

function formatBytes(size: number): string {
  if (size >= 1024 * 1024) return `${formatNumber(size / (1024 * 1024), undefined, 1)} MiB`;
  return `${formatNumber(size / 1024, undefined, 1)} KiB`;
}

export function Settings({
  bundle,
  theme,
  density,
  privacy,
  onTheme,
  onDensity,
  onPrivacy,
  onBundle,
  onNavigate,
  security,
  onSecurity,
  onLock,
  locale,
  onLocale,
}: ScreenProps) {
  const [rules, setRules] = useState<CategoryRuleDto[]>([]);
  const [draft, setDraft] = useState<RuleInputDto>(() => emptyRule(bundle));
  const [minText, setMinText] = useState("");
  const [maxText, setMaxText] = useState("");
  const [rulesError, setRulesError] = useState<string | null>(null);
  const [rulesNotice, setRulesNotice] = useState<string | null>(null);
  const [rulesBusy, setRulesBusy] = useState(false);
  const defaultDate = isoDate(bundle.periods[0]?.end ?? bundle.state.last_entry ?? "");
  const [currency, setCurrency] = useState<CurrencyStateDto | null>(null);
  const [baseDraft, setBaseDraft] = useState(bundle.state.base_currency);
  const [rateDraft, setRateDraft] = useState<FxRateInputDto>({
    date: defaultDate,
    base: "EUR",
    quote: "USD",
    rate: "",
  });
  const [accountDraft, setAccountDraft] = useState<NewAccountDto>({
    name: "",
    kind: "asset",
    currency: "USD",
    opened_on: defaultDate,
  });
  const [conversionDraft, setConversionDraft] = useState({
    from: bundle.accounts.find((account) => account.kind === "asset")?.id ?? "",
    to: bundle.accounts.find((account) => account.kind === "asset" && account.currency !== bundle.state.base_currency)?.id ?? "",
    amount: "",
    rate: "",
  });
  const [conversionOutcome, setConversionOutcome] = useState<ConversionOutcomeDto | null>(null);
  const [currencyBusy, setCurrencyBusy] = useState(false);
  const [currencyError, setCurrencyError] = useState<string | null>(null);
  const [currencyNotice, setCurrencyNotice] = useState<string | null>(null);
  const [ecbConsent, setEcbConsent] = useState(false);
  const [yahooFrom, setYahooFrom] = useState(() => previousYearIso(defaultDate));
  const [yahooTo, setYahooTo] = useState(defaultDate);
  const [yahooConsent, setYahooConsent] = useState(false);
  const [currentPassword, setCurrentPassword] = useState("");
  const [newPassword, setNewPassword] = useState("");
  const [confirmPassword, setConfirmPassword] = useState("");
  const [recoveryPassword, setRecoveryPassword] = useState("");
  const [recoveryKey, setRecoveryKey] = useState<string | null>(null);
  const [securityBusy, setSecurityBusy] = useState(false);
  const [securityError, setSecurityError] = useState<string | null>(null);
  const [securityNotice, setSecurityNotice] = useState<string | null>(null);
  const [backupPassword, setBackupPassword] = useState("");
  const [backupConfirm, setBackupConfirm] = useState("");
  const [restorePassword, setRestorePassword] = useState("");
  const [restoreFile, setRestoreFile] = useState<RestoreFile | null>(null);
  const [restoreConfirmed, setRestoreConfirmed] = useState(false);
  const [backupBusy, setBackupBusy] = useState(false);
  const [backupError, setBackupError] = useState<string | null>(null);
  const [backupNotice, setBackupNotice] = useState<string | null>(null);
  const [threshold, setThreshold] = useState(
    String(bundle.insight_settings.concentration_percent),
  );
  const [thresholdBusy, setThresholdBusy] = useState(false);
  const [thresholdError, setThresholdError] = useState<string | null>(null);
  const [thresholdNotice, setThresholdNotice] = useState<string | null>(null);

  const saveThreshold = async () => {
    const value = Number(threshold.replace(/\s/g, "").replace(",", "."));
    if (!Number.isInteger(value) || value < 1 || value > 100) {
      setThresholdError(it.settings.thresholdRange);
      return;
    }
    setThresholdBusy(true);
    setThresholdError(null);
    setThresholdNotice(null);
    try {
      onBundle(await setInsightSettings({ concentration_percent: value }));
      setThreshold(String(value));
      setThresholdNotice(it.settings.thresholdSaved);
    } catch (error) {
      setThresholdError(
        error instanceof Error ? error.message : it.settings.thresholdError,
      );
    } finally {
      setThresholdBusy(false);
    }
  };

  const removeEncryption = async () => {
    if (!security.encrypted) return;
    if (
      !window.confirm(
        tr("Rimuovere la cifratura? Il file del database resterà in chiaro sul disco e si aprirà senza password. I backup cifrati già creati restano validi."),
      )
    ) {
      return;
    }
    setSecurityError(null);
    setSecurityNotice(null);
    setSecurityBusy(true);
    try {
      onSecurity(await disableEncryption());
      setSecurityNotice(
        tr("Cifratura rimossa: al prossimo avvio l'archivio si apre senza password."),
      );
    } catch (error) {
      setSecurityError(
        error instanceof Error ? error.message : tr("Rimozione della cifratura non riuscita"),
      );
    } finally {
      setSecurityBusy(false);
    }
  };

  const submitPassword = async () => {
    setSecurityError(null);
    setSecurityNotice(null);
    if (newPassword.length < security.password_min_length) {
      setSecurityError(
        tr("La nuova password deve avere almeno {n} caratteri.", {
          n: security.password_min_length,
        }),
      );
      return;
    }
    if (newPassword !== confirmPassword) {
      setSecurityError(tr("Le due nuove password non coincidono."));
      return;
    }
    setSecurityBusy(true);
    try {
      onSecurity(
        await changePassword({
          current_password: currentPassword,
          new_password: newPassword,
        }),
      );
      setCurrentPassword("");
      setNewPassword("");
      setConfirmPassword("");
      setSecurityNotice(tr("Password aggiornata. Al prossimo avvio usa quella nuova."));
    } catch (error) {
      setSecurityError(error instanceof Error ? error.message : tr("Cambio password non riuscito"));
    } finally {
      setSecurityBusy(false);
    }
  };

  const generateRecovery = async () => {
    setSecurityError(null);
    setSecurityNotice(null);
    setSecurityBusy(true);
    try {
      const result = await rotateRecovery(recoveryPassword);
      setRecoveryKey(result.recovery_key);
      setRecoveryPassword("");
      setSecurityNotice(tr("Nuova chiave di recupero generata: mostrala una sola volta."));
    } catch (error) {
      setSecurityError(error instanceof Error ? error.message : tr("Generazione chiave non riuscita"));
    } finally {
      setSecurityBusy(false);
    }
  };

  const updateAutoLock = async (minutes: number) => {
    setSecurityError(null);
    setSecurityNotice(null);
    setSecurityBusy(true);
    try {
      onSecurity(await setAutoLock(minutes));
      setSecurityNotice(
        minutes === 1
          ? tr("Blocco automatico impostato a {n} minuto.", { n: minutes })
          : tr("Blocco automatico impostato a {n} minuti.", { n: minutes }),
      );
    } catch (error) {
      setSecurityError(error instanceof Error ? error.message : tr("Impostazione non salvata"));
    } finally {
      setSecurityBusy(false);
    }
  };

  const submitBackupExport = async () => {
    setBackupError(null);
    setBackupNotice(null);
    if (backupPassword.length < 8) {
      setBackupError(tr("La password del backup deve avere almeno 8 caratteri."));
      return;
    }
    if (backupPassword !== backupConfirm) {
      setBackupError(tr("Le due password del backup non coincidono."));
      return;
    }
    setBackupBusy(true);
    try {
      const result = await exportBackup(backupPassword);
      downloadBackup(result.file_name, result.content_base64);
      setBackupPassword("");
      setBackupConfirm("");
      setBackupNotice(
        tr("Backup cifrato creato: {name} ({size}) · SHA-256 {hash}…", {
          name: result.file_name,
          size: formatBytes(result.size),
          hash: result.sha256.slice(0, 16),
        }),
      );
    } catch (error) {
      setBackupError(error instanceof Error ? error.message : tr("Creazione del backup non riuscita"));
    } finally {
      setBackupBusy(false);
    }
  };

  const chooseBackupFile = async (file: File | null) => {
    setBackupError(null);
    setBackupNotice(null);
    if (!file) {
      setRestoreFile(null);
      return;
    }
    if (file.size > MAX_BACKUP_BYTES) {
      setRestoreFile(null);
      setBackupError(tr("File troppo grande: il limite è {size}.", { size: formatBytes(MAX_BACKUP_BYTES) }));
      return;
    }
    try {
      const bytes = new Uint8Array(await file.arrayBuffer());
      setRestoreFile({ name: file.name, base64: bytesToBase64(bytes), size: file.size });
    } catch (error) {
      setRestoreFile(null);
      setBackupError(error instanceof Error ? error.message : tr("File non leggibile"));
    }
  };

  const submitBackupRestore = async () => {
    setBackupError(null);
    setBackupNotice(null);
    if (!restoreFile) {
      setBackupError(tr("Scegli un file di backup .cifrabak."));
      return;
    }
    if (!restorePassword) {
      setBackupError(tr("Inserisci la password usata per creare il backup."));
      return;
    }
    if (!restoreConfirmed) {
      setBackupError(tr("Conferma la sostituzione dell'archivio attuale."));
      return;
    }
    setBackupBusy(true);
    try {
      const result = await restoreBackup({
        file_name: restoreFile.name,
        content_base64: restoreFile.base64,
        password: restorePassword,
      });
      onBundle(result.bundle);
      setBaseDraft(result.bundle.state.base_currency);
      setBackupNotice(
        tr("Archivio ripristinato da {name}: {accounts} conti, {entries} scritture · SHA-256 {hash}…", {
          name: restoreFile.name,
          accounts: result.bundle.state.accounts,
          entries: result.bundle.state.entries,
          hash: result.sha256.slice(0, 16),
        }),
      );
      setRestoreFile(null);
      setRestorePassword("");
      setRestoreConfirmed(false);
      try {
        onSecurity(await loadSecurity());
      } catch {
        // La busta principale è già aggiornata; le impostazioni si rileggono al prossimo accesso.
      }
      void loadRules();
      void loadCurrency()
        .then(setCurrency)
        .catch(() => undefined);
    } catch (error) {
      setBackupError(error instanceof Error ? error.message : tr("Ripristino non riuscito"));
    } finally {
      setBackupBusy(false);
    }
  };

  const loadRules = async () => {
    try {
      setRules(await listRules());
    } catch (error) {
      setRulesError(error instanceof Error ? error.message : it.settings.ruleError);
    }
  };

  useEffect(() => {
    void loadRules();
    void loadCurrency()
      .then(setCurrency)
      .catch((error) =>
        setCurrencyError(error instanceof Error ? error.message : it.settings.currencyError),
      );
    // Le regole arrivano dal vault, non dal bundle finanziario.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const resetForm = () => {
    setDraft(emptyRule(bundle));
    setMinText("");
    setMaxText("");
  };

  const editRule = (rule: CategoryRuleDto) => {
    setDraft(toInput(rule));
    setMinText(amountText(rule.min_minor));
    setMaxText(amountText(rule.max_minor));
    setRulesNotice(null);
    setRulesError(null);
  };

  const persistRule = async (input: RuleInputDto, message: string | null = null) => {
    setRulesBusy(true);
    setRulesError(null);
    try {
      setRules(await saveRule(input));
      if (message) setRulesNotice(message);
      return true;
    } catch (error) {
      setRulesError(error instanceof Error ? error.message : it.settings.ruleError);
      return false;
    } finally {
      setRulesBusy(false);
    }
  };

  const submit = async () => {
    const min = parseAmount(minText);
    const max = parseAmount(maxText);
    if (min === undefined || max === undefined) {
      setRulesError(tr("Importo non valido: usa per esempio -50,00."));
      return;
    }
    const saved = await persistRule(
      { ...draft, pattern: draft.pattern.trim(), min_minor: min, max_minor: max },
      it.settings.ruleSaved,
    );
    if (saved) resetForm();
  };

  const remove = async (rule: CategoryRuleDto) => {
    if (!window.confirm(it.settings.ruleDeleteConfirm)) return;
    setRulesBusy(true);
    setRulesError(null);
    try {
      setRules(await deleteRule(rule.id));
      if (draft.id === rule.id) resetForm();
      setRulesNotice(null);
    } catch (error) {
      setRulesError(error instanceof Error ? error.message : it.settings.ruleError);
    } finally {
      setRulesBusy(false);
    }
  };

  const toggle = async (rule: CategoryRuleDto) => {
    await persistRule({ ...toInput(rule), enabled: !rule.enabled }, null);
  };

  const applyCurrencyBundle = async (next: ScreenProps["bundle"]) => {
    onBundle(next);
    setBaseDraft(next.state.base_currency);
    try {
      setCurrency(await loadCurrency());
    } catch (error) {
      setCurrencyError(error instanceof Error ? error.message : it.settings.currencyError);
    }
  };

  const submitBase = async () => {
    setCurrencyBusy(true);
    setCurrencyError(null);
    setCurrencyNotice(null);
    try {
      await applyCurrencyBundle(await setBaseCurrency(baseDraft));
      setCurrencyNotice(it.settings.baseSaved);
    } catch (error) {
      setCurrencyError(error instanceof Error ? error.message : it.settings.currencyError);
    } finally {
      setCurrencyBusy(false);
    }
  };

  const submitRate = async () => {
    setCurrencyBusy(true);
    setCurrencyError(null);
    setCurrencyNotice(null);
    try {
      setCurrency(await saveFxRate({ ...rateDraft, rate: rateDraft.rate.trim() }));
      setCurrencyNotice(it.settings.rateSaved);
    } catch (error) {
      setCurrencyError(error instanceof Error ? error.message : it.settings.currencyError);
    } finally {
      setCurrencyBusy(false);
    }
  };

  const fetchEcb = async () => {
    if (!ecbConsent) {
      setCurrencyError(tr("Serve il consenso esplicito prima di contattare la BCE."));
      return;
    }
    setCurrencyBusy(true);
    setCurrencyError(null);
    setCurrencyNotice(null);
    try {
      const result = await fetchEcbRates(true);
      setCurrency(await loadCurrency());
      setCurrencyNotice(
        tr("{title}: {n} tassi del {date} ({source}).", {
          title: it.settings.ecbSuccess,
          n: result.count,
          date: formatDate(result.date),
          source: result.source,
        }),
      );
    } catch (error) {
      setCurrencyError(
        `${it.settings.ecbError} ${error instanceof Error ? error.message : ""}`.trim(),
      );
    } finally {
      setCurrencyBusy(false);
    }
  };

  const fetchYahoo = async () => {
    if (!yahooConsent) {
      setCurrencyError(tr("Serve il consenso esplicito prima di contattare Yahoo Finance."));
      return;
    }
    setCurrencyBusy(true);
    setCurrencyError(null);
    setCurrencyNotice(null);
    try {
      const result = await fetchYahooRates(true, yahooFrom, yahooTo);
      setCurrency(await loadCurrency());
      setCurrencyNotice(
        tr("{title}: {n} tassi dal {from} al {to} ({source}).", {
          title: it.settings.yahooSuccess,
          n: result.count,
          from: formatDate(result.from),
          to: formatDate(result.to),
          source: result.source,
        }),
      );
    } catch (error) {
      setCurrencyError(
        `${it.settings.yahooError} ${error instanceof Error ? error.message : ""}`.trim(),
      );
    } finally {
      setCurrencyBusy(false);
    }
  };

  const submitAccount = async () => {
    setCurrencyBusy(true);
    setCurrencyError(null);
    setCurrencyNotice(null);
    try {
      await applyCurrencyBundle(await createCurrencyAccount(accountDraft));
      setAccountDraft({ ...accountDraft, name: "" });
      setCurrencyNotice(it.settings.accountCreated);
    } catch (error) {
      setCurrencyError(error instanceof Error ? error.message : it.settings.currencyError);
    } finally {
      setCurrencyBusy(false);
    }
  };

  const submitConversion = async () => {
    const amount = parseAmount(conversionDraft.amount);
    if (amount === undefined || amount === null || amount <= 0) {
      setCurrencyError(tr("Importo non valido: usa un numero positivo, per esempio 500,00."));
      return;
    }
    const fromAccount = conversionAccounts.find((account) => account.id === selectedFromId);
    const toAccount = conversionAccounts.find((account) => account.id === selectedToId);
    if (!fromAccount || !toAccount) {
      setCurrencyError(it.settings.conversionEmpty);
      return;
    }
    setCurrencyBusy(true);
    setCurrencyError(null);
    setCurrencyNotice(null);
    try {
      const request: ConversionInputDto = {
        date: defaultDate,
        from_account_id: fromAccount.id,
        to_account_id: toAccount.id,
        amount_minor: amount,
        rate: conversionDraft.rate.trim() || null,
      };
      const outcome = await convertCurrency(request);
      setConversionOutcome(outcome);
      await applyCurrencyBundle(outcome.bundle);
      setCurrencyNotice(it.settings.conversionDone);
    } catch (error) {
      setCurrencyError(error instanceof Error ? error.message : it.settings.currencyError);
    } finally {
      setCurrencyBusy(false);
    }
  };

  const conversionAccounts = bundle.accounts.filter(
    (account) =>
      (account.kind === "asset" || account.kind === "liability") && account.in_overview,
  );
  const selectedFromId = conversionDraft.from || conversionAccounts[0]?.id || "";
  const selectedFrom = conversionAccounts.find((account) => account.id === selectedFromId);
  const selectedToId =
    (conversionDraft.to && conversionDraft.to !== selectedFromId
      ? conversionDraft.to
      : conversionAccounts.find(
          (account) => account.id !== selectedFromId && account.currency !== selectedFrom?.currency,
        )?.id) ?? "";
  const currencyOptions = currency?.currencies ?? ["EUR", "USD", "GBP", "CHF"];
  const conversionFrom = conversionAccounts.find((account) => account.id === selectedFromId);
  const conversionTo = conversionAccounts.find((account) => account.id === selectedToId);
  const suggestedRate =
    conversionFrom && conversionTo
      ? latestDirectRate(currency, conversionFrom.currency, conversionTo.currency)
      : "";

  return (
    <div className="grid grid-cols-12 gap-4">
      <Card className="col-span-12 xl:col-span-6" title={it.settings.appearance} hint={tr("Le preferenze restano sul dispositivo")}>
        <div className="space-y-6">
          <div>
            <div className="label mb-2">{it.settings.theme}</div>
            <div className="flex gap-1.5">
              {(["light", "dark", "system"] as Theme[]).map((value) => (
                <button
                  key={value}
                  type="button"
                  className={`chip ${theme === value ? "chip-active" : ""}`}
                  onClick={() => onTheme(value)}
                  aria-pressed={theme === value}
                >
                  {value === "light" ? it.settings.themeLight : value === "dark" ? it.settings.themeDark : it.settings.themeSystem}
                </button>
              ))}
            </div>
          </div>
          <div>
            <div className="label mb-2">{it.settings.density}</div>
            <div className="flex gap-1.5">
              <button
                type="button"
                className={`chip ${density === "comfortable" ? "chip-active" : ""}`}
                onClick={() => onDensity("comfortable")}
                aria-pressed={density === "comfortable"}
              >
                {it.settings.comfortable} · 36 px
              </button>
              <button
                type="button"
                className={`chip ${density === "compact" ? "chip-active" : ""}`}
                onClick={() => onDensity("compact")}
                aria-pressed={density === "compact"}
              >
                {it.settings.compact} · 28 px
              </button>
            </div>
          </div>
          <div className="hairline flex items-start justify-between gap-4 pt-5">
            <div className="w-full">
              <div className="label mb-2">{tr("Lingua")}</div>
              <div className="flex gap-1.5">
                {LOCALES.map((entry) => (
                  <button
                    key={entry.id}
                    type="button"
                    className={`chip ${locale === entry.id ? "chip-active" : ""}`}
                    onClick={() => onLocale(entry.id)}
                    aria-pressed={locale === entry.id}
                  >
                    {entry.label}
                  </button>
                ))}
              </div>
            </div>
          </div>
          <div className="hairline flex items-start justify-between gap-4 pt-5">
            <div>
              <div className="text-[13px] font-560">{it.settings.privacy}</div>
              <p className="mt-1 max-w-[42ch] text-[12px] text-muted">{it.settings.privacyHint}</p>
            </div>
            <button
              type="button"
              role="switch"
              aria-checked={privacy}
              aria-label={it.settings.privacy}
              onClick={() => onPrivacy(!privacy)}
              className={`relative h-6 w-11 shrink-0 rounded-full border transition-colors ${
                privacy ? "border-brand bg-brand" : "border-line bg-base"
              }`}
            >
              <span
                className={`absolute top-0.5 h-4.5 w-4.5 rounded-full bg-raised shadow transition-transform ${
                  privacy ? "translate-x-5" : "translate-x-0.5"
                }`}
              />
            </button>
          </div>
        </div>
      </Card>

      <Card className="col-span-12 xl:col-span-6" title={it.settings.storage} hint={it.settings.storageHint}>
        <dl className="space-y-3 text-[13px]">
          <div className="flex items-center justify-between">
            <dt className="text-ink-2">{tr("Percorso")}</dt>
            <dd className="tnum max-w-[60%] truncate text-[12px] text-muted">{bundle.state.storage}</dd>
          </div>
          <div className="flex items-center justify-between">
            <dt className="text-ink-2">{tr("Scritture")}</dt>
            <dd className="tnum">{formatNumber(bundle.state.entries)}</dd>
          </div>
          <div className="flex items-center justify-between">
            <dt className="text-ink-2">{tr("Periodo coperto")}</dt>
            <dd className="tnum text-[12px]">
              {bundle.state.first_entry ? formatDate(bundle.state.first_entry) : "—"} –{" "}
              {bundle.state.last_entry ? formatDate(bundle.state.last_entry) : "—"}
            </dd>
          </div>
          <div className="flex items-center justify-between">
            <dt className="text-ink-2">{tr("Cifratura")}</dt>
            <dd className="flex items-center gap-1.5 text-pos">
              <span className="h-1.5 w-1.5 rounded-full bg-pos" />
              XChaCha20-Poly1305
            </dd>
          </div>
          <div className="flex items-center justify-between">
            <dt className="text-ink-2">{tr("Rete")}</dt>
            <dd className="text-ink-2">{tr("Spenta · nessun provider attivo")}</dd>
          </div>
        </dl>
        <div className="hairline mt-5 flex flex-wrap gap-2 pt-4">
          <button
            type="button"
            className="btn text-[12px]"
            onClick={() => document.getElementById("backup-cifrato")?.scrollIntoView()}
          >
            <Icon name="download" size={14} /> {tr("Backup cifrato")}
          </button>
          <button
            type="button"
            className="btn text-[12px]"
            onClick={() => document.getElementById("scambio-dati")?.scrollIntoView()}
          >
            <Icon name="upload" size={14} /> {tr("Scambio dati")}
          </button>
          <button
            type="button"
            className="btn text-[12px]"
            onClick={() => onNavigate("reports")}
          >
            <Icon name="download" size={14} /> {it.reports.exportTitle}
          </button>
        </div>
        <p className="mt-3 text-[11px] text-muted">{it.settings.exportHint}</p>
      </Card>

      <div id="backup-cifrato" className="col-span-12">
        <Card
          title={tr("Backup cifrato")}
          hint={tr("File .cifrabak autonomo, protetto dalla password scelta qui e non da quella di sblocco")}
        >
          {backupNotice && (
            <p className="mb-3 rounded-[6px] border border-pos/30 bg-pos-soft px-3 py-2 text-[12px] text-pos" role="status">
              {backupNotice}
            </p>
          )}
          {backupError && (
            <p className="mb-3 rounded-[6px] border border-neg/30 bg-neg-soft px-3 py-2 text-[12px] text-neg" role="alert">
              {backupError}
            </p>
          )}
          <div className="grid gap-6 xl:grid-cols-2">
            <section className="space-y-3">
              <div className="text-[13px] font-560">{tr("Esporta l'archivio")}</div>
              <p className="text-[11px] text-muted">
                {tr("Il file scaricato contiene l'archivio reale cifrato con questa password. Conservala: senza di essa il backup non è recuperabile.")}
              </p>
              <label className="block">
                <span className="label">{tr("Password del backup")}</span>
                <input
                  className="field mt-1 h-8"
                  type="password"
                  autoComplete="new-password"
                  value={backupPassword}
                  onChange={(event) => setBackupPassword(event.target.value)}
                  placeholder={tr("almeno 8 caratteri")}
                />
              </label>
              <label className="block">
                <span className="label">{tr("Conferma password del backup")}</span>
                <input
                  className="field mt-1 h-8"
                  type="password"
                  autoComplete="new-password"
                  value={backupConfirm}
                  onChange={(event) => setBackupConfirm(event.target.value)}
                  placeholder={tr("ripeti la password")}
                />
              </label>
              <button
                type="button"
                className="btn btn-primary h-8 text-[12px]"
                disabled={backupBusy || !backupPassword || !backupConfirm}
                onClick={() => void submitBackupExport()}
              >
                <Icon name="download" size={14} />
                {backupBusy ? tr("Preparazione…") : tr("Scarica backup cifrato")}
              </button>
              <p className="text-[11px] text-muted">
                {tr("Il download usa il salvataggio del browser o del webview; il file è autonomo e va conservato insieme alla password.")}
              </p>
            </section>

            <section className="space-y-3 xl:border-l xl:border-line xl:pl-6">
              <div className="text-[13px] font-560">{tr("Ripristina un archivio")}</div>
              <p className="text-[11px] text-muted">
                {tr("Il ripristino sostituisce l'archivio attuale e cancella le modifiche successive al backup. File, password, formato e schema vengono verificati prima di scrivere: un errore non tocca il vault esistente.")}
              </p>
              <label className="block">
                <span className="label">{tr("File di backup")}</span>
                <input
                  className="field mt-1 block w-full text-[11px] file:mr-2 file:rounded-[4px] file:border-0 file:bg-raised file:px-2 file:py-1 file:text-[11px]"
                  type="file"
                  accept=".cifrabak,application/octet-stream"
                  aria-label={tr("File di backup")}
                  onChange={(event) => {
                    const file = event.target.files?.[0] ?? null;
                    event.target.value = "";
                    void chooseBackupFile(file);
                  }}
                />
              </label>
              {restoreFile && (
                <p className="text-[11px] text-ink-2">
                  {tr("Selezionato: {name} · {size}", {
                    name: restoreFile.name,
                    size: formatBytes(restoreFile.size),
                  })}
                </p>
              )}
              <label className="block">
                <span className="label">{tr("Password del backup")}</span>
                <input
                  className="field mt-1 h-8"
                  type="password"
                  autoComplete="current-password"
                  value={restorePassword}
                  onChange={(event) => setRestorePassword(event.target.value)}
                  placeholder={tr("password usata per creare il backup")}
                />
              </label>
              <label className="flex items-start gap-2 text-[11px] text-ink-2">
                <input
                  className="mt-0.5"
                  type="checkbox"
                  checked={restoreConfirmed}
                  onChange={(event) => setRestoreConfirmed(event.target.checked)}
                />
                {tr("Confermo che il ripristino sostituisce l'archivio attuale.")}
              </label>
              <button
                type="button"
                className="btn btn-primary h-8 text-[12px]"
                disabled={backupBusy || !restoreFile || !restorePassword || !restoreConfirmed}
                onClick={() => void submitBackupRestore()}
              >
                <Icon name="upload" size={14} />
                {backupBusy ? tr("Verifica e ripristino…") : tr("Ripristina archivio")}
              </button>
            </section>
          </div>
        </Card>
      </div>

      <div id="scambio-dati" className="col-span-12">
        <ExchangePanel onBundle={onBundle} />
      </div>

      <Card
        className="col-span-12"
        title={tr("Sicurezza")}
        hint={
          security.encrypted
            ? tr("Password, recupero e blocco automatico dell'archivio locale")
            : tr("Blocco automatico e stato dell'archivio locale in chiaro")
        }
      >
        {securityNotice && (
          <p className="mb-3 rounded-[6px] border border-pos/30 bg-pos-soft px-3 py-2 text-[12px] text-pos" role="status">
            {securityNotice}
          </p>
        )}
        {securityError && (
          <p className="mb-3 rounded-[6px] border border-neg/30 bg-neg-soft px-3 py-2 text-[12px] text-neg" role="alert">
            {securityError}
          </p>
        )}
        <div className="grid gap-6 xl:grid-cols-3">
          <section className="space-y-4">
            <div className="text-[13px] font-560">{tr("Blocco e privacy")}</div>
            <label className="block">
              <span className="label">{tr("Blocco dopo inattività")}</span>
              <select
                className="field mt-1 h-8"
                aria-label={tr("Blocco dopo inattività")}
                value={security.auto_lock_minutes}
                disabled={securityBusy}
                onChange={(event) => void updateAutoLock(Number(event.target.value))}
              >
                {[1, 5, 15, 30, 60].map((minutes) => (
                  <option key={minutes} value={minutes}>
                    {minutes === 1
                      ? tr("1 minuto")
                      : tr("{n} minuti", { n: minutes })}
                  </option>
                ))}
              </select>
              <span className="mt-1 block text-[11px] text-muted">
                {security.encrypted
                  ? tr("Al raggiungimento del tempo la sessione viene chiusa e serve la password.")
                  : tr("Al raggiungimento del tempo la sessione viene chiusa; l'archivio in chiaro si riapre senza password.")}
              </span>
            </label>
            <div className="flex flex-wrap items-center gap-2 text-[12px]">
              <span className={`chip ${privacy ? "chip-active" : ""}`}>
                {tr("Privacy Mode")} {privacy ? tr("attiva") : tr("spenta")}
              </span>
              <button type="button" className="btn h-8 text-[12px]" onClick={() => onPrivacy(!privacy)}>
                {privacy ? tr("Mostra gli importi") : tr("Nascondi gli importi")}
              </button>
            </div>
            <div className="rounded-[8px] border border-line bg-base/50 p-3 text-[11px] text-muted">
              <div className={`flex items-center gap-1.5 ${security.encrypted ? "text-pos" : "text-warn"}`}>
                <span className={`h-1.5 w-1.5 rounded-full ${security.encrypted ? "bg-pos" : "bg-warn"}`} />
                {security.encrypted
                  ? `${tr("Archivio sigillato")} · XChaCha20-Poly1305`
                  : tr("Archivio in chiaro")}
              </div>
              <p className="mt-1">
                {security.encrypted
                  ? tr("Password minima: {n} caratteri.", { n: security.password_min_length })
                  : tr("Nessuna password richiesta per aprire l'archivio.")}
              </p>
            </div>
            {security.encrypted ? (
              <button
                type="button"
                className="btn w-full justify-center text-[12px]"
                onClick={() => void removeEncryption()}
                disabled={securityBusy}
              >
                <Icon name="lock" size={14} /> {tr("Rimuovi cifratura")}
              </button>
            ) : (
              <p className="text-[11px] leading-relaxed text-muted">
                {tr("L'archivio è in chiaro: le funzioni password e chiave di recupero sono disattivate.")}
              </p>
            )}
            <button type="button" className="btn w-full justify-center text-[12px]" onClick={onLock}>
              <Icon name="lock" size={14} /> {tr("Blocca ora")}
            </button>
          </section>

          <section className={`space-y-3 ${security.encrypted ? "" : "opacity-60"}`} aria-disabled={!security.encrypted}>
            <div className="text-[13px] font-560">{tr("Cambia password")}</div>
            {!security.encrypted && (
              <p className="text-[11px] text-muted">
                {tr("Non disponibile con archivio in chiaro.")}
              </p>
            )}
            <label className="block">
              <span className="label">{tr("Password attuale")}</span>
              <input
                className="field mt-1 h-8"
                type="password"
                autoComplete="current-password"
                disabled={!security.encrypted}
                value={currentPassword}
                onChange={(event) => setCurrentPassword(event.target.value)}
              />
            </label>
            <label className="block">
              <span className="label">{tr("Nuova password")}</span>
              <input
                className="field mt-1 h-8"
                type="password"
                autoComplete="new-password"
                disabled={!security.encrypted}
                value={newPassword}
                onChange={(event) => setNewPassword(event.target.value)}
              />
            </label>
            <label className="block">
              <span className="label">{tr("Conferma nuova password")}</span>
              <input
                className="field mt-1 h-8"
                type="password"
                autoComplete="new-password"
                disabled={!security.encrypted}
                value={confirmPassword}
                onChange={(event) => setConfirmPassword(event.target.value)}
              />
            </label>
            <button
              type="button"
              className="btn btn-primary h-8 text-[12px]"
              disabled={
                !security.encrypted ||
                securityBusy ||
                !currentPassword ||
                !newPassword ||
                !confirmPassword
              }
              onClick={() => void submitPassword()}
            >
              {tr("Aggiorna password")}
            </button>
            <p className="text-[11px] text-muted">
              {tr("La password attuale viene verificata sul portachiavi; la nuova vale dal prossimo sblocco.")}
            </p>
          </section>

          <section className={`space-y-3 ${security.encrypted ? "" : "opacity-60"}`} aria-disabled={!security.encrypted}>
            <div className="text-[13px] font-560">{tr("Chiave di recupero")}</div>
            {!security.encrypted && (
              <p className="text-[11px] text-muted">
                {tr("Non disponibile con archivio in chiaro.")}
              </p>
            )}
            <p className="text-[11px] leading-relaxed text-muted">
              {tr("Genera una nuova chiave: quella precedente smette subito di funzionare. La chiave viene mostrata una sola volta.")}
            </p>
            <label className="block">
              <span className="label">{tr("Password attuale")}</span>
              <input
                className="field mt-1 h-8"
                type="password"
                autoComplete="current-password"
                disabled={!security.encrypted}
                value={recoveryPassword}
                onChange={(event) => setRecoveryPassword(event.target.value)}
              />
            </label>
            <button
              type="button"
              className="btn h-8 text-[12px]"
              disabled={!security.encrypted || securityBusy || !recoveryPassword}
              onClick={() => void generateRecovery()}
            >
              <Icon name="key" size={14} /> {tr("Genera nuova chiave")}
            </button>
            {recoveryKey && (
              <div className="rounded-[8px] border border-brand/30 bg-brand-soft/40 p-3">
                <p className="text-[11px] font-560 text-brand-strong">{tr("Salva ora questa chiave")}</p>
                <textarea
                  className="field mt-2 h-20 w-full resize-none font-mono text-[11px]"
                  readOnly
                  aria-label={tr("Nuova chiave di recupero")}
                  value={recoveryKey}
                />
                <button
                  type="button"
                  className="btn mt-2 h-7 px-2 text-[11px]"
                  onClick={() => void navigator.clipboard?.writeText(recoveryKey)}
                >
                  {tr("Copia chiave")}
                </button>
              </div>
            )}
          </section>
        </div>
      </Card>

      <Card className="col-span-12" title={it.settings.rulesTitle} hint={it.settings.rulesHint}>
        <div className="grid gap-6 xl:grid-cols-[1.15fr_0.85fr]">
          <div>
            <div className="mb-2 flex items-center justify-between gap-3">
              <div className="label">{it.settings.ruleList}</div>
              <span className="text-[11px] text-muted">{rules.length}</span>
            </div>
            {rules.length === 0 ? (
              <p className="rounded-[8px] border border-line bg-base/60 p-4 text-[12px] text-muted">
                {it.settings.rulesEmpty}
              </p>
            ) : (
              <div className="max-h-[42vh] overflow-auto rounded-[8px] border border-line">
                <table className="grid" aria-label={it.settings.ruleList}>
                  <thead>
                    <tr>
                      <th style={{ width: 56 }}>{it.settings.rulePriority}</th>
                      <th>{it.settings.rulePattern}</th>
                      <th>{it.settings.ruleCategory}</th>
                      <th style={{ width: 86 }}>{it.settings.ruleEnabled}</th>
                      <th style={{ width: 130 }} />
                    </tr>
                  </thead>
                  <tbody>
                    {rules.map((rule) => (
                      <tr key={rule.id} className={!rule.enabled ? "opacity-60" : ""}>
                        <td className="tnum text-[12px] text-muted">{rule.priority}</td>
                        <td className="text-[12px]">
                          <div className="font-560">{rule.pattern}</div>
                          <div className="text-[11px] text-muted">
                            {rule.kind === "contains"
                              ? it.settings.ruleKindContains
                              : rule.kind === "starts_with"
                                ? it.settings.ruleKindStarts
                                : it.settings.ruleKindExact}
                            {rule.min_minor !== null || rule.max_minor !== null
                              ? privacy
                                ? ` · ${tr("intervallo importo nascosto")}`
                                : ` · ${amountText(rule.min_minor) || "−∞"} … ${amountText(rule.max_minor) || "+∞"} €`
                              : ""}
                          </div>
                        </td>
                        <td className="text-[12px] text-ink-2">{rule.category_name}</td>
                        <td>
                          <button
                            type="button"
                            className={`chip ${rule.enabled ? "chip-active" : ""}`}
                            onClick={() => void toggle(rule)}
                            disabled={rulesBusy}
                            aria-pressed={rule.enabled}
                          >
                            {rule.enabled ? it.settings.ruleOn : it.settings.ruleOff}
                          </button>
                        </td>
                        <td>
                          <div className="flex justify-end gap-1">
                            <button
                              type="button"
                              className="btn btn-ghost h-7 px-2 text-[11px]"
                              onClick={() => editRule(rule)}
                              disabled={rulesBusy}
                            >
                              {it.settings.ruleEditing}
                            </button>
                            <button
                              type="button"
                              className="btn btn-ghost h-7 px-2 text-[11px] text-neg"
                              onClick={() => void remove(rule)}
                              disabled={rulesBusy}
                            >
                              {it.settings.ruleDelete}
                            </button>
                          </div>
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            )}
          </div>

          <form
            className="rounded-[8px] border border-line bg-base/50 p-4"
            onSubmit={(event) => {
              event.preventDefault();
              void submit();
            }}
          >
            <div className="flex items-center justify-between gap-2">
              <div className="text-[13px] font-560">
                {draft.id ? it.settings.ruleEditing : it.settings.ruleNew}
              </div>
              {draft.id && (
                <button type="button" className="btn btn-ghost h-7 px-2 text-[11px]" onClick={resetForm}>
                  {it.settings.ruleCancel}
                </button>
              )}
            </div>
            <div className="mt-3 grid gap-3 sm:grid-cols-2">
              <label className="sm:col-span-2">
                <span className="label">{it.settings.rulePattern}</span>
                <input
                  className="field mt-1 h-8"
                  value={draft.pattern}
                  onChange={(event) => setDraft({ ...draft, pattern: event.target.value })}
                  placeholder={tr("es. supermercato")}
                  maxLength={120}
                  required
                />
                <span className="mt-1 block text-[11px] text-muted">{it.settings.rulePatternHint}</span>
              </label>
              <label>
                <span className="label">{it.settings.ruleKind}</span>
                <select
                  className="field mt-1 h-8"
                  value={draft.kind}
                  onChange={(event) => setDraft({ ...draft, kind: event.target.value })}
                >
                  <option value="contains">{it.settings.ruleKindContains}</option>
                  <option value="starts_with">{it.settings.ruleKindStarts}</option>
                  <option value="exact">{it.settings.ruleKindExact}</option>
                </select>
              </label>
              <label>
                <span className="label">{it.settings.rulePriority}</span>
                <input
                  className="field mt-1 h-8"
                  type="number"
                  min={0}
                  max={10000}
                  value={draft.priority}
                  onChange={(event) => setDraft({ ...draft, priority: Number(event.target.value) })}
                  title={it.settings.rulePriorityHint}
                />
              </label>
              <label className="sm:col-span-2">
                <span className="label">{it.settings.ruleCategory}</span>
                <select
                  className="field mt-1 h-8"
                  value={draft.category_id}
                  onChange={(event) => setDraft({ ...draft, category_id: event.target.value })}
                  required
                >
                  {bundle.categories
                    .filter((category) => category.kind === "expense" || category.kind === "income")
                    .map((category) => (
                      <option key={category.id} value={category.id}>
                        {category.name} · {category.kind === "income" ? it.actions.income : it.actions.expenses}
                      </option>
                    ))}
                </select>
              </label>
              <label>
                <span className="label">{it.settings.ruleMin}</span>
                <input
                  className="field mt-1 h-8"
                  value={minText}
                  onChange={(event) => setMinText(event.target.value)}
                  placeholder={it.settings.ruleAmountPlaceholder}
                  inputMode="decimal"
                />
              </label>
              <label>
                <span className="label">{it.settings.ruleMax}</span>
                <input
                  className="field mt-1 h-8"
                  value={maxText}
                  onChange={(event) => setMaxText(event.target.value)}
                  placeholder={it.settings.ruleAmountPlaceholder}
                  inputMode="decimal"
                />
              </label>
              <p className="sm:col-span-2 text-[11px] text-muted">{it.settings.ruleRangeHint}</p>
            </div>
            <div className="mt-4 flex flex-wrap items-center justify-between gap-3">
              <label className="flex items-center gap-2 text-[12px] text-ink-2">
                <input
                  type="checkbox"
                  checked={draft.enabled}
                  onChange={(event) => setDraft({ ...draft, enabled: event.target.checked })}
                />
                {it.settings.ruleEnabled}
              </label>
              <button type="submit" className="btn btn-primary h-8 text-[12px]" disabled={rulesBusy || !draft.category_id}>
                {it.settings.ruleSave}
              </button>
            </div>
            {rulesNotice && <p className="mt-3 text-[12px] text-pos">{rulesNotice}</p>}
            {rulesError && (
              <p className="mt-3 rounded-[6px] border border-neg/30 bg-neg-soft px-3 py-2 text-[12px] text-neg" role="alert">
                {it.settings.ruleError}: {rulesError}
              </p>
            )}
          </form>
        </div>
      </Card>

      <Card className="col-span-12" title={it.settings.currencyTitle} hint={it.settings.currencyHint}>
        {currencyNotice && <p className="mb-3 text-[12px] text-pos" role="status">{currencyNotice}</p>}
        {currencyError && (
          <p className="mb-3 rounded-[6px] border border-neg/30 bg-neg-soft px-3 py-2 text-[12px] text-neg" role="alert">
            {it.settings.currencyError}: {currencyError}
          </p>
        )}
        <div className="grid gap-6 xl:grid-cols-[0.95fr_1.05fr]">
          <div className="space-y-5">
            <section>
              <div className="label mb-2">{it.settings.baseCurrency}</div>
              <div className="flex flex-wrap items-end gap-2">
                <select
                  className="field h-8 max-w-[150px]"
                  aria-label={it.settings.baseCurrency}
                  value={baseDraft}
                  onChange={(event) => setBaseDraft(event.target.value)}
                >
                  {currencyOptions.map((code) => (
                    <option key={code} value={code}>{code}</option>
                  ))}
                </select>
                <button type="button" className="btn h-8 text-[12px]" disabled={currencyBusy} onClick={() => void submitBase()}>
                  {it.settings.baseSave}
                </button>
              </div>
              <p className="mt-1 text-[11px] text-muted">{it.settings.baseCurrencyHint}</p>
            </section>

            <section className="rounded-[8px] border border-line bg-base/40 p-4">
              <div className="flex items-center justify-between gap-2">
                <div className="text-[13px] font-560">{it.settings.ecbTitle}</div>
                <span className="chip text-[11px]">{tr("opt-in")}</span>
              </div>
              <p className="mt-1 text-[11px] leading-relaxed text-muted">{it.settings.ecbHint}</p>
              <label className="mt-3 flex items-start gap-2 text-[12px] text-ink-2">
                <input
                  type="checkbox"
                  className="mt-0.5"
                  checked={ecbConsent}
                  onChange={(event) => setEcbConsent(event.target.checked)}
                />
                {it.settings.ecbConsent}
              </label>
              {currency && currency.currencies.length > 0 && (
                <p className="mt-1 text-[11px] text-muted">
                  {tr(it.settings.ecbSymbols, {
                    symbols: currency.currencies
                      .filter((code) => code !== currency.base)
                      .map((code) => `${currency.base}/${code}`)
                      .join(", "),
                  })}
                </p>
              )}
              <div className="mt-3 flex flex-wrap items-center gap-2">
                <button
                  type="button"
                  className="btn h-8 text-[12px]"
                  disabled={currencyBusy || !ecbConsent}
                  onClick={() => void fetchEcb()}
                >
                  <Icon name="download" size={14} />
                  {currencyBusy ? it.settings.ecbFetching : it.settings.ecbFetch}
                </button>
                {currency?.last_fetch && (
                  <span className="text-[11px] text-muted">
                    {tr("ultimo: {date}", { date: formatDate(currency.last_fetch) })}
                  </span>
                )}
              </div>
            </section>

            <section className="rounded-[8px] border border-line bg-base/40 p-4">
              <div className="flex items-center justify-between gap-2">
                <div className="text-[13px] font-560">{it.settings.yahooTitle}</div>
                <span className="chip text-[11px]">{tr("opt-in")}</span>
              </div>
              <p className="mt-1 text-[11px] leading-relaxed text-muted">{it.settings.yahooHint}</p>
              <div className="mt-3 grid grid-cols-2 gap-2">
                <label>
                  <span className="label">{it.settings.yahooFrom}</span>
                  <input
                    type="date"
                    className="field mt-1 h-8"
                    value={yahooFrom}
                    onChange={(event) => setYahooFrom(event.target.value)}
                  />
                </label>
                <label>
                  <span className="label">{it.settings.yahooTo}</span>
                  <input
                    type="date"
                    className="field mt-1 h-8"
                    value={yahooTo}
                    onChange={(event) => setYahooTo(event.target.value)}
                  />
                </label>
              </div>
              <label className="mt-3 flex items-start gap-2 text-[12px] text-ink-2">
                <input
                  type="checkbox"
                  className="mt-0.5"
                  checked={yahooConsent}
                  onChange={(event) => setYahooConsent(event.target.checked)}
                />
                {it.settings.yahooConsent}
              </label>
              {currency && currency.currencies.length > 0 && (
                <p className="mt-1 text-[11px] text-muted">
                  {tr(it.settings.ecbSymbols, {
                    symbols: currency.currencies
                      .filter((code) => code !== currency.base)
                      .map((code) => `${currency.base}/${code}`)
                      .join(", "),
                  })}
                </p>
              )}
              <div className="mt-3 flex flex-wrap items-center gap-2">
                <button
                  type="button"
                  className="btn h-8 text-[12px]"
                  disabled={currencyBusy || !yahooConsent}
                  onClick={() => void fetchYahoo()}
                >
                  <Icon name="download" size={14} />
                  {currencyBusy ? it.settings.yahooFetching : it.settings.yahooFetch}
                </button>
                {currency?.last_fetch && (
                  <span className="text-[11px] text-muted">
                    {tr("ultimo: {date}", { date: formatDate(currency.last_fetch) })}
                  </span>
                )}
              </div>
            </section>

            <section>
              <div className="text-[13px] font-560">{it.settings.accountTitle}</div>
              <p className="mt-1 text-[11px] text-muted">{it.settings.accountHint}</p>
              <div className="mt-3 grid grid-cols-2 gap-2">
                <label className="col-span-2">
                  <span className="label">{it.settings.accountName}</span>
                  <input
                    className="field mt-1 h-8"
                    value={accountDraft.name}
                    onChange={(event) => setAccountDraft({ ...accountDraft, name: event.target.value })}
                    placeholder={tr("es. Conto in dollari")}
                  />
                </label>
                <label>
                  <span className="label">{it.settings.accountKind}</span>
                  <select
                    className="field mt-1 h-8"
                    value={accountDraft.kind}
                    onChange={(event) => setAccountDraft({ ...accountDraft, kind: event.target.value })}
                  >
                    <option value="asset">{it.settings.accountAsset}</option>
                    <option value="liability">{it.settings.accountLiability}</option>
                  </select>
                </label>
                <label>
                  <span className="label">{it.settings.accountCurrency}</span>
                  <select
                    className="field mt-1 h-8"
                    value={accountDraft.currency}
                    onChange={(event) => setAccountDraft({ ...accountDraft, currency: event.target.value })}
                  >
                    {currencyOptions.map((code) => (
                      <option key={code} value={code}>{code}</option>
                    ))}
                  </select>
                </label>
              </div>
              <button
                type="button"
                className="btn btn-primary mt-3 h-8 text-[12px]"
                disabled={currencyBusy || !accountDraft.name.trim()}
                onClick={() => void submitAccount()}
              >
                {it.settings.accountCreate}
              </button>
            </section>

            <section>
              <div className="label mb-2">{it.settings.accountTitle}</div>
              <div className="overflow-auto rounded-[8px] border border-line">
                <table className="grid" aria-label={it.settings.accountTitle}>
                  <thead><tr><th>{tr("Conto")}</th><th>{tr("Valuta")}</th><th>{tr("Saldo")}</th><th>{it.settings.accountBaseValue}</th></tr></thead>
                  <tbody>
                    {conversionAccounts.map((account) => (
                      <tr key={account.id}>
                        <td className="text-[12px]">{account.name}</td>
                        <td className="text-[12px] text-ink-2">{account.currency}</td>
                        <td className="tnum text-[12px]">
                          {privacy ? "•••••" : formatMoney(account.balance.minor, account.balance.currency)}
                        </td>
                        <td className="tnum text-[12px] text-muted">
                          {account.converted_balance
                            ? privacy
                              ? "•••••"
                              : formatMoney(account.converted_balance.minor, account.converted_balance.currency)
                            : it.settings.accountMissingRate}
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            </section>
          </div>

          <div className="space-y-5">
            <section>
              <div className="flex items-center justify-between gap-2">
                <div className="text-[13px] font-560">{it.settings.ratesTitle}</div>
                <span className="text-[11px] text-muted">{currency?.rates.length ?? 0}</span>
              </div>
              {!currency || currency.rates.length === 0 ? (
                <p className="mt-2 rounded-[8px] border border-line bg-base/60 p-3 text-[12px] text-muted">
                  {it.settings.ratesEmpty}
                </p>
              ) : (
                <div
                  className="mt-2 max-h-[30vh] overflow-auto rounded-[8px] border border-line"
                  role="region"
                  aria-label={it.settings.ratesTitle}
                  tabIndex={0}
                >
                  <table className="grid" aria-label={it.settings.ratesTitle}>
                    <thead><tr><th>{it.settings.rateDate}</th><th>{tr("Coppia")}</th><th>{tr("Tasso")}</th><th>{it.settings.rateSource}</th></tr></thead>
                    <tbody>
                      {currency.rates.slice(0, 20).map((rate) => (
                        <tr key={`${rate.date}-${rate.base}-${rate.quote}-${rate.source}`}>
                          <td className="tnum text-[12px] text-muted">{formatDate(rate.date)}</td>
                          <td className="text-[12px]">{rate.base} → {rate.quote}</td>
                          <td className="tnum text-[12px]">{rate.rate}</td>
                          <td className="text-[11px] text-muted">{rate.source}</td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              )}
              <form
                className="mt-3 rounded-[8px] border border-line bg-base/40 p-3"
                onSubmit={(event) => { event.preventDefault(); void submitRate(); }}
              >
                <div className="grid grid-cols-2 gap-2 sm:grid-cols-4">
                  <label><span className="label">{it.settings.rateDate}</span><input className="field mt-1 h-8" type="date" value={rateDraft.date} onChange={(event) => setRateDraft({ ...rateDraft, date: event.target.value })} /></label>
                  <label><span className="label">{it.settings.rateFrom}</span><select className="field mt-1 h-8" value={rateDraft.base} onChange={(event) => setRateDraft({ ...rateDraft, base: event.target.value })}>{currencyOptions.map((code) => <option key={code} value={code}>{code}</option>)}</select></label>
                  <label><span className="label">{it.settings.rateTo}</span><select className="field mt-1 h-8" value={rateDraft.quote} onChange={(event) => setRateDraft({ ...rateDraft, quote: event.target.value })}>{currencyOptions.map((code) => <option key={code} value={code}>{code}</option>)}</select></label>
                  <label><span className="label">{it.settings.rateValue}</span><input className="field mt-1 h-8" inputMode="decimal" value={rateDraft.rate} onChange={(event) => setRateDraft({ ...rateDraft, rate: event.target.value })} placeholder={tr("1,0850")} /></label>
                </div>
                <div className="mt-2 flex items-center justify-between gap-2">
                  <p className="text-[11px] text-muted">{it.settings.rateDateHint}</p>
                  <button type="submit" className="btn h-7 px-2 text-[11px]" disabled={currencyBusy || !rateDraft.rate.trim()}>{it.settings.rateSave}</button>
                </div>
              </form>
            </section>

            <section className="rounded-[8px] border border-line bg-base/40 p-4">
              <div className="text-[13px] font-560">{it.settings.conversionTitle}</div>
              <p className="mt-1 text-[11px] text-muted">{it.settings.conversionHint}</p>
              <div className="mt-3 grid gap-2 sm:grid-cols-2">
                <label><span className="label">{it.settings.conversionFrom}</span><select className="field mt-1 h-8" aria-label={it.settings.conversionFrom} value={selectedFromId} onChange={(event) => setConversionDraft({ ...conversionDraft, from: event.target.value })}>{conversionAccounts.map((account) => <option key={account.id} value={account.id}>{account.name} · {account.currency}</option>)}</select></label>
                <label><span className="label">{it.settings.conversionTo}</span><select className="field mt-1 h-8" aria-label={it.settings.conversionTo} value={selectedToId} onChange={(event) => setConversionDraft({ ...conversionDraft, to: event.target.value })}>{conversionAccounts.map((account) => <option key={account.id} value={account.id}>{account.name} · {account.currency}</option>)}</select></label>
                <label><span className="label">{it.settings.conversionAmount}</span><input className="field mt-1 h-8" inputMode="decimal" value={conversionDraft.amount} onChange={(event) => setConversionDraft({ ...conversionDraft, amount: event.target.value })} placeholder={tr("500,00")} /></label>
                <label><span className="label">{it.settings.conversionRate}</span><input className="field mt-1 h-8" inputMode="decimal" value={conversionDraft.rate} onChange={(event) => setConversionDraft({ ...conversionDraft, rate: event.target.value })} placeholder={suggestedRate || tr("1,0850")} /></label>
              </div>
              <div className="mt-2 flex flex-wrap items-center justify-between gap-2">
                <p className="text-[11px] text-muted">{it.settings.conversionRateHint}{suggestedRate ? ` ${tr("Ultimo: {rate}.", { rate: suggestedRate })}` : ""}</p>
                <div className="flex gap-2">
                  {suggestedRate && <button type="button" className="btn h-7 px-2 text-[11px]" onClick={() => setConversionDraft({ ...conversionDraft, rate: suggestedRate })}>{tr("Usa {rate}", { rate: suggestedRate })}</button>}
                  <button type="button" className="btn btn-primary h-8 text-[12px]" disabled={currencyBusy || !conversionDraft.amount.trim()} onClick={() => void submitConversion()}>{it.settings.conversionSubmit}</button>
                </div>
              </div>
              {conversionOutcome && (
                <p className="mt-3 rounded-[6px] border border-pos/30 bg-pos-soft px-3 py-2 text-[12px] text-pos" role="status">
                  {formatMoney(
                    conversionOutcome.result.from_amount.minor,
                    conversionOutcome.result.from_amount.currency,
                  )}{" → "}
                  {formatMoney(
                    conversionOutcome.result.to_amount.minor,
                    conversionOutcome.result.to_amount.currency,
                  )}{" · "}
                  {it.settings.conversionRate.toLowerCase()} {privacy ? "•••••" : conversionOutcome.result.rate}
                </p>
              )}
            </section>
          </div>
        </div>
      </Card>

      <Card
        className="col-span-12 xl:col-span-6"
        title={it.settings.insightThresholds}
        hint={it.settings.insightThresholdsHint}
      >
        <div className="flex flex-wrap items-end gap-3">
          <label className="min-w-[220px] flex-1">
            <span className="label">{it.settings.concentrationThreshold}</span>
            <input
              type="number"
              min={1}
              max={100}
              step={1}
              className="field mt-1 h-8 w-full tnum"
              value={threshold}
              onChange={(event) => setThreshold(event.target.value)}
            />
          </label>
          <button
            type="button"
            className="btn btn-primary h-8 text-[12px]"
            disabled={thresholdBusy}
            onClick={() => void saveThreshold()}
          >
            {it.settings.saveThreshold}
          </button>
        </div>
        <p className="mt-2 text-[11px] text-muted">{it.settings.concentrationThresholdHint}</p>
        {thresholdNotice && (
          <p role="status" className="mt-2 text-[12px] text-pos">
            {thresholdNotice}
          </p>
        )}
        {thresholdError && (
          <p role="alert" className="mt-2 text-[12px] text-neg">
            {thresholdError}
          </p>
        )}
      </Card>

      <Card className="col-span-12" title={it.settings.about}>
        <p className="max-w-[80ch] text-[13px] leading-relaxed text-ink-2">{it.settings.aboutText}</p>
        <div className="mt-4 grid gap-3 text-[11px] text-muted md:grid-cols-3">
          <div className="rounded-[8px] border border-line bg-base/60 p-3">
            <div className="label">{tr("Motore")}</div>
            <p className="mt-1">{tr("Rust · partita doppia · importi in minor unit")}</p>
          </div>
          <div className="rounded-[8px] border border-line bg-base/60 p-3">
            <div className="label">{tr("Interfaccia")}</div>
            <p className="mt-1">{tr("React 19 · TypeScript · Tailwind 4 · token del design system")}</p>
          </div>
          <div className="rounded-[8px] border border-line bg-base/60 p-3">
            <div className="label">{tr("Fisco")}</div>
            <p className="mt-1">{tr("Regole in TOML con fonte; report sempre «stima di supporto»")}</p>
          </div>
        </div>
      </Card>
    </div>
  );
}
