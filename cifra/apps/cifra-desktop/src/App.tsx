import { useCallback, useEffect, useMemo, useState } from "react";
import type { DemoBundle } from "./bindings.specta";
import type { PeriodBundle } from "./bindings.specta";
import type { SecurityStateDto } from "./bindings.specta";
import { CommandPalette, type Command } from "./components/CommandPalette";
import { Icon } from "./components/Icons";
import { Unlock } from "./components/Unlock";
import { demo } from "./lib/demo";
import {
  loadBundle,
  loadSecurity,
  loadVaultState,
  lockSession,
  recoverWithRecoveryKey,
  setPrivacyMode,
  verifyPassword,
} from "./lib/backend";
import { formatDate, formatMonthYear } from "./lib/format";
import { it, readLocale, setLocale, tr, type Locale } from "./lib/i18n";
import {
  defaultLeafFor,
  navigationModel,
  type Division,
  type NavigationLeaf,
  type ScreenId,
  type ScreenSection,
} from "./lib/navigation";
import { desktop, isDesktop } from "./lib/tauri";
import { Documents } from "./screens/Documents";
import { Counterparties } from "./screens/Counterparties";
import { OpenItems } from "./screens/OpenItems";
import { ArchiveReports } from "./screens/ArchiveReports";
import { DocumentVault } from "./screens/DocumentVault";
import { ArchiveTransfer } from "./screens/ArchiveTransfer";
import { Chronology } from "./screens/Chronology";
import { Backtest } from "./screens/Backtest";
import { Currency } from "./screens/Currency";
import { Network } from "./screens/Network";
import { Security } from "./screens/Security";
import { Appearance } from "./screens/Appearance";
import { Shortcuts } from "./screens/Shortcuts";
import { About } from "./screens/About";
import { Deductible } from "./screens/Deductible";
import { TaxDeadlines } from "./screens/TaxDeadlines";
import { TaxRules } from "./screens/TaxRules";
import { Search } from "./screens/Search";
import { Overview } from "./screens/Overview";
import { Agenda } from "./screens/Agenda";
import { Accounts } from "./screens/Accounts";
import { Reconciliation } from "./screens/Reconciliation";
import { Rules } from "./screens/Rules";
import { Payees } from "./screens/Payees";
import { Categories } from "./screens/Categories";
import { Flows } from "./screens/Flows";
import { Budget } from "./screens/Budget";
import { Schedule } from "./screens/Schedule";
import { Compare } from "./screens/Compare";
import { Savings } from "./screens/Savings";
import { Cashflow } from "./screens/Cashflow";
import { Insights } from "./screens/Insights";
import { Envelopes } from "./screens/Envelopes";
import { Expenses } from "./screens/Expenses";
import { Income } from "./screens/Income";
import { Ledger } from "./screens/Ledger";
import { Portfolio } from "./screens/Portfolio";
import { Wealth } from "./screens/Wealth";
import { Analysis } from "./screens/Analysis";
import { Reports } from "./screens/Reports";
import { Planning } from "./screens/Planning";
import { Fire } from "./screens/Fire";
import { Decumulation } from "./screens/Decumulation";
import { MortgageSimulator } from "./screens/MortgageSimulator";
import { LifeLine } from "./screens/LifeLine";
import { Scenarios } from "./screens/Scenarios";
import { ActivitySummary } from "./screens/ActivitySummary";
import { AnnualTax } from "./screens/AnnualTax";
import { Realized } from "./screens/Realized";
import { Declaration } from "./screens/Declaration";
import { SellSimulator } from "./screens/SellSimulator";
import { Property } from "./screens/Property";
import { BondLadder } from "./screens/BondLadder";
import { Debts } from "./screens/Debts";
import { Evolution } from "./screens/Evolution";
import { Vehicles } from "./screens/Vehicles";
import { Pension } from "./screens/Pension";
import { Credits } from "./screens/Credits";
import { FirstRun, type FirstRunFinishInput, type FirstRunStartInput } from "./screens/FirstRun";
import { Settings } from "./screens/Settings";
import { Import as ImportScreen } from "./screens/Import";

export type { ScreenId, ScreenSection } from "./lib/navigation";
import {
  applyTextSize,
  readDateStyle,
  readDensity,
  readNumberStyle,
  readTextSize,
  readTheme,
  savePreference,
  setDateStyle,
  setNumberStyle,
  type DateStyle,
  type NumberStyle,
  type TextSize,
} from "./lib/preferences";
import {
  matchesCombo,
  readShortcuts,
  saveShortcuts,
  type ShortcutMap,
} from "./lib/shortcuts";

