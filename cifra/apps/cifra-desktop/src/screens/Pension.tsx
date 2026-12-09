import { useEffect, useState } from "react";

import type { ScreenProps } from "../App";
import type { MoneyDto, PensionDto, RetirementHoldingDto } from "../bindings.specta";
import { Scheda } from "../components/EditorialTemplates";
import { Money, signed } from "../components/Money";
import { pensionReport } from "../lib/backend";
import { formatDate, formatNumber, formatPercent } from "../lib/format";
import { it } from "../lib/i18n";

function errorText(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

/** Percentuale grezza del motore (frazione con segno) in percento; assente se base zero. */
function percentText(percent: string | null): string {
  if (percent === null) return "—";
  const value = Number(percent);
  if (!Number.isFinite(value)) return "—";
  const text = formatPercent(value, undefined, 2);
  return value > 0 ? `+${text}` : text;
}

/** Anni decimali grezzi del motore, in anni con 4 decimali; assenti se le date coincidono. */
function yearsText(years: string | null): string {
  if (years === null) return "—";
  const value = Number(years);
  return Number.isFinite(value) ? formatNumber(value, undefined, 4) : "—";
}

/** Riga della curva: un solo punto registrato, senza interpolazione. */
function CurveRow({ point, privacy }: { point: RetirementHoldingDto["points"][number]; privacy: boolean }) {
  return (
    <tr
      data-pension-point={point.valued_on}
      data-pension-point-value-minor={point.value.minor}
      data-pension-point-change-minor={point.change?.minor ?? ""}
      data-pension-point-days={point.days_since_previous ?? ""}
    >
      <th scope="row" className="tnum whitespace-nowrap text-left font-normal">
        {formatDate(point.valued_on)}
      </th>
      <td className="tnum text-right text-[12px]">
        <Money value={point.value} privacy={privacy} />
      </td>
      <td className="tnum text-right text-[12px]">
        {point.change ? (
          <span className={point.change.minor > 0 ? "text-pos" : point.change.minor < 0 ? "text-neg" : ""}>
            {signed(point.change, privacy)}
          </span>
        ) : (
          "—"
        )}
      </td>
      <td className="tnum text-right text-[12px]">
        {point.days_since_previous ?? "—"}
      </td>
    </tr>
  );
}

/** Un bene previdenziale: valori, crescita, tasso medio e curva dei punti registrati. */
function HoldingCard({ holding, privacy }: { holding: RetirementHoldingDto; privacy: boolean }) {
  return (
    <section
      aria-label={holding.label}
      data-pension-holding={`${holding.section}:${holding.label}`}
      data-pension-holding-section={holding.section}
      data-pension-holding-initial-minor={holding.initial_value.minor}
      data-pension-holding-initial-on={holding.initial_on}
      data-pension-holding-current-minor={holding.current_value.minor}
      data-pension-holding-current-on={holding.current_on}
      data-pension-holding-growth-minor={holding.growth.minor}
      data-pension-holding-growth-percent={holding.growth_percent ?? ""}
      data-pension-holding-rate-minor={holding.average_linear_rate_per_year?.minor ?? ""}
      data-pension-holding-days={holding.days}
      data-pension-holding-years={holding.years ?? ""}
      data-pension-holding-points={holding.points.length}
      data-pension-holding-single={holding.single_valuation ? "1" : "0"}
      className="grid gap-3 border-b border-line pb-4 last:border-b-0 last:pb-0"
    >
      <h3 className="text-[14px] font-560">{holding.label}</h3>
      <dl className="grid grid-cols-2 gap-x-6 gap-y-3 text-[12px] md:grid-cols-3">
        <div>
          <dt className="label">{it.pension.initial}</dt>
          <dd className="tnum mt-0.5">
            <Money value={holding.initial_value} privacy={privacy} />
          </dd>
          <dd className="tnum mt-0.5 text-[11px] text-muted">{formatDate(holding.initial_on)}</dd>
        </div>
        <div>
          <dt className="label">{it.pension.current}</dt>
          <dd className="tnum mt-0.5">
            <Money value={holding.current_value} privacy={privacy} />
          </dd>
          <dd className="tnum mt-0.5 text-[11px] text-muted">{formatDate(holding.current_on)}</dd>
        </div>
        <div>
          <dt className="label">{it.pension.growth}</dt>
          <dd className="tnum mt-0.5">
            <span className={holding.growth.minor > 0 ? "text-pos" : holding.growth.minor < 0 ? "text-neg" : ""}>
              {signed(holding.growth, privacy)}
            </span>
          </dd>
          <dd className="tnum mt-0.5 text-[11px] text-muted">
            {percentText(holding.growth_percent)}
          </dd>
        </div>
        <div>
          <dt className="label">{it.pension.rate}</dt>
          <dd className="tnum mt-0.5">
            {holding.average_linear_rate_per_year ? (
              <>
                <Money value={holding.average_linear_rate_per_year} privacy={privacy} />{" "}
                {it.pension.ratePerYear}
              </>
            ) : (
              "—"
            )}
          </dd>
          <dd className="tnum mt-0.5 text-[11px] text-muted">
            {formatNumber(holding.days, undefined, 0)} {it.pension.days} ·{" "}
            {yearsText(holding.years)} {it.pension.years}
          </dd>
        </div>
      </dl>
      {holding.single_valuation && (
        <p className="text-[12px] text-muted" data-pension-holding-single-note="1">
          {it.pension.singleValuation}
        </p>
      )}
      <div className="grid gap-2">
        <h4 className="text-[12px] font-560">{it.pension.curve}</h4>
        <div className="overflow-auto" role="region" aria-label={it.pension.curve} tabIndex={0}>
          <table className="grid" aria-label={it.pension.curve}>
            <caption className="sr-only">{it.pension.curve}</caption>
            <thead>
              <tr>
                <th className="text-left">{it.pension.curveDate}</th>
                <th className="text-right">{it.pension.curveValue}</th>
                <th className="text-right">{it.pension.curveChange}</th>
                <th className="text-right">{it.pension.curveDays}</th>
              </tr>
            </thead>
            <tbody>
              {holding.points.map((point) => (
                <CurveRow key={point.valued_on} point={point} privacy={privacy} />
              ))}
            </tbody>
          </table>
        </div>
      </div>
    </section>
  );
}

/** Totali di pagina: somma su tutti i beni di entrambe le sezioni. */
function TotalsBlock({ data, privacy }: { data: PensionDto; privacy: boolean }) {
  return (
    <section
      aria-label={it.pension.totals}
      data-pension-totals-row="1"
      className="grid gap-2 border-b border-line pb-4"
    >
      <h2 className="text-[14px] font-560">{it.pension.totals}</h2>
      <dl className="grid grid-cols-2 gap-x-6 gap-y-3 text-[12px] md:grid-cols-4">
        <div>
          <dt className="label">{it.pension.initial}</dt>
          <dd className="tnum mt-0.5">
            <Money value={data.totals.initial} privacy={privacy} />
          </dd>
        </div>
        <div>
          <dt className="label">{it.pension.current}</dt>
          <dd className="tnum mt-0.5">
            <Money value={data.totals.current} privacy={privacy} />
          </dd>
        </div>
        <div>
          <dt className="label">{it.pension.growth}</dt>
          <dd className="tnum mt-0.5">
            <span className={data.totals.growth.minor > 0 ? "text-pos" : data.totals.growth.minor < 0 ? "text-neg" : ""}>
              {signed(data.totals.growth, privacy)}
            </span>
          </dd>
          <dd className="tnum mt-0.5 text-[11px] text-muted">
            {percentText(data.totals.growth_percent)}
          </dd>
        </div>
        <div>
          <dt className="label">{it.pension.growthPercent}</dt>
          <dd className="tnum mt-0.5">{percentText(data.totals.growth_percent)}</dd>
        </div>
      </dl>
    </section>
  );
}

/**
 * Pensione pubblica stimata: solo il valore inserito dall'utente, mai un
 * calcolo. Se assente, messaggio di assenza, non zeri.
 */
function PublicPensionBlock({ data, privacy }: { data: PensionDto; privacy: boolean }) {
  const estimate = data.public_pension;
  return (
    <section
      aria-label={it.pension.publicPension}
      data-pension-public-row="1"
      data-pension-public-present={estimate ? "1" : "0"}
      data-pension-public-monthly-minor={estimate ? String(estimate.monthly.minor) : ""}
      data-pension-public-from-age={estimate ? String(estimate.from_age) : ""}
      data-pension-public-source={estimate ? estimate.source : ""}
      className="grid gap-2 border-b border-line pb-4"
    >
      <h2 className="text-[14px] font-560">{it.pension.publicPension}</h2>
      {estimate ? (
        <dl className="grid grid-cols-2 gap-x-6 gap-y-3 text-[12px] md:grid-cols-3">
          <div>
            <dt className="label">{it.pension.publicPensionMonthly}</dt>
            <dd className="tnum mt-0.5">
              <Money value={estimate.monthly} privacy={privacy} />
            </dd>
            <dd className="mt-0.5 text-[11px] text-muted">
              {it.pension.publicPensionSource.replace("{source}", estimate.source)}
            </dd>
          </div>
          <div>
            <dt className="label">{it.pension.publicPensionAge}</dt>
            <dd className="tnum mt-0.5">
              {formatNumber(estimate.from_age, undefined, 0)} {it.pension.years}
            </dd>
          </div>
        </dl>
      ) : (
        <p className="text-[12px] text-muted" data-pension-public-missing="1">
          {it.pension.publicPensionMissing}
        </p>
      )}
    </section>
  );
}

function SectionTab({
  holdings,
  data,
  privacy,
  error = null,
  onRetry = () => {},
}: {
  holdings: RetirementHoldingDto[];
  data: PensionDto;
  privacy: boolean;
  error?: string | null;
  onRetry?: () => void;
}) {
  return (
    <div className="grid gap-5">
      {error && (
        <div role="alert" className="grid gap-2 text-[12px] text-neg">
          <span>{it.pension.failed.replace("{message}", error)}</span>
          <button
            type="button"
            className="btn h-7 w-fit text-[11px]"
            onClick={onRetry}
            data-pension-retry
          >
            {it.pension.retry}
          </button>
        </div>
      )}
      <TotalsBlock data={data} privacy={privacy} />
      <PublicPensionBlock data={data} privacy={privacy} />
      {data.empty && (
        <p className="text-[12px] text-muted" data-pension-empty-note="1">
          {it.pension.empty}
        </p>
      )}
      {!data.empty && holdings.length === 0 && (
        <p className="text-[12px] text-muted" data-pension-section-empty="1">
          {it.pension.sectionEmpty}
        </p>
      )}
      {holdings.map((holding) => (
        <HoldingCard key={`${holding.section}:${holding.label}`} holding={holding} privacy={privacy} />
      ))}
    </div>
  );
}

/** Un solo impianto per la schermata e per le storie: cambia solo l'origine dei dati. */
export function PensionView({
  data,
  privacy = false,
  busy = false,
  ready = false,
  error = null,
  asOf,
  onRetry = () => {},
}: {
  data: PensionDto | null;
  privacy?: boolean;
  busy?: boolean;
  ready?: boolean;
  error?: string | null;
  asOf: string;
  onRetry?: () => void;
}) {
  const totals: PensionDto["totals"] = data?.totals ?? {
    initial: { minor: 0, currency: "EUR", text: "0,00 €" } satisfies MoneyDto,
    current: { minor: 0, currency: "EUR", text: "0,00 €" } satisfies MoneyDto,
    growth: { minor: 0, currency: "EUR", text: "0,00 €" } satisfies MoneyDto,
    growth_percent: null,
  };
  return (
    <div
      data-pension-ready={ready ? "1" : "0"}
      data-pension-busy={busy ? "1" : "0"}
      data-pension-as-of={data?.as_of ?? asOf}
      data-pension-empty={data?.empty ? "1" : "0"}
      data-pension-totals-initial-minor={String(totals.initial.minor)}
      data-pension-totals-current-minor={String(totals.current.minor)}
      data-pension-totals-growth-minor={String(totals.growth.minor)}
      data-pension-totals-growth-percent={totals.growth_percent ?? ""}
      data-pension-tfr-count={String(data?.tfr.length ?? 0)}
      data-pension-funds-count={String(data?.pension_funds.length ?? 0)}
      data-pension-public-present={data?.public_pension ? "1" : "0"}
      data-pension-public-monthly-minor={
        data?.public_pension ? String(data.public_pension.monthly.minor) : ""
      }
      data-pension-public-from-age={
        data?.public_pension ? String(data.public_pension.from_age) : ""
      }
    >
      <Scheda
        embedded
        title={it.pension.title}
        question={it.pension.question}
        period={formatDate(data?.as_of ?? asOf)}
        figure={
          data && !data.empty ? <Money value={data.totals.current} privacy={privacy} /> : "—"
        }
        tabs={
          data
            ? [
                {
                  label: it.pension.tabTfr,
                  content: (
                    <SectionTab
                      holdings={data.tfr}
                      data={data}
                      privacy={privacy}
                      error={error}
                      onRetry={onRetry}
                    />
                  ),
                },
                {
                  label: it.pension.tabFunds,
                  content: <SectionTab holdings={data.pension_funds} data={data} privacy={privacy} />,
                },
              ]
            : [
                {
                  label: it.pension.tabTfr,
                  content: error ? (
                    <div role="alert" className="grid gap-2 py-6 text-[12px] text-neg">
                      <span>{it.pension.failed.replace("{message}", error)}</span>
                      <button
                        type="button"
                        className="btn h-7 w-fit text-[11px]"
                        onClick={onRetry}
                        data-pension-retry
                      >
                        {it.pension.retry}
                      </button>
                    </div>
                  ) : (
                    <p className="py-6 text-[12px] text-muted" data-pension-loading="1">
                      {it.pension.loading}
                    </p>
                  ),
                },
              ]
        }
        margin={
          <div
            role="region"
            tabIndex={0}
            className="grid max-h-[calc(100vh-290px)] content-start gap-3 overflow-auto pr-1"
            aria-label={it.pension.rule}
          >
            <div>
              <h2 className="label">{it.pension.rule}</h2>
              <p className="mt-1 text-[11px] leading-relaxed text-muted" data-pension-rule>
                {data?.rule ?? "—"}
              </p>
            </div>
            {data && data.missing.length > 0 && (
              <div data-pension-missing>
                <h2 className="label">{it.pension.missing}</h2>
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
 * PAT-5 — Previdenza e TFR, template T3.
 *
 * Crescita, tasso lineare medio e totali arrivano da
 * `POST /api/wealth/pension` (motore); l'interfaccia formatta soltanto.
 * La curva unisce i soli punti registrati, senza interpolazione né
 * proiezioni. La pensione pubblica stimata è il valore inserito
 * dall'utente nella simulazione FIRE, mai un calcolo.
 */
export function Pension({ period, privacy }: Pick<ScreenProps, "period" | "privacy">) {
  const asOf = period.end;
  const [data, setData] = useState<PensionDto | null>(null);
  const [busy, setBusy] = useState(false);
  const [ready, setReady] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [attempt, setAttempt] = useState(0);

  useEffect(() => {
    let cancelled = false;
    setBusy(true);
    void pensionReport({ as_of: asOf })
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
  }, [asOf, attempt]);

  return (
    <PensionView
      data={data}
      privacy={privacy}
      busy={busy}
      ready={ready}
      error={error}
      asOf={asOf}
      onRetry={() => setAttempt((value) => value + 1)}
    />
  );
}

/** Anteprima per Ladle e per la matrice visuale: dati già calcolati. */
export function PensionPreview({
  data,
  privacy = false,
  error = null,
}: {
  data: PensionDto;
  privacy?: boolean;
  /** Solo per i test statici: mostra lo stato d'errore con Riprova. */
  error?: string | null;
}) {
  return (
    <PensionView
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
