import type { InsightDto } from "../bindings/InsightDto";
import { it, tr } from "../lib/i18n";
import { insightBecause, insightDetail, insightTitle } from "../lib/insights";
import { Icon } from "./Icons";
import { Money } from "./Money";

export function InsightList({
  insights,
  silenced,
  privacy,
  busy,
  error,
  emptyText,
  compact = false,
  onSilence,
  onRestore,
}: {
  insights: InsightDto[];
  silenced: string[];
  privacy: boolean;
  busy: boolean;
  error: string | null;
  emptyText: string;
  compact?: boolean;
  onSilence: (id: string) => void;
  onRestore: () => void;
}) {
  return (
    <>
      {insights.length === 0 ? (
        <p className={`${compact ? "py-6" : "py-8"} text-center text-[13px] text-muted`}>
          {silenced.length > 0 ? it.insight.allSilenced : emptyText}
        </p>
      ) : (
        <ul className={compact ? "space-y-3" : "grid gap-3 md:grid-cols-2"}>
          {insights.map((insight) => (
            <li
              key={insight.id}
              className={`rounded-[8px] border border-line bg-base/60 ${compact ? "p-3" : "p-4"}`}
            >
              <div className="flex items-start justify-between gap-3">
                <div>
                  <div className="text-[13px] font-560">{insightTitle(insight)}</div>
                  <div className="mt-1 text-[12px] text-ink-2">
                    {privacy ? tr("Dettaglio nascosto dalla Privacy Mode.") : insightDetail(insight)}
                  </div>
                </div>
                <Money value={insight.amount} privacy={privacy} className="text-[13px]" />
              </div>
              <div className="mt-2 flex items-start justify-between gap-2">
                <div className="flex items-start gap-1.5 text-[11px] text-muted">
                  <Icon name="analysis" size={13} />
                  <span>
                    <strong className="font-560 text-ink-2">{it.analysis.because}:</strong>{" "}
                    {privacy ? tr("motivazione nascosta dalla Privacy Mode.") : insightBecause(insight)}
                  </span>
                </div>
                <button
                  type="button"
                  className="btn btn-ghost h-7 shrink-0 px-2 text-[11px] text-muted"
                  onClick={() => onSilence(insight.id)}
                  disabled={busy}
                  aria-label={`${it.insight.silence}: ${insightTitle(insight)}`}
                >
                  <Icon name="eyeOff" size={12} /> {it.insight.silence}
                </button>
              </div>
            </li>
          ))}
        </ul>
      )}

      {silenced.length > 0 && (
        <div className="mt-3 flex flex-wrap items-center justify-between gap-2 text-[11px] text-muted">
          <span>
            {silenced.length === 1
              ? it.insight.silencedOne
              : tr(it.insight.silencedMany, { n: silenced.length })}
            . {it.insight.hint}
          </span>
          <button
            type="button"
            className="btn btn-ghost h-7 px-2 text-[12px] text-brand"
            onClick={onRestore}
            disabled={busy}
          >
            {it.insight.restore}
          </button>
        </div>
      )}

      {error && (
        <p role="alert" className="mt-2 text-[11px] text-neg">
          {error}
        </p>
      )}
    </>
  );
}
