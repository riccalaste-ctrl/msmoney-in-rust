import { useEffect, useState } from "react";
import type { ScreenProps } from "../App";
import type { SearchDto } from "../bindings.specta";
import { Icon } from "../components/Icons";
import { Registro } from "../components/EditorialTemplates";
import { runArchiveSearch } from "../lib/backend";
import { formatDate, formatMoney, formatNumber } from "../lib/format";
import { tr } from "../lib/i18n";
import { RICERCA_PIENA, RICERCA_VUOTA } from "./SearchFixtures";

function todayIso(): string {
  const now = new Date();
  const month = String(now.getMonth() + 1).padStart(2, "0");
  const day = String(now.getDate()).padStart(2, "0");
  return `${now.getFullYear()}-${month}-${day}`;
}

function amount(hit: { amount_minor: number | null; currency: string | null }): string {
  if (hit.amount_minor === null) return "—";
  const sign = hit.amount_minor > 0 ? "+" : hit.amount_minor < 0 ? "−" : "";
  return `${sign}${formatMoney(Math.abs(hit.amount_minor), hit.currency ?? "EUR")}`;
}

/**
 * Ricerca globale (GLO-8, template T2 `Registro`).
 *
 * Motore: `search_report` in Rust (`docs/DOMAIN.md` §26) raggruppa le righe in
 * cinque gruppi con il totale vero; la pagina scrive il testo e mostra i gruppi.
 * Nessun filtro locale: il testo va al motore.
 */
