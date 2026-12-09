import { useEffect, useState } from "react";

import type { ScreenProps } from "../App";
import type { DurableGoodDto, MoneyDto, VehiclesDto } from "../bindings.specta";
import { Scheda } from "../components/EditorialTemplates";
import { Money } from "../components/Money";
import { vehiclesReport } from "../lib/backend";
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
function CurveRow({ point, privacy }: { point: DurableGoodDto["points"][number]; privacy: boolean }) {
  return (
    <tr
      data-vehicles-point={point.valued_on}
      data-vehicles-point-value-minor={point.value.minor}
      data-vehicles-point-change-minor={point.change?.minor ?? ""}
      data-vehicles-point-days={point.days_since_previous ?? ""}
    >
      <th scope="row" className="tnum whitespace-nowrap text-left font-normal">
        {formatDate(point.valued_on)}
      </th>
      <td className="tnum text-right text-[12px]">
        <Money value={point.value} privacy={privacy} />
      </td>
      <td className="tnum text-right text-[12px]">
        {point.change ? <Money value={point.change} privacy={privacy} tone="signed" /> : "—"}
      </td>
      <td className="tnum text-right text-[12px]">
        {point.days_since_previous ?? "—"}
      </td>
    </tr>
  );
}

/** Un bene durevole: valori, deprezzamento, tasso medio e curva dei punti registrati. */
function GoodCard({ good, privacy }: { good: DurableGoodDto; privacy: boolean }) {
  return (
    <section
      aria-label={good.label}
      data-vehicles-good={`${good.section}:${good.label}`}
      data-vehicles-good-section={good.section}
      data-vehicles-good-purchase-minor={good.purchase_value.minor}
      data-vehicles-good-purchase-on={good.purchase_on}
      data-vehicles-good-current-minor={good.current_value.minor}
      data-vehicles-good-current-on={good.current_on}
      data-vehicles-good-depreciation-minor={good.depreciation.minor}
      data-vehicles-good-depreciation-percent={good.depreciation_percent ?? ""}
      data-vehicles-good-rate-minor={good.average_linear_rate_per_year?.minor ?? ""}
      data-vehicles-good-days={good.days}
      data-vehicles-good-years={good.years ?? ""}
      data-vehicles-good-expected-minor={good.expected_sale.minor}
      data-vehicles-good-ownership-minor={good.ownership_cost.minor}
      data-vehicles-good-points={good.points.length}
      data-vehicles-good-single={good.single_valuation ? "1" : "0"}
      className="grid gap-3 border-b border-line pb-4 last:border-b-0 last:pb-0"
    >
      <h3 className="text-[14px] font-560">{good.label}</h3>
      <dl className="grid grid-cols-2 gap-x-6 gap-y-3 text-[12px] md:grid-cols-3">
        <div>
          <dt className="label">{it.vehicles.purchase}</dt>
          <dd className="tnum mt-0.5">
            <Money value={good.purchase_value} privacy={privacy} />
          </dd>
          <dd className="tnum mt-0.5 text-[11px] text-muted">{formatDate(good.purchase_on)}</dd>
        </div>
        <div>
          <dt className="label">{it.vehicles.current}</dt>
          <dd className="tnum mt-0.5">
            <Money value={good.current_value} privacy={privacy} />
          </dd>
          <dd className="tnum mt-0.5 text-[11px] text-muted">{formatDate(good.current_on)}</dd>
        </div>
        <div>
          <dt className="label">{it.vehicles.depreciation}</dt>
          <dd className="tnum mt-0.5">
            <Money value={good.depreciation} privacy={privacy} />
          </dd>
          <dd className="tnum mt-0.5 text-[11px] text-muted">
            {percentText(good.depreciation_percent)}
          </dd>
        </div>
        <div>
          <dt className="label">{it.vehicles.rate}</dt>
          <dd className="tnum mt-0.5">
            {good.average_linear_rate_per_year ? (
              <>
                <Money value={good.average_linear_rate_per_year} privacy={privacy} />{" "}
                {it.vehicles.ratePerYear}
              </>
            ) : (
              "—"
            )}
          </dd>
          <dd className="tnum mt-0.5 text-[11px] text-muted">
            {formatNumber(good.days, undefined, 0)} {it.vehicles.days} ·{" "}
            {yearsText(good.years)} {it.vehicles.years}
          </dd>
        </div>
        <div>
          <dt className="label">{it.vehicles.expectedSale}</dt>
          <dd className="tnum mt-0.5">
            <Money value={good.expected_sale} privacy={privacy} />
          </dd>
          <dd className="mt-0.5 text-[11px] text-muted">{it.vehicles.expectedSaleNote}</dd>
        </div>
        <div>
          <dt className="label">{it.vehicles.ownershipCost}</dt>
          <dd className="tnum mt-0.5">
            <Money value={good.ownership_cost} privacy={privacy} />
          </dd>
          <dd className="mt-0.5 text-[11px] text-muted">{it.vehicles.ownershipCostNote}</dd>
        </div>
      </dl>
      {good.single_valuation && (
        <p className="text-[12px] text-muted" data-vehicles-good-single-note="1">
          {it.vehicles.singleValuation}
        </p>
      )}
      <div className="grid gap-2">
        <h4 className="text-[12px] font-560">{it.vehicles.curve}</h4>
        <div className="overflow-auto" role="region" aria-label={it.vehicles.curve} tabIndex={0}>
          <table className="grid" aria-label={it.vehicles.curve}>
            <caption className="sr-only">{it.vehicles.curve}</caption>
            <thead>
              <tr>
                <th className="text-left">{it.vehicles.curveDate}</th>
                <th className="text-right">{it.vehicles.curveValue}</th>
                <th className="text-right">{it.vehicles.curveChange}</th>
                <th className="text-right">{it.vehicles.curveDays}</th>
              </tr>
            </thead>
            <tbody>
              {good.points.map((point) => (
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
function TotalsBlock({ data, privacy }: { data: VehiclesDto; privacy: boolean }) {
  return (
    <section
      aria-label={it.vehicles.totals}
      data-vehicles-totals-row="1"
      className="grid gap-2 border-b border-line pb-4"
    >
      <h2 className="text-[14px] font-560">{it.vehicles.totals}</h2>
      <dl className="grid grid-cols-2 gap-x-6 gap-y-3 text-[12px] md:grid-cols-4">
        <div>
          <dt className="label">{it.vehicles.purchase}</dt>
          <dd className="tnum mt-0.5">
            <Money value={data.totals.purchase} privacy={privacy} />
          </dd>
        </div>
        <div>
          <dt className="label">{it.vehicles.current}</dt>
          <dd className="tnum mt-0.5">
            <Money value={data.totals.current} privacy={privacy} />
          </dd>
        </div>
        <div>
          <dt className="label">{it.vehicles.depreciation}</dt>
          <dd className="tnum mt-0.5">
            <Money value={data.totals.depreciation} privacy={privacy} />
          </dd>
          <dd className="tnum mt-0.5 text-[11px] text-muted">
            {percentText(data.totals.depreciation_percent)}
          </dd>
        </div>
        <div>
          <dt className="label">{it.vehicles.depreciationPercent}</dt>
          <dd className="tnum mt-0.5">{percentText(data.totals.depreciation_percent)}</dd>
        </div>
      </dl>
    </section>
  );
}

function SectionTab({
  goods,
  data,
  privacy,
  error = null,
  onRetry = () => {},
}: {
  goods: DurableGoodDto[];
  data: VehiclesDto;
  privacy: boolean;
  error?: string | null;
  onRetry?: () => void;
}) {
  return (
    <div className="grid gap-5">
      {error && (
        <div role="alert" className="grid gap-2 text-[12px] text-neg">
          <span>{it.vehicles.failed.replace("{message}", error)}</span>
          <button
            type="button"
            className="btn h-7 w-fit text-[11px]"
            onClick={onRetry}
            data-vehicles-retry
          >
            {it.vehicles.retry}
          </button>
        </div>
      )}
      <TotalsBlock data={data} privacy={privacy} />
      {data.empty && (
        <p className="text-[12px] text-muted" data-vehicles-empty-note="1">
          {it.vehicles.empty}
        </p>
      )}
      {!data.empty && goods.length === 0 && (
        <p className="text-[12px] text-muted" data-vehicles-section-empty="1">
          {it.vehicles.sectionEmpty}
        </p>
      )}
      {goods.map((good) => (
        <GoodCard key={`${good.section}:${good.label}`} good={good} privacy={privacy} />
      ))}
    </div>
  );
}

/** Un solo impianto per la schermata e per le storie: cambia solo l'origine dei dati. */
export function VehiclesView({
  data,
  privacy = false,
  busy = false,
  ready = false,
  error = null,
  asOf,
  onRetry = () => {},
}: {
  data: VehiclesDto | null;
  privacy?: boolean;
  busy?: boolean;
  ready?: boolean;
  error?: string | null;
  asOf: string;
  onRetry?: () => void;
}) {
  const totals: VehiclesDto["totals"] = data?.totals ?? {
    purchase: { minor: 0, currency: "EUR", text: "0,00 €" } satisfies MoneyDto,
    current: { minor: 0, currency: "EUR", text: "0,00 €" } satisfies MoneyDto,
    depreciation: { minor: 0, currency: "EUR", text: "0,00 €" } satisfies MoneyDto,
    depreciation_percent: null,
  };
  return (
    <div
      data-vehicles-ready={ready ? "1" : "0"}
      data-vehicles-busy={busy ? "1" : "0"}
      data-vehicles-as-of={data?.as_of ?? asOf}
      data-vehicles-empty={data?.empty ? "1" : "0"}
      data-vehicles-totals-purchase-minor={String(totals.purchase.minor)}
      data-vehicles-totals-current-minor={String(totals.current.minor)}
      data-vehicles-totals-depreciation-minor={String(totals.depreciation.minor)}
      data-vehicles-totals-depreciation-percent={totals.depreciation_percent ?? ""}
      data-vehicles-count={String(data?.vehicles.length ?? 0)}
      data-vehicles-other-count={String(data?.other_goods.length ?? 0)}
    >
      <Scheda
        embedded
        title={it.vehicles.title}
        question={it.vehicles.question}
        period={formatDate(data?.as_of ?? asOf)}
        figure={data && !data.empty ? <Money value={data.totals.depreciation} privacy={privacy} /> : "—"}
        tabs={
          data
            ? [
                {
                  label: it.vehicles.tabVehicles,
                  content: (
                    <SectionTab
                      goods={data.vehicles}
                      data={data}
                      privacy={privacy}
                      error={error}
                      onRetry={onRetry}
                    />
                  ),
                },
                {
                  label: it.vehicles.tabOther,
                  content: <SectionTab goods={data.other_goods} data={data} privacy={privacy} />,
                },
              ]
            : [
                {
                  label: it.vehicles.tabVehicles,
                  content: error ? (
                    <div role="alert" className="grid gap-2 py-6 text-[12px] text-neg">
                      <span>{it.vehicles.failed.replace("{message}", error)}</span>
                      <button
                        type="button"
                        className="btn h-7 w-fit text-[11px]"
                        onClick={onRetry}
                        data-vehicles-retry
                      >
                        {it.vehicles.retry}
                      </button>
                    </div>
                  ) : (
                    <p className="py-6 text-[12px] text-muted" data-vehicles-loading="1">
                      {it.vehicles.loading}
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
            aria-label={it.vehicles.rule}
          >
            <div>
              <h2 className="label">{it.vehicles.rule}</h2>
              <p className="mt-1 text-[11px] leading-relaxed text-muted" data-vehicles-rule>
                {data?.rule ?? "—"}
              </p>
            </div>
            {data && data.missing.length > 0 && (
              <div data-vehicles-missing>
                <h2 className="label">{it.vehicles.missing}</h2>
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
 * PAT-4 — Veicoli e beni durevoli, template T3.
 *
 * Deprezzamento, tasso lineare medio, vendita attesa e costo di possesso
 * arrivano da `POST /api/wealth/vehicles` (motore); l'interfaccia
 * formatta soltanto. La curva unisce i soli punti registrati, senza
 * interpolazione né stime di mercato.
 */
export function Vehicles({ period, privacy }: Pick<ScreenProps, "period" | "privacy">) {
  const asOf = period.end;
  const [data, setData] = useState<VehiclesDto | null>(null);
  const [busy, setBusy] = useState(false);
  const [ready, setReady] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [attempt, setAttempt] = useState(0);

  useEffect(() => {
    let cancelled = false;
    setBusy(true);
    void vehiclesReport({ as_of: asOf })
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
    <VehiclesView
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
export function VehiclesPreview({
  data,
  privacy = false,
  error = null,
}: {
  data: VehiclesDto;
  privacy?: boolean;
  /** Solo per i test statici: mostra lo stato d'errore con Riprova. */
  error?: string | null;
}) {
  return (
    <VehiclesView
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
