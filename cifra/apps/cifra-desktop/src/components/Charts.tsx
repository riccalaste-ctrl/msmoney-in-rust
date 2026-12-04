import type { MoneyDto } from "../bindings.specta";
import type { MonthlyFlowDto } from "../bindings.specta";
import { formatMoney, formatMonthShort } from "../lib/format";
import { tr } from "../lib/i18n";

type SparkPoint = { date: string; label: string; value: MoneyDto };

export function Sparkline({
  points,
  width = 260,
  height = 56,
  privacy = false,
  ariaLabel,
}: {
  points: SparkPoint[];
  width?: number;
  height?: number;
  privacy?: boolean;
  ariaLabel?: string;
}) {
  if (privacy) {
    return <div style={{ height }} className="flex items-center text-[12px] text-muted">•••••</div>;
  }
  const values = points.map((point) => point.value.minor);
  if (values.length < 2) return <div style={{ height }} />;
  const min = Math.min(...values);
  const max = Math.max(...values);
  const span = max - min || 1;
  const step = width / (values.length - 1);
  const coords = values.map((value, index) => {
    const x = index * step;
    const y = height - 4 - ((value - min) / span) * (height - 8);
    return [x, y] as const;
  });
  const line = coords.map(([x, y], index) => `${index === 0 ? "M" : "L"}${x.toFixed(1)},${y.toFixed(1)}`).join(" ");
  const last = coords.at(-1);
  const area = `${line} L${width},${height} L0,${height} Z`;
  return (
    <svg width="100%" height={height} viewBox={`0 0 ${width} ${height}`} role="img" aria-label={ariaLabel ?? tr("Andamento del patrimonio netto")}>
      <defs>
        <linearGradient id="spark-fill" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0%" stopColor="var(--brand-600)" stopOpacity="0.18" />
          <stop offset="100%" stopColor="var(--brand-600)" stopOpacity="0" />
        </linearGradient>
      </defs>
      <path d={area} fill="url(#spark-fill)" />
      <path d={line} fill="none" stroke="var(--brand-600)" strokeWidth="1.75" strokeLinejoin="round" />
      {last && <circle cx={last[0]} cy={last[1]} r="2.5" fill="var(--brand-600)" />}
    </svg>
  );
}

export function MonthlyBars({
  flows,
  privacy = false,
}: {
  flows: MonthlyFlowDto[];
  privacy?: boolean;
}) {
  const max = Math.max(
    1,
    ...flows.map((flow) => Math.max(Math.abs(flow.income.minor), Math.abs(flow.expenses.minor))),
  );
  return (
    <div>
      <div className="flex h-[150px] items-end gap-2" aria-hidden="true">
        {flows.map((flow) => {
          const income = Math.max(2, (flow.income.minor / max) * 130);
          const expenses = Math.max(2, (flow.expenses.minor / max) * 130);
          return (
            <div key={flow.month} className="flex flex-1 items-end justify-center gap-[3px]">
              <div
                className="w-[40%] rounded-t-[3px] bg-pos/70"
                style={{ height: `${income}px` }}
                title={privacy ? undefined : `${formatMonthShort(flow.month)}: +${formatMoney(flow.income.minor, flow.income.currency)}`}
              />
              <div
                className="w-[40%] rounded-t-[3px] bg-neg/60"
                style={{ height: `${expenses}px` }}
                title={privacy ? undefined : `${formatMonthShort(flow.month)}: ${formatMoney(flow.expenses.minor, flow.expenses.currency)}`}
              />
            </div>
          );
        })}
      </div>
      <div className="mt-2 flex gap-2 text-[10px] text-muted">
        {flows.map((flow, index) => (
          <span key={flow.month} className="flex-1 text-center">
            {index % 2 === 0 ? formatMonthShort(flow.month) : ""}
          </span>
        ))}
      </div>
      <div className="mt-3 flex gap-4 text-[11px] text-ink-2">
        <span className="flex items-center gap-1.5">
          <i className="h-2 w-2 rounded-[2px] bg-pos/70" /> {tr("Entrate")}
        </span>
        <span className="flex items-center gap-1.5">
          <i className="h-2 w-2 rounded-[2px] bg-neg/60" /> {tr("Uscite")}
        </span>
      </div>
    </div>
  );
}

export function CategoryBars({
  rows,
  privacy = false,
  currency,
}: {
  rows: { id: string; name: string; minor: number; text: string; share: number }[];
  privacy?: boolean;
  currency: string;
}) {
  const max = Math.max(1, ...rows.map((row) => row.minor));
  return (
    <ul className="space-y-3">
      {rows.map((row, index) => (
        <li key={row.id}>
          <div className="mb-1 flex items-baseline justify-between gap-3">
            <span className="truncate text-[13px]">{row.name}</span>
            <span className="tnum text-[12px] text-ink-2">
              {privacy ? "•••••" : formatMoney(row.minor, currency)}
            </span>
          </div>
          <div className="h-[6px] w-full overflow-hidden rounded-full bg-brand-soft/60">
            <div
              className="h-full rounded-full"
              style={{
                width: `${Math.max(3, (row.minor / max) * 100)}%`,
                background: `var(--cat-${(index % 8) + 1})`,
              }}
            />
          </div>
        </li>
      ))}
    </ul>
  );
}

export function Progress({
  ratio,
  tone,
  label,
}: {
  ratio: number;
  tone?: "brand" | "neg" | "warn";
  label: string;
}) {
  const clamped = Math.max(0, Math.min(1, ratio));
  const color = tone === "neg" ? "var(--neg)" : tone === "warn" ? "var(--warn)" : "var(--brand-600)";
  return (
    <div
      role="progressbar"
      aria-valuenow={Math.round(clamped * 100)}
      aria-valuemin={0}
      aria-valuemax={100}
      aria-label={label}
      className="h-[6px] w-full overflow-hidden rounded-full bg-brand-soft/60"
    >
      <div className="h-full rounded-full" style={{ width: `${clamped * 100}%`, background: color }} />
    </div>
  );
}
