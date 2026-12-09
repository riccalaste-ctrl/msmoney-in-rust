import { useEffect, useState } from "react";

import type { ScreenProps } from "../App";
import type { AgendaDto } from "../bindings.specta";
import { Tavola } from "../components/EditorialTemplates";
import { Money } from "../components/Money";
import { agenda } from "../lib/backend";
import { formatDate, formatLongDate, formatNumber } from "../lib/format";
import { it } from "../lib/i18n";

function stateLabel(state: string): string {
  if (state === "overdue") return it.agenda.stateOverdue;
  if (state === "due") return it.agenda.stateDue;
  return it.agenda.stateFuture;
}

function stateTone(state: string): string {
  if (state === "overdue") return "text-neg";
  if (state === "due") return "text-warn";
  return "text-muted";
}

function staleKind(kind: string): string {
  return kind === "fx" ? it.agenda.staleFx : it.agenda.stalePrice;
}

/** A margine: i conteggi del motore, la nota e la regola completa. */
function AgendaMargin({ data }: { data: AgendaDto }) {
  const rows: [string, number][] = [
    [it.agenda.summaryDue, data.counts.due],
    [it.agenda.summaryOverdue, data.counts.overdue],
    [it.agenda.summaryAccounts, data.counts.accounts],
    [it.agenda.summaryImports, data.counts.imports],
    [it.agenda.summaryStale, data.counts.stale],
  ];
  return (
    <div className="text-[13px]">
      <h2 className="font-serif text-[15px] font-medium not-italic">{it.agenda.summary}</h2>
      <dl className="mt-3 grid gap-1.5 text-[12px]">
        {rows.map(([label, value]) => (
          <div key={label} className="flex items-baseline gap-2">
            <dt className="text-muted">{label}</dt>
            <span className="ed-rule" aria-hidden="true" />
            <dd className="tnum shrink-0 font-[560]" data-agenda-count={label}>
              {formatNumber(value)}
            </dd>
          </div>
        ))}
      </dl>
      <p className="mt-4 border-t border-line pt-3 text-[12px] leading-snug">{it.agenda.note}</p>
      <p className="mt-2 text-[11px] leading-snug opacity-80" data-agenda-rule>
        {data.rule}
      </p>
    </div>
  );
}

/**
 * Corpo dell'Agenda: quello che scade nei prossimi trenta giorni, i conti da
 * riconciliare, gli import in bozza, i dati vecchi e le azioni fiscali
 * dichiarate assenti. Nessun conteggio è fatto qui.
 */
