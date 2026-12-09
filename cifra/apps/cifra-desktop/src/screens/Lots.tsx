import { useEffect, useState } from "react";

import type { ScreenProps } from "../App";
import type { LotsRegisterDto, LotsRequest } from "../bindings.specta";
import { Registro } from "../components/EditorialTemplates";
import { Money } from "../components/Money";
import { securityLots } from "../lib/backend";
import {
  formatCurrencyText,
  formatDate,
  formatDecimalText,
  formatNumber,
} from "../lib/format";
import { it } from "../lib/i18n";

interface Filters {
  status: string;
  account: string;
  security: string;
}

const NO_FILTERS: Filters = { status: "", account: "", security: "" };

function methodLabel(method: string): string {
  if (!method) return "—";
  const key = method as keyof typeof it.lots.methods;
  return it.lots.methods[key] ?? method;
}

function statusLabel(status: string): string {
  return status === "open" ? it.lots.statusOpen : it.lots.statusClosed;
}

function StatusBadge({ status }: { status: string }) {
  const open = status === "open";
  return (
    <span
      className={
        open
          ? "whitespace-nowrap rounded-full border border-line px-1.5 py-0.5 text-[10px] text-ink-2"
          : "whitespace-nowrap rounded-full border border-line bg-panel px-1.5 py-0.5 text-[10px] text-muted"
      }
    >
      {statusLabel(status)}
    </span>
  );
}

function FilterSelect({
  label,
  value,
  all,
  options,
  onChange,
  name,
}: {
  label: string;
  value: string;
  all: string;
  options: { id: string; label: string }[];
  onChange: (value: string) => void;
  name: string;
}) {
  return (
    <label data-lots-filter={name}>
      <span className="label">{label}</span>
      <select
        className="field mt-1 h-8 text-[12px]"
        value={value}
        onChange={(event) => onChange(event.target.value)}
        aria-label={label}
      >
        <option value="">{all}</option>
        {options.map((option) => (
          <option key={option.id} value={option.id}>
            {option.label}
          </option>
        ))}
      </select>
    </label>
  );
}

function LotsFilters({
  data,
  filters,
  onFilters,
}: {
  data: LotsRegisterDto;
  filters: Filters;
  onFilters: (filters: Filters) => void;
}) {
  const active =
    filters.status !== "" || filters.account !== "" || filters.security !== "";
  return (
    <div className="flex flex-wrap items-end gap-2">
      <div className="grid flex-1 gap-2 sm:grid-cols-3">
        <FilterSelect
          label={it.lots.filterStatus}
          all={it.lots.allStatuses}
          value={filters.status}
          options={[
            { id: "open", label: it.lots.statusOpen },
            { id: "closed", label: it.lots.statusClosed },
          ]}
          name="status"
          onChange={(status) => onFilters({ ...filters, status })}
        />
        <FilterSelect
          label={it.lots.filterAccount}
          all={it.lots.allAccounts}
          value={filters.account}
          options={data.accounts}
          name="account"
          onChange={(account) => onFilters({ ...filters, account })}
        />
        <FilterSelect
          label={it.lots.filterSecurity}
          all={it.lots.allSecurities}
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
        data-lots-reset
      >
        {it.lots.reset}
      </button>
    </div>
  );
}

