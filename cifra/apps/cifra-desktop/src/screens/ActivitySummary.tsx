import { useEffect, useState } from "react";

import type { ScreenProps } from "../App";
import type {
  ActivityCategoryTotalDto,
  ActivityInvoiceLineDto,
  ActivityMonthDto,
  ActivitySummaryDto,
  ActivityUpcomingEntryDto,
} from "../bindings.specta";
import { Scheda } from "../components/EditorialTemplates";
import { Money, signed } from "../components/Money";
import { runActivitySummary } from "../lib/backend";
import { formatDate } from "../lib/format";
import { it } from "../lib/i18n";

function errorText(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

/** Percentuale del DTO («64.06», «-0.59») in forma italiana («64,06 %»); assente → «—». */
function pctIt(value: string | null): string {
  return value === null ? "—" : `${value.replace(".", ",")} %`;
}

/** Variazione percentuale con segno («+10,34 %», «-40,00 %»); assente → «—». */
function deltaPctIt(value: string | null): string {
  if (value === null) return "—";
  const sign = value.startsWith("-") ? "" : "+";
  return `${sign}${value.replace(".", ",")} %`;
}

function CategoryTable({
  rows,
  kind,
  privacy,
}: {
  rows: ActivityCategoryTotalDto[];
  kind: "revenue" | "costs";
  privacy: boolean;
}) {
  if (rows.length === 0) return null;
  return (
    <div className="overflow-x-auto">
      <table className="w-full text-[12px]" data-activity-category-table={kind}>
        <caption className="sr-only">
          {kind === "revenue" ? it.activitySummary.revenueByCategory : it.activitySummary.costsByCategory}
        </caption>
        <thead>
          <tr className="border-b border-line text-left text-muted">
            <th scope="col" className="py-1 pr-2 font-normal">
              {it.activitySummary.category}
            </th>
            <th scope="col" className="py-1 pr-2 text-right font-normal">
              {it.activitySummary.amount}
            </th>
            <th scope="col" className="py-1 text-right font-normal">
              {it.activitySummary.share}
            </th>
          </tr>
        </thead>
        <tbody>
          {rows.map((row) => (
            <tr
              key={row.name}
              className="border-b border-line/60 last:border-b-0"
              data-activity-category={row.name}
              data-activity-category-kind={kind}
              data-activity-category-minor={row.total.minor}
              data-activity-category-share={row.share ?? ""}
            >
              <th scope="row" className="py-1 pr-2 text-left font-normal">
                {row.name}
              </th>
              <td className="tnum py-1 pr-2 text-right">
                <Money value={row.total} privacy={privacy} />
              </td>
              <td className="tnum py-1 text-right">{pctIt(row.share)}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

function InvoicesTable({
  lines,
  privacy,
}: {
  lines: ActivityInvoiceLineDto[];
  privacy: boolean;
}) {
  if (lines.length === 0) {
    return <p className="text-[12px] text-muted">{it.activitySummary.noInvoices}</p>;
  }
  return (
    <div className="overflow-x-auto">
      <table className="w-full text-[12px]" data-activity-invoices-table="1">
        <caption className="sr-only">{it.activitySummary.openInvoices}</caption>
        <thead>
          <tr className="border-b border-line text-left text-muted">
            <th scope="col" className="py-1 pr-2 font-normal">
              {it.activitySummary.invoiceNumber}
            </th>
            <th scope="col" className="py-1 pr-2 font-normal">
              {it.activitySummary.customer}
            </th>
            <th scope="col" className="py-1 pr-2 font-normal">
              {it.activitySummary.dueOn}
            </th>
            <th scope="col" className="py-1 pr-2 text-right font-normal">
              {it.activitySummary.amount}
            </th>
            <th scope="col" className="py-1 font-normal">
              {it.activitySummary.status}
            </th>
          </tr>
        </thead>
        <tbody>
          {lines.map((line) => (
            <tr
              key={line.number}
              className="border-b border-line/60 last:border-b-0"
              data-activity-invoice={line.number}
              data-activity-invoice-number={line.number}
              data-activity-invoice-due-on={line.due_on}
              data-activity-invoice-minor={line.amount.minor}
              data-activity-invoice-status={line.overdue ? "overdue" : "open"}
              data-activity-invoice-days-overdue={line.days_overdue}
            >
              <th scope="row" className="tnum whitespace-nowrap py-1 pr-2 text-left font-normal">
                {line.number}
              </th>
              <td className="py-1 pr-2">{line.customer}</td>
              <td className="tnum whitespace-nowrap py-1 pr-2">{formatDate(line.due_on)}</td>
              <td className="tnum py-1 pr-2 text-right">
                <Money value={line.amount} privacy={privacy} />
              </td>
              <td className="py-1">
                {line.overdue
                  ? it.activitySummary.statusOverdue.replace("{days}", String(line.days_overdue))
                  : it.activitySummary.statusOpen}
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

function UpcomingTable({
  entries,
  privacy,
}: {
  entries: ActivityUpcomingEntryDto[];
  privacy: boolean;
}) {
  if (entries.length === 0) {
    return <p className="text-[12px] text-muted">{it.activitySummary.noUpcoming}</p>;
  }
  return (
    <div className="overflow-x-auto">
      <table className="w-full text-[12px]" data-activity-upcoming-table="1">
        <caption className="sr-only">{it.activitySummary.upcoming}</caption>
        <thead>
          <tr className="border-b border-line text-left text-muted">
            <th scope="col" className="py-1 pr-2 font-normal">
              {it.activitySummary.dueOn}
            </th>
            <th scope="col" className="py-1 pr-2 font-normal">
              {it.activitySummary.category}
            </th>
            <th scope="col" className="py-1 pr-2 font-normal">
              {it.activitySummary.status}
            </th>
            <th scope="col" className="py-1 text-right font-normal">
              {it.activitySummary.amount}
            </th>
          </tr>
        </thead>
        <tbody>
          {entries.map((entry, index) => (
            <tr
              key={`${entry.date}-${entry.name}-${index}`}
              className="border-b border-line/60 last:border-b-0"
              data-activity-upcoming={entry.name}
              data-activity-upcoming-date={entry.date}
              data-activity-upcoming-minor={entry.amount.minor}
              data-activity-upcoming-source={entry.source}
            >
              <th scope="row" className="tnum whitespace-nowrap py-1 pr-2 text-left font-normal">
                {formatDate(entry.date)}
              </th>
              <td className="py-1 pr-2">{entry.name}</td>
              <td className="py-1 pr-2">
                {entry.source === "fattura"
                  ? it.activitySummary.sourceInvoice
                  : it.activitySummary.sourceScheduled}
              </td>
              <td className="tnum py-1 text-right">
                <span
                  className={entry.amount.minor > 0 ? "text-pos" : entry.amount.minor < 0 ? "text-neg" : ""}
                >
                  {signed(entry.amount, privacy)}
                </span>
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

function TrendTable({
  months,
  privacy,
}: {
  months: ActivityMonthDto[];
  privacy: boolean;
}) {
  return (
    <div className="overflow-x-auto">
      <table className="w-full text-[12px]" data-activity-trend-table="1">
        <caption className="sr-only">{it.activitySummary.trend}</caption>
        <thead>
          <tr className="border-b border-line text-left text-muted">
            <th scope="col" className="py-1 pr-2 font-normal">
              {it.activitySummary.month}
            </th>
            <th scope="col" className="py-1 pr-2 text-right font-normal">
              {it.activitySummary.revenue}
            </th>
            <th scope="col" className="py-1 pr-2 text-right font-normal">
              {it.activitySummary.costs}
            </th>
            <th scope="col" className="py-1 text-right font-normal">
              {it.activitySummary.margin}
            </th>
          </tr>
        </thead>
        <tbody>
          {months.map((month) => (
            <tr
              key={month.label}
              className="border-b border-line/60 last:border-b-0"
              data-activity-month={month.label}
              data-activity-month-revenue-minor={month.revenue.minor}
              data-activity-month-costs-minor={month.costs.minor}
              data-activity-month-margin-minor={month.margin.minor}
            >
              <th scope="row" className="py-1 pr-2 text-left font-normal">
                {month.label}
              </th>
              <td className="tnum py-1 pr-2 text-right">
                <Money value={month.revenue} privacy={privacy} />
              </td>
              <td className="tnum py-1 pr-2 text-right">
                <Money value={month.costs} privacy={privacy} />
              </td>
              <td className="tnum py-1 text-right">
                <span
                  className={month.margin.minor > 0 ? "text-pos" : month.margin.minor < 0 ? "text-neg" : ""}
                >
                  {signed(month.margin, privacy)}
                </span>
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

function ActivitySummaryView({
  data,
  privacy,
  busy,
  ready,
  error,
  asOf,
  onRetry,
}: {
  data: ActivitySummaryDto | null;
  privacy: boolean;
  busy: boolean;
  ready: boolean;
  error: string | null;
  asOf: string;
  onRetry: () => void;
}) {
  const figure =
    data && !data.empty ? (
      <Money value={data.totals.margin} privacy={privacy} tone="signed" />
    ) : (
      "—"
    );
  return (
    <div
      data-activity-ready={ready ? "1" : "0"}
      data-activity-busy={busy ? "1" : "0"}
      data-activity-as-of={data?.as_of ?? asOf}
      data-activity-empty={data?.empty ? "1" : "0"}
      data-activity-revenue-minor={data ? String(data.totals.revenue.minor) : ""}
      data-activity-costs-minor={data ? String(data.totals.costs.minor) : ""}
      data-activity-margin-minor={data ? String(data.totals.margin.minor) : ""}
      data-activity-margin-pct={data?.totals.margin_pct ?? ""}
      data-activity-period={data ? `${data.from} – ${data.to}` : ""}
      data-activity-previous-period={data ? `${data.previous_from} – ${data.previous_to}` : ""}
    >
      <Scheda
        embedded
        title={it.activitySummary.title}
        question={it.activitySummary.question}
        period={formatDate(data?.as_of ?? asOf)}
        figure={figure}
        tabs={[
          {
            label: it.activitySummary.tab,
            content: data ? (
              <div className="grid gap-5">
                {error && (
                  <div role="alert" className="grid gap-2 text-[12px] text-neg">
                    <span>{it.activitySummary.failed.replace("{message}", error)}</span>
                    <button
                      type="button"
                      className="btn h-7 w-fit text-[11px]"
                      onClick={onRetry}
                      data-activity-retry
                    >
                      {it.activitySummary.retry}
                    </button>
                  </div>
                )}
                {data.empty && (
                  <p className="text-[12px] text-muted" data-activity-empty-note="1">
                    {it.activitySummary.empty}
                  </p>
                )}
                {data.totals.margin.minor < 0 && (
                  <p className="text-[12px] text-neg" data-activity-loss="1">
                    {it.activitySummary.loss}
                  </p>
                )}
                <section aria-label={it.activitySummary.revenue} className="grid gap-3">
                  <h2 className="text-[14px] font-560">
                    {it.activitySummary.revenue} · {it.activitySummary.costs} ·{" "}
                    {it.activitySummary.margin}
                  </h2>
                  <dl className="grid grid-cols-2 gap-x-6 gap-y-3 text-[12px] md:grid-cols-3">
                    <div>
                      <dt className="label">{it.activitySummary.revenue}</dt>
                      <dd className="tnum mt-0.5">
                        <Money value={data.totals.revenue} privacy={privacy} />
                      </dd>
                      <dd className="tnum mt-0.5 text-muted">
                        {signed(data.revenue_delta.delta, privacy)} ·{" "}
                        {deltaPctIt(data.revenue_delta.delta_pct)}
                      </dd>
                    </div>
                    <div>
                      <dt className="label">{it.activitySummary.costs}</dt>
                      <dd className="tnum mt-0.5">
                        <Money value={data.totals.costs} privacy={privacy} />
                      </dd>
                      <dd className="tnum mt-0.5 text-muted">
                        {signed(data.costs_delta.delta, privacy)} ·{" "}
                        {deltaPctIt(data.costs_delta.delta_pct)}
                      </dd>
                    </div>
                    <div>
                      <dt className="label">{it.activitySummary.margin}</dt>
                      <dd className="tnum mt-0.5">
                        <Money value={data.totals.margin} privacy={privacy} tone="signed" />
                      </dd>
                      <dd className="tnum mt-0.5 text-muted">
                        {signed(data.margin_delta.delta, privacy)} ·{" "}
                        {deltaPctIt(data.margin_delta.delta_pct)}
                      </dd>
                    </div>
                    <div>
                      <dt className="label">{it.activitySummary.marginPct}</dt>
                      <dd className="tnum mt-0.5">{pctIt(data.totals.margin_pct)}</dd>
                    </div>
                    <div>
                      <dt className="label">{it.activitySummary.previous}</dt>
                      <dd className="tnum mt-0.5">
                        <Money value={data.previous.margin} privacy={privacy} tone="signed" />
                      </dd>
                      <dd className="tnum mt-0.5 text-muted">
                        {pctIt(data.previous.margin_pct)}
                      </dd>
                    </div>
                    <div>
                      <dt className="label">{it.activitySummary.deltaPp}</dt>
                      <dd className="tnum mt-0.5">{deltaPctIt(data.margin_delta_pp)}</dd>
                    </div>
                  </dl>
                  <CategoryTable rows={data.revenue_by_category} kind="revenue" privacy={privacy} />
                  <CategoryTable rows={data.costs_by_category} kind="costs" privacy={privacy} />
                </section>
                <section
                  aria-label={it.activitySummary.receivables}
                  className="grid gap-3 border-t border-line pt-4"
                >
                  <h2 className="text-[14px] font-560">{it.activitySummary.receivables}</h2>
                  <dl className="grid grid-cols-2 gap-x-6 gap-y-3 text-[12px] md:grid-cols-3">
                    <div>
                      <dt className="label">{it.activitySummary.outstanding}</dt>
                      <dd className="tnum mt-0.5">
                        <Money value={data.receivables.outstanding} privacy={privacy} />
                      </dd>
                    </div>
                    <div>
                      <dt className="label">{it.activitySummary.overdue}</dt>
                      <dd className="tnum mt-0.5">
                        <Money value={data.receivables.overdue} privacy={privacy} />
                      </dd>
                    </div>
                    <div>
                      <dt className="label">{it.activitySummary.paidInPeriod}</dt>
                      <dd className="tnum mt-0.5">
                        <Money value={data.receivables.paid_in_period} privacy={privacy} />
                      </dd>
                      <dd className="mt-0.5 text-[11px] text-muted">
                        {it.activitySummary.paidInPeriodNote}
                      </dd>
                    </div>
                  </dl>
                  <InvoicesTable lines={data.receivables.lines} privacy={privacy} />
                </section>
                <section
                  aria-label={it.activitySummary.upcoming}
                  className="grid gap-3 border-t border-line pt-4"
                >
                  <h2 className="text-[14px] font-560">{it.activitySummary.upcoming}</h2>
                  <dl className="grid grid-cols-2 gap-x-6 gap-y-3 text-[12px] md:grid-cols-3">
                    <div>
                      <dt className="label">{it.activitySummary.expectedIn}</dt>
                      <dd className="tnum mt-0.5">
                        <Money value={data.upcoming.expected_in} privacy={privacy} />
                      </dd>
                    </div>
                    <div>
                      <dt className="label">{it.activitySummary.expectedOut}</dt>
                      <dd className="tnum mt-0.5">
                        <Money value={data.upcoming.expected_out} privacy={privacy} />
                      </dd>
                    </div>
                    <div>
                      <dt className="label">{it.activitySummary.expectedBalance}</dt>
                      <dd className="tnum mt-0.5">
                        <Money value={data.upcoming.balance} privacy={privacy} tone="signed" />
                      </dd>
                    </div>
                  </dl>
                  <UpcomingTable entries={data.upcoming.entries} privacy={privacy} />
                  {data.upcoming.beyond_count > 0 && (
                    <p className="text-[12px] text-muted" data-activity-beyond={data.upcoming.beyond_count}>
                      {it.activitySummary.beyond.replace(
                        "{count}",
                        String(data.upcoming.beyond_count),
                      )}
                    </p>
                  )}
                </section>
                <section
                  aria-label={it.activitySummary.trend}
                  className="grid gap-3 border-t border-line pt-4"
                >
                  <h2 className="text-[14px] font-560">{it.activitySummary.trend}</h2>
                  <TrendTable months={data.trend} privacy={privacy} />
                  <dl className="grid grid-cols-2 gap-x-6 gap-y-3 text-[12px] md:grid-cols-3">
                    <div>
                      <dt className="label">{it.activitySummary.revenue}</dt>
                      <dd className="tnum mt-0.5">
                        <Money value={data.trend_totals.revenue} privacy={privacy} />
                      </dd>
                    </div>
                    <div>
                      <dt className="label">{it.activitySummary.costs}</dt>
                      <dd className="tnum mt-0.5">
                        <Money value={data.trend_totals.costs} privacy={privacy} />
                      </dd>
                    </div>
                    <div>
                      <dt className="label">{it.activitySummary.trendTotals}</dt>
                      <dd className="tnum mt-0.5">
                        <Money value={data.trend_totals.margin} privacy={privacy} tone="signed" />
                      </dd>
                    </div>
                    <div>
                      <dt className="label">{it.activitySummary.averageMonthlyMargin}</dt>
                      <dd className="tnum mt-0.5">
                        <Money value={data.average_monthly_margin} privacy={privacy} tone="signed" />
                      </dd>
                    </div>
                  </dl>
                </section>
              </div>
            ) : error ? (
              <div role="alert" className="grid gap-2 py-6 text-[12px] text-neg">
                <span>{it.activitySummary.failed.replace("{message}", error)}</span>
                <button
                  type="button"
                  className="btn h-7 w-fit text-[11px]"
                  onClick={onRetry}
                  data-activity-retry
                >
                  {it.activitySummary.retry}
                </button>
              </div>
            ) : (
              <p className="py-6 text-[12px] text-muted" data-activity-loading="1">
                {it.activitySummary.loading}
              </p>
            ),
          },
        ]}
        margin={
          <div
            role="region"
            tabIndex={0}
            className="grid max-h-[calc(100vh-290px)] content-start gap-3 overflow-auto pr-1"
            aria-label={it.activitySummary.rule}
          >
            <div>
              <h2 className="label">{it.activitySummary.label}</h2>
              <p className="mt-1 text-[11px] leading-relaxed text-muted" data-activity-banner>
                {it.activitySummary.banner}
              </p>
            </div>
            <div>
              <h2 className="label">{it.activitySummary.period}</h2>
              <p
                className="tnum mt-1 text-[11px] leading-relaxed text-muted"
                data-activity-period-label
              >
                {formatDate(data?.from ?? "")} – {formatDate(data?.to ?? "")}
              </p>
              <p className="tnum mt-1 text-[11px] leading-relaxed text-muted">
                {it.activitySummary.previous}: {formatDate(data?.previous_from ?? "")} –{" "}
                {formatDate(data?.previous_to ?? "")}
              </p>
            </div>
            <div>
              <h2 className="label">{it.activitySummary.categories}</h2>
              {data && data.activity_categories.length > 0 ? (
                <ul
                  className="mt-1 list-disc pl-4 text-[11px] leading-relaxed text-muted"
                  data-activity-categories
                >
                  {data.activity_categories.map((category) => (
                    <li key={category}>{category}</li>
                  ))}
                </ul>
              ) : (
                <p className="mt-1 text-[11px] leading-relaxed text-muted" data-activity-no-categories>
                  {it.activitySummary.noCategories}
                </p>
              )}
            </div>
            <div>
              <h2 className="label">{it.activitySummary.rule}</h2>
              <p className="mt-1 text-[11px] leading-relaxed text-muted" data-activity-rule>
                {data?.rule ?? "—"}
              </p>
            </div>
            {data && data.missing.length > 0 && (
              <div data-activity-missing>
                <h2 className="label">{it.activitySummary.missing}</h2>
                <ul className="mt-1 list-disc pl-4 text-[11px] leading-relaxed text-muted">
                  {data.missing.map((line) => (
                    <li key={line}>{line}</li>
                  ))}
                </ul>
              </div>
            )}
          </div>
        }
      />
    </div>
  );
}

/**
 * ATT-1 — Riepilogo dell'attività, template T1.
 *
 * Lettura aggregata in sola lettura (motore Rust, `POST /api/activity/summary`);
 * l'interfaccia formatta soltanto. Il periodo viene dal selettore globale
 * (GLO-2), `as_of` è la fine del periodo. Banner fisso SITEMAP §3.8: non è
 * uno strumento di fatturazione elettronica né di conservazione a norma.
 */
export function ActivitySummary({ period, privacy }: Pick<ScreenProps, "period" | "privacy">) {
  const [data, setData] = useState<ActivitySummaryDto | null>(null);
  const [busy, setBusy] = useState(false);
  const [ready, setReady] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [attempt, setAttempt] = useState(0);

  useEffect(() => {
    let cancelled = false;
    setBusy(true);
    void runActivitySummary({
      from: period.start,
      to: period.end,
      as_of: period.end,
    })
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
    <ActivitySummaryView
      data={data}
      privacy={privacy}
      busy={busy}
      ready={ready}
      error={error}
      asOf={period.end}
      onRetry={() => setAttempt((value) => value + 1)}
    />
  );
}

/** Anteprima per Ladle e per la matrice visuale: dati già calcolati. */
export function ActivitySummaryPreview({
  data,
  privacy = false,
  error = null,
}: {
  data: ActivitySummaryDto;
  privacy?: boolean;
  /** Solo per i test statici: mostra lo stato d'errore con Riprova. */
  error?: string | null;
}) {
  return (
    <ActivitySummaryView
      data={data}
      privacy={privacy}
      busy={false}
      ready
      error={error}
      asOf={data.as_of}
      onRetry={() => undefined}
    />
  );
}
