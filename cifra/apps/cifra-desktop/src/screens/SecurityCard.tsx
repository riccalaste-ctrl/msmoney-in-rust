import { useEffect, useState } from "react";

import type { ScreenProps } from "../App";
import type { SecurityCardDto } from "../bindings.specta";
import { Scheda } from "../components/EditorialTemplates";
import { Money } from "../components/Money";
import { securityCard } from "../lib/backend";
import {
  formatCurrencyText,
  formatDate,
  formatDecimalText,
  formatPercent,
} from "../lib/format";
import { it } from "../lib/i18n";

function movementLabel(kind: string): string {
  switch (kind) {
    case "buy":
      return it.securityCard.buy;
    case "sell":
      return it.securityCard.sell;
    case "dividend":
      return it.securityCard.dividend;
    case "coupon":
      return it.securityCard.coupon;
    case "split":
      return it.securityCard.split;
    case "transfer":
      return it.securityCard.transfer;
    default:
      return it.securityCard.incomeKind;
  }
}

function statusLabel(status: string): string {
  return status === "open" ? it.securityCard.open : it.securityCard.closed;
}

function weightText(text: string): string {
  const value = Number(text);
  return Number.isFinite(value) ? formatPercent(value, undefined, 1) : "—";
}

function errorText(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

function Identity({ data }: { data: SecurityCardDto }) {
  return (
    <dl className="space-y-1.5 text-[12px]" data-security-identity>
      <div>
        <dt className="label">{it.securityCard.identity}</dt>
        <dd className="mt-0.5">
          {data.security.kind_label}
          {data.security.ticker ? ` · ${data.security.ticker}` : ""}
          {data.security.isin ? ` · ${data.security.isin}` : ""}
        </dd>
      </div>
      <div className="flex items-baseline justify-between gap-3">
        <dt className="label">{it.securityCard.currency}</dt>
        <dd className="tnum">{data.security.currency}</dd>
      </div>
      <div className="flex items-baseline justify-between gap-3">
        <dt className="label">{it.securityCard.ter}</dt>
        <dd className="tnum">
          {data.security.ter
            ? formatPercent(Number(data.security.ter), undefined, 2)
            : "—"}
        </dd>
      </div>
    </dl>
  );
}

function PositionTab({
  data,
  privacy,
}: {
  data: SecurityCardDto;
  privacy: boolean;
}) {
  return (
    <div className="space-y-5" data-security-position>
      <dl className="grid grid-cols-2 gap-x-6 gap-y-3 text-[12px] md:grid-cols-3">
        <div>
          <dt className="label">{it.securityCard.quantity}</dt>
          <dd className="tnum mt-0.5">
            {formatDecimalText(data.position.quantity, undefined, 4)}
          </dd>
        </div>
        <div>
          <dt className="label">{it.securityCard.price}</dt>
          <dd className="tnum mt-0.5">
            {formatCurrencyText(data.position.price, data.security.currency)}
          </dd>
        </div>
        <div>
          <dt className="label">{it.securityCard.priceOn}</dt>
          <dd className="mt-0.5">
            {data.position.price_on
              ? formatDate(data.position.price_on)
              : it.securityCard.noPrice}
          </dd>
        </div>
        <div>
          <dt className="label">{it.securityCard.averageCost}</dt>
          <dd className="tnum mt-0.5">
            {formatCurrencyText(
              data.position.average_cost,
              data.security.currency,
            )}
          </dd>
        </div>
        <div>
          <dt className="label">{it.securityCard.cost}</dt>
          <dd className="mt-0.5">
            <Money value={data.position.cost} privacy={privacy} />
          </dd>
        </div>
        <div>
          <dt className="label">{it.securityCard.marketValue}</dt>
          <dd className="mt-0.5">
            <Money value={data.position.market_value} privacy={privacy} />
          </dd>
        </div>
        <div>
          <dt className="label">{it.securityCard.weight}</dt>
          <dd className="tnum mt-0.5">
            {privacy ? "•••••" : weightText(data.position.weight)}
          </dd>
        </div>
      </dl>

      <div>
        <h2 className="label">{it.securityCard.contributions}</h2>
        <table
          className="grid mt-2"
          aria-label={it.securityCard.contributions}
          data-security-contributions
        >
          <tbody>
            <tr>
              <th scope="row">{it.securityCard.unrealizedShort}</th>
              <td className="text-right">
                <Money
                  value={data.contributions.unrealized_gain}
                  privacy={privacy}
                  tone="signed"
                />
              </td>
            </tr>
            <tr>
              <th scope="row">{it.securityCard.realized}</th>
              <td className="text-right">
                <Money
                  value={data.contributions.realized_gain}
                  privacy={privacy}
                  tone="signed"
                />
              </td>
            </tr>
            <tr>
              <th scope="row">{it.securityCard.income}</th>
              <td className="text-right">
                <Money
                  value={data.contributions.income}
                  privacy={privacy}
                  tone="signed"
                />
              </td>
            </tr>
            <tr>
              <th scope="row">{it.securityCard.total}</th>
              <td className="text-right" data-security-contribution-total={data.contributions.total.minor}>
                <Money
                  value={data.contributions.total}
                  privacy={privacy}
                  tone="signed"
                />
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </div>
  );
}

function LotsTab({
  data,
  privacy,
}: {
  data: SecurityCardDto;
  privacy: boolean;
}) {
  if (data.lots.length === 0) {
    return (
      <p className="py-6 text-[13px] text-muted" data-security-lots-empty>
        {it.securityCard.emptyLots}
      </p>
    );
  }
  return (
    <div
      className="overflow-auto"
      role="region"
      aria-label={it.securityCard.lotsTable}
      tabIndex={0}
    >
      <table className="grid" aria-label={it.securityCard.lotsTable}>
        <thead>
          <tr>
            <th>{it.securityCard.acquiredOn}</th>
            <th>{it.securityCard.account}</th>
            <th className="text-right">{it.securityCard.quantityOpen}</th>
            <th className="text-right">{it.securityCard.quantityDisposed}</th>
            <th className="text-right">{it.securityCard.unitCost}</th>
            <th className="text-right">{it.securityCard.cost}</th>
            <th className="text-right">{it.securityCard.lotValue}</th>
            <th className="text-right">{it.securityCard.lotRealized}</th>
            <th>{it.securityCard.status}</th>
          </tr>
        </thead>
        <tbody>
          {data.lots.map((lot) => (
            <tr
              key={lot.id}
              data-security-lot={lot.id}
              data-lot-status={lot.status}
              data-lot-realized={lot.realized_gain.minor}
            >
              <td className="tnum whitespace-nowrap text-[12px]">
                {formatDate(lot.acquired_on)}
              </td>
              <td>
                <div className="max-w-[160px] truncate text-[12px]">
                  {lot.account}
                </div>
              </td>
              <td className="tnum text-right text-[12px]">
                {formatDecimalText(lot.quantity_open, undefined, 4)}
              </td>
              <td className="tnum text-right text-[12px] text-muted">
                {formatDecimalText(lot.quantity_disposed, undefined, 4)}
              </td>
              <td className="tnum whitespace-nowrap text-right text-[12px]">
                {formatCurrencyText(lot.unit_cost, lot.cost_currency)}
              </td>
              <td className="text-right">
                <Money value={lot.cost} privacy={privacy} className="text-[12px]" />
              </td>
              <td className="text-right">
                <Money
                  value={lot.market_value}
                  privacy={privacy}
                  className="text-[12px]"
                />
              </td>
              <td className="text-right">
                <Money
                  value={lot.realized_gain}
                  privacy={privacy}
                  tone="signed"
                  className="text-[12px]"
                />
              </td>
              <td className="whitespace-nowrap text-[12px]">
                {statusLabel(lot.status)}
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

function MovementsTab({
  data,
  privacy,
}: {
  data: SecurityCardDto;
  privacy: boolean;
}) {
  if (data.movements.length === 0) {
    return (
      <p className="py-6 text-[13px] text-muted" data-security-movements-empty>
        {it.securityCard.emptyMovements}
      </p>
    );
  }
  return (
    <div
      className="overflow-auto"
      role="region"
      aria-label={it.securityCard.movementsTable}
      tabIndex={0}
    >
      <table className="grid" aria-label={it.securityCard.movementsTable}>
        <thead>
          <tr>
            <th>{it.securityCard.on}</th>
            <th>{it.securityCard.kind}</th>
            <th className="text-right">{it.securityCard.quantity}</th>
            <th className="text-right">{it.securityCard.amount}</th>
            <th>{it.securityCard.note}</th>
          </tr>
        </thead>
        <tbody>
          {data.movements.map((movement, index) => (
            <tr
              key={`${movement.on}-${movement.kind}-${index}`}
              data-security-movement={movement.kind}
              data-movement-amount={movement.amount.minor}
            >
              <td className="tnum whitespace-nowrap text-[12px]">
                {formatDate(movement.on)}
              </td>
              <td className="text-[12px]">{movementLabel(movement.kind)}</td>
              <td className="tnum text-right text-[12px]">
                {movement.quantity
                  ? formatDecimalText(movement.quantity, undefined, 4)
                  : "—"}
              </td>
              <td className="text-right">
                {movement.amount.minor === 0 ? (
                  <span className="text-muted">—</span>
                ) : (
                  <Money
                    value={movement.amount}
                    privacy={privacy}
                    className="text-[12px]"
                  />
                )}
              </td>
              <td>
                <div className="max-w-[240px] truncate text-[12px] text-muted">
                  {movement.memo || "—"}
                </div>
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

function PricesTab({ data }: { data: SecurityCardDto }) {
  if (data.prices.length === 0) {
    return (
      <p className="py-6 text-[13px] text-muted" data-security-prices-empty>
        {it.securityCard.emptyPrices}
      </p>
    );
  }
  return (
    <div>
      <p className="text-[12px] text-muted">
        {it.securityCard.history.replace(
          "{count}",
          String(data.prices.length),
        )}
      </p>
      <table
        className="grid mt-2"
        aria-label={it.securityCard.pricesTable}
        data-security-prices
      >
        <thead>
          <tr>
            <th>{it.securityCard.on}</th>
            <th className="text-right">{it.securityCard.price}</th>
          </tr>
        </thead>
        <tbody>
          {data.prices.map((price) => (
            <tr key={price.on} data-price-on={price.on}>
              <td className="tnum text-[12px]">{formatDate(price.on)}</td>
              <td className="tnum text-right text-[12px]">
                {formatCurrencyText(price.value, data.security.currency)}
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

/** Scheda pronta, per le storie degli stati. */
export function SecurityCardPreview({
  data,
  privacy = false,
}: {
  data: SecurityCardDto;
  privacy?: boolean;
}) {
  return (
    <div
      data-security-card-ready="1"
      data-security-id={data.security.id}
      data-security-value={data.position.market_value.minor}
      data-security-lots={data.lots.length}
      data-security-movements={data.movements.length}
      data-security-realized={data.contributions.realized_gain.minor}
    >
    <Scheda
      embedded
      title={it.securityCard.title}
      question={it.securityCard.question}
      period={formatDate(data.as_of)}
      figure={
        <Money value={data.position.market_value} privacy={privacy} />
      }
      tabs={[
        { label: it.securityCard.position, content: <PositionTab data={data} privacy={privacy} /> },
        { label: it.securityCard.lots, content: <LotsTab data={data} privacy={privacy} /> },
        { label: it.securityCard.movements, content: <MovementsTab data={data} privacy={privacy} /> },
        { label: it.securityCard.prices, content: <PricesTab data={data} /> },
      ]}
      margin={
        <div className="space-y-4" data-security-margin>
          <Identity data={data} />
          <div>
            <h2 className="label">{it.securityCard.rule}</h2>
            <p className="mt-1 text-[11px] leading-relaxed text-muted" data-security-rule>
              {data.rule}
            </p>
          </div>
          {data.missing.length > 0 && (
            <div data-security-missing>
              <h2 className="label">{it.securityCard.missing}</h2>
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

/** INV-1a — Scheda strumento, template T3: identità, posizione, lotti,
 * contributi, movimenti e storico prezzi, tutti dal motore. */
export function SecurityCard({
  bundle,
  period,
  privacy,
}: Pick<ScreenProps, "bundle" | "period" | "privacy">) {
  // Il periodo selezionato nella shell (anche quello suggerito dai dati
  // dimostrativi) non è ancora la risposta dell'archivio vivo: finché il
  // motore non ha risposto si usano dati e data della busta, così la scheda
  // non chiede una data che il server non conosce.
  const live = period.end === bundle.periods[0]?.end;
  const asOf = live ? period.end : (bundle.periods[0]?.end ?? period.end);
  const portfolio = live ? (period.portfolio ?? bundle.portfolio) : bundle.portfolio;
  const initial =
    portfolio?.positions[0]?.security_id ??
    portfolio?.securities[0]?.id ??
    "";
  const [selected, setSelected] = useState(initial);
  const [data, setData] = useState<SecurityCardDto | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  // Gli id della busta dimostrativa statica non sono quelli dell'archivio vivo:
  // un rifiuto del motore per lo strumento iniziale diventa un invito a
  // sceglierne uno dall'elenco, non un errore di caricamento.
  const [unknownSecurity, setUnknownSecurity] = useState(false);
  const [attempt, setAttempt] = useState(0);

  // Il primo render usa i dati dimostrativi statici; quando arriva l'archivio
  // vivo lo strumento iniziale viene adottato se quello scelto non esiste.
  useEffect(() => {
    if (!initial) return;
    setSelected((current) => {
      if (current === initial) return current;
      const known =
        (portfolio?.positions ?? []).some(
          (position) => position.security_id === current,
        ) ||
        (portfolio?.securities ?? []).some((security) => security.id === current);
      return known ? current : initial;
    });
  }, [initial, portfolio]);

  useEffect(() => {
    if (!selected) return;
    let cancelled = false;
    setLoading(true);
    void securityCard({ security_id: selected, as_of: asOf })
      .then((next) => {
        if (cancelled) return;
        setData(next);
        setError(null);
        setUnknownSecurity(false);
      })
      .catch((cause: unknown) => {
        if (cancelled) return;
        setData(null);
        const message = errorText(cause);
        const notFound = /non trovato/i.test(message);
        setUnknownSecurity(notFound);
        setError(notFound ? null : message);
      })
      .finally(() => {
        if (!cancelled) setLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [selected, asOf, attempt]);

  const options =
    data?.securities ??
    (portfolio?.securities ?? [])
      .map((security) => ({
        id: security.id,
        label: security.ticker
          ? `${security.name} · ${security.ticker}`
          : security.name,
      }))
      .sort((a, b) => a.label.localeCompare(b.label));

  const picker = (
    <label data-security-select>
      <span className="label">{it.securityCard.instrument}</span>
      <select
        className="field mt-1 h-8 w-full text-[12px]"
        value={selected}
        onChange={(event) => setSelected(event.target.value)}
        aria-label={it.securityCard.instrument}
      >
        {options.map((option) => (
          <option key={option.id} value={option.id}>
            {option.label}
          </option>
        ))}
      </select>
    </label>
  );

  if (!selected) {
    return (
      <Scheda
        embedded
        title={it.securityCard.title}
        question={it.securityCard.question}
        period={formatDate(asOf)}
        figure="—"
        tabs={[
          {
            label: it.securityCard.position,
            content: (
              <p className="py-6 text-[13px] text-muted" data-security-empty>
                {it.securityCard.noSecurities}
              </p>
            ),
          },
        ]}
      />
    );
  }

  if (!error && !data && unknownSecurity) {
    return (
      <Scheda
        embedded
        title={it.securityCard.title}
        question={it.securityCard.question}
        period={formatDate(asOf)}
        figure="—"
        tabs={[
          {
            label: it.securityCard.position,
            content: (
              <p className="py-6 text-[13px] text-muted" data-security-choose>
                {it.securityCard.chooseSecurity}
              </p>
            ),
          },
        ]}
        margin={picker}
      />
    );
  }

  if (error) {
    return (
      <Scheda
        embedded
        title={it.securityCard.title}
        question={it.securityCard.question}
        period={formatDate(asOf)}
        figure="—"
        tabs={[
          {
            label: it.securityCard.position,
            content: (
              <div className="py-6">
                <p className="text-[12px] text-neg" role="alert" data-security-error>
                  {it.securityCard.failed.replace("{message}", error)}
                </p>
                <button
                  type="button"
                  className="btn btn-ghost mt-3 h-8 px-2 text-[12px]"
                  onClick={() => setAttempt((value) => value + 1)}
                  data-security-retry
                >
                  {it.securityCard.retry}
                </button>
              </div>
            ),
          },
        ]}
        margin={picker}
      />
    );
  }

  if (!data || loading) {
    return (
      <Scheda
        embedded
        title={it.securityCard.title}
        question={it.securityCard.question}
        period={formatDate(asOf)}
        figure="—"
        tabs={[
          {
            label: it.securityCard.position,
            content: (
              <p className="py-6 text-[12px] text-muted" data-security-loading>
                {it.securityCard.loading}
              </p>
            ),
          },
        ]}
        margin={picker}
      />
    );
  }

  return (
    <div
      data-security-card-ready="1"
      data-security-id={data.security.id}
      data-security-value={data.position.market_value.minor}
      data-security-lots={data.lots.length}
      data-security-movements={data.movements.length}
      data-security-realized={data.contributions.realized_gain.minor}
    >
      <Scheda
        embedded
        title={it.securityCard.title}
        question={it.securityCard.question}
        period={formatDate(data.as_of)}
        figure={
          <Money value={data.position.market_value} privacy={privacy} />
        }
        tabs={[
          {
            label: it.securityCard.position,
            content: <PositionTab data={data} privacy={privacy} />,
          },
          {
            label: it.securityCard.lots,
            content: <LotsTab data={data} privacy={privacy} />,
          },
          {
            label: it.securityCard.movements,
            content: <MovementsTab data={data} privacy={privacy} />,
          },
          {
            label: it.securityCard.prices,
            content: <PricesTab data={data} />,
          },
        ]}
        margin={
          <div className="space-y-4">
            {picker}
            <Identity data={data} />
            <div>
              <h2 className="label">{it.securityCard.rule}</h2>
              <p
                className="mt-1 text-[11px] leading-relaxed text-muted"
                data-security-rule
              >
                {data.rule}
              </p>
            </div>
            {data.missing.length > 0 && (
              <div data-security-missing>
                <h2 className="label">{it.securityCard.missing}</h2>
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
