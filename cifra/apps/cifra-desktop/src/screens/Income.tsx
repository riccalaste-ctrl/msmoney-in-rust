import { useEffect, useState } from "react";

import type { ScreenProps } from "../App";
import type { IncomeOverviewDto } from "../bindings.specta";
import { CategoryBars } from "../components/Charts";
import { Tavola } from "../components/EditorialTemplates";
import { Money } from "../components/Money";
import { incomeOverview } from "../lib/backend";
import { formatDate, formatMonthYear, formatNumber } from "../lib/format";
import { it } from "../lib/i18n";

/** Testo dell'errore, senza inventare messaggi che il motore non ha dato. */
function errorText(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

const WINDOWS = [3, 6, 12];

/**
 * FLU-2 — Entrate, template T1.
 *
 * Fonti, serie mensile, media, mesi attivi, ricorrenza e stagionalità vengono
 * da `income/overview`; l'interfaccia sceglie solo la finestra da chiedere.
 */
export function Income({ period, privacy }: ScreenProps) {
  const [months, setMonths] = useState(12);
  const [data, setData] = useState<IncomeOverviewDto | null>(null);
  const [busy, setBusy] = useState(false);
  const [ready, setReady] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    setBusy(true);
    void incomeOverview({ end: period.end, months })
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
  }, [period.end, months]);

  const sources = data?.sources ?? [];
  // Le barre usano gli importi del motore; nessun valore è ricalcolato qui.
  const monthRows = (data?.months_detail ?? []).map((month) => ({
    id: month.month,
    name: month.label,
    minor: month.total.minor,
    text: month.total.text,
    share: 0,
  }));

  return (
    <Tavola
      embedded
      title={it.income.title}
      question={it.income.question}
      period={`${formatMonthYear(period.start)} · ${formatNumber(sources.length)} ${it.income.sources.toLowerCase()}`}
    >
      <div
        data-income-ready={ready ? "1" : "0"}
        data-income-months={months}
        data-income-end={period.end}
        className="grid max-h-[calc(100vh-290px)] content-start gap-6 overflow-auto pr-1"
        role="region"
        aria-label={it.income.title}
        tabIndex={0}
      >
        <div className="flex flex-wrap items-center gap-2">
          <span className="text-[11px] text-muted">{it.income.window}</span>
          <div role="group" aria-label={it.income.window} className="flex gap-1">
            {WINDOWS.map((option) => (
              <button
                key={option}
                type="button"
                className="btn h-7 text-[11px]"
                aria-pressed={months === option}
                data-income-window={option}
                disabled={busy}
                onClick={() => setMonths(option)}
              >
                {it.income.windowHint.replace("{n}", formatNumber(option))}
              </button>
            ))}
          </div>
        </div>

        {error && (
          <p role="alert" className="text-[12px] text-neg">
            {error}
          </p>
        )}

        <section aria-label={it.income.sources} className="grid gap-2">
          <div>
            <h2 className="text-[14px] font-560">{it.income.sources}</h2>
            <p className="text-[11px] text-muted">{it.income.sourcesHint}</p>
          </div>
          <div className="overflow-auto rounded-[9px] border border-line">
            <table className="grid w-full" aria-label={it.income.sources}>
              <thead>
                <tr>
                  <th>{it.income.source}</th>
                  <th>{it.income.recurrence}</th>
                  <th className="text-right">{it.income.activeMonths}</th>
                  <th className="text-right">{it.income.average}</th>
                  <th className="text-right">{it.income.total}</th>
                  <th>{it.income.lastOn}</th>
                </tr>
              </thead>
              <tbody>
                {sources.map((source) => (
                  <tr
                    key={source.id}
                    data-income-source={source.id}
                    data-recurrence={source.recurrence}
                    data-active={source.active_months}
                  >
                    <td className="text-[12px] font-560">{source.name}</td>
                    <td className="text-[12px]">{source.recurrence_label}</td>
                    <td className="tnum text-right text-[12px]">
                      {formatNumber(source.active_months)} / {formatNumber(source.months)}
                    </td>
                    <td className="tnum text-right text-[12px]">
                      <Money value={source.average} privacy={privacy} />
                    </td>
                    <td className="tnum text-right text-[12px]">
                      <Money value={source.total} privacy={privacy} />
                    </td>
                    <td className="tnum text-[12px] text-muted">
                      {source.last_on ? formatDate(source.last_on) : "—"}
                    </td>
                  </tr>
                ))}
                {ready && sources.length === 0 && (
                  <tr>
                    <td colSpan={6} className="text-[12px] text-muted">
                      {it.income.empty}
                    </td>
                  </tr>
                )}
              </tbody>
            </table>
          </div>
        </section>

        {monthRows.length > 0 && (
          <section aria-label={it.income.seasonality} className="grid gap-2">
            <div>
              <h2 className="text-[14px] font-560">{it.income.seasonality}</h2>
              <p className="text-[11px] text-muted">{it.income.seasonalityHint}</p>
            </div>
            <CategoryBars
              rows={monthRows}
              privacy={privacy}
              currency={data?.total.currency ?? "EUR"}
            />
            <div className="flex flex-wrap gap-4 text-[11px] text-muted" data-income-season>
              {data?.best_month && (
                <span data-income-best={data.best_month.month}>
                  {it.income.bestMonth}: {data.best_month.label} ·{" "}
                  <Money value={data.best_month.total} privacy={privacy} />
                </span>
              )}
              {data?.worst_month && (
                <span data-income-worst={data.worst_month.month}>
                  {it.income.worstMonth}: {data.worst_month.label} ·{" "}
                  <Money value={data.worst_month.total} privacy={privacy} />
                </span>
              )}
            </div>
          </section>
        )}
      </div>
      <footer className="ed-status flex flex-wrap items-center justify-between gap-2">
        <span className="text-[11px] text-muted">
          {data?.gross_net_available ? it.income.statusNote : `${it.income.statusNote} ${it.income.grossNet}`}
        </span>
        <span className="tnum text-[11px] text-muted">
          {it.income.total}: {data ? <Money value={data.total} privacy={privacy} /> : "—"} ·{" "}
          {it.income.average}: {data ? <Money value={data.average} privacy={privacy} /> : "—"}
        </span>
      </footer>
    </Tavola>
  );
}
