import { useEffect, useState } from "react";
import type { ScreenProps } from "../App";
import type { ChronologyDto, ChronologyRequest } from "../bindings.specta";
import { Registro } from "../components/EditorialTemplates";
import { Icon } from "../components/Icons";
import { runChronology } from "../lib/backend";
import { formatDate, formatNumber } from "../lib/format";
import { tr } from "../lib/i18n";
import { CRONOLOGIA_PIENA, CRONOLOGIA_VUOTA } from "./ChronologyFixtures";

function todayIso(): string {
  const now = new Date();
  const month = String(now.getMonth() + 1).padStart(2, "0");
  const day = String(now.getDate()).padStart(2, "0");
  return `${now.getFullYear()}-${month}-${day}`;
}

/** Filtri della pagina, gli stessi che il motore riceve. */
export interface ChronologyFilters {
  days: number;
  entity: string;
  op: string;
  search: string;
}

export const CHRONOLOGY_DEFAULT_FILTERS: ChronologyFilters = {
  days: 30,
  entity: "all",
  op: "all",
  search: "",
};

function windowLabel(days: number): string {
  if (days === 0) return tr("Tutto il registro");
  return tr("Ultimi {n} giorni", { n: days });
}

function opOptions() {
  return [
    { key: "all", label: tr("Tutte le operazioni") },
    { key: "insert", label: tr("Inserimento") },
    { key: "update", label: tr("Modifica") },
    { key: "delete", label: tr("Cancellazione") },
  ];
}

/** Il colore non è l'unico segno: ogni operazione ha la sua parola. */
function opTone(op: string): string {
  if (op === "delete") return "text-neg";
  if (op === "update") return "text-warn";
  return "text-pos";
}

/**
 * Cronologia modifiche (ARC-4, template T2 `Registro`).
 *
 * Motore: `chronology_report` in Rust (`docs/DOMAIN.md` §25) filtra e conta le
 * righe del registro append-only dello store; la pagina formatta e presenta.
 * Nessun calcolo in TypeScript: i filtri vanno al motore, non alla tavola.
 */