/** Tavola dei lotti: una riga per lotto, aperto o chiuso. */
export function LotsBody({
  data,
  privacy,
}: {
  data: LotsRegisterDto;
  privacy: boolean;
}) {
  if (data.empty) {
    return (
      <div className="border-y border-line py-8" data-lots-empty-box>
        <p className="text-center font-serif text-[17px]" data-lots-empty>
          {data.empty}
        </p>
      </div>
    );
  }
  return (
    <div
      className="overflow-auto"
      role="region"
      aria-label={it.lots.table}
      tabIndex={0}
    >
      <table className="grid" aria-label={it.lots.table}>
        <thead>
          <tr>
            <th className="w-full">{it.lots.instrument}</th>
            <th>{it.lots.acquired}</th>
            <th className="text-right">{it.lots.quantity}</th>
            <th className="text-right">{it.lots.unitCost}</th>
            <th className="text-right">{it.lots.cost}</th>
            <th className="text-right">{it.lots.value}</th>
            <th className="text-right">{it.lots.unrealized}</th>
            <th className="text-right">{it.lots.realized}</th>
            <th>{it.lots.method}</th>
            <th>{it.lots.status}</th>
          </tr>
        </thead>
        <tbody>
          {data.rows.map((row) => (
            <tr
              key={row.id}
              data-lot-id={row.id}
              data-lot-status={row.status}
              data-lot-method={row.method}
              data-lot-open={row.quantity_open}
              data-lot-disposed={row.quantity_disposed}
              data-lot-cost={row.cost.minor}
              data-lot-value={row.market_value.minor}
              data-lot-unrealized={row.unrealized_gain.minor}
              data-lot-realized={row.realized_gain.minor}
              data-lot-priced={row.priced ? "1" : "0"}
            >
              <td>
                <div className="max-w-[260px] truncate text-[13px] font-520">
                  {row.security_name}
                </div>
                <div className="max-w-[260px] truncate text-[11px] text-muted">
                  {row.account || "—"}
                </div>
              </td>
              <td className="tnum whitespace-nowrap text-[12px]">
                {formatDate(row.acquired_on)}
              </td>
              <td className="tnum whitespace-nowrap text-right text-[12px]">
                {formatDecimalText(row.quantity_open, undefined, 4)}
                <span className="text-muted">
                  {" / "}
                  {formatDecimalText(row.quantity_disposed, undefined, 4)}
                </span>
              </td>
              <td className="tnum whitespace-nowrap text-right text-[12px]">
                {formatCurrencyText(row.unit_cost, row.cost_currency)}
              </td>
              <td className="text-right">
                <Money
                  value={row.cost}
                  privacy={privacy}
                  className="text-[12px]"
                />
              </td>
              <td className="text-right">
                <Money
                  value={row.market_value}
                  privacy={privacy}
                  className="text-[12px]"
                />
              </td>
              <td className="text-right">
                <Money
                  value={row.unrealized_gain}
                  privacy={privacy}
                  tone="signed"
                  className="text-[12px]"
                />
              </td>
              <td className="text-right">
                <Money
                  value={row.realized_gain}
                  privacy={privacy}
                  tone="signed"
                  className="text-[12px]"
                />
              </td>
              <td className="whitespace-nowrap text-[12px]">
                {methodLabel(row.method)}
              </td>
              <td>
                <StatusBadge status={row.status} />
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

function LotsStatus({
  data,
  privacy,
}: {
  data: LotsRegisterDto;
  privacy: boolean;
}) {
  return (
    <div
      data-lots-status
      data-lots-open-count={data.open_count}
      data-lots-closed-count={data.closed_count}
      data-lots-open-cost={data.open_cost.minor}
      data-lots-open-value={data.open_value.minor}
      data-lots-unrealized={data.unrealized_gain.minor}
      data-lots-realized={data.realized_gain.minor}
    >
      <div className="flex flex-wrap items-baseline gap-x-4 gap-y-1 text-[12px]">
        <span>
          {formatNumber(data.matching)}{" "}
          {data.matching === 1 ? it.lots.lot : it.lots.lots}
        </span>
        <span className="text-muted">
          {formatNumber(data.open_count)}{" "}
          {data.open_count === 1 ? it.lots.openCountOne : it.lots.openCount} ·{" "}
          {formatNumber(data.closed_count)}{" "}
          {data.closed_count === 1 ? it.lots.closedCountOne : it.lots.closedCount}
        </span>
        <span className="text-muted">
          {it.lots.totalCost}{" "}
          <Money
            value={data.open_cost}
            privacy={privacy}
            className="text-[12px]"
          />
        </span>
        <span className="text-muted">
          {it.lots.totalValue}{" "}
          <Money
            value={data.open_value}
            privacy={privacy}
            className="text-[12px]"
          />
        </span>
        <span className="text-muted">
          {it.lots.totalUnrealized}{" "}
          <Money
            value={data.unrealized_gain}
            privacy={privacy}
            tone="signed"
            className="text-[12px]"
          />
        </span>
        <span className="text-muted">
          {it.lots.totalRealized}{" "}
          <Money
            value={data.realized_gain}
            privacy={privacy}
            tone="signed"
            className="text-[12px]"
          />
        </span>
        <span className="text-muted" data-lots-as-of>
          {formatDate(data.as_of)}
        </span>
        {data.truncated && (
          <span className="text-warn" data-lots-truncated>
            {it.lots.truncated
              .replace("{shown}", formatNumber(data.rows.length))
              .replace("{total}", formatNumber(data.matching))}
          </span>
        )}
      </div>
      <p className="mt-1.5 text-[11px] leading-snug text-ink-2" data-lots-rule>
        {data.rule}
      </p>
      {data.missing.length > 0 && (
        <ul
          className="mt-1.5 list-disc pl-4 text-[11px] leading-snug text-muted"
          data-lots-missing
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
export function LotsPreview({
  data,
  privacy = false,
}: {
  data: LotsRegisterDto;
  privacy?: boolean;
}) {
  return (
    <Registro
      embedded
      title={it.lots.title}
      question={it.lots.question}
      period={`${formatDate(data.as_of)} · ${formatNumber(data.matching)} ${
        data.matching === 1 ? it.lots.lot : it.lots.lots
      }`}
      filters={<LotsFilters data={data} filters={NO_FILTERS} onFilters={() => undefined} />}
      grid={
        <div
          data-lots-ready="1"
          data-lots-rows={data.rows.length}
          data-lots-matching={data.matching}
          data-lots-truncated={data.truncated ? "1" : "0"}
          data-lots-empty={data.empty ? "1" : "0"}
        >
          <LotsBody data={data} privacy={privacy} />
        </div>
      }
      status={<LotsStatus data={data} privacy={privacy} />}
    />
  );
}

function errorText(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

/** INV-3 — Lotti e costo fiscale, template T2: lotti aperti e chiusi,
 * costo, plus/minus per lotto e metodo registrato sugli scarichi. */
export function Lots({
  period,
  privacy,
}: Pick<ScreenProps, "period" | "privacy">) {
  const [filters, setFilters] = useState<Filters>(NO_FILTERS);
  const [data, setData] = useState<LotsRegisterDto | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [attempt, setAttempt] = useState(0);

  useEffect(() => {
    let cancelled = false;
    const request: LotsRequest = {
      as_of: period.end,
      status: filters.status || null,
      account_id: filters.account || null,
      security_id: filters.security || null,
    };
    void securityLots(request)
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
  }, [period.end, filters.status, filters.account, filters.security, attempt]);

  return (
    <Registro
      embedded
      title={it.lots.title}
      question={it.lots.question}
      period={
        data
          ? `${formatDate(data.as_of)} · ${formatNumber(data.matching)} ${
              data.matching === 1 ? it.lots.lot : it.lots.lots
            }`
          : formatDate(period.end)
      }
      filters={
        data ? (
          <LotsFilters data={data} filters={filters} onFilters={setFilters} />
        ) : (
          <p className="text-[11px] text-muted">—</p>
        )
      }
      grid={
        error ? (
          <div className="py-6">
            <p className="text-[12px] text-neg" role="alert" data-lots-error>
              {it.lots.failed.replace("{message}", error)}
            </p>
            <button
              type="button"
              className="btn btn-ghost mt-3 h-8 px-2 text-[12px]"
              onClick={() => setAttempt((value) => value + 1)}
              data-lots-retry
            >
              {it.lots.retry}
            </button>
          </div>
        ) : !data ? (
          <p className="text-[12px] text-muted" data-lots-loading>
            {it.lots.loading}
          </p>
        ) : (
          <div
            data-lots-ready="1"
            data-lots-as-of={data.as_of}
            data-lots-rows={data.rows.length}
            data-lots-matching={data.matching}
            data-lots-truncated={data.truncated ? "1" : "0"}
            data-lots-empty={data.empty ? "1" : "0"}
          >
            <LotsBody data={data} privacy={privacy} />
          </div>
        )
      }
      status={
        data ? (
          <LotsStatus data={data} privacy={privacy} />
        ) : (
          <p className="text-[11px] text-muted">—</p>
        )
      }
    />
  );
}
