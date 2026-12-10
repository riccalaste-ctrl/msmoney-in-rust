import { useEffect, useState } from "react";
import type { ScreenProps } from "../App";
import type { BacktestDto, BacktestYearDto } from "../bindings.specta";
import { Icon } from "../components/Icons";
import { Rendiconto } from "../components/EditorialTemplates";
import { runBacktest } from "../lib/backend";
import { formatDate, formatNumber } from "../lib/format";
import { tr } from "../lib/i18n";

const SHARES = [0, 20, 40, 60, 80, 100];

function pct(value: number | null | undefined): string {
  if (value === null || value === undefined) return "—";
  return `${(value * 100).toFixed(2).replace(".", ",")}%`;
}

function num(value: number | null | undefined): string {
  return value === null || value === undefined ? "—" : formatNumber(value, undefined, 0);
}

function todayIso(): string {
  return new Date().toISOString().slice(0, 10);
}

function points(values: number[], top: number): string {
  if (values.length === 0) return "";
  return values
    .map((value, index) => {
      const x = (index / Math.max(1, values.length - 1)) * 100;
      const y = 100 - (value / top) * 100;
      return `${x.toFixed(2)},${y.toFixed(2)}`;
    })
    .join(" ");
}

/** Indici cumulati delle due serie azionarie, con 100 all'inizio. */
function cumulative(years: BacktestYearDto[]): { sp500: number[]; msci: number[] } {
  let sp = 100;
  let ms = 100;
  const sp500: number[] = [];
  const msci: number[] = [];
  for (const year of years) {
    sp *= 1 + (year.sp500 ?? 0);
    ms *= 1 + (year.msci_world ?? 0);
    sp500.push(sp);
    msci.push(ms);
  }
  return { sp500, msci };
}

/** Quante volte 100 si moltiplica nella serie del portafoglio. */
function indexSeries(years: BacktestYearDto[]): number[] {
  return years.map((year) => year.index ?? 0);
}

/**
 * Prova sulla storia (PIA-4a, template T5 `Rendiconto`).
 *
 * Il dataset (S&P 500, Treasury 10 anni, MSCI World) è dentro il programma:
 * nessuna richiesta di rete. La pagina dichiara la provenienza e la licenza.
 */