export function ChronologyView({
  data,
  filters = CHRONOLOGY_DEFAULT_FILTERS,
  busy = false,
  ready = true,
  error = null,
  asOf,
  onRetry,
  onFilters,
}: {
  data: ChronologyDto | null;
  filters?: ChronologyFilters;
  busy?: boolean;
  ready?: boolean;
  error?: string | null;
  asOf: string;
  onRetry?: () => void;
  onFilters?: (next: ChronologyFilters) => void;
}) {
  const totals = data?.totals;
  const rows = data?.rows ?? [];
  const entities = data?.entities ?? [];
  const windows = data?.windows ?? [7, 30, 90, 0];
  const filtersActive =
    filters.days !== CHRONOLOGY_DEFAULT_FILTERS.days ||
    filters.entity !== "all" ||
    filters.op !== "all" ||
    filters.search.trim() !== "";
  const setFilters = (patch: Partial<ChronologyFilters>) => {
    onFilters?.({ ...filters, ...patch });
  };

  return (
    <div
      data-chronology-ready={ready ? "1" : "0"}
      data-chronology-busy={busy ? "1" : "0"}
      data-chronology-as-of={data?.as_of ?? asOf}
      data-chronology-records={String(totals?.records ?? 0)}
      data-chronology-inserts={String(totals?.inserts ?? 0)}
      data-chronology-updates={String(totals?.updates ?? 0)}
      data-chronology-deletes={String(totals?.deletes ?? 0)}
      data-chronology-days={String(totals?.days ?? 0)}
      data-chronology-recorded={String(data?.recorded ?? 0)}
      data-chronology-empty={data?.empty ? "1" : "0"}
      data-chronology-filtered-empty={data?.filtered_empty ? "1" : "0"}
      data-chronology-truncated={data?.truncated ? "1" : "0"}
      data-chronology-first-at={data?.first_at ?? ""}
      data-chronology-last-at={data?.last_at ?? ""}
      data-chronology-device={data?.device ?? ""}
    >
      <Registro
        embedded
        title={tr("Cronologia modifiche")}
        question={tr("Chi ha cambiato cosa e quando?")}
        period={`${formatDate(data?.as_of ?? asOf)} · ${tr("{n} modifiche nel periodo", {
          n: formatNumber(totals?.records ?? 0, undefined, 0),
        })}`}
        filters={
          <div className="flex flex-wrap items-center gap-2 text-[12px] text-muted">
            <label className="flex items-center gap-1.5">
              <span className="sr-only">{tr("Periodo")}</span>
              <select
                className="field h-8 text-[12px]"
                value={String(filters.days)}
                onChange={(event) => setFilters({ days: Number(event.target.value) })}
                aria-label={tr("Periodo della cronologia")}
                data-chronology-filter-days={String(filters.days)}
              >
                {windows.map((days) => (
                  <option key={days} value={String(days)}>
                    {windowLabel(days)}
                  </option>
                ))}
              </select>
            </label>
            <label className="flex items-center gap-1.5">
              <span className="sr-only">{tr("Entità")}</span>
              <select
                className="field h-8 text-[12px]"
                value={filters.entity}
                onChange={(event) => setFilters({ entity: event.target.value })}
                aria-label={tr("Entità della cronologia")}
                data-chronology-filter-entity={filters.entity}
              >
                <option value="all">{tr("Tutte le entità")}</option>
                {entities.map((entity) => (
                  <option key={entity.entity} value={entity.entity}>
                    {tr(entity.label)} ({formatNumber(entity.total, undefined, 0)})
                  </option>
                ))}
              </select>
            </label>
            <label className="flex items-center gap-1.5">
              <span className="sr-only">{tr("Operazione")}</span>
              <select
                className="field h-8 text-[12px]"
                value={filters.op}
                onChange={(event) => setFilters({ op: event.target.value })}
                aria-label={tr("Operazione della cronologia")}
                data-chronology-filter-op={filters.op}
              >
                {opOptions().map((option) => (
                  <option key={option.key} value={option.key}>
                    {option.label}
                  </option>
                ))}
              </select>
            </label>
            <input
              className="field h-8 min-w-[180px] flex-1 text-[12px]"
              placeholder={tr("Cerca nell'oggetto o nell'entità")}
              value={filters.search}
              onChange={(event) => setFilters({ search: event.target.value })}
              aria-label={tr("Cerca nella cronologia")}
              data-chronology-filter-search={filters.search}
            />
            {filtersActive && (
              <button
                type="button"
                className="btn btn-ghost h-8 text-[12px]"
                onClick={() => onFilters?.(CHRONOLOGY_DEFAULT_FILTERS)}
                data-chronology-filter-reset="1"
              >
                {tr("Azzera filtri")}
              </button>
            )}
          </div>
        }
        grid={
          <div className="grid gap-6">
            {error && (
              <p className="text-[12px] text-neg" role="alert" data-chronology-error={error}>
                {tr("Cronologia non disponibile: {message}", { message: error })}{" "}
                {onRetry && (
                  <button
                    type="button"
                    className="btn btn-ghost h-7 px-2 text-[11px]"
                    onClick={onRetry}
                    data-chronology-retry="1"
                  >
                    {tr("Riprova")}
                  </button>
                )}
              </p>
            )}
            {busy && !data && (
              <p className="py-8 text-center text-[13px] text-muted" data-chronology-loading="1">
                {tr("Lettura del registro…")}
              </p>
            )}

            <section aria-label={tr("Totali della cronologia")} className="grid gap-3">
              <div className="grid grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-5">
                <div>
                  <span className="label">{tr("Modifiche")}</span>
                  <span className="tnum mt-1 block font-serif text-[24px] leading-none" data-chronology-stat-records={String(totals?.records ?? 0)}>
                    {formatNumber(totals?.records ?? 0, undefined, 0)}
                  </span>
                </div>
                <div>
                  <span className="label">{tr("Inserimenti")}</span>
                  <span className="tnum mt-1 block font-serif text-[24px] leading-none text-pos" data-chronology-stat-inserts={String(totals?.inserts ?? 0)}>
                    {formatNumber(totals?.inserts ?? 0, undefined, 0)}
                  </span>
                </div>
                <div>
                  <span className="label">{tr("Modifiche")}</span>
                  <span className="tnum mt-1 block font-serif text-[24px] leading-none text-warn" data-chronology-stat-updates={String(totals?.updates ?? 0)}>
                    {formatNumber(totals?.updates ?? 0, undefined, 0)}
                  </span>
                </div>
                <div>
                  <span className="label">{tr("Cancellazioni")}</span>
                  <span className={`tnum mt-1 block font-serif text-[24px] leading-none ${(totals?.deletes ?? 0) > 0 ? "text-neg" : ""}`} data-chronology-stat-deletes={String(totals?.deletes ?? 0)}>
                    {formatNumber(totals?.deletes ?? 0, undefined, 0)}
                  </span>
                </div>
                <div>
                  <span className="label">{tr("Giorni con modifiche")}</span>
                  <span className="tnum mt-1 block font-serif text-[24px] leading-none" data-chronology-stat-days={String(totals?.days ?? 0)}>
                    {formatNumber(totals?.days ?? 0, undefined, 0)}
                  </span>
                  <span className="block text-[11px] text-muted">
                    {tr("ultima modifica: {date}", { date: data?.last_day ?? "—" })}
                  </span>
                </div>
              </div>
            </section>

            <section aria-label={tr("Modifiche del periodo")} className="grid gap-2">
              <h2 className="text-[14px] font-560">{tr("Modifiche del periodo")}</h2>
              {data?.empty ? (
                <p className="py-6 text-center text-[13px] text-muted" data-chronology-empty-note="1">
                  {tr("Il registro è vuoto: nessuna modifica è stata ancora scritta in questo archivio.")}
                </p>
              ) : data?.filtered_empty ? (
                <p className="py-6 text-center text-[13px] text-muted" data-chronology-empty-note="1">
                  {tr("Nessuna modifica corrisponde ai filtri scelti.")}
                </p>
              ) : (
                <div className="scroll-contained overflow-x-clip">
                  <div
                    className="min-w-0 overflow-x-auto"
                    role="region"
                    aria-label={tr("Modifiche del periodo")}
                    tabIndex={0}
                  >
                    <table className="w-full border-collapse text-[12px]">
                      <caption className="sr-only">{tr("Modifiche del periodo")}</caption>
                      <thead>
                        <tr className="text-left text-[10px] uppercase tracking-wide text-muted">
                          <th scope="col" className="py-2 pr-3 font-560">
                            {tr("Quando")}
                          </th>
                          <th scope="col" className="py-2 pr-3 font-560">
                            {tr("Operazione")}
                          </th>
                          <th scope="col" className="py-2 pr-3 font-560">
                            {tr("Entità")}
                          </th>
                          <th scope="col" className="py-2 pr-3 font-560">
                            {tr("Oggetto")}
                          </th>
                          <th scope="col" className="py-2 pl-3 font-560">
                            {tr("Dispositivo")}
                          </th>
                        </tr>
                      </thead>
                      <tbody>
                        {rows.map((row) => (
                          <tr
                            key={`${row.seq}-${row.at}`}
                            data-chronology-row={row.seq}
                            data-chronology-row-op={row.op}
                            data-chronology-row-entity={row.entity}
                            data-chronology-row-date={row.date}
                            data-chronology-row-subject={row.subject}
                          >
                            <th scope="row" className="py-2 pr-3 text-left font-normal whitespace-nowrap">
                              <span className="tnum">{row.date}</span>
                              <span className="block text-[11px] text-muted">{row.time}</span>
                            </th>
                            <td className={`py-2 pr-3 whitespace-nowrap ${opTone(row.op)}`}>
                              {tr(row.op_label)}
                            </td>
                            <td className="py-2 pr-3">{tr(row.entity_label)}</td>
                            <td className="py-2 pr-3">{row.subject}</td>
                            <td className="py-2 pl-3 font-mono text-[10px] text-muted">
                              {row.device}
                            </td>
                          </tr>
                        ))}
                      </tbody>
                    </table>
                  </div>
                </div>
              )}
              {data?.truncated && (
                <p className="text-[11px] text-muted" data-chronology-truncated-note="1">
                  {tr(
                    "L'elenco mostra le 200 modifiche più recenti del periodo: i totali contano tutte.",
                  )}
                </p>
              )}
            </section>

            <section aria-label={tr("Modifiche per giorno")} className="grid gap-2">
              <h2 className="text-[14px] font-560">{tr("Modifiche per giorno")}</h2>
              {(data?.days.length ?? 0) === 0 ? (
                <p className="text-[12px] text-muted" data-chronology-days-empty="1">
                  {tr("Nessuna giornata da mostrare nel periodo scelto.")}
                </p>
              ) : (
                <div className="overflow-auto" role="region" aria-label={tr("Modifiche per giorno")} tabIndex={0}>
                  <table className="w-full border-collapse text-[12px]">
                    <caption className="sr-only">{tr("Modifiche per giorno")}</caption>
                    <thead>
                      <tr className="text-left text-[10px] uppercase tracking-wide text-muted">
                        <th scope="col" className="py-2 pr-3 font-560">
                          {tr("Giorno")}
                        </th>
                        <th scope="col" className="py-2 pr-3 text-right font-560">
                          {tr("Inserimenti")}
                        </th>
                        <th scope="col" className="py-2 pr-3 text-right font-560">
                          {tr("Modifiche")}
                        </th>
                        <th scope="col" className="py-2 pr-3 text-right font-560">
                          {tr("Cancellazioni")}
                        </th>
                        <th scope="col" className="py-2 pl-3 text-right font-560">
                          {tr("Totale")}
                        </th>
                      </tr>
                    </thead>
                    <tbody>
                      {(data?.days ?? []).map((day) => (
                        <tr key={day.date} data-chronology-day={day.date} data-chronology-day-total={day.total}>
                          <th scope="row" className="py-2 pr-3 text-left font-normal tnum">
                            {day.date}
                          </th>
                          <td className="tnum py-2 pr-3 text-right">{formatNumber(day.inserts, undefined, 0)}</td>
                          <td className="tnum py-2 pr-3 text-right">{formatNumber(day.updates, undefined, 0)}</td>
                          <td className="tnum py-2 pr-3 text-right">{formatNumber(day.deletes, undefined, 0)}</td>
                          <td className="tnum py-2 pl-3 text-right">{formatNumber(day.total, undefined, 0)}</td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              )}
            </section>

            <section aria-label={tr("Modifiche per entità")} className="grid gap-2">
              <h2 className="text-[14px] font-560">{tr("Modifiche per entità")}</h2>
              <div className="overflow-auto" role="region" aria-label={tr("Modifiche per entità")} tabIndex={0}>
                <table className="w-full border-collapse text-[12px]">
                  <caption className="sr-only">{tr("Modifiche per entità")}</caption>
                  <thead>
                    <tr className="text-left text-[10px] uppercase tracking-wide text-muted">
                      <th scope="col" className="py-2 pr-3 font-560">
                        {tr("Entità")}
                      </th>
                      <th scope="col" className="py-2 pr-3 text-right font-560">
                        {tr("Inserimenti")}
                      </th>
                      <th scope="col" className="py-2 pr-3 text-right font-560">
                        {tr("Modifiche")}
                      </th>
                      <th scope="col" className="py-2 pr-3 text-right font-560">
                        {tr("Cancellazioni")}
                      </th>
                      <th scope="col" className="py-2 pl-3 text-right font-560">
                        {tr("Totale")}
                      </th>
                    </tr>
                  </thead>
                  <tbody>
                    {entities.map((entity) => (
                      <tr
                        key={entity.entity}
                        data-chronology-entity={entity.entity}
                        data-chronology-entity-total={entity.total}
                      >
                        <th scope="row" className="py-2 pr-3 text-left font-normal">
                          {tr(entity.label)}
                        </th>
                        <td className="tnum py-2 pr-3 text-right">{formatNumber(entity.inserts, undefined, 0)}</td>
                        <td className="tnum py-2 pr-3 text-right">{formatNumber(entity.updates, undefined, 0)}</td>
                        <td className="tnum py-2 pr-3 text-right">{formatNumber(entity.deletes, undefined, 0)}</td>
                        <td className="tnum py-2 pl-3 text-right">{formatNumber(entity.total, undefined, 0)}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            </section>

            <section aria-label={tr("Come si legge")} className="grid gap-2 border-t border-line pt-4">
              <h2 className="text-[14px] font-560">{tr("Come si legge")}</h2>
              <p className="text-[12px] leading-relaxed text-muted" data-chronology-rule="1">
                {data?.rule ?? ""}
              </p>
              {data && data.missing.length > 0 && (
                <ul className="list-disc pl-5 text-[12px] leading-relaxed text-muted">
                  {data.missing.map((line) => (
                    <li key={line} data-chronology-missing-line={line}>
                      {line}
                    </li>
                  ))}
                </ul>
              )}
              <p className="flex items-start gap-2 text-[12px] leading-relaxed text-ink-2" data-chronology-banner="1">
                <Icon name="alert" size={14} />
                <span>
                  {tr(
                    "Il registro è in sola aggiunta e vive dentro il file cifrato: nessuna modifica, nessuna cancellazione delle righe, nessun dato in chiaro sul disco.",
                  )}
                </span>
              </p>
            </section>
          </div>
        }
        status={
          <div className="flex flex-wrap items-baseline gap-x-4 gap-y-1 text-[11px] text-muted">
            <span>
              {tr("Registro")}: {formatNumber(data?.recorded ?? 0, undefined, 0)} ·{" "}
              {tr("nel periodo")}: {formatNumber(totals?.records ?? 0, undefined, 0)}
            </span>
            <span className="tnum">
              {tr("Dal {first} al {last}", {
                first: data?.first_day ?? "—",
                last: data?.last_day ?? "—",
              })}
            </span>
            <span>{tr("I filtri vanno al motore: la pagina non filtra da sola.")}</span>
          </div>
        }
      />
    </div>
  );
}

/** Pagina live: i dati arrivano dal motore via API o comando Tauri. */
export function Chronology({ privacy }: ScreenProps) {
  const asOf = todayIso();
  const [data, setData] = useState<ChronologyDto | null>(null);
  const [filters, setFilters] = useState<ChronologyFilters>(CHRONOLOGY_DEFAULT_FILTERS);
  const [busy, setBusy] = useState(true);
  const [ready, setReady] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [attempt, setAttempt] = useState(0);
  void privacy;

  useEffect(() => {
    let cancelled = false;
    setBusy(true);
    const request: ChronologyRequest = {
      as_of: asOf,
      days: filters.days,
      entity: filters.entity,
      op: filters.op,
      search: filters.search,
    };
    runChronology(request)
      .then((report) => {
        if (cancelled) return;
        setData(report);
        setError(null);
        setReady(true);
      })
      .catch((cause: unknown) => {
        if (cancelled) return;
        setError(cause instanceof Error ? cause.message : tr("Operazione non riuscita."));
        setReady(false);
      })
      .finally(() => {
        if (!cancelled) setBusy(false);
      });
    return () => {
      cancelled = true;
    };
  }, [attempt, filters, asOf]);

  return (
    <ChronologyView
      data={data}
      filters={filters}
      busy={busy}
      ready={ready}
      error={error}
      asOf={asOf}
      onRetry={() => setAttempt((value) => value + 1)}
      onFilters={setFilters}
    />
  );
}

/** Anteprima su fixture (storie Ladle, test SSR, matrice visiva). */
export function ChronologyPreview({
  data,
  filters = CHRONOLOGY_DEFAULT_FILTERS,
  privacy = false,
}: {
  data: ChronologyDto;
  filters?: ChronologyFilters;
  privacy?: boolean;
}) {
  void privacy;
  return <ChronologyView data={data} filters={filters} ready asOf={data.as_of} />;
}

export { CRONOLOGIA_PIENA, CRONOLOGIA_VUOTA };
