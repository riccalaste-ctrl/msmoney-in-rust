import type { ScreenProps } from "../App";
import { PortfolioRegister } from "./PortfolioRegister";
import { SecurityCard } from "./SecurityCard";
import { Operations } from "./Operations";
import { Lots } from "./Lots";
import { Performance } from "./Performance";
import { Allocation } from "./Allocation";
import { Risk } from "./Risk";
import { Costs } from "./Costs";
import { Profile } from "./Profile";
import { Rebalance } from "./Rebalance";
import { InvestmentIncome } from "./InvestmentIncome";
import { Card, Stat } from "../components/Card";
import { Icon } from "../components/Icons";
import { Money } from "../components/Money";
import { SecurityPrices } from "../components/SecurityPrices";
import { BenchmarkPanel } from "../components/BenchmarkPanel";
import { BondLadderPanel } from "../components/BondLadderPanel";
import { BondLadderPlanner } from "../components/BondLadderPlanner";
import { YahooSeriesPanel } from "../components/YahooSeriesPanel";
import {
  formatDate,
  formatDecimalText,
  formatPercent,
  formatPercentText,
} from "../lib/format";
import { it, tr } from "../lib/i18n";

export function Portfolio({ bundle, period, privacy, section = "positions", onBundle }: ScreenProps) {
  const portfolio = period.portfolio ?? bundle.portfolio;
  const allocation = section === "allocation";
  const ladder = section === "ladder";
  const card = section === "card";

  // INV-1a: scheda T3 di un singolo strumento, con selettore a margine.
  if (card) {
    return <SecurityCard bundle={bundle} period={period} privacy={privacy} />;
  }

  // INV-3: registro dei lotti e del costo fiscale, T2.
  if (section === "allocation") {
    return <Allocation period={period} privacy={privacy} />;
  }
  if (section === "risk") {
    return <Risk period={period} privacy={privacy} />;
  }
  if (section === "costs") {
    return <Costs period={period} privacy={privacy} />;
  }
  if (section === "profile") {
    return <Profile bundle={bundle} period={period} privacy={privacy} />;
  }
  if (section === "rebalance") {
    return <Rebalance period={period} privacy={privacy} />;
  }
  if (section === "income") {
    return <InvestmentIncome period={period} privacy={privacy} />;
  }
  if (section === "performance") {
    return <Performance period={period} privacy={privacy} />;
  }
  if (section === "lots") {
    return <Lots period={period} privacy={privacy} />;
  }

  // INV-2: registro operazioni T2, con il modulo che prima stava qui.
  if (section === "operations") {
    return (
      <Operations
        bundle={bundle}
        period={period}
        privacy={privacy}
        onBundle={onBundle}
      />
    );
  }

  if (ladder) {
    return (
      <div className="grid grid-cols-12 gap-4">
        <Card
          className="col-span-12"
          title={tr("Bond ladder · metodo Ongaro")}
          hint={tr("Obbligazioni singole, scadenze vicine, duration media ~3 anni")}
        >
          <div className="grid gap-3 text-[12px] leading-relaxed text-ink-2 md:grid-cols-2 xl:grid-cols-4">
            <p>
              <strong>{tr("1. Titoli singoli")}</strong>{" "}
              {tr("Obbligazioni governative a tasso fisso portate a scadenza: ogni scalino ha una data certa di rimborso, niente ETF obbligazionari che rollano senza scadenza.")}
            </p>
            <p>
              <strong>{tr("2. Scadenze annuali")}</strong>{" "}
              {tr("Uno scalino per ogni anno di spesa, così la liquidità arriva quando serve e non si è costretti a vendere in perdita.")}
            </p>
            <p>
              <strong>{tr("3. Duration ~3 anni")}</strong>{" "}
              {tr("La scala resta corta: con tassi in rialzo perde meno di un ETF 7–10 anni e i titoli vicini alla scadenza restano disponibili.")}
            </p>
            <p>
              <strong>{tr("4. Parte azionaria")}</strong>{" "}
              {tr("Il capitale che non serve nei prossimi anni resta in azioni o liquidità: la scala copre le spese, non l'intero patrimonio.")}
            </p>
          </div>
        </Card>

        <BondLadderPlanner bundle={bundle} privacy={privacy} />

        <details className="col-span-12 rounded-xl border border-line bg-panel px-4 py-3">
          <summary className="cursor-pointer text-[13px] font-semibold text-ink-2">
            {tr("Verifica una scala già esistente (facoltativo)")}
          </summary>
          <p className="mt-2 text-[11px] leading-relaxed text-muted">
            {tr(
              "La scala automatica qui sopra è il percorso principale. Apri questa verifica solo se hai già titoli in portafoglio e vuoi controllarne duration e liquidità.",
            )}
          </p>
          <div className="mt-3">
            <BondLadderPanel bundle={bundle} privacy={privacy} />
          </div>
        </details>
      </div>
    );
  }

  // INV-1: la pagina è il registro T2 del motore; operazioni e prezzi restano
  // raggiungibili come strumenti sotto la tavola.
  if (!allocation) {
    return (
      <div className="grid grid-cols-12 gap-4">
        <div className="col-span-12">
          <PortfolioRegister period={period} privacy={privacy} />
        </div>
        <details className="col-span-12 rounded-xl border border-line bg-panel px-4 py-3">
          <summary className="cursor-pointer text-[13px] font-semibold text-ink-2">
            {tr("Prezzi e confronti")}
          </summary>
          <p className="mt-2 text-[11px] leading-relaxed text-muted">
            {tr(
              "Prezzi e confronti non fanno parte della tavola: servono a tenere aggiornati i dati che il motore legge. Le operazioni si registrano nella pagina Operazioni.",
            )}
          </p>
          <div className="mt-3 grid gap-4">
            <SecurityPrices bundle={bundle} onBundle={onBundle} />
            <BenchmarkPanel period={period} privacy={privacy} />
            <YahooSeriesPanel privacy={privacy} />
          </div>
        </details>
      </div>
    );
  }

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
          <div className="grid grid-cols-2 gap-4 md:grid-cols-3 2xl:grid-cols-6">
            <Stat
              label={it.portfolio.periodReturn}
              value={privacy ? "•••••" : period.performance.return_rate ?? "—"}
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
              label={it.portfolio.periodIncome}
              value={<Money value={period.performance.income} privacy={privacy} tone="signed" />}
            />
            <Stat
              label={it.portfolio.periodFees}
              value={<Money value={period.performance.fees} privacy={privacy} tone="signed" />}
            />
            <Stat
              label={it.portfolio.periodEnd}
              value={<Money value={period.performance.end_value} privacy={privacy} />}
            />
          </div>
          <p className="mt-3 max-w-3xl text-[11px] leading-relaxed text-muted">
            {it.portfolio.performanceHint}
          </p>
        </div>
        <p className="mt-4 flex items-center gap-1.5 text-[11px] text-muted">
          <Icon name="alert" size={13} />
          {it.portfolio.demoPrices}
        </p>
      </Card>





      <>
      <Card className="col-span-12" title={tr("Concentrazione e costi")} hint={formatDate(portfolio.as_of)}>
        <div className="grid grid-cols-2 gap-5 md:grid-cols-3 xl:grid-cols-6">
          <Stat label={tr("HHI")} value={privacy ? "•••••" : formatDecimalText(portfolio.concentration.hhi)} note={tr("Somma dei pesi al quadrato")} />
          <Stat label={tr("Numero effettivo di posizioni")} value={privacy ? "•••••" : formatDecimalText(portfolio.concentration.effective_positions)} />
          <Stat label={tr("Posizioni")} value={portfolio.concentration.positions} />
          <Stat label={tr("TER ponderato")} value={privacy ? "•••••" : portfolio.ter_summary.weighted ?? "—"} note={tr("Solo strumenti con TER")} />
          <Stat
            label={tr("Costo annuo dei fondi")}
            value={portfolio.ter_summary.annual_cost ? <Money value={portfolio.ter_summary.annual_cost} privacy={privacy} /> : "—"}
          />
          <Stat label={tr("Copertura TER")} value={privacy ? "•••••" : formatPercentText(portfolio.ter_summary.coverage)} />
        </div>
        {portfolio.allocation_groups.some((group) => group.method === "look-through") && (
          <p className="mt-4 text-[11px] text-muted">
            {tr("Look-through: la composizione dei fondi usa le quote dichiarate; il resto è dato diretto.")}
          </p>
        )}
        {portfolio.missing_metadata.length > 0 && (
          <p className="mt-2 text-[11px] text-muted">
            {tr("Dati mancanti: {items}.", { items: portfolio.missing_metadata.join("; ") })}
          </p>
        )}
      </Card>

      {portfolio.allocation_groups.map((group) => (
        <Card
          key={group.dimension}
          className="col-span-12 xl:col-span-6"
          title={tr(group.label)}
          hint={group.method === "look-through" ? tr("Look-through") : tr("Dati diretti")}
        >
          {group.slices.length === 0 ? (
            <p className="py-8 text-center text-[13px] text-muted">{it.portfolio.empty}</p>
          ) : (
            <ul className="space-y-4">
              {group.slices.map((slice, index) => (
                <li key={slice.label}>
                  <div className="mb-1.5 flex items-baseline justify-between gap-3">
                    <span className="flex items-center gap-2 text-[13px]">
                      <i className="h-2.5 w-2.5 rounded-[2px]" style={{ background: `var(--cat-${(index % 5) + 1})` }} />
                      {tr(slice.label)}
                    </span>
                    <span className="tnum text-[12px] text-muted">{privacy ? "•••••" : formatPercentText(slice.weight)}</span>
                  </div>
                  <div className="h-[6px] overflow-hidden rounded-full bg-brand-soft/60">
                    <div
                      className="h-full rounded-full"
                      style={{
                        width: slice.weight.replace(",", ".").replace("%", ""),
                        background: `var(--cat-${(index % 5) + 1})`,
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
          )}
        </Card>
      ))}

      <div className="col-span-12 text-[11px] leading-relaxed text-muted">
        {tr("La composizione usa i valori di mercato dei lotti. Nessun ribilanciamento automatico: gli obiettivi di allocazione sono scelte dell'utente.")}
      </div>
      </>
    </div>
  );
}
