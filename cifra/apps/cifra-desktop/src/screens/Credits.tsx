import { useEffect, useState } from "react";

import type { ScreenProps } from "../App";
import type { CreditCurvePointDto, CreditsDto, CreditDto, MoneyDto } from "../bindings.specta";
import { Scheda } from "../components/EditorialTemplates";
import { Money, signed } from "../components/Money";
import { creditsReport } from "../lib/backend";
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
function CurveRow({ point, privacy }: { point: CreditCurvePointDto; privacy: boolean }) {
  return (
    <tr
      data-credits-point={point.valued_on}
      data-credits-point-value-minor={point.value.minor}
      data-credits-point-change-minor={point.change?.minor ?? ""}
      data-credits-point-days={point.days_since_previous ?? ""}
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

/** Un credito: valori, variazione, tasso medio e curva dei punti registrati. */
function CreditCard({ credit, privacy }: { credit: CreditDto; privacy: boolean }) {
  return (
    <section
      aria-label={credit.label}
      data-credits-credit={credit.label}
      data-credits-credit-initial-minor={credit.initial_value.minor}
      data-credits-credit-initial-on={credit.initial_on}
      data-credits-credit-current-minor={credit.current_value.minor}
      data-credits-credit-current-on={credit.current_on}
      data-credits-credit-change-minor={credit.change.minor}
      data-credits-credit-change-percent={credit.change_percent ?? ""}
      data-credits-credit-rate-minor={credit.average_linear_rate_per_year?.minor ?? ""}
      data-credits-credit-days={credit.days}
      data-credits-credit-years={credit.years ?? ""}
      data-credits-credit-points={credit.points.length}
      data-credits-credit-single={credit.single_valuation ? "1" : "0"}
      className="grid gap-3 border-b border-line pb-4 last:border-b-0 last:pb-0"
    >
      <h3 className="text-[14px] font-560">{credit.label}</h3>
      <dl className="grid grid-cols-2 gap-x-6 gap-y-3 text-[12px] md:grid-cols-3">
        <div>
          <dt className="label">{it.credits.initial}</dt>
          <dd className="tnum mt-0.5">
            <Money value={credit.initial_value} privacy={privacy} />
          </dd>
          <dd className="tnum mt-0.5 text-[11px] text-muted">{formatDate(credit.initial_on)}</dd>
        </div>
        <div>
          <dt className="label">{it.credits.current}</dt>
          <dd className="tnum mt-0.5">
            <Money value={credit.current_value} privacy={privacy} />
          </dd>
          <dd className="tnum mt-0.5 text-[11px] text-muted">{formatDate(credit.current_on)}</dd>
        </div>
        <div>
          <dt className="label">{it.credits.change}</dt>
          <dd className="tnum mt-0.5">
            <span className={credit.change.minor > 0 ? "text-pos" : credit.change.minor < 0 ? "text-neg" : ""}>
              {signed(credit.change, privacy)}
            </span>
          </dd>
          <dd className="tnum mt-0.5 text-[11px] text-muted">
            {percentText(credit.change_percent)}
          </dd>
        </div>
        <div>
          <dt className="label">{it.credits.rate}</dt>
          <dd className="tnum mt-0.5">
            {credit.average_linear_rate_per_year ? (
              <>
                <Money value={credit.average_linear_rate_per_year} privacy={privacy} />{" "}
                {it.credits.ratePerYear}
              </>
            ) : (
              "—"
            )}
          </dd>
          <dd className="tnum mt-0.5 text-[11px] text-muted">
            {formatNumber(credit.days, undefined, 0)} {it.credits.days} ·{" "}
            {yearsText(credit.years)} {it.credits.years}
          </dd>
        </div>
      </dl>
      {credit.single_valuation && (
        <p className="text-[12px] text-muted" data-credits-credit-single-note="1">
          {it.credits.singleValuation}
        </p>
      )}
      <div className="grid gap-2">
        <h4 className="text-[12px] font-560">{it.credits.curve}</h4>
        <div className="overflow-auto" role="region" aria-label={it.credits.curve} tabIndex={0}>
          <table className="grid" aria-label={it.credits.curve}>
            <caption className="sr-only">{it.credits.curve}</caption>
            <thead>
              <tr>
                <th className="text-left">{it.credits.curveDate}</th>
                <th className="text-right">{it.credits.curveValue}</th>
                <th className="text-right">{it.credits.curveChange}</th>
                <th className="text-right">{it.credits.curveDays}</th>
              </tr>
            </thead>
            <tbody>
              {credit.points.map((point) => (
                <CurveRow key={point.valued_on} point={point} privacy={privacy} />
              ))}
            </tbody>
          </table>
        </div>
      </div>
    </section>
  );
}

/** Totali di pagina: somma su tutti i crediti. */
function TotalsBlock({ data, privacy }: { data: CreditsDto; privacy: boolean }) {
  return (
    <section
      aria-label={it.credits.totals}
      data-credits-totals-row="1"
      className="grid gap-2 border-b border-line pb-4"
    >
      <h2 className="text-[14px] font-560">{it.credits.totals}</h2>
      <dl className="grid grid-cols-2 gap-x-6 gap-y-3 text-[12px] md:grid-cols-4">
        <div>
          <dt className="label">{it.credits.initial}</dt>
          <dd className="tnum mt-0.5">
            <Money value={data.totals.initial} privacy={privacy} />
          </dd>
        </div>
        <div>
          <dt className="label">{it.credits.current}</dt>
          <dd className="tnum mt-0.5">
            <Money value={data.totals.current} privacy={privacy} />
          </dd>
        </div>
        <div>
          <dt className="label">{it.credits.change}</dt>
          <dd className="tnum mt-0.5">
            <span className={data.totals.change.minor > 0 ? "text-pos" : data.totals.change.minor < 0 ? "text-neg" : ""}>
              {signed(data.totals.change, privacy)}
            </span>
          </dd>
          <dd className="tnum mt-0.5 text-[11px] text-muted">
            {percentText(data.totals.change_percent)}
          </dd>
        </div>
        <div>
          <dt className="label">{it.credits.changePercent}</dt>
          <dd className="tnum mt-0.5">{percentText(data.totals.change_percent)}</dd>
        </div>
      </dl>
    </section>
  );
}

/** Un solo impianto per la schermata e per le storie: cambia solo l'origine dei dati. */
export function CreditsView({
  data,
  privacy = false,
  busy = false,
  ready = false,
  error = null,
  asOf,
  onRetry = () => {},
}: {
  data: CreditsDto | null;
  privacy?: boolean;
  busy?: boolean;
  ready?: boolean;
  error?: string | null;
  asOf: string;
  onRetry?: () => void;
}) {
  const totals: CreditsDto["totals"] = data?.totals ?? {
    initial: { minor: 0, currency: "EUR", text: "0,00 €" } satisfies MoneyDto,
    current: { minor: 0, currency: "EUR", text: "0,00 €" } satisfies MoneyDto,
    change: { minor: 0, currency: "EUR", text: "0,00 €" } satisfies MoneyDto,
    change_percent: null,
  };
  return (
    <div
      data-credits-ready={ready ? "1" : "0"}
      data-credits-busy={busy ? "1" : "0"}
      data-credits-as-of={data?.as_of ?? asOf}
      data-credits-empty={data?.empty ? "1" : "0"}
      data-credits-totals-initial-minor={String(totals.initial.minor)}
      data-credits-totals-current-minor={String(totals.current.minor)}
      data-credits-totals-change-minor={String(totals.change.minor)}
      data-credits-totals-change-percent={totals.change_percent ?? ""}
      data-credits-count={String(data?.credits.length ?? 0)}
    >
      <Scheda
        embedded
        title={it.credits.title}
        question={it.credits.question}
        period={formatDate(data?.as_of ?? asOf)}
        figure={data && !data.empty ? <Money value={data.totals.current} privacy={privacy} /> : "—"}
        tabs={[
          {
            label: it.credits.tab,
            content: data ? (
              <div className="grid gap-5">
                {error && (
                  <div role="alert" className="grid gap-2 text-[12px] text-neg">
                    <span>{it.credits.failed.replace("{message}", error)}</span>
                    <button
                      type="button"
                      className="btn h-7 w-fit text-[11px]"
                      onClick={onRetry}
                      data-credits-retry
                    >
                      {it.credits.retry}
                    </button>
                  </div>
                )}
                <TotalsBlock data={data} privacy={privacy} />
                {data.empty && (
                  <p className="text-[12px] text-muted" data-credits-empty-note="1">
                    {it.credits.empty}
                  </p>
                )}
                {data.credits.map((credit) => (
                  <CreditCard key={credit.label} credit={credit} privacy={privacy} />
                ))}
              </div>
            ) : error ? (
              <div role="alert" className="grid gap-2 py-6 text-[12px] text-neg">
                <span>{it.credits.failed.replace("{message}", error)}</span>
                <button
                  type="button"
                  className="btn h-7 w-fit text-[11px]"
                  onClick={onRetry}
                  data-credits-retry
                >
                  {it.credits.retry}
                </button>
              </div>
            ) : (
              <p className="py-6 text-[12px] text-muted" data-credits-loading="1">
                {it.credits.loading}
              </p>
            ),
          },
        ]}
        margin={
          <div
            role="region"
            tabIndex={0}
            className="grid max-h-[calc(100vh-290px)] content-start gap-3 overflow-auto pr-1"
            aria-label={it.credits.rule}
          >
            <div>
              <h2 className="label">{it.credits.rule}</h2>
              <p className="mt-1 text-[11px] leading-relaxed text-muted" data-credits-rule>
                {data?.rule ?? "—"}
              </p>
            </div>
            {data && data.missing.length > 0 && (
              <div data-credits-missing>
                <h2 className="label">{it.credits.missing}</h2>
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
 * PAT-8 — Crediti e altri beni, template T3.
 *
 * Variazione, tasso lineare medio e totali arrivano da
 * `POST /api/wealth/credits` (motore); l'interfaccia formatta soltanto.
 * La curva unisce i soli punti registrati, senza interpolazione, stime di
 * mercato né stime di recuperabilità. Oro, arte, collezioni, quote
 * societarie e altri beni con valutazioni datate restano in PAT-4
 * («Veicoli e beni durevoli»).
 */
export function Credits({ period, privacy }: Pick<ScreenProps, "period" | "privacy">) {
  const asOf = period.end;
  const [data, setData] = useState<CreditsDto | null>(null);
  const [busy, setBusy] = useState(false);
  const [ready, setReady] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [attempt, setAttempt] = useState(0);

  useEffect(() => {
    let cancelled = false;
    setBusy(true);
    void creditsReport({ as_of: asOf })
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
    <CreditsView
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
export function CreditsPreview({
  data,
  privacy = false,
  error = null,
}: {
  data: CreditsDto;
  privacy?: boolean;
  /** Solo per i test statici: mostra lo stato d'errore con Riprova. */
  error?: string | null;
}) {
  return (
    <CreditsView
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
