import type { ScreenProps } from "../App";
import { Card, Stat } from "../components/Card";
import { Icon } from "../components/Icons";
import { Money } from "../components/Money";
import { SecurityOperations } from "../components/SecurityOperations";
import { SecurityPrices } from "../components/SecurityPrices";
import { BenchmarkPanel } from "../components/BenchmarkPanel";
import {
  formatCurrencyText,
  formatDate,
  formatDecimalText,
  formatPercent,
  formatPercentText,
} from "../lib/format";
import { it, tr } from "../lib/i18n";

export function Portfolio({ bundle, period, privacy, section = "positions", onBundle }: ScreenProps) {
  const portfolio = bundle.portfolio;
  const allocation = section === "allocation";
  return (
    <div className="grid grid-cols-12 gap-4">
      <Card className="col-span-12" title={it.portfolio.title} hint={`${it.portfolio.positions} · ${formatDate(portfolio.as_of)}`}>
        <div className="grid grid-cols-2 gap-6 md:grid-cols-3 xl:grid-cols-5">
          <Stat label={it.portfolio.value} value={<Money value={portfolio.total_value} privacy={privacy} />} />
          <Stat label={it.portfolio.cost} value={<Money value={portfolio.total_cost} privacy={privacy} />} />
          <Stat
            label={it.portfolio.gain}
            value={<Money value={portfolio.unrealized_gain} privacy={privacy} tone="signed" />}
            tone={portfolio.unrealized_gain.minor >= 0 ? "pos" : "neg"}
          />
          <Stat
            label={it.portfolio.realizedGain}
            value={<Money value={portfolio.realized_gain} privacy={privacy} tone="signed" />}
            tone={portfolio.realized_gain.minor >= 0 ? "pos" : "neg"}
            note={it.portfolio.realizedHint}
          />
          <Stat
            label={it.portfolio.returnOnCost}
            value={
              privacy
                ? "•••••"
                : portfolio.total_cost.minor === 0
                ? "—"
                : formatPercent(portfolio.unrealized_gain.minor / portfolio.total_cost.minor)
            }
            note={tr("Non realizzato, al lordo di imposte")}
          />
        </div>
        <div className="mt-5 border-t border-line pt-4">
          <div className="grid grid-cols-2 gap-4 md:grid-cols-4">
            <Stat
              label={it.portfolio.periodReturn}
              value={privacy ? "•••••" : period.performance.return_rate ?? "—"}
              note={it.portfolio.performanceHint}
            />
            <Stat
              label={it.portfolio.periodStart}
              value={<Money value={period.performance.start_value} privacy={privacy} />}
            />
            <Stat
              label={it.portfolio.netFlows}
              value={<Money value={period.performance.net_flows} privacy={privacy} tone="signed" />}
            />
            <Stat
              label={it.portfolio.periodEnd}
              value={<Money value={period.performance.end_value} privacy={privacy} />}
            />
          </div>
        </div>
        <p className="mt-4 flex items-center gap-1.5 text-[11px] text-muted">
          <Icon name="alert" size={13} />
          {it.portfolio.demoPrices}
        </p>
      </Card>

      {!allocation && <SecurityOperations bundle={bundle} onBundle={onBundle} />}

      {!allocation && <SecurityPrices bundle={bundle} onBundle={onBundle} />}

      {!allocation && <BenchmarkPanel period={period} privacy={privacy} />}

      {!allocation && (
      <Card className="col-span-12" title={it.portfolio.positions}>
        {portfolio.positions.length === 0 ? (
          <p className="py-10 text-center text-[13px] text-muted">{it.portfolio.empty}</p>
        ) : (
          <div className="overflow-auto" role="region" aria-label={tr("Posizioni in portafoglio")} tabIndex={0}>
            <table className="grid" aria-label={tr("Posizioni in portafoglio")}>
              <thead>
                <tr>
                  <th>{it.portfolio.positions}</th>
                  <th className="text-right">{it.portfolio.quantity}</th>
                  <th className="text-right">{it.portfolio.averageCost}</th>
                  <th className="text-right">{it.portfolio.price}</th>
                  <th className="text-right">{it.portfolio.value}</th>
                  <th className="text-right">{it.portfolio.gain}</th>
                  <th className="text-right">{it.portfolio.weight}</th>
                </tr>
              </thead>
              <tbody>
                {portfolio.positions.map((position) => (
                  <tr key={position.security_id}>
                    <td>
                      <div className="text-[13px] font-520">{position.name}</div>
                      <div className="text-[11px] text-muted">
                        {tr(position.kind)} ·{" "}
                        {position.priced ? it.portfolio.pricedYes : it.portfolio.pricedNo}
                      </div>
                    </td>
                    <td className="tnum text-right text-[12px]">{formatDecimalText(position.quantity, undefined, 4)}</td>
                    <td className="tnum text-right text-[12px]">
                      {privacy
                        ? "•••••"
                        : formatCurrencyText(
                            position.average_cost,
                            position.market_value.currency,
                            undefined,
                            4,
                          )}
                    </td>
                    <td className="tnum text-right text-[12px]">
                      {privacy
                        ? "•••••"
                        : formatCurrencyText(
                            position.price,
                            position.market_value.currency,
                            undefined,
                            4,
                          )}
                    </td>
                    <td className="text-right">
                      <Money value={position.market_value} privacy={privacy} className="text-[13px]" />
                    </td>
                    <td className="text-right">
                      <Money
                        value={position.unrealized_gain}
                        privacy={privacy}
                        tone="signed"
                        className="text-[13px]"
                      />
                    </td>
                    <td className="tnum text-right text-[12px] text-muted">{privacy ? "•••••" : formatPercentText(position.weight)}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </Card>
      )}

      {allocation && (
      <Card className="col-span-12" title={it.portfolio.allocation}>
        <ul className="space-y-4">
          {portfolio.allocation.map((slice, index) => (
            <li key={slice.label}>
              <div className="mb-1.5 flex items-baseline justify-between gap-3">
                <span className="flex items-center gap-2 text-[13px]">
                  <i className="h-2.5 w-2.5 rounded-[2px]" style={{ background: `var(--cat-${index + 1})` }} />
                  {tr(slice.label)}
                </span>
                <span className="tnum text-[12px] text-muted">{privacy ? "•••••" : formatPercentText(slice.weight)}</span>
              </div>
              <div className="h-[6px] overflow-hidden rounded-full bg-brand-soft/60">
                <div
                  className="h-full rounded-full"
                  style={{
                    width: slice.weight.replace(",", ".").replace("%", ""),
                    background: `var(--cat-${index + 1})`,
                  }}
                />
              </div>
              <div className="mt-1 flex justify-between text-[11px] text-muted">
                <span>{it.portfolio.value}</span>
                <Money value={slice.value} privacy={privacy} />
              </div>
            </li>
          ))}
        </ul>
        <div className="hairline mt-5 pt-4 text-[11px] leading-relaxed text-muted">
          {tr("La composizione usa i valori di mercato dei lotti. Nessun ribilanciamento automatico: gli obiettivi di allocazione sono scelte dell'utente.")}
        </div>
      </Card>
      )}
    </div>
  );
}
