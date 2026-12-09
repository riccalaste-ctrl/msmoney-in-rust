import { useEffect, useMemo, useState } from "react";

import type { ScreenProps } from "../App";
import type { CarryLossDto, MoneyDto, RealizedDto, RealizedLineDto } from "../bindings.specta";
import { Registro } from "../components/EditorialTemplates";
import { Money } from "../components/Money";
import { realized } from "../lib/backend";
import { formatDate, formatNumber, formatPercent } from "../lib/format";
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
  if (status === "verified") return it.realized.statusVerified;
  if (status === "unverified") return it.realized.statusUnverified;
  return it.realized.statusMissing;
}

function yearOf(date: string): number | null {
  const year = Number(date.slice(0, 4));
  return Number.isFinite(year) ? year : null;
}

type KindFilter = "all" | "gains" | "losses";

/** Ultimi cinque anni d'imposta: la finestra di riporto delle minusvalenze. */
function yearsOf(periodEnd: string): number[] {
  const current = yearOf(periodEnd) ?? new Date().getFullYear();
  return [0, 1, 2, 3, 4].map((offset) => current - offset);
}

/** Base del calcolo: chiusura dell'anno d'imposta. */
function asOf(year: number): string {
  return `31/12/${year}`;
}

/** Riga d'imposta: importo del motore oppure il motivo per cui manca. */
function TaxLine({
  line,
  privacy,
  hint,
}: {
  line: { key: string; label: string; amount: MoneyDto | null; note?: string };
  privacy: boolean;
  hint: string;
}) {
  return (
    <tr data-realized-tax={line.key} data-realized-tax-amount={line.amount?.minor ?? ""}>
      <td className="text-[12px]">{line.label}</td>
      <td className="tnum text-right text-[12px]">
        {line.amount ? <Money value={line.amount} privacy={privacy} /> : hint}
      </td>
      <td className="text-[11px] text-muted">{line.note ?? ""}</td>
    </tr>
  );
}

/**
 * FIS-2 — Plus e minusvalenze, template T2.
 *
 * Righe di scarico, saldi, minusvalenze riportabili e debito/credito arrivano
 * da `POST /api/tax/realized`: il motore calcola, la pagina formatta e filtra
 * soltanto le righe che ha ricevuto.
 */
export function Realized({ period, privacy }: Pick<ScreenProps, "period" | "privacy">) {
  const years = useMemo(() => yearsOf(period.end), [period.end]);
  const [year, setYear] = useState(() => years[0] ?? yearOf(period.end) ?? 1970);
  const [kind, setKind] = useState<KindFilter>("all");
  const [data, setData] = useState<RealizedDto | null>(null);
  const [busy, setBusy] = useState(false);
  const [ready, setReady] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [attempt, setAttempt] = useState(0);

  useEffect(() => {
    let cancelled = false;
    setBusy(true);
    void realized({ as_of: asOf(year) })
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
  }, [year, attempt]);

  return (
    <RealizedView
      data={data}
      privacy={privacy}
      busy={busy}
      ready={ready}
      error={error}
      year={year}
      years={years}
      kind={kind}
      onYear={setYear}
      onKind={setKind}
      onRetry={() => setAttempt((value) => value + 1)}
    />
  );
}

