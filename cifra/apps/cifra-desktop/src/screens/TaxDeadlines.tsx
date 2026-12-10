import { useEffect, useState } from "react";
import type { ScreenProps } from "../App";
import type { TaxDeadlineRowDto, TaxDeadlinesDto } from "../bindings.specta";
import { Icon } from "../components/Icons";
import { Tavola } from "../components/EditorialTemplates";
import { runTaxDeadlines } from "../lib/backend";
import { formatDate, formatNumber } from "../lib/format";
import { tr } from "../lib/i18n";
import { SCADENZE_FISCALI } from "./TaxDeadlinesFixtures";

function todayIso(): string {
  const now = new Date();
  const month = String(now.getMonth() + 1).padStart(2, "0");
  const day = String(now.getDate()).padStart(2, "0");
  return `${now.getFullYear()}-${month}-${day}`;
}

function when(row: TaxDeadlineRowDto): string {
  if (row.state === "today") return tr("oggi");
  if (row.state === "future") return tr("tra {n} giorni", { n: formatNumber(row.days, undefined, 0) });
  return tr("passata da {n} giorni", { n: formatNumber(Math.abs(row.days), undefined, 0) });
}

/**
 * Scadenze fiscali (FIS-6, template T1 `Tavola`).
 *
 * Il calendario arriva dal motore (`cifra-plan::tax_calendar`): date, cosa
 * scade e la fonte ufficiale. La pagina conta i giorni, non gli importi.
 */
