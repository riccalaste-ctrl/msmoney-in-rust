import type { ReactNode } from "react";

import type { ScreenProps } from "../App";
import type { OverviewDto } from "../bindings.specta";
import { Tavola } from "../components/EditorialTemplates";
import { Money } from "../components/Money";
import { SankeyChart } from "../components/SankeyChart";
import { formatDate, formatLongDate, formatMonthYear, formatPercentText } from "../lib/format";
import { it, tr } from "../lib/i18n";

/** Riga di rendiconto: voce, puntini di guida, importo. */
function Line({
  label,
  value,
  total = false,
  className = "",
}: {
  label: string;
  value: ReactNode;
  total?: boolean;
  className?: string;
}) {
  return (
    <div className={`flex items-baseline gap-2 py-1 ${total ? "ed-double" : ""} ${className}`}>
      <span className="shrink-0">{label}</span>
      <span className="ed-rule" aria-hidden="true" />
      <span className="tnum shrink-0">{value}</span>
    </div>
  );
}

/**
 * Corpo del quadro: testata, Sankey con le annotazioni scritte dal motore, poi
 * tre sezioni di larghezza diversa — i conti, le scadenze, il portafoglio
 * nell'anno — e il reddito passivo a tutta larghezza. Nessun calcolo qui.
 */
