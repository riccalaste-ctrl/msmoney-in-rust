import { useEffect, useState } from "react";

import type { ScreenProps } from "../App";
import type { SavingsDto, SavingsPointDto } from "../bindings.specta";
import { Tavola } from "../components/EditorialTemplates";
import { Money } from "../components/Money";
import { savings } from "../lib/backend";
import { formatDate, formatNumber } from "../lib/format";
import { it } from "../lib/i18n";

/** Periodi della tendenza chiesti al motore: dodici mesi. */
const TREND_PERIODS = 12;

function errorText(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

function isFlat(point: SavingsPointDto): boolean {
  return point.income.minor === 0 && point.expenses.minor === 0;
}

/**
 * Corpo del risparmio: tasso, riserva in mesi, tendenza e stato vuoto.
 * Esposto alle storie per mostrare gli stati senza motore.
 */
export function SavingsBody({
  data,
  privacy,
}: {
  data: SavingsDto | null;
  privacy: boolean;
}) {
  if (!data) return null;
  const empty = data.trend.every(isFlat);
  // Il periodo scelto in cima, poi i più vecchi: la serie resta leggibile
  // anche quando la regione scorre.
  const ordered = [...data.trend].reverse();
  return (
    <div className="grid gap-5">
      <div className="grid gap-4 sm:grid-cols-2">
        <section
          aria-label={it.savings.rate}
          data-savings-rate-section
          className="grid gap-1 border-b border-line/60 pb-2"
        >
          <h2 className="text-[13px] font-560">{it.savings.rate}</h2>
          <p
            className="tnum font-serif text-[30px] leading-none"
            data-savings-rate={data.rate_text ?? ""}
          >
            {data.rate_text ?? "—"}
          </p>
          <p className="text-[11px] text-muted" data-savings-rate-note>
            {data.rate_text
              ? it.savings.rateOf
                  .replace("{saved}", data.saved.text)
                  .replace("{income}", data.income.text)
              : it.savings.rateMissing}
          </p>
          <dl className="mt-1 grid grid-cols-2 gap-x-4 text-[12px]">
            <div data-savings-income className="flex items-baseline justify-between gap-2">
              <dt className="text-muted">{it.savings.income}</dt>
              <dd className="tnum">
                <Money value={data.income} privacy={privacy} />
              </dd>
            </div>
            <div data-savings-expenses className="flex items-baseline justify-between gap-2">
              <dt className="text-muted">{it.savings.expenses}</dt>
              <dd className="tnum">
                <Money value={data.expenses} privacy={privacy} />
              </dd>
            </div>
          </dl>
        </section>

        <section
          aria-label={it.savings.reserve}
          data-savings-reserve-section
          className="grid gap-1 border-b border-line/60 pb-2"
        >
          <h2 className="text-[13px] font-560">{it.savings.reserve}</h2>
          <p
            className="tnum font-serif text-[30px] leading-none"
            data-savings-emergency={
              data.emergency_months === null
                ? ""
                : String(data.emergency_months)
            }
          >
            {data.emergency_text ?? "—"}
          </p>
          <p className="text-[11px] text-muted">
            {data.emergency_text ? it.savings.monthsUnit : it.savings.monthsMissing}
          </p>
          <dl className="mt-1 grid grid-cols-2 gap-x-4 text-[12px]">
            <div data-savings-reserve className="flex items-baseline justify-between gap-2">
              <dt className="text-muted">{it.savings.reserveHint}</dt>
              <dd className="tnum">
                <Money value={data.reserve} privacy={privacy} />
              </dd>
            </div>
            <div data-savings-monthly className="flex items-baseline justify-between gap-2">
              <dt className="text-muted">{it.savings.monthly}</dt>
              <dd className="tnum">
                <Money value={data.monthly_expenses} privacy={privacy} />
              </dd>
            </div>
          </dl>
        </section>
      </div>

      <section aria-label={it.savings.trend} className="grid gap-2">
        <div className="flex flex-wrap items-baseline justify-between gap-2">
          <h2 className="text-[14px] font-560">{it.savings.trend}</h2>
          <span className="text-[11px] text-muted" data-savings-periods>
            {it.savings.trendHint.replace("{n}", formatNumber(data.months))}
          </span>
        </div>
        {empty ? (
          <p className="text-[12px] text-muted" data-savings-empty>
            {it.savings.empty}
          </p>
        ) : (
          <table className="w-full border-collapse text-[12px]" data-savings-trend>
            <thead>
              <tr className="border-b border-line text-left text-[10px] uppercase tracking-wide text-muted">
                <th scope="col" className="py-1 pr-2 font-560">
                  {it.savings.period}
                </th>
                <th scope="col" className="py-1 pl-2 text-right font-560">
                  {it.savings.income}
                </th>
                <th scope="col" className="py-1 pl-2 text-right font-560">
                  {it.savings.expenses}
                </th>
                <th scope="col" className="py-1 pl-2 text-right font-560">
                  {it.savings.saved}
                </th>
                <th scope="col" className="py-1 pl-2 text-right font-560">
                  {it.savings.rate}
                </th>
              </tr>
            </thead>
            <tbody>
              {ordered.map((point) => {
                const isCurrent = point.from === data.from;
                return (
                <tr
                  key={point.from}
                  data-savings-point={point.from}
                  data-current={isCurrent ? "1" : "0"}
                  className={`border-b border-line/50 ${isCurrent ? "font-560" : ""}`}
                >
                  <th scope="row" className="py-1 pr-2 text-left font-560">
                    {point.label}
                    {isCurrent && (
                      <span className="ml-2 text-[10px] uppercase tracking-wide text-muted">
                        {it.savings.current}
                      </span>
                    )}
                  </th>
                  <td className="tnum py-1 pl-2 text-right">
                    <Money value={point.income} privacy={privacy} />
                  </td>
                  <td className="tnum py-1 pl-2 text-right">
                    <Money value={point.expenses} privacy={privacy} />
                  </td>
                  <td className="tnum py-1 pl-2 text-right">
                    <Money value={point.saved} privacy={privacy} />
                  </td>
                  <td className="tnum py-1 pl-2 text-right text-muted" data-savings-point-rate>
                    {point.rate_text ?? (
                      <>
                        —<span className="sr-only"> {it.savings.noRate}</span>
                      </>
                    )}
                  </td>
                </tr>
                );
              })}
            </tbody>
          </table>
        )}
        <p className="text-[10px] text-muted" data-savings-rule>
          {data.rule}
        </p>
      </section>
    </div>
  );
}

/** Tavola completa con dati pronti: serve alle storie degli stati. */
export function SavingsPreview({
  data,
  privacy = false,
}: {
  data: SavingsDto;
  privacy?: boolean;
}) {
  return (
    <Tavola
      embedded
      title={it.savings.title}
      question={it.savings.question}
      period={`${data.label} · ${it.savings.periods.replace("{n}", formatNumber(data.months))}`}
    >
      <SavingsBody data={data} privacy={privacy} />
    </Tavola>
  );
}

/** FLU-7 — Risparmio e riserva, template T1. */
export function Savings({ period, privacy }: ScreenProps) {
  const [data, setData] = useState<SavingsDto | null>(null);
  const [ready, setReady] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    void savings({
      from: period.start,
      to: period.end,
      months: TREND_PERIODS,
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

  return (
    <Tavola
      embedded
      title={it.savings.title}
      question={it.savings.question}
      period={`${data?.label ?? formatDate(period.start)} · ${it.savings.periods.replace(
        "{n}",
        formatNumber(TREND_PERIODS),
      )}`}
    >
      <div
        data-savings-ready={ready ? "1" : "0"}
        data-savings-from={data?.from ?? period.start}
        data-savings-to={data?.to ?? period.end}
        data-savings-months={data?.months ?? TREND_PERIODS}
        className="max-h-[calc(100vh-290px)] overflow-auto pr-1"
        role="region"
        aria-label={it.savings.title}
        tabIndex={0}
      >
        {error && (
          <p role="alert" className="mb-3 text-[12px] text-neg">
            {error}
          </p>
        )}
        <SavingsBody data={data} privacy={privacy} />
        {!ready && !error && (
          <p className="mt-3 text-[11px] text-muted">{it.savings.loading}</p>
        )}
      </div>
      <footer className="ed-status">
        <span className="text-[11px] text-muted">{it.savings.statusNote}</span>
      </footer>
    </Tavola>
  );
}