export function SearchView({
  data,
  text,
  busy = false,
  ready = true,
  error = null,
  asOf,
  onText,
  onRetry,
}: {
  data: SearchDto | null;
  text: string;
  busy?: boolean;
  ready?: boolean;
  error?: string | null;
  asOf: string;
  onText?: (next: string) => void;
  onRetry?: () => void;
}) {
  const groups = data?.groups ?? [];
  return (
    <div
      data-search-ready={ready ? "1" : "0"}
      data-search-busy={busy ? "1" : "0"}
      data-search-text={data?.text ?? text}
      data-search-total={String(data?.total ?? 0)}
      data-search-groups={String(groups.length)}
      data-search-empty={data?.empty ? "1" : "0"}
      data-search-no-results={data?.no_results ? "1" : "0"}
      data-search-truncated={data?.truncated ? "1" : "0"}
    >
      <Registro
        embedded
        title={tr("Ricerca globale")}
        question={tr("Dove sta quella cosa?")}
        period={formatDate(asOf)}
        filters={
          <div className="flex flex-wrap items-center gap-2 text-[12px] text-muted">
            <Icon name="search" size={14} />
            <input
              className="field h-8 min-w-[240px] flex-1 text-[12px]"
              placeholder={tr("Cerca movimenti, beneficiari, titoli, documenti, scadenze")}
              value={text}
              onChange={(event) => onText?.(event.target.value)}
              aria-label={tr("Testo da cercare nell'archivio")}
              data-search-input={text}
            />
            {text.trim() !== "" && (
              <button
                type="button"
                className="btn btn-ghost h-8 text-[12px]"
                onClick={() => onText?.("")}
                data-search-reset="1"
              >
                {tr("Azzera")}
              </button>
            )}
          </div>
        }
        grid={
          <div className="grid gap-6">
            {error && (
              <p className="text-[12px] text-neg" role="alert" data-search-error={error}>
                {tr("Ricerca non disponibile: {message}", { message: error })}{" "}
                {onRetry && (
                  <button
                    type="button"
                    className="btn btn-ghost h-7 px-2 text-[11px]"
                    onClick={onRetry}
                    data-search-retry="1"
                  >
                    {tr("Riprova")}
                  </button>
                )}
              </p>
            )}
            {busy && !data && (
              <p className="py-8 text-center text-[13px] text-muted" data-search-loading="1">
                {tr("Ricerca in corso…")}
              </p>
            )}

            {data?.empty ? (
              <p className="py-6 text-center text-[13px] text-muted" data-search-empty-note="1">
                {tr("Scrivi un testo per cercare nell'archivio: la ricerca guarda cinque gruppi.")}
              </p>
            ) : data?.no_results ? (
              <p className="py-6 text-center text-[13px] text-muted" data-search-no-results-note="1">
                {tr("Nessuna riga contiene «{text}».", { text: data.text })}
              </p>
            ) : (
              <p className="text-[13px] text-ink-2" data-search-summary="1">
                {tr("{n} risultati per «{text}»", {
                  n: formatNumber(data?.total ?? 0, undefined, 0),
                  text: data?.text ?? "",
                })}
              </p>
            )}

            {groups.map((group) => (
              <section
                key={group.kind}
                aria-label={group.label}
                className="grid gap-2"
                data-search-group={group.kind}
                data-search-group-total={group.total}
              >
                <h2 className="text-[14px] font-560">
                  {tr(group.label)}{" "}
                  <span className="tnum text-[12px] text-muted">
                    {formatNumber(group.total, undefined, 0)}
                  </span>
                </h2>
                {group.hits.length === 0 ? (
                  <p className="text-[12px] text-muted" data-search-group-empty={group.kind}>
                    {tr("Nessuna riga in questo gruppo.")}
                  </p>
                ) : (
                  <div className="overflow-auto" role="region" aria-label={group.label} tabIndex={0}>
                    <table className="w-full border-collapse text-[12px]">
                      <caption className="sr-only">{group.label}</caption>
                      <thead>
                        <tr className="text-left text-[10px] uppercase tracking-wide text-muted">
                          <th scope="col" className="py-2 pr-3 font-560">
                            {tr("Riga")}
                          </th>
                          <th scope="col" className="py-2 pr-3 font-560">
                            {tr("Dettaglio")}
                          </th>
                          <th scope="col" className="py-2 pr-3 font-560">
                            {tr("Data")}
                          </th>
                          <th scope="col" className="py-2 pl-3 text-right font-560">
                            {tr("Importo")}
                          </th>
                        </tr>
                      </thead>
                      <tbody>
                        {group.hits.map((hit) => (
                          <tr
                            key={`${group.kind}-${hit.id}`}
                            data-search-hit={hit.id}
                            data-search-hit-kind={group.kind}
                          >
                            <th scope="row" className="py-2 pr-3 text-left font-normal">
                              {hit.title}
                            </th>
                            <td className="py-2 pr-3 text-muted">{hit.subtitle || "—"}</td>
                            <td className="tnum py-2 pr-3">{hit.date ?? "—"}</td>
                            <td className="tnum py-2 pl-3 text-right">{amount(hit)}</td>
                          </tr>
                        ))}
                      </tbody>
                    </table>
                  </div>
                )}
                {group.total > group.hits.length && (
                  <p className="text-[11px] text-muted">
                    {tr(
                      "Mostrate {shown} righe su {total}: restringi il testo per vederle tutte.",
                      {
                        shown: formatNumber(group.hits.length, undefined, 0),
                        total: formatNumber(group.total, undefined, 0),
                      },
                    )}
                  </p>
                )}
              </section>
            ))}

            <section aria-label={tr("Come si legge")} className="grid gap-2 border-t border-line pt-4">
              <h2 className="text-[14px] font-560">{tr("Come si legge")}</h2>
              <p className="text-[12px] leading-relaxed text-muted" data-search-rule="1">
                {data?.rule ?? ""}
              </p>
              {data && data.missing.length > 0 && (
                <ul className="list-disc pl-5 text-[12px] leading-relaxed text-muted">
                  {data.missing.map((line) => (
                    <li key={line} data-search-missing-line={line}>
                      {line}
                    </li>
                  ))}
                </ul>
              )}
              <p className="flex items-start gap-2 text-[12px] leading-relaxed text-ink-2" data-search-banner="1">
                <Icon name="alert" size={14} />
                <span>
                  {tr(
                    "La ricerca legge solo l'archivio locale, non esce dalla macchina e non scrive righe nel registro.",
                  )}
                </span>
              </p>
            </section>
          </div>
        }
        status={
          <div className="flex flex-wrap items-baseline gap-x-4 gap-y-1 text-[11px] text-muted">
            <span>{tr("Massimo {n} righe per gruppo", { n: formatNumber(data?.limit ?? 20, undefined, 0) })}</span>
            <span>{tr("Il testo va al motore: la pagina non filtra da sola.")}</span>
          </div>
        }
      />
    </div>
  );
}

/** Pagina live: il testo va al motore a ogni modifica. */
export function Search({ privacy }: ScreenProps) {
  const asOf = todayIso();
  const [text, setText] = useState("");
  const [data, setData] = useState<SearchDto | null>(null);
  const [busy, setBusy] = useState(false);
  const [ready, setReady] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [attempt, setAttempt] = useState(0);
  void privacy;

  useEffect(() => {
    let cancelled = false;
    setBusy(true);
    runArchiveSearch({ text })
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
  }, [text, attempt]);

  return (
    <SearchView
      data={data}
      text={text}
      busy={busy}
      ready={ready}
      error={error}
      asOf={asOf}
      onText={setText}
      onRetry={() => setAttempt((value) => value + 1)}
    />
  );
}

/** Anteprima su fixture (storie Ladle, test SSR, matrice visiva). */
export function SearchPreview({ data, privacy = false }: { data: SearchDto; privacy?: boolean }) {
  void privacy;
  return <SearchView data={data} text={data.text} ready asOf={data.text === "" ? "10/12/2026" : "10/12/2026"} />;
}

export { RICERCA_PIENA, RICERCA_VUOTA };