export function TaxDeadlinesView({
  data,
  busy = false,
  ready = true,
  error = null,
  asOf,
  onRetry,
  embedded = true,
}: {
  data: TaxDeadlinesDto | null;
  busy?: boolean;
  ready?: boolean;
  error?: string | null;
  asOf: string;
  onRetry?: () => void;
  embedded?: boolean;
}) {
  const rows = data?.rows ?? [];
  return (
    <div
      data-tax-deadlines-ready={ready ? "1" : "0"}
      data-tax-deadlines-busy={busy ? "1" : "0"}
      data-tax-deadlines-rows={String(rows.length)}
      data-tax-deadlines-future={String(data?.future ?? 0)}
      data-tax-deadlines-past={String(data?.past ?? 0)}
      data-tax-deadlines-next={data?.next_id ?? ""}
    >
      <Tavola
        embedded={embedded}
        title={tr("Scadenze fiscali")}
        question={tr("Quando devo pagare o presentare?")}
        period={formatDate(asOf)}
        margin={
          <div className="grid gap-3 text-[12px] text-ink-2">
            <div className="grid gap-1">
              <span className="text-[10px] uppercase tracking-wide text-muted">
                {tr("Prossima scadenza")}
              </span>
              {data?.next_title ? (
                <>
                  <span className="font-560" data-tax-deadlines-next-title={data.next_title}>
                    {data.next_title}
                  </span>
                  <span className="tnum text-muted">
                    {data.next_date} · {when({
                      id: "",
                      date: data.next_date ?? "",
                      weekday: "",
                      title: "",
                      detail: "",
                      source: "",
                      source_url: "",
                      days: data.days_to_next ?? 0,
                      state: "future",
                    })}
                  </span>
                </>
              ) : (
                <span className="text-muted" data-tax-deadlines-no-next="1">
                  {tr("Nessuna scadenza futura in questo calendario: tutte le date sono passate.")}
                </span>
              )}
            </div>
            <p className="text-[12px] leading-relaxed text-muted" data-tax-deadlines-rule="1">
              {data?.rule ?? ""}
            </p>
            {data && data.missing.length > 0 && (
              <ul className="list-disc pl-5 text-[12px] leading-relaxed text-muted">
                {data.missing.map((line) => (
                  <li key={line} data-tax-deadlines-missing-line={line}>
                    {line}
                  </li>
                ))}
              </ul>
            )}
            <p className="flex items-start gap-2 text-[12px] leading-relaxed" data-tax-deadlines-banner="1">
              <Icon name="alert" size={14} />
              <span>{tr("Cifra non versa nulla e non calcola l'importo: dice quando e cosa.")}</span>
            </p>
          </div>
        }
      >
        {error && (
          <p className="mb-4 text-[12px] text-neg" role="alert" data-tax-deadlines-error={error}>
            {tr("Calendario non disponibile: {message}", { message: error })}{" "}
            {onRetry && (
              <button
                type="button"
                className="btn btn-ghost h-7 px-2 text-[11px]"
                onClick={onRetry}
                data-tax-deadlines-retry="1"
              >
                {tr("Riprova")}
              </button>
            )}
          </p>
        )}
        {busy && !data && (
          <p className="py-8 text-center text-[13px] text-muted" data-tax-deadlines-loading="1">
            {tr("Lettura del calendario…")}
          </p>
        )}
        <div className="overflow-auto" role="region" aria-label={tr("Calendario 2026")} tabIndex={0}>
          <table className="w-full border-collapse text-[12px]">
            <caption className="sr-only">{tr("Calendario 2026")}</caption>
            <thead>
              <tr className="text-left text-[10px] uppercase tracking-wide text-muted">
                <th scope="col" className="py-2 pr-3 font-560">
                  {tr("Quando")}
                </th>
                <th scope="col" className="py-2 pr-3 font-560">
                  {tr("Cosa")}
                </th>
                <th scope="col" className="py-2 pr-3 font-560">
                  {tr("Giorni")}
                </th>
                <th scope="col" className="py-2 pl-3 font-560">
                  {tr("Fonte")}
                </th>
              </tr>
            </thead>
            <tbody>
              {rows.map((row) => (
                <tr
                  key={row.id}
                  data-tax-deadline={row.id}
                  data-tax-deadline-state={row.state}
                  data-tax-deadline-days={row.days}
                  className={row.state === "past" ? "text-muted" : undefined}
                >
                  <th scope="row" className="py-2 pr-3 text-left align-top font-normal">
                    <span className="tnum block">{row.date}</span>
                    <span className="text-[11px] text-muted">{row.weekday}</span>
                  </th>
                  <td className="py-2 pr-3 align-top">
                    <span className="block font-560">{row.title}</span>
                    <span className="block text-[11px] text-muted">{row.detail}</span>
                  </td>
                  <td className="tnum py-2 pr-3 align-top" data-tax-deadline-when={row.id}>
                    {when(row)}
                  </td>
                  <td className="py-2 pl-3 align-top text-[11px] text-muted">
                    <span className="block" data-tax-deadline-source={row.source}>
                      {row.source}
                    </span>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </Tavola>
    </div>
  );
}

/** Pagina live: legge il calendario dal motore. */
export function TaxDeadlines({ privacy }: ScreenProps) {
  const asOf = todayIso();
  const [data, setData] = useState<TaxDeadlinesDto | null>(null);
  const [busy, setBusy] = useState(false);
  const [ready, setReady] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [attempt, setAttempt] = useState(0);
  void privacy;

  useEffect(() => {
    let cancelled = false;
    setBusy(true);
    runTaxDeadlines({ as_of: asOf })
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
  }, [asOf, attempt]);

  return (
    <TaxDeadlinesView
      data={data}
      busy={busy}
      ready={ready}
      error={error}
      asOf={asOf}
      onRetry={() => setAttempt((value) => value + 1)}
    />
  );
}

/** Anteprima su fixture (storie Ladle, test SSR, matrice visiva). */
export function TaxDeadlinesPreview({
  data,
  privacy = false,
}: {
  data: TaxDeadlinesDto;
  privacy?: boolean;
}) {
  void privacy;
  return <TaxDeadlinesView data={data} asOf="10/12/2026" embedded={false} />;
}

export { SCADENZE_FISCALI };