export function AgendaBody({
  data,
  privacy,
  onNavigate,
}: {
  data: AgendaDto;
  privacy: boolean;
  onNavigate: ScreenProps["onNavigate"];
}) {
  const idle =
    data.counts.due === 0 &&
    data.counts.accounts === 0 &&
    data.counts.imports === 0 &&
    data.counts.stale === 0;

  return (
    <div
      data-agenda-ready="1"
      data-agenda-as-of={data.as_of}
      data-agenda-due={data.due.length}
      data-agenda-overdue={data.counts.overdue}
      data-agenda-due-soon={data.counts.due_soon}
      data-agenda-due-later={data.counts.due_later}
      data-agenda-accounts={data.accounts.length}
      data-agenda-imports={data.imports.length}
      data-agenda-stale={data.stale.length}
      data-agenda-fiscal={data.fiscal.available ? "1" : "0"}
      data-agenda-idle={idle ? "1" : "0"}
    >
      {idle && (
        <div className="border-y border-line py-6" data-agenda-idle-box>
          <p className="font-serif text-[18px]">{it.agenda.empty}</p>
        </div>
      )}

      <section aria-labelledby="agenda-scadenze">
        <div className="flex flex-wrap items-baseline justify-between gap-2">
          <h2 id="agenda-scadenze">{it.agenda.due}</h2>
          <span className="text-[11px] text-muted">
            {it.agenda.horizon.replace("{days}", formatNumber(data.horizon_days))}
          </span>
        </div>
        <p className="mt-1 text-[11px] text-muted" data-agenda-counts>
          {it.agenda.dueCounts
            .replace("{overdue}", formatNumber(data.counts.overdue))
            .replace("{soon}", formatNumber(data.counts.due_soon))
            .replace("{later}", formatNumber(data.counts.due_later))}
        </p>
        {data.due.length === 0 ? (
          <p className="mt-2 text-[12px] text-muted" data-agenda-due-empty>
            {it.agenda.dueEmpty}
          </p>
        ) : (
          <ul className="mt-2 text-[12px]">
            {data.due.map((item) => (
              <li
                key={item.id}
                data-agenda-due-item={item.id}
                data-state={item.state}
                className="flex flex-wrap items-baseline gap-x-3 gap-y-1 border-b border-line/60 py-1.5"
              >
                <span className="tnum w-[76px] shrink-0 text-muted">{formatDate(item.date)}</span>
                <span className="min-w-0 flex-1 truncate font-[520]">{item.name}</span>
                <span className="text-[10px] text-muted">
                  {item.kind_label} · {item.cadence_label}
                  {item.source === "detected" && ` · ${it.schedule.detected}`}
                </span>
                <span className={`text-[10px] ${stateTone(item.state)}`}>
                  {stateLabel(item.state)}
                </span>
                <span className="tnum w-[92px] shrink-0 text-right">
                  <Money value={item.amount} privacy={privacy} />
                </span>
              </li>
            ))}
          </ul>
        )}
      </section>

      <div className="mt-6 grid grid-cols-12 gap-x-8 gap-y-6 border-t border-line pt-5">
        <section className="col-span-12 md:col-span-5" aria-labelledby="agenda-riconciliazione">
          <h2 id="agenda-riconciliazione">{it.agenda.reconcile}</h2>
          <p className="mt-1 text-[11px] text-muted">{it.agenda.reconcileHint}</p>
          {data.accounts.length === 0 ? (
            <p className="mt-2 text-[12px] text-muted" data-agenda-accounts-empty>
              {data.missing.find((line) => line.includes("riconciliare")) ?? ""}
            </p>
          ) : (
            <ul className="mt-2 text-[12px]">
              {data.accounts.map((account) => (
                <li
                  key={account.id}
                  data-agenda-account={account.id}
                  data-unreconciled={account.unreconciled}
                  className="border-b border-line/60 py-1.5"
                >
                  <div className="flex flex-wrap items-baseline justify-between gap-2">
                    <span className="min-w-0 truncate font-[520]">{account.name}</span>
                    <span className="tnum shrink-0 text-[11px] text-ink-2">
                      {account.unreconciled === 1
                        ? it.agenda.movementOne
                        : it.agenda.movements.replace("{n}", formatNumber(account.unreconciled))}
                    </span>
                  </div>
                  {account.last && (
                    <div className="text-[10px] text-muted">
                      {it.agenda.lastMovement.replace("{date}", formatDate(account.last))}
                    </div>
                  )}
                </li>
              ))}
            </ul>
          )}
          <button
            type="button"
            className="btn btn-ghost mt-2 h-6 px-1.5 text-[11px] text-muted"
            onClick={() => onNavigate("reconciliation")}
          >
            {it.agenda.openReconciliation}
          </button>
        </section>

        <section className="col-span-12 md:col-span-4" aria-labelledby="agenda-import">
          <h2 id="agenda-import">{it.agenda.imports}</h2>
          <p className="mt-1 text-[11px] text-muted">{it.agenda.importsHint}</p>
          {data.imports.length === 0 ? (
            <p className="mt-2 text-[12px] text-muted" data-agenda-imports-empty>
              {data.missing.find((line) => line.includes("import")) ?? ""}
            </p>
          ) : (
            <ul className="mt-2 text-[12px]">
              {data.imports.map((batch) => (
                <li
                  key={batch.id}
                  data-agenda-import-batch={batch.id}
                  className="border-b border-line/60 py-1.5"
                >
                  <div className="min-w-0 truncate font-[520]">{batch.source}</div>
                  <div className="text-[10px] text-muted">
                    {batch.rows === 1
                      ? it.agenda.rowOne
                      : it.agenda.importRows.replace("{n}", formatNumber(batch.rows))}{" "}
                    · {formatDate(batch.imported_on)}
                  </div>
                </li>
              ))}
            </ul>
          )}
          <button
            type="button"
            className="btn btn-ghost mt-2 h-6 px-1.5 text-[11px] text-muted"
            onClick={() => onNavigate("import")}
          >
            {it.agenda.openImport}
          </button>
        </section>

        <section className="col-span-12 md:col-span-3" aria-labelledby="agenda-dati">
          <h2 id="agenda-dati">{it.agenda.stale}</h2>
          <p className="mt-1 text-[11px] text-muted">
            {it.agenda.staleHint.replace("{days}", formatNumber(data.stale_after_days))}
          </p>
          {data.stale.length === 0 ? (
            <p className="mt-2 text-[12px] text-muted" data-agenda-stale-empty>
              {data.missing.find((line) => line.includes("prezzo")) ?? ""}
            </p>
          ) : (
            <ul className="mt-2 text-[12px]">
              {data.stale.map((item) => (
                <li
                  key={`${item.kind}-${item.label}`}
                  data-agenda-stale-item={`${item.kind}-${item.label}`}
                  data-days={item.days}
                  className="border-b border-line/60 py-1.5"
                >
                  <div className="text-[10px] text-muted">{staleKind(item.kind)}</div>
                  <div className="min-w-0 truncate font-[520]">{item.label}</div>
                  <div className="tnum text-[10px] text-muted">
                    {formatDate(item.date)} ·{" "}
                    {it.agenda.staleDays.replace("{n}", formatNumber(item.days))}
                  </div>
                </li>
              ))}
            </ul>
          )}
          <button
            type="button"
            className="btn btn-ghost mt-2 h-6 px-1.5 text-[11px] text-muted"
            onClick={() => onNavigate("portfolio")}
          >
            {it.agenda.openPortfolio}
          </button>

          <div className="mt-4 border-t border-line pt-3" data-agenda-fiscal-block>
            <div className="flex flex-wrap items-baseline justify-between gap-2">
              <h3 className="text-[12px] font-[560]">{it.agenda.fiscal}</h3>
              <span className="text-[10px] text-muted">{it.agenda.unavailable}</span>
            </div>
            <p className="mt-1 text-[11px] leading-snug text-muted" data-agenda-fiscal-note>
              {data.fiscal.note}
            </p>
          </div>
        </section>
      </div>
    </div>
  );
}

