import { useEffect, useMemo, useState } from "react";
import type { FormEvent } from "react";
import type { ScreenProps } from "../App";
import type { CounterpartiesOverviewDto, CounterpartyRowDto } from "../bindings.specta";
import { Card, Stat } from "../components/Card";
import { Registro } from "../components/EditorialTemplates";
import { Icon } from "../components/Icons";
import { InvoiceTable } from "../components/InvoiceTable";
import { Money } from "../components/Money";
import { createCustomer, runCounterpartiesOverview } from "../lib/backend";
import { formatDate } from "../lib/format";
import { it, tr } from "../lib/i18n";
import { COUNTERPARTIES_GOLDEN_A, COUNTERPARTIES_VUOTO } from "./CounterpartiesFixtures";

function todayIso(): string {
  const now = new Date();
  const month = String(now.getMonth() + 1).padStart(2, "0");
  const day = String(now.getDate()).padStart(2, "0");
  return `${now.getFullYear()}-${month}-${day}`;
}

type Tab = "customers" | "suppliers";

function shareText(share: string | null): string {
  if (share === null) return "—";
  return `${share.replace(".", ",")} %`;
}

/**
 * Registro delle controparti (ATT-3, v1 minimo, template T2 `Registro`).
 *
 * Motore: `counterparties_overview` in Rust, sezione 15.3 di `docs/DOMAIN.md`.
 * In v1 il registro copre solo i clienti sul dominio attuale (anagrafica
 * nome-solo, storico = documenti con pagamenti collegati): i fornitori sono
 * una scheda vuota con `missing`; rinomina, unione e cancellazione restano
 * fuori ambito (decisioni E2/E3/E6, da confermare; solo Riccardo).
 *
 * Nessun calcolo finanziario in TypeScript: i totali, le finestre, le quote
 * e le righe arrivano dal motore. I filtri sono solo presentazione. La
 * selezione conta le righe: le somme restano del motore (nessuna somma
 * client-side, regola della casa §2.4).
 */