export type Theme = "light" | "dark" | "system";
export type Density = "comfortable" | "compact";

export interface ScreenProps {
  bundle: DemoBundle;
  period: PeriodBundle;
  privacy: boolean;
  section?: ScreenSection;
  onNavigate: (screen: ScreenId) => void;
  onOpenLedger: (query: string) => void;
  theme: Theme;
  density: Density;
  onTheme: (theme: Theme) => void;
  onDensity: (density: Density) => void;
  onPrivacy: (value: boolean) => void;
  onBundle: (bundle: DemoBundle) => void;
  security: SecurityStateDto;
  onSecurity: (state: SecurityStateDto) => void;
  onLock: () => void;
  locale: Locale;
  onLocale: (locale: Locale) => void;
  textSize: TextSize;
  onTextSize: (size: TextSize) => void;
  dateStyle: DateStyle;
  onDateStyle: (style: DateStyle) => void;
  numberStyle: NumberStyle;
  onNumberStyle: (style: NumberStyle) => void;
  shortcuts: ShortcutMap;
  onShortcuts: (map: ShortcutMap) => void;
}

export interface AppProps {
  initialScreen?: ScreenId;
  initialLeaf?: string;
  initialUnlocked?: boolean;
  initialTheme?: Theme;
  initialDensity?: Density;
  initialBundle?: DemoBundle;
}

const defaultSecurity: SecurityStateDto = {
  auto_lock_minutes: 5,
  privacy_mode: false,
  password_min_length: 8,
  encrypted: true,
  last_unlock_at: null,
};

