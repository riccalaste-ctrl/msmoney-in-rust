import { useEffect, useRef, useState } from "react";

import type { ScreenProps } from "../App";
import type { CostsDto, CostLineDto } from "../bindings.specta";
import { Tavola } from "../components/EditorialTemplates";
import { Money } from "../components/Money";
import { costsReport } from "../lib/backend";
import {
  formatDate,
  formatNumber,
  formatPercent,
  formatPercentText,
  parseLocalizedNumber,
} from "../lib/format";
import { tr } from "../lib/i18n";

function errorText(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

/** Frazione grezza del motore (TER, costo annuo, aliquota del bollo). */
function fraction(text: string | null, digits = 2): string {
  if (text === null) return "—";
  const value = Number(text);
  return Number.isFinite(value) ? formatPercent(value, undefined, digits) : "—";
}

/** Percentuale già formattata dal motore («63,0%»), riallineata alla lingua. */
function serverPercent(text: string): string {
  return formatPercentText(text);
}

function stampDutyStatusLabel(status: string): string {
  if (status === "verified") return tr("Verificata");
  if (status === "unverified") return tr("Non verificata");
  return tr("Assente");
}

/**
 * Converte l'ipotesi digitata dall'utente nel testo atteso dall'API.
 * Il rendimento lordo è inserito in percento («5» = 5 %) e diventa frazione
 * («0.05»); il versamento annuo è un importo in testo. Nessun calcolo
 * finanziario qui: solo normalizzazione dell'input, il resto è nel motore.
 */
function toRequest(
  grossPercent: string,
  contribution: string,
): { gross_return: string; annual_contribution: string } | string {
  const grossTrimmed = grossPercent.trim();
  let grossReturn = "";
  if (grossTrimmed !== "") {
    const percent = parseLocalizedNumber(grossTrimmed);
    if (percent === null || percent <= -100 || percent > 1000) {
      return tr("Il rendimento lordo deve essere maggiore di -100% e al massimo 1000%.");
    }
    grossReturn = String(percent / 100);
  }
  const contributionTrimmed = contribution.trim();
  let annualContribution = "0";
  if (contributionTrimmed !== "") {
    const amount = parseLocalizedNumber(contributionTrimmed);
    if (amount === null || amount < 0) {
      return tr("Il versamento annuo deve essere un importo non negativo.");
    }
    annualContribution = String(amount);
  }
  return { gross_return: grossReturn, annual_contribution: annualContribution };
}

/**
 * INV-7 — Costi, template T1.
 *
 * TER, commissioni, bollo e impatto composto arrivano da `POST /api/costs`
 * (motore degli investimenti); l'interfaccia formatta soltanto. Il
 * rendimento lordo è un'ipotesi scelta dall'utente, senza default: se è
 * vuoto, la sezione impatto composto resta assente con la spiegazione del
 * motore. Il versamento annuo ha default 0 €.
 */
export function Costs({ period, privacy }: Pick<ScreenProps, "period" | "privacy">) {
  const asOf = period.end;
  const [data, setData] = useState<CostsDto | null>(null);
  const [busy, setBusy] = useState(false);
  const [ready, setReady] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [formError, setFormError] = useState<string | null>(null);
  const [attempt, setAttempt] = useState(0);
  const [grossReturn, setGrossReturn] = useState("");
  const [contribution, setContribution] = useState("0");
  const inputsRef = useRef({ gross: "", contribution: "0" });
  inputsRef.current = { gross: grossReturn, contribution };

  useEffect(() => {
    let cancelled = false;
    const request = toRequest(inputsRef.current.gross, inputsRef.current.contribution);
    if (typeof request === "string") {
      setFormError(request);
      setBusy(false);
      setReady(true);
      return;
    }
    setBusy(true);
    void costsReport({ as_of: asOf, ...request })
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

  const apply = () => {
    setFormError(null);
    setAttempt((value) => value + 1);
  };

  return (
    <CostsView
      data={data}
      privacy={privacy}
      busy={busy}
      ready={ready}
      error={error}
      formError={formError}
      asOf={asOf}
      grossReturn={grossReturn}
      contribution={contribution}
      onGrossReturn={setGrossReturn}
      onContribution={setContribution}
      onApply={apply}
      onRetry={() => setAttempt((value) => value + 1)}
    />
  );
}

function CostLinesTable({ lines, privacy }: { lines: CostLineDto[]; privacy: boolean }) {
  return (
    <div className="overflow-auto" role="region" aria-label={tr("Tavola dei costi")} tabIndex={0}>
      <table className="grid" aria-label={tr("Tavola dei costi")}>
        <caption className="sr-only">{tr("Tavola dei costi")}</caption>
        <thead>
          <tr>
            <th className="text-left">{tr("Strumento")}</th>
            <th className="text-right">{tr("Valore")}</th>
            <th className="text-right">{tr("TER")}</th>
            <th className="text-right">{tr("Costo TER")}</th>
            <th className="text-left">{tr("Coperto")}</th>
          </tr>
        </thead>
        <tbody>
          {lines.map((line) => (
            <tr
              key={line.name}
              data-costs-line={line.name}
              data-costs-covered={line.covered ? "1" : "0"}
              data-costs-value-minor={line.value.minor}
              data-costs-ter={line.ter ?? ""}
              data-costs-annual-minor={line.annual_cost ? String(line.annual_cost.minor) : ""}
            >
              <th scope="row" className="text-left font-normal">
                {line.name}
              </th>
              <td className="tnum text-right text-[12px]">
                <Money value={line.value} privacy={privacy} />
              </td>
              <td className="tnum text-right text-[12px]">{fraction(line.ter)}</td>
              <td className="tnum text-right text-[12px]">
                {line.annual_cost ? <Money value={line.annual_cost} privacy={privacy} /> : "—"}
              </td>
              <td className="whitespace-nowrap text-[12px]">
                {line.covered ? tr("Sì") : tr("No")}
              </td>
            </tr>
          ))}
          {lines.length === 0 && (
            <tr>
              <td colSpan={5} className="text-[12px] text-muted">
                {tr("Nessuna posizione in portafoglio alla data.")}
              </td>
            </tr>
          )}
        </tbody>
      </table>
    </div>
  );
}

function HypothesesForm({
  grossReturn,
  contribution,
  error,
  onGrossReturn,
  onContribution,
  onApply,
}: {
  grossReturn: string;
  contribution: string;
  error: string | null;
  onGrossReturn: (value: string) => void;
  onContribution: (value: string) => void;
  onApply: () => void;
}) {
  return (
    <form
      className="grid gap-2"
      data-costs-form="1"
      onSubmit={(event) => {
        event.preventDefault();
        onApply();
      }}
    >
      <h2 className="label">{tr("Ipotesi")}</h2>
      <label>
        <span className="label">{tr("Rendimento lordo")} %</span>
        <input
          className="field mt-1 h-8 w-full text-[12px]"
          value={grossReturn}
          onChange={(event) => onGrossReturn(event.target.value)}
          inputMode="decimal"
          aria-label={tr("Rendimento lordo")}
          data-costs-gross-return
        />
      </label>
      <label>
        <span className="label">{tr("Versamento annuo")} €</span>
        <input
          className="field mt-1 h-8 w-full text-[12px]"
          value={contribution}
          onChange={(event) => onContribution(event.target.value)}
          inputMode="decimal"
          aria-label={tr("Versamento annuo")}
          data-costs-contribution
        />
      </label>
      <button type="submit" className="btn h-7 w-fit text-[11px]" data-costs-apply>
        {tr("Aggiorna ipotesi")}
      </button>
      {error && (
        <p role="alert" className="text-[11px] text-neg" data-costs-form-error>
          {error}
        </p>
      )}
    </form>
  );
}

function CostsView({
  data,
  privacy,
  busy,
  ready,
  error,
  formError,
  asOf,
  grossReturn,
  contribution,
  onGrossReturn,
  onContribution,
  onApply,
  onRetry,
}: {
  data: CostsDto | null;
  privacy: boolean;
  busy: boolean;
  ready: boolean;
  error: string | null;
  formError: string | null;
  asOf: string;
  grossReturn: string;
  contribution: string;
  onGrossReturn: (value: string) => void;
  onContribution: (value: string) => void;
  onApply: () => void;
  onRetry: () => void;
}) {
  const uncoveredMinor = data?.uncovered_value.minor ?? 0;
  const stampDutyIncluded = data?.stamp_duty !== null && data?.stamp_duty !== undefined;
  return (
    <Tavola
      embedded
      title={tr("Costi")}
      question={tr("Quanto mi costa investire?")}
      period={`${formatDate(data?.as_of ?? asOf)} · ${tr("Copertura TER")}: ${
        data ? serverPercent(data.coverage) : "—"
      }`}
      margin={
        <div
          role="region"
          tabIndex={0}
          className="grid max-h-[calc(100vh-290px)] content-start gap-3 overflow-auto pr-1"
          aria-label={tr("Come si calcolano i costi")}
        >
          <div>
            <h2 className="label">{tr("Regola")}</h2>
            <p className="mt-1 text-[11px] leading-relaxed text-muted" data-costs-rule>
              {data?.rule ?? "—"}
            </p>
          </div>
          <div>
            <h2 className="label">{tr("Ipotesi applicate")}</h2>
            <dl className="mt-1 grid gap-1 text-[11px] leading-relaxed text-muted">
              <div className="flex justify-between gap-2">
                <dt>{tr("Valore iniziale")}</dt>
                <dd className="tnum">
                  {data ? <Money value={data.total_value} privacy={privacy} /> : "—"}
                </dd>
              </div>
              <div className="flex justify-between gap-2">
                <dt>{tr("Versamento annuo")}</dt>
                <dd className="tnum" data-costs-applied-contribution={contribution}>
                  {contribution.trim() === "" ? "0 €" : `${contribution} €`}
                </dd>
              </div>
              <div className="flex justify-between gap-2">
                <dt>{tr("Rendimento lordo")}</dt>
                <dd className="tnum" data-costs-applied-gross-return={grossReturn}>
                  {grossReturn.trim() === "" ? tr("non scelto") : `${grossReturn} %`}
                </dd>
              </div>
              <div className="flex justify-between gap-2">
                <dt>{tr("Costo annuo")}</dt>
                <dd className="tnum">{fraction(data?.annual_cost_rate ?? null)}</dd>
              </div>
              <div className="flex justify-between gap-2">
                <dt>{tr("Bollo")}</dt>
                <dd>{stampDutyIncluded ? tr("Bollo incluso") : tr("Bollo escluso")}</dd>
              </div>
            </dl>
          </div>
          {data && data.missing.length > 0 && (
            <div data-costs-missing>
              <h2 className="label">{tr("Dati mancanti")}</h2>
              <ul className="mt-1 list-disc pl-4 text-[11px] leading-relaxed text-muted">
                {data.missing.map((line) => (
                  <li key={line}>{line}</li>
                ))}
              </ul>
            </div>
          )}
          <HypothesesForm
            grossReturn={grossReturn}
            contribution={contribution}
            error={formError}
            onGrossReturn={onGrossReturn}
            onContribution={onContribution}
            onApply={onApply}
          />
        </div>
      }
    >
      <div
        data-costs-ready={ready ? "1" : "0"}
        data-costs-busy={busy ? "1" : "0"}
        data-costs-as-of={data?.as_of ?? asOf}
        data-costs-ter-minor={String(data?.ter_annual_cost.minor ?? 0)}
        data-costs-fees-minor={String(data?.fees_annual.minor ?? 0)}
        data-costs-stamp-minor={data?.stamp_duty ? String(data.stamp_duty.minor) : ""}
        data-costs-total-minor={String(data?.total_annual_cost.minor ?? 0)}
        data-costs-total-partial={data?.total_is_partial ? "1" : "0"}
        data-costs-coverage={data?.coverage ?? ""}
        data-costs-lines={String(data?.lines.length ?? 0)}
        data-costs-impact={String(data?.impact.length ?? 0)}
        className="grid max-h-[calc(100vh-290px)] content-start gap-5 overflow-auto pr-1"
        role="region"
        aria-label={tr("Costi")}
        tabIndex={0}
      >
        {error && (
          <div role="alert" className="grid gap-2 text-[12px] text-neg">
            <span>{tr("Costi non calcolati: {message}", { message: error })}</span>
            <button type="button" className="btn h-7 w-fit text-[11px]" onClick={onRetry}>
              {tr("Riprova")}
            </button>
          </div>
        )}

        {data?.empty && (
          <p className="text-[12px] text-muted" data-costs-empty="1">
            {data.empty}
          </p>
        )}

        <section aria-label={tr("Costo annuo noto")} className="grid gap-3 border-b border-line pb-4">
          <div className="grid grid-cols-2 gap-4 md:grid-cols-4">
            <div>
              <span className="label">{tr("Costo TER annuo")}</span>
              <span
                className="tnum mt-1 block font-serif text-[28px] leading-none"
                data-costs-ter={data?.ter_annual_cost.minor ?? ""}
              >
                {data ? <Money value={data.ter_annual_cost} privacy={privacy} /> : "—"}
              </span>
            </div>
            <div>
              <span className="label">{tr("Commissioni annue note")}</span>
              <span
                className="tnum mt-1 block font-serif text-[28px] leading-none"
                data-costs-fees={data?.fees_annual.minor ?? ""}
              >
                {data ? <Money value={data.fees_annual} privacy={privacy} /> : "—"}
              </span>
            </div>
            <div>
              <span className="label">{tr("Bollo annuo")}</span>
              <span
                className="tnum mt-1 block font-serif text-[28px] leading-none"
                data-costs-stamp={data?.stamp_duty ? String(data.stamp_duty.minor) : ""}
              >
                {data?.stamp_duty ? (
                  <Money value={data.stamp_duty} privacy={privacy} />
                ) : (
                  tr("non disponibile")
                )}
              </span>
            </div>
            <div>
              <span className="label">{tr("Costo totale annuo noto")}</span>
              <span
                className="tnum mt-1 block font-serif text-[28px] leading-none"
                data-costs-total={data?.total_annual_cost.minor ?? ""}
              >
                {data ? <Money value={data.total_annual_cost} privacy={privacy} /> : "—"}
              </span>
              {data?.total_is_partial && (
                <span className="mt-1 block text-[11px] text-warn" data-costs-total-partial-note="1">
                  {tr("Parziale")}
                </span>
              )}
            </div>
          </div>

          <dl className="grid grid-cols-2 gap-x-6 gap-y-2 text-[12px] md:grid-cols-3">
            <div>
              <dt className="label">{tr("TER medio ponderato")}</dt>
              <dd className="tnum mt-0.5" data-costs-ter-weighted={data?.ter_weighted ?? ""}>
                {data?.ter_weighted ? serverPercent(data.ter_weighted) : "—"}
              </dd>
            </div>
            <div>
              <dt className="label">{tr("Copertura TER")}</dt>
              <dd className="tnum mt-0.5">{data ? serverPercent(data.coverage) : "—"}</dd>
            </div>
            <div>
              <dt className="label">{tr("Valore non coperto")}</dt>
              <dd className="mt-0.5">
                {data ? <Money value={data.uncovered_value} privacy={privacy} /> : "—"}
              </dd>
            </div>
            <div>
              <dt className="label">{tr("Costo annuo")}</dt>
              <dd className="tnum mt-0.5">{fraction(data?.annual_cost_rate ?? null)}</dd>
            </div>
          </dl>

          {data && data.total_is_partial && (
            <p className="text-[12px] text-warn" data-costs-partial-note="1">
              {tr("Il costo totale annuo è parziale: il bollo non è disponibile.")}
            </p>
          )}
          {data && uncoveredMinor > 0 && (
            <p className="text-[12px] text-muted" data-costs-uncovered-note="1">
              {tr("Il costo reale è almeno {total}; la parte non coperta è ignota.", {
                total: privacy ? "•••••" : data.total_annual_cost.text,
              })}
            </p>
          )}
        </section>

        <section aria-label={tr("Tavola dei costi")} className="grid gap-2 border-b border-line pb-4">
          <h2 className="text-[14px] font-560">{tr("Tavola dei costi")}</h2>
          <CostLinesTable lines={data?.lines ?? []} privacy={privacy} />
          {data && (
            <p className="text-[12px] text-muted" data-costs-coverage-note="1">
              {tr("Copertura TER")}: {serverPercent(data.coverage)} · {tr("Valore non coperto")}:{" "}
              <Money value={data.uncovered_value} privacy={privacy} />
            </p>
          )}
        </section>

        <section aria-label={tr("Commissioni")} className="grid gap-2 border-b border-line pb-4">
          <h2 className="text-[14px] font-560">{tr("Commissioni")}</h2>
          <dl className="grid grid-cols-2 gap-x-6 gap-y-2 text-[12px] md:grid-cols-3">
            <div>
              <dt className="label">{tr("Commissioni annue note")}</dt>
              <dd className="mt-0.5">
                {data ? <Money value={data.fees_annual} privacy={privacy} /> : "—"}
              </dd>
            </div>
            <div>
              <dt className="label">{tr("Periodo")}</dt>
              <dd
                className="tnum mt-0.5"
                data-costs-fees-start={data?.fees_period_start ?? ""}
                data-costs-fees-end={data?.fees_period_end ?? ""}
              >
                {data
                  ? `${formatDate(data.fees_period_start)} – ${formatDate(data.fees_period_end)}`
                  : "—"}
              </dd>
            </div>
            <div>
              <dt className="label">{tr("Operazioni")}</dt>
              <dd className="tnum mt-0.5" data-costs-fees-operations={String(data?.fees_operations ?? 0)}>
                {data ? formatNumber(data.fees_operations, undefined, 0) : "—"}
              </dd>
            </div>
          </dl>
        </section>

        <section aria-label={tr("Bollo")} className="grid gap-2 border-b border-line pb-4">
          <h2 className="text-[14px] font-560">{tr("Bollo")}</h2>
          <dl className="grid grid-cols-2 gap-x-6 gap-y-2 text-[12px] md:grid-cols-3">
            <div>
              <dt className="label">{tr("Base")}</dt>
              <dd className="mt-0.5">
                {data ? <Money value={data.stamp_duty_base} privacy={privacy} /> : "—"}
              </dd>
            </div>
            <div>
              <dt className="label">{tr("Aliquota")}</dt>
              <dd className="tnum mt-0.5" data-costs-stamp-rate={data?.stamp_duty_rate ?? ""}>
                {fraction(data?.stamp_duty_rate ?? null)}
              </dd>
            </div>
            <div>
              <dt className="label">{tr("Stato")}</dt>
              <dd className="mt-0.5" data-costs-stamp-status={data?.stamp_duty_status ?? ""}>
                {data ? stampDutyStatusLabel(data.stamp_duty_status) : "—"}
              </dd>
            </div>
            <div>
              <dt className="label">{tr("Bollo annuo")}</dt>
              <dd className="mt-0.5">
                {data?.stamp_duty ? (
                  <Money value={data.stamp_duty} privacy={privacy} />
                ) : (
                  tr("non disponibile")
                )}
              </dd>
            </div>
          </dl>
        </section>

        <section aria-label={tr("Impatto composto")} className="grid gap-2">
          <h2 className="text-[14px] font-560">{tr("Impatto composto")}</h2>
          <p className="text-[11px] text-muted" data-costs-scenario="1">
            {tr("Scenario simulato, non previsione")}
          </p>
          {data && data.impact.length > 0 ? (
            <div
              className="overflow-auto"
              role="region"
              aria-label={tr("Impatto composto")}
              tabIndex={0}
            >
              <table className="grid" aria-label={tr("Impatto composto")}>
                <caption className="sr-only">{tr("Impatto composto")}</caption>
                <thead>
                  <tr>
                    <th className="text-left">{tr("Orizzonte")}</th>
                    <th className="text-right">{tr("Valore finale lordo")}</th>
                    <th className="text-right">{tr("Valore finale netto")}</th>
                    <th className="text-right">{tr("Costo composto")}</th>
                    <th className="text-right">{tr("Costo semplice cumulato")}</th>
                  </tr>
                </thead>
                <tbody>
                  {data.impact.map((point) => (
                    <tr
                      key={point.years}
                      data-costs-impact-row={point.years}
                      data-costs-gross-minor={point.gross_final.minor}
                      data-costs-net-minor={point.net_final.minor}
                      data-costs-drag-minor={point.drag.minor}
                      data-costs-simple-minor={point.simple_cumulative_cost.minor}
                    >
                      <th scope="row" className="text-left font-normal">
                        {formatNumber(point.years, undefined, 0)} {tr("anni")}
                      </th>
                      <td className="tnum text-right text-[12px]">
                        <Money value={point.gross_final} privacy={privacy} />
                      </td>
                      <td className="tnum text-right text-[12px]">
                        <Money value={point.net_final} privacy={privacy} />
                      </td>
                      <td className="tnum text-right text-[12px]">
                        <Money value={point.drag} privacy={privacy} />
                      </td>
                      <td className="tnum text-right text-[12px]">
                        <Money value={point.simple_cumulative_cost} privacy={privacy} />
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          ) : (
            <p className="text-[12px] text-muted" data-costs-impact-absent="1">
              {data?.impact_absent_reason ?? tr("Impatto composto non disponibile.")}
            </p>
          )}
        </section>
      </div>
      <footer className="ed-status flex flex-wrap items-center justify-between gap-2">
        <span className="text-[11px] text-muted">
          {tr("Patrimonio")}: {data ? <Money value={data.total_value} privacy={privacy} /> : "—"}
        </span>
        <span className="tnum text-[11px] text-muted">
          {tr("Costo totale annuo noto")}:{" "}
          {data ? <Money value={data.total_annual_cost} privacy={privacy} /> : "—"}
          {data?.total_is_partial ? ` · ${tr("Parziale")}` : ""}
        </span>
      </footer>
    </Tavola>
  );
}

/** Anteprima per Ladle e per la matrice visuale: dati già calcolati. */
export function CostsPreview({
  data,
  privacy = false,
}: {
  data: CostsDto;
  privacy?: boolean;
}) {
  return (
    <CostsView
      data={data}
      privacy={privacy}
      busy={false}
      ready
      error={null}
      formError={null}
      asOf={data.as_of}
      grossReturn="5"
      contribution="0"
      onGrossReturn={() => undefined}
      onContribution={() => undefined}
      onApply={() => undefined}
      onRetry={() => undefined}
    />
  );
}