export function CounterpartiesView({
  data,
  privacy,
  busy = false,
  ready = true,
  error = null,
  asOf,
  onRetry,
  onRefresh,
}: {
  data: CounterpartiesOverviewDto | null;
  privacy: boolean;
  busy?: boolean;
  ready?: boolean;
  error?: string | null;
  asOf: string;
  onRetry?: () => void;
  onRefresh?: () => void;
}) {
  const [tab, setTab] = useState<Tab>("customers");
  const [query, setQuery] = useState("");
  const [openOnly, setOpenOnly] = useState(false);
  const [overdueOnly, setOverdueOnly] = useState(false);
  const [activityOnly, setActivityOnly] = useState(false);
  const [noDocuments, setNoDocuments] = useState(false);
  const [selected, setSelected] = useState<ReadonlySet<string>>(new Set());
  const [expanded, setExpanded] = useState<ReadonlySet<string>>(new Set());

  const [newName, setNewName] = useState("");
  const [formError, setFormError] = useState<string | null>(null);
  const [formBusy, setFormBusy] = useState(false);
  const [formDone, setFormDone] = useState(false);

  const rows = data?.rows ?? [];
  const filtered = useMemo(() => {
    const needle = query.trim().toLowerCase();
    return rows.filter((row) => {
      if (openOnly && row.count_open === 0) return false;
      if (overdueOnly && row.count_overdue === 0) return false;
      if (activityOnly && !row.activity) return false;
      if (noDocuments && row.count > 0) return false;
      if (needle !== "" && !row.name.toLowerCase().includes(needle)) return false;
      return true;
    });
  }, [rows, openOnly, overdueOnly, activityOnly, noDocuments, query]);

  const filtersActive =
    query.trim() !== "" || openOnly || overdueOnly || activityOnly || noDocuments;
  const clearFilters = () => {
    setQuery("");
    setOpenOnly(false);
    setOverdueOnly(false);
    setActivityOnly(false);
    setNoDocuments(false);
  };

  const toggleSelect = (id: string) => {
    setSelected((prev) => {
      const next = new Set(prev);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });
  };

  const toggleExpand = (id: string) => {
    setExpanded((prev) => {
      const next = new Set(prev);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });
  };

  async function submit(event: FormEvent) {
    event.preventDefault();
    const name = newName.trim();
    if (name === "") {
      setFormError(it.counterparties.createEmpty);
      return;
    }
    setFormBusy(true);
    setFormError(null);
    setFormDone(false);
    try {
      await createCustomer({ name });
      setNewName("");
      setFormDone(true);
      onRefresh?.();
    } catch (cause) {
      setFormError(
        cause instanceof Error ? cause.message : tr("Operazione non riuscita."),
      );
    } finally {
      setFormBusy(false);
    }
  }

  const totals = data?.totals;
  const activityTotals = data?.activity_totals;
  const month = data?.month;
  const empty = data?.empty ?? true;

  return (
    <div
      data-counterparties-ready={ready ? "1" : undefined}
      data-counterparties-busy={busy ? "1" : undefined}
      data-counterparties-as-of={asOf}
      data-counterparties-empty={empty ? "1" : "0"}
      data-counterparties-total-issued-minor={totals ? String(totals.issued.minor) : ""}
      data-counterparties-total-paid-minor={totals ? String(totals.paid.minor) : ""}
      data-counterparties-total-outstanding-minor={totals ? String(totals.outstanding.minor) : ""}
      data-counterparties-total-overdue-minor={totals ? String(totals.overdue.minor) : ""}
      data-counterparties-total-due30-minor={totals ? String(totals.due_30.minor) : ""}
      data-counterparties-total-beyond-minor={totals ? String(totals.beyond_30.minor) : ""}
      data-counterparties-selected-count={String(selected.size)}
    >
      <Registro
        embedded
        title={it.counterparties.title}
        question={it.counterparties.question}
        period={formatDate(asOf)}
        filters={
          <div className="flex flex-wrap items-center gap-2" data-counterparties-tab={tab}>
            <div className="flex gap-1.5" role="group" aria-label={it.counterparties.title}>
              {(["customers", "suppliers"] as const).map((value) => (
                <button
                  key={value}
                  type="button"
                  className={`chip ${tab === value ? "chip-active" : ""}`}
                  onClick={() => setTab(value)}
                  aria-pressed={tab === value}
                >
                  {value === "customers"
                    ? it.counterparties.tabCustomers
                    : it.counterparties.tabSuppliers}
                </button>
              ))}
            </div>
            {tab === "customers" && (
              <>
                <input
                  className="field h-8 min-w-[180px] flex-1 text-[12px]"
                  placeholder={it.counterparties.filterSearchPlaceholder}
                  value={query}
                  onChange={(event) => setQuery(event.target.value)}
                  data-counterparties-filter-query={query}
                  aria-label={it.counterparties.filterSearch}
                />
                <label className="flex items-center gap-1.5 text-[12px] text-muted">
                  <input
                    type="checkbox"
                    checked={openOnly}
                    onChange={(event) => setOpenOnly(event.target.checked)}
                    data-counterparties-filter-open={openOnly ? "1" : "0"}
                  />
                  {it.counterparties.filterOpenOnly}
                </label>
                <label className="flex items-center gap-1.5 text-[12px] text-muted">
                  <input
                    type="checkbox"
                    checked={overdueOnly}
                    onChange={(event) => setOverdueOnly(event.target.checked)}
                    data-counterparties-filter-overdue={overdueOnly ? "1" : "0"}
                  />
                  {it.counterparties.filterOverdueOnly}
                </label>
                <label className="flex items-center gap-1.5 text-[12px] text-muted">
                  <input
                    type="checkbox"
                    checked={activityOnly}
                    onChange={(event) => setActivityOnly(event.target.checked)}
                    data-counterparties-filter-activity={activityOnly ? "1" : "0"}
                  />
                  {it.counterparties.filterActivityOnly}
                </label>
                <label className="flex items-center gap-1.5 text-[12px] text-muted">
                  <input
                    type="checkbox"
                    checked={noDocuments}
                    onChange={(event) => setNoDocuments(event.target.checked)}
                    data-counterparties-filter-nodocs={noDocuments ? "1" : "0"}
                  />
                  {it.counterparties.filterNoDocuments}
                </label>
                {filtersActive && (
                  <button type="button" className="btn btn-ghost h-8 text-[12px]" onClick={clearFilters}>
                    {it.counterparties.clearFilters}
                  </button>
                )}
              </>
            )}
          </div>
        }
        grid={
          <div>
            {error && (
              <p className="mb-3 text-[12px] text-neg" role="alert" data-counterparties-error={error}>
                {tr("Registro delle controparti non disponibile: {message}", { message: error })}{" "}
                {onRetry && (
                  <button type="button" className="btn btn-ghost h-7 px-2 text-[11px]" onClick={onRetry} data-counterparties-retry="1">
                    {it.counterparties.retry}
                  </button>
                )}
              </p>
            )}
            {busy && !data && (
              <p className="py-8 text-center text-[13px] text-muted" data-counterparties-loading="1">
                {it.counterparties.loading}
              </p>
            )}
            {tab === "customers" && data && (
              <>
                <div className="mb-4 grid grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-6">
                  <Stat
                    label={it.counterparties.issued}
                    value={<Money value={totals?.issued ?? { minor: 0, currency: "EUR", text: "" }} privacy={privacy} />}
                  />
                  <Stat
                    label={it.counterparties.paid}
                    value={<Money value={totals?.paid ?? { minor: 0, currency: "EUR", text: "" }} privacy={privacy} />}
                    tone="pos"
                  />
                  <Stat
                    label={it.counterparties.outstanding}
                    value={<Money value={totals?.outstanding ?? { minor: 0, currency: "EUR", text: "" }} privacy={privacy} />}
                  />
                  <Stat
                    label={it.counterparties.overdue}
                    value={<Money value={totals?.overdue ?? { minor: 0, currency: "EUR", text: "" }} privacy={privacy} />}
                    tone={totals && totals.overdue.minor > 0 ? "neg" : undefined}
                    note={tr("{n} scadute", { n: totals?.count_overdue ?? 0 })}
                  />
                  <Stat
                    label={it.counterparties.due30}
                    value={<Money value={totals?.due_30 ?? { minor: 0, currency: "EUR", text: "" }} privacy={privacy} />}
                  />
                  <Stat
                    label={it.counterparties.beyond30}
                    value={<Money value={totals?.beyond_30 ?? { minor: 0, currency: "EUR", text: "" }} privacy={privacy} />}
                  />
                </div>
                {activityTotals && (
                  <p
                    className="mb-4 text-[12px] text-muted"
                    data-counterparties-activity-issued-minor={String(activityTotals.issued.minor)}
                    data-counterparties-activity-outstanding-minor={String(activityTotals.outstanding.minor)}
                  >
                    {it.counterparties.activityIssued} {activityTotals.issued.text} ·{" "}
                    {it.counterparties.activityOutstanding} {activityTotals.outstanding.text}
                  </p>
                )}
                {rows.length === 0 ? (
                  <p className="py-8 text-center text-[13px] text-muted" data-counterparties-empty-note="1">
                    {it.counterparties.noCounterpartiesAtAll}
                  </p>
                ) : filtered.length === 0 ? (
                  <p className="py-8 text-center text-[13px] text-muted" data-counterparties-empty-note="1">
                    {it.counterparties.noCounterparties}
                  </p>
                ) : (
                  <div className="scroll-contained overflow-x-clip">
                    <div
                      className="min-w-0 overflow-x-auto"
                      role="region"
                      aria-label={it.counterparties.title}
                      tabIndex={0}
                    >
                      <table className="w-full border-collapse text-[12px]">
                        <caption className="sr-only">{it.counterparties.title}</caption>
                        <thead>
                          <tr className="text-left text-[10px] uppercase tracking-wide text-muted">
                            <th scope="col" className="py-2 pr-3 font-560">
                              <span className="sr-only">{it.counterparties.history}</span>
                            </th>
                            <th scope="col" className="py-2 pr-3 font-560">
                              <span className="sr-only">{it.counterparties.history}</span>
                            </th>
                            <th scope="col" className="py-2 pr-3 font-560">
                              {it.counterparties.name}
                            </th>
                            <th scope="col" className="py-2 pr-3 text-right font-560">
                              {it.counterparties.documents}
                            </th>
                            <th scope="col" className="py-2 pr-3 text-right font-560">
                              {it.counterparties.issued}
                            </th>
                            <th scope="col" className="py-2 pr-3 text-right font-560">
                              {it.counterparties.outstanding}
                            </th>
                            <th scope="col" className="py-2 pr-3 text-right font-560">
                              {it.counterparties.overdue}
                            </th>
                            <th scope="col" className="py-2 pr-3 text-right font-560">
                              {it.counterparties.due30}
                            </th>
                            <th scope="col" className="py-2 pr-3 text-right font-560">
                              {it.counterparties.beyond30}
                            </th>
                            <th scope="col" className="py-2 text-right font-560">
                              {it.counterparties.share}
                            </th>
                          </tr>
                        </thead>
                        <tbody>
                          {filtered.map((row: CounterpartyRowDto) => {
                            const isExpanded = expanded.has(row.id);
                            return [
                              <tr
                                key={row.id}
                                data-counterparties-row={row.name}
                                data-counterparties-row-name={row.name}
                                data-counterparties-row-count={String(row.count)}
                                data-counterparties-row-issued-minor={String(row.issued.minor)}
                                data-counterparties-row-paid-minor={String(row.paid.minor)}
                                data-counterparties-row-outstanding-minor={String(row.outstanding.minor)}
                                data-counterparties-row-overdue-minor={String(row.overdue.minor)}
                                data-counterparties-row-due30-minor={String(row.due_30.minor)}
                                data-counterparties-row-beyond-minor={String(row.beyond_30.minor)}
                                data-counterparties-row-share={row.share_outstanding ?? ""}
                                data-counterparties-row-last-issued={row.last_issued ?? ""}
                                data-counterparties-row-max-overdue={String(row.max_days_overdue)}
                                data-counterparties-row-activity={row.activity ? "1" : "0"}
                                data-counterparties-row-expanded={isExpanded ? "1" : "0"}
                              >
                                <td className="py-2.5 pr-3">
                                  <input
                                    type="checkbox"
                                    checked={selected.has(row.id)}
                                    onChange={() => toggleSelect(row.id)}
                                    aria-label={row.name}
                                  />
                                </td>
                                <td className="py-2.5 pr-3">
                                  <button
                                    type="button"
                                    className="btn btn-ghost h-7 px-2 text-[11px]"
                                    onClick={() => toggleExpand(row.id)}
                                    aria-expanded={isExpanded}
                                    data-counterparties-row-toggle={row.id}
                                  >
                                    {isExpanded
                                      ? it.counterparties.hideHistory
                                      : it.counterparties.showHistory}
                                  </button>
                                </td>
                                <td className="py-2.5 pr-3">
                                  <span className="font-560">{row.name}</span>
                                  <span className="block text-[11px] text-muted">
                                    {it.counterparties.lastIssued}{" "}
                                    {row.last_issued ? formatDate(row.last_issued) : "—"} ·{" "}
                                    {it.counterparties.maxDaysOverdue}{" "}
                                    {row.max_days_overdue > 0 ? `${row.max_days_overdue} gg` : "0"} ·{" "}
                                    {row.activity
                                      ? it.counterparties.activityYes
                                      : it.counterparties.activityPersonal}
                                  </span>
                                </td>
                                <td className="py-2.5 pr-3 text-right tabular-nums">{row.count}</td>
                                <td className="py-2.5 pr-3 text-right tabular-nums">
                                  <Money value={row.issued} privacy={privacy} />
                                </td>
                                <td className="py-2.5 pr-3 text-right tabular-nums">
                                  <Money value={row.outstanding} privacy={privacy} />
                                </td>
                                <td className="py-2.5 pr-3 text-right tabular-nums">
                                  <Money value={row.overdue} privacy={privacy} />
                                </td>
                                <td className="py-2.5 pr-3 text-right tabular-nums">
                                  <Money value={row.due_30} privacy={privacy} />
                                </td>
                                <td className="py-2.5 pr-3 text-right tabular-nums">
                                  <Money value={row.beyond_30} privacy={privacy} />
                                </td>
                                <td className="py-2.5 text-right tabular-nums">
                                  {shareText(row.share_outstanding)}
                                </td>
                              </tr>,
                              isExpanded && (
                                <tr key={`${row.id}-history`}>
                                  <td colSpan={10} className="pb-4 pl-8 pr-3">
                                    <p className="mb-2 text-[12px] font-560">
                                      {it.counterparties.history} — {row.name}
                                    </p>
                                    <InvoiceTable
                                      invoices={row.history}
                                      privacy={privacy}
                                      showAmounts
                                      showActivity
                                      rowAttributes={(line) => ({
                                        "data-counterparties-history-line": line.number,
                                        "data-counterparties-history-line-number": line.number,
                                        "data-counterparties-history-line-minor": String(line.amount.minor),
                                        "data-counterparties-history-line-residual-minor": String(
                                          line.residual?.minor ?? line.amount.minor,
                                        ),
                                        "data-counterparties-history-line-status": line.status,
                                      })}
                                    />
                                  </td>
                                </tr>
                              ),
                            ];
                          })}
                        </tbody>
                      </table>
                    </div>
                  </div>
                )}
                {month && (
                  <section className="mt-6" aria-label={it.counterparties.month}>
                    <h2 className="mb-2 text-[13px] font-560">{it.counterparties.month}</h2>
                    <div className="grid grid-cols-2 gap-3 sm:grid-cols-3">
                      <Stat
                        label={it.counterparties.monthIssued}
                        value={<Money value={month.issued} privacy={privacy} />}
                      />
                      <Stat
                        label={it.counterparties.monthCollected}
                        value={<Money value={month.collected} privacy={privacy} />}
                      />
                      <p className="text-[11px] leading-relaxed text-muted" data-counterparties-month-note="1">
                        {it.counterparties.monthNote}
                      </p>
                    </div>
                    <div
                      data-counterparties-month-issued-minor={String(month.issued.minor)}
                      data-counterparties-month-collected-minor={String(month.collected.minor)}
                    />
                  </section>
                )}
              </>
            )}
            {tab === "suppliers" && (
              <p className="py-8 text-center text-[13px] text-muted" data-counterparties-missing="suppliers">
                {it.counterparties.missing}: {it.counterparties.suppliersNote}
              </p>
            )}
            <section className="mt-6" aria-label={it.counterparties.rule}>
              <h2 className="mb-2 text-[13px] font-560">{it.counterparties.rule}</h2>
              <p className="text-[12px] leading-relaxed text-muted" data-counterparties-rule="1">
                {tr(
                  "Emesso, incassato e residuo sono calcolati dal motore in euro; lo scaduto è il residuo con scadenza prima della data di riferimento, l'in scadenza 30 giorni include la data di riferimento. La quota è il residuo della controparte sul residuo totale dei clienti.",
                )}
              </p>
              <p className="mt-2 text-[12px] leading-relaxed text-muted" data-counterparties-reconciliation="1">
                {it.counterparties.reconciliationNote}
              </p>
              {data && data.missing.length > 0 && (
                <ul className="mt-2 list-disc pl-5 text-[12px] leading-relaxed text-muted">
                  {data.missing.map((line) => (
                    <li key={line} data-counterparties-missing-line={line}>
                      {line}
                    </li>
                  ))}
                </ul>
              )}
              <p className="mt-2 flex items-start gap-2 text-[12px] leading-relaxed text-ink-2" data-counterparties-banner="1">
                <Icon name="alert" size={14} />
                <span>{it.counterparties.banner}</span>
              </p>
            </section>
          </div>
        }
        status={
          <div className="flex flex-wrap items-baseline gap-x-4 gap-y-1">
            <span data-counterparties-selected={selected.size}>
              {selected.size === 0
                ? it.counterparties.selectedNone
                : tr("{n} controparti selezionate", { n: selected.size })}
            </span>
            {totals && (
              <span className="text-muted">
                {it.counterparties.totals}: {it.counterparties.issued} {totals.issued.text} ·{" "}
                {it.counterparties.paid} {totals.paid.text} · {it.counterparties.outstanding}{" "}
                {totals.outstanding.text}
              </span>
            )}
          </div>
        }
      />
      <Card className="mt-4" title={it.counterparties.newCustomer} hint={it.counterparties.newCustomerHint}>
        <form onSubmit={submit} className="flex flex-wrap items-center gap-3">
          <label className="flex min-w-[220px] flex-1 flex-col gap-1 text-[12px] text-muted">
            {it.counterparties.name}
            <input
              className="field"
              value={newName}
              onChange={(event) => setNewName(event.target.value)}
              data-counterparties-new-name={newName}
              aria-label={it.counterparties.name}
            />
          </label>
          <button type="submit" className="btn btn-primary h-9" disabled={formBusy}>
            {it.counterparties.create}
          </button>
          {formDone && (
            <p className="text-[12px] text-pos" role="status" data-counterparties-created="1">
              {it.counterparties.created}
            </p>
          )}
          {formError && (
            <p className="text-[12px] text-neg" role="alert" data-counterparties-form-error={formError}>
              {formError}
            </p>
          )}
        </form>
      </Card>
    </div>
  );
}

