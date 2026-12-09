import { useEffect, useState } from "react";

import type { ScreenProps } from "../App";
import type { AllocationReportDto } from "../bindings.specta";
import { Tavola } from "../components/EditorialTemplates";
import { Money } from "../components/Money";
import { allocationReport } from "../lib/backend";
import { formatDate, formatDecimalText, formatNumber, formatPercent } from "../lib/format";
import { it, tr } from "../lib/i18n";

function errorText(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

/** Percentuale dalla frazione grezza del motore, formattata una sola volta. */
function percent(weight: string): string {
  const value = Number(weight);
  return Number.isFinite(value) ? formatPercent(value, undefined, 1) : "—";
}

/** Larghezza della barra: presentazione della frazione, non un nuovo dato. */
function barWidth(weight: string): string {
  const value = Number(weight);
  if (!Number.isFinite(value)) return "0%";
  return `${Math.min(100, Math.max(0, value * 100))}%`;
}

/**
 * INV-5 — Allocazione, template T1.
 *
 * Classe, area, valuta, settore ed emittente, con look-through e HHI, arrivano
 * da `POST /api/portfolio/allocation`; l'interfaccia formatta soltanto.
 */
export function Allocation({ period, privacy }: Pick<ScreenProps, "period" | "privacy">) {
  const [data, setData] = useState<AllocationReportDto | null>(null);
  const [busy, setBusy] = useState(false);
  const [ready, setReady] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [attempt, setAttempt] = useState(0);

  useEffect(() => {
    let cancelled = false;
    setBusy(true);
    void allocationReport({ as_of: period.end })
      .then((next) => {
        if (cancelled) return;
        setData(next);
        setError(null);
      })
      .catch((cause: unknown) => {
        if (cancelled) return;
        setData(null);
        setError(errorText(cause));
      })
      .finally(() => {
        if (cancelled) return;
        setBusy(false);
        setReady(true);
      });
    return () => {
      cancelled = true;
    };
  }, [period.end, attempt]);

  return (
    <AllocationView
      data={data}
      privacy={privacy}
      busy={busy}
      ready={ready}
      error={error}
      asOf={period.end}
      onRetry={() => setAttempt((value) => value + 1)}
    />
  );
}

function AllocationView({
  data,
  privacy,
  busy,
  ready,
  error,
  asOf,
  onRetry,
}: {
  data: AllocationReportDto | null;
  privacy: boolean;
  busy: boolean;
  ready: boolean;
  error: string | null;
  asOf: string;
  onRetry: () => void;
}) {
  const empty = data?.empty ?? false;
  return (
    <Tavola
      embedded
      title={it.allocation.title}
      question={it.allocation.question}
      period={`${formatDate(data?.as_of ?? asOf)} · ${
        data ? `${formatNumber(data.concentration.positions)} ${it.allocation.positions}` : "—"
      }`}
      margin={
        <div
          role="region"
          tabIndex={0}
          className="grid max-h-[calc(100vh-290px)] content-start gap-2 overflow-auto pr-1"
          aria-label={it.allocation.rule}
        >
          <h2>{it.allocation.rule}</h2>
          <p>{data?.rule ?? it.allocation.ruleHint}</p>
          {data && data.missing.length > 0 && (
            <>
              <h2>{it.allocation.missing}</h2>
              <ul>
                {data.missing.map((line) => (
                  <li key={line}>{line}</li>
                ))}
              </ul>
            </>
          )}
        </div>
      }
    >
      <div
        data-allocation-ready={ready ? "1" : "0"}
        data-allocation-busy={busy ? "1" : "0"}
        data-allocation-as-of={data?.as_of ?? asOf}
        data-allocation-empty={empty ? "1" : "0"}
        className="grid max-h-[calc(100vh-290px)] content-start gap-5 overflow-auto pr-1"
        role="region"
        aria-label={it.allocation.title}
        tabIndex={0}
      >
        {error && (
          <div role="alert" className="grid gap-2 text-[12px] text-neg">
            <span>{tr(it.allocation.failed, { message: error })}</span>
            <button type="button" className="btn h-7 w-fit text-[11px]" onClick={onRetry}>
              {it.allocation.retry}
            </button>
          </div>
        )}

        <section aria-label={it.allocation.concentration} className="grid gap-1 border-b border-line pb-4">
          <span className="text-[11px] text-muted">{it.allocation.hhi}</span>
          <span
            className="tnum font-serif text-[40px] font-medium leading-none"
            data-allocation-hhi={data?.concentration.hhi ?? ""}
          >
            {data ? (privacy ? "•••••" : formatDecimalText(data.concentration.hhi)) : "—"}
          </span>
          <span className="text-[11px] text-muted">
            {it.allocation.hhiHint} ·{" "}
            {data
              ? `${it.allocation.effective}: ${
                  privacy ? "•••••" : formatDecimalText(data.concentration.effective_positions)
                } · ${it.allocation.total}: `
              : ""}
            {data && <Money value={data.total_value} privacy={privacy} />}
          </span>
        </section>

        {empty && (
          <p className="text-[12px] text-muted" data-allocation-empty-text="1">
            {it.allocation.empty}
          </p>
        )}

        {!empty &&
          (data?.dimensions ?? []).map((group) => (
            <section
              key={group.dimension}
              aria-label={group.label}
              data-allocation-dimension={group.dimension}
              data-allocation-method={group.method}
              data-allocation-slices={group.slices.length}
              className="grid gap-2"
            >
              <div className="flex flex-wrap items-baseline justify-between gap-2">
                <h2 className="text-[14px] font-560">{group.label}</h2>
                <span className="text-[11px] text-muted">
                  {group.method === "look-through"
                    ? it.allocation.methodLookThrough
                    : it.allocation.methodDirect}
                </span>
              </div>
              <ul className="grid gap-2">
                {group.slices.map((slice, index) => (
                  <li
                    key={slice.label}
                    data-allocation-slice={`${group.dimension}:${slice.label}`}
                    data-allocation-weight={slice.weight}
                    data-allocation-value={slice.value.minor}
                    className="grid gap-1"
                  >
                    <div className="flex items-baseline justify-between gap-3 text-[12px]">
                      <span>{slice.label}</span>
                      <span className="tnum text-muted">{privacy ? "•••••" : percent(slice.weight)}</span>
                    </div>
                    <div
                      aria-hidden="true"
                      className="h-[6px] overflow-hidden rounded-full border border-line"
                    >
                      <div
                        className="h-full rounded-full"
                        style={{
                          width: barWidth(slice.weight),
                          background: `var(--cat-${(index % 8) + 1})`,
                        }}
                      />
                    </div>
                    <div className="flex justify-between gap-3 text-[11px] text-muted">
                      <span>{it.allocation.value}</span>
                      <Money value={slice.value} privacy={privacy} />
                    </div>
                  </li>
                ))}
                {group.slices.length === 0 && (
                  <li className="text-[12px] text-muted">{it.allocation.emptyGroup}</li>
                )}
              </ul>
              {group.dimension === "issuer" && data && (
                <p className="text-[11px] text-muted" data-allocation-issuer-note="1">
                  {data.issuer_note}
                </p>
              )}
            </section>
          ))}
      </div>
      <footer className="ed-status flex flex-wrap items-center justify-between gap-2">
        <span className="text-[11px] text-muted">{it.allocation.statusNote}</span>
        <span className="tnum text-[11px] text-muted">
          {it.allocation.total}: {data ? <Money value={data.total_value} privacy={privacy} /> : "—"} ·{" "}
          {it.allocation.positions}:{" "}
          {data ? formatNumber(data.concentration.positions) : "—"}
        </span>
      </footer>
    </Tavola>
  );
}

/** Anteprima per Ladle e per la matrice visuale: dati già calcolati. */
export function AllocationPreview({
  data,
  privacy = false,
}: {
  data: AllocationReportDto;
  privacy?: boolean;
}) {
  return (
    <AllocationView
      data={data}
      privacy={privacy}
      busy={false}
      ready
      error={null}
      asOf={data.as_of}
      onRetry={() => undefined}
    />
  );
}
