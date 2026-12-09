import { useState, type ReactNode } from "react";
import type { ScreenProps } from "../App";
import type { MoneyDto, WealthDto, WealthHistoryPointDto } from "../bindings.specta";
import { Card } from "../components/Card";
import { Rendiconto } from "../components/EditorialTemplates";
import { Money } from "../components/Money";
import { formatDate, formatLongDate, formatMonthShort, formatPercent } from "../lib/format";
import { it, tr } from "../lib/i18n";

function HistoryChart({
  points,
  privacy,
  selectedIndex,
}: {
  points: WealthHistoryPointDto[];
  privacy: boolean;
  selectedIndex: number;
}) {
  const width = 820;
  const height = 200;
  const padBottom = 24;
  const nominal = points.map((point) => point.net.minor);
  const real = points.map((point) => point.real_net?.minor ?? null);
  const all = [...nominal, ...real.filter((value): value is number => value !== null)];
  if (points.length < 2) return null;
  const min = Math.min(...all);
  const max = Math.max(...all);
  // Una storia di soli zeri non ha una forma da mostrare: la tabella basta.
  if (max === min) return null;
  const span = max - min;
  const step = width / (nominal.length - 1);
  const x = (index: number) => index * step;
  const y = (value: number) => height - padBottom - ((value - min) / span) * (height - padBottom - 12);
  const coords = nominal.map((value, index) => [x(index), y(value)] as const);
  const line = coords.map(([xx, yy], index) => `${index === 0 ? "M" : "L"}${xx.toFixed(1)},${yy.toFixed(1)}`).join(" ");
  const realCoords = real.flatMap((value, index) =>
    value === null ? [] : [[x(index), y(value)] as const],
  );
  const realLine = realCoords
    .map(([xx, yy], index) => `${index === 0 ? "M" : "L"}${xx.toFixed(1)},${yy.toFixed(1)}`)
    .join(" ");
  const reference = [0.25, 0.5, 0.75];
  const selected = coords[selectedIndex] ?? coords.at(-1);

  return (
    <div>
      <svg
        viewBox={`0 0 ${width} ${height}`}
        className="w-full"
        role="img"
        aria-label={tr("Andamento del patrimonio netto negli ultimi 24 mesi")}
      >
        {reference.map((ratio) => (
          <line
            key={ratio}
            x1={0}
            x2={width}
            y1={12 + ratio * (height - padBottom - 12)}
            y2={12 + ratio * (height - padBottom - 12)}
            stroke="var(--border-subtle)"
            strokeDasharray="2 4"
          />
        ))}
        <path d={line} fill="none" stroke="var(--brand-600)" strokeWidth="1.5" strokeLinejoin="round" />
        {realCoords.length === points.length && (
          <path d={realLine} fill="none" stroke="var(--cat-3)" strokeWidth="1.5" strokeDasharray="5 4" strokeLinejoin="round" />
        )}
        {selected && (
          <line
            x1={selected[0]}
            x2={selected[0]}
            y1={12}
            y2={height - padBottom}
            stroke="var(--text-muted)"
            strokeDasharray="3 3"
          />
        )}
        {coords.map(([xx, yy], index) => {
          const label = points[index] ? formatMonthShort(points[index].date) : "";
          if (index % 3 !== 0 && index !== coords.length - 1) return null;
          return (
            <g key={`${xx}-${label}`}>
              <circle cx={xx} cy={yy} r={index === selectedIndex ? 4 : 2.5} fill="var(--bg-panel)" stroke="var(--brand-600)" strokeWidth="1.5" />
              <text x={xx} y={height - 6} textAnchor={index === 0 ? "start" : index === coords.length - 1 ? "end" : "middle"} fontSize="10" fill="var(--text-muted)">
                {privacy ? "•••" : label}
              </text>
            </g>
          );
        })}
      </svg>
    </div>
  );
}

