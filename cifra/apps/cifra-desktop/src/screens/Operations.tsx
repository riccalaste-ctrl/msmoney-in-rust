import { useEffect, useState } from "react";

import type { ScreenProps } from "../App";
import type { SecurityOperationsDto, SecurityOperationsRequest } from "../bindings.specta";
import { Registro } from "../components/EditorialTemplates";
import { Money } from "../components/Money";
import { SecurityOperations } from "../components/SecurityOperations";
import { securityOperations } from "../lib/backend";
import {
  formatCurrencyText,
  formatDate,
  formatDecimalText,
  formatNumber,
} from "../lib/format";
import { it } from "../lib/i18n";

function kindLabel(kind: string): string {
  switch (kind) {
    case "buy":
      return it.portfolio.operationBuy;
    case "sell":
      return it.portfolio.operationSell;
    case "dividend":
      return it.portfolio.operationDividend;
    case "coupon":
      return it.portfolio.operationCoupon;
    case "split":
      return it.portfolio.operationSplit;
    case "transfer":
      return it.portfolio.operationTransfer;
    default:
      return it.portfolio.operationFee;
  }
}

const NO_FILTERS = {
  range: "last12",
  kind: "",
  account: "",
  security: "",
};
type Filters = typeof NO_FILTERS;

function FilterSelect({
  label,
  all,
  value,
  options,
  name,
  onChange,
  allowAll = true,
}: {
  label: string;
  all: string;
  value: string;
  options: { id: string; label: string }[];
  name: string;
  onChange: (value: string) => void;
  allowAll?: boolean;
}) {
  return (
    <label data-operations-filter={name}>
      <span className="label">{label}</span>
      <select
        className="field mt-1 h-8 text-[12px]"
        value={value}
        onChange={(event) => onChange(event.target.value)}
        aria-label={label}
      >
        {allowAll ? <option value="">{all}</option> : null}
        {options.map((option) => (
          <option key={option.id} value={option.id}>
            {option.label}
          </option>
        ))}
      </select>
    </label>
  );
}

function OperationsFilters({
  data,
  filters,
  onFilters,
}: {
  data: SecurityOperationsDto;
  filters: Filters;
  onFilters: (filters: Filters) => void;
}) {
  const active =
    filters.kind !== "" || filters.account !== "" || filters.security !== "";
  return (
    <div className="flex flex-wrap items-end gap-2">
      <div className="grid flex-1 gap-2 sm:grid-cols-2 xl:grid-cols-4">
        <FilterSelect
          label={it.operations.range}
          all={it.operations.range}
          value={filters.range}
          options={data.ranges.map((entry) => ({
            id: entry.id,
            label:
              it.operations.ranges[
                entry.id as keyof typeof it.operations.ranges
              ] ?? entry.id,
          }))}
          name="range"
          allowAll={false}
          onChange={(range) => onFilters({ ...filters, range })}
        />
        <FilterSelect
          label={it.operations.filterKind}
          all={it.operations.allKinds}
          value={filters.kind}
          options={data.kinds}
          name="kind"
          onChange={(kind) => onFilters({ ...filters, kind })}
        />
        <FilterSelect
          label={it.operations.filterAccount}
          all={it.operations.allAccounts}
          value={filters.account}
          options={data.accounts}
          name="account"
          onChange={(account) => onFilters({ ...filters, account })}
        />
        <FilterSelect
          label={it.operations.filterSecurity}
          all={it.operations.allSecurities}
          value={filters.security}
          options={data.securities}
          name="security"
          onChange={(security) => onFilters({ ...filters, security })}
        />
      </div>
      <button
        type="button"
        className="btn btn-ghost h-8 px-2 text-[12px]"
        onClick={() => onFilters(NO_FILTERS)}
        disabled={!active}
        data-operations-reset
      >
        {it.operations.reset}
      </button>
    </div>
  );
}

