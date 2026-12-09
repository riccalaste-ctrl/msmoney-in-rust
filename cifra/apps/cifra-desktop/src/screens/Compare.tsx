import { useEffect, useState } from "react";

import type { ScreenProps } from "../App";
import type { ComparisonDto, ComparisonRowDto } from "../bindings.specta";
import { Tavola } from "../components/EditorialTemplates";
import { Money } from "../components/Money";
import { compare } from "../lib/backend";
import { formatDate, formatNumber } from "../lib/format";
import { it } from "../lib/i18n";

type Mode = "previous" | "year" | "custom";

const MODES: Mode[] = ["previous", "year", "custom"];

function errorText(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

function modeLabel(mode: Mode): string {
  if (mode === "previous") return it.compare.modePrevious;
  if (mode === "year") return it.compare.modeYear;
  return it.compare.modeCustom;
}

function RowBadge({ row }: { row: ComparisonRowDto }) {
  if (row.state === "both") return null;
  const label = row.state === "new" ? it.compare.newBadge : it.compare.goneBadge;
  const tone = row.state === "new" ? "text-pos" : "text-neg";
  return (
    <span className={`ml-2 text-[10px] uppercase tracking-wide ${tone}`} data-compare-badge>
      {label}
    </span>
  );
}

/**
 * Corpo del confronto: periodi effettivi, totali, righe per categoria con
 * differenza e percentuale, voci nuove o sparite e stato vuoto. Esposto alle
 * storie per mostrare gli stati senza motore.
 */
export function CompareBody({
  data,
  privacy,
}: {
  data: ComparisonDto | null;
  privacy: boolean;
}) {
  if (!data) return null;
  return (
    <div className="grid gap-5">
      <section aria-label={it.compare.totals} className="grid gap-2">
        <div className="flex flex-wrap items-baseline justify-between gap-2">
          <h2 className="text-[14px] font-560">{it.compare.totals}</h2>
          <span className="tnum text-[13px] font-560" data-compare-delta>
            <Money value={data.delta} privacy={privacy} />
            {data.percent_text && <span className="ml-2 text-muted">({data.percent_text})</span>}
          </span>
        </div>
        <dl className="grid gap-2 text-[12px] sm:grid-cols-2">
          <div
            data-compare-a-total
            data-compare-period-a={`${data.a.from}/${data.a.to}`}
            className="border-b border-line/60 py-1"
          >
            <dt className="text-muted">
              {it.compare.totalA} · {data.a.label} ·{" "}
              {it.compare.days.replace("{n}", formatNumber(data.a.days))}
            </dt>
            <dd className="tnum mt-0.5 font-560">
              <Money value={data.total_a} privacy={privacy} />
            </dd>
          </div>
          <div
            data-compare-b-total
            data-compare-period-b={`${data.b.from}/${data.b.to}`}
            className="border-b border-line/60 py-1"
          >
            <dt className="text-muted">
              {it.compare.totalB} · {data.b.label} ·{" "}
              {it.compare.days.replace("{n}", formatNumber(data.b.days))}
            </dt>
            <dd className="tnum mt-0.5 font-560">
              <Money value={data.total_b} privacy={privacy} />
            </dd>
          </div>
        </dl>
        <p className="text-[11px] text-muted" data-compare-counts>
          {it.compare.counts
            .replace("{new}", formatNumber(data.new_count))
            .replace("{gone}", formatNumber(data.gone_count))}
        </p>
      </section>

      {data.rows.length === 0 ? (
        <p className="text-[12px] text-muted" data-compare-empty>
          {it.compare.empty}
        </p>
      ) : (
        <table className="w-full border-collapse text-[12px]" data-compare-table>
          <thead>
            <tr className="border-b border-line text-left text-[10px] uppercase tracking-wide text-muted">
              <th scope="col" className="py-1 pr-2 font-560">
                {it.compare.category}
              </th>
              <th scope="col" className="py-1 pl-2 text-right font-560">
                {it.compare.totalA}
              </th>
              <th scope="col" className="py-1 pl-2 text-right font-560">
                {it.compare.totalB}
              </th>
              <th scope="col" className="py-1 pl-2 text-right font-560">
                {it.compare.delta}
              </th>
              <th scope="col" className="py-1 pl-2 text-right font-560">
                {it.compare.percent}
              </th>
            </tr>
          </thead>
          <tbody>
            {data.rows.map((row) => (
              <tr
                key={row.key}
                data-compare-row={row.key}
                data-state={row.state}
                className="border-b border-line/50"
              >
                <th scope="row" className="max-w-[280px] truncate py-1 pr-2 text-left font-560">
                  {row.name}
                  <RowBadge row={row} />
                </th>
                <td className="tnum py-1 pl-2 text-right">
                  <Money value={row.a} privacy={privacy} />
                </td>
                <td className="tnum py-1 pl-2 text-right">
                  <Money value={row.b} privacy={privacy} />
                </td>
                <td className="tnum py-1 pl-2 text-right">
                  <Money value={row.delta} privacy={privacy} />
                </td>
                <td className="tnum py-1 pl-2 text-right text-muted" data-compare-percent>
                  {row.percent_text ?? it.compare.baseZero}
                  <span className="sr-only"> {row.state_label}</span>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}

      <p className="text-[10px] text-muted" data-compare-rule>
        {data.rule}
      </p>
    </div>
  );
}

/** Tavola completa con dati pronti: serve alle storie degli stati. */
export function ComparePreview({
  data,
  privacy = false,
}: {
  data: ComparisonDto;
  privacy?: boolean;
}) {
  return (
    <Tavola
      embedded
      title={it.compare.title}
      question={it.compare.question}
      period={`${data.b.label} → ${data.a.label}`}
    >
      <CompareBody data={data} privacy={privacy} />
    </Tavola>
  );
}

/** FLU-6 — Confronti, template T1. */
export function Compare({ period, privacy }: ScreenProps) {
  const [mode, setMode] = useState<Mode>("previous");
  const [customFrom, setCustomFrom] = useState("");
  const [customTo, setCustomTo] = useState("");
  const [data, setData] = useState<ComparisonDto | null>(null);
  const [ready, setReady] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    // Il confronto esplicito attende i due estremi: il motore li rifiuterebbe.
    if (mode === "custom" && (!customFrom || !customTo)) return;
    let cancelled = false;
    setReady(false);
    void compare({
      from: period.start,
      to: period.end,
      mode,
      from_b: mode === "custom" ? customFrom : null,
      to_b: mode === "custom" ? customTo : null,
    })
      .then((next) => {
        if (cancelled) return;
        setData(next);
        setError(null);
      })
      .catch((cause: unknown) => {
        if (cancelled) return;
        setError(errorText(cause));
      })
      .finally(() => {
        if (cancelled) return;
        setReady(true);
      });
    return () => {
      cancelled = true;
    };
  }, [period.start, period.end, mode, customFrom, customTo]);

  const handleMode = (next: Mode) => {
    if (next === "custom" && data) {
      // Le date proposte sono il periodo B che il motore ha appena calcolato.
      setCustomFrom(data.b.from);
      setCustomTo(data.b.to);
    }
    setMode(next);
  };

  return (
    <Tavola
      embedded
      title={it.compare.title}
      question={it.compare.question}
      period={
        data
          ? `${data.b.label} → ${data.a.label}`
          : `${formatDate(period.start)} – ${formatDate(period.end)}`
      }
    >
      <div className="mb-4 grid gap-3" data-print="hide">
        <div className="flex flex-wrap items-end gap-3">
          <div className="grid gap-1">
            <span className="text-[10px] uppercase tracking-wide text-muted">
              {it.compare.mode}
            </span>
            <div className="flex flex-wrap gap-1" role="group" aria-label={it.compare.mode}>
              {MODES.map((entry) => (
                <button
                  key={entry}
                  type="button"
                  className={`btn h-8 px-2.5 text-[12px] ${
                    mode === entry ? "btn-primary" : "btn-ghost"
                  }`}
                  aria-pressed={mode === entry}
                  onClick={() => handleMode(entry)}
                  data-compare-mode={entry}
                >
                  {modeLabel(entry)}
                </button>
              ))}
            </div>
          </div>
          {mode === "custom" && (
            <div className="flex flex-wrap items-end gap-2">
              <label className="grid gap-1 text-[10px] uppercase tracking-wide text-muted">
                {it.compare.customFrom}
                <input
                  type="date"
                  className="h-8 rounded-[6px] border border-line bg-raised px-2 text-[12px] text-ink"
                  value={customFrom}
                  onChange={(event) => setCustomFrom(event.target.value)}
                  data-compare-custom-from
                />
              </label>
              <label className="grid gap-1 text-[10px] uppercase tracking-wide text-muted">
                {it.compare.customTo}
                <input
                  type="date"
                  className="h-8 rounded-[6px] border border-line bg-raised px-2 text-[12px] text-ink"
                  value={customTo}
                  onChange={(event) => setCustomTo(event.target.value)}
                  data-compare-custom-to
                />
              </label>
            </div>
          )}
        </div>
        {data && (
          <p className="text-[11px] text-muted" data-compare-periods>
            {it.compare.periodA}: {formatDate(data.a.from)} – {formatDate(data.a.to)}
            {" · "}
            {it.compare.periodB}: {formatDate(data.b.from)} – {formatDate(data.b.to)}
          </p>
        )}
      </div>

      <div
        data-compare-ready={ready ? "1" : "0"}
        data-compare-mode-active={mode}
        data-compare-from={data?.a.from ?? period.start}
        data-compare-to={data?.a.to ?? period.end}
        data-compare-b-from={data?.b.from ?? ""}
        data-compare-b-to={data?.b.to ?? ""}
        className="max-h-[calc(100vh-340px)] overflow-auto pr-1"
        role="region"
        aria-label={it.compare.title}
        tabIndex={0}
      >
        {error && (
          <p role="alert" className="mb-3 text-[12px] text-neg">
            {error}
          </p>
        )}
        <CompareBody data={data} privacy={privacy} />
        {!ready && !error && <p className="mt-3 text-[11px] text-muted">{it.compare.loading}</p>}
      </div>
      <footer className="ed-status">
        <span className="text-[11px] text-muted">{it.compare.statusNote}</span>
      </footer>
    </Tavola>
  );
}
