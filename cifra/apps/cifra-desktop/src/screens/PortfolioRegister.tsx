import { useEffect, useState } from "react";

import type { ScreenProps } from "../App";
import type { PortfolioRegisterDto } from "../bindings.specta";
import { Registro } from "../components/EditorialTemplates";
import { Money } from "../components/Money";
import { portfolioRegister } from "../lib/backend";
import {
  formatDate,
  formatDecimalText,
  formatNumber,
  formatPercent,
} from "../lib/format";
import { it, tr } from "../lib/i18n";

interface Filters {
  account: string;
  kind: string;
  currency: string;
}

const NO_FILTERS: Filters = { account: "", kind: "", currency: "" };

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
    <label data-portfolio-filter={name}>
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

function RegisterFilters({
  data,
  filters,
  onFilters,
}: {
  data: PortfolioRegisterDto;
  filters: Filters;
  onFilters: (filters: Filters) => void;
}) {
  const active = filters.account !== "" || filters.kind !== "" || filters.currency !== "";
  return (
    <div className="flex flex-wrap items-end gap-2">
      <div className="grid flex-1 gap-2 sm:grid-cols-3">
        <FilterSelect
          label={it.portfolioRegister.filterAccount}
          all={it.portfolioRegister.allAccounts}
          value={filters.account}
          options={data.accounts}
          name="account"
          onChange={(account) => onFilters({ ...filters, account })}
        />
        <FilterSelect
          label={it.portfolioRegister.filterKind}
          all={it.portfolioRegister.allKinds}
          value={filters.kind}
          options={data.kinds}
          name="kind"
          onChange={(kind) => onFilters({ ...filters, kind })}
        />
        <FilterSelect
          label={it.portfolioRegister.filterCurrency}
          all={it.portfolioRegister.allCurrencies}
          value={filters.currency}
          options={data.currencies}
          name="currency"
          onChange={(currency) => onFilters({ ...filters, currency })}
        />
      </div>
      <button
        type="button"
        className="btn btn-ghost h-8 px-2 text-[12px]"
        onClick={() => onFilters(NO_FILTERS)}
        disabled={!active}
        data-portfolio-reset
      >
        {it.portfolioRegister.reset}
      </button>
    </div>
  );
}

/**
 * Corpo della tavola: una riga per strumento con quote, valore, P/L e peso.
 * Nessun conteggio è fatto qui: righe, pesi e dichiarazioni vengono dal motore.
 */
