import { useEffect, useState } from "react";

import type { ScreenProps } from "../App";
import type { PassiveIncomeDto } from "../bindings.specta";
import { Tavola } from "../components/EditorialTemplates";
import { Money } from "../components/Money";
import { investmentIncome } from "../lib/backend";
import { formatDate, formatNumber, formatPercentText } from "../lib/format";
import { it, tr } from "../lib/i18n";

function errorText(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

/** Percentuale già testuale dal motore, riallineata alla lingua. */
function percent(value: string | null | undefined): string {
  return value ? formatPercentText(value) : "—";
}

function basisLabel(basis: string | undefined): string {
  if (basis === "scheduled") return it.incomeReport.basisScheduled;
  if (basis === "history") return it.incomeReport.basisHistory;
  return "—";
}

/**
 * INV-8 — Reddito, template T1.
 *
 * Previsione, calendario, yield on cost e rendimento corrente arrivano da
 * `POST /api/portfolio/income`; l'interfaccia formatta soltanto.
 */
export function InvestmentIncome({ period, privacy }: Pick<ScreenProps, "period" | "privacy">) {
  const [data, setData] = useState<PassiveIncomeDto | null>(null);
  const [busy, setBusy] = useState(false);
  const [ready, setReady] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [attempt, setAttempt] = useState(0);

  useEffect(() => {
    let cancelled = false;
    setBusy(true);
    void investmentIncome({ as_of: period.end })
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
  }, [period.end, attempt]);

  return (
    <IncomeView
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

function IncomeView({
  data,
  privacy,
  busy,
  ready,
  error,
  asOf,
  onRetry,
}: {
  data: PassiveIncomeDto | null;
  privacy: boolean;
  busy: boolean;
  ready: boolean;
  error: string | null;
  asOf: string;
  onRetry: () => void;
}) {
  const calendar = data?.calendar ?? [];
  const instruments = data?.instruments ?? [];
  const scheduled = calendar.filter((item) => item.scheduled).length;
  const empty = ready && calendar.length === 0 && instruments.length === 0;

  return (
    <Tavola
      embedded
      title={it.incomeReport.title}
      question={it.incomeReport.question}
      period={`${formatDate(asOf)} · ${formatNumber(instruments.length)} ${it.incomeReport.instrumentsShort}`}
      margin={
        <div
          role="region"
          tabIndex={0}
          className="grid max-h-[calc(100vh-290px)] content-start gap-2 overflow-auto pr-1"
          aria-label={it.incomeReport.rule}
        >
          <h2>{it.incomeReport.rule}</h2>
          <p>{it.incomeReport.ruleText}</p>
          <h2>{it.incomeReport.basisTitle}</h2>
          <p>{it.incomeReport.basisText}</p>
          {data && data.missing_fx.length > 0 && (
            <>
              <h2>{it.incomeReport.missing}</h2>
              <ul>
                {data.missing_fx.map((line) => (
                  <li key={line}>{line}</li>
                ))}
              </ul>
            </>
          )}
        </div>
      }
    >
      <div
        data-income-report-ready={ready ? "1" : "0"}
        data-income-report-busy={busy ? "1" : "0"}
        data-income-report-as-of={asOf}
        data-income-report-empty={empty ? "1" : "0"}
        data-income-report-basis={data?.forecast_basis ?? ""}
        data-income-report-trailing={data?.trailing.minor ?? 0}
        data-income-report-forecast={data?.forecast_12m.minor ?? 0}
        className="grid max-h-[calc(100vh-290px)] content-start gap-5 overflow-auto pr-1"
        role="region"
        aria-label={it.incomeReport.title}
        tabIndex={0}
      >
        {error && (
          <div role="alert" className="grid gap-2 text-[12px] text-neg">
            <span>{tr(it.incomeReport.failed, { message: error })}</span>
            <button type="button" className="btn h-7 w-fit text-[11px]" onClick={onRetry}>
              {it.incomeReport.retry}
            </button>
          </div>
        )}

        <section aria-label={it.incomeReport.forecast} className="grid gap-1 border-b border-line pb-4">
          <span className="text-[11px] text-muted">{it.incomeReport.forecast}</span>
          <span
            className="tnum font-serif text-[40px] font-medium leading-none"
            data-income-report-forecast-text={data ? data.forecast_12m.minor : ""}
          >
            {data ? <Money value={data.forecast_12m} privacy={privacy} /> : "—"}
          </span>
          <span className="text-[11px] text-muted">
            {it.incomeReport.basis}: {basisLabel(data?.forecast_basis)} ·{" "}
            {it.incomeReport.trailing}:{" "}
            {data ? <Money value={data.trailing} privacy={privacy} /> : "—"} ·{" "}
            {it.incomeReport.monthly}:{" "}
            {data ? <Money value={data.monthly_average} privacy={privacy} /> : "—"}
          </span>
        </section>

        {empty && (
          <p className="text-[12px] text-muted" data-income-report-empty-text="1">
            {it.incomeReport.empty}
          </p>
        )}

        <section aria-label={it.incomeReport.portfolio} className="grid gap-2">
          <h2 className="text-[14px] font-560">{it.incomeReport.portfolio}</h2>
          <div
            className="flex flex-wrap gap-x-8 gap-y-2 text-[12px]"
            data-income-report-yield={data?.yield_on_cost ?? ""}
            data-income-report-current={data?.current_yield ?? ""}
          >
            <span>
              {it.incomeReport.yieldOnCost}:{" "}
              <span className="tnum" data-income-report-yield-text={data?.yield_on_cost ?? ""}>
                {privacy ? "•••••" : percent(data?.yield_on_cost)}
              </span>
            </span>
            <span>
              {it.incomeReport.currentYield}:{" "}
              <span className="tnum" data-income-report-current-text={data?.current_yield ?? ""}>
                {privacy ? "•••••" : percent(data?.current_yield)}
              </span>
            </span>
            <span>
              {it.incomeReport.scheduled}: {formatNumber(scheduled)}
            </span>
          </div>
        </section>

        <section aria-label={it.incomeReport.byInstrument} className="grid gap-2">
          <h2 className="text-[14px] font-560">{it.incomeReport.byInstrument}</h2>
          <div
            role="region"
            tabIndex={0}
            aria-label={it.incomeReport.byInstrument}
            className="overflow-auto rounded-[9px] border border-line"
          >
            <table className="grid w-full" aria-label={it.incomeReport.byInstrument}>
              <thead>
                <tr>
                  <th>{it.incomeReport.instrument}</th>
                  <th className="text-right">{it.incomeReport.trailing}</th>
                  <th className="text-right">{it.incomeReport.cost}</th>
                  <th className="text-right">{it.incomeReport.value}</th>
                  <th className="text-right">{it.incomeReport.yieldOnCost}</th>
                  <th className="text-right">{it.incomeReport.currentYield}</th>
                  <th className="text-right">{it.incomeReport.events}</th>
                </tr>
              </thead>
              <tbody>
                {instruments.map((item) => (
                  <tr
                    key={item.security_id}
                    data-income-report-instrument={item.security_id}
                    data-income-report-yoc={item.yield_on_cost ?? ""}
                    data-income-report-current={item.current_yield ?? ""}
                  >
                    <td className="text-[12px]">
                      {item.name}
                      <span className="ml-2 text-[11px] text-muted">{item.kind_label}</span>
                    </td>
                    <td className="tnum text-right text-[12px]">
                      <Money value={item.trailing_income} privacy={privacy} />
                    </td>
                    <td className="tnum text-right text-[12px]">
                      <Money value={item.cost} privacy={privacy} />
                    </td>
                    <td className="tnum text-right text-[12px]">
                      <Money value={item.market_value} privacy={privacy} />
                    </td>
                    <td className="tnum text-right text-[12px]">
                      {privacy ? "•••••" : percent(item.yield_on_cost)}
                    </td>
                    <td className="tnum text-right text-[12px]">
                      {privacy ? "•••••" : percent(item.current_yield)}
                    </td>
                    <td className="tnum text-right text-[12px] text-muted">
                      {formatNumber(item.event_count)}
                    </td>
                  </tr>
                ))}
                {ready && instruments.length === 0 && (
                  <tr>
                    <td colSpan={7} className="text-[12px] text-muted">
                      {it.incomeReport.emptyInstruments}
                    </td>
                  </tr>
                )}
              </tbody>
            </table>
          </div>
        </section>

        <section aria-label={it.incomeReport.calendar} className="grid gap-2">
          <h2 className="text-[14px] font-560">{it.incomeReport.calendar}</h2>
          <div
            role="region"
            tabIndex={0}
            aria-label={it.incomeReport.calendar}
            className="overflow-auto rounded-[9px] border border-line"
          >
            <table className="grid w-full" aria-label={it.incomeReport.calendar}>
              <thead>
                <tr>
                  <th>{it.incomeReport.date}</th>
                  <th>{it.incomeReport.instrument}</th>
                  <th>{it.incomeReport.kind}</th>
                  <th className="text-right">{it.incomeReport.amount}</th>
                  <th>{it.incomeReport.state}</th>
                </tr>
              </thead>
              <tbody>
                {calendar.map((item, index) => (
                  <tr
                    key={`${item.date}-${item.label}-${index}`}
                    data-income-report-event={item.date}
                    data-income-report-event-kind={item.kind}
                    data-income-report-event-scheduled={item.scheduled ? "1" : "0"}
                    data-income-report-event-gross={item.gross.minor}
                  >
                    <td className="tnum text-[12px]">{formatDate(item.date)}</td>
                    <td className="text-[12px]">{item.label}</td>
                    <td className="text-[12px]">{item.kind_label}</td>
                    <td className="tnum text-right text-[12px]">
                      <Money value={item.gross} privacy={privacy} />
                    </td>
                    <td className="text-[11px] text-muted">
                      {item.scheduled ? it.incomeReport.planned : it.incomeReport.received}
                    </td>
                  </tr>
                ))}
                {ready && calendar.length === 0 && (
                  <tr>
                    <td colSpan={5} className="text-[12px] text-muted">
                      {it.incomeReport.emptyCalendar}
                    </td>
                  </tr>
                )}
              </tbody>
            </table>
          </div>
        </section>
      </div>
      <footer className="ed-status flex flex-wrap items-center justify-between gap-2">
        <span className="text-[11px] text-muted">{it.incomeReport.statusNote}</span>
        <span className="tnum text-[11px] text-muted">
          {it.incomeReport.trailing}:{" "}
          {data ? <Money value={data.trailing} privacy={privacy} /> : "—"} ·{" "}
          {it.incomeReport.forecast}:{" "}
          {data ? <Money value={data.forecast_12m} privacy={privacy} /> : "—"}
        </span>
      </footer>
    </Tavola>
  );
}

/** Anteprima per Ladle e per la matrice visuale: dati già calcolati. */
export function InvestmentIncomePreview({
  data,
  privacy = false,
}: {
  data: PassiveIncomeDto;
  privacy?: boolean;
}) {
  return (
    <IncomeView
      data={data}
      privacy={privacy}
      busy={false}
      ready
      error={null}
      asOf="2026-11-30"
      onRetry={() => undefined}
    />
  );
}
