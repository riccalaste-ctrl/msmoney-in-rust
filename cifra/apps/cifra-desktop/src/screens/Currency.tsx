import { useEffect, useState } from "react";
import type { ScreenProps } from "../App";
import type { CurrencyDto, CurrencySeriesDto } from "../bindings.specta";
import { Icon } from "../components/Icons";
import { Tavola } from "../components/EditorialTemplates";
import { runCurrency } from "../lib/backend";
import { formatDate } from "../lib/format";
import { tr } from "../lib/i18n";

function todayIso(): string {
  return new Date().toISOString().slice(0, 10);
}

function points(series: CurrencySeriesDto, top: number, bottom: number): string {
  if (series.points.length === 0) return "";
  const span = Math.max(top - bottom, 0.0001);
  return series.points
    .map((point, index) => {
      const x = (index / Math.max(1, series.points.length - 1)) * 100;
      const rate = Number(String(point.rate).replace(",", "."));
      const y = 100 - ((rate - bottom) / span) * 100;
      return `${x.toFixed(2)},${y.toFixed(2)}`;
    })
    .join(" ");
}

/**
 * Valute e cambi (IMP-3): la sezione «Valute e cambi» delle Impostazioni.
 *
 * I tassi sono medie annuali incorporate nel motore (Eurostat/BCE): la pagina
 * non scarica niente, e lo dice. L'effetto cambio non si somma al rendimento:
 * si scompone, e la colonna lo mostra accanto al rendimento in valuta.
 */