function TimeMachine({
  wealth,
  selectedIndex,
  onChange,
}: {
  wealth: WealthDto;
  selectedIndex: number;
  onChange: (index: number) => void;
}) {
  const points = wealth.history;
  if (points.length === 0) return null;
  const selected = points[selectedIndex] ?? points.at(-1)!;
  const last = points.length - 1;

  return (
    <div>
      <input
        type="range"
        min={0}
        max={last}
        step={1}
        value={selectedIndex}
        onChange={(event) => onChange(Number(event.target.value))}
        aria-label={tr("Data dello stato patrimoniale")}
        aria-valuetext={formatDate(selected.date)}
        className="h-1.5 w-full cursor-pointer accent-brand-600"
      />
      <div className="mt-1 flex items-center justify-between gap-2 text-[10px] text-muted">
        <span>{points[0]?.label ?? ""}</span>
        <span>{points[last]?.label ?? ""}</span>
        <button
          type="button"
          className="not-italic rounded-md border border-hairline px-1.5 py-0.5 text-[11px] text-ink-2 transition hover:bg-brand-soft disabled:opacity-40"
          onClick={() => onChange(last)}
          disabled={selectedIndex === last}
        >
          {tr("Oggi")}
        </button>
      </div>
      <p className="mt-2 text-[12px] text-ink-2">
        {tr("Patrimonio al {date}", { date: formatDate(selected.date) })}
      </p>
    </div>
  );
}

/** Riga del rendiconto: etichetta con puntini di guida e importo a destra. */
function Line({
  name,
  label,
  value,
  privacy,
  total,
}: {
  name: string;
  label: string;
  value: MoneyDto;
  privacy: boolean;
  total?: boolean;
}) {
  return (
    <tr className={total ? "ed-total" : undefined} data-wealth-row={name} data-wealth-amount={value.minor}>
      <th scope="row" className="font-normal">
        <span className="ed-leader">{label}</span>
      </th>
      <td className="text-right">
        <Money value={value} privacy={privacy} />
      </td>
    </tr>
  );
}

/** Barra di stato: `footer` solo fuori dalla shell, che ha già il suo. */
function Status({ standalone, children }: { standalone: boolean; children: ReactNode }) {
  const className = "ed-status mt-4 flex flex-wrap items-center justify-between gap-2";
  return standalone ? (
    <footer className={className} data-wealth-status="1">
      {children}
    </footer>
  ) : (
    <div className={className} data-wealth-status="1">
      {children}
    </div>
  );
}

