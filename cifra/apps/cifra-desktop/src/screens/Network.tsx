import { useEffect, useState } from "react";
import type { ScreenProps } from "../App";
import type { NetworkCallDto, NetworkDto } from "../bindings.specta";
import { Icon } from "../components/Icons";
import { Tavola } from "../components/EditorialTemplates";
import { runNetwork, setNetworkConsent } from "../lib/backend";
import { formatDate } from "../lib/format";
import { tr } from "../lib/i18n";

function todayIso(): string {
  return new Date().toISOString().slice(0, 10);
}

const PERIODS = [30, 90, 0] as const;
const OUTCOMES = ["all", "ok", "cached", "denied", "error"] as const;

/**
 * Rete e provider (IMP-4): la sezione «Rete e provider» delle Impostazioni.
 *
 * La rete è spenta e la pagina non chiama niente. Mostra i consensi per scopo,
 * i simboli che una richiesta chiederebbe e il registro delle chiamate: quelle
 * negate restano scritte, così si vede cosa l'app ha rifiutato di fare.
 */
export function NetworkView({
  data,
  busy = false,
  ready = true,
  error = null,
  asOf,
  days = 30,
  outcome = "all",
  search = "",
  onDays = () => {},
  onOutcome = () => {},
  onSearch = () => {},
  onReset = () => {},
  onConsent = () => {},
  onRetry,
  embedded = true,
}: {
  data: NetworkDto | null;
  busy?: boolean;
  ready?: boolean;
  error?: string | null;
  asOf: string;
  days?: number;
  outcome?: string;
  search?: string;
  onDays?: (days: number) => void;
  onOutcome?: (outcome: string) => void;
  onSearch?: (search: string) => void;
  onReset?: () => void;
  onConsent?: (purpose: string, allowed: boolean) => void;
  onRetry?: () => void;
  embedded?: boolean;
}) {
  const consents = data?.consents ?? [];
  const symbols = data?.symbols ?? [];
  const calls: NetworkCallDto[] = data?.calls ?? [];

  return (
    <div
      data-network-ready={ready ? "1" : "0"}
      data-network-busy={busy ? "1" : "0"}
      data-network-base={data?.base ?? ""}
      data-network-calls={String(data?.totals.calls ?? 0)}
      data-network-symbols={String(data?.totals.symbols ?? 0)}
      data-network-blocked={String(data?.totals.blocked ?? 0)}
      data-network-denied={String(data?.totals.denied ?? 0)}
    >
      <Tavola
        embedded={embedded}
        title={tr("Rete e provider")}
        question={tr("Cosa uscirebbe da questo computer se la rete fosse accesa?")}
        period={formatDate(asOf)}
        margin={
          <div className="grid gap-3 text-[12px] text-ink-2">
            {data && (
              <div className="grid gap-1" data-network-facts="1">
                <span className="text-[10px] uppercase tracking-wide text-muted">
                  {tr("Consensi accesi {count}", {
                    count: String(consents.filter((consent) => consent.allowed).length),
                  })}
                </span>
                <span className="tnum" data-network-fact="calls">
                  {tr("Chiamate nel periodo {count}", { count: String(data.totals.calls) })}
                </span>
                <span className="tnum">
                  {tr("Riuscite {ok}, negate {denied}", {
                    ok: String(data.totals.ok),
                    denied: String(data.totals.denied),
                  })}
                </span>
                <span className="tnum">
                  {tr("Errori {errors}, dalla cache {cached}", {
                    errors: String(data.totals.errors),
                    cached: String(data.totals.cached),
                  })}
                </span>
                <span className="tnum">
                  {tr("Simboli {symbols}, richiedibili {available}, bloccati {blocked}", {
                    symbols: String(data.totals.symbols),
                    available: String(data.totals.available),
                    blocked: String(data.totals.blocked),
                  })}
                </span>
              </div>
            )}
            <p className="text-[12px] leading-relaxed text-muted" data-network-rule="1">
              {data?.rule ?? ""}
            </p>
            <p className="text-[12px] leading-relaxed text-muted" data-network-policy="1">
              {data?.policy ?? ""}
            </p>
            {data && data.missing.length > 0 && (
              <ul className="list-disc pl-5 text-[11px] leading-relaxed text-muted">
                {data.missing.map((line) => (
                  <li key={line} data-network-missing-line={line}>
                    {line}
                  </li>
                ))}
              </ul>
            )}
          </div>
        }
      >
        <div className="grid min-w-0 gap-4">
          <div
            className="flex items-start gap-2 border border-hairline px-3 py-2 text-[12px] leading-relaxed text-ink-2"
            data-network-banner="1"
          >
            <Icon name="alert" size={14} />
            <span>
              {tr(
                "La rete è spenta: nessun provider è attivo e nessuna richiesta parte da questa pagina.",
              )}
            </span>
          </div>

          {error && (
            <p className="text-[12px] text-neg" role="alert" data-network-error={error}>
              {tr("Rete non leggibile: {message}", { message: error })}{" "}
              {onRetry && (
                <button
                  type="button"
                  className="btn btn-ghost h-7 px-2 text-[11px]"
                  onClick={onRetry}
                  data-network-retry="1"
                >
                  {tr("Riprova")}
                </button>
              )}
            </p>
          )}
          {busy && !data && (
            <p className="py-8 text-center text-[13px] text-muted" data-network-loading="1">
              {tr("Lettura dei consensi…")}
            </p>
          )}

          {data && (
            <section aria-label={tr("Consenso per scopo")} className="grid min-w-0 gap-2">
              <h2 className="text-[14px] font-560">{tr("Consenso per scopo")}</h2>
              <ul className="grid gap-2" data-network-consents="1">
                {consents.map((consent) => (
                  <li
                    key={consent.purpose}
                    className="flex flex-wrap items-start justify-between gap-2 border-b border-hairline pb-2"
                    data-network-consent={consent.purpose}
                    data-network-consent-allowed={consent.allowed ? "1" : "0"}
                  >
                    <div className="grid gap-0.5">
                      <span className="text-[12px] text-ink">{consent.label}</span>
                      <span className="text-[11px] leading-relaxed text-muted">
                        {consent.effect}
                      </span>
                    </div>
                    <button
                      type="button"
                      className="btn btn-ghost h-7 shrink-0 px-2 text-[11px]"
                      aria-pressed={consent.allowed}
                      onClick={() => onConsent(consent.purpose, !consent.allowed)}
                      data-network-consent-button={consent.purpose}
                    >
                      {consent.allowed ? tr("Concesso") : tr("Negato")}
                    </button>
                  </li>
                ))}
              </ul>
            </section>
          )}

          {data && (
            <section aria-label={tr("Simboli che verrebbero richiesti")} className="grid min-w-0 gap-2">
              <h2 className="text-[14px] font-560">{tr("Simboli che verrebbero richiesti")}</h2>
              {symbols.length === 0 ? (
                <p className="text-[12px] text-muted" data-network-symbols-empty="1">
                  {tr("Nessun simbolo da richiedere: non ci sono titoli con ticker, indici né valute estere.")}
                </p>
              ) : (
                <div
                  className="min-w-0 overflow-auto"
                  role="region"
                  aria-label={tr("Simboli che verrebbero richiesti")}
                  tabIndex={0}
                >
                  <table className="w-full min-w-[620px] border-collapse text-[12px]">
                    <caption className="sr-only">{tr("Simboli che verrebbero richiesti")}</caption>
                    <thead>
                      <tr className="text-left text-[10px] uppercase tracking-wide text-muted">
                        <th scope="col" className="py-2 pr-3 font-560">{tr("Simbolo")}</th>
                        <th scope="col" className="py-2 pr-3 font-560">{tr("Scopo")}</th>
                        <th scope="col" className="py-2 pr-3 font-560">{tr("Provider")}</th>
                        <th scope="col" className="py-2 pr-3 font-560">{tr("Perché servirebbe")}</th>
                        <th scope="col" className="py-2 font-560">{tr("Stato")}</th>
                      </tr>
                    </thead>
                    <tbody>
                      {symbols.map((symbol) => (
                        <tr
                          key={`${symbol.purpose}-${symbol.symbol}`}
                          data-network-symbol={symbol.symbol}
                          data-network-symbol-purpose={symbol.purpose}
                          data-network-symbol-state={symbol.state}
                        >
                          <th scope="row" className="py-1.5 pr-3 text-left font-normal">
                            {symbol.symbol}
                          </th>
                          <td className="py-1.5 pr-3">{symbol.purpose_label}</td>
                          <td className="py-1.5 pr-3">{symbol.provider}</td>
                          <td className="py-1.5 pr-3 text-ink-2">{symbol.reason}</td>
                          <td className="py-1.5">{symbol.state_label}</td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              )}
            </section>
          )}

          <section aria-label={tr("Registro delle chiamate")} className="grid min-w-0 gap-2">
            <div className="flex flex-wrap items-center gap-2" data-network-filters="1">
              <h2 className="mr-2 text-[14px] font-560">{tr("Registro delle chiamate")}</h2>
              <label className="flex items-center gap-1 text-[11px] text-ink-2">
                {tr("Periodo")}
                <select
                  className="input h-7 text-[11px]"
                  value={String(days)}
                  onChange={(event) => onDays(Number(event.target.value))}
                  data-network-filter="days"
                >
                  {PERIODS.map((value) => (
                    <option key={value} value={String(value)}>
                      {value === 0 ? tr("tutto") : tr("{count} giorni", { count: String(value) })}
                    </option>
                  ))}
                </select>
              </label>
              <label className="flex items-center gap-1 text-[11px] text-ink-2">
                {tr("Esito")}
                <select
                  className="input h-7 text-[11px]"
                  value={outcome}
                  onChange={(event) => onOutcome(event.target.value)}
                  data-network-filter="outcome"
                >
                  {OUTCOMES.map((value) => (
                    <option key={value} value={value}>
                      {value === "all"
                        ? tr("tutti")
                        : value === "ok"
                          ? tr("riuscite")
                          : value === "cached"
                            ? tr("dalla cache")
                            : value === "denied"
                              ? tr("negate")
                              : tr("errori")}
                    </option>
                  ))}
                </select>
              </label>
              <label className="flex items-center gap-1 text-[11px] text-ink-2">
                {tr("Cerca")}
                <input
                  className="input h-7 w-[150px] text-[11px]"
                  value={search}
                  onChange={(event) => onSearch(event.target.value)}
                  placeholder={tr("provider, simbolo, dettaglio")}
                  data-network-filter="search"
                />
              </label>
              <button
                type="button"
                className="btn btn-ghost h-7 px-2 text-[11px]"
                onClick={onReset}
                data-network-filter="reset"
              >
                {tr("Azzera")}
              </button>
            </div>

            {data && calls.length === 0 ? (
              <p className="py-4 text-[12px] text-muted" data-network-calls-empty="1">
                {data.empty
                  ? tr("Il registro è vuoto: nessuna chiamata è stata tentata.")
                  : tr("Nessuna chiamata corrisponde ai filtri scelti.")}
              </p>
            ) : (
              calls.length > 0 && (
                <div
                  className="min-w-0 overflow-auto"
                  role="region"
                  aria-label={tr("Registro delle chiamate")}
                  tabIndex={0}
                >
                  <table className="w-full min-w-[760px] border-collapse text-[12px]">
                    <caption className="sr-only">{tr("Registro delle chiamate")}</caption>
                    <thead>
                      <tr className="text-left text-[10px] uppercase tracking-wide text-muted">
                        <th scope="col" className="py-2 pr-3 font-560">{tr("Quando")}</th>
                        <th scope="col" className="py-2 pr-3 font-560">{tr("Provider")}</th>
                        <th scope="col" className="py-2 pr-3 font-560">{tr("Scopo")}</th>
                        <th scope="col" className="py-2 pr-3 font-560">{tr("Simboli")}</th>
                        <th scope="col" className="py-2 pr-3 font-560">{tr("Esito")}</th>
                        <th scope="col" className="py-2 pr-3 font-560">{tr("Dettaglio")}</th>
                        <th scope="col" className="py-2 font-560">{tr("Origine")}</th>
                      </tr>
                    </thead>
                    <tbody>
                      {calls.map((call, index) => (
                        <tr
                          key={`${call.date}-${call.time}-${index}`}
                          data-network-call={call.symbols}
                          data-network-call-outcome={call.outcome}
                        >
                          <th scope="row" className="py-1.5 pr-3 text-left font-normal">
                            <span className="tnum">{call.date}</span>
                            <span className="ml-1 text-[10px] text-muted">{call.time}</span>
                          </th>
                          <td className="py-1.5 pr-3">{call.provider}</td>
                          <td className="py-1.5 pr-3">{call.purpose_label}</td>
                          <td className="py-1.5 pr-3">{call.symbols}</td>
                          <td className="py-1.5 pr-3">{call.outcome_label}</td>
                          <td className="py-1.5 pr-3 text-ink-2">{call.detail}</td>
                          <td className="py-1.5">{call.origin_label}</td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              )
            )}

            {data && (
              <p className="text-[11px] text-muted" data-network-status="1">
                {data.truncated
                  ? tr("Elenco tagliato: la tavola mostra le prime {limit} chiamate.", {
                      limit: "200",
                    })
                  : tr("Tutte le chiamate del periodo sono in tavola: {count}.", {
                      count: String(data.totals.calls),
                    })}
                {data.first_day && data.last_day
                  ? ` ${tr("Dal {first} al {last}.", {
                      first: data.first_day,
                      last: data.last_day,
                    })}`
                  : ""}
              </p>
            )}
          </section>
        </div>
      </Tavola>
    </div>
  );
}

/** Pagina live: legge consensi, simboli e registro dal motore. */
export function Network({ privacy }: ScreenProps) {
  const asOf = todayIso();
  const [data, setData] = useState<NetworkDto | null>(null);
  const [busy, setBusy] = useState(false);
  const [ready, setReady] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [days, setDays] = useState(30);
  const [outcome, setOutcome] = useState("all");
  const [search, setSearch] = useState("");
  const [attempt, setAttempt] = useState(0);
  void privacy;

  useEffect(() => {
    let cancelled = false;
    setBusy(true);
    runNetwork({ as_of: asOf, days, outcome, search })
      .then((report) => {
        if (cancelled) return;
        setData(report);
        setError(null);
        setReady(true);
      })
      .catch((cause: unknown) => {
        if (cancelled) return;
        setError(cause instanceof Error ? cause.message : String(cause));
        setReady(false);
      })
      .finally(() => {
        if (!cancelled) setBusy(false);
      });
    return () => {
      cancelled = true;
    };
  }, [asOf, days, outcome, search, attempt]);

  const toggle = (purpose: string, allowed: boolean) => {
    setNetworkConsent({ as_of: asOf, purpose, allowed })
      .then((report) => {
        setData(report);
        setError(null);
      })
      .catch((cause: unknown) => {
        setError(cause instanceof Error ? cause.message : String(cause));
      });
  };

  return (
    <NetworkView
      data={data}
      busy={busy}
      ready={ready}
      error={error}
      asOf={asOf}
      days={days}
      outcome={outcome}
      search={search}
      onDays={setDays}
      onOutcome={setOutcome}
      onSearch={setSearch}
      onReset={() => {
        setDays(30);
        setOutcome("all");
        setSearch("");
      }}
      onConsent={toggle}
      onRetry={() => setAttempt((value) => value + 1)}
    />
  );
}

/** Anteprima su fixture (storie Ladle, test SSR, matrice visiva). */
export function NetworkPreview({
  data,
  privacy = false,
  onConsent = () => {},
}: {
  data: NetworkDto;
  privacy?: boolean;
  onConsent?: (purpose: string, allowed: boolean) => void;
}) {
  void privacy;
  return (
    <NetworkView
      data={data}
      asOf="30/11/2026"
      days={0}
      embedded={false}
      onConsent={onConsent}
    />
  );
}
