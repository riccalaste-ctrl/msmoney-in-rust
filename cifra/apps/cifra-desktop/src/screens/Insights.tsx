import { useCallback, useEffect, useState } from "react";

import type { ScreenProps } from "../App";
import type { InsightDto, MoneyDto, InsightsDto } from "../bindings.specta";
import { Tavola } from "../components/EditorialTemplates";
import { Icon } from "../components/Icons";
import { Money } from "../components/Money";
import { insights as loadInsights, setInsightSilenced } from "../lib/backend";
import { insightBecause, insightDetail, insightTitle } from "../lib/insights";
import { formatNumber } from "../lib/format";
import { it, tr } from "../lib/i18n";

const KIND_ORDER = ["subscription", "anomaly", "concentration"] as const;

function errorText(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

function kindLabel(kind: string): string {
  if (kind === "subscription") return it.insights.kindSubscription;
  if (kind === "anomaly") return it.insights.kindAnomaly;
  if (kind === "concentration") return it.insights.kindConcentration;
  return kind;
}

function countText(count: number): string {
  return count === 1
    ? it.insights.countOne
    : tr(it.insights.countMany, { n: formatNumber(count) });
}

function kindTotal(data: InsightsDto, kind: string): MoneyDto | null {
  return data.kinds.find((row) => row.kind === kind)?.total ?? null;
}

/** Importo del tipo se presente, altrimenti l'assenza dichiarata. */
function KindAmount({
  data,
  kind,
  privacy,
}: {
  data: InsightsDto;
  kind: string;
  privacy: boolean;
}) {
  const total = kindTotal(data, kind);
  return (
    <dd className="tnum mt-0.5 text-[15px] font-560" data-insights-kind-value={kind}>
      {total ? (
        <Money value={total} privacy={privacy} />
      ) : (
        <span className="text-[12px] font-400 text-muted">{it.insights.none}</span>
      )}
    </dd>
  );
}

function InsightRow({
  insight,
  privacy,
  busy,
  onSilence,
}: {
  insight: InsightDto;
  privacy: boolean;
  busy: boolean;
  onSilence: (id: string) => void;
}) {
  return (
    <li
      data-insight={insight.id}
      data-insight-kind={insight.kind}
      className="border-b border-line/50 pb-1.5"
    >
      <div className="flex flex-wrap items-baseline gap-x-3 gap-y-1">
        <span className="text-[12px] font-560">{insightTitle(insight)}</span>
        <span className="tnum ml-auto text-[12px]">
          <Money value={insight.amount} privacy={privacy} />
        </span>
        <button
          type="button"
          className="btn btn-ghost h-6 shrink-0 px-1.5 text-[10px] text-muted"
          onClick={() => onSilence(insight.id)}
          disabled={busy}
          data-insight-silence={insight.id}
          aria-label={`${it.insight.silence}: ${insightTitle(insight)}`}
        >
          <Icon name="eyeOff" size={11} /> {it.insight.silence}
        </button>
      </div>
      <p className="text-[11px] text-ink-2">
        {privacy ? tr("Dettaglio nascosto dalla Privacy Mode.") : insightDetail(insight)}
      </p>
      <p className="flex items-start gap-1 text-[10px] text-muted">
        <Icon name="analysis" size={11} />
        <span>
          <strong className="font-560 text-ink-2">{it.analysis.because}:</strong>{" "}
          {privacy ? tr("motivazione nascosta dalla Privacy Mode.") : insightBecause(insight)}
        </span>
      </p>
    </li>
  );
}

/** Corpo della pagina: riepilogo, osservazioni per tipo, silenziate e regola. */
export function InsightsBody({
  data,
  privacy,
  busy = false,
  error = null,
  onSilence,
  onRestore,
}: {
  data: InsightsDto | null;
  privacy: boolean;
  busy?: boolean;
  error?: string | null;
  onSilence?: (id: string) => void;
  onRestore?: () => void;
}) {
  if (!data) return null;
  const empty = data.total === 0;
  return (
    <div className="grid gap-3">
      <section aria-label={it.insights.summary}>
        <dl className="grid gap-x-6 gap-y-1 text-[11px] sm:grid-cols-4">
          <div data-insights-total className="border-b border-line/60 pb-1">
            <dt className="text-muted">{it.insights.total}</dt>
            <dd className="tnum mt-0.5 text-[15px] font-560">{formatNumber(data.total)}</dd>
          </div>
          <div data-insights-subs className="border-b border-line/60 pb-1">
            <dt className="text-muted">{it.insights.subscriptions}</dt>
            <KindAmount data={data} kind="subscription" privacy={privacy} />
          </div>
          <div data-insights-anomalies className="border-b border-line/60 pb-1">
            <dt className="text-muted">{it.insights.anomalies}</dt>
            <KindAmount data={data} kind="anomaly" privacy={privacy} />
          </div>
          <div data-insights-concentration className="border-b border-line/60 pb-1">
            <dt className="text-muted">{it.insights.concentration}</dt>
            <KindAmount data={data} kind="concentration" privacy={privacy} />
          </div>
        </dl>
      </section>

      {empty ? (
        <div className="grid gap-1" data-insights-empty>
          <p className="text-[12px] text-muted">
            {data.silenced.length > 0 ? it.insight.allSilenced : it.insights.empty}
          </p>
          {data.silenced.length === 0 && data.missing && (
            <p className="text-[10px] text-muted" data-insights-missing>
              {data.missing}
            </p>
          )}
        </div>
      ) : (
        KIND_ORDER.map((kind) => {
          const group = data.kinds.find((row) => row.kind === kind);
          if (!group) return null;
          const items = data.items.filter((insight) => insight.kind === kind);
          if (items.length === 0) return null;
          const total = kindTotal(data, kind);
          return (
            <section
              key={kind}
              aria-label={kindLabel(kind)}
              data-insight-group={kind}
              data-insight-group-count={group.count}
            >
              <div className="flex flex-wrap items-baseline justify-between gap-2">
                <h2 className="text-[14px] font-560">{kindLabel(kind)}</h2>
                <span className="text-[10px] text-muted">
                  {countText(group.count)}
                  {total && (
                    <>
                      {" · "}
                      <Money value={total} privacy={privacy} />
                    </>
                  )}
                </span>
              </div>
              <ul className="mt-1 grid gap-1.5">
                {items.map((insight) => (
                  <InsightRow
                    key={insight.id}
                    insight={insight}
                    privacy={privacy}
                    busy={busy}
                    onSilence={onSilence ?? (() => undefined)}
                  />
                ))}
              </ul>
            </section>
          );
        })
      )}

      {data.silenced.length > 0 && (
        <div className="flex flex-wrap items-center justify-between gap-2 text-[10px] text-muted">
          <span data-insights-silenced>
            {countText(data.silenced.length)} · {it.insight.hint}
          </span>
          <button
            type="button"
            className="btn btn-ghost h-6 px-1.5 text-[11px] text-brand"
            onClick={onRestore ?? (() => undefined)}
            disabled={busy}
            data-insights-restore
          >
            {it.insight.restore}
          </button>
        </div>
      )}

      {error && (
        <p role="alert" className="text-[11px] text-neg">
          {error}
        </p>
      )}

      <p className="text-[10px] text-muted" data-insights-rule>
        {data.rule}
      </p>
    </div>
  );
}

/** Tavola completa con dati pronti: serve alle storie degli stati. */
export function InsightsPreview({
  data,
  privacy = false,
}: {
  data: InsightsDto;
  privacy?: boolean;
}) {
  return (
    <Tavola
      embedded
      title={it.insights.title}
      question={it.insights.question}
      period={data.label}
    >
      <InsightsBody data={data} privacy={privacy} />
    </Tavola>
  );
}

/** FLU-9 — Insight, template T1. */
export function Insights({ period, privacy }: ScreenProps) {
  const [data, setData] = useState<InsightsDto | null>(null);
  const [ready, setReady] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const load = useCallback(() => {
    let cancelled = false;
    void loadInsights({ from: period.start, to: period.end })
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
  }, [period.start, period.end]);

  useEffect(() => load(), [load]);

  async function change(id: string | null, silenced: boolean) {
    setBusy(true);
    setError(null);
    try {
      await setInsightSilenced({ id, silenced });
      await loadInsights({ from: period.start, to: period.end }).then(setData);
    } catch (cause) {
      setError(
        cause instanceof Error
          ? cause.message
          : silenced
            ? it.insight.silenceError
            : it.insight.restoreError,
      );
    } finally {
      setBusy(false);
    }
  }

  return (
    <Tavola
      embedded
      title={it.insights.title}
      question={it.insights.question}
      period={data?.label ?? ""}
    >
      <div
        data-insights-ready={ready ? "1" : "0"}
        data-insights-from={data?.from ?? period.start}
        data-insights-to={data?.to ?? period.end}
        data-insights-label={data?.label ?? ""}
        data-insights-count={data?.total ?? 0}
        data-insights-silenced-count={data?.silenced.length ?? 0}
        className="max-h-[calc(100vh-290px)] overflow-auto pr-1"
        role="region"
        aria-label={it.insights.title}
        tabIndex={0}
      >
        {error && !data && (
          <p role="alert" className="mb-3 text-[12px] text-neg">
            {error}
          </p>
        )}
        <InsightsBody
          data={data}
          privacy={privacy}
          busy={busy}
          error={data ? error : null}
          onSilence={(id) => void change(id, true)}
          onRestore={() => void change(null, false)}
        />
        {!ready && !error && (
          <p className="mt-3 text-[11px] text-muted">{it.insights.loading}</p>
        )}
      </div>
      <footer className="ed-status">
        <span className="text-[11px] text-muted">{it.insights.statusNote}</span>
      </footer>
    </Tavola>
  );
}
