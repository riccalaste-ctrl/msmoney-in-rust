import { useEffect, useState } from "react";

import type { ScreenProps } from "../App";
import type { PolicySaveRequest, RiskDto, RiskCoverageDto } from "../bindings.specta";
import { Tavola } from "../components/EditorialTemplates";
import { Money } from "../components/Money";
import { riskPolicyDelete, riskPolicySave, riskReport } from "../lib/backend";
import { formatDate, formatDecimalText, formatNumber, formatPercent } from "../lib/format";
import { tr } from "../lib/i18n";

function errorText(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

/** Frazione grezza del motore (rendimento, volatilità, drawdown). */
function fraction(text: string | null, digits = 1): string {
  if (text === null) return "—";
  const value = Number(text);
  return Number.isFinite(value) ? formatPercent(value, undefined, digits) : "—";
}

/** Numero grezzo non percentuale: Sharpe, HHI, numero effettivo. */
function decimal(text: string | null, digits = 4): string {
  if (text === null) return "—";
  return formatDecimalText(text, undefined, digits);
}

function barWidth(weight: string): string {
  const value = Number(weight);
  if (!Number.isFinite(value)) return "0%";
  return `${Math.min(100, Math.max(0, value * 100))}%`;
}

function statusLabel(status: string): string {
  if (status === "coperto") return tr("Coperto");
  if (status === "parziale") return tr("Parziale");
  return tr("Scoperto");
}

function statusTone(status: string): string {
  if (status === "coperto") return "text-pos";
  if (status === "parziale") return "text-warn";
  return "text-neg";
}

/**
 * INV-6 — Rischio, template T1.
 *
 * Misure di mercato e concentrazione arrivano da `POST /api/risk` (motore
 * degli investimenti); la copertura viene dai bisogni calcolati sugli store e
 * dalle polizze in archivio. L'interfaccia formatta soltanto.
 */
export function Risk({ period, privacy }: Pick<ScreenProps, "period" | "privacy">) {
  const asOf = period.end;
  const [data, setData] = useState<RiskDto | null>(null);
  const [busy, setBusy] = useState(false);
  const [ready, setReady] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [formError, setFormError] = useState<string | null>(null);
  const [attempt, setAttempt] = useState(0);

  useEffect(() => {
    let cancelled = false;
    setBusy(true);
    void riskReport({ as_of: asOf })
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

  const save = (request: Omit<PolicySaveRequest, "as_of">) => {
    setFormError(null);
    void riskPolicySave({ ...request, as_of: asOf })
      .then((next) => {
        setData(next);
        setError(null);
      })
      .catch((cause: unknown) => setFormError(errorText(cause)));
  };

  const remove = (id: string) => {
    setFormError(null);
    void riskPolicyDelete({ id, as_of: asOf })
      .then((next) => {
        setData(next);
        setError(null);
      })
      .catch((cause: unknown) => setFormError(errorText(cause)));
  };

  return (
    <RiskView
      data={data}
      privacy={privacy}
      busy={busy}
      ready={ready}
      error={error}
      formError={formError}
      asOf={asOf}
      onRetry={() => setAttempt((value) => value + 1)}
      onSave={save}
      onDelete={remove}
    />
  );
}

function CoverageTable({ rows, privacy }: { rows: RiskCoverageDto[]; privacy: boolean }) {
  return (
    <div className="overflow-auto" role="region" aria-label={tr("Copertura dei rischi")} tabIndex={0}>
      <table className="grid" aria-label={tr("Copertura dei rischi")}>
        <caption className="sr-only">{tr("Copertura dei rischi")}</caption>
        <thead>
          <tr>
            <th className="text-left">{tr("Rischio")}</th>
            <th className="text-right">{tr("Bisogno")}</th>
            <th className="text-right">{tr("Copertura")}</th>
            <th className="text-right">{tr("Lacuna")}</th>
            <th className="text-left">{tr("Stato")}</th>
            <th className="text-right">{tr("Polizze attive")}</th>
          </tr>
        </thead>
        <tbody>
          {rows.map((need) => (
            <tr
              key={need.kind}
              data-risk-need={need.kind}
              data-risk-status={need.status}
              data-risk-need-minor={need.need.minor}
              data-risk-coverage-minor={need.coverage.minor}
              data-risk-gap-minor={need.gap.minor}
            >
              <th scope="row" className="text-left font-normal">
                <span className="block text-[13px]">{tr(need.label)}</span>
                <span className="text-[11px] text-muted">
                  {tr("Premio annuo")}: <Money value={need.premium} privacy={privacy} />
                </span>
              </th>
              <td className="tnum text-right text-[12px]">
                <Money value={need.need} privacy={privacy} />
              </td>
              <td className="tnum text-right text-[12px]">
                <Money value={need.coverage} privacy={privacy} />
              </td>
              <td className="tnum text-right text-[12px]">
                <Money
                  value={need.gap}
                  privacy={privacy}
                  className={need.gap.minor > 0 ? "text-neg" : ""}
                />
              </td>
              <td className={`whitespace-nowrap text-[12px] ${statusTone(need.status)}`}>
                {statusLabel(need.status)}
              </td>
              <td className="tnum text-right text-[12px]">{formatNumber(need.active_policies, undefined, 0)}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

function PolicyForm({
  onSave,
  error,
}: {
  onSave: (request: Omit<PolicySaveRequest, "as_of">) => void;
  error: string | null;
}) {
  const [kind, setKind] = useState("life");
  const [insurer, setInsurer] = useState("");
  const [capital, setCapital] = useState("");
  const [premium, setPremium] = useState("");
  const [starts, setStarts] = useState("");
  const [expires, setExpires] = useState("");
  const [note, setNote] = useState("");

  const kinds = [
    { key: "disability", label: tr("Invalidità") },
    { key: "life", label: tr("Vita") },
    { key: "liability", label: tr("Responsabilità civile") },
    { key: "home", label: tr("Casa") },
    { key: "other", label: tr("Altro") },
  ];

  return (
    <form
      className="grid gap-2"
      data-risk-policy-form="1"
      onSubmit={(event) => {
        event.preventDefault();
        onSave({
          id: null,
          kind,
          insurer,
          capital,
          premium,
          starts_on: starts,
          expires_on: expires.trim() === "" ? null : expires,
          note,
        });
      }}
    >
      <h2 className="label">{tr("Registra una polizza")}</h2>
      <label>
        <span className="label">{tr("Tipo")}</span>
        <select
          className="field mt-1 h-8 w-full text-[12px]"
          value={kind}
          onChange={(event) => setKind(event.target.value)}
          aria-label={tr("Tipo di polizza")}
          data-risk-policy-kind
        >
          {kinds.map((entry) => (
            <option key={entry.key} value={entry.key}>
              {entry.label}
            </option>
          ))}
        </select>
      </label>
      <label>
        <span className="label">{tr("Assicuratore")}</span>
        <input
          className="field mt-1 h-8 w-full text-[12px]"
          value={insurer}
          onChange={(event) => setInsurer(event.target.value)}
          aria-label={tr("Assicuratore")}
          data-risk-policy-insurer
        />
      </label>
      <label>
        <span className="label">{tr("Capitale assicurato")}</span>
        <input
          className="field mt-1 h-8 w-full text-[12px]"
          value={capital}
          onChange={(event) => setCapital(event.target.value)}
          inputMode="decimal"
          aria-label={tr("Capitale assicurato")}
          data-risk-policy-capital
        />
      </label>
      <label>
        <span className="label">{tr("Premio annuo")}</span>
        <input
          className="field mt-1 h-8 w-full text-[12px]"
          value={premium}
          onChange={(event) => setPremium(event.target.value)}
          inputMode="decimal"
          aria-label={tr("Premio annuo")}
          data-risk-policy-premium
        />
      </label>
      <div className="grid grid-cols-2 gap-2">
        <label>
          <span className="label">{tr("Decorrenza")}</span>
          <input
            className="field mt-1 h-8 w-full text-[12px]"
            value={starts}
            onChange={(event) => setStarts(event.target.value)}
            aria-label={tr("Decorrenza")}
            data-risk-policy-starts
          />
        </label>
        <label>
          <span className="label">{tr("Scadenza")}</span>
          <input
            className="field mt-1 h-8 w-full text-[12px]"
            value={expires}
            onChange={(event) => setExpires(event.target.value)}
            aria-label={tr("Scadenza polizza")}
            data-risk-policy-expires
          />
        </label>
      </div>
      <label>
        <span className="label">{tr("Nota")}</span>
        <input
          className="field mt-1 h-8 w-full text-[12px]"
          value={note}
          onChange={(event) => setNote(event.target.value)}
          aria-label={tr("Nota")}
          data-risk-policy-note
        />
      </label>
      <button type="submit" className="btn h-7 w-fit text-[11px]" data-risk-policy-save>
        {tr("Salva polizza")}
      </button>
      {error && (
        <p role="alert" className="text-[11px] text-neg" data-risk-policy-error>
          {tr("Polizza non salvata: {message}", { message: error })}
        </p>
      )}
    </form>
  );
}

function RiskView({
  data,
  privacy,
  busy,
  ready,
  error,
  formError,
  asOf,
  onRetry,
  onSave,
  onDelete,
}: {
  data: RiskDto | null;
  privacy: boolean;
  busy: boolean;
  ready: boolean;
  error: string | null;
  formError: string | null;
  asOf: string;
  onRetry: () => void;
  onSave: (request: Omit<PolicySaveRequest, "as_of">) => void;
  onDelete: (id: string) => void;
}) {
  const metrics = data?.metrics;
  const sampleCount = metrics?.samples ?? 0;
  const noSamples = data !== null && sampleCount < 6;
  return (
    <Tavola
      embedded
      title={tr("Rischio")}
      question={tr("Quanto è concentrato il portafoglio e quali rischi restano scoperti?")}
      period={`${formatDate(data?.as_of ?? asOf)} · ${
        data ? `${formatNumber(data.gaps, undefined, 0)} ${tr("lacune aperte")}` : "—"
      }`}
      margin={
        <div
          role="region"
          tabIndex={0}
          className="grid max-h-[calc(100vh-290px)] content-start gap-3 overflow-auto pr-1"
          aria-label={tr("Come si calcola il rischio")}
        >
          <div>
            <h2 className="label">{tr("Regola di mercato")}</h2>
            <p className="mt-1 text-[11px] leading-relaxed text-muted" data-risk-rule>
              {data?.rule ?? "—"}
            </p>
          </div>
          <div>
            <h2 className="label">{tr("Regola di copertura")}</h2>
            <p className="mt-1 text-[11px] leading-relaxed text-muted" data-risk-coverage-rule>
              {data?.coverage_rule ?? "—"}
            </p>
          </div>
          {data && data.missing.length > 0 && (
            <div data-risk-missing>
              <h2 className="label">{tr("Dati mancanti")}</h2>
              <ul className="mt-1 list-disc pl-4 text-[11px] leading-relaxed text-muted">
                {data.missing.map((line) => (
                  <li key={line}>{line}</li>
                ))}
              </ul>
            </div>
          )}
          <PolicyForm onSave={onSave} error={formError} />
        </div>
      }
    >
      <div
        data-risk-ready={ready ? "1" : "0"}
        data-risk-busy={busy ? "1" : "0"}
        data-risk-as-of={data?.as_of ?? asOf}
        data-risk-samples={String(sampleCount)}
        data-risk-gaps={String(data?.gaps ?? 0)}
        data-risk-policies={String(data?.policies.length ?? 0)}
        className="grid max-h-[calc(100vh-290px)] content-start gap-5 overflow-auto pr-1"
        role="region"
        aria-label={tr("Rischio")}
        tabIndex={0}
      >
        {error && (
          <div role="alert" className="grid gap-2 text-[12px] text-neg">
            <span>{tr("Rischio non calcolato: {message}", { message: error })}</span>
            <button type="button" className="btn h-7 w-fit text-[11px]" onClick={onRetry}>
              {tr("Riprova")}
            </button>
          </div>
        )}

        <section aria-label={tr("Misure di mercato")} className="grid gap-3 border-b border-line pb-4">
          <div className="grid grid-cols-2 gap-4 md:grid-cols-4">
            <div>
              <span className="label">{tr("Volatilità annua")}</span>
              <span
                className="tnum mt-1 block font-serif text-[28px] leading-none"
                data-risk-volatility={metrics?.volatility ?? ""}
              >
                {noSamples ? "—" : fraction(metrics?.volatility ?? null)}
              </span>
            </div>
            <div>
              <span className="label">{tr("Max drawdown")}</span>
              <span
                className="tnum mt-1 block font-serif text-[28px] leading-none"
                data-risk-drawdown={metrics?.max_drawdown ?? ""}
              >
                {noSamples ? "—" : fraction(metrics?.max_drawdown ?? null)}
              </span>
            </div>
            <div>
              <span className="label">{tr("VaR 95% mensile")}</span>
              <span
                className="tnum mt-1 block font-serif text-[28px] leading-none"
                data-risk-var={metrics?.var95 ?? ""}
              >
                {noSamples ? "—" : fraction(metrics?.var95 ?? null)}
              </span>
            </div>
            <div>
              <span className="label">{tr("Lacune di copertura")}</span>
              <span
                className={`tnum mt-1 block font-serif text-[28px] leading-none ${
                  (data?.gaps ?? 0) > 0 ? "text-neg" : "text-pos"
                }`}
                data-risk-gap-count={String(data?.gaps ?? 0)}
              >
                {data ? formatNumber(data.gaps, undefined, 0) : "—"}
              </span>
            </div>
          </div>

          <dl className="grid grid-cols-2 gap-x-6 gap-y-2 text-[12px] md:grid-cols-3">
            <div>
              <dt className="label">{tr("Rendimento medio mensile")}</dt>
              <dd className="tnum mt-0.5">{fraction(metrics?.mean_month ?? null, 2)}</dd>
            </div>
            <div>
              <dt className="label">{tr("Rendimento medio annuo")}</dt>
              <dd className="tnum mt-0.5">{fraction(metrics?.annual_mean ?? null, 2)}</dd>
            </div>
            <div>
              <dt className="label">{tr("Sharpe (tasso privo di rischio 0)")}</dt>
              <dd className="tnum mt-0.5" data-risk-sharpe={metrics?.sharpe ?? ""}>
                {decimal(metrics?.sharpe ?? null, 2)}
              </dd>
            </div>
            <div>
              <dt className="label">{tr("CVaR 95% mensile")}</dt>
              <dd className="tnum mt-0.5">{fraction(metrics?.cvar95 ?? null)}</dd>
            </div>
            <div>
              <dt className="label">{tr("Mese peggiore")}</dt>
              <dd className="tnum mt-0.5">{fraction(metrics?.worst_month ?? null)}</dd>
            </div>
            <div>
              <dt className="label">{tr("Trimestre peggiore")}</dt>
              <dd className="tnum mt-0.5">{fraction(metrics?.worst_quarter ?? null)}</dd>
            </div>
            <div>
              <dt className="label">{tr("Perdita nel mese peggiore")}</dt>
              <dd className="mt-0.5">
                {data?.stress.worst_month_loss ? (
                  <Money value={data.stress.worst_month_loss} privacy={privacy} />
                ) : (
                  "—"
                )}
              </dd>
            </div>
            <div>
              <dt className="label">{tr("Perdita nel trimestre peggiore")}</dt>
              <dd className="mt-0.5">
                {data?.stress.worst_quarter_loss ? (
                  <Money value={data.stress.worst_quarter_loss} privacy={privacy} />
                ) : (
                  "—"
                )}
              </dd>
            </div>
            <div>
              <dt className="label">{tr("Campioni mensili")}</dt>
              <dd className="tnum mt-0.5">
                {formatNumber(sampleCount, undefined, 0)}
                {metrics ? ` / ${formatNumber(metrics.window_months, undefined, 0)}` : ""}
              </dd>
            </div>
          </dl>

          {noSamples && (
            <p className="text-[12px] text-warn" data-risk-samples-warning="1">
              {tr(
                "Meno di 6 mesi di rendimenti: volatilità, drawdown, Sharpe, VaR e stress restano non calcolabili.",
              )}
            </p>
          )}
          {!noSamples && data && data.empty && (
            <p className="text-[12px] text-muted" data-risk-empty="1">
              {tr("Nessuna posizione valorizzata: il rischio di mercato non è calcolabile.")}
            </p>
          )}
        </section>

        <section aria-label={tr("Concentrazione")} className="grid gap-4 border-b border-line pb-4">
          <h2 className="text-[14px] font-560">{tr("Concentrazione")}</h2>
          <div className="grid gap-4 md:grid-cols-3">
            {(data?.concentration ?? []).map((dimension) => (
              <div
                key={dimension.dimension}
                className="grid gap-2"
                data-risk-dimension={dimension.dimension}
                data-risk-hhi={dimension.hhi}
                data-risk-warning={dimension.warning ? "1" : "0"}
              >
                <div className="flex flex-wrap items-baseline justify-between gap-2">
                  <h3 className="text-[13px] font-560">{tr(dimension.label)}</h3>
                  <span className="tnum text-[11px] text-muted">
                    {tr("Numero effettivo")}: {decimal(dimension.effective, 2)}
                  </span>
                </div>
                <ul className="grid gap-2">
                  {dimension.top.map((slice, index) => (
                    <li
                      key={slice.label}
                      data-risk-slice={`${dimension.dimension}:${slice.label}`}
                      data-risk-weight={slice.weight}
                      className="grid gap-1"
                    >
                      <div className="flex items-baseline justify-between gap-3 text-[12px]">
                        <span>{tr(slice.label)}</span>
                        <span className="tnum text-muted">
                          {privacy ? "•••••" : fraction(slice.weight)}
                        </span>
                      </div>
                      <div aria-hidden="true" className="h-[6px] overflow-hidden rounded-full border border-line">
                        <div
                          className="h-full rounded-full"
                          style={{
                            width: barWidth(slice.weight),
                            background: `var(--cat-${(index % 8) + 1})`,
                          }}
                        />
                      </div>
                    </li>
                  ))}
                  {dimension.top.length === 0 && (
                    <li className="text-[12px] text-muted">
                      {tr("Nessuna posizione valorizzata.")}
                    </li>
                  )}
                </ul>
                {dimension.warning && (
                  <p className="text-[11px] text-warn" data-risk-concentration-warning="1">
                    {tr("Oltre un quarto del portafoglio in un solo nome: controlla il limite che ti sei dato.")}
                  </p>
                )}
              </div>
            ))}
          </div>
        </section>

        <section aria-label={tr("Copertura dei rischi")} className="grid gap-2">
          <h2 className="text-[14px] font-560">{tr("Copertura dei rischi")}</h2>
          {data && data.coverage.length > 0 ? (
            <CoverageTable rows={data.coverage} privacy={privacy} />
          ) : (
            <p className="text-[12px] text-muted">{tr("Copertura non disponibile.")}</p>
          )}
        </section>

        <section aria-label={tr("Polizze in archivio")} className="grid gap-2">
          <h2 className="text-[14px] font-560">{tr("Polizze in archivio")}</h2>
          {data && data.policies.length > 0 ? (
            <div className="overflow-auto" role="region" aria-label={tr("Polizze in archivio")} tabIndex={0}>
              <table className="grid" aria-label={tr("Polizze in archivio")}>
                <caption className="sr-only">{tr("Polizze in archivio")}</caption>
                <thead>
                  <tr>
                    <th className="text-left">{tr("Polizza")}</th>
                    <th className="text-right">{tr("Capitale assicurato")}</th>
                    <th className="text-right">{tr("Premio annuo")}</th>
                    <th className="text-left">{tr("Periodo")}</th>
                    <th className="text-left">{tr("Stato")}</th>
                    <th className="text-left">{tr("Azione")}</th>
                  </tr>
                </thead>
                <tbody>
                  {data.policies.map((policy) => (
                    <tr
                      key={policy.id}
                      data-risk-policy={policy.id}
                      data-risk-policy-active={policy.active ? "1" : "0"}
                      data-risk-policy-capital={policy.capital.minor}
                    >
                      <th scope="row" className="text-left font-normal">
                        <span className="block text-[13px]">{policy.insurer}</span>
                        <span className="text-[11px] text-muted">
                          {tr(policy.kind_label)}
                          {policy.note ? ` · ${policy.note}` : ""}
                        </span>
                      </th>
                      <td className="tnum text-right text-[12px]">
                        <Money value={policy.capital} privacy={privacy} />
                      </td>
                      <td className="tnum text-right text-[12px]">
                        <Money value={policy.premium} privacy={privacy} />
                      </td>
                      <td className="whitespace-nowrap text-[11px] text-muted">
                        {formatDate(policy.starts_on)}
                        {policy.expires_on ? ` → ${formatDate(policy.expires_on)}` : ""}
                      </td>
                      <td className="whitespace-nowrap text-[11px]">
                        {policy.active ? tr("Attiva") : tr("Non attiva")}
                      </td>
                      <td>
                        <button
                          type="button"
                          className="btn btn-ghost h-7 px-2 text-[11px]"
                          onClick={() => onDelete(policy.id)}
                          aria-label={tr("Rimuovi polizza {name}", { name: policy.insurer })}
                          data-risk-policy-remove
                        >
                          {tr("Rimuovi")}
                        </button>
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          ) : (
            <p className="text-[12px] text-muted" data-risk-policies-empty="1">
              {tr("Nessuna polizza registrata: ogni bisogno resta scoperto.")}
            </p>
          )}
        </section>
      </div>
      <footer className="ed-status flex flex-wrap items-center justify-between gap-2">
        <span className="text-[11px] text-muted">
          {tr("Premi annui in archivio")}:{" "}
          {data ? <Money value={data.total_premium} privacy={privacy} /> : "—"}
        </span>
        <span className="tnum text-[11px] text-muted">
          {tr("Patrimonio")}: {data ? <Money value={data.value} privacy={privacy} /> : "—"} ·{" "}
          {tr("Lacune")}: {data ? formatNumber(data.gaps, undefined, 0) : "—"}
        </span>
      </footer>
    </Tavola>
  );
}

/** Anteprima per Ladle e per la matrice visuale: dati già calcolati. */
export function RiskPreview({
  data,
  privacy = false,
}: {
  data: RiskDto;
  privacy?: boolean;
}) {
  return (
    <RiskView
      data={data}
      privacy={privacy}
      busy={false}
      ready
      error={null}
      formError={null}
      asOf={data.as_of}
      onRetry={() => undefined}
      onSave={() => undefined}
      onDelete={() => undefined}
    />
  );
}