export function App({
  initialScreen = "overview",
  initialLeaf,
  initialUnlocked = false,
  initialTheme,
  initialDensity,
  initialBundle,
}: AppProps = {}) {
  const [unlocked, setUnlocked] = useState(initialUnlocked);
  const [bundle, setBundle] = useState<DemoBundle>(initialBundle ?? demo);
  // Da dove viene il bundle: la shell parte dal demo statico e passa al motore
  // quando `/api/bundle` risponde. `data-bundle` lo dichiara alla matrice visiva,
  // che senza questa attesa fotografava a volte il demo invece dell'archivio.
  const [bundleSource, setBundleSource] = useState<"demo" | "live">("demo");
  const [leafId, setLeafId] = useState(() => initialLeaf ?? defaultLeafFor(initialScreen));
  // null = periodo scelto non ancora dall'utente: si apre il più recente con dati.
  const [periodIndex, setPeriodIndex] = useState<number | null>(null);
  const [ledgerQuery, setLedgerQuery] = useState("");
  const [privacy, setPrivacy] = useState(false);
  const [security, setSecurity] = useState<SecurityStateDto>(defaultSecurity);
  const [vaultState, setVaultState] = useState<{ exists: boolean; encrypted: boolean } | null>(
    null,
  );
  // GLO-7: la cartella proposta al primo avvio arriva dal guscio desktop.
  const [defaultFolder, setDefaultFolder] = useState("");
  const [newRecovery, setNewRecovery] = useState<string | null>(null);
  const [paletteOpen, setPaletteOpen] = useState(false);
  const [theme, setTheme] = useState<Theme>(() => initialTheme ?? readTheme());
  const [density, setDensity] = useState<Density>(() => initialDensity ?? readDensity());
  const [locale, setLocaleState] = useState<Locale>(readLocale);
  const [textSize, setTextSizeState] = useState<TextSize>(readTextSize);
  const [dateStyle, setDateStyleState] = useState<DateStyle>(readDateStyle);
  const [numberStyle, setNumberStyleState] = useState<NumberStyle>(readNumberStyle);
  const [shortcuts, setShortcutsState] = useState<ShortcutMap>(readShortcuts);
  const { leaves, divisions } = useMemo(navigationModel, [locale]);
  const current: NavigationLeaf = leaves.find((entry) => entry.id === leafId) ?? leaves[0]!;
  const activeDivision: Division =
    divisions.find((division) => division.leaves.some((leaf) => leaf.id === current.id)) ??
    divisions[0]!;
  const screen = current.screen;
  const openDivision = useCallback((division: Division) => {
    setLeafId(division.leaves[0]!.id);
  }, []);
  const openScreen = useCallback((next: ScreenId) => {
    setLeafId(defaultLeafFor(next));
  }, []);

  const handleShortcuts = useCallback((map: ShortcutMap) => {
    saveShortcuts(map);
    setShortcutsState(map);
  }, []);

  const handleLocale = useCallback((value: Locale) => {
    setLocale(value);
    setLocaleState(value);
  }, []);

  useEffect(() => {
    setLocale(locale);
  }, [locale]);

  useEffect(() => {
    // Le storie Ladle partono sbloccate: se il server di anteprima c'è,
    // allinea gli ID al motore Rust. Senza server resta il demo statico.
    if (!initialUnlocked || initialBundle || isDesktop()) return;
    void loadBundle()
      .then((next) => {
        setBundle(next);
        setBundleSource("live");
      })
      .catch(() => undefined);
  }, [initialUnlocked, initialBundle]);

  const applySecurity = useCallback((state: SecurityStateDto) => {
    setSecurity(state);
    setPrivacy(state.privacy_mode);
    if (isDesktop()) {
      setVaultState((previous) => ({
        exists: previous?.exists ?? true,
        encrypted: state.encrypted,
      }));
    }
  }, []);

  useEffect(() => {
    if (!isDesktop()) return;
    void loadVaultState()
      .then(setVaultState)
      .catch(() => undefined);
    void desktop
      .defaultDataDir()
      .then(setDefaultFolder)
      .catch(() => undefined);
  }, []);

  const refreshSecurity = useCallback(async () => {
    try {
      applySecurity(await loadSecurity());
    } catch {
      // La modalità demo senza server mantiene i default locali.
    }
  }, [applySecurity]);

  // Anche lo stato di sicurezza viene dal motore: senza questa lettura la
  // pagina mostrerebbe i valori di partenza al posto di blocco automatico,
  // Privacy Mode e ultimo sblocco veri.
  useEffect(() => {
    if (!initialUnlocked || initialBundle || isDesktop()) return;
    void refreshSecurity();
  }, [initialUnlocked, initialBundle, refreshSecurity]);

  const handlePrivacy = useCallback(
    (value: boolean) => {
      const previous = privacy;
      setPrivacy(value);
      void setPrivacyMode(value)
        .then(setSecurity)
        .catch(() => setPrivacy(previous));
    },
    [privacy],
  );

  const handleLock = useCallback(async () => {
    try {
      await lockSession();
    } catch {
      // Anche senza processo desktop la UI torna alla schermata di sblocco.
    }
    setUnlocked(false);
    setNewRecovery(null);
  }, []);

  useEffect(() => {
    if (!unlocked) return;
    let last = Date.now();
    const reset = () => {
      last = Date.now();
    };
    const events: (keyof WindowEventMap)[] = ["mousemove", "mousedown", "keydown", "scroll", "touchstart"];
    events.forEach((event) => window.addEventListener(event, reset, { passive: true }));
    const timer = window.setInterval(() => {
      if (Date.now() - last >= security.auto_lock_minutes * 60_000) {
        void handleLock();
      }
    }, 1_000);
    return () => {
      events.forEach((event) => window.removeEventListener(event, reset));
      window.clearInterval(timer);
    };
  }, [unlocked, security.auto_lock_minutes, handleLock]);

  const applyTheme = useCallback((value: Theme) => {
    const resolved =
      value === "system"
        ? window.matchMedia("(prefers-color-scheme: dark)").matches
          ? "dark"
          : "light"
        : value;
    document.documentElement.dataset.theme = resolved;
    savePreference("theme", value);
  }, []);

  useEffect(() => {
    applyTheme(theme);
    const media = window.matchMedia("(prefers-color-scheme: dark)");
    const listener = () => theme === "system" && applyTheme("system");
    media.addEventListener("change", listener);
    return () => media.removeEventListener("change", listener);
  }, [theme, applyTheme]);

  useEffect(() => {
    document.documentElement.dataset.density = density;
    savePreference("density", density);
  }, [density]);

  useEffect(() => {
    applyTextSize(textSize);
    savePreference("textSize", textSize);
  }, [textSize]);

  useEffect(() => {
    setDateStyle(dateStyle);
    savePreference("dateStyle", dateStyle);
    // Il formato dei numeri e delle date cambia le cifre già in pagina: il
    // cambio di stato forza il render della schermata attiva.
  }, [dateStyle]);

  useEffect(() => {
    setNumberStyle(numberStyle);
    savePreference("numberStyle", numberStyle);
  }, [numberStyle]);

  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (matchesCombo(event, shortcuts.palette)) {
        event.preventDefault();
        setPaletteOpen((open) => !open);
        return;
      }
      if (matchesCombo(event, shortcuts.privacy)) {
        event.preventDefault();
        handlePrivacy(!privacy);
        return;
      }
      if (matchesCombo(event, shortcuts.theme)) {
        event.preventDefault();
        setTheme(theme === "dark" ? "light" : "dark");
        return;
      }
      if (matchesCombo(event, shortcuts.density)) {
        event.preventDefault();
        setDensity(density === "compact" ? "comfortable" : "compact");
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [handlePrivacy, privacy, shortcuts, theme, density]);

  const periods = bundle.periods;
  const latestWithData = periods.findIndex((entry) => entry.ledger.length > 0);
  const activePeriod = periodIndex ?? (latestWithData > 0 ? latestWithData : 0);
  const period = periods[Math.min(activePeriod, Math.max(0, periods.length - 1))];

  const commands = useMemo<Command[]>(() => {
    const items: Command[] = leaves.map((entry) => ({
      id: `nav-${entry.id}`,
      label: entry.label,
      group: tr("Vai a"),
      run: () => setLeafId(entry.id),
    }));
    items.push(
      {
        id: "privacy",
        label: privacy ? it.actions.privacyOn : tr("Attiva la modalità privacy"),
        group: tr("Azione"),
        run: () => handlePrivacy(!privacy),
      },
      {
        id: "theme",
        label: theme === "dark" ? tr("Tema chiaro") : tr("Tema scuro"),
        group: tr("Azione"),
        run: () => setTheme(theme === "dark" ? "light" : "dark"),
      },
    );
    return items;
  }, [leaves, privacy, theme, handlePrivacy, locale]);

  const openLedger = useCallback((query: string) => {
    setLedgerQuery(query);
    setLeafId("ledger");
  }, []);

  const handleUnlock = async (password: string) => {
    if (isDesktop()) {
      const loaded = await desktop.unlock(password);
      setBundle(loaded);
      const recovery = await desktop.takeRecoveryKey();
      if (recovery) setNewRecovery(recovery);
    } else {
      await verifyPassword(password);
      setBundle(await loadBundle());
    }
    setUnlocked(true);
    await refreshSecurity();
  };

  const handleRecover = async (recoveryKey: string, newPassword: string) => {
    const result = await recoverWithRecoveryKey({
      recovery_key: recoveryKey,
      new_password: newPassword,
    });
    if (isDesktop()) {
      if (!result.bundle) throw new Error(tr("Archivio non riaperto"));
      setBundle(result.bundle);
    } else {
      setBundle(await loadBundle());
    }
    setUnlocked(true);
    setNewRecovery(result.recovery_key);
    await refreshSecurity();
  };

  const handleFirstRunStart = async ({ folder, password }: FirstRunStartInput) => {
    const result = await desktop.firstRunStart({ folder, password });
    setVaultState({ exists: true, encrypted: true });
    return { recoveryKey: result.recovery_key, dataDir: result.data_dir };
  };

  const handleFirstRunFinish = async (input: FirstRunFinishInput) => {
    const loaded = await desktop.firstRunFinish({
      base_currency: input.baseCurrency,
      account_name: input.accountName.length > 0 ? input.accountName : null,
      account_kind: input.accountKind,
    });
    setBundle(loaded);
    setUnlocked(true);
    await refreshSecurity();
  };

  if (!unlocked) {
    // Senza archivio sul disco non si chiede una password che non esiste: si
    // apre il primo avvio (GLO-7).
    if (isDesktop() && vaultState?.exists === false) {
      return (
        <FirstRun
          defaultFolder={defaultFolder}
          onStart={handleFirstRunStart}
          onFinish={handleFirstRunFinish}
        />
      );
    }
    const enterDemo = async () => {
      try {
        setBundle(await loadBundle());
      } catch {
        // La preview statica resta utilizzabile anche senza server locale.
      }
      setUnlocked(true);
      await refreshSecurity();
    };
    return (
      <Unlock
        onUnlock={handleUnlock}
        onRecover={handleRecover}
        onDemo={() => void enterDemo()}
        vaultState={vaultState}
      />
    );
  }

  if (!period) {
    return (
      <main className="grid min-h-screen place-items-center p-8">
        <div className="panel max-w-[420px] p-6 text-center">
          <h1 className="text-[18px] font-semibold">{tr("Nessun periodo disponibile")}</h1>
          <p className="mt-2 text-[13px] text-ink-2">
            {tr("Genera i dati dimostrativi con")}{" "}
            <code>cargo run -p cifra-api --bin demo-export</code>.
          </p>
        </div>
      </main>
    );
  }

  const screenProps: ScreenProps = {
    bundle,
    period,
    privacy,
    section: current.section,
    onNavigate: openScreen,
    onOpenLedger: openLedger,
    theme,
    density,
    onTheme: setTheme,
    onDensity: setDensity,
    onPrivacy: handlePrivacy,
    onBundle: setBundle,
    security,
    onSecurity: applySecurity,
    onLock: () => void handleLock(),
    locale,
    onLocale: handleLocale,
    textSize,
    onTextSize: setTextSizeState,
    dateStyle,
    onDateStyle: setDateStyleState,
    numberStyle,
    onNumberStyle: setNumberStyleState,
    shortcuts,
    onShortcuts: handleShortcuts,
  };

  return (
    <div
      className="flex min-h-screen flex-col"
      data-bundle={bundleSource}
      data-bundle-fixed={initialBundle ? "1" : undefined}
    >
      <header
        className="sticky top-0 z-30 flex h-14 items-center gap-3 border-b border-line bg-panel/95 px-4 backdrop-blur"
        data-print="hide"
      >
        <button
          type="button"
          className="flex items-center gap-2.5 rounded-md pr-2 text-left"
          onClick={() => setLeafId(defaultLeafFor("overview"))}
          title={tr("Cifra, torna alla panoramica")}
        >
          <span className="font-serif text-[20px] font-medium leading-none text-brand-600" aria-hidden="true">
            C
          </span>
          <span className="font-serif text-[20px] font-medium tracking-tight">Cifra</span>
        </button>

        <span className="hidden h-5 w-px bg-line sm:block" />
        <nav
          aria-label={tr("Divisioni principali")}
          className="hidden items-center gap-1 xl:flex"
        >
          {divisions.map((division) => (
            <button
              key={division.id}
              type="button"
              className={`flex h-14 items-center border-b-2 px-2 text-[13px] ${activeDivision.id === division.id ? "border-brand-600 text-ink" : "border-transparent text-ink-2 hover:text-ink"}`}
              onClick={() => openDivision(division)}
              aria-current={activeDivision.id === division.id ? "page" : undefined}
            >
              {division.label}
            </button>
          ))}
        </nav>

        <div className="flex min-w-0 items-center xl:hidden">
          <label className="sr-only" htmlFor="division">
            {tr("Divisione")}
          </label>
          <select
            id="division"
            className="h-8 max-w-[150px] rounded-[6px] border border-line bg-raised px-2 text-[12px]"
            value={activeDivision.id}
            onChange={(event) => {
              const division = divisions.find((entry) => entry.id === event.target.value);
              if (division) openDivision(division);
            }}
          >
            {divisions.map((division) => (
              <option key={division.id} value={division.id}>
                {division.label}
              </option>
            ))}
          </select>
        </div>

        <div className="flex-1" />

        <div className="hidden shrink-0 items-center gap-1.5 sm:flex">
          <label className="sr-only" htmlFor="period">
            {tr("Periodo")}
          </label>
          <select
            id="period"
            className="h-8 rounded-[6px] border border-line bg-raised px-2 text-[12px]"
            value={activePeriod}
            onChange={(event) => setPeriodIndex(Number(event.target.value))}
          >
            {periods.map((entry, index) => (
              <option key={entry.start} value={index}>
                {entry.label === "Ultimi 12 mesi" ||
                entry.label === "Storico precedente" ||
                entry.label.startsWith("Anno ")
                  ? tr(entry.label)
                  : formatMonthYear(entry.start)}
              </option>
            ))}
          </select>
        </div>

        <button
          type="button"
          className="btn btn-ghost h-8 px-2 text-[12px] text-ink-2"
          onClick={() => setPaletteOpen(true)}
          aria-label={`${it.actions.palette} Ctrl K`}
        >
          <Icon name="search" size={16} />
          <kbd className="hidden rounded border border-line px-1 text-[10px] text-muted lg:inline">Ctrl K</kbd>
        </button>
        <button
          type="button"
          className="btn btn-ghost h-8 px-2"
          onClick={() => handlePrivacy(!privacy)}
          aria-label={privacy ? it.actions.privacyOn : it.actions.privacy}
          aria-pressed={privacy}
        >
          <Icon name={privacy ? "eyeOff" : "eye"} size={16} />
        </button>
        <button
          type="button"
          className="btn btn-ghost h-8 px-2"
          onClick={() => setTheme(theme === "dark" ? "light" : "dark")}
          aria-label={it.actions.theme}
        >
          <Icon name={theme === "dark" ? "sun" : "moon"} size={16} />
        </button>
        <button
          type="button"
          className="btn btn-ghost h-8 px-2"
          onClick={() => void handleLock()}
          aria-label={it.actions.lock}
        >
          <Icon name="lock" size={16} />
        </button>
      </header>

      <nav
        aria-label={`${tr("Navigazione rapida")} · ${activeDivision.label}`}
        className="flex gap-1 overflow-x-auto border-b border-line bg-panel px-4 py-2 lg:hidden"
        data-print="hide"
      >
        {activeDivision.leaves.map((leaf) => (
          <button
            key={leaf.id}
            type="button"
            className={`flex h-8 shrink-0 items-center gap-1.5 border-b-2 px-2 text-[12px] ${
              leafId === leaf.id ? "border-brand-600 text-ink" : "border-transparent text-ink-2"
            }`}
            onClick={() => setLeafId(leaf.id)}
            aria-current={leafId === leaf.id ? "page" : undefined}
          >
            <Icon name={leaf.icon} size={14} />
            {leaf.label}
          </button>
        ))}
      </nav>

      <div className="flex flex-1">
        <aside
          aria-label={`${tr("Sezioni di")} ${activeDivision.label}`}
          className="hidden w-[208px] shrink-0 border-r border-line bg-panel px-2.5 py-4 lg:block"
          data-print="hide"
        >
          <div className="mb-5">
            <div className="px-2 pb-2 font-serif text-[16px] font-medium">{tr("Sezioni")}</div>
            <ul className="space-y-0.5">
              {activeDivision.leaves.map((leaf) => (
                <li key={leaf.id}>
                  <button
                    type="button"
                    onClick={() => setLeafId(leaf.id)}
                    aria-current={leafId === leaf.id ? "page" : undefined}
                    className={`flex w-full items-center gap-2.5 px-2 py-1.5 text-left text-[13px] transition-colors ${
                      leafId === leaf.id
                        ? "bg-[var(--evidenziatore)] font-[560] text-ink"
                        : "text-ink-2 hover:text-ink"
                    }`}
                  >
                    <Icon name={leaf.icon} size={16} />
                    {leaf.label}
                  </button>
                </li>
              ))}
            </ul>
          </div>

          <div className="mt-8 border-t border-line pt-3">
            <div className="font-serif text-[16px] font-medium">{tr("Archivio")}</div>
            <p className="mt-1 text-[11px] leading-relaxed text-muted">
              {isDesktop()
                ? security.encrypted
                  ? tr("Archivio cifrato sul dispositivo.")
                  : tr("Archivio in chiaro sul dispositivo.")
                : tr("Archivio dimostrativo sul server locale.")}
            </p>
            <div className="mt-2 flex items-center gap-1.5 text-[11px] text-pos">
              <span className="h-1.5 w-1.5 rounded-full bg-pos" />
              {bundle.state.entries} {tr("scritture")}
            </div>
          </div>
        </aside>

        <main className="min-w-0 flex-1 px-4 py-6 sm:px-6 lg:px-8">
          <div className="mx-auto max-w-[1360px]">
            {screen !== "overview" &&
              screen !== "agenda" &&
              screen !== "accounts" &&
              screen !== "ledger" &&
              screen !== "rules" &&
              screen !== "payees" &&
              screen !== "categories" &&
              screen !== "flows" &&
              screen !== "income" &&
              screen !== "expenses" &&
              screen !== "budget" &&
              screen !== "schedule" &&
              screen !== "compare" &&
              screen !== "savings" &&
              screen !== "cashflow" &&
              screen !== "insights" &&
              screen !== "envelopes" &&
              screen !== "tax" &&
              screen !== "realized" &&
              screen !== "sell" &&
              screen !== "declaration" &&
              screen !== "wealth" &&
              screen !== "evolution" &&
              screen !== "vehicles" &&
              screen !== "pension" &&
              screen !== "credits" &&
              screen !== "debts" &&
              screen !== "mortgage-simulator" &&
              screen !== "lifeline" &&
              screen !== "scenarios" &&
              screen !== "activity-summary" &&
              screen !== "documents" &&
              screen !== "counterparties" &&
              screen !== "open-items" &&
              screen !== "archive-reports" &&
              screen !== "vault" &&
              screen !== "transfer" &&
              screen !== "chronology" &&
              screen !== "search" &&
              screen !== "tax-rules" &&
              screen !== "tax-deadlines" &&
              screen !== "deductible" &&
              screen !== "backtest" &&
              screen !== "currency" &&
              screen !== "security" &&
              screen !== "network" &&
              screen !== "appearance" &&
              screen !== "shortcuts" &&
              screen !== "about" &&
              screen !== "reconciliation" &&
              (screen !== "portfolio" ||
                (current.section !== "positions" &&
                  current.section !== "card" &&
                  current.section !== "operations" &&
                  current.section !== "lots" &&
                  current.section !== "performance" &&
                  current.section !== "allocation" &&
                  current.section !== "risk" &&
                  current.section !== "costs" &&
                  current.section !== "profile" &&
                  current.section !== "rebalance" &&
                  current.section !== "income")) &&
              screen !== "import" && (
            <div className="mb-5 flex flex-wrap items-end justify-between gap-3">
              <div>
                <div className="text-[12px] text-muted">
                  {isDesktop() ? tr("Archivio locale") : it.app.demo}
                </div>
                <h1 className="mt-1 font-serif text-[32px] font-medium leading-[1.15] tracking-tight">
                  {activeDivision.label}{" "}
                  <span className="mx-1.5 text-muted" aria-hidden="true">
                    /
                  </span>{" "}
                  {current.label}
                </h1>
              </div>
              <div className="flex items-center gap-2 text-[12px] text-muted">
                <span className="chip">{formatMonthYear(period.start)}</span>
                <span className="hidden sm:inline">
                  {formatDate(period.start)} – {formatDate(period.end)}
                </span>
              </div>
            </div>
            )}

            <div className="fade-in">
              {screen === "overview" && <Overview {...screenProps} />}
              {screen === "agenda" && <Agenda {...screenProps} />}
              {screen === "accounts" && <Accounts {...screenProps} />}
              {screen === "documents" && <Documents {...screenProps} />}
              {screen === "counterparties" && <Counterparties {...screenProps} />}
              {screen === "open-items" && <OpenItems {...screenProps} />}
              {screen === "archive-reports" && <ArchiveReports {...screenProps} />}
              {screen === "vault" && <DocumentVault {...screenProps} />}
              {screen === "transfer" && <ArchiveTransfer {...screenProps} />}
              {screen === "chronology" && <Chronology {...screenProps} />}
              {screen === "search" && <Search {...screenProps} />}
              {screen === "tax-rules" && <TaxRules {...screenProps} />}
              {screen === "tax-deadlines" && <TaxDeadlines {...screenProps} />}
              {screen === "deductible" && <Deductible {...screenProps} />}
              {screen === "backtest" && <Backtest {...screenProps} />}
              {screen === "import" && <ImportScreen {...screenProps} />}
              {screen === "ledger" && (
                <Ledger
                  {...screenProps}
                  query={ledgerQuery}
                  onQuery={setLedgerQuery}
                  // Finché c'è solo il demo statico gli ID non esistono nel motore.
                  live={bundle !== demo}
                />
              )}
              {screen === "rules" && <Rules {...screenProps} />}
              {screen === "payees" && <Payees {...screenProps} />}
              {screen === "categories" && <Categories {...screenProps} />}
              {screen === "flows" && <Flows {...screenProps} />}
              {screen === "income" && <Income {...screenProps} />}
              {screen === "expenses" && <Expenses {...screenProps} />}
              {screen === "budget" && <Budget {...screenProps} />}
              {screen === "schedule" && <Schedule {...screenProps} />}
              {screen === "compare" && <Compare {...screenProps} />}
              {screen === "savings" && <Savings {...screenProps} />}
              {screen === "cashflow" && <Cashflow {...screenProps} />}
              {screen === "insights" && <Insights {...screenProps} />}
              {screen === "envelopes" && <Envelopes {...screenProps} />}
              {screen === "reconciliation" && <Reconciliation {...screenProps} />}
              {screen === "portfolio" && <Portfolio {...screenProps} />}
              {screen === "wealth" && <Wealth {...screenProps} />}
              {screen === "evolution" && <Evolution {...screenProps} />}
              {screen === "vehicles" && <Vehicles {...screenProps} />}
              {screen === "pension" && <Pension {...screenProps} />}
              {screen === "credits" && <Credits {...screenProps} />}
              {screen === "debts" && <Debts {...screenProps} />}
              {screen === "reports" && (
                <Reports
                  report={period.report}
                  monthly={period.analysis.monthly}
                  privacy={privacy}
                />
              )}
              {screen === "analysis" && <Analysis {...screenProps} />}
              {screen === "planning" && <Planning {...screenProps} />}
              {screen === "fire" && <Fire {...screenProps} />}
              {screen === "decumulation" && <Decumulation {...screenProps} />}
              {screen === "mortgage-simulator" && (
                <MortgageSimulator {...screenProps} />
              )}
              {screen === "lifeline" && <LifeLine {...screenProps} />}
              {screen === "scenarios" && <Scenarios {...screenProps} />}
              {screen === "activity-summary" && <ActivitySummary {...screenProps} />}
              {screen === "tax" && <AnnualTax {...screenProps} />}
              {screen === "realized" && <Realized {...screenProps} />}
              {screen === "sell" && <SellSimulator {...screenProps} />}
              {screen === "declaration" && <Declaration {...screenProps} />}
              {screen === "property" && <Property {...screenProps} />}
              {screen === "bond-ladder" && <BondLadder {...screenProps} />}
              {screen === "settings" && <Settings {...screenProps} />}
              {screen === "currency" && <Currency {...screenProps} />}
              {screen === "security" && (
                <Security
                  security={security}
                  onSecurity={setSecurity}
                  privacy={privacy}
                  onPrivacy={handlePrivacy}
                  onLock={handleLock}
                />
              )}
              {screen === "network" && <Network {...screenProps} />}
              {screen === "appearance" && <Appearance {...screenProps} />}
              {screen === "shortcuts" && <Shortcuts {...screenProps} />}
              {screen === "about" && <About {...screenProps} />}
            </div>
          </div>
        </main>
      </div>

      <footer
        className="sticky bottom-0 z-20 flex h-8 items-center gap-4 border-t border-line bg-panel px-4 text-[11px] text-muted"
        data-print="hide"
      >
        <span className="flex items-center gap-1.5">
          <span className="h-1.5 w-1.5 rounded-full bg-pos" />
          {security.encrypted ? tr("Archivio locale sigillato") : tr("Archivio locale in chiaro")}
        </span>
        <span className="hidden sm:inline">{tr("Salvato automaticamente")}</span>
        <span className="hidden md:inline">{tr("Prezzi locali · nessuna rete")}</span>
        <span className="ml-auto">Cifra 0.1.0</span>
      </footer>

      <CommandPalette open={paletteOpen} commands={commands} onClose={() => setPaletteOpen(false)} />

      {newRecovery && (
        <div className="fixed inset-0 z-50 grid place-items-center bg-ink/35 p-4" role="dialog" aria-modal="true" aria-label={tr("Nuova chiave di recupero")}>
          <div className="panel w-full max-w-[520px] bg-raised p-6 shadow-xl">
            <div className="flex items-center gap-2 text-brand">
              <Icon name="key" size={18} />
              <h2 className="text-[16px] font-semibold text-ink">{tr("Salva la chiave di recupero")}</h2>
            </div>
            <p className="mt-2 text-[12px] leading-relaxed text-ink-2">
              {tr("Viene mostrata una sola volta. Se la perdi e dimentichi la password, l'archivio non è più recuperabile.")}
            </p>
            <textarea
              className="field mt-4 h-24 w-full resize-none font-mono text-[12px]"
              readOnly
              value={newRecovery}
              aria-label={tr("Chiave di recupero")}
            />
            <div className="mt-4 flex justify-end gap-2">
              <button
                type="button"
                className="btn text-[12px]"
                onClick={() => void navigator.clipboard?.writeText(newRecovery)}
              >
                {tr("Copia")}
              </button>
              <button type="button" className="btn btn-primary text-[12px]" onClick={() => setNewRecovery(null)}>
                {tr("Ho salvato la chiave")}
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