/** Pagina live: l'overview arriva dal motore via API/Tauri, `as_of` è il giorno corrente. */
export function Counterparties({ privacy }: ScreenProps) {
  const asOf = todayIso();
  const [data, setData] = useState<CounterpartiesOverviewDto | null>(null);
  const [busy, setBusy] = useState(true);
  const [ready, setReady] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [attempt, setAttempt] = useState(0);

  useEffect(() => {
    let cancelled = false;
    setBusy(true);
    runCounterpartiesOverview({ as_of: asOf })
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
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [attempt]);

  return (
    <CounterpartiesView
      data={data}
      privacy={privacy}
      busy={busy}
      ready={ready}
      error={error}
      asOf={asOf}
      onRetry={() => setAttempt((value) => value + 1)}
      onRefresh={() => setAttempt((value) => value + 1)}
    />
  );
}

/** Anteprima su fixture verificata (storie Ladle, test e2e): nessun caricamento. */
export function CounterpartiesPreview({
  data,
  privacy = false,
}: {
  data: CounterpartiesOverviewDto;
  privacy?: boolean;
}) {
  return <CounterpartiesView data={data} privacy={privacy} ready asOf={data.as_of} />;
}

export { COUNTERPARTIES_GOLDEN_A, COUNTERPARTIES_VUOTO };