export function BacktestView({
  data,
  shareBp,
  busy = false,
  ready = true,
  error = null,
  asOf,
  onShare,
  onRetry,
  embedded = true,
}: {
  data: BacktestDto | null;
  shareBp: number;
  busy?: boolean;
  ready?: boolean;
  error?: string | null;
  asOf: string;
  onShare?: (next: number) => void;
  onRetry?: () => void;
  embedded?: boolean;
}) {
  const years = data?.years ?? [];
  const index = indexSeries(years);
  const series = cumulative(years);
  const top =
    years.reduce(
      (max, value, position) =>
        Math.max(max, value.index ?? 0, series.sp500[position] ?? 0, series.msci[position] ?? 0),
      100,
    ) * 1.05;
  const share = data?.equity_share_bp ?? shareBp;

  return (
    <div
      data-backtest-ready={ready ? "1" : "0"}
      data-backtest-busy={busy ? "1" : "0"}
      data-backtest-share={String(share)}
      data-backtest-years={String(years.length)}
      data-backtest-first={String(data?.first_year ?? "")}
      data-backtest-last={String(data?.last_year ?? "")}
      data-backtest-cagr={String(data?.portfolio_cagr ?? "")}
      data-backtest-final={String(data?.final_index ?? "")}
      data-backtest-worst-year={String(data?.worst_year ?? "")}
      data-backtest-drawdown={String(data?.max_drawdown ?? "")}
      data-backtest-worst-start={String(data?.worst_window.start_year ?? "")}
    >
      <Rendiconto
        embedded={embedded}
        title={tr("Prova sulla storia")}
        question={tr("E se tornassero i mercati del passato?")}
        period={formatDate(asOf)}
        margin={
          <div className="grid gap-3 text-[12px] text-ink-2">
            {data && (
              <div className="grid gap-1" data-backtest-metrics="1">
                <span className="text-[10px] uppercase tracking-wide text-muted">
                  {tr("Portafoglio {share}", { share: `${share / 100}%` })}
                </span>
                <span className="tnum" data-backtest-metric="cagr">
                  {tr("{value} all'anno dal {from} al {to}", {
                    value: pct(data.portfolio_cagr),
                    from: String(data.first_year),
                    to: String(data.last_year),
                  })}
                </span>
                <span className="tnum" data-backtest-metric="final">
                  {tr("100 € diventano {value}", { value: num(data.final_index) })}
                </span>
                <span className="tnum" data-backtest-metric="drawdown">
                  {tr("Calo massimo {value} nel {year}", {
                    value: pct(data.max_drawdown),
                    year: String(data.max_drawdown_year),
                  })}
                </span>
                <span className="tnum" data-backtest-metric="worst">
                  {tr("Peggior anno {year}: {value}", {
                    year: String(data.worst_year),
                    value: pct(data.worst_year_return),
                  })}
                </span>
                <span className="tnum" data-backtest-metric="best">
                  {tr("Miglior anno {year}: {value}", {
                    year: String(data.best_year),
                    value: pct(data.best_year_return),
                  })}
                </span>
                <span className="tnum" data-backtest-metric="worst-window">
                  {tr("Peggior partenza: {from}-{to}, {value} all'anno", {
                    from: String(data.worst_window.start_year),
                    to: String(data.worst_window.end_year),
                    value: pct(data.worst_window.portfolio_cagr),
                  })}
                </span>
                <span className="tnum" data-backtest-metric="median-window">
                  {tr("Finestra tipica di {years} anni: {value} all'anno", {
                    years: String(data.window_years),
                    value: pct(data.median_window_cagr),
                  })}
                </span>
              </div>
            )}
            <p className="text-[12px] leading-relaxed text-muted" data-backtest-rule="1">
              {data?.rule ?? ""}
            </p>
            <p className="text-[12px] leading-relaxed text-muted" data-backtest-quote="1">
              {data?.quote ?? ""}
            </p>
            <div className="grid gap-1 break-words text-[11px] leading-relaxed text-muted" data-backtest-sources="1">
              <span className="text-[10px] uppercase tracking-wide">{tr("Provenienza dei dati")}</span>
              {(data?.sources ?? []).map((line, position) => (
                <span key={line} className="break-all" data-backtest-source={line}>
                  {line}
                  {data?.source_urls[position] ? ` — ${data.source_urls[position]}` : ""}
                </span>
              ))}
            </div>
            {data && data.missing.length > 0 && (
              <ul className="list-disc pl-5 text-[11px] leading-relaxed text-muted">
                {data.missing.map((line) => (
                  <li key={line} data-backtest-missing-line={line}>
                    {line}
                  </li>
                ))}
              </ul>
            )}
          </div>
        }
        notes={
          <p className="flex items-start gap-2 text-[12px] leading-relaxed text-ink-2" data-backtest-banner="1">
            <Icon name="alert" size={14} />
            <span>
              {tr(
                "Dati storici incorporati nel programma, non un download: la pagina non usa la rete. Non è una previsione.",
              )}
            </span>
          </p>
        }
      >
        <div className="grid gap-4">
          <div className="flex flex-wrap items-center gap-2 text-[12px] text-muted">
            <label className="flex items-center gap-2">
              <span>{tr("Quota azionaria")}</span>
              <span className="block w-[96px] shrink-0">
                <select
                  className="field h-8 text-[12px]"
                  value={String(share)}
                  onChange={(event) => onShare?.(Number(event.target.value))}
                  aria-label={tr("Quota azionaria del portafoglio")}
                  data-backtest-share-select={String(share)}
                >
                  {SHARES.map((option) => (
                    <option key={option} value={String(option * 100)}>
                      {option}%
                    </option>
                  ))}
                </select>
              </span>
            </label>
            <span>
              {tr("Quota azionaria sul S&P 500, il resto su Treasury a 10 anni, ribilanciato ogni anno.")}
            </span>
          </div>

          {error && (
            <p className="text-[12px] text-neg" role="alert" data-backtest-error={error}>
              {tr("Prova non disponibile: {message}")}{" "}
              {onRetry && (
                <button
                  type="button"
                  className="btn btn-ghost h-7 px-2 text-[11px]"
                  onClick={onRetry}
                  data-backtest-retry="1"
                >
                  {tr("Riprova")}
                </button>
              )}
            </p>
          )}
          {busy && !data && (
            <p className="py-8 text-center text-[13px] text-muted" data-backtest-loading="1">
              {tr("Lettura della storia…")}
            </p>
          )}

          {data && years.length > 0 && (
            <section aria-label={tr("Andamento del portafoglio")} className="grid min-w-0 gap-2">
              <h2 className="text-[14px] font-560">{tr("Andamento del portafoglio")}</h2>
              <figure className="grid gap-1" data-backtest-chart="1">
                <svg
                  viewBox="0 0 100 100"
                  preserveAspectRatio="none"
                  role="img"
                  aria-label={tr(
                    "Indice del portafoglio, dell'S&P 500 e dell'MSCI World dal {from} al {to}, con 100 all'inizio.",
                  )}
                  className="h-[220px] w-full"
                >
                  <line x1="0" y1="100" x2="100" y2="100" stroke="currentColor" strokeOpacity="0.2" strokeWidth="0.3" />
                  <polyline
                    fill="none"
                    stroke="currentColor"
                    strokeOpacity="0.25"
                    strokeWidth="1"
                    vectorEffect="non-scaling-stroke"
                    points={points(series.sp500, top)}
                  />
                  <polyline
                    fill="none"
                    stroke="currentColor"
                    strokeOpacity="0.4"
                    strokeWidth="1"
                    vectorEffect="non-scaling-stroke"
                    points={points(series.msci, top)}
                  />
                  <polyline
                    fill="none"
                    stroke="currentColor"
                    strokeOpacity="0.9"
                    strokeWidth="1.5"
                    vectorEffect="non-scaling-stroke"
                    points={points(index, top)}
                  />
                </svg>
                <figcaption className="text-[11px] text-muted">
                  {tr(
                    "La linea piena è il portafoglio: 100 all'inizio del {from}, {value} alla fine del {to}. Le due linee chiare sono l'S&P 500 e l'MSCI World, dallo stesso 100.",
                    { from: String(data.first_year), to: String(data.last_year), value: num(data.final_index) },
                  )}
                </figcaption>
              </figure>
            </section>
          )}

          {data && years.length > 0 && (
            <section aria-label={tr("Anno per anno")} className="grid min-w-0 gap-2">
              <h2 className="text-[14px] font-560">{tr("Anno per anno")}</h2>
              <div className="min-w-0 overflow-auto" role="region" aria-label={tr("Anno per anno")} tabIndex={0}>
                <table className="w-full border-collapse text-[12px]">
                  <caption className="sr-only">{tr("Anno per anno")}</caption>
                  <thead>
                    <tr className="text-left text-[10px] uppercase tracking-wide text-muted">
                      <th scope="col" className="py-2 pr-3 font-560">
                        {tr("Anno")}
                      </th>
                      <th scope="col" className="py-2 pr-3 text-right font-560">
                        {tr("Portafoglio")}
                      </th>
                      <th scope="col" className="py-2 pr-3 text-right font-560">
                        S&P 500
                      </th>
                      <th scope="col" className="py-2 pr-3 text-right font-560">
                        {tr("MSCI World")}
                      </th>
                      <th scope="col" className="py-2 pr-3 text-right font-560">
                        {tr("Indice")}
                      </th>
                      <th scope="col" className="py-2 pl-3 text-right font-560">
                        {tr("Calo")}
                      </th>
                    </tr>
                  </thead>
                  <tbody>
                    {years.map((year) => (
                      <tr
                        key={year.year}
                        data-backtest-year={year.year}
                        className={year.year === data.worst_year ? "text-ink-2" : undefined}
                      >
                        <th scope="row" className="tnum py-1.5 pr-3 text-left font-normal">
                          {year.year}
                        </th>
                        <td className="tnum py-1.5 pr-3 text-right">{pct(year.portfolio)}</td>
                        <td className="tnum py-1.5 pr-3 text-right">{pct(year.sp500)}</td>
                        <td className="tnum py-1.5 pr-3 text-right">{pct(year.msci_world)}</td>
                        <td className="tnum py-1.5 pr-3 text-right">{num(year.index)}</td>
                        <td className="tnum py-1.5 pl-3 text-right">{pct(year.drawdown)}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            </section>
          )}
        </div>
      </Rendiconto>
    </div>
  );
}

/** Pagina live: legge la prova dal motore con la quota scelta. */
export function Backtest({ privacy }: ScreenProps) {
  const asOf = todayIso();
  const [shareBp, setShareBp] = useState(6_000);
  const [data, setData] = useState<BacktestDto | null>(null);
  const [busy, setBusy] = useState(false);
  const [ready, setReady] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [attempt, setAttempt] = useState(0);
  void privacy;

  useEffect(() => {
    let cancelled = false;
    setBusy(true);
    runBacktest({ as_of: asOf, equity_share_bp: shareBp })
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
  }, [asOf, shareBp, attempt]);

  return (
    <BacktestView
      data={data}
      shareBp={shareBp}
      busy={busy}
      ready={ready}
      error={error}
      asOf={asOf}
      onShare={setShareBp}
      onRetry={() => setAttempt((value) => value + 1)}
    />
  );
}

/** Anteprima su fixture (storie Ladle, test SSR, matrice visiva). */
export function BacktestPreview({ data, privacy = false }: { data: BacktestDto; privacy?: boolean }) {
  void privacy;
  return (
    <BacktestView
      data={data}
      shareBp={data.equity_share_bp}
      asOf="10/12/2026"
      embedded={false}
      onShare={() => undefined}
    />
  );
}
