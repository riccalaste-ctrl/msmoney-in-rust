import { useEffect, useState } from "react";

import type { ScreenProps } from "../App";
import type { FlowEntriesDto, FlowsDto, SankeyNodeDto } from "../bindings.specta";
import { Tavola } from "../components/EditorialTemplates";
import { Money } from "../components/Money";
import { SankeyChart } from "../components/SankeyChart";
import { flowEntries, flows as loadFlows } from "../lib/backend";
import { formatDate, formatMonthYear, formatNumber } from "../lib/format";
import { it } from "../lib/i18n";

/** Testo dell'errore, senza inventare messaggi che il motore non ha dato. */
function errorText(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

/**
 * FLU-1 — Flussi del periodo, template T1.
 *
 * Sankey, confronto col periodo precedente e dettaglio dei movimenti vengono
 * tutti dal motore (`flows`, `flows/entries`); qui non si somma e non si
 * converte nulla.
 */
export function Flows({ period, privacy, onOpenLedger }: ScreenProps) {
  const [data, setData] = useState<FlowsDto | null>(null);
  const [drill, setDrill] = useState<FlowEntriesDto | null>(null);
  const [selected, setSelected] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [ready, setReady] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    setBusy(true);
    void loadFlows({ start: period.start, end: period.end })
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
  }, [period.start, period.end]);

  const openNode = async (node: SankeyNodeDto) => {
    setBusy(true);
    setError(null);
    try {
      const next = await flowEntries({
        start: period.start,
        end: period.end,
        node_id: node.id,
      });
      setDrill(next);
      setSelected(node.id);
    } catch (cause) {
      setError(errorText(cause));
      setDrill(null);
      setSelected(null);
    } finally {
      setBusy(false);
    }
  };

  const closeDrill = () => {
    setDrill(null);
    setSelected(null);
  };

  const comparison = data?.comparison ?? [];

  return (
    <Tavola
      embedded
      title={it.flows.title}
      question={it.flows.question}
      period={`${formatMonthYear(period.start)} · ${formatNumber(data?.sankey.nodes.length ?? 0)} ${it.flows.nodes}`}
    >
      {/* La pagina sta nella finestra come il registro: il contenuto scorre
          dentro la regione, non fa scorrere la finestra intera. */}
      <div
        data-flows-ready={ready ? "1" : "0"}
        data-flows-start={period.start}
        data-flows-end={period.end}
        className="grid max-h-[calc(100vh-290px)] content-start gap-4 overflow-auto md:grid-cols-[minmax(0,1.9fr)_minmax(0,1fr)] md:items-start"
        role="region"
        aria-label={it.flows.title}
        tabIndex={0}
      >
        <section aria-label={it.flows.title} className="grid gap-4">
          {data ? (
            <SankeyChart
              data={data.sankey}
              privacy={privacy}
              onOpenLedger={onOpenLedger}
              onOpenNode={(node) => void openNode(node)}
              openLabel={it.flows.drillOpen}
            />
          ) : (
            !busy && <p className="py-10 text-center text-[13px] text-muted">{it.flows.empty}</p>
          )}
        </section>

        {error && (
          <p role="alert" className="text-[12px] text-neg">
            {error}
          </p>
        )}

        {drill && (
          <section
            aria-label={it.flows.drill}
            data-flow-drill={drill.node_id}
            className="grid gap-2"
          >
            <div className="flex flex-wrap items-end justify-between gap-2">
              <div>
                <h2 className="text-[14px] font-560">
                  {it.flows.drill}: «{drill.label}»
                </h2>
                <p className="text-[11px] text-muted">{it.flows.drillHint}</p>
              </div>
              <div className="flex items-center gap-2">
                <span className="tnum text-[13px]" data-flow-total={drill.node_id}>
                  <Money value={drill.total} privacy={privacy} />
                </span>
                <button type="button" className="btn h-8 text-[11px]" onClick={closeDrill}>
                  {it.flows.drillClose}
                </button>
              </div>
            </div>
            <div className="rounded-[9px] border border-line">
              <table className="grid w-full" aria-label={it.flows.drill}>
                <thead>
                  <tr>
                    <th>{it.flows.date}</th>
                    <th>{it.flows.description}</th>
                    <th>{it.flows.payee}</th>
                    <th>{it.flows.account}</th>
                    <th>{it.flows.amount}</th>
                  </tr>
                </thead>
                <tbody>
                  {drill.entries.map((entry) => (
                    <tr key={entry.entry_id} data-flow-entry={entry.entry_id}>
                      <td className="tnum text-[12px] text-muted">{formatDate(entry.booked_on)}</td>
                      <td className="text-[12px] font-560">{entry.description}</td>
                      <td className="text-[12px]">{entry.payee ?? "—"}</td>
                      <td className="text-[12px] text-muted">{entry.account}</td>
                      <td className="tnum text-[12px]">
                        <Money value={entry.amount} privacy={privacy} />
                      </td>
                    </tr>
                  ))}
                  {drill.entries.length === 0 && (
                    <tr>
                      <td colSpan={5} className="text-[12px] text-muted">
                        {it.flows.drillEmpty}
                      </td>
                    </tr>
                  )}
                </tbody>
              </table>
            </div>
          </section>
        )}

        <section aria-label={it.flows.compare} className="grid gap-1">
          <div>
            <h2 className="text-[14px] font-560">{it.flows.compare}</h2>
            {data && (
              <p className="text-[11px] text-muted">
                {it.flows.compareHint
                  .replace("{from}", formatDate(data.previous_start))
                  .replace("{to}", formatDate(data.previous_end))}
              </p>
            )}
          </div>
          <div className="rounded-[9px] border border-line">
            <table className="grid w-full" aria-label={it.flows.compare}>
              <thead>
                <tr>
                  <th>{it.flows.node}</th>
                  <th className="text-right">{it.flows.current}</th>
                  <th className="text-right">{it.flows.previous}</th>
                  <th className="text-right">{it.flows.delta}</th>
                </tr>
              </thead>
              <tbody>
                {comparison.map((row) => (
                  <tr key={row.id} data-flow-compare={row.id}>
                    <td className="text-[12px] font-560">{row.label}</td>
                    <td className="tnum text-right text-[12px]">
                      <Money value={row.current} privacy={privacy} />
                    </td>
                    <td className="tnum text-right text-[12px] text-muted">
                      <Money value={row.previous} privacy={privacy} />
                    </td>
                    <td className="tnum text-right text-[12px]">
                      <Money value={row.delta} privacy={privacy} />
                    </td>
                  </tr>
                ))}
                {ready && comparison.length === 0 && (
                  <tr>
                    <td colSpan={4} className="text-[12px] text-muted">
                      {it.flows.empty}
                    </td>
                  </tr>
                )}
              </tbody>
            </table>
          </div>
        </section>
      </div>
      <footer className="ed-status">
        <span className="text-[11px] text-muted">{it.flows.statusNote}</span>
        {selected && (
          <span className="tnum text-[11px] text-muted">
            {selected === drill?.node_id ? drill.label : ""}
          </span>
        )}
      </footer>
    </Tavola>
  );
}
