import { useEffect, useState } from "react";

import type { ScreenProps } from "../App";
import type { PayeesDto } from "../bindings.specta";
import { Registro } from "../components/EditorialTemplates";
import { Money } from "../components/Money";
import { payeeMerge, payees as loadPayees } from "../lib/backend";
import { formatDate, formatMonthYear, formatNumber } from "../lib/format";
import { it } from "../lib/i18n";

/** Testo dell'errore, senza inventare messaggi che il motore non ha dato. */
function errorText(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

/**
 * CNT-6 — Beneficiari, template T2.
 *
 * Anagrafica, movimenti, speso e incassato vengono da `payees`; i possibili
 * duplicati e l'esito dell'unione da `payees/merge`. Qui si filtra la lista
 * per la lettura, ma nessun totale viene ricalcolato.
 */
export function Payees({ bundle, period, privacy }: ScreenProps) {
  // Come le Regole: si legge tutto l'archivio del motore, non solo il mese.
  const archiveStart = bundle.periods[bundle.periods.length - 1]?.start ?? period.start;
  const [data, setData] = useState<PayeesDto | null>(null);
  const [query, setQuery] = useState("");
  const [busy, setBusy] = useState(false);
  const [ready, setReady] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    setBusy(true);
    void loadPayees({ start: archiveStart, end: period.end })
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
  }, [archiveStart, period.end]);

  const merge = async (keepId: string, mergeId: string) => {
    setBusy(true);
    setError(null);
    setNotice(null);
    try {
      const merged = await payeeMerge({
        keep_id: keepId,
        merge_id: mergeId,
        start: archiveStart,
        end: period.end,
      });
      setData(merged.payees);
      setNotice(it.payees.merged.replace("{n}", formatNumber(merged.moved)));
    } catch (cause) {
      setError(errorText(cause));
    } finally {
      setBusy(false);
    }
  };

  const rows = (data?.rows ?? []).filter((row) =>
    row.name.toLowerCase().includes(query.trim().toLowerCase()),
  );
  const duplicates = data?.duplicates ?? [];

  return (
    <Registro
      embedded
      title={it.payees.title}
      question={it.payees.question}
      period={`${formatMonthYear(period.start)} · ${formatNumber(data?.rows.length ?? 0)} ${it.payees.count}`}
      filters={
        <div className="grid gap-3">
          <div className="flex flex-wrap items-center gap-2">
            <input
              className="field min-w-[240px] flex-1"
              aria-label={it.payees.search}
              placeholder={it.payees.search}
              value={query}
              onChange={(event) => setQuery(event.target.value)}
            />
            <span className="text-[11px] text-muted tnum">
              {formatNumber(rows.length)} / {formatNumber(data?.rows.length ?? 0)}
            </span>
          </div>
          <div className="rounded-[9px] border border-line px-3 py-2" aria-label={it.payees.duplicatesTitle}>
            <div className="text-[12px] font-560">{it.payees.duplicatesTitle}</div>
            {duplicates.length === 0 ? (
              <p className="mt-1 text-[11px] text-muted">{it.payees.duplicatesNone}</p>
            ) : (
              <ul className="mt-2 grid gap-2">
                {duplicates.map((candidate) => (
                  <li
                    key={`${candidate.keep_id}-${candidate.merge_id}`}
                    className="flex flex-wrap items-center gap-2"
                    data-duplicate={candidate.merge_id}
                  >
                    <span className="text-[12px]">
                      «{candidate.keep_name}» · «{candidate.merge_name}»
                    </span>
                    <span className="text-[11px] text-muted">
                      {candidate.reason} · {formatNumber(candidate.entries)} {it.payees.entries}
                    </span>
                    <button
                      type="button"
                      className="btn btn-primary ml-auto h-8 text-[11px]"
                      disabled={busy}
                      onClick={() => void merge(candidate.keep_id, candidate.merge_id)}
                    >
                      {it.payees.mergeKeeping.replace("{name}", candidate.keep_name)}
                    </button>
                    <button
                      type="button"
                      className="btn h-8 text-[11px]"
                      disabled={busy}
                      onClick={() => void merge(candidate.merge_id, candidate.keep_id)}
                    >
                      {it.payees.mergeKeeping.replace("{name}", candidate.merge_name)}
                    </button>
                  </li>
                ))}
              </ul>
            )}
            {notice && (
              <p role="status" className="mt-2 text-[12px] text-pos">
                {notice}
              </p>
            )}
            {error && (
              <p role="alert" className="mt-2 text-[12px] text-neg">
                {error}
              </p>
            )}
          </div>
        </div>
      }
      grid={
        <div
          className="h-full min-h-0 overflow-auto"
          role="region"
          aria-label={it.payees.list}
          tabIndex={0}
          data-payees-ready={ready ? "1" : "0"}
        >
          <table className="grid w-full" aria-label={it.payees.list}>
            <thead>
              <tr>
                <th>{it.payees.name}</th>
                <th>{it.payees.entries}</th>
                <th>{it.payees.spent}</th>
                <th>{it.payees.received}</th>
                <th>{it.payees.lastOn}</th>
              </tr>
            </thead>
            <tbody>
              {rows.map((row) => (
                <tr key={row.id} data-payee-id={row.id} data-entries={row.entries}>
                  <td className="text-[12px] font-560">{row.name}</td>
                  <td className="tnum text-[12px]">{formatNumber(row.entries)}</td>
                  <td className="tnum text-[12px]">
                    <Money value={row.spent} privacy={privacy} />
                  </td>
                  <td className="tnum text-[12px]">
                    <Money value={row.received} privacy={privacy} />
                  </td>
                  <td className="tnum text-[12px] text-muted">
                    {row.last_on ? formatDate(row.last_on) : "—"}
                  </td>
                </tr>
              ))}
              {ready && rows.length === 0 && (
                <tr>
                  <td colSpan={5} className="text-[12px] text-muted">
                    {query.trim() ? it.payees.noMatch : it.payees.empty}
                  </td>
                </tr>
              )}
            </tbody>
          </table>
        </div>
      }
      status={
        <div className="flex flex-wrap items-center justify-between gap-2 text-[11px] text-muted">
          <span>{it.payees.statusNote}</span>
          <span className="tnum">
            {formatNumber(data?.rows.length ?? 0)} {it.payees.count} ·{" "}
            {formatNumber(duplicates.length)} {it.payees.duplicatesCount}
          </span>
        </div>
      }
    />
  );
}
