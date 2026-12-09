import { useEffect, useState } from "react";

import type { ScreenProps } from "../App";
import type { PerformanceReportDto } from "../bindings.specta";
import { Tavola } from "../components/EditorialTemplates";
import { Money } from "../components/Money";
import { performanceReport } from "../lib/backend";
import { formatDate, formatMonthYear, formatNumber, formatPercent } from "../lib/format";
import { it, tr } from "../lib/i18n";

function errorText(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

/** Percentuale dal valore grezzo del motore (frazione, non punti base). */
function percent(value: string | null | undefined, digits = 2): string {
  if (value === null || value === undefined) return "—";
  const number = Number(value);
  return Number.isFinite(number) ? formatPercent(number, undefined, digits) : "—";
}

/** Importo con segno esplicito per le componenti della variazione. */
function signed(minor: number): string {
  return minor > 0 ? "money-pos" : minor < 0 ? "money-neg" : "text-muted";
}

type Metric = {
  key: string;
  label: string;
  raw: string | null;
  amount?: { minor: number; currency: string; text: string };
};

function MetricRow({
  metric,
  privacy,
  value,
}: {
  metric: Metric;
  privacy: boolean;
  value?: string;
}) {
  return (
    <tr data-performance-metric={metric.key} data-performance-raw={metric.raw ?? ""}>
      <td className="text-[12px]">{metric.label}</td>
      <td className="tnum text-right text-[12px]">
        {value ?? (metric.amount ? <Money value={metric.amount} privacy={privacy} /> : percent(metric.raw))}
      </td>
    </tr>
  );
}

/**
 * INV-4 — Performance, template T1.
 *
 * TWR, XIRR, netto, reale, attribuzione, benchmark e mesi arrivano da
 * `POST /api/portfolio/performance`; l'interfaccia formatta soltanto.
 */
export function Performance({ period, privacy }: Pick<ScreenProps, "period" | "privacy">) {
  const [data, setData] = useState<PerformanceReportDto | null>(null);
  const [busy, setBusy] = useState(false);
  const [ready, setReady] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [attempt, setAttempt] = useState(0);

  useEffect(() => {
    let cancelled = false;
    setBusy(true);
    void performanceReport({ from: period.start, to: period.end })
      .then((next) => {
        if (cancelled) return;
        setData(next);
        setError(null);
      })
      .catch((cause: unknown) => {
        if (cancelled) return;
        setData(null);
        setError(errorText(cause));
      })
      .finally(() => {
        if (cancelled) return;
        setBusy(false);
        setReady(true);
      });
    return () => {
      cancelled = true;
    };
  }, [period.start, period.end, attempt]);

  return (
    <PerformanceView
      data={data}
      privacy={privacy}
      busy={busy}
      ready={ready}
      error={error}
      period={period}
      onRetry={() => setAttempt((value) => value + 1)}
    />
  );
}

function PerformanceView({
  data,
  privacy,
  busy,
  ready,
  error,
  period,
  onRetry,
}: {
  data: PerformanceReportDto | null;
  privacy: boolean;
  busy: boolean;
  ready: boolean;
  error: string | null;
  period: { start: string; end: string };
  onRetry: () => void;
}) {
  const attribution = data?.attribution;
  const twr = data?.twr ?? null;
  const metrics: Metric[] = [
    { key: "twr_annualized", label: it.performance.twrAnnualized, raw: data?.twr_annualized ?? null },
    { key: "xirr", label: it.performance.xirr, raw: data?.mwr ?? null },
    { key: "xirr_period", label: it.performance.xirrPeriod, raw: data?.mwr_period ?? null },
    { key: "net", label: it.performance.net, raw: data?.net_return ?? null },
    { key: "real", label: it.performance.real, raw: data?.real_return ?? null },
    { key: "inflation", label: it.performance.inflation, raw: data?.inflation ?? null },
    { key: "cost_impact", label: it.performance.costImpact, raw: data?.cost_impact ?? null },
  ];
  const amounts: Metric[] = data
    ? [
        { key: "start_value", label: it.performance.startValue, raw: null, amount: data.start_value },
        { key: "end_value", label: it.performance.endValue, raw: null, amount: data.end_value },
        { key: "net_flows", label: it.performance.netFlows, raw: null, amount: data.net_flows },
        { key: "income", label: it.performance.income, raw: null, amount: data.income },
        { key: "fees", label: it.performance.fees, raw: null, amount: data.fees },
      ]
    : [];
  const components = attribution
    ? [
        { key: "net_flows", label: it.performance.netFlows, amount: attribution.net_flows },
        { key: "price_effect", label: it.performance.priceEffect, amount: attribution.price_effect },
        { key: "income", label: it.performance.income, amount: attribution.income },
        { key: "fx_effect", label: it.performance.fxEffect, amount: attribution.fx_effect },
        { key: "costs", label: it.performance.costs, amount: attribution.costs },
        { key: "taxes", label: it.performance.taxes, amount: attribution.taxes },
      ]
    : [];

  return (
    <Tavola
      embedded
      title={it.performance.title}
      question={it.performance.question}
      period={
        data
          ? `${formatDate(data.from)} – ${formatDate(data.to)}`
          : formatMonthYear(period.start)
      }
      margin={
        <div
          role="region"
          tabIndex={0}
          className="grid max-h-[calc(100vh-290px)] content-start gap-2 overflow-auto pr-1"
          aria-label={it.performance.rule}
        >
          <h2>{it.performance.rule}</h2>
          <p>{data?.rule ?? it.performance.ruleHint}</p>
          {data && data.missing.length > 0 && (
            <>
              <h2>{it.performance.missing}</h2>
              <ul>
                {data.missing.map((line) => (
                  <li key={line}>{line}</li>
                ))}
              </ul>
            </>
          )}
        </div>
      }
    >
      <div
        data-performance-ready={ready ? "1" : "0"}
        data-performance-busy={busy ? "1" : "0"}
        data-performance-from={data?.from ?? period.start}
        data-performance-to={data?.to ?? period.end}
        className="grid max-h-[calc(100vh-290px)] content-start gap-5 overflow-auto pr-1"
        role="region"
        aria-label={it.performance.title}
        tabIndex={0}
      >
        {error && (
          <div role="alert" className="grid gap-2 text-[12px] text-neg">
            <span>{tr(it.performance.failed, { message: error })}</span>
            <button type="button" className="btn h-7 w-fit text-[11px]" onClick={onRetry}>
              {it.performance.retry}
            </button>
          </div>
        )}

        <section aria-label={it.performance.hero} className="grid gap-1 border-b border-line pb-4">
          <span className="text-[11px] text-muted">{it.performance.twr}</span>
          <span
            className="tnum font-serif text-[40px] font-medium leading-none"
            data-performance-twr={twr ?? ""}
            data-performance-twr-text={percent(twr)}
          >
            {percent(twr)}
          </span>
          <span className="text-[11px] text-muted">
            {twr === null ? it.performance.empty : it.performance.heroHint}
          </span>
        </section>

        <section aria-label={it.performance.figures} className="grid gap-2">
          <h2 className="text-[14px] font-560">{it.performance.figures}</h2>
          <div className="overflow-auto rounded-[9px] border border-line">
            <table className="grid w-full" aria-label={it.performance.figures}>
              <thead>
                <tr>
                  <th>{it.performance.metric}</th>
                  <th className="text-right">{it.performance.value}</th>
                </tr>
              </thead>
              <tbody>
                {[...metrics, ...amounts].map((metric) => (
                  <MetricRow key={metric.key} metric={metric} privacy={privacy} />
                ))}
                {!data && (
                  <tr>
                    <td colSpan={2} className="text-[12px] text-muted">
                      {busy ? it.performance.loading : "—"}
                    </td>
                  </tr>
                )}
              </tbody>
            </table>
          </div>
        </section>

        {data && attribution && (
          <section aria-label={it.performance.explain} className="grid gap-2">
            <div>
              <h2 className="text-[14px] font-560">{it.performance.explain}</h2>
              <p className="text-[11px] text-muted">{it.performance.identity}</p>
            </div>
            <div className="overflow-auto rounded-[9px] border border-line">
              <table className="grid w-full" aria-label={it.performance.explain}>
                <thead>
                  <tr>
                    <th>{it.performance.component}</th>
                    <th className="text-right">{it.performance.amount}</th>
                  </tr>
                </thead>
                <tbody>
                  {components.map((component) => (
                    <tr
                      key={component.key}
                      data-performance-attribution={component.key}
                      data-performance-amount={component.amount.minor}
                    >
                      <td className="text-[12px]">{component.label}</td>
                      <td className={`tnum text-right text-[12px] ${signed(component.amount.minor)}`}>
                        <Money value={component.amount} privacy={privacy} />
                      </td>
                    </tr>
                  ))}
                  <tr
                    className="border-t border-line"
                    data-performance-attribution="residual"
                    data-performance-amount={attribution.residual.minor}
                  >
                    <td className="text-[12px] font-560">{it.performance.residual}</td>
                    <td className="tnum text-right text-[12px]">
                      <Money value={attribution.residual} privacy={privacy} />
                    </td>
                  </tr>
                </tbody>
              </table>
            </div>
          </section>
        )}

        <section aria-label={it.performance.against} className="grid gap-2">
          <h2 className="text-[14px] font-560">{it.performance.against}</h2>
          {data?.benchmark ? (
            <div
              className="grid gap-1 text-[12px]"
              data-performance-benchmark={data.benchmark.name}
              data-performance-benchmark-return={data.benchmark.benchmark_return ?? ""}
              data-performance-difference={data.benchmark.difference ?? ""}
              data-performance-benchmark-partial={data.benchmark.partial ? "1" : "0"}
            >
              <span className="font-560">{data.benchmark.name}</span>
              <span className="tnum text-muted">
                {it.performance.benchmarkReturn}: {percent(data.benchmark.benchmark_return)} ·{" "}
                {it.performance.difference}: {percent(data.benchmark.difference)}
              </span>
              {data.benchmark.partial && (
                <span className="text-[11px] text-muted">{it.performance.partial}</span>
              )}
            </div>
          ) : (
            <p
              className="text-[12px] text-muted"
              data-performance-benchmark=""
              data-performance-benchmark-missing="1"
            >
              {data ? it.performance.noBenchmark : "—"}
            </p>
          )}
        </section>

        <section aria-label={it.performance.months} className="grid gap-2">
          <h2 className="text-[14px] font-560">{it.performance.months}</h2>
          <div className="overflow-auto rounded-[9px] border border-line">
            <table className="grid w-full" aria-label={it.performance.months}>
              <thead>
                <tr>
                  <th>{it.performance.month}</th>
                  <th className="text-right">{it.performance.monthTwr}</th>
                  <th className="text-right">{it.performance.benchmarkReturn}</th>
                  <th className="text-right">{it.performance.difference}</th>
                </tr>
              </thead>
              <tbody>
                {(data?.periods ?? []).map((month) => (
                  <tr
                    key={month.start}
                    data-performance-month={month.start}
                    data-performance-month-end={month.end}
                    data-performance-month-twr={month.twr ?? ""}
                    data-performance-month-benchmark={month.benchmark_return ?? ""}
                    data-performance-month-difference={month.difference ?? ""}
                  >
                    <td className="tnum text-[12px]">{formatMonthYear(month.start)}</td>
                    <td className="tnum text-right text-[12px]">{percent(month.twr)}</td>
                    <td className="tnum text-right text-[12px]">
                      {percent(month.benchmark_return)}
                    </td>
                    <td
                      className={`tnum text-right text-[12px] ${
                        month.difference === null ? "text-muted" : "text-muted"
                      }`}
                    >
                      {percent(month.difference)}
                    </td>
                  </tr>
                ))}
                {ready && (data?.periods.length ?? 0) === 0 && (
                  <tr>
                    <td colSpan={4} className="text-[12px] text-muted">
                      {it.performance.empty}
                    </td>
                  </tr>
                )}
              </tbody>
            </table>
          </div>
        </section>
      </div>
      <footer className="ed-status flex flex-wrap items-center justify-between gap-2">
        <span className="text-[11px] text-muted">{it.performance.statusNote}</span>
        <span className="tnum text-[11px] text-muted">
          {it.performance.twr}: {data ? percent(data.twr) : "—"} · {it.performance.xirr}:{" "}
          {data ? percent(data.mwr) : "—"} ·{" "}
          {data?.periods.length === 1
            ? it.performance.monthsOne
            : `${formatNumber(data?.periods.length ?? 0)} ${it.performance.monthsShort}`}
        </span>
      </footer>
    </Tavola>
  );
}

/** Anteprima per Ladle e per la matrice visuale: dati già calcolati. */
export function PerformancePreview({
  data,
  privacy = false,
}: {
  data: PerformanceReportDto;
  privacy?: boolean;
}) {
  return (
    <PerformanceView
      data={data}
      privacy={privacy}
      busy={false}
      ready
      error={null}
      period={{ start: data.from, end: data.to }}
      onRetry={() => undefined}
    />
  );
}
