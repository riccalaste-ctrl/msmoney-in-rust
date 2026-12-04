import { useState } from "react";
import type { ScreenProps } from "../App";
import type { WealthDto, WealthHistoryPointDto } from "../bindings.specta";
import { Card, Stat } from "../components/Card";
import { Money } from "../components/Money";
import { formatDate, formatMoney, formatMonthShort, formatPercent } from "../lib/format";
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
  const height = 230;
  const padLeft = 8;
  const padBottom = 24;
  const nominal = points.map((point) => point.net.minor);
  const real = points.map((point) => point.real_net?.minor ?? null);
  const all = [...nominal, ...real.filter((value): value is number => value !== null)];
  if (points.length < 2) return null;
  const min = Math.min(...all);
  const max = Math.max(...all);
  const span = max - min || 1;
  const step = width / (nominal.length - 1);
  const x = (index: number) => index * step;
  const y = (value: number) => height - padBottom - ((value - min) / span) * (height - padBottom - 12);
  const coords = nominal.map((value, index) => [x(index), y(value)] as const);
  const line = coords.map(([xx, yy], index) => `${index === 0 ? "M" : "L"}${xx.toFixed(1)},${yy.toFixed(1)}`).join(" ");
  const area = `${line} L${width},${height - padBottom} L0,${height - padBottom} Z`;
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
      <svg viewBox={`0 0 ${width} ${height}`} className="w-full" role="img" aria-label={tr("Andamento del patrimonio netto negli ultimi 24 mesi")}>
        <defs>
          <linearGradient id="wealth-fill" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0%" stopColor="var(--brand-600)" stopOpacity="0.16" />
            <stop offset="100%" stopColor="var(--brand-600)" stopOpacity="0.01" />
          </linearGradient>
        </defs>
        {reference.map((ratio) => (
          <line
            key={ratio}
            x1={padLeft}
            x2={width}
            y1={12 + ratio * (height - padBottom - 12)}
            y2={12 + ratio * (height - padBottom - 12)}
            stroke="var(--border-subtle)"
            strokeDasharray="2 4"
          />
        ))}
        <path d={area} fill="url(#wealth-fill)" />
        <path d={line} fill="none" stroke="var(--brand-600)" strokeWidth="2" strokeLinejoin="round" />
        {realCoords.length === points.length && (
          <path d={realLine} fill="none" stroke="var(--cat-3)" strokeWidth="1.7" strokeDasharray="5 4" strokeLinejoin="round" />
        )}
        {selected && (
          <line
            x1={selected[0]}
            x2={selected[0]}
            y1={12}
            y2={height - padBottom}
            stroke="var(--ink-2)"
            strokeOpacity="0.35"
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
      <div className="mt-2 flex flex-wrap items-center justify-between gap-2 text-[11px] text-muted">
        <div className="flex gap-4">
          <span className="inline-flex items-center gap-1.5">
            <span className="h-[2px] w-4 rounded-full bg-brand-600" />
            {tr("Nominale")}
          </span>
          {realCoords.length === points.length && (
            <span className="inline-flex items-center gap-1.5">
              <span className="h-[2px] w-4 rounded-full border-t border-dashed" style={{ borderColor: "var(--cat-3)" }} />
              {tr("Reale (euro di oggi)")}
            </span>
          )}
        </div>
        <span>
          {privacy || !points[0]
            ? "•••••"
            : formatMoney(points[0].net.minor, points[0].net.currency)}
          {" → "}
          {privacy || !points.at(-1)
            ? "•••••"
            : formatMoney(points.at(-1)!.net.minor, points.at(-1)!.net.currency)}
        </span>
      </div>
      <details className="mt-3 rounded-lg border border-hairline px-3 py-2">
        <summary className="cursor-pointer text-[12px] text-ink-2">{tr("Tabella dei valori del patrimonio")}</summary>
        <table className="mt-2 grid" aria-label={tr("Valori del patrimonio nel tempo")}>
          <thead>
            <tr>
              <th>{tr("Mese")}</th>
              <th className="text-right">{tr("Nominale")}</th>
              <th className="text-right">{tr("Reale (euro di oggi)")}</th>
            </tr>
          </thead>
          <tbody>
            {points.map((point) => (
              <tr key={point.date}>
                <td className="text-[12px]">{point.label}</td>
                <td className="text-right">
                  <Money value={point.net} privacy={privacy} className="text-[12px]" />
                </td>
                <td className="text-right">
                  {point.real_net ? (
                    <Money value={point.real_net} privacy={privacy} className="text-[12px]" />
                  ) : (
                    <span className="text-muted">—</span>
                  )}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </details>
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
  const inflation = wealth.inflation;

  return (
    <div>
      <div className="flex items-center gap-3">
        <span className="w-16 text-[11px] text-muted">{points[0]?.label ?? ""}</span>
        <input
          type="range"
          min={0}
          max={last}
          step={1}
          value={selectedIndex}
          onChange={(event) => onChange(Number(event.target.value))}
          aria-label={tr("Data dello stato patrimoniale")}
          aria-valuetext={formatDate(selected.date)}
          className="h-1.5 flex-1 cursor-pointer accent-brand-600"
        />
        <span className="w-16 text-right text-[11px] text-muted">{points[last]?.label ?? ""}</span>
        <button
          type="button"
          className="rounded-md border border-hairline px-2.5 py-1 text-[12px] text-ink-2 transition hover:bg-brand-soft disabled:opacity-40"
          onClick={() => onChange(last)}
          disabled={selectedIndex === last}
        >
          {tr("Oggi")}
        </button>
      </div>
      <div className="mt-2 flex flex-wrap items-center justify-between gap-2 text-[12px]">
        <span className="text-ink-2">
          {tr("Patrimonio al {date}", { date: formatDate(selected.date) })}
        </span>
        <span className="text-muted">
          {inflation
            ? tr("Indice prezzi {area} del {date}, fonte {source}: valori reali in euro di oggi.", {
                area: inflation.area,
                date: formatDate(inflation.on_date),
                source: inflation.source,
              })
            : tr("Indice dei prezzi non disponibile: i valori reali restano nascosti.")}
        </span>
      </div>
    </div>
  );
}

export function Wealth({ bundle, privacy, section = "summary" }: ScreenProps) {
  const wealth = bundle.wealth;
  const assetsOnly = section === "assets";
  const net = wealth.net_worth;
  const lastIndex = Math.max(0, wealth.history.length - 1);
  const [stateIndex, setStateIndex] = useState(lastIndex);
  const selectedIndex = Math.min(stateIndex, lastIndex);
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
  const slices = [
    { label: it.wealth.liquid, value: selected.liquid, color: "var(--cat-2)" },
    { label: it.wealth.invested, value: selected.invested, color: "var(--cat-1)" },
    { label: it.wealth.other, value: selected.other_assets, color: "var(--cat-3)" },
  ];
  const total = Math.max(1, selected.assets.minor);

  return (
    <div className="grid grid-cols-12 gap-4">
      {!assetsOnly && (
      <>
      <Card className="col-span-12 xl:col-span-7" title={it.wealth.net} hint={formatDate(selected.date)}>
        <div className="hero-figure text-[40px]">
          <Money value={selected.net} privacy={privacy} />
        </div>
        <div className="mt-3 grid grid-cols-2 gap-4">
          <Stat label={tr("Nominale")} value={<Money value={selected.net} privacy={privacy} />} />
          <Stat
            label={tr("Reale (euro di oggi)")}
            value={
              selected.real_net ? (
                <Money value={selected.real_net} privacy={privacy} />
              ) : (
                <span className="text-muted">—</span>
              )
            }
          />
        </div>
        <div className="mt-4">
          <HistoryChart points={wealth.history} privacy={privacy} selectedIndex={selectedIndex} />
        </div>
      </Card>

      <Card className="col-span-12 xl:col-span-5" title={it.wealth.history} hint={formatDate(selected.date)}>
        <div className="space-y-4">
          {slices.map((slice) => (
            <div key={slice.label}>
              <div className="mb-1 flex items-baseline justify-between">
                <span className="text-[13px]">{slice.label}</span>
                <Money value={slice.value} privacy={privacy} className="text-[13px]" />
              </div>
              <div className="h-[7px] overflow-hidden rounded-full bg-brand-soft/50">
                <div
                  className="h-full rounded-full"
                  style={{ width: `${(slice.value.minor / total) * 100}%`, background: slice.color }}
                />
              </div>
            </div>
          ))}
          <details className="rounded-lg border border-hairline px-3 py-2">
            <summary className="cursor-pointer text-[12px] text-ink-2">
              {it.wealth.compositionTable}
            </summary>
            <table className="mt-2 grid" aria-label={it.wealth.compositionTable}>
              <thead>
                <tr>
                  <th>{it.wealth.item}</th>
                  <th className="text-right">{it.wealth.value}</th>
                  <th className="text-right">{it.wealth.share}</th>
                </tr>
              </thead>
              <tbody>
                {slices.map((slice) => (
                  <tr key={slice.label}>
                    <td className="text-[12px]">{slice.label}</td>
                    <td className="text-right">
                      <Money value={slice.value} privacy={privacy} className="text-[12px]" />
                    </td>
                    <td className="tnum text-right text-[12px] text-ink-2">
                      {privacy ? "•••••" : formatPercent(slice.value.minor / total)}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </details>
          <div className="hairline pt-4">
            <div className="flex items-baseline justify-between">
              <span className="text-[13px] text-ink-2">{it.wealth.liabilities}</span>
              <Money value={selected.liabilities} privacy={privacy} className="text-[13px] text-neg" />
            </div>
          </div>
        </div>
        <div className="mt-5 grid grid-cols-2 gap-4">
          <Stat label={tr("Attività")} value={<Money value={selected.assets} privacy={privacy} />} />
          <Stat label={tr("Passività")} value={<Money value={selected.liabilities} privacy={privacy} />} tone="neg" />
        </div>
      </Card>
      </>
      )}

      <Card className="col-span-12" title={tr("Macchina del tempo")} hint={formatDate(selected.date)}>
        <TimeMachine wealth={wealth} selectedIndex={selectedIndex} onChange={setStateIndex} />
      </Card>

      {assetsOnly && (
      <Card className="col-span-12" title={it.wealth.assets} hint={tr("Valutazioni al {date}", { date: formatDate(selected.date) })}>
        {selected.asset_items.length === 0 ? (
          <p className="py-10 text-center text-[13px] text-muted">{it.wealth.empty}</p>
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
      )}
    </div>
  );
}