export function CurrencyView({
  data,
  busy = false,
  ready = true,
  error = null,
  asOf,
  onRetry,
  embedded = true,
}: {
  data: CurrencyDto | null;
  busy?: boolean;
  ready?: boolean;
  error?: string | null;
  asOf: string;
  onRetry?: () => void;
  embedded?: boolean;
}) {
  const rows = data?.rows ?? [];
  const hasForeign = rows.some((row) => row.foreign);
  const allRates = (data?.series ?? []).flatMap((series) =>
    series.points.map((point) => Number(String(point.rate).replace(",", "."))),
  );
  const top = allRates.length > 0 ? Math.max(...allRates) * 1.05 : 1;
  const bottom = allRates.length > 0 ? Math.min(...allRates) * 0.95 : 0;

  return (
    <div
      data-currency-ready={ready ? "1" : "0"}
      data-currency-busy={busy ? "1" : "0"}
      data-currency-base={data?.base ?? ""}
      data-currency-rate-year={String(data?.rate_year ?? "")}
      data-currency-rows={String(rows.length)}
      data-currency-foreign-share={data?.foreign_share ?? ""}
      data-currency-covered-share={data?.covered_share ?? ""}
      data-currency-weighted-fx={data?.weighted_fx_effect ?? ""}
    >
      <Tavola
        embedded={embedded}
        title={tr("Valute e cambi")}
        question={tr("Quanto del mio denaro dipende dal cambio?")}
        period={formatDate(asOf)}
        margin={
          <div className="grid gap-3 text-[12px] text-ink-2">
            {data && (
              <div className="grid gap-1" data-currency-facts="1">
                <span className="text-[10px] uppercase tracking-wide text-muted">
                  {tr("Valuta base {code}", { code: data.base })}
                </span>
                <span className="tnum" data-currency-fact="foreign-share">
                  {tr("Esposizione estera {value}", { value: data.foreign_share })}
                </span>
                <span className="tnum" data-currency-fact="covered-share">
                  {hasForeign
                    ? tr("Copertura dei tassi {value}", { value: data.covered_share })
                    : tr("Copertura dei tassi non applicabile")}
                </span>
                <span className="tnum" data-currency-fact="weighted-fx">
                  {data.weighted_fx_effect
                    ? tr("Effetto cambio medio {value}", { value: data.weighted_fx_effect })
                    : tr("Effetto cambio medio non calcolabile")}
                </span>
                <span className="tnum">
                  {tr("Tasso dell'anno {year}", { year: String(data.rate_year) })}
                </span>
              </div>
            )}
            <p className="text-[12px] leading-relaxed text-muted" data-currency-rule="1">
              {data?.rule ?? ""}
            </p>
            <p className="text-[12px] leading-relaxed text-muted" data-currency-quote="1">
              {data?.quote ?? ""}
            </p>
            <div className="grid gap-1 break-words text-[11px] leading-relaxed text-muted">
              <span className="text-[10px] uppercase tracking-wide">{tr("Provenienza dei tassi")}</span>
              <span className="break-all" data-currency-source={data?.source ?? ""}>
                {data?.source ?? ""}
              </span>
              <span className="break-all" data-currency-source-url={data?.source_url ?? ""}>
                {data?.source_url ?? ""}
              </span>
              <span data-currency-license={data?.license ?? ""}>{data?.license ?? ""}</span>
            </div>
            {data && data.missing.length > 0 && (
              <ul className="list-disc pl-5 text-[11px] leading-relaxed text-muted">
                {data.missing.map((line) => (
                  <li key={line} data-currency-missing-line={line}>
                    {line}
                  </li>
                ))}
              </ul>
            )}
          </div>
        }
      >
        <div className="grid min-w-0 gap-4">
          <div
            className="flex items-start gap-2 border border-hairline px-3 py-2 text-[12px] leading-relaxed text-ink-2"
            data-currency-banner="1"
          >
            <Icon name="alert" size={14} />
            <span>
              {tr(
                "Tassi incorporati nel programma (medie annuali Eurostat/BCE), non un download live: la pagina non usa la rete.",
              )}
            </span>
          </div>

          {error && (
            <p className="text-[12px] text-neg" role="alert" data-currency-error={error}>
              {tr("Cambi non disponibili: {message}", { message: error })}{" "}
              {onRetry && (
                <button
                  type="button"
                  className="btn btn-ghost h-7 px-2 text-[11px]"
                  onClick={onRetry}
                  data-currency-retry="1"
                >
                  {tr("Riprova")}
                </button>
              )}
            </p>
          )}
          {busy && !data && (
            <p className="py-8 text-center text-[13px] text-muted" data-currency-loading="1">
              {tr("Lettura dei cambi…")}
            </p>
          )}

          {data && rows.length === 0 && (
            <p className="py-6 text-[13px] text-muted" data-currency-empty="1">
              {tr(
                "Nessuna posizione in valuta diversa dalla valuta base: non c'è cambio da misurare.",
              )}
            </p>
          )}

          {data && rows.length > 0 && (
            <section aria-label={tr("Posizioni e cambio")} className="grid min-w-0 gap-2">
              <h2 className="text-[14px] font-560">{tr("Posizioni e cambio")}</h2>
              <div className="min-w-0 overflow-auto" role="region" aria-label={tr("Posizioni e cambio")} tabIndex={0}>
                <table className="w-full min-w-[720px] border-collapse text-[12px]">
                  <caption className="sr-only">{tr("Posizioni e cambio")}</caption>
                  <thead>
                    <tr className="text-left text-[10px] uppercase tracking-wide text-muted">
                      <th scope="col" className="py-2 pr-3 font-560">{tr("Posizione")}</th>
                      <th scope="col" className="py-2 pr-3 text-right font-560">{tr("Valore in valuta")}</th>
                      <th scope="col" className="py-2 pr-3 text-right font-560">
                        {tr("Valore in {code}", { code: data.base })}
                      </th>
                      <th scope="col" className="py-2 pr-3 text-right font-560">{tr("Quota")}</th>
                      <th scope="col" className="py-2 pr-3 text-right font-560">{tr("Resa in valuta")}</th>
                      <th scope="col" className="py-2 pr-3 text-right font-560">
                        {tr("Resa in {code}", { code: data.base })}
                      </th>
                      <th scope="col" className="py-2 text-right font-560">{tr("Effetto cambio")}</th>
                    </tr>
                  </thead>
                  <tbody>
                    {rows.map((row) => (
                      <tr
                        key={`${row.name}-${row.currency}`}
                        data-currency-row={row.name}
                        data-currency-row-currency={row.currency}
                        data-currency-row-fx={row.fx_effect ?? ""}
                      >
                        <th scope="row" className="py-1.5 pr-3 text-left font-normal">
                          {row.name}
                          <span className="ml-2 text-[10px] uppercase tracking-wide text-muted">
                            {row.currency} · {row.kind}
                          </span>
                        </th>
                        <td className="tnum py-1.5 pr-3 text-right">{row.native_value.text}</td>
                        <td className="tnum py-1.5 pr-3 text-right">
                          {row.base_value ? row.base_value.text : tr("non calcolato")}
                        </td>
                        <td className="tnum py-1.5 pr-3 text-right">{row.weight}</td>
                        <td className="tnum py-1.5 pr-3 text-right">
                          {row.local_return ?? tr("senza costo")}
                        </td>
                        <td className="tnum py-1.5 pr-3 text-right">
                          {row.base_return ?? tr("senza costo")}
                        </td>
                        <td className="tnum py-1.5 text-right" data-currency-row-effect={row.fx_effect ?? ""}>
                          {row.fx_effect ?? tr("non calcolabile")}
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            </section>
          )}

          {data && data.exposures.length > 0 && (
            <section aria-label={tr("Esposizione per valuta")} className="grid min-w-0 gap-2">
              <h2 className="text-[14px] font-560">{tr("Esposizione per valuta")}</h2>
              <div className="min-w-0 overflow-auto" role="region" aria-label={tr("Esposizione per valuta")} tabIndex={0}>
                <table className="w-full min-w-[560px] border-collapse text-[12px]">
                  <caption className="sr-only">{tr("Esposizione per valuta")}</caption>
                  <thead>
                    <tr className="text-left text-[10px] uppercase tracking-wide text-muted">
                      <th scope="col" className="py-2 pr-3 font-560">{tr("Valuta")}</th>
                      <th scope="col" className="py-2 pr-3 text-right font-560">
                        {tr("Valore in {code}", { code: data.base })}
                      </th>
                      <th scope="col" className="py-2 pr-3 text-right font-560">{tr("Quota")}</th>
                      <th scope="col" className="py-2 pr-3 text-right font-560">{tr("Cambio")}</th>
                      <th scope="col" className="py-2 pr-3 text-right font-560">{tr("1 anno")}</th>
                      <th scope="col" className="py-2 text-right font-560">{tr("5 anni")}</th>
                    </tr>
                  </thead>
                  <tbody>
                    {data.exposures.map((exposure) => (
                      <tr key={exposure.code} data-currency-exposure={exposure.code}>
                        <th scope="row" className="py-1.5 pr-3 text-left font-normal">{exposure.code}</th>
                        <td className="tnum py-1.5 pr-3 text-right">{exposure.value.text}</td>
                        <td className="tnum py-1.5 pr-3 text-right">{exposure.share}</td>
                        <td className="tnum py-1.5 pr-3 text-right">{exposure.rate ?? tr("assente")}</td>
                        <td className="tnum py-1.5 pr-3 text-right">{exposure.fx_1y ?? "—"}</td>
                        <td className="tnum py-1.5 text-right">{exposure.fx_5y ?? "—"}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            </section>
          )}

          {data && data.series.length > 0 && (
            <section aria-label={tr("Andamento del cambio")} className="grid min-w-0 gap-2">
              <h2 className="text-[14px] font-560">{tr("Andamento del cambio")}</h2>
              <figure className="grid gap-1" data-currency-chart="1">
                <svg
                  viewBox="0 0 100 100"
                  preserveAspectRatio="none"
                  role="img"
                  aria-label={tr(
                    "Andamento del cambio dal {from} al {to}, in {base} per una unità di valuta estera.",
                    {
                      from: String(data.first_year),
                      to: String(data.rate_year),
                      base: data.base,
                    },
                  )}
                  className="h-[180px] w-full text-ink"
                >
                  <line x1="0" y1="100" x2="100" y2="100" stroke="currentColor" strokeOpacity="0.2" strokeWidth="0.3" />
                  {data.series.map((series, index) => (
                    <polyline
                      key={series.code}
                      fill="none"
                      stroke="currentColor"
                      strokeOpacity={index === 0 ? 0.9 : 0.4}
                      strokeWidth={index === 0 ? 1.6 : 1}
                      vectorEffect="non-scaling-stroke"
                      points={points(series, top, bottom)}
                      data-currency-series={series.code}
                    />
                  ))}
                </svg>
                <figcaption className="text-[11px] text-muted">
                  {tr(
                    "Cambio in {base} per una unità: {codes}. La linea piena è {first}.",
                    {
                      base: data.base,
                      codes: data.series.map((series) => series.code).join(", "),
                      first: data.series[0]?.code ?? "",
                    },
                  )}
                </figcaption>
              </figure>
            </section>
          )}
        </div>
      </Tavola>
    </div>
  );
}

/** Pagina live: legge i cambi dal motore. */
export function Currency({ privacy }: ScreenProps) {
  const asOf = todayIso();
  const [data, setData] = useState<CurrencyDto | null>(null);
  const [busy, setBusy] = useState(false);
  const [ready, setReady] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [attempt, setAttempt] = useState(0);
  void privacy;

  useEffect(() => {
    let cancelled = false;
    setBusy(true);
    runCurrency({ as_of: asOf })
      .then((report) => {
        if (cancelled) return;
        setData(report);
        setError(null);
        setReady(true);
      })
      .catch((cause: unknown) => {
        if (cancelled) return;
        setError(cause instanceof Error ? cause.message : String(cause));
        setReady(false);
      })
      .finally(() => {
        if (!cancelled) setBusy(false);
      });
    return () => {
      cancelled = true;
    };
  }, [asOf, attempt]);

  return (
    <CurrencyView
      data={data}
      busy={busy}
      ready={ready}
      error={error}
      asOf={asOf}
      onRetry={() => setAttempt((value) => value + 1)}
    />
  );
}

/** Anteprima su fixture (storie Ladle, test SSR, matrice visiva). */
export function CurrencyPreview({ data, privacy = false }: { data: CurrencyDto; privacy?: boolean }) {
  void privacy;
  return <CurrencyView data={data} asOf="30/11/2026" embedded={false} />;
}
