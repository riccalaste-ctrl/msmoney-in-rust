import { useEffect, useState } from "react";

import type { ScreenProps } from "../App";
import type { CashflowDto } from "../bindings.specta";
import { Tavola } from "../components/EditorialTemplates";
import { Money } from "../components/Money";
import { cashflow } from "../lib/backend";
import { formatDate, formatMonthYear, formatNumber } from "../lib/format";
import { it } from "../lib/i18n";

/** Mesi previsti: dodici, come chiede la voce. */
const HORIZON_MONTHS = 12;

function errorText(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

function monthKey(month: string): string {
  return month.slice(0, 7);
}

/**
 * Corpo della previsione: saldi di partenza e fine, soglia minima, mesi
 * critici con le cause e saldo mese per mese. Esposto alle storie.
 */
export function CashflowBody({
  data,
  privacy,
}: {
  data: CashflowDto | null;
  privacy: boolean;
}) {
  if (!data) return null;
  const empty = data.entries === 0;
  return (
    <div className="grid gap-3">
      <section aria-label={it.cashflow.summary}>
        <dl className="grid gap-x-6 gap-y-1 text-[11px] sm:grid-cols-2">
          <div data-cashflow-opening className="border-b border-line/60 pb-1">
            <dt className="text-muted">{it.cashflow.opening}</dt>
            <dd className="tnum mt-0.5 text-[15px] font-560">
              <Money value={data.opening} privacy={privacy} />
            </dd>
          </div>
          <div data-cashflow-closing className="border-b border-line/60 pb-1">
            <dt className="text-muted">{it.cashflow.closing}</dt>
            <dd className="tnum mt-0.5 text-[15px] font-560">
              <Money value={data.closing} privacy={privacy} />
            </dd>
          </div>
          <div data-cashflow-threshold className="border-b border-line/60 pb-1">
            <dt className="text-muted">{it.cashflow.threshold}</dt>
            <dd className="tnum mt-0.5">
              {data.threshold ? (
                <Money value={data.threshold} privacy={privacy} />
              ) : (
                <span className="text-muted">{it.cashflow.thresholdMissing}</span>
              )}
              {data.threshold && (
                <span className="block text-[10px] font-400 text-muted" data-cashflow-threshold-hint>
                  {it.cashflow.thresholdHint}
                </span>
              )}
            </dd>
          </div>
          <div data-cashflow-totals className="border-b border-line/60 pb-1">
            <dt className="text-muted">
              {it.cashflow.inflow} · {it.cashflow.outflow}
            </dt>
            <dd className="tnum mt-0.5">
              <Money value={data.inflow} privacy={privacy} /> ·{" "}
              <Money value={data.outflow} privacy={privacy} />
              <span className="block text-[10px] font-400 text-muted" data-cashflow-entries>
                {it.cashflow.entries.replace("{n}", formatNumber(data.entries))}
              </span>
            </dd>
          </div>
        </dl>
      </section>

      {empty ? (
        <p className="text-[12px] text-muted" data-cashflow-empty title={data.missing ?? ""}>
          {it.cashflow.empty}
        </p>
      ) : (
        <>
          <section aria-label={it.cashflow.critical}>
            <div className="flex flex-wrap items-baseline justify-between gap-x-3 gap-y-1">
              <h2 className="text-[14px] font-560">{it.cashflow.critical}</h2>
              <span className="text-[10px] text-muted">{it.cashflow.criticalHint}</span>
            </div>
            {data.critical.length === 0 ? (
              <p className="mt-1 text-[12px] text-muted" data-cashflow-no-critical>
                {data.threshold ? it.cashflow.noCritical : it.cashflow.thresholdMissing}
              </p>
            ) : (
              <ul className="mt-1 grid gap-1.5" data-cashflow-critical-list>
                {data.critical.map((crossing) => (
                  <li
                    key={crossing.month}
                    data-cashflow-critical={monthKey(crossing.month)}
                    className="border-b border-line/50 pb-1 text-[12px]"
                  >
                    <div className="flex flex-wrap items-baseline gap-x-3 gap-y-1">
                      <span className="font-560">{crossing.label}</span>
                      <span className="text-[10px] text-muted">{formatDate(crossing.date)}</span>
                      <span className="tnum ml-auto font-560">
                        <Money value={crossing.balance} privacy={privacy} />
                      </span>
                    </div>
                    <ul className="mt-0.5 grid gap-0.5 text-[10px]">
                      {crossing.causes.map((cause) => (
                        <li
                          key={`${cause.date}:${cause.name}`}
                          data-cashflow-cause
                          className="flex flex-wrap items-baseline gap-x-2"
                        >
                          <span className="text-muted">{formatDate(cause.date)}</span>
                          <span className="min-w-0 flex-1 truncate">{cause.name}</span>
                          <span className="tnum">
                            <Money value={cause.amount} privacy={privacy} />
                          </span>
                        </li>
                      ))}
                    </ul>
                  </li>
                ))}
              </ul>
            )}
          </section>

          <section aria-label={it.cashflow.monthsTitle}>
            <h2 className="text-[14px] font-560">{it.cashflow.monthsTitle}</h2>
            <table className="mt-1 w-full border-collapse text-[11px]" data-cashflow-table>
              <thead>
                <tr className="border-b border-line text-left text-[9px] uppercase tracking-wide text-muted">
                  <th scope="col" className="py-0.5 pr-2 font-560">
                    {it.cashflow.month}
                  </th>
                  <th scope="col" className="py-0.5 pl-2 text-right font-560">
                    {it.cashflow.inflow}
                  </th>
                  <th scope="col" className="py-0.5 pl-2 text-right font-560">
                    {it.cashflow.outflow}
                  </th>
                  <th scope="col" className="py-0.5 pl-2 text-right font-560">
                    {it.cashflow.balance}
                  </th>
                  <th scope="col" className="py-0.5 pl-2 text-right font-560">
                    {it.cashflow.low}
                  </th>
                </tr>
              </thead>
              <tbody>
                {data.months_detail.map((month) => (
                  <tr
                    key={month.month}
                    data-cashflow-month={monthKey(month.month)}
                    data-critical={month.critical ? "1" : "0"}
                    className={`border-b border-line/40 ${month.critical ? "text-neg" : ""}`}
                  >
                    <th scope="row" className="py-[3px] pr-2 text-left font-560">
                      {month.label}
                      {month.critical && (
                        <span className="ml-2 text-[9px] uppercase tracking-wide">
                          {it.cashflow.criticalBadge}
                        </span>
                      )}
                    </th>
                    <td className="tnum py-[3px] pl-2 text-right">
                      <Money value={month.inflow} privacy={privacy} />
                    </td>
                    <td className="tnum py-[3px] pl-2 text-right">
                      <Money value={month.outflow} privacy={privacy} />
                    </td>
                    <td className="tnum py-[3px] pl-2 text-right">
                      <Money value={month.balance} privacy={privacy} />
                    </td>
                    <td className="tnum py-[3px] pl-2 text-right text-muted">
                      <Money value={month.low} privacy={privacy} />
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </section>
        </>
      )}

      <p className="text-[10px] text-muted" data-cashflow-rule>
        {data.rule}
      </p>
    </div>
  );
}

/** Tavola completa con dati pronti: serve alle storie degli stati. */
export function CashflowPreview({
  data,
  privacy = false,
}: {
  data: CashflowDto;
  privacy?: boolean;
}) {
  const first = data.months_detail[0];
  const last = data.months_detail[data.months_detail.length - 1];
  return (
    <Tavola
      embedded
      title={it.cashflow.title}
      question={it.cashflow.question}
      period={
        first && last
          ? `${first.label} – ${last.label} · ${it.cashflow.months.replace(
              "{n}",
              formatNumber(data.months),
            )}`
          : it.cashflow.months.replace("{n}", formatNumber(data.months))
      }
    >
      <CashflowBody data={data} privacy={privacy} />
    </Tavola>
  );
}

/** FLU-8 — Previsione di cassa, template T1. */
export function Cashflow({ period, privacy }: ScreenProps) {
  const [data, setData] = useState<CashflowDto | null>(null);
  const [ready, setReady] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    void cashflow({
      from: period.start,
      to: period.end,
      months: HORIZON_MONTHS,
    })
      .then((next) => {
        if (cancelled) return;
        setData(next);
        setError(null);
      })
      .catch((cause: unknown) => {
        if (cancelled) return;
        setError(errorText(cause));
      })
      .finally(() => {
        if (cancelled) return;
        setReady(true);
      });
    return () => {
      cancelled = true;
    };
  }, [period.start, period.end]);

  const first = data?.months_detail[0];
  const last = data?.months_detail[data.months_detail.length - 1];

  return (
    <Tavola
      embedded
      title={it.cashflow.title}
      question={it.cashflow.question}
      period={
        first && last
          ? `${first.label} – ${last.label} · ${it.cashflow.months.replace(
              "{n}",
              formatNumber(HORIZON_MONTHS),
            )}`
          : `${formatMonthYear(period.end)} · ${it.cashflow.months.replace(
              "{n}",
              formatNumber(HORIZON_MONTHS),
            )}`
      }
    >
      <div
        data-cashflow-ready={ready ? "1" : "0"}
        data-cashflow-as-of={data?.as_of ?? period.end}
        data-cashflow-period-from={period.start}
        data-cashflow-from={data?.from ?? ""}
        data-cashflow-to={data?.to ?? ""}
        data-cashflow-months={data?.months ?? HORIZON_MONTHS}
        className="max-h-[calc(100vh-290px)] overflow-auto pr-1"
        role="region"
        aria-label={it.cashflow.title}
        tabIndex={0}
      >
        {error && (
          <p role="alert" className="mb-3 text-[12px] text-neg">
            {error}
          </p>
        )}
        <CashflowBody data={data} privacy={privacy} />
        {!ready && !error && (
          <p className="mt-3 text-[11px] text-muted">{it.cashflow.loading}</p>
        )}
      </div>
      <footer className="ed-status">
        <span className="text-[11px] text-muted">{it.cashflow.statusNote}</span>
      </footer>
    </Tavola>
  );
}
