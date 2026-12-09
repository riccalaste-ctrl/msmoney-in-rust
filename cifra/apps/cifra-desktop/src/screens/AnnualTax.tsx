import { useEffect, useState } from "react";

import type { ScreenProps } from "../App";
import type { AnnualTaxDto, MoneyDto, TaxRuleInfoDto } from "../bindings.specta";
import { Tavola } from "../components/EditorialTemplates";
import { Money } from "../components/Money";
import { annualTax } from "../lib/backend";
import { formatDate, formatPercent } from "../lib/format";
import { it, tr } from "../lib/i18n";

function errorText(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

/** Aliquota dal decimale grezzo del motore: 0,26 è il 26%. */
function rate(value: string | null | undefined): string {
  if (value === null || value === undefined) return "—";
  const number = Number(value);
  return Number.isFinite(number) ? formatPercent(number, undefined, 2) : "—";
}

function statusLabel(status: string): string {
  if (status === "verified") return it.annualTax.statusVerified;
  if (status === "unverified") return it.annualTax.statusUnverified;
  return it.annualTax.statusMissing;
}

type Line = {
  key: string;
  label: string;
  amount: MoneyDto | null;
  note?: string;
};

/** Riga d'imposta: importo del motore oppure il motivo per cui manca. */
function TaxLine({
  line,
  privacy,
  hint,
}: {
  line: Line;
  privacy: boolean;
  hint: string;
}) {
  return (
    <tr data-tax-line={line.key} data-tax-amount={line.amount?.minor ?? ""}>
      <td className="text-[12px]">{line.label}</td>
      <td className="tnum text-right text-[12px]">
        {line.amount ? <Money value={line.amount} privacy={privacy} /> : hint}
      </td>
      <td className="text-[11px] text-muted">{line.note ?? ""}</td>
    </tr>
  );
}

/**
 * FIS-1 — Quadro dell'anno, template T1.
 *
 * Basi e imposte arrivano da `POST /api/tax/annual`: il motore espone le
 * basi dichiarate sempre, le imposte solo se la regola dell'anno è
 * verificata. L'interfaccia formatta soltanto.
 */
export function AnnualTax({ period, privacy }: Pick<ScreenProps, "period" | "privacy">) {
  const [data, setData] = useState<AnnualTaxDto | null>(null);
  const [busy, setBusy] = useState(false);
  const [ready, setReady] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [attempt, setAttempt] = useState(0);

  useEffect(() => {
    let cancelled = false;
    setBusy(true);
    void annualTax({ as_of: period.end })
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
    <AnnualTaxView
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

function AnnualTaxView({
  data,
  privacy,
  busy,
  ready,
  error,
  asOf,
  onRetry,
}: {
  data: AnnualTaxDto | null;
  privacy: boolean;
  busy: boolean;
  ready: boolean;
  error: string | null;
  asOf: string;
  onRetry: () => void;
}) {
  const rule: TaxRuleInfoDto | null = data?.rule_info ?? null;
  const lines: Line[] = data
    ? [
        {
          key: "capital_gains",
          label: it.annualTax.capitalGains,
          amount: data.capital_gains_tax,
          note: rule?.capital_gains_rate ? rate(rule.capital_gains_rate) : undefined,
        },
        {
          key: "stamp_duty",
          label: it.annualTax.stampDuty,
          amount: data.stamp_duty,
          note: rule?.stamp_duty_rate ? rate(rule.stamp_duty_rate) : undefined,
        },
        {
          key: "ivafe",
          label: it.annualTax.ivafe,
          amount: data.ivafe,
          note: rule?.ivafe_rate ? rate(rule.ivafe_rate) : undefined,
        },
        {
          key: "total",
          label: it.annualTax.total,
          amount: data.total_tax,
        },
      ]
    : [];
  const bases = data
    ? [
        { key: "realized_gains", label: it.annualTax.realizedGains, amount: data.realized_gains },
        { key: "realized_losses", label: it.annualTax.realizedLosses, amount: data.realized_losses },
        { key: "net_realized", label: it.annualTax.netRealized, amount: data.net_realized },
        { key: "income", label: it.annualTax.income, amount: data.income },
        { key: "financial_assets", label: it.annualTax.financialAssets, amount: data.financial_assets },
        {
          key: "foreign_financial_assets",
          label: it.annualTax.foreignFinancialAssets,
          amount: data.foreign_financial_assets,
        },
      ]
    : [];
  const heroMissing =
    rule === null || rule.status !== "verified"
      ? it.annualTax.unverifiedReason
      : it.annualTax.missingReason;

  return (
    <Tavola
      embedded
      title={it.annualTax.title}
      question={it.annualTax.question}
      period={data ? `${formatDate(asOf)} · ${data.year}` : formatDate(asOf)}
      margin={
        <div
          role="region"
          tabIndex={0}
          className="grid max-h-[calc(100vh-290px)] content-start gap-2 overflow-auto pr-1"
          aria-label={it.annualTax.rule}
        >
          <h2>{it.annualTax.rule}</h2>
          <p>{data?.rule ?? it.annualTax.ruleHint}</p>
          {rule && (
            <dl
              className="grid gap-1 text-[12px]"
              data-tax-rule-status={rule.status}
              data-tax-rule-year={rule.year}
              data-tax-rule-source={rule.source ?? ""}
              data-tax-rule-verified-on={rule.verified_on ?? ""}
            >
              <dt className="text-muted">{it.annualTax.ruleStatus}</dt>
              <dd className="font-560">{statusLabel(rule.status)}</dd>
              <dt className="text-muted">{it.annualTax.ruleSource}</dt>
              <dd>{rule.source ?? it.annualTax.ruleNoSource}</dd>
              <dt className="text-muted">{it.annualTax.ruleVerified}</dt>
              <dd>
                {rule.verified_on
                  ? `${formatDate(rule.verified_on)}${
                      rule.verified_by ? ` · ${rule.verified_by}` : ""
                    }`
                  : it.annualTax.ruleNotVerified}
              </dd>
              {rule.notes && (
                <>
                  <dt className="text-muted">{it.annualTax.ruleNotes}</dt>
                  <dd>{rule.notes}</dd>
                </>
              )}
            </dl>
          )}
          {data && data.missing.length > 0 && (
            <>
              <h2>{it.annualTax.missing}</h2>
              <ul>
                {data.missing.map((line) => (
                  <li key={line}>{line}</li>
                ))}
              </ul>
            </>
          )}
        </div>
      }
    >
      <div
        data-annual-tax-ready={ready ? "1" : "0"}
        data-annual-tax-busy={busy ? "1" : "0"}
        data-annual-tax-empty={data?.empty ? "1" : "0"}
        data-annual-tax-status={rule?.status ?? ""}
        data-annual-tax-total={data?.total_tax?.minor ?? ""}
        className="grid max-h-[calc(100vh-290px)] content-start gap-5 overflow-auto pr-1"
        role="region"
        aria-label={it.annualTax.title}
        tabIndex={0}
      >
        {error && (
          <div role="alert" className="grid gap-2 text-[12px] text-neg">
            <span>{tr(it.annualTax.failed, { message: error })}</span>
            <button type="button" className="btn h-7 w-fit text-[11px]" onClick={onRetry}>
              {it.annualTax.retry}
            </button>
          </div>
        )}

        <p className="ed-disclaimer" data-annual-tax-banner="1">
          {it.annualTax.banner}
        </p>

        <section aria-label={it.annualTax.estimate} className="grid gap-1 border-b border-line pb-4">
          <span className="text-[11px] text-muted">{it.annualTax.estimate}</span>
          <span
            className="tnum font-serif text-[40px] font-medium leading-none"
            data-annual-tax-hero={data?.total_tax?.minor ?? ""}
          >
            {data?.total_tax ? <Money value={data.total_tax} privacy={privacy} /> : it.annualTax.notAvailable}
          </span>
          <span className="text-[11px] text-muted">
            {busy && !data
              ? it.annualTax.loading
              : data?.total_tax
                ? it.annualTax.heroHint
                : heroMissing}
          </span>
        </section>

        {data?.empty && (
          <p className="text-[12px] text-muted" data-annual-tax-empty-text="1">
            {it.annualTax.empty}
          </p>
        )}

        <section aria-label={it.annualTax.estimate} className="grid gap-2">
          <h2 className="text-[14px] font-560">{it.annualTax.estimate}</h2>
          <div className="overflow-auto rounded-[9px] border border-line">
            <table className="grid w-full" aria-label={it.annualTax.estimate}>
              <thead>
                <tr>
                  <th>{it.annualTax.voice}</th>
                  <th className="text-right">{it.annualTax.amount}</th>
                  <th>{it.annualTax.ruleRate}</th>
                </tr>
              </thead>
              <tbody>
                {lines.map((line) => (
                  <TaxLine key={line.key} line={line} privacy={privacy} hint={it.annualTax.notEstimated} />
                ))}
                {!data && (
                  <tr>
                    <td colSpan={3} className="text-[12px] text-muted">
                      {busy ? it.annualTax.loading : "—"}
                    </td>
                  </tr>
                )}
              </tbody>
            </table>
          </div>
          <p className="text-[11px] text-muted">{it.annualTax.notCoveredHint}</p>
        </section>

        <section aria-label={it.annualTax.bases} className="grid gap-2">
          <h2 className="text-[14px] font-560">{it.annualTax.bases}</h2>
          <div className="overflow-auto rounded-[9px] border border-line">
            <table className="grid w-full" aria-label={it.annualTax.bases}>
              <thead>
                <tr>
                  <th>{it.annualTax.voice}</th>
                  <th className="text-right">{it.annualTax.amount}</th>
                </tr>
              </thead>
              <tbody>
                {bases.map((base) => (
                  <tr key={base.key} data-tax-base={base.key} data-tax-base-amount={base.amount.minor}>
                    <td className="text-[12px]">{base.label}</td>
                    <td className="tnum text-right text-[12px]">
                      <Money value={base.amount} privacy={privacy} />
                    </td>
                  </tr>
                ))}
                {!data && (
                  <tr>
                    <td colSpan={2} className="text-[12px] text-muted">
                      {busy ? it.annualTax.loading : "—"}
                    </td>
                  </tr>
                )}
              </tbody>
            </table>
          </div>
          <p className="text-[11px] text-muted">{it.annualTax.basesHint}</p>
        </section>

        <section aria-label={it.annualTax.omitted} className="grid gap-2">
          <h2 className="text-[14px] font-560">{it.annualTax.omitted}</h2>
          <ul className="grid gap-1 text-[12px]" data-annual-tax-omitted="">
            {(data && data.missing.length > 0 ? data.missing : [it.annualTax.omittedHint]).map(
              (line) => (
                <li key={line}>{line}</li>
              ),
            )}
          </ul>
        </section>
      </div>
      <footer className="ed-status flex flex-wrap items-center justify-between gap-2">
        <span className="text-[11px] text-muted">{it.annualTax.statusNote}</span>
        <span className="tnum text-[11px] text-muted" data-annual-tax-rule-footer={rule?.status ?? ""}>
          {it.annualTax.ruleStatus}: {rule ? statusLabel(rule.status) : "—"} ·{" "}
          {it.annualTax.ruleSource}: {rule?.source ?? "—"}
        </span>
      </footer>
    </Tavola>
  );
}

/** Anteprima per Ladle e per la matrice visuale: dati già calcolati. */
export function AnnualTaxPreview({
  data,
  privacy = false,
}: {
  data: AnnualTaxDto;
  privacy?: boolean;
}) {
  return (
    <AnnualTaxView
      data={data}
      privacy={privacy}
      busy={false}
      ready
      error={null}
      asOf={data.as_of}
      onRetry={() => undefined}
    />
  );
}
