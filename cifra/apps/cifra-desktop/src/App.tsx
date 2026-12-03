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
import { Billing } from "./screens/Billing";
import { Overview } from "./screens/Overview";
import { Ledger } from "./screens/Ledger";
import { Portfolio } from "./screens/Portfolio";
import { Wealth } from "./screens/Wealth";
import { Analysis } from "./screens/Analysis";
import { Reports } from "./screens/Reports";
import { Planning } from "./screens/Planning";
import { Settings } from "./screens/Settings";
import { Import as ImportScreen } from "./screens/Import";

export type { ScreenId, ScreenSection } from "./lib/navigation";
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
}

export interface AppProps {
  initialScreen?: ScreenId;
  initialUnlocked?: boolean;
  initialTheme?: Theme;
  initialDensity?: Density;
  initialBundle?: DemoBundle;
}

const defaultSecurity: SecurityStateDto = {
  auto_lock_minutes: 5,
  privacy_mode: false,
  password_min_length: 8,
};

function readTheme(): Theme {
  const stored = localStorage.getItem("cifra.theme");
  return stored === "light" || stored === "dark" || stored === "system" ? stored : "system";
}

function readDensity(): Density {
  return localStorage.getItem("cifra.density") === "compact" ? "compact" : "comfortable";
}

export function App({
  initialScreen = "overview",
  initialUnlocked = false,
  initialTheme,
  initialDensity,
  initialBundle,
}: AppProps = {}) {
  const [unlocked, setUnlocked] = useState(initialUnlocked);
  const [bundle, setBundle] = useState<DemoBundle>(initialBundle ?? demo);
  const [leafId, setLeafId] = useState(() => defaultLeafFor(initialScreen));
  const [periodIndex, setPeriodIndex] = useState(0);
  const [ledgerQuery, setLedgerQuery] = useState("");
  const [privacy, setPrivacy] = useState(false);
  const [security, setSecurity] = useState<SecurityStateDto>(defaultSecurity);
  const [newRecovery, setNewRecovery] = useState<string | null>(null);
  const [paletteOpen, setPaletteOpen] = useState(false);
  const [theme, setTheme] = useState<Theme>(() => initialTheme ?? readTheme());
  const [density, setDensity] = useState<Density>(() => initialDensity ?? readDensity());
  const [locale, setLocaleState] = useState<Locale>(readLocale);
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
    void loadBundle().then(setBundle).catch(() => undefined);
  }, [initialUnlocked, initialBundle]);

  const applySecurity = useCallback((state: SecurityStateDto) => {
    setSecurity(state);
    setPrivacy(state.privacy_mode);
  }, []);

  const refreshSecurity = useCallback(async () => {
    try {
      applySecurity(await loadSecurity());
    } catch {
      // La modalità demo senza server mantiene i default locali.
    }
  }, [applySecurity]);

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
    localStorage.setItem("cifra.theme", value);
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
    localStorage.setItem("cifra.density", density);
  }, [density]);

  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "k") {
        event.preventDefault();
        setPaletteOpen((open) => !open);
      }
      if ((event.ctrlKey || event.metaKey) && event.shiftKey && event.key.toLowerCase() === "p") {
        event.preventDefault();
        handlePrivacy(!privacy);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [handlePrivacy, privacy]);

  const periods = bundle.periods;
  const period = periods[Math.min(periodIndex, Math.max(0, periods.length - 1))];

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

  if (!unlocked) {
    const enterDemo = async () => {
      try {
        setBundle(await loadBundle());
      } catch {
        // La preview statica resta utilizzabile anche senza server locale.
      }
      setUnlocked(true);
      await refreshSecurity();
    };
    return <Unlock onUnlock={handleUnlock} onRecover={handleRecover} onDemo={() => void enterDemo()} />;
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
  };

  return (
    <div className="flex min-h-screen flex-col">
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
          <span className="grid h-7 w-7 place-items-center rounded-[8px] bg-brand text-on-brand">
            <span className="hero-figure text-[15px] leading-none">C</span>
          </span>
          <span className="text-[14px] font-semibold tracking-tight">Cifra</span>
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
              className={`btn btn-ghost h-8 px-2.5 text-[12px] ${activeDivision.id === division.id ? "bg-brand-soft text-brand-strong" : "text-ink-2"}`}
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
            value={periodIndex}
            onChange={(event) => setPeriodIndex(Number(event.target.value))}
          >
            {periods.map((entry, index) => (
              <option key={entry.start} value={index}>
                {formatMonthYear(entry.start)}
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
            className={`btn btn-ghost h-8 shrink-0 px-2.5 text-[12px] ${
              leafId === leaf.id ? "bg-brand-soft text-brand-strong" : "text-ink-2"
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
            <div className="label px-2 pb-2">{tr("Sezione")}</div>
            <ul className="space-y-0.5">
              {activeDivision.leaves.map((leaf) => (
                <li key={leaf.id}>
                  <button
                    type="button"
                    onClick={() => setLeafId(leaf.id)}
                    aria-current={leafId === leaf.id ? "page" : undefined}
                    className={`flex w-full items-center gap-2.5 rounded-[7px] px-2 py-1.5 text-left text-[13px] transition-colors ${
                      leafId === leaf.id
                        ? "bg-brand-soft font-560 text-brand-strong"
                        : "text-ink-2 hover:bg-base"
                    }`}
                  >
                    <Icon name={leaf.icon} size={16} />
                    {leaf.label}
                  </button>
                </li>
              ))}
            </ul>
          </div>

          <div className="mt-8 rounded-[8px] border border-line bg-base p-3">
            <div className="label">{tr("Archivio")}</div>
            <p className="mt-1 text-[11px] leading-relaxed text-muted">
              {isDesktop()
                ? tr("Archivio cifrato sul dispositivo.")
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
            <div className="mb-5 flex flex-wrap items-end justify-between gap-3">
              <div>
                <div className="label">{it.app.demo}</div>
                <h1 className="mt-1 text-[24px] font-semibold tracking-tight">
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

            <div className="fade-in">
              {screen === "overview" && <Overview {...screenProps} />}
              {screen === "billing" && <Billing {...screenProps} />}
              {screen === "import" && <ImportScreen {...screenProps} />}
              {screen === "ledger" && <Ledger {...screenProps} query={ledgerQuery} onQuery={setLedgerQuery} />}
              {screen === "portfolio" && <Portfolio {...screenProps} />}
              {screen === "wealth" && <Wealth {...screenProps} />}
              {screen === "reports" && <Reports report={period.report} privacy={privacy} />}
              {screen === "analysis" && <Analysis {...screenProps} />}
              {screen === "planning" && <Planning {...screenProps} />}
              {screen === "settings" && <Settings {...screenProps} />}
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
          {tr("Archivio locale sigillato")}
        </span>
        <span className="hidden sm:inline">{tr("Salvato automaticamente")}</span>
        <span className="hidden md:inline">{tr("Prezzi dimostrativi · nessuna rete")}</span>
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
