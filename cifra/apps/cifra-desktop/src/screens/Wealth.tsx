import type { ScreenProps } from "../App";
import type { HistoryPointDto } from "../bindings.specta";
import { Card, Stat } from "../components/Card";
import { Money } from "../components/Money";
import { formatDate, formatMoney, formatMonthShort } from "../lib/format";
import { it, tr } from "../lib/i18n";

function HistoryChart({ points, privacy }: { points: HistoryPointDto[]; privacy: boolean }) {
  const width = 820;
  const height = 230;
  const padLeft = 8;
  const padBottom = 24;
  const values = points.map((point) => point.value.minor);
  if (values.length < 2) return null;
  const min = Math.min(...values);
  const max = Math.max(...values);
  const span = max - min || 1;
  const step = width / (values.length - 1);
  const y = (value: number) => height - padBottom - ((value - min) / span) * (height - padBottom - 12);
  const coords = values.map((value, index) => [index * step, y(value)] as const);
  const line = coords.map(([x, yy], index) => `${index === 0 ? "M" : "L"}${x.toFixed(1)},${yy.toFixed(1)}`).join(" ");
  const area = `${line} L${width},${height - padBottom} L0,${height - padBottom} Z`;
  const reference = [0.25, 0.5, 0.75];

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
        {coords.map(([x, yy], index) => {
          const label = points[index] ? formatMonthShort(points[index].date) : "";
          if (index % 3 !== 0 && index !== coords.length - 1) return null;
          return (
            <g key={`${x}-${label}`}>
              <circle cx={x} cy={yy} r="2.5" fill="var(--bg-panel)" stroke="var(--brand-600)" strokeWidth="1.5" />
              <text x={x} y={height - 6} textAnchor={index === 0 ? "start" : index === coords.length - 1 ? "end" : "middle"} fontSize="10" fill="var(--text-muted)">
                {privacy ? "•••" : label}
              </text>
            </g>
          );
        })}
      </svg>
      <div className="mt-1 flex justify-between text-[11px] text-muted">
        <span>
          {privacy || !points[0]
            ? "•••••"
            : formatMoney(points[0].value.minor, points[0].value.currency)}
        </span>
        <span className="text-ink-2">
          {privacy || !points.at(-1)
            ? "•••••"
            : formatMoney(points.at(-1)!.value.minor, points.at(-1)!.value.currency)}
        </span>
      </div>
    </div>
  );
}

export function Wealth({ bundle, privacy, section = "summary" }: ScreenProps) {
  const wealth = bundle.wealth;
  const assetsOnly = section === "assets";
  const net = wealth.net_worth;
  const slices = [
    { label: it.wealth.liquid, value: net.liquid, color: "var(--cat-2)" },
    { label: it.wealth.invested, value: net.invested, color: "var(--cat-1)" },
    { label: it.wealth.other, value: net.other_assets, color: "var(--cat-3)" },
  ];
  const total = Math.max(1, net.assets.minor);

  return (
    <div className="grid grid-cols-12 gap-4">
      {!assetsOnly && (
      <>
      <Card className="col-span-12 xl:col-span-7" title={it.wealth.net} hint={formatDate(wealth.as_of)}>
        <div className="hero-figure text-[40px]">
          <Money value={net.net} privacy={privacy} />
        </div>
        <div className="mt-4">
          <HistoryChart points={wealth.history} privacy={privacy} />
        </div>
      </Card>

      <Card className="col-span-12 xl:col-span-5" title={it.wealth.history} hint={tr("Composizione alla data")}>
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
          <div className="hairline pt-4">
            <div className="flex items-baseline justify-between">
              <span className="text-[13px] text-ink-2">{it.wealth.liabilities}</span>
              <Money value={net.liabilities} privacy={privacy} className="text-[13px] text-neg" />
            </div>
          </div>
        </div>
        <div className="mt-5 grid grid-cols-2 gap-4">
          <Stat label={tr("Attività")} value={<Money value={net.assets} privacy={privacy} />} />
          <Stat label={tr("Passività")} value={<Money value={net.liabilities} privacy={privacy} />} tone="neg" />
        </div>
      </Card>
      </>
      )}

      {assetsOnly && (
      <Card className="col-span-12" title={it.wealth.assets} hint={tr("Valutazioni non transazionali")}>
        {wealth.assets.length === 0 ? (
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
              {wealth.assets.map((asset) => (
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