function RealizedView({
  data,
  privacy,
  busy,
  ready,
  error,
  year,
  years,
  kind,
  onYear,
  onKind,
  onRetry,
}: {
  data: RealizedDto | null;
  privacy: boolean;
  busy: boolean;
  ready: boolean;
  error: string | null;
  year: number;
  years: number[];
  kind: KindFilter;
  onYear: (year: number) => void;
  onKind: (kind: KindFilter) => void;
  onRetry: () => void;
}) {
  const rule = data?.rule_info ?? null;
  const rows: RealizedLineDto[] = data?.realizations ?? [];
  const shown = rows.filter((line) => {
    if (kind === "gains") return line.gain.minor > 0;
    if (kind === "losses") return line.gain.minor < 0;
    return true;
  });
  const lines = data
    ? [
        {
          key: "taxable_gain",
          label: it.realized.taxableGain,
          amount: data.taxable_gain,
          note: rule?.capital_gains_rate ? rate(rule.capital_gains_rate) : undefined,
        },
        { key: "compensable_loss", label: it.realized.compensableLoss, amount: data.compensable_loss },
        { key: "tax_debit", label: it.realized.taxDebit, amount: data.tax_debit },
        { key: "tax_credit", label: it.realized.taxCredit, amount: data.tax_credit },
      ]
    : [];
  const totals = data
    ? [
        { key: "realized_gains", label: it.realized.realizedGains, amount: data.realized_gains },
        { key: "realized_losses", label: it.realized.realizedLosses, amount: data.realized_losses },
        { key: "net_realized", label: it.realized.netRealized, amount: data.net_realized },
        { key: "latent_gains", label: it.realized.latentGains, amount: data.latent_gains },
        { key: "latent_losses", label: it.realized.latentLosses, amount: data.latent_losses },
        { key: "net_latent", label: it.realized.netLatent, amount: data.net_latent },
      ]
    : [];
  const carry = (list: CarryLossDto[] | undefined) => list ?? [];
  const heroHint =
    rule === null || rule.status !== "verified" ? it.realized.unverifiedReason : it.realized.heroHint;

  return (
    <Registro
      embedded
      title={it.realized.title}
      question={it.realized.question}
      period={`${data ? formatDate(data.as_of) : formatNumber(year, undefined, 0)} · ${tr(
        it.realized.count,
        { count: formatNumber(rows.length) },
      )}`}
      filters={
        <div className="grid gap-3 md:grid-cols-[minmax(0,0.5fr)_minmax(0,0.5fr)_minmax(0,1.4fr)] md:items-end">
          <label className="block text-[11px] text-muted">
            {it.realized.carryYear}
            <select
              className="field mt-1 w-full"
              aria-label={it.realized.carryYear}
              value={String(year)}
              onChange={(event) => onYear(Number(event.target.value))}
            >
              {years.map((option) => (
                <option key={option} value={String(option)}>
                  {String(option)}
                </option>
              ))}
            </select>
          </label>
          <label className="block text-[11px] text-muted">
            {it.realized.filterKind}
            <select
              className="field mt-1 w-full"
              aria-label={it.realized.filterKind}
              value={kind}
              onChange={(event) => onKind(event.target.value as KindFilter)}
            >
              <option value="all">{it.realized.filterAll}</option>
              <option value="gains">{it.realized.filterGains}</option>
              <option value="losses">{it.realized.filterLosses}</option>
            </select>
          </label>
          <div className="text-[11px] text-muted">
            {it.realized.register}
            <p className="mt-1 text-[11px]">{it.realized.registerHint}</p>
          </div>
        </div>
      }
      grid={
        <div
          className="grid h-full min-h-0 content-start gap-4 overflow-auto pr-1"
          data-realized-ready={ready ? "1" : "0"}
          data-realized-busy={busy ? "1" : "0"}
          data-realized-empty={data?.empty ? "1" : "0"}
          data-realized-year={year}
          data-realized-status={rule?.status ?? ""}
          data-realized-rows={rows.length}
          data-realized-shown={shown.length}
          data-realized-net={data?.net_realized.minor ?? ""}
          data-realized-latent={data?.net_latent.minor ?? ""}
          data-realized-debit={data?.tax_debit?.minor ?? ""}
          data-realized-credit={data?.tax_credit?.minor ?? ""}
          role="region"
          aria-label={it.realized.title}
          tabIndex={0}
        >
          {error && (
            <div role="alert" className="grid gap-2 text-[12px] text-neg">
              <span>{tr(it.realized.failed, { message: error })}</span>
              <button type="button" className="btn h-7 w-fit text-[11px]" onClick={onRetry}>
                {it.realized.retry}
              </button>
            </div>
          )}

          <p className="ed-disclaimer" data-realized-banner="1">
            {it.realized.banner}
          </p>

          <section aria-label={it.realized.heroLabel} className="grid gap-1">
            <span className="text-[11px] text-muted">{it.realized.heroLabel}</span>
            <span
              className="tnum font-serif text-[40px] font-medium leading-none"
              data-realized-hero={data?.net_realized.minor ?? ""}
            >
              {data ? <Money value={data.net_realized} privacy={privacy} tone="signed" /> : "—"}
            </span>
            <span className="text-[11px] text-muted">
              {busy && !data ? it.realized.loading : heroHint}
            </span>
          </section>

          <section aria-label={it.realized.register} className="grid gap-2">
            <h2 className="text-[13px] font-560">{it.realized.register}</h2>
            <div className="overflow-auto rounded-[9px] border border-line">
              <table className="grid w-full" aria-label={it.realized.register}>
                <thead>
                  <tr>
                    <th>{it.realized.date}</th>
                    <th>{it.realized.name}</th>
                    <th className="text-right">{it.realized.quantity}</th>
                    <th className="text-right">{it.realized.proceeds}</th>
                    <th className="text-right">{it.realized.cost}</th>
                    <th className="text-right">{it.realized.result}</th>
                    <th>{it.realized.kind}</th>
                  </tr>
                </thead>
                <tbody>
                  {shown.map((line, index) => (
                    <tr
                      key={`${line.date}-${line.name}-${index}`}
                      data-realized-row={index}
                      data-realized-row-date={line.date}
                      data-realized-row-gain={line.gain.minor}
                    >
                      <td className="tnum text-[12px]">{formatDate(line.date)}</td>
                      <td className="max-w-[220px] truncate text-[12px]">{line.name}</td>
                      <td className="tnum text-right text-[12px]">{line.quantity}</td>
                      <td className="tnum text-right text-[12px]">
                        <Money value={line.proceeds} privacy={privacy} />
                      </td>
                      <td className="tnum text-right text-[12px]">
                        <Money value={line.cost} privacy={privacy} />
                      </td>
                      <td className="tnum text-right text-[12px]">
                        <Money value={line.gain} privacy={privacy} tone="signed" />
                      </td>
                      <td className="text-[12px]">
                        {line.gain.minor < 0 ? it.realized.lossKind : it.realized.gainKind}
                      </td>
                    </tr>
                  ))}
                  {shown.length === 0 && (
                    <tr>
                      <td colSpan={7} className="text-[12px] text-muted">
                        {!ready
                          ? it.realized.loading
                          : rows.length === 0
                            ? it.realized.empty
                            : it.realized.emptyFilter}
                      </td>
                    </tr>
                  )}
                </tbody>
              </table>
            </div>
          </section>

          <div className="grid gap-4 lg:grid-cols-[minmax(0,1fr)_minmax(0,1fr)]">
            <section aria-label={it.realized.totals} className="panel p-4">
              <h2 className="text-[13px] font-560">{it.realized.totals}</h2>
              <table className="mt-2 grid w-full" aria-label={it.realized.totals}>
                <tbody>
                  {totals.map((total) => (
                    <tr key={total.key} data-realized-total={total.key} data-realized-total-amount={total.amount.minor}>
                      <td className="text-[12px]">{total.label}</td>
                      <td className="tnum text-right text-[12px]">
                        <Money
                          value={total.amount}
                          privacy={privacy}
                          tone={total.key.startsWith("net") ? "signed" : "neutral"}
                        />
                      </td>
                    </tr>
                  ))}
                  {!data && (
                    <tr>
                      <td colSpan={2} className="text-[12px] text-muted">
                        {busy ? it.realized.loading : "—"}
                      </td>
                    </tr>
                  )}
                </tbody>
              </table>
              <p className="mt-2 text-[11px] text-muted">{it.realized.latentHint}</p>
            </section>

            <section aria-label={it.realized.taxes} className="panel p-4">
              <h2 className="text-[13px] font-560">{it.realized.taxes}</h2>
              <table className="mt-2 grid w-full" aria-label={it.realized.taxes}>
                <thead>
                  <tr>
                    <th>{it.realized.kind}</th>
                    <th className="text-right">{it.realized.carryAmount}</th>
                    <th>{it.realized.ruleRate}</th>
                  </tr>
                </thead>
                <tbody>
                  {lines.map((line) => (
                    <TaxLine
                      key={line.key}
                      line={line}
                      privacy={privacy}
                      hint={it.realized.notEstimated}
                    />
                  ))}
                  {!data && (
                    <tr>
                      <td colSpan={3} className="text-[12px] text-muted">
                        {busy ? it.realized.loading : "—"}
                      </td>
                    </tr>
                  )}
                </tbody>
              </table>
              <p className="mt-2 text-[11px] text-muted">{it.realized.taxesHint}</p>
            </section>
          </div>

          <section aria-label={it.realized.carry} className="panel p-4">
            <h2 className="text-[13px] font-560">{it.realized.carry}</h2>
            <div className="mt-2 grid gap-4 md:grid-cols-2">
              <div>
                <div className="text-[11px] uppercase tracking-wide text-muted">
                  {it.realized.carry}
                </div>
                <CarryTable
                  list={carry(data?.prior_losses)}
                  privacy={privacy}
                  empty={it.realized.carryEmpty}
                  ready={ready}
                  kind="prior"
                />
              </div>
              <div>
                <div className="text-[11px] uppercase tracking-wide text-muted">
                  {it.realized.remaining}
                </div>
                <CarryTable
                  list={carry(data?.remaining_losses)}
                  privacy={privacy}
                  empty={it.realized.carryEmpty}
                  ready={ready}
                  kind="remaining"
                />
              </div>
            </div>
            <p className="mt-2 text-[11px] text-muted">{it.realized.carryHint}</p>
          </section>

          <div className="grid gap-4 lg:grid-cols-[minmax(0,1.1fr)_minmax(0,0.9fr)]">
            <section aria-label={it.realized.missing} className="grid gap-2">
              <h2 className="text-[13px] font-560">{it.realized.missing}</h2>
              <ul className="grid gap-1 text-[12px]" data-realized-missing="">
                {(data && data.missing.length > 0 ? data.missing : [it.realized.missingHint]).map(
                  (line) => (
                    <li key={line}>{line}</li>
                  ),
                )}
              </ul>
            </section>

            <section aria-label={it.realized.rule} className="grid gap-2">
              <h2 className="text-[13px] font-560">{it.realized.rule}</h2>
              {rule ? (
                <dl
                  className="grid gap-1 text-[12px]"
                  data-realized-rule-status={rule.status}
                  data-realized-rule-year={rule.year}
                  data-realized-rule-source={rule.source ?? ""}
                  data-realized-rule-verified-on={rule.verified_on ?? ""}
                >
                  <dt className="text-muted">{it.realized.ruleStatus}</dt>
                  <dd className="font-560">{statusLabel(rule.status)}</dd>
                  <dt className="text-muted">{it.realized.ruleSource}</dt>
                  <dd>{rule.source ?? it.realized.ruleNoSource}</dd>
                  <dt className="text-muted">{it.realized.ruleVerified}</dt>
                  <dd>
                    {rule.verified_on
                      ? `${formatDate(rule.verified_on)}${rule.verified_by ? ` · ${rule.verified_by}` : ""}`
                      : it.realized.ruleNotVerified}
                  </dd>
                  {data?.carry_years !== null && data?.carry_years !== undefined && (
                    <>
                      <dt className="text-muted">{it.realized.carryYears}</dt>
                      <dd className="tnum">{formatNumber(data.carry_years, undefined, 0)}</dd>
                    </>
                  )}
                  {rule.notes && (
                    <>
                      <dt className="text-muted">{it.realized.ruleNotes}</dt>
                      <dd>{rule.notes}</dd>
                    </>
                  )}
                </dl>
              ) : (
                <p className="text-[12px] text-muted">{busy ? it.realized.loading : "—"}</p>
              )}
            </section>
          </div>
        </div>
      }
      status={
        <div className="flex flex-wrap items-center justify-between gap-2 text-[11px] text-muted">
          <span>{it.realized.statusNote}</span>
          <span className="tnum" data-realized-footer={rule?.status ?? ""}>
            {it.realized.ruleStatus}: {rule ? statusLabel(rule.status) : "—"} · {it.realized.ruleSource}:{" "}
            {rule?.source ?? "—"}
          </span>
        </div>
      }
    />
  );
}

