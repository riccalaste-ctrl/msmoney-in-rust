import { useEffect, useState } from "react";

import type { ScreenProps } from "../App";
import type {
  EvolutionDto,
  EvolutionMilestoneDto,
  EvolutionMonthDto,
  MoneyDto,
} from "../bindings.specta";
import { Tavola } from "../components/EditorialTemplates";
import { Money } from "../components/Money";
import { evolutionReport } from "../lib/backend";
import {
  formatDate,
  formatMonthShort,
  formatMonthYear,
  formatPercent,
} from "../lib/format";
import { tr } from "../lib/i18n";

function errorText(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

/** Quota grezza del motore (frazione 0–1) in percento; assente se Δnet = 0. */
function shareText(share: string | null): string {
  if (share === null) return "—";
  const value = Number(share);
  return Number.isFinite(value) ? formatPercent(value, undefined, 1) : "—";
}

/** Variazione totale in percento, con segno; assente se il netto iniziale è zero. */
function totalChangeText(data: EvolutionDto | null): string {
  if (!data || data.total_change_percent === null) return "—";
  const value = Number(data.total_change_percent);
  if (!Number.isFinite(value)) return "—";
  const text = formatPercent(value, undefined, 2);
  return data.total_change.minor > 0 ? `+${text}` : text;
}

function ComponentCell({
  value,
  share,
  privacy,
}: {
  value: MoneyDto;
  share: string | null;
  privacy: boolean;
}) {
  return (
    <td className="tnum text-right text-[12px]">
      <Money value={value} privacy={privacy} tone="signed" />
      <span className="block text-[11px] text-muted">{shareText(share)}</span>
    </td>
  );
}

function MonthRow({ row, privacy }: { row: EvolutionMonthDto; privacy: boolean }) {
  return (
    <tr
      data-evolution-month={row.month}
      data-evolution-net-minor={row.net_end.minor}
      data-evolution-delta-minor={row.delta_net.minor}
      data-evolution-savings-minor={row.savings.minor}
      data-evolution-market-minor={row.market.minor}
      data-evolution-fx-minor={row.fx.minor}
      data-evolution-revaluations-minor={row.revaluations.minor}
      data-evolution-residual-minor={row.residual.minor}
      data-evolution-savings-share={row.savings_share ?? ""}
      data-evolution-market-share={row.market_share ?? ""}
      data-evolution-fx-share={row.fx_share ?? ""}
      data-evolution-revaluations-share={row.revaluations_share ?? ""}
    >
      <th scope="row" className="whitespace-nowrap text-left font-normal">
        {formatMonthShort(row.end)}
      </th>
      <td className="tnum text-right text-[12px]">
        <Money value={row.net_end} privacy={privacy} />
      </td>
      <td className="tnum text-right text-[12px]">
        <Money value={row.delta_net} privacy={privacy} tone="signed" />
      </td>
      <ComponentCell value={row.savings} share={row.savings_share} privacy={privacy} />
      <ComponentCell value={row.market} share={row.market_share} privacy={privacy} />
      <ComponentCell value={row.fx} share={row.fx_share} privacy={privacy} />
      <ComponentCell
        value={row.revaluations}
        share={row.revaluations_share}
        privacy={privacy}
      />
      <td className="tnum text-right text-[12px]">
        <Money value={row.residual} privacy={privacy} tone="signed" />
      </td>
    </tr>
  );
}

function MilestonesList({
  milestones,
  privacy,
}: {
  milestones: EvolutionMilestoneDto[];
  privacy: boolean;
}) {
  if (milestones.length === 0) {
    return (
      <p className="text-[12px] text-muted" data-evolution-milestones-empty="1">
        {tr("Nessuna pietra miliare superata nel periodo.")}
      </p>
    );
  }
  return (
    <ul className="grid gap-2 text-[12px]">
      {milestones.map((milestone) => (
        <li
          key={milestone.threshold.minor}
          data-evolution-milestone={milestone.threshold.minor}
          data-evolution-milestone-month={milestone.month}
          data-evolution-milestone-net-minor={milestone.net.minor}
          className="flex flex-wrap items-baseline gap-x-2"
        >
          <span className="tnum font-560">
            <Money value={milestone.threshold} privacy={privacy} />
          </span>
          <span className="text-muted">
            {formatMonthYear(milestone.reached_on)} · {tr("Patrimonio")}{" "}
            <Money value={milestone.net} privacy={privacy} />
          </span>
        </li>
      ))}
    </ul>
  );
}

/**
 * PAT-2 — Evoluzione, template T1.
 *
 * Serie mensile, scomposizione, totali, pietre miliari e massimo storico
 * arrivano da `POST /api/wealth/evolution` (motore); l'interfaccia
 * formatta soltanto. Il residuo è esposto in ogni riga e nei totali, mai
 * nascosto né assorbito in una componente.
 */
export function Evolution({ period, privacy }: Pick<ScreenProps, "period" | "privacy">) {
  const asOf = period.end;
  const [data, setData] = useState<EvolutionDto | null>(null);
  const [busy, setBusy] = useState(false);
  const [ready, setReady] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [attempt, setAttempt] = useState(0);

  useEffect(() => {
    let cancelled = false;
    setBusy(true);
    void evolutionReport({ as_of: asOf })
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
    <EvolutionView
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

function EvolutionView({
  data,
  privacy,
  busy,
  ready,
  error,
  asOf,
  onRetry,
}: {
  data: EvolutionDto | null;
  privacy: boolean;
  busy: boolean;
  ready: boolean;
  error: string | null;
  asOf: string;
  onRetry: () => void;
}) {
  const residualNote = data && data.totals.residual.minor !== 0;
  return (
    <Tavola
      embedded
      title={tr("Evoluzione")}
      question={tr("Come è cresciuto il patrimonio e perché?")}
      period={formatDate(data?.as_of ?? asOf)}
      margin={
        <div
          role="region"
          tabIndex={0}
          className="grid max-h-[calc(100vh-290px)] content-start gap-3 overflow-auto pr-1"
          aria-label={tr("Come si calcola l'evoluzione")}
        >
          <div>
            <h2 className="label">{tr("Regola")}</h2>
            <p className="mt-1 text-[11px] leading-relaxed text-muted" data-evolution-rule>
              {data?.rule ?? "—"}
            </p>
          </div>
          <div>
            <h2 className="label">{tr("Finestra")}</h2>
            <dl className="mt-1 grid gap-1 text-[11px] leading-relaxed text-muted">
              <div className="flex justify-between gap-2">
                <dt>{tr("Mesi mostrati")}</dt>
                <dd className="tnum" data-evolution-window-months={data?.window_months ?? 0}>
                  {data ? String(data.window_months) : "—"}
                </dd>
              </div>
            </dl>
          </div>
          {data && data.missing.length > 0 && (
            <div data-evolution-missing>
              <h2 className="label">{tr("Dati mancanti")}</h2>
              <ul className="mt-1 list-disc pl-4 text-[11px] leading-relaxed text-muted">
                {data.missing.map((line) => (
                  <li key={line}>{line}</li>
                ))}
              </ul>
            </div>
          )}
        </div>
      }
    >
      <div
        data-evolution-ready={ready ? "1" : "0"}
        data-evolution-busy={busy ? "1" : "0"}
        data-evolution-as-of={data?.as_of ?? asOf}
        data-evolution-start-minor={String(data?.starting_net.minor ?? 0)}
        data-evolution-end-minor={String(data?.ending_net.minor ?? 0)}
        data-evolution-change-minor={String(data?.total_change.minor ?? 0)}
        data-evolution-change-percent={data?.total_change_percent ?? ""}
        data-evolution-months={String(data?.months.length ?? 0)}
        data-evolution-max-minor={String(data?.max_net.minor ?? 0)}
        data-evolution-max-on={data?.max_on ?? ""}
        data-evolution-milestones={String(data?.milestones.length ?? 0)}
        data-evolution-empty={data?.empty ? "1" : "0"}
        data-evolution-totals-savings-minor={String(data?.totals.savings.minor ?? 0)}
        data-evolution-totals-market-minor={String(data?.totals.market.minor ?? 0)}
        data-evolution-totals-fx-minor={String(data?.totals.fx.minor ?? 0)}
        data-evolution-totals-revaluations-minor={String(data?.totals.revaluations.minor ?? 0)}
        data-evolution-totals-delta-minor={String(data?.totals.delta_net.minor ?? 0)}
        data-evolution-totals-residual-minor={String(data?.totals.residual.minor ?? 0)}
        className="grid max-h-[calc(100vh-290px)] content-start gap-5 overflow-auto pr-1"
        role="region"
        aria-label={tr("Evoluzione")}
        tabIndex={0}
      >
        {error && (
          <div role="alert" className="grid gap-2 text-[12px] text-neg">
            <span>{tr("Evoluzione non calcolata: {message}", { message: error })}</span>
            <button type="button" className="btn h-7 w-fit text-[11px]" onClick={onRetry}>
              {tr("Riprova")}
            </button>
          </div>
        )}

        {data?.empty && (
          <p className="text-[12px] text-muted" data-evolution-empty-note="1">
            {tr("Nessun dato nel periodo: l'evoluzione è vuota.")}
          </p>
        )}

        <section aria-label={tr("Cifre d'apertura")} className="grid gap-3 border-b border-line pb-4">
          <div className="grid grid-cols-2 gap-4 md:grid-cols-4">
            <div>
              <span className="label">{tr("Patrimonio iniziale")}</span>
              <span
                className="tnum mt-1 block font-serif text-[28px] leading-none"
                data-evolution-start={data?.starting_net.minor ?? ""}
              >
                {data ? <Money value={data.starting_net} privacy={privacy} /> : "—"}
              </span>
            </div>
            <div>
              <span className="label">{tr("Patrimonio finale")}</span>
              <span
                className="tnum mt-1 block font-serif text-[28px] leading-none"
                data-evolution-end={data?.ending_net.minor ?? ""}
              >
                {data ? <Money value={data.ending_net} privacy={privacy} /> : "—"}
              </span>
            </div>
            <div>
              <span className="label">{tr("Variazione totale")}</span>
              <span
                className="tnum mt-1 block font-serif text-[28px] leading-none"
                data-evolution-change={data?.total_change.minor ?? ""}
              >
                {data ? (
                  <Money value={data.total_change} privacy={privacy} tone="signed" />
                ) : (
                  "—"
                )}
              </span>
              <span className="tnum mt-1 block text-[12px] text-muted">
                {totalChangeText(data)}
              </span>
            </div>
            <div>
              <span className="label">{tr("Massimo storico")}</span>
              <span
                className="tnum mt-1 block font-serif text-[28px] leading-none"
                data-evolution-max={data?.max_net.minor ?? ""}
              >
                {data ? <Money value={data.max_net} privacy={privacy} /> : "—"}
              </span>
              <span className="tnum mt-1 block text-[12px] text-muted">
                {data ? formatDate(data.max_on) : "—"}
              </span>
            </div>
          </div>
        </section>

        {data && !data.empty && (
          <section aria-label={tr("Tavola mensile")} className="grid gap-2 border-b border-line pb-4">
            <h2 className="text-[14px] font-560">{tr("Tavola mensile")}</h2>
            <div
              className="overflow-auto"
              role="region"
              aria-label={tr("Tavola mensile")}
              tabIndex={0}
            >
              <table className="grid" aria-label={tr("Tavola mensile")}>
                <caption className="sr-only">{tr("Tavola mensile")}</caption>
                <thead>
                  <tr>
                    <th className="text-left">{tr("Mese")}</th>
                    <th className="text-right">{tr("Patrimonio netto")}</th>
                    <th className="text-right">{tr("Variazione netta")}</th>
                    <th className="text-right">{tr("Risparmio")}</th>
                    <th className="text-right">{tr("Mercato")}</th>
                    <th className="text-right">{tr("Cambio")}</th>
                    <th className="text-right">{tr("Rivalutazioni")}</th>
                    <th className="text-right">{tr("Residuo")}</th>
                  </tr>
                </thead>
                <tbody>
                  {data.months.map((row) => (
                    <MonthRow key={row.month} row={row} privacy={privacy} />
                  ))}
                </tbody>
                <tfoot>
                  <tr
                    data-evolution-totals-row="1"
                    data-evolution-totals-savings={data.totals.savings.minor}
                    data-evolution-totals-market={data.totals.market.minor}
                    data-evolution-totals-fx={data.totals.fx.minor}
                    data-evolution-totals-revaluations={data.totals.revaluations.minor}
                    data-evolution-totals-delta={data.totals.delta_net.minor}
                    data-evolution-totals-residual={data.totals.residual.minor}
                  >
                    <th scope="row" className="text-left font-normal">
                      {tr("Totali di periodo")}
                    </th>
                    <td className="tnum text-right text-[12px]">
                      <Money value={data.ending_net} privacy={privacy} />
                    </td>
                    <td className="tnum text-right text-[12px]">
                      <Money value={data.totals.delta_net} privacy={privacy} tone="signed" />
                    </td>
                    <ComponentCell
                      value={data.totals.savings}
                      share={data.totals.savings_share}
                      privacy={privacy}
                    />
                    <ComponentCell
                      value={data.totals.market}
                      share={data.totals.market_share}
                      privacy={privacy}
                    />
                    <ComponentCell
                      value={data.totals.fx}
                      share={data.totals.fx_share}
                      privacy={privacy}
                    />
                    <ComponentCell
                      value={data.totals.revaluations}
                      share={data.totals.revaluations_share}
                      privacy={privacy}
                    />
                    <td className="tnum text-right text-[12px]">
                      <Money value={data.totals.residual} privacy={privacy} tone="signed" />
                    </td>
                  </tr>
                </tfoot>
              </table>
            </div>
            <p className="text-[12px] text-muted" data-evolution-shares-note="1">
              {tr("Le percentuali sono quote della variazione netta del mese.")}
            </p>
            {residualNote && (
              <p className="text-[12px] text-warn" data-evolution-residual-note="1">
                {tr("Residuo diverso da zero: dati incompleti.")}
              </p>
            )}
          </section>
        )}

        <section aria-label={tr("Pietre miliari")} className="grid gap-2">
          <h2 className="text-[14px] font-560">{tr("Pietre miliari")}</h2>
          {data ? (
            <MilestonesList milestones={data.milestones} privacy={privacy} />
          ) : (
            <p className="text-[12px] text-muted">—</p>
          )}
        </section>
      </div>
      <footer className="ed-status flex flex-wrap items-center justify-between gap-2">
        <span className="text-[11px] text-muted">
          {tr("Patrimonio finale")}:{" "}
          {data ? <Money value={data.ending_net} privacy={privacy} /> : "—"}
        </span>
        <span className="tnum text-[11px] text-muted">
          {tr("Variazione totale")}:{" "}
          {data ? <Money value={data.total_change} privacy={privacy} tone="signed" /> : "—"} ·{" "}
          {totalChangeText(data)}
        </span>
      </footer>
    </Tavola>
  );
}

/** Anteprima per Ladle e per la matrice visuale: dati già calcolati. */
export function EvolutionPreview({
  data,
  privacy = false,
  error = null,
}: {
  data: EvolutionDto;
  privacy?: boolean;
  /** Solo per i test statici: mostra lo stato d'errore con Riprova. */
  error?: string | null;
}) {
  return (
    <EvolutionView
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
