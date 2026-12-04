import { useState } from "react";
import type { ScreenProps } from "../App";
import { BudgetList } from "../components/BudgetList";
import { Card, Stat } from "../components/Card";
import { Sparkline } from "../components/Charts";
import { Icon } from "../components/Icons";
import { InsightList } from "../components/InsightList";
import { Money } from "../components/Money";
import { SankeyChart } from "../components/SankeyChart";
import { setInsightSilenced } from "../lib/backend";
import { formatDate, formatMonthYear, formatPercentText } from "../lib/format";
import { it, tr } from "../lib/i18n";

export function Overview({ bundle, period, privacy, onNavigate, onOpenLedger, onBundle }: ScreenProps) {
  const { overview } = period;
  const netWorth = overview.net_worth;
  const accounts = bundle.accounts
    .filter((account) => account.kind === "asset" && account.in_overview)
    .slice(0, 4);
  const positions = bundle.portfolio.positions.slice(0, 4);
  const invoices = bundle.billing.invoices.slice(0, 3);
  const topExpenses = overview.statement.expenses.slice(0, 3);
  const passive = overview.passive;
  const scheduledIncome = passive.calendar.filter((item) => item.scheduled);
  const incomeKindLabel = (kind: string) => {
    switch (kind) {
      case "dividend":
        return tr("Dividendo");
      case "coupon":
        return tr("Cedola");
      case "rent":
        return tr("Affitto");
      default:
        return tr("Altro provento");
    }
  };
  const monthlySavings = overview.monthly.map((flow) => ({
    date: flow.month,
    label: flow.label,
    value: flow.net,
  }));
  const [insightBusy, setInsightBusy] = useState(false);
  const [insightError, setInsightError] = useState<string | null>(null);

  async function changeInsight(id: string | null, silenced: boolean) {
    setInsightBusy(true);
    setInsightError(null);
    try {
      onBundle(await setInsightSilenced({ id, silenced }));
    } catch (cause) {
      setInsightError(
        cause instanceof Error
          ? cause.message
          : silenced
            ? it.insight.silenceError
            : it.insight.restoreError,
      );
    } finally {
      setInsightBusy(false);
    }
  }

  return (
    <div className="grid grid-cols-12 gap-4">
      <Card
        className="col-span-12"
        title={it.overview.sankeyTitle}
        hint={it.overview.sankeyHint}
        action={
          <span className="chip">
            <Icon name="overview" size={13} />
            {formatMonthYear(overview.period_start)}
          </span>
        }
      >
        <SankeyChart data={overview.sankey} privacy={privacy} onOpenLedger={onOpenLedger} />
      </Card>

      <Card className="col-span-12 md:col-span-4" title={it.overview.netWorth} hint={it.overview.netWorthHint}>
        <div className="hero-figure text-[34px]">
          <Money value={netWorth.net} privacy={privacy} />
        </div>
        <div className="mt-3">
          <Sparkline
            points={bundle.wealth.history.map((point) => ({ date: point.date, label: point.label, value: point.net }))}
            privacy={privacy}
          />
        </div>
        <dl className="mt-3 grid grid-cols-2 gap-x-4 gap-y-2 text-[12px]">
          <div>
            <dt className="text-muted">{tr("Attività")}</dt>
            <dd className="tnum mt-0.5 text-pos">
              <Money value={netWorth.assets} privacy={privacy} />
            </dd>
          </div>
          <div>
            <dt className="text-muted">{tr("Passività")}</dt>
            <dd className="tnum mt-0.5 text-neg">
              <Money value={netWorth.liabilities} privacy={privacy} />
            </dd>
          </div>
        </dl>
        <button
          type="button"
          className="btn btn-ghost mt-4 h-7 px-2 text-[12px] text-brand"
          onClick={() => onNavigate("wealth")}
        >
          {tr("Apri il patrimonio")} <Icon name="arrowRight" size={13} />
        </button>
      </Card>

      <Card className="col-span-12 md:col-span-4" title={it.overview.accounts}>
        <ul className="space-y-0.5">
          {accounts.map((account) => (
            <li key={account.id} className="flex items-center justify-between gap-3" style={{ height: "var(--row-h)" }}>
              <span className="flex min-w-0 items-center gap-2">
                <span className="h-1.5 w-1.5 shrink-0 rounded-full bg-brand/70" />
                <span className="truncate text-[13px]">{account.name}</span>
                {account.currency !== overview.base && (
                  <span className="chip h-5 shrink-0 px-1.5 text-[10px]">{account.currency}</span>
                )}
              </span>
              <span className="text-right">
                <Money className="text-[13px]" value={account.balance} privacy={privacy} tone="signed" />
                {account.converted_balance && account.currency !== overview.base && (
                  <span className="block text-[10px] text-muted">
                    <Money value={account.converted_balance} privacy={privacy} />
                  </span>
                )}
              </span>
            </li>
          ))}
        </ul>
        <div className="hairline mt-3 pt-3">
          <div className="flex items-center justify-between text-[12px]">
            <span className="text-muted">{tr("Liquidità")}</span>
            <Money value={netWorth.liquid} privacy={privacy} />
          </div>
          <div className="mt-1.5 flex items-center justify-between text-[12px]">
            <span className="text-muted">{tr("Investito")}</span>
            <Money value={netWorth.invested} privacy={privacy} />
          </div>
        </div>
      </Card>

      <Card
        className="col-span-12 md:col-span-4"
        title={it.overview.upcoming}
        hint={`${tr("Entro 30 giorni")} · ${formatDate(overview.period_end)}`}
      >
        {overview.upcoming.length === 0 ? (
          <p className="py-6 text-center text-[13px] text-muted">{it.overview.noUpcoming}</p>
        ) : (
          <ul className="space-y-2.5">
            {overview.upcoming.map((item) => (
              <li key={item.id} className="flex items-start justify-between gap-3">
                <div className="min-w-0">
                  <div className="truncate text-[13px]">{item.name}</div>
                  <div className="text-[11px] text-muted">
                    {formatDate(item.due_on)} ·{" "}
                    {item.days === 1 ? tr("tra 1 giorno") : tr("tra {n} giorni", { n: item.days })}
                  </div>
                </div>
                <Money className="text-[13px]" value={item.amount} privacy={privacy} tone="signed" />
              </li>
            ))}
          </ul>
        )}
      </Card>

      <Card className="col-span-12 xl:col-span-6" title={it.overview.portfolio} onOpen={() => onNavigate("portfolio")}>
        <div className="flex flex-wrap items-end gap-8">
          <Stat label={it.portfolio.value} value={<Money value={bundle.portfolio.total_value} privacy={privacy} />} />
          <Stat
            label={it.portfolio.gain}
            value={<Money value={bundle.portfolio.unrealized_gain} privacy={privacy} tone="signed" />}
            tone={bundle.portfolio.unrealized_gain.minor >= 0 ? "pos" : "neg"}
          />
        </div>
        <ul className="mt-5 space-y-2.5">
          {bundle.portfolio.allocation.map((slice, index) => (
            <li key={slice.label}>
              <div className="mb-1 flex items-center justify-between text-[12px]">
                <span className="flex items-center gap-2">
                  <i className="h-2 w-2 rounded-full" style={{ background: `var(--cat-${index + 1})` }} />
                  {slice.label}
                </span>
                <span className="tnum text-muted">{privacy ? "•••••" : slice.weight}</span>
              </div>
              <div className="h-[5px] overflow-hidden rounded-full bg-brand-soft/60">
                <div
                  className="h-full rounded-full"
                  style={{
                    width: slice.weight.replace(",", ".").replace("%", ""),
                    background: `var(--cat-${index + 1})`,
                  }}
                />
              </div>
            </li>
          ))}
        </ul>
        {positions.length > 0 && (
          <div className="hairline mt-4 pt-3">
            <div className="flex items-baseline justify-between gap-2">
              <div className="label">{it.portfolio.positions}</div>
              <span className="text-[10px] text-muted">{bundle.portfolio.positions.length}</span>
            </div>
            <ul className="mt-2 space-y-1.5">
              {positions.map((position) => (
                <li key={position.security_id} className="flex items-baseline justify-between gap-2 text-[12px]">
                  <span className="min-w-0 truncate">{position.name}</span>
                  <span className="flex shrink-0 items-baseline gap-2">
                    <span className="tnum text-[10px] text-muted">
                      {privacy ? "•••••" : position.weight}
                    </span>
                    <Money value={position.market_value} privacy={privacy} />
                  </span>
                </li>
              ))}
            </ul>
          </div>
        )}
        <p className="mt-3 text-[11px] text-muted">{it.portfolio.demoPrices}</p>
      </Card>

      <Card className="col-span-12 sm:col-span-6 xl:col-span-3" title={`${it.overview.budget} · ${formatMonthYear(overview.period_start)}`}>
        {overview.budgets.length === 0 ? (
          <p className="py-6 text-center text-[13px] text-muted">{it.overview.noBudget}</p>
        ) : (
          <BudgetList budgets={overview.budgets} privacy={privacy} compact />
        )}
      </Card>

      <Card
        className="col-span-12 sm:col-span-6 xl:col-span-3"
        title={it.billing.title}
        onOpen={() => onNavigate("billing")}
      >
        <div className="label">{it.billing.outstanding}</div>
        <div className="hero-figure mt-1 text-[26px]">
          <Money value={bundle.billing.outstanding} privacy={privacy} />
        </div>
        <div className="hairline mt-3 flex items-baseline justify-between pt-3 text-[11px]">
          <span className="text-muted">
            {tr("{n} aperte", { n: bundle.billing.open_count })}
          </span>
          <span className={bundle.billing.overdue_count > 0 ? "text-neg" : "text-muted"}>
            {tr("{n} scadute", { n: bundle.billing.overdue_count })}
          </span>
        </div>
        {bundle.billing.overdue_count > 0 && (
          <div className="mt-1 flex items-baseline justify-between text-[10px] text-muted">
            <span>{it.billing.overdue}</span>
            <Money value={bundle.billing.overdue} privacy={privacy} />
          </div>
        )}
        {invoices.length > 0 && (
          <ul className="hairline mt-3 space-y-2 pt-3">
            {invoices.map((invoice) => {
              const status = invoice.overdue
                ? it.billing.statusOverdue
                : invoice.status === "paid"
                  ? it.billing.statusPaid
                  : it.billing.statusOpen;
              return (
                <li key={invoice.id}>
                  <div className="flex items-baseline justify-between gap-2 text-[11px]">
                    <span className="min-w-0 truncate">{invoice.customer}</span>
                    <Money className="shrink-0" value={invoice.amount} privacy={privacy} />
                  </div>
                  <div className="mt-0.5 flex items-baseline justify-between gap-2 text-[10px] text-muted">
                    <span className="truncate">{status}</span>
                    <span className="shrink-0">{invoice.number}</span>
                  </div>
                </li>
              );
            })}
          </ul>
        )}
      </Card>

      <Card className="col-span-12 xl:col-span-6" title={it.overview.statement}>
        <dl className="space-y-2.5 text-[13px]">
          <div className="flex items-baseline justify-between">
            <dt className="text-ink-2">{it.overview.income}</dt>
            <dd className="tnum text-pos">
              <Money value={overview.statement.total_income} privacy={privacy} />
            </dd>
          </div>
          <div className="flex items-baseline justify-between">
            <dt className="text-ink-2">{it.overview.expenses}</dt>
            <dd className="tnum text-neg">
              <Money value={overview.statement.total_expenses} privacy={privacy} />
            </dd>
          </div>
          <div className="hairline flex items-baseline justify-between pt-2.5">
            <dt className="font-560">{it.overview.saved}</dt>
            <dd className="tnum font-560">
              <Money value={overview.statement.net} privacy={privacy} tone="signed" />
            </dd>
          </div>
        </dl>
        <div className="mt-3 flex items-center justify-between text-[11px] text-muted">
          <span>{tr("Tasso di risparmio")}</span>
          <span className="tnum text-ink-2">{formatPercentText(overview.statement.savings_rate)}</span>
        </div>
        {topExpenses.length > 0 && (
          <div className="hairline mt-3 pt-3">
            <div className="label">{it.overview.topExpenses}</div>
            <ul className="mt-2 space-y-1">
              {topExpenses.map((category) => (
                <li key={category.id} className="flex items-baseline justify-between gap-2 text-[11px]">
                  <span className="min-w-0 truncate">{category.name}</span>
                  <Money className="shrink-0 text-[11px]" value={category.total} privacy={privacy} />
                </li>
              ))}
            </ul>
          </div>
        )}
        <div className="hairline mt-3 pt-3">
          <div className="flex items-baseline justify-between gap-2">
            <div className="label">{it.overview.monthlySavings}</div>
            <span className="text-[10px] text-muted">{it.overview.last12Months}</span>
          </div>
          <div className="mt-1">
            <Sparkline points={monthlySavings} height={44} privacy={privacy} ariaLabel={tr("Andamento del risparmio mensile")} />
          </div>
        </div>
        <button
          type="button"
          className="btn btn-ghost mt-3 h-7 px-2 text-[12px] text-brand"
          onClick={() => onNavigate("analysis")}
        >
          {tr("Leggi l'analisi")} <Icon name="arrowRight" size={13} />
        </button>
      </Card>

      <Card className="col-span-12 xl:col-span-6" title={it.overview.insights} hint={tr("Regole deterministiche, spiegate")}>
        <InsightList
          insights={overview.insights.slice(0, 3)}
          silenced={overview.silenced_insights}
          privacy={privacy}
          busy={insightBusy}
          error={insightError}
          emptyText={it.overview.noInsight}
          compact
          onSilence={(id) => void changeInsight(id, true)}
          onRestore={() => void changeInsight(null, false)}
        />
        {overview.insights.length > 3 && (
          <button
            type="button"
            className="btn btn-ghost mt-3 h-7 px-2 text-[12px] text-brand"
            onClick={() => onNavigate("analysis")}
          >
            {tr("Altre {n} osservazioni", { n: overview.insights.length - 3 })}{" "}
            <Icon name="arrowRight" size={13} />
          </button>
        )}
      </Card>

      <Card className="col-span-12" title={it.overview.passive} hint={it.overview.passiveHint}>
        <div className="grid gap-5 sm:grid-cols-3 xl:grid-cols-5 xl:gap-6">
          <Stat
            label={tr("Ultimi 12 mesi")}
            value={<Money value={passive.trailing} privacy={privacy} />}
          />
          <Stat
            label={tr("Media mensile")}
            value={<Money value={passive.monthly_average} privacy={privacy} />}
          />
          <div className="sm:border-l sm:border-line sm:pl-6">
            <div className="label">
              {passive.forecast_basis === "scheduled"
                ? tr("Previsione 12 mesi, dati inseriti")
                : tr("Previsione 12 mesi, su base storica")}
            </div>
            <div className="mt-1 text-[26px]">
              <Money value={passive.forecast_12m} privacy={privacy} tone="signed" />
            </div>
          </div>
          <Stat
            label={tr("Yield on cost")}
            value={privacy ? "•••••" : passive.yield_on_cost ?? "—"}
            note={tr("Proventi 12 mesi sul costo")}
          />
          <Stat
            label={tr("Yield corrente")}
            value={privacy ? "•••••" : passive.current_yield ?? "—"}
            note={tr("Proventi 12 mesi sul valore")}
          />
        </div>

        <div className="mt-5 grid gap-5 border-t border-line pt-4 lg:grid-cols-2">
          <section aria-labelledby="passive-calendar">
            <h3 id="passive-calendar" className="label">
              {tr("Prossimi 12 mesi")}
            </h3>
            {scheduledIncome.length === 0 ? (
              <p className="mt-3 text-[12px] text-muted">
                {tr("Nessun provento futuro inserito.")}
              </p>
            ) : (
              <div className="mt-2 overflow-auto" role="region" aria-label={tr("Calendario proventi")} tabIndex={0}>
                <table className="grid" aria-label={tr("Calendario proventi")}>
                  <thead>
                    <tr>
                      <th>{tr("Data")}</th>
                      <th>{tr("Provento")}</th>
                      <th className="text-right">{tr("Lordo")}</th>
                    </tr>
                  </thead>
                  <tbody>
                    {scheduledIncome.map((item) => (
                      <tr key={`${item.date}-${item.label}-${item.kind}`}>
                        <td className="tnum text-[12px]">{formatDate(item.date)}</td>
                        <td>
                          <div className="text-[12px] font-520">{item.label}</div>
                          <div className="text-[11px] text-muted">{incomeKindLabel(item.kind)}</div>
                        </td>
                        <td className="text-right">
                          <Money value={item.gross} privacy={privacy} className="text-[12px]" />
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            )}
          </section>
          <section aria-labelledby="passive-instruments">
            <h3 id="passive-instruments" className="label">
              {tr("Rendimento per strumento")}
            </h3>
            {passive.instruments.length === 0 ? (
              <p className="mt-3 text-[12px] text-muted">{tr("Nessuno strumento in portafoglio.")}</p>
            ) : (
              <div className="mt-2 overflow-auto" role="region" aria-label={tr("Rendimento per strumento")} tabIndex={0}>
                <table className="grid" aria-label={tr("Rendimento per strumento")}>
                  <thead>
                    <tr>
                      <th>{tr("Strumento")}</th>
                      <th className="text-right">{tr("Proventi 12 mesi")}</th>
                      <th className="text-right">{tr("Yield on cost")}</th>
                      <th className="text-right">{tr("Yield corrente")}</th>
                    </tr>
                  </thead>
                  <tbody>
                    {passive.instruments.map((item) => (
                      <tr key={item.security_id}>
                        <td>
                          <div className="text-[12px] font-520">{item.name}</div>
                          <div className="text-[11px] text-muted">{tr(item.kind_label)}</div>
                        </td>
                        <td className="text-right">
                          <Money value={item.trailing_income} privacy={privacy} className="text-[12px]" />
                        </td>
                        <td className="tnum text-right text-[12px]">
                          {privacy ? "•••••" : item.yield_on_cost ?? "—"}
                        </td>
                        <td className="tnum text-right text-[12px]">
                          {privacy ? "•••••" : item.current_yield ?? "—"}
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            )}
          </section>
        </div>
        <p className="hairline mt-4 pt-3 text-[11px] leading-relaxed text-muted">
          {tr("Proventi individuati per parola chiave (dividendi, cedole, interessi, affitti, rendite): è una stima, non un consiglio. Gli importi sono lordi; la ritenuta dipende da regole fiscali verificate e non è calcolata.")}
          {passive.missing_fx.length > 0 && (
            <> {tr("Esclusi per cambio mancante: {items}.", { items: passive.missing_fx.join(", ") })}</>
          )}
        </p>
      </Card>
    </div>
  );
}