export function QuadroBody({
  data,
  privacy,
  onNavigate,
  onOpenLedger,
}: {
  data: OverviewDto;
  privacy: boolean;
  onNavigate: (screen: "import" | "portfolio" | "wealth" | "schedule") => void;
  onOpenLedger: (query: string) => void;
}) {
  const scheduled = data.passive.calendar.filter((item) => item.scheduled);

  return (
    <div
      data-quadro-ready="1"
      data-quadro-period={`${data.period_start}|${data.period_end}`}
      data-quadro-empty={data.empty ? "1" : "0"}
      data-quadro-annotations={data.annotations.length}
      data-quadro-upcoming={data.upcoming.length}
      data-quadro-budget={data.budgets.length}
      data-quadro-insights={data.insights.length}
      data-quadro-net={data.net_worth.net.text}
      data-quadro-saved={data.statement.net.text}
      data-quadro-return={data.year.return_rate ?? ""}
      data-quadro-benchmark={data.year.benchmark_name ?? ""}
      data-quadro-difference={data.year.difference ?? ""}
    >
      <section aria-labelledby="quadro-flusso">
        <div className="flex items-baseline justify-between gap-3">
          <h2 id="quadro-flusso">{it.overview.sankeyTitle}</h2>
          <span className="text-[11px] text-muted">{formatMonthYear(data.period_start)}</span>
        </div>

        {data.empty ? (
          <div className="border-y border-line py-8" data-quadro-empty-box>
            <p className="font-serif text-[20px]">{it.overview.empty}</p>
            <p className="mt-1 max-w-[52ch] text-[12px] text-ink-2">{it.overview.emptyHint}</p>
            <button
              type="button"
              className="btn btn-ghost mt-3 h-7 px-2 text-[12px] text-brand"
              onClick={() => onNavigate("import")}
            >
              {it.overview.emptyAction}
            </button>
          </div>
        ) : (
          <SankeyChart
            data={data.sankey}
            privacy={privacy}
            onOpenLedger={onOpenLedger}
            openLabel={it.overview.sankeyHint}
          />
        )}

        <div className="mt-2 flex flex-wrap items-start gap-x-8 gap-y-3 border-t border-line pt-3">
          <div className="min-w-[190px]">
            <div className="text-[11px] text-muted">{it.overview.saved}</div>
            <div className="tnum mt-1 font-serif text-[40px] font-medium leading-none">
              <Money value={data.statement.net} privacy={privacy} />
            </div>
            <div className="mt-1 text-[11px] text-muted">
              {it.overview.savingsRate}{" "}
              <span className="tnum text-ink-2">{formatPercentText(data.statement.savings_rate)}</span>
            </div>
          </div>
          {!data.empty && data.annotations.length > 0 && (
            <ul className="grid min-w-0 flex-1 gap-1 text-[12px] leading-snug text-ink-2">
              {data.annotations.map((note) => (
                <li key={note.kind} data-quadro-note={note.kind}>
                  <span className="font-[560] text-ink">{note.title}.</span>{" "}
                  {privacy ? it.overview.noteHidden : note.text}
                </li>
              ))}
            </ul>
          )}
        </div>
      </section>

      <div className="mt-6 grid grid-cols-12 gap-x-8 gap-y-6 border-t border-line pt-5">
        <section className="col-span-12 md:col-span-5" aria-labelledby="quadro-conti">
          <h2 id="quadro-conti">{it.overview.point}</h2>
          <div className="text-[13px]" data-quadro-statement>
            <Line
              label={it.overview.income}
              value={<Money value={data.statement.total_income} privacy={privacy} />}
            />
            <Line
              label={it.overview.expenses}
              value={<Money value={data.statement.total_expenses} privacy={privacy} />}
            />
            <Line
              label={it.overview.saved}
              value={<Money value={data.statement.net} privacy={privacy} />}
            />
            <Line
              label={`${it.overview.netWorth} · ${formatDate(data.period_end)}`}
              value={<Money value={data.net_worth.net} privacy={privacy} />}
              total
              className="font-[560]"
            />
          </div>
          <dl className="mt-2 flex gap-6 text-[11px] text-muted">
            <div className="flex items-baseline gap-1.5">
              <dt>{it.overview.assets}</dt>
              <dd className="tnum text-ink-2">
                <Money value={data.net_worth.assets} privacy={privacy} />
              </dd>
            </div>
            <div className="flex items-baseline gap-1.5">
              <dt>{it.overview.liabilities}</dt>
              <dd className="tnum text-ink-2">
                <Money value={data.net_worth.liabilities} privacy={privacy} />
              </dd>
            </div>
          </dl>

          <div className="mt-4 border-t border-line pt-3" data-quadro-budget-block>
            <h3 className="text-[12px] font-[560]">{it.overview.budget}</h3>
            {data.budgets.length === 0 ? (
              <p className="mt-1 text-[11px] text-muted">{it.overview.noBudget}</p>
            ) : (
              <ul className="mt-1 text-[12px]">
                {data.budgets.slice(0, 3).map((line) => (
                  <li key={line.category_id} className="flex items-baseline gap-2 py-0.5">
                    <span className="min-w-0 truncate">{line.name}</span>
                    <span className="ed-rule" aria-hidden="true" />
                    <span
                      className={`tnum shrink-0 ${line.remaining.minor < 0 ? "text-terra" : "text-muted"}`}
                    >
                      {it.overview.remaining} <Money value={line.remaining} privacy={privacy} />
                    </span>
                  </li>
                ))}
              </ul>
            )}
          </div>
        </section>

        <section className="col-span-12 md:col-span-4" aria-labelledby="quadro-scadenze">
          <div className="flex items-baseline justify-between gap-2">
            <h2 id="quadro-scadenze">{it.overview.upcoming}</h2>
            <span className="text-[11px] text-muted">{tr("Entro 30 giorni")}</span>
          </div>
          {data.upcoming.length === 0 ? (
            <p className="py-4 text-[12px] text-muted">{it.overview.noUpcoming}</p>
          ) : (
            <ul className="text-[12px]">
              {data.upcoming.slice(0, 6).map((item) => (
                <li key={item.id} className="flex items-baseline gap-2 border-b border-line/60 py-1.5">
                  <span className="tnum shrink-0 text-[11px] text-muted">
                    {formatDate(item.due_on)}
                  </span>
                  <span className="min-w-0 flex-1 truncate">{item.name}</span>
                  <Money className="shrink-0" value={item.amount} privacy={privacy} />
                </li>
              ))}
            </ul>
          )}
          <button
            type="button"
            className="btn btn-ghost mt-2 h-6 px-1.5 text-[11px] text-muted"
            onClick={() => onNavigate("schedule")}
          >
            {it.overview.openSchedule}
          </button>
        </section>

        <section className="col-span-12 md:col-span-3" aria-labelledby="quadro-anno">
          <h2 id="quadro-anno">{it.overview.year}</h2>
          <div className="text-[11px] text-muted">{it.overview.yearReturn}</div>
          <div className="tnum mt-1 font-serif text-[34px] font-medium leading-none" data-quadro-year>
            {data.year.return_rate ? formatPercentText(data.year.return_rate) : "—"}
          </div>
          <div className="mt-3 h-px bg-[var(--border-strong)]" aria-hidden="true" />
          <dl className="mt-2 grid gap-1 text-[11px]">
            <div className="flex items-baseline justify-between gap-2">
              <dt className="text-muted">{it.overview.yearStart}</dt>
              <dd className="tnum">
                <Money value={data.year.start_value} privacy={privacy} />
              </dd>
            </div>
            <div className="flex items-baseline justify-between gap-2">
              <dt className="text-muted">{it.overview.yearEnd}</dt>
              <dd className="tnum">
                <Money value={data.year.end_value} privacy={privacy} />
              </dd>
            </div>
            <div className="flex items-baseline justify-between gap-2">
              <dt className="text-muted">{it.overview.yearFlows}</dt>
              <dd className="tnum">
                <Money value={data.year.net_flows} privacy={privacy} tone="signed" />
              </dd>
            </div>
          </dl>
          <div className="mt-2 text-[11px] leading-snug">
            {data.year.benchmark_name ? (
              <>
                <span className="text-muted">{it.overview.benchmark} </span>
                <span className="font-[560]">{data.year.benchmark_name}</span>
                {data.year.benchmark_return && (
                  <span className="tnum text-ink-2"> {formatPercentText(data.year.benchmark_return)}</span>
                )}
                {data.year.difference && (
                  <>
                    <span className="text-muted"> · {it.overview.difference} </span>
                    <span
                      className={`tnum ${data.year.difference.trim().startsWith("-") ? "text-terra" : "text-ink"}`}
                    >
                      {formatPercentText(data.year.difference)}
                    </span>
                  </>
                )}
              </>
            ) : (
              <span className="text-muted">{it.overview.noBenchmark}</span>
            )}
          </div>
          <button
            type="button"
            className="btn btn-ghost mt-2 h-6 px-1.5 text-[11px] text-muted"
            onClick={() => onNavigate("portfolio")}
          >
            {it.overview.openPortfolio}
          </button>
        </section>
      </div>

      <section className="mt-6 border-t border-line pt-5" aria-labelledby="quadro-passivo">
        <div className="flex flex-wrap items-baseline justify-between gap-2">
          <h2 id="quadro-passivo">{it.overview.passive}</h2>
          <span className="text-[11px] text-muted">{it.overview.passiveHint}</span>
        </div>
        <dl className="mt-2 flex flex-wrap gap-x-10 gap-y-2 text-[12px]">
          <div>
            <dt className="text-[11px] text-muted">{it.overview.income12m}</dt>
            <dd className="tnum mt-0.5 text-[15px] font-[560]">
              <Money value={data.passive.trailing} privacy={privacy} />
            </dd>
          </div>
          <div>
            <dt className="text-[11px] text-muted">{it.overview.monthlyAverage}</dt>
            <dd className="tnum mt-0.5 text-[15px] font-[560]">
              <Money value={data.passive.monthly_average} privacy={privacy} />
            </dd>
          </div>
          <div>
            <dt className="text-[11px] text-muted">{it.overview.forecast}</dt>
            <dd className="tnum mt-0.5 text-[15px] font-[560]">
              <Money value={data.passive.forecast_12m} privacy={privacy} tone="signed" />
            </dd>
          </div>
          <div>
            <dt className="text-[11px] text-muted">{it.overview.yieldOnCost}</dt>
            <dd className="tnum mt-0.5 text-[15px]">{privacy ? "•••••" : data.passive.yield_on_cost ?? "—"}</dd>
          </div>
          <div>
            <dt className="text-[11px] text-muted">{it.overview.currentYield}</dt>
            <dd className="tnum mt-0.5 text-[15px]">{privacy ? "•••••" : data.passive.current_yield ?? "—"}</dd>
          </div>
        </dl>

        <div className="mt-3 grid gap-6 border-t border-line pt-3 lg:grid-cols-2">
          <section aria-labelledby="quadro-proventi">
            <h3 id="quadro-proventi" className="text-[12px] font-[560]">
              {it.overview.scheduled}
            </h3>
            {scheduled.length === 0 ? (
              <p className="mt-2 text-[11px] text-muted">{it.overview.noScheduled}</p>
            ) : (
              <div
                className="mt-1 overflow-auto"
                role="region"
                aria-label={it.overview.scheduled}
                tabIndex={0}
              >
                <table className="grid">
                  <thead>
                    <tr>
                      <th>{it.overview.date}</th>
                      <th>{it.overview.passive}</th>
                      <th className="text-right">{it.overview.gross}</th>
                    </tr>
                  </thead>
                  <tbody>
                    {scheduled.map((item) => (
                      <tr key={`${item.date}-${item.label}-${item.kind}`}>
                        <td className="tnum text-[12px]">{formatDate(item.date)}</td>
                        <td>
                          <div className="text-[12px] font-[520]">{item.label}</div>
                          <div className="text-[11px] text-muted">{tr(item.kind_label)}</div>
                        </td>
                        <td className="text-right">
                          <Money className="text-[12px]" value={item.gross} privacy={privacy} />
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            )}
          </section>
          <section aria-labelledby="quadro-strumenti">
            <h3 id="quadro-strumenti" className="text-[12px] font-[560]">
              {it.overview.byInstrument}
            </h3>
            {data.passive.instruments.length === 0 ? (
              <p className="mt-2 text-[11px] text-muted">{it.overview.noInstrument}</p>
            ) : (
              <div
                className="mt-1 overflow-auto"
                role="region"
                aria-label={it.overview.byInstrument}
                tabIndex={0}
              >
                <table className="grid">
                  <thead>
                    <tr>
                      <th>{it.overview.instrument}</th>
                      <th className="text-right">{it.overview.trailingIncome}</th>
                      <th className="text-right">{it.overview.yieldOnCost}</th>
                      <th className="text-right">{it.overview.currentYield}</th>
                    </tr>
                  </thead>
                  <tbody>
                    {data.passive.instruments.map((item) => (
                      <tr key={item.security_id}>
                        <td>
                          <div className="text-[12px] font-[520]">{item.name}</div>
                          <div className="text-[11px] text-muted">{tr(item.kind_label)}</div>
                        </td>
                        <td className="text-right">
                          <Money className="text-[12px]" value={item.trailing_income} privacy={privacy} />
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
        <p className="mt-3 border-t border-line pt-2 text-[11px] leading-relaxed text-muted">
          {tr(
            "Proventi individuati per parola chiave (dividendi, cedole, interessi, affitti, rendite): è una stima, non un consiglio. Gli importi sono lordi; la ritenuta dipende da regole fiscali verificate e non è calcolata.",
          )}
          {data.passive.missing_fx.length > 0 && (
            <> {tr("Esclusi per cambio mancante: {items}.", { items: data.passive.missing_fx.join(", ") })}</>
          )}
        </p>
      </section>
    </div>
  );
}

/** OGG-1 — Il quadro, template T1. */
export function Overview({ period, privacy, onNavigate, onOpenLedger }: ScreenProps) {
  const data = period.overview;

  return (
    <Tavola
      embedded
      title={it.overview.title}
      question={it.overview.question}
      period={formatLongDate(data.period_end)}
      margin={
        <div className="text-[13px]">
          <h2 className="font-serif text-[15px] font-medium not-italic">{it.overview.margin}</h2>
          <ul className="mt-3 grid list-none gap-3 p-0">
            {data.insights.slice(0, 3).map((insight) => (
              <li key={insight.id} className="leading-snug" data-quadro-insight={insight.id}>
                <div className="flex items-baseline justify-between gap-2">
                  <span className="font-[560] not-italic">{insight.title}</span>
                  <Money className="shrink-0 text-[12px]" value={insight.amount} privacy={privacy} />
                </div>
                {!privacy && <p className="mt-0.5 text-[12px]">{insight.detail}</p>}
                <p className="mt-0.5 text-[11px] leading-snug">{insight.because}</p>
              </li>
            ))}
            {data.insights.length === 0 && (
              <li className="text-[12px]">{it.overview.noAnomaly}</li>
            )}
          </ul>
          <p className="mt-4 border-t border-line pt-3 text-[12px] leading-snug">
            {it.overview.netWorthNote}
          </p>
          <p className="mt-2 text-[12px] leading-snug">{data.year.note}</p>
          <p className="mt-2 text-[11px] leading-snug opacity-80" data-quadro-rule>
            {data.rule}
          </p>
        </div>
      }
    >
      <QuadroBody
        data={data}
        privacy={privacy}
        onNavigate={(screen) => onNavigate(screen)}
        onOpenLedger={onOpenLedger}
      />
    </Tavola>
  );
}