function StatementView({
  wealth,
  privacy,
  standalone = false,
}: {
  wealth: WealthDto;
  privacy: boolean;
  standalone?: boolean;
}) {
  const lastIndex = Math.max(0, wealth.history.length - 1);
  const [stateIndex, setStateIndex] = useState(lastIndex);
  const selectedIndex = Math.min(stateIndex, lastIndex);
  const selected = wealth.history[selectedIndex] ?? {
    date: wealth.as_of,
    label: "",
    net: wealth.net_worth.net,
    real_net: null,
    liquid: wealth.net_worth.liquid,
    invested: wealth.net_worth.invested,
    other_assets: wealth.net_worth.other_assets,
    assets: wealth.net_worth.assets,
    liabilities: wealth.net_worth.liabilities,
    asset_items: wealth.assets,
  };
  const empty = selected.assets.minor === 0 && selected.liabilities.minor === 0;
  const total = Math.max(1, selected.assets.minor);
  const slices = [
    { label: it.wealth.liquid, value: selected.liquid },
    { label: it.wealth.invested, value: selected.invested },
    { label: it.wealth.other, value: selected.other_assets },
  ];

  return (
    <Rendiconto
      title={it.wealth.statement}
      question={it.wealth.question}
      period={formatLongDate(selected.date)}
      embedded={!standalone}
      notes={
        <div className="space-y-2">
          <div className="flex flex-wrap gap-x-6 gap-y-1">
          {!empty && (
          <details aria-label={it.wealth.compositionTable}>
            <summary className="cursor-pointer text-[12px] text-ink-2">{it.wealth.compositionTable}</summary>
            <table className="ed-lines mt-2" aria-label={it.wealth.compositionTable}>
              <thead>
                <tr>
                  <th scope="col">{it.wealth.item}</th>
                  <th scope="col">{it.wealth.value}</th>
                  <th scope="col">{it.wealth.share}</th>
                </tr>
              </thead>
              <tbody>
                {slices.map((slice) => (
                  <tr key={slice.label}>
                    <td>{slice.label}</td>
                    <td>
                      <Money value={slice.value} privacy={privacy} />
                    </td>
                    <td>{privacy ? "•••••" : formatPercent(slice.value.minor / total)}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </details>
          )}

          <details aria-label={it.wealth.historyTableLabel}>
            <summary className="cursor-pointer text-[12px] text-ink-2">{it.wealth.historyTable}</summary>
              <div role="region" aria-label={it.wealth.historyTableLabel} tabIndex={0} className="mt-2 max-h-64 overflow-auto">
                <table className="ed-lines" aria-label={it.wealth.historyTableLabel}>
                  <thead>
                    <tr>
                      <th scope="col">{it.wealth.month}</th>
                      <th scope="col">{it.wealth.nominal}</th>
                      <th scope="col">{it.wealth.real}</th>
                    </tr>
                  </thead>
                  <tbody>
                    {wealth.history.map((point) => (
                      <tr key={point.date} aria-current={point.date === selected.date ? "true" : undefined}>
                        <td>{point.label}</td>
                        <td>
                          <Money value={point.net} privacy={privacy} />
                        </td>
                        <td>{point.real_net ? <Money value={point.real_net} privacy={privacy} /> : "—"}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
          </details>
          </div>
          <div role="region" aria-label={it.wealth.historyTableLabel} tabIndex={0} className="max-h-64 overflow-auto">
            <HistoryChart points={wealth.history} privacy={privacy} selectedIndex={selectedIndex} />
          </div>
        </div>
      }
      margin={
        <div role="region" aria-label={it.wealth.rule} tabIndex={0} className="max-h-[calc(100dvh-320px)] space-y-3 overflow-y-auto pr-1">
          <section aria-label={it.wealth.timeMachine}>
            <h2 className="text-[11px] uppercase tracking-wide text-muted">{it.wealth.timeMachine}</h2>
            <div className="mt-2 not-italic">
              <TimeMachine wealth={wealth} selectedIndex={selectedIndex} onChange={setStateIndex} />
            </div>
          </section>
          <p data-wealth-rule="1">{it.wealth.ruleText}</p>
          <p>
            {wealth.inflation
              ? tr("Indice prezzi {area} del {date}, fonte {source}: valori reali in euro di oggi.", {
                  area: wealth.inflation.area,
                  date: formatDate(wealth.inflation.on_date),
                  source: wealth.inflation.source,
                })
              : it.wealth.inflationMissing}
          </p>
          <p>{it.wealth.statusNote}</p>
        </div>
      }
    >
      <div data-wealth-ready="1" data-wealth-date={selected.date} data-wealth-net={selected.net.minor}>
        <section aria-label={it.wealth.net} className="flex flex-wrap items-end justify-between gap-4">
          <div>
            <p className="text-[11px] uppercase tracking-wide text-muted">{it.wealth.net}</p>
            <p className="ed-hero">
              {empty ? <span className="text-muted">{it.wealth.notAvailable}</span> : <Money value={selected.net} privacy={privacy} />}
            </p>
          </div>
          <dl className="grid grid-cols-2 gap-6 text-[13px]">
            <div>
              <dt className="text-[11px] uppercase tracking-wide text-muted">{it.wealth.nominal}</dt>
              <dd className="mt-1">
                {empty ? <span className="text-muted">—</span> : <Money value={selected.net} privacy={privacy} />}
              </dd>
            </div>
            <div>
              <dt className="text-[11px] uppercase tracking-wide text-muted">{it.wealth.real}</dt>
              <dd className="mt-1">
                {!empty && selected.real_net ? <Money value={selected.real_net} privacy={privacy} /> : <span className="text-muted">—</span>}
              </dd>
            </div>
          </dl>
        </section>

        <section aria-label={it.wealth.statement} className="mt-6">
          {empty ? (
            <p data-wealth-empty="1" className="rounded-md border border-line bg-panel p-4 text-[13px]">
              {it.wealth.empty}
            </p>
          ) : (
            <div
              role="region"
              aria-label={it.wealth.statement}
              tabIndex={0}
              className="max-h-[calc(100dvh-420px)] overflow-auto"
            >
            <table className="ed-lines" aria-label={it.wealth.statement}>
              <caption className="sr-only">{it.wealth.statement}</caption>
              <tbody>
                <tr>
                  <th scope="colgroup" colSpan={2} style={{ textAlign: "left" }} className="border-b border-line pt-1 text-[11px] uppercase tracking-wide text-ink-2">
                    {it.wealth.assetsSection}
                  </th>
                </tr>
                <Line name="liquid" label={it.wealth.liquid} value={selected.liquid} privacy={privacy} />
                <Line name="invested" label={it.wealth.invested} value={selected.invested} privacy={privacy} />
                <Line name="other" label={it.wealth.other} value={selected.other_assets} privacy={privacy} />
                <Line name="assets" label={it.wealth.assetsTotal} value={selected.assets} privacy={privacy} total />
                <tr>
                  <th scope="colgroup" colSpan={2} style={{ textAlign: "left" }} className="border-b border-line pt-4 text-[11px] uppercase tracking-wide text-ink-2">
                    {it.wealth.liabilitiesSection}
                  </th>
                </tr>
                <Line name="liabilities" label={it.wealth.liabilities} value={selected.liabilities} privacy={privacy} />
                <Line name="net" label={it.wealth.net} value={selected.net} privacy={privacy} total />
              </tbody>
            </table>
            </div>
          )}
        </section>

        <Status standalone={standalone}>
          <span>
            {it.wealth.status}: {wealth.history.length} {it.wealth.statusRows}
          </span>
          <span>{formatDate(selected.date)}</span>
        </Status>
      </div>
    </Rendiconto>
  );
}

/** Anteprima con dati fissi, usata dalle storie Ladle. */
export function WealthPreview({ wealth, privacy = false }: { wealth: WealthDto; privacy?: boolean }) {
  return <StatementView wealth={wealth} privacy={privacy} standalone />;
}

/** Voci patrimoniali (PAT-8): resta la tavola delle valutazioni datate. */
function AssetsSection({ wealth, privacy }: { wealth: WealthDto; privacy: boolean }) {
  const lastIndex = Math.max(0, wealth.history.length - 1);
  const [stateIndex, setStateIndex] = useState(lastIndex);
  const selectedIndex = Math.min(stateIndex, lastIndex);
  const net = wealth.net_worth;
  const selected = wealth.history[selectedIndex] ?? {
    date: wealth.as_of,
    label: "",
    net: net.net,
    real_net: null,
    liquid: net.liquid,
    invested: net.invested,
    other_assets: net.other_assets,
    assets: net.assets,
    liabilities: net.liabilities,
    asset_items: wealth.assets,
  };

  return (
    <div className="grid grid-cols-12 gap-4">
      <Card className="col-span-12" title={tr("Macchina del tempo")} hint={formatDate(selected.date)}>
        <TimeMachine wealth={wealth} selectedIndex={selectedIndex} onChange={setStateIndex} />
      </Card>

      <Card className="col-span-12" title={it.wealth.assets} hint={tr("Valutazioni al {date}", { date: formatDate(selected.date) })}>
        {selected.asset_items.length === 0 ? (
          <p className="py-10 text-center text-[13px] text-muted">{it.wealth.assetsEmpty}</p>
        ) : (
          <table className="grid" aria-label={tr("Voci patrimoniali")}>
            <thead>
              <tr>
                <th>{it.wealth.assets}</th>
                <th>{it.wealth.kind}</th>
                <th className="text-right">{it.wealth.value}</th>
                <th>{it.wealth.valuedOn}</th>
                <th>{it.wealth.source}</th>
              </tr>
            </thead>
            <tbody>
              {selected.asset_items.map((asset) => (
                <tr key={`${asset.label}-${asset.valued_on}`}>
                  <td className="text-[13px]">{asset.label}</td>
                  <td className="text-[12px] text-ink-2">{tr(asset.kind_label)}</td>
                  <td className="text-right">
                    <Money value={asset.value} privacy={privacy} tone="signed" className="text-[13px]" />
                  </td>
                  <td className="tnum text-[12px] text-ink-2">{formatDate(asset.valued_on)}</td>
                  <td className="text-[12px] text-muted">{tr(asset.source)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </Card>
    </div>
  );
}

export function Wealth({ bundle, privacy, section = "summary" }: ScreenProps) {
  if (section === "assets") {
    return <AssetsSection wealth={bundle.wealth} privacy={privacy} />;
  }
  return <StatementView wealth={bundle.wealth} privacy={privacy} />;
}