/** Tavola delle operazioni: una riga per operazione del motore. */
export function OperationsBody({
  data,
  privacy,
}: {
  data: SecurityOperationsDto;
  privacy: boolean;
}) {
  if (data.empty) {
    return (
      <div className="border-y border-line py-8" data-operations-empty-box>
        <p className="text-center font-serif text-[17px]" data-operations-empty>
          {data.empty}
        </p>
      </div>
    );
  }
  return (
    <div
      className="overflow-auto"
      role="region"
      aria-label={it.operations.table}
      tabIndex={0}
    >
      <table className="grid" aria-label={it.operations.table}>
        <thead>
          <tr>
            <th>{it.operations.date}</th>
            <th>{it.operations.type}</th>
            <th className="w-full">{it.operations.instrument}</th>
            <th>{it.operations.account}</th>
            <th className="text-right">{it.operations.quantity}</th>
            <th className="text-right">{it.operations.price}</th>
            <th className="text-right">{it.operations.amount}</th>
            <th className="text-right">{it.operations.fees}</th>
            <th>{it.operations.note}</th>
          </tr>
        </thead>
        <tbody>
          {data.rows.map((row) => (
            <tr
              key={`${row.kind}-${row.id}`}
              data-operations-row={row.id}
              data-operation-kind={row.kind}
              data-operation-amount={row.amount.minor}
              data-operation-fees={row.fees ? row.fees.minor : ""}
            >
              <td className="tnum whitespace-nowrap text-[12px]">
                {formatDate(row.on)}
              </td>
              <td className="whitespace-nowrap text-[12px]">
                {kindLabel(row.kind)}
              </td>
              <td>
                <div className="max-w-[220px] truncate text-[13px] font-520">
                  {row.security_name || "—"}
                </div>
                <div className="text-[11px] text-muted">
                  {row.security_currency}
                </div>
              </td>
              <td>
                <div className="max-w-[150px] truncate text-[12px]">
                  {row.account || "—"}
                </div>
              </td>
              <td className="tnum whitespace-nowrap text-right text-[12px]">
                {row.quantity
                  ? formatDecimalText(row.quantity, undefined, 4)
                  : row.ratio
                    ? `${formatDecimalText(row.ratio, undefined, 4)}×`
                    : "—"}
              </td>
              <td className="tnum whitespace-nowrap text-right text-[12px]">
                {row.unit_price
                  ? formatCurrencyText(row.unit_price, row.security_currency)
                  : "—"}
              </td>
              <td className="text-right">
                {row.amount.minor === 0 ? (
                  <span className="text-muted">—</span>
                ) : (
                  <Money value={row.amount} privacy={privacy} className="text-[12px]" />
                )}
              </td>
              <td className="text-right">
                {row.fees ? (
                  <Money value={row.fees} privacy={privacy} className="text-[12px]" />
                ) : (
                  <span className="text-muted">—</span>
                )}
              </td>
              <td>
                <div className="max-w-[220px] truncate text-[12px] text-muted">
                  {row.memo || "—"}
                </div>
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

function OperationsStatus({
  data,
  privacy,
}: {
  data: SecurityOperationsDto;
  privacy: boolean;
}) {
  return (
    <div data-operations-status>
      <div className="flex flex-wrap items-baseline gap-x-4 gap-y-1 text-[12px]">
        <span>
          {formatNumber(data.matching)}{" "}
          {data.matching === 1 ? it.operations.countOne : it.operations.count}
        </span>
        <span className="text-muted">
          {it.operations.purchaseTotal}{" "}
          <Money value={data.purchase_total} privacy={privacy} className="text-[12px]" />
        </span>
        <span className="text-muted">
          {it.operations.saleTotal}{" "}
          <Money value={data.sale_total} privacy={privacy} className="text-[12px]" />
        </span>
        <span className="text-muted">
          {it.operations.incomeTotal}{" "}
          <Money value={data.income_total} privacy={privacy} tone="signed" className="text-[12px]" />
        </span>
        <span className="text-muted">
          {it.operations.feesTotal}{" "}
          <Money value={data.fees_total} privacy={privacy} className="text-[12px]" />
        </span>
        <span className="text-muted" data-operations-period>
          {formatDate(data.from)} – {formatDate(data.to)}
        </span>
        {data.truncated && (
          <span className="text-warn" data-operations-truncated>
            {it.operations.truncated
              .replace("{shown}", formatNumber(data.rows.length))
              .replace("{total}", formatNumber(data.matching))}
          </span>
        )}
      </div>
      <p className="mt-1.5 text-[11px] leading-snug text-ink-2" data-operations-rule>
        {data.rule}
      </p>
      {data.missing.length > 0 && (
        <ul
          className="mt-1.5 list-disc pl-4 text-[11px] leading-snug text-muted"
          data-operations-missing
        >
          {data.missing.map((line) => (
            <li key={line}>{line}</li>
          ))}
        </ul>
      )}
    </div>
  );
}

/** Tavola completa con dati pronti: serve alle storie degli stati. */
export function OperationsPreview({
  data,
  privacy = false,
}: {
  data: SecurityOperationsDto;
  privacy?: boolean;
}) {
  return (
    <Registro
      embedded
      title={it.operations.title}
      question={it.operations.question}
      period={`${formatDate(data.from)} – ${formatDate(data.to)} · ${formatNumber(
        data.matching,
      )} ${data.matching === 1 ? it.operations.countOne : it.operations.count}`}
      filters={
        <OperationsFilters data={data} filters={NO_FILTERS} onFilters={() => undefined} />
      }
      grid={
        <div
          data-operations-ready="1"
          data-operations-rows={data.rows.length}
          data-operations-matching={data.matching}
          data-operations-truncated={data.truncated ? "1" : "0"}
          data-operations-empty={data.empty ? "1" : "0"}
        >
          <OperationsBody data={data} privacy={privacy} />
        </div>
      }
      status={<OperationsStatus data={data} privacy={privacy} />}
    />
  );
}

function errorText(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

/** INV-2 — Operazioni, template T2: acquisti, vendite, proventi, split e
 * trasferimenti del periodo, con il modulo che scrive sul motore. */
export function Operations({
  bundle,
  period,
  privacy,
  onBundle,
}: Pick<ScreenProps, "bundle" | "period" | "privacy" | "onBundle">) {
  const [filters, setFilters] = useState<Filters>(NO_FILTERS);
  const [data, setData] = useState<SecurityOperationsDto | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [attempt, setAttempt] = useState(0);

  useEffect(() => {
    let cancelled = false;
    const request: SecurityOperationsRequest = {
      from: period.start,
      to: period.end,
      kind: filters.kind || null,
      account_id: filters.account || null,
      security_id: filters.security || null,
      range: filters.range || null,
    };
    void securityOperations(request)
      .then((next) => {
        if (cancelled) return;
        setData(next);
        setError(null);
      })
      .catch((cause: unknown) => {
        if (cancelled) return;
        setData(null);
        setError(errorText(cause));
      });
    return () => {
      cancelled = true;
    };
  }, [
    period.start,
    period.end,
    filters.range,
    filters.kind,
    filters.account,
    filters.security,
    bundle.state.entries,
    attempt,
  ]);

  return (
    <div className="grid grid-cols-12 gap-4">
      <div className="col-span-12">
        <Registro
          embedded
          title={it.operations.title}
          question={it.operations.question}
          period={
            data
              ? `${formatDate(data.from)} – ${formatDate(data.to)} · ${formatNumber(
                  data.matching,
                )} ${data.matching === 1 ? it.operations.countOne : it.operations.count}`
              : `${formatDate(period.start)} – ${formatDate(period.end)}`
          }
          filters={
            data ? (
              <OperationsFilters data={data} filters={filters} onFilters={setFilters} />
            ) : (
              <p className="text-[11px] text-muted">—</p>
            )
          }
          grid={
            error ? (
              <div className="py-6">
                <p className="text-[12px] text-neg" role="alert" data-operations-error>
                  {it.operations.failed.replace("{message}", error)}
                </p>
                <button
                  type="button"
                  className="btn btn-ghost mt-3 h-8 px-2 text-[12px]"
                  onClick={() => setAttempt((value) => value + 1)}
                  data-operations-retry
                >
                  {it.operations.retry}
                </button>
              </div>
            ) : !data ? (
              <p className="text-[12px] text-muted" data-operations-loading>
                {it.operations.loading}
              </p>
            ) : (
              <div
                data-operations-ready="1"
                data-operations-rows={data.rows.length}
                data-operations-matching={data.matching}
                data-operations-truncated={data.truncated ? "1" : "0"}
                data-operations-empty={data.empty ? "1" : "0"}
                data-operations-purchases={data.purchase_total.minor}
                data-operations-sales={data.sale_total.minor}
                data-operations-income={data.income_total.minor}
                data-operations-fees={data.fees_total.minor}
              >
                <OperationsBody data={data} privacy={privacy} />
              </div>
            )
          }
          status={
            data ? (
              <OperationsStatus data={data} privacy={privacy} />
            ) : (
              <p className="text-[11px] text-muted">—</p>
            )
          }
        />
      </div>

      <details
        className="col-span-12 rounded-xl border border-line bg-panel px-4 py-3"
        data-operations-register
      >
        <summary className="cursor-pointer text-[13px] font-semibold text-ink-2">
          {it.operations.register}
        </summary>
        <p className="mt-2 text-[11px] leading-relaxed text-muted">
          {it.operations.registerHint}
        </p>
        <div className="mt-3">
          <SecurityOperations bundle={bundle} onBundle={onBundle} />
        </div>
      </details>
    </div>
  );
}
