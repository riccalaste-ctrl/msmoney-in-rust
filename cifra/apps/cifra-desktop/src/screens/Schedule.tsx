import { useEffect, useState } from "react";

import type { ScreenProps } from "../App";
import type { ScheduleDto, ScheduleEntryDto } from "../bindings.specta";
import { Tavola } from "../components/EditorialTemplates";
import { Money } from "../components/Money";
import { schedule } from "../lib/backend";
import { formatDate, formatMonthYear, formatNumber } from "../lib/format";
import { it } from "../lib/i18n";

const WINDOW_MONTHS = 6;

function errorText(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

const kindLabels: Record<string, () => string> = {
  installment: () => it.schedule.kindInstallment,
  subscription: () => it.schedule.kindSubscription,
  tax: () => it.schedule.kindTax,
  other: () => it.schedule.kindOther,
};

function kindLabel(entry: ScheduleEntryDto): string {
  return kindLabels[entry.kind]?.() ?? entry.kind_label;
}

/**
 * Corpo del calendario: conteggi, totali per tipo, mesi con voci e stato
 * vuoto. Esposto alle storie per mostrare gli stati senza motore.
 */
export function ScheduleBody({ data, privacy }: { data: ScheduleDto | null; privacy: boolean }) {
  if (!data) return null;
  const months = data.months_detail;
  return (
    <div className="grid gap-5">
      <section aria-label={it.schedule.total} className="grid gap-2">
        <div className="flex flex-wrap items-baseline justify-between gap-2">
          <h2 className="text-[14px] font-560">{it.schedule.total}</h2>
          <span className="tnum text-[13px] font-560" data-schedule-total>
            <Money value={data.total} privacy={privacy} />
          </span>
        </div>
        <p className="text-[11px] text-muted" data-schedule-counts>
          {it.schedule.counts
            .replace("{overdue}", formatNumber(data.overdue))
            .replace("{due}", formatNumber(data.due))
            .replace("{future}", formatNumber(data.future))}{" "}
          ·{" "}
          {it.schedule.horizon.replace("{days}", formatNumber(data.horizon_days))}
        </p>
        {data.kind_totals.length > 0 && (
          <dl className="grid gap-1 text-[12px] sm:grid-cols-2" data-schedule-kinds>
            {data.kind_totals.map((total) => (
              <div
                key={total.kind}
                data-schedule-kind={total.kind}
                className="flex items-baseline gap-2 border-b border-line/60 py-1"
              >
                <dt className="text-muted">
                  {kindLabels[total.kind]?.() ?? total.kind_label} · {formatNumber(total.count)}
                </dt>
                <dd className="tnum">
                  <Money value={total.total} privacy={privacy} />
                </dd>
              </div>
            ))}
          </dl>
        )}
      </section>

      {data.entries.length === 0 && (
        <p className="text-[12px] text-muted" data-schedule-empty>
          {it.schedule.empty}
        </p>
      )}

      {months.map((month) => (
        <section
          key={month.month}
          aria-label={month.label}
          data-schedule-month={month.month}
          className="grid gap-2"
        >
          <div className="flex items-baseline justify-between gap-2 border-b border-line pb-1">
            <h2 className="text-[13px] font-560">{month.label}</h2>
            <span className="tnum text-[12px] text-muted" data-schedule-month-total>
              <Money value={month.total} privacy={privacy} />
            </span>
          </div>
          {month.entries.length === 0 ? (
            <p className="text-[11px] text-muted" data-schedule-month-empty>
              {it.schedule.monthEmpty}
            </p>
          ) : (
            <ul className="grid gap-1.5">
              {month.entries.map((entry) => (
                <li
                  key={entry.id}
                  data-schedule-entry={entry.id}
                  data-state={entry.state}
                  data-kind={entry.kind}
                  data-cadence={entry.cadence}
                  className="flex flex-wrap items-baseline gap-x-3 gap-y-1 border-b border-line/50 py-1 text-[12px]"
                >
                  <span className="tnum w-[80px] shrink-0 text-muted">{formatDate(entry.date)}</span>
                  <span className="min-w-0 flex-1 truncate font-560">{entry.name}</span>
                  {entry.category && (
                    <span className="text-[10px] text-muted">{entry.category}</span>
                  )}
                  <span className="text-[10px] text-muted">
                    {kindLabel(entry)} · {entry.cadence_label}
                    {entry.source === "detected" && ` · ${it.schedule.detected}`}
                  </span>
                  <span
                    className={`text-[10px] ${
                      entry.state === "overdue"
                        ? "text-neg"
                        : entry.state === "due"
                          ? "text-warn"
                          : "text-muted"
                    }`}
                  >
                    {entry.state === "overdue"
                      ? it.schedule.stateOverdue
                      : entry.state === "due"
                        ? it.schedule.stateDue
                        : it.schedule.stateFuture}
                  </span>
                  <span className="tnum w-[90px] shrink-0 text-right">
                    <Money value={entry.amount} privacy={privacy} />
                  </span>
                </li>
              ))}
            </ul>
          )}
        </section>
      ))}
    </div>
  );
}

/** Tavola completa con dati pronti: serve alle storie degli stati. */
export function SchedulePreview({
  data,
  privacy = false,
}: {
  data: ScheduleDto;
  privacy?: boolean;
}) {
  return (
    <Tavola
      embedded
      title={it.schedule.title}
      question={it.schedule.question}
      period={`${formatMonthYear(data.from)} – ${formatMonthYear(data.to)}`}
    >
      <ScheduleBody data={data} privacy={privacy} />
    </Tavola>
  );
}

/** FLU-5 — Scadenze e ricorrenze, template T1. */
export function Schedule({ period, privacy }: ScreenProps) {
  const [data, setData] = useState<ScheduleDto | null>(null);
  const [ready, setReady] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    void schedule({ from: period.end, months: WINDOW_MONTHS })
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
        setReady(true);
      });
    return () => {
      cancelled = true;
    };
  }, [period.end]);

  return (
    <Tavola
      embedded
      title={it.schedule.title}
      question={it.schedule.question}
      period={`${formatMonthYear(data?.from ?? period.end)} – ${formatMonthYear(data?.to ?? period.end)} · ${it.schedule.months.replace("{n}", formatNumber(WINDOW_MONTHS))}`}
    >
      <div
        data-schedule-ready={ready ? "1" : "0"}
        data-schedule-as-of={data?.as_of ?? period.end}
        data-schedule-from={data?.from ?? period.end}
        data-schedule-to={data?.to ?? period.end}
        data-schedule-months={WINDOW_MONTHS}
        className="max-h-[calc(100vh-290px)] overflow-auto pr-1"
        role="region"
        aria-label={it.schedule.title}
        tabIndex={0}
      >
        {error && (
          <p role="alert" className="mb-3 text-[12px] text-neg">
            {error}
          </p>
        )}
        <ScheduleBody data={data} privacy={privacy} />
        {!ready && !error && (
          <p className="mt-3 text-[11px] text-muted">{it.schedule.loading}</p>
        )}
      </div>
      <footer className="ed-status">
        <span className="text-[11px] text-muted">{it.schedule.statusNote}</span>
      </footer>
    </Tavola>
  );
}