export function PortfolioRegisterBody({
  data,
  privacy,
}: {
  data: PortfolioRegisterDto;
  privacy: boolean;
}) {
  if (data.empty) {
    return (
      <div className="border-y border-line py-8" data-portfolio-empty-box>
        <p className="text-center font-serif text-[17px]" data-portfolio-empty>
          {data.empty}
        </p>
      </div>
    );
  }

  return (
    <div
      className="overflow-auto"
      role="region"
      aria-label={tr("Registro del portafoglio")}
      tabIndex={0}
    >
      <table className="grid" aria-label={tr("Registro del portafoglio")}>
        <thead>
          <tr>
            <th className="w-full">{it.portfolioRegister.instrument}</th>
            <th className="text-right">{it.portfolioRegister.quantity}</th>
            <th className="text-right">{it.portfolioRegister.value}</th>
            <th className="text-right">{it.portfolioRegister.gain}</th>
            <th className="text-right">{it.portfolioRegister.realized}</th>
            <th className="text-right">{it.portfolioRegister.weight}</th>
          </tr>
        </thead>
        <tbody>
          {data.lines.map((line) => (
            <tr
              key={line.security_id}
              data-portfolio-line={line.security_id}
              data-value={line.market_value.minor}
              data-realized={line.realized_gain.minor}
              data-priced={line.priced ? "1" : "0"}
            >
              <td>
                <div className="max-w-[320px] truncate text-[13px] font-520">{line.name}</div>
                <div className="max-w-[320px] truncate text-[11px] text-muted">
                  {line.kind_label} ·{" "}
                  {line.accounts.map((share) => share.name).join(" · ") || "—"} ·{" "}
                  {line.priced ? it.portfolioRegister.pricedYes : it.portfolioRegister.pricedNo}
                  {line.price_on ? ` · ${formatDate(line.price_on)}` : ""}
                </div>
              </td>
              <td className="tnum text-right text-[12px]">
                {formatDecimalText(line.quantity, undefined, 4)}
              </td>
              <td className="text-right">
                <Money value={line.market_value} privacy={privacy} className="text-[13px]" />
              </td>
              <td className="text-right">
                <Money
                  value={line.unrealized_gain}
                  privacy={privacy}
                  tone="signed"
                  className="text-[13px]"
                />
              </td>
              <td className="text-right">
                <Money
                  value={line.realized_gain}
                  privacy={privacy}
                  tone="signed"
                  className="text-[13px]"
                />
              </td>
              <td className="tnum text-right text-[12px] text-muted">
                {privacy
                  ? "•••••"
                  : Number.isFinite(Number(line.weight))
                    ? formatPercent(Number(line.weight), undefined, 1)
                    : "—"}
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

function RegisterStatus({
  data,
  privacy,
}: {
  data: PortfolioRegisterDto;
  privacy: boolean;
}) {
  return (
    <div data-portfolio-status>
      <div className="flex flex-wrap items-baseline gap-x-4 gap-y-1 text-[12px]">
        <span>
          {formatNumber(data.matching)}{" "}
          {data.matching === 1 ? it.portfolioRegister.positionOne : it.portfolioRegister.positions}
        </span>
        <span className="text-muted">
          {it.portfolioRegister.totalValue}{" "}
          <Money value={data.total_value} privacy={privacy} className="text-[12px]" />
        </span>
        <span className="text-muted">
          {it.portfolioRegister.totalCost}{" "}
          <Money value={data.total_cost} privacy={privacy} className="text-[12px]" />
        </span>
        <span className="text-muted">
          {it.portfolioRegister.totalGain}{" "}
          <Money
            value={data.unrealized_gain}
            privacy={privacy}
            tone="signed"
            className="text-[12px]"
          />
        </span>
        <span className="text-muted">
          {it.portfolioRegister.totalRealized}{" "}
          <Money
            value={data.realized_gain}
            privacy={privacy}
            tone="signed"
            className="text-[12px]"
          />
        </span>
        <span className="text-muted" data-portfolio-as-of>
          {formatDate(data.as_of)}
        </span>
        {data.truncated && (
          <span className="text-warn" data-portfolio-truncated>
            {it.portfolioRegister.truncated
              .replace("{shown}", formatNumber(data.lines.length))
              .replace("{total}", formatNumber(data.matching))}
          </span>
        )}
      </div>
      <p className="mt-1.5 text-[11px] leading-snug text-ink-2" data-portfolio-rule>
        {data.rule}
      </p>
    </div>
  );
}

/** Tavola completa con dati pronti: serve alle storie degli stati. */
export function PortfolioRegisterPreview({
  data,
  privacy = false,
}: {
  data: PortfolioRegisterDto;
  privacy?: boolean;
}) {
  return (
    <Registro
      embedded
      title={it.portfolioRegister.title}
      question={it.portfolioRegister.question}
      period={`${formatDate(data.as_of)} · ${formatNumber(data.matching)} ${
        data.matching === 1 ? it.portfolioRegister.positionOne : it.portfolioRegister.positions
      }`}
      filters={<RegisterFilters data={data} filters={NO_FILTERS} onFilters={() => undefined} />}
      grid={
        <div
          data-portfolio-ready="1"
          data-portfolio-lines={data.lines.length}
          data-portfolio-matching={data.matching}
          data-portfolio-truncated={data.truncated ? "1" : "0"}
          data-portfolio-empty={data.empty ? "1" : "0"}
        >
          <PortfolioRegisterBody data={data} privacy={privacy} />
        </div>
      }
      status={<RegisterStatus data={data} privacy={privacy} />}
    />
  );
}

function errorText(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

/** INV-1 — Portafoglio, template T2: il registro delle posizioni. */
export function PortfolioRegister({
  period,
  privacy,
}: Pick<ScreenProps, "period" | "privacy">) {
  const [filters, setFilters] = useState<Filters>(NO_FILTERS);
  const [data, setData] = useState<PortfolioRegisterDto | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    void portfolioRegister({
      as_of: period.end,
      account_id: filters.account || null,
      kind: filters.kind || null,
      currency: filters.currency || null,
    })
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
  }, [period.end, filters.account, filters.kind, filters.currency]);

  return (
    <Registro
      embedded
      title={it.portfolioRegister.title}
      question={it.portfolioRegister.question}
      period={
        data
          ? `${formatDate(data.as_of)} · ${formatNumber(data.matching)} ${
              data.matching === 1
                ? it.portfolioRegister.positionOne
                : it.portfolioRegister.positions
            }`
          : formatDate(period.end)
      }
      filters={
        data ? (
          <RegisterFilters data={data} filters={filters} onFilters={setFilters} />
        ) : (
          <p className="text-[11px] text-muted">—</p>
        )
      }
      grid={
        error ? (
          <p className="text-[12px] text-neg" role="alert" data-portfolio-error>
            {it.portfolioRegister.failed.replace("{message}", error)}
          </p>
        ) : !data ? (
          <p className="text-[12px] text-muted" data-portfolio-loading>
            {it.portfolioRegister.loading}
          </p>
        ) : (
          <div
            data-portfolio-ready="1"
            data-portfolio-as-of={data.as_of}
            data-portfolio-lines={data.lines.length}
            data-portfolio-matching={data.matching}
            data-portfolio-truncated={data.truncated ? "1" : "0"}
            data-portfolio-empty={data.empty ? "1" : "0"}
            data-portfolio-total-value={data.total_value.minor}
            data-portfolio-total-cost={data.total_cost.minor}
            data-portfolio-total-gain={data.unrealized_gain.minor}
            data-portfolio-total-realized={data.realized_gain.minor}
          >
            <PortfolioRegisterBody data={data} privacy={privacy} />
          </div>
        )
      }
      status={
        data ? (
          <RegisterStatus data={data} privacy={privacy} />
        ) : (
          <p className="text-[11px] text-muted">—</p>
        )
      }
    />
  );
}
