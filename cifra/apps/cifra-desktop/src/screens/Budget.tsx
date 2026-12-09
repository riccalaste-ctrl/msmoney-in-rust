import { useEffect, useState } from "react";

import type { ScreenProps } from "../App";
import type { BudgetDto, BudgetRowDto } from "../bindings.specta";
import { Progress } from "../components/Charts";
import { Tavola } from "../components/EditorialTemplates";
import { Money, signed } from "../components/Money";
import { budget } from "../lib/backend";
import { formatMonthYear, formatNumber } from "../lib/format";
import { it } from "../lib/i18n";

export type BudgetWindow = "monthly" | "annual";

function errorText(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

function tone(row: BudgetRowDto): "brand" | "neg" | "warn" {
  return row.state === "over" ? "neg" : row.state === "warning" ? "warn" : "brand";
}

/**
 * Corpo della tavola budget: totali, avvisi, righe sottili e stato vuoto.
 * Esposto anche alle storie per mostrare gli stati senza motore.
 */
export function BudgetBody({
  data,
  privacy,
  activeWindow,
  onWindow,
}: {
  data: BudgetDto | null;
  privacy: boolean;
  activeWindow: BudgetWindow;
  onWindow: (next: BudgetWindow) => void;
}) {
  const rows = data?.rows ?? [];
  return (
    <div className="grid gap-5">
      <div className="flex flex-wrap items-center gap-2">
        <span className="text-[11px] text-muted">{it.budget.window}</span>
        <div role="group" aria-label={it.budget.window} className="flex gap-1">
          {(["monthly", "annual"] as const).map((option) => (
            <button
              key={option}
              type="button"
              className="btn h-7 text-[11px]"
              aria-pressed={activeWindow === option}
              data-budget-window-option={option}
              onClick={() => onWindow(option)}
            >
              {option === "monthly" ? it.budget.monthly : it.budget.annual}
            </button>
          ))}
        </div>
      </div>

      {data && (
        <section aria-label={it.budget.limit} className="grid gap-1 text-[12px] sm:grid-cols-2">
          {(
            [
              ["budget", it.budget.limit, data.budget_total],
              ["spent", it.budget.spent, data.spent_total],
              ["available", it.budget.available, data.available_total],
              ["remaining", it.budget.remaining, data.remaining_total],
              ["carry", it.budget.carry, data.carry_total],
            ] as const
          ).map(([key, label, value]) => (
            <div
              key={key}
              data-budget-total={key}
              className="flex items-baseline gap-2 border-b border-line/60 py-1"
            >
              <span className="text-muted">{label}</span>
              <span className="tnum">
                <Money value={value} privacy={privacy} />
              </span>
            </div>
          ))}
          <p className="text-[11px] text-muted sm:col-span-2" data-budget-counts>
            {it.budget.counts
              .replace("{within}", formatNumber(data.within))
              .replace("{warning}", formatNumber(data.warning))
              .replace("{over}", formatNumber(data.over))}{" "}
            · {it.budget.threshold}: {data.warning_at}
          </p>
        </section>
      )}

      {data && data.alerts.length > 0 && (
        <section aria-label={it.budget.alerts} className="grid gap-1">
          <p className="text-[13px] font-560">{it.budget.alerts}</p>
          <p className="text-[11px] text-muted">{it.budget.alertsHint}</p>
          <ul className="grid gap-1">
            {data.alerts.map((alert) => (
              <li
                key={alert.category_id}
                data-budget-alert={alert.category_id}
                data-alert-state={alert.state}
                className={`flex flex-wrap items-baseline justify-between gap-2 rounded-[7px] border border-line px-2 py-1 text-[12px] ${
                  alert.state === "over" ? "text-neg" : "text-warn"
                }`}
              >
                <span className="font-560">{alert.name}</span>
                <span className="flex items-baseline gap-2">
                  <span>{alert.state_label}</span>
                  <span className="tnum">
                    <Money value={alert.amount} privacy={privacy} />
                  </span>
                </span>
              </li>
            ))}
          </ul>
        </section>
      )}

      {rows.length > 0 && (
        <ul className="grid gap-4" aria-label={it.budget.title}>
          {rows.map((row) => (
            <li
              key={row.category_id}
              data-budget-row={row.category_id}
              data-state={row.state}
              data-carry={row.carry.minor}
              className="grid gap-1"
            >
              <div className="flex items-baseline justify-between gap-2 text-[12px]">
                <span className="flex min-w-0 items-baseline gap-1.5">
                  <span className="truncate font-560">{row.name}</span>
                  <span className="shrink-0 text-[10px] text-muted">{row.months_label}</span>
                  {row.carry_over && (
                    <span className="shrink-0 text-[10px] text-muted">{it.budget.carryOver}</span>
                  )}
                </span>
                <span className={`tnum shrink-0 ${row.state === "over" ? "text-neg" : "text-muted"}`}>
                  {row.usage}
                </span>
              </div>
              <Progress
                ratio={row.usage_ratio ?? 0}
                tone={tone(row)}
                label={`${it.budget.title} ${row.name}`}
              />
              <div className="flex flex-wrap items-baseline justify-between gap-2 text-[11px] text-muted">
                <span className="tnum">
                  <Money value={row.spent} privacy={privacy} /> /{" "}
                  <span className="sr-only">{it.budget.available} </span>
                  <Money value={row.available} privacy={privacy} />
                </span>
                <span
                  className={
                    row.state === "over"
                      ? "text-neg"
                      : row.state === "warning"
                        ? "text-warn"
                        : "text-muted"
                  }
                >
                  {row.state_label}
                </span>
              </div>
              <div className="flex flex-wrap items-baseline justify-between gap-2 text-[10px] text-muted">
                <span className="tnum">
                  {it.budget.limit} <Money value={row.budget} privacy={privacy} /> ·{" "}
                  {it.budget.remaining} <Money value={row.remaining} privacy={privacy} />
                </span>
                {row.carry.minor !== 0 && (
                  <span className="tnum" data-budget-carry>
                    {it.budget.carry} {signed(row.carry, privacy)}
                  </span>
                )}
              </div>
            </li>
          ))}
        </ul>
      )}

      {data && rows.length === 0 && (
        <p className="text-[12px] text-muted" data-budget-empty>
          {activeWindow === "monthly" ? it.budget.emptyMonthly : it.budget.emptyAnnual}
        </p>
      )}
    </div>
  );
}

/** Tavola completa con dati già pronti: serve alle storie degli stati. */
export function BudgetPreview({
  data,
  privacy = false,
  activeWindow = "monthly",
}: {
  data: BudgetDto;
  privacy?: boolean;
  activeWindow?: BudgetWindow;
}) {
  return (
    <Tavola embedded title={it.budget.title} question={it.budget.question} period={data.window_label}>
      <BudgetBody data={data} privacy={privacy} activeWindow={activeWindow} onWindow={() => {}} />
    </Tavola>
  );
}

/** FLU-4 — Budget, template T1. */
export function Budget({ period, privacy }: ScreenProps) {
  const [activeWindow, setWindow] = useState<BudgetWindow>("monthly");
  const [data, setData] = useState<BudgetDto | null>(null);
  const [ready, setReady] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    void budget({ start: period.start, end: period.end, window: activeWindow })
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
  }, [period.start, period.end, activeWindow]);

  return (
    <Tavola
      embedded
      title={it.budget.title}
      question={it.budget.question}
      period={`${formatMonthYear(period.start)} · ${data?.window_label ?? it.budget.monthly}`}
    >
      <div
        data-budget-ready={ready ? "1" : "0"}
        data-budget-window={activeWindow}
        data-budget-start={data?.start ?? period.start}
        data-budget-end={data?.end ?? period.end}
        className="max-h-[calc(100vh-290px)] overflow-auto pr-1"
        role="region"
        aria-label={it.budget.title}
        tabIndex={0}
      >
        {error && (
          <p role="alert" className="mb-3 text-[12px] text-neg">
            {error}
          </p>
        )}
        <BudgetBody
          data={data}
          privacy={privacy}
          activeWindow={activeWindow}
          onWindow={setWindow}
        />
        {!ready && !error && (
          <p className="mt-3 text-[11px] text-muted" data-budget-loading>
            {it.budget.loading}
          </p>
        )}
      </div>
      <footer className="ed-status">
        <span className="text-[11px] text-muted">{it.budget.statusNote}</span>
      </footer>
    </Tavola>
  );
}