function CarryTable({
  list,
  privacy,
  empty,
  ready,
  kind,
}: {
  list: CarryLossDto[];
  privacy: boolean;
  empty: string;
  ready: boolean;
  kind: "prior" | "remaining";
}) {
  if (list.length === 0) {
    return (
      <p className="mt-2 text-[12px] text-muted" data-realized-carry={kind} data-realized-carry-count="0">
        {ready ? empty : it.realized.loading}
      </p>
    );
  }
  return (
    <div className="mt-2 overflow-auto rounded-[9px] border border-line">
      <table className="grid w-full" aria-label={it.realized.carry}>
        <thead>
          <tr>
            <th>{it.realized.carryYear}</th>
            <th className="text-right">{it.realized.carryAmount}</th>
            <th>{it.realized.carryExpiry}</th>
          </tr>
        </thead>
        <tbody data-realized-carry={kind} data-realized-carry-count={list.length}>
          {list.map((loss) => (
            <tr key={`${kind}-${loss.year}`} data-realized-carry-year={loss.year}>
              <td className="tnum text-[12px]">{formatNumber(loss.year, undefined, 0)}</td>
              <td className="tnum text-right text-[12px]">
                <Money value={loss.amount} privacy={privacy} />
              </td>
              <td className="text-[12px]">
                {loss.expiry_year === null
                  ? it.realized.ruleNotVerified
                  : `${formatNumber(loss.expiry_year, undefined, 0)}${
                      loss.expiring ? ` · ${it.realized.carryExpiring}` : ""
                    }`}
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

/** Anteprima per Ladle e per la matrice visuale: dati già calcolati. */
export function RealizedPreview({
  data,
  privacy = false,
}: {
  data: RealizedDto;
  privacy?: boolean;
}) {
  return (
    <RealizedView
      data={data}
      privacy={privacy}
      busy={false}
      ready
      error={null}
      year={data.year}
      years={yearsOf(String(data.year))}
      kind="all"
      onYear={() => undefined}
      onKind={() => undefined}
      onRetry={() => undefined}
    />
  );
}