/** Tavola completa con dati pronti: serve alle storie degli stati. */
export function AgendaPreview({
  data,
  privacy = false,
}: {
  data: AgendaDto;
  privacy?: boolean;
}) {
  return (
    <Tavola
      embedded
      title={it.agenda.title}
      question={it.agenda.question}
      period={formatLongDate(data.as_of)}
      margin={<AgendaMargin data={data} />}
    >
      <AgendaBody data={data} privacy={privacy} onNavigate={() => undefined} />
    </Tavola>
  );
}

function errorText(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

/** OGG-2 — L'Agenda, template T1. */
export function Agenda({ period, privacy, onNavigate }: ScreenProps) {
  const [data, setData] = useState<AgendaDto | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    void agenda({ as_of: period.end })
      .then((next) => {
        if (cancelled) return;
        setData(next);
        setError(null);
      })
      .catch((cause: unknown) => {
        if (cancelled) return;
        setData(null);
        setError(errorText(cause));
      });
    return () => {
      cancelled = true;
    };
  }, [period.end]);

  return (
    <Tavola
      embedded
      title={it.agenda.title}
      question={it.agenda.question}
      period={formatLongDate(period.end)}
      margin={data ? <AgendaMargin data={data} /> : undefined}
    >
      {error ? (
        <p className="text-[12px] text-neg" data-agenda-error>
          {it.agenda.failed.replace("{message}", error)}
        </p>
      ) : !data ? (
        <p className="text-[12px] text-muted" data-agenda-loading>
          {it.agenda.loading}
        </p>
      ) : (
        <AgendaBody data={data} privacy={privacy} onNavigate={onNavigate} />
      )}
    </Tavola>
  );
}
