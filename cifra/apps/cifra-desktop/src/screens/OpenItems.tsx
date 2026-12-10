import { useEffect, useMemo, useState } from "react";
import type { ScreenProps } from "../App";
import type { OpenItemRowDto, OpenItemsOverviewDto } from "../bindings.specta";
import { Stat } from "../components/Card";
import { Registro } from "../components/EditorialTemplates";
import { Icon } from "../components/Icons";
import { Money } from "../components/Money";
import { runOpenItemsOverview } from "../lib/backend";
import { formatDate } from "../lib/format";
import { it, tr } from "../lib/i18n";
import { OPEN_ITEMS_GOLDEN_A, OPEN_ITEMS_VUOTO } from "./OpenItemsFixtures";

function todayIso(): string {
  const now = new Date();
  const month = String(now.getMonth() + 1).padStart(2, "0");
  const day = String(now.getDate()).padStart(2, "0");
  return `${now.getFullYear()}-${month}-${day}`;
}

type Tab = "receivable" | "payable";
type Sort = "residual" | "due";

function shareText(share: string | null): string {
  if (share === null) return "—";
  return `${share.replace(".", ",")} %`;
}

function statusText(status: string): string {
  if (status === "overdue") return it.openItems.statusOverdue;
  if (status === "paid") return it.openItems.statusPaid;
  return it.openItems.statusOpen;
}

function daysText(row: OpenItemRowDto): string {
  if (row.overdue) return tr("{n} gg di ritardo", { n: row.days_overdue });
  if (row.days_to_due === 0) return it.openItems.dueToday;
  return tr("fra {n} gg", { n: row.days_to_due });
}

/**
 * Registro delle partite aperte (ATT-4, v1 minimo, template T2 `Registro`).
 *
 * Motore: `open_items_overview` in Rust, sezione 15.4 di `docs/DOMAIN.md`.
 * Una riga per partita aperta (non per controparte): la graduatoria ordina
 * per residuo decrescente, lo scadenzario raggruppa le stesse partite per
 * data di scadenza. In v1 esistono solo partite documentali emesse: il lato
 * «da pagare» è vuoto con `missing` (E2, solo Riccardo), le partite non
 * documentali non esistono (E3, solo Riccardo). Da incassare e da pagare
 * non si compensano mai (E10): nessun totale netto esposto.
 *
 * Nessun calcolo finanziario in TypeScript: i totali, le finestre, le quote
 * e le righe arrivano dal motore. Filtri e ordinamento alternativo sono solo
 * presentazione. La selezione conta le righe: le somme restano del motore
 * (nessuna somma client-side, regola della casa §2.4) — la barra di stato
 * mostra il conteggio della selezione, non somme ricalcolate.
 */
export function OpenItemsView({
  data,
  privacy,
  busy = false,
  ready = true,
  error = null,
  asOf,
  onRetry,
}: {
  data: OpenItemsOverviewDto | null;
  privacy: boolean;
  busy?: boolean;
  ready?: boolean;
  error?: string | null;
  asOf: string;
  onRetry?: () => void;
}) {
  const [tab, setTab] = useState<Tab>("receivable");
  const [query, setQuery] = useState("");
  const [overdueOnly, setOverdueOnly] = useState(false);
  const [due30Only, setDue30Only] = useState(false);
  const [beyondOnly, setBeyondOnly] = useState(false);
  const [activityOnly, setActivityOnly] = useState(false);
  const [showClosed, setShowClosed] = useState(false);
  const [sort, setSort] = useState<Sort>("residual");
  const [selected, setSelected] = useState<ReadonlySet<string>>(new Set());
  const [expandedDays, setExpandedDays] = useState<ReadonlySet<string>>(new Set());

  const ranking = data?.ranking ?? [];
  const closedMonth = data?.closed_month ?? [];
  const rows = useMemo(() => {
    const all = showClosed ? [...ranking, ...closedMonth] : ranking;
    const needle = query.trim().toLowerCase();
    const filtered = all.filter((row) => {
      if (overdueOnly && !row.overdue) return false;
      if (due30Only && !(row.days_to_due >= 0 && row.days_to_due <= 30)) return false;
      if (beyondOnly && !(row.days_to_due > 30)) return false;
      if (activityOnly && !row.activity) return false;
      if (
        needle !== "" &&
        !row.counterparty.toLowerCase().includes(needle) &&
        !row.number.toLowerCase().includes(needle)
      )
        return false;
      return true;
    });
    if (sort === "due") {
      return [...filtered].sort((a, b) => {
        // `days_to_due` è la distanza in giorni dalla stessa `as_of` per
        // tutte le righe: ordinarlo equivale a ordinare per scadenza. La
        // stringa `due_on` è in formato italiano `gg/mm/aaaa` e il confronto
        // lessicografico la ordinerebbe per giorno, non per data.
        if (a.days_to_due !== b.days_to_due) return a.days_to_due - b.days_to_due;
        if (a.residual.minor !== b.residual.minor) return b.residual.minor - a.residual.minor;
        return a.number < b.number ? -1 : 1;
      });
    }
    return [...filtered].sort((a, b) => {
      if (a.residual.minor !== b.residual.minor) return b.residual.minor - a.residual.minor;
      if (a.days_to_due !== b.days_to_due) return a.days_to_due - b.days_to_due;
      return a.number < b.number ? -1 : 1;
    });
  }, [ranking, closedMonth, showClosed, query, overdueOnly, due30Only, beyondOnly, activityOnly, sort]);

  const filtersActive =
    query.trim() !== "" || overdueOnly || due30Only || beyondOnly || activityOnly || showClosed;
  const clearFilters = () => {
    setQuery("");
    setOverdueOnly(false);
    setDue30Only(false);
    setBeyondOnly(false);
    setActivityOnly(false);
    setShowClosed(false);
  };

  const toggleSelect = (id: string) => {
    setSelected((prev) => {
      const next = new Set(prev);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });
  };

  const toggleDay = (date: string) => {
    setExpandedDays((prev) => {
      const next = new Set(prev);
      if (next.has(date)) next.delete(date);
      else next.add(date);
      return next;
    });
  };

  const totals = data?.receivable;
  const activityTotals = data?.activity_receivable;
  const payableTotals = data?.payable;
  const month = data?.month;
  const schedule = data?.schedule ?? [];
  const empty = data?.empty ?? true;

  return (
    <div
      data-open-items-ready={ready ? "1" : undefined}
      data-open-items-busy={busy ? "1" : undefined}
      data-open-items-as-of={asOf}
      data-open-items-empty={empty ? "1" : "0"}
      data-open-items-total-outstanding-minor={totals ? String(totals.outstanding.minor) : ""}
      data-open-items-total-overdue-minor={totals ? String(totals.overdue.minor) : ""}
      data-open-items-total-due30-minor={totals ? String(totals.due_30.minor) : ""}
      data-open-items-total-beyond-minor={totals ? String(totals.beyond_30.minor) : ""}
      data-open-items-total-payable-minor={payableTotals ? String(payableTotals.outstanding.minor) : ""}
      data-open-items-selected-count={String(selected.size)}
    >
      <Registro
        embedded
        title={it.openItems.title}
        question={it.openItems.question}
        period={formatDate(asOf)}
        filters={
          <div className="flex flex-wrap items-center gap-2" data-open-items-tab={tab}>
            <div className="flex gap-1.5" role="group" aria-label={it.openItems.title}>
              {(["receivable", "payable"] as const).map((value) => (
                <button
                  key={value}
                  type="button"
                  className={`chip ${tab === value ? "chip-active" : ""}`}
                  onClick={() => setTab(value)}
                  aria-pressed={tab === value}
                >
                  {value === "receivable" ? it.openItems.tabReceivable : it.openItems.tabPayable}
                </button>
              ))}
            </div>
            {tab === "receivable" && (
              <>
                <input
                  className="field h-8 min-w-[180px] flex-1 text-[12px]"
                  placeholder={it.openItems.filterSearchPlaceholder}
                  value={query}
                  onChange={(event) => setQuery(event.target.value)}
                  data-open-items-filter-query={query}
                  aria-label={it.openItems.filterSearch}
                />
                <label className="flex items-center gap-1.5 text-[12px] text-muted">
                  <input
                    type="checkbox"
                    checked={overdueOnly}
                    onChange={(event) => setOverdueOnly(event.target.checked)}
                    data-open-items-filter-overdue={overdueOnly ? "1" : "0"}
                  />
                  {it.openItems.filterOverdueOnly}
                </label>
                <label className="flex items-center gap-1.5 text-[12px] text-muted">
                  <input
                    type="checkbox"
                    checked={due30Only}
                    onChange={(event) => setDue30Only(event.target.checked)}
                    data-open-items-filter-due30={due30Only ? "1" : "0"}
                  />
                  {it.openItems.filterDue30Only}
                </label>
                <label className="flex items-center gap-1.5 text-[12px] text-muted">
                  <input
                    type="checkbox"
                    checked={beyondOnly}
                    onChange={(event) => setBeyondOnly(event.target.checked)}
                    data-open-items-filter-beyond={beyondOnly ? "1" : "0"}
                  />
                  {it.openItems.filterBeyondOnly}
                </label>
                <label className="flex items-center gap-1.5 text-[12px] text-muted">
                  <input
                    type="checkbox"
                    checked={activityOnly}
                    onChange={(event) => setActivityOnly(event.target.checked)}
                    data-open-items-filter-activity={activityOnly ? "1" : "0"}
                  />
                  {it.openItems.filterActivityOnly}
                </label>
                <label className="flex items-center gap-1.5 text-[12px] text-muted">
                  <input
                    type="checkbox"
                    checked={showClosed}
                    onChange={(event) => setShowClosed(event.target.checked)}
                    data-open-items-filter-closed={showClosed ? "1" : "0"}
                  />
                  {it.openItems.filterShowClosed}
                </label>
                <label className="flex items-center gap-1.5 text-[12px] text-muted">
                  <span className="sr-only">{it.openItems.sortLabel}</span>
                  <select
                    className="field h-8 text-[12px]"
                    value={sort}
                    onChange={(event) => setSort(event.target.value as Sort)}
                    data-open-items-sort={sort}
                    aria-label={it.openItems.sortLabel}
                  >
                    <option value="residual">{it.openItems.sortResidual}</option>
                    <option value="due">{it.openItems.sortDue}</option>
                  </select>
                </label>
                {filtersActive && (
                  <button type="button" className="btn btn-ghost h-8 text-[12px]" onClick={clearFilters}>
                    {it.openItems.clearFilters}
                  </button>
                )}
              </>
            )}
          </div>
        }
        grid={
          <div>
            {error && (
              <p className="mb-3 text-[12px] text-neg" role="alert" data-open-items-error={error}>
                {tr("Registro delle partite aperte non disponibile: {message}", { message: error })}{" "}
                {onRetry && (
                  <button type="button" className="btn btn-ghost h-7 px-2 text-[11px]" onClick={onRetry} data-open-items-retry="1">
                    {it.openItems.retry}
                  </button>
                )}
              </p>
            )}
            {busy && !data && (
              <p className="py-8 text-center text-[13px] text-muted" data-open-items-loading="1">
                {it.openItems.loading}
              </p>
            )}
            {tab === "receivable" && data && (
              <>
                <div className="mb-4 grid grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-6">
                  <Stat
                    label={it.openItems.issued}
                    value={<Money value={totals?.issued ?? { minor: 0, currency: "EUR", text: "" }} privacy={privacy} />}
                  />
                  <Stat
                    label={it.openItems.paid}
                    value={<Money value={totals?.paid ?? { minor: 0, currency: "EUR", text: "" }} privacy={privacy} />}
                    tone="pos"
                  />
                  <Stat
                    label={it.openItems.outstanding}
                    value={<Money value={totals?.outstanding ?? { minor: 0, currency: "EUR", text: "" }} privacy={privacy} />}
                  />
                  <Stat
                    label={it.openItems.overdue}
                    value={<Money value={totals?.overdue ?? { minor: 0, currency: "EUR", text: "" }} privacy={privacy} />}
                    tone={totals && totals.overdue.minor > 0 ? "neg" : undefined}
                    note={tr("{n} scadute", { n: totals?.count_overdue ?? 0 })}
                  />
                  <Stat
                    label={it.openItems.due30}
                    value={<Money value={totals?.due_30 ?? { minor: 0, currency: "EUR", text: "" }} privacy={privacy} />}
                  />
                  <Stat
                    label={it.openItems.beyond30}
                    value={<Money value={totals?.beyond_30 ?? { minor: 0, currency: "EUR", text: "" }} privacy={privacy} />}
                  />
                </div>
                {activityTotals && (
                  <p
                    className="mb-4 text-[12px] text-muted"
                    data-open-items-activity-issued-minor={String(activityTotals.issued.minor)}
                    data-open-items-activity-outstanding-minor={String(activityTotals.outstanding.minor)}
                  >
                    {it.openItems.activityIssued} {activityTotals.issued.text} ·{" "}
                    {it.openItems.activityOutstanding} {activityTotals.outstanding.text} ·{" "}
                    {it.openItems.debtors} {data.count_debtors} · {it.openItems.average}{" "}
                    {data.average_outstanding ? data.average_outstanding.text : "—"}
                  </p>
                )}
                {ranking.length === 0 && closedMonth.length === 0 ? (
                  <p className="py-8 text-center text-[13px] text-muted" data-open-items-empty-note="1">
                    {it.openItems.noOpenItemsAtAll}{" "}
                    <span className="block text-[12px]">{it.openItems.newInvoiceHint}</span>
                  </p>
                ) : rows.length === 0 ? (
                  <p className="py-8 text-center text-[13px] text-muted" data-open-items-empty-note="1">
                    {it.openItems.noOpenItems}
                  </p>
                ) : (
                  <div className="scroll-contained overflow-x-clip">
                    <div
                      className="min-w-0 overflow-x-auto"
                      role="region"
                      aria-label={it.openItems.title}
                      tabIndex={0}
                    >
                      <table className="w-full border-collapse text-[12px]">
                        <caption className="sr-only">{it.openItems.title}</caption>
                        <thead>
                          <tr className="text-left text-[10px] uppercase tracking-wide text-muted">
                            <th scope="col" className="py-2 pr-3 font-560">
                              <span className="sr-only">{it.openItems.selectRow}</span>
                            </th>
                            <th scope="col" className="py-2 pr-3 font-560">
                              {it.openItems.position}
                            </th>
                            <th scope="col" className="py-2 pr-3 font-560">
                              {it.openItems.counterparty}
                            </th>
                            <th scope="col" className="py-2 pr-3 font-560">
                              {it.openItems.document}
                            </th>
                            <th scope="col" className="py-2 pr-3 font-560">
                              {it.openItems.dueOn}
                            </th>
                            <th scope="col" className="py-2 pr-3 font-560">
                              {it.openItems.days}
                            </th>
                            <th scope="col" className="py-2 pr-3 text-right font-560">
                              {it.openItems.amount}
                            </th>
                            <th scope="col" className="py-2 pr-3 text-right font-560">
                              {it.openItems.paid}
                            </th>
                            <th scope="col" className="py-2 pr-3 text-right font-560">
                              {it.openItems.residual}
                            </th>
                            <th scope="col" className="py-2 pr-3 text-right font-560">
                              {it.openItems.share}
                            </th>
                            <th scope="col" className="py-2 text-right font-560">
                              {it.openItems.status}
                            </th>
                          </tr>
                        </thead>
                        <tbody>
                          {rows.map((row: OpenItemRowDto, index: number) => (
                            <tr
                              key={row.id}
                              data-open-items-row={row.number}
                              data-open-items-row-number={row.number}
                              data-open-items-row-counterparty={row.counterparty}
                              data-open-items-row-issued-on={row.issued_on}
                              data-open-items-row-due-on={row.due_on}
                              data-open-items-row-minor={String(row.amount.minor)}
                              data-open-items-row-paid-minor={String(row.paid_amount.minor)}
                              data-open-items-row-residual-minor={String(row.residual.minor)}
                              data-open-items-row-share-outstanding={row.share_outstanding ?? ""}
                              data-open-items-row-status={row.status}
                              data-open-items-row-days-overdue={String(row.days_overdue)}
                              data-open-items-row-days-to-due={String(row.days_to_due)}
                              data-open-items-row-activity={row.activity ? "1" : "0"}
                              data-open-items-row-entry-id={row.entry_id ?? ""}
                              data-open-items-row-account-id={row.account_id ?? ""}
                            >
                              <td className="py-2.5 pr-3">
                                <input
                                  type="checkbox"
                                  checked={selected.has(row.id)}
                                  onChange={() => toggleSelect(row.id)}
                                  aria-label={`${row.counterparty} ${row.number}`}
                                />
                              </td>
                              <td className="py-2.5 pr-3 tabular-nums">{index + 1}</td>
                              <td className="py-2.5 pr-3">
                                <span className="font-560">{row.counterparty}</span>
                                <span className="block text-[11px] text-muted">
                                  {row.description} ·{" "}
                                  {row.activity ? it.openItems.activityYes : it.openItems.activityPersonal}
                                </span>
                              </td>
                              <td className="py-2.5 pr-3 tabular-nums">{row.number}</td>
                              <td className="py-2.5 pr-3 tabular-nums">{formatDate(row.due_on)}</td>
                              <td className="py-2.5 pr-3">{daysText(row)}</td>
                              <td className="py-2.5 pr-3 text-right tabular-nums">
                                <Money value={row.amount} privacy={privacy} />
                              </td>
                              <td className="py-2.5 pr-3 text-right tabular-nums">
                                <Money value={row.paid_amount} privacy={privacy} />
                              </td>
                              <td className="py-2.5 pr-3 text-right tabular-nums">
                                <Money value={row.residual} privacy={privacy} />
                              </td>
                              <td className="py-2.5 pr-3 text-right tabular-nums">
                                {shareText(row.share_outstanding)}
                              </td>
                              <td className="py-2.5 text-right">
                                {statusText(row.status)}
                                <span className="block text-[11px] text-muted">
                                  {row.entry_id ? `${it.openItems.entry}: ${row.entry_id.slice(0, 8)}…` : it.openItems.noEntry}
                                </span>
                              </td>
                            </tr>
                          ))}
                        </tbody>
                      </table>
                    </div>
                  </div>
                )}
                {schedule.length > 0 && (
                  <section className="mt-6" aria-label={it.openItems.schedule}>
                    <h2 className="mb-2 text-[13px] font-560">{it.openItems.schedule}</h2>
                    <p className="mb-2 text-[12px] text-muted">{it.openItems.scheduleNote}</p>
                    <table className="w-full border-collapse text-[12px]">
                      <caption className="sr-only">{it.openItems.schedule}</caption>
                      <thead>
                        <tr className="text-left text-[10px] uppercase tracking-wide text-muted">
                          <th scope="col" className="py-2 pr-3 font-560">
                            {it.openItems.dueOn}
                          </th>
                          <th scope="col" className="py-2 pr-3 text-right font-560">
                            {it.openItems.tabReceivable}
                          </th>
                          <th scope="col" className="py-2 pr-3 text-right font-560">
                            {it.openItems.tabPayable}
                          </th>
                          <th scope="col" className="py-2 text-right font-560">
                            {it.openItems.document}
                          </th>
                        </tr>
                      </thead>
                      <tbody>
                        {schedule.map((day) => {
                          const isExpanded = expandedDays.has(day.date);
                          return [
                            <tr
                              key={day.date}
                              data-open-items-schedule={day.date}
                              data-open-items-schedule-date={day.date}
                              data-open-items-schedule-receivable-minor={String(day.receivable.minor)}
                              data-open-items-schedule-payable-minor={String(day.payable.minor)}
                              data-open-items-schedule-count={String(day.count_receivable + day.count_payable)}
                              data-open-items-schedule-overdue={day.overdue ? "1" : "0"}
                            >
                              <td className="py-2.5 pr-3">
                                <button
                                  type="button"
                                  className="btn btn-ghost h-7 px-2 text-[11px]"
                                  onClick={() => toggleDay(day.date)}
                                  aria-expanded={isExpanded}
                                  data-open-items-schedule-toggle={day.date}
                                >
                                  {formatDate(day.date)}
                                  {day.overdue ? ` (${it.openItems.statusOverdue})` : ""}
                                </button>
                              </td>
                              <td className="py-2.5 pr-3 text-right tabular-nums">
                                <Money value={day.receivable} privacy={privacy} />
                              </td>
                              <td className="py-2.5 pr-3 text-right tabular-nums">
                                <Money value={day.payable} privacy={privacy} />
                              </td>
                              <td className="py-2.5 text-right tabular-nums">
                                {day.count_receivable + day.count_payable}
                              </td>
                            </tr>,
                            isExpanded && (
                              <tr key={`${day.date}-items`}>
                                <td colSpan={4} className="pb-4 pl-8 pr-3">
                                  <ul className="list-disc pl-5 text-[12px] leading-relaxed">
                                    {day.items.map((item) => (
                                      <li
                                        key={item.id}
                                        data-open-items-schedule-item={item.number}
                                        data-open-items-schedule-item-number={item.number}
                                        data-open-items-schedule-item-residual-minor={String(item.residual.minor)}
                                      >
                                        {item.counterparty} — {item.number} ·{" "}
                                        <Money value={item.residual} privacy={privacy} />
                                      </li>
                                    ))}
                                  </ul>
                                </td>
                              </tr>
                            ),
                          ];
                        })}
                      </tbody>
                    </table>
                  </section>
                )}
                {month && (
                  <section className="mt-6" aria-label={it.openItems.month}>
                    <h2 className="mb-2 text-[13px] font-560">{it.openItems.month}</h2>
                    <div className="grid grid-cols-2 gap-3 sm:grid-cols-3">
                      <Stat
                        label={it.openItems.monthIssued}
                        value={<Money value={month.issued} privacy={privacy} />}
                      />
                      <Stat
                        label={it.openItems.monthCollected}
                        value={<Money value={month.collected} privacy={privacy} />}
                      />
                      <p className="text-[11px] leading-relaxed text-muted" data-open-items-month-note="1">
                        {it.openItems.monthNote}
                      </p>
                    </div>
                    <div
                      data-open-items-month-issued-minor={String(month.issued.minor)}
                      data-open-items-month-collected-minor={String(month.collected.minor)}
                    />
                  </section>
                )}
                <section className="mt-6" aria-label={it.openItems.closedMonth} data-open-items-closed-month="">
                  <h2 className="mb-2 text-[13px] font-560">{it.openItems.closedMonth}</h2>
                  <p className="mb-2 text-[12px] text-muted">{it.openItems.closedMonthNote}</p>
                  {closedMonth.length === 0 ? (
                    <p className="text-[12px] text-muted" data-open-items-closed-empty="1">
                      {it.openItems.noClosedMonth}
                    </p>
                  ) : (
                    <table className="w-full border-collapse text-[12px]">
                      <caption className="sr-only">{it.openItems.closedMonth}</caption>
                      <thead>
                        <tr className="text-left text-[10px] uppercase tracking-wide text-muted">
                          <th scope="col" className="py-2 pr-3 font-560">
                            {it.openItems.document}
                          </th>
                          <th scope="col" className="py-2 pr-3 font-560">
                            {it.openItems.counterparty}
                          </th>
                          <th scope="col" className="py-2 pr-3 font-560">
                            {it.openItems.paid}
                          </th>
                          <th scope="col" className="py-2 pr-3 text-right font-560">
                            {it.openItems.amount}
                          </th>
                          <th scope="col" className="py-2 text-right font-560">
                            {it.openItems.entry}
                          </th>
                        </tr>
                      </thead>
                      <tbody>
                        {closedMonth.map((row) => (
                          <tr
                            key={row.id}
                            data-open-items-closed-row={row.number}
                            data-open-items-closed-row-number={row.number}
                            data-open-items-closed-row-paid-on={row.paid_on ?? ""}
                            data-open-items-closed-row-minor={String(row.amount.minor)}
                            data-open-items-closed-row-entry-id={row.entry_id ?? ""}
                          >
                            <td className="py-2.5 pr-3 tabular-nums">{row.number}</td>
                            <td className="py-2.5 pr-3">{row.counterparty}</td>
                            <td className="py-2.5 pr-3 tabular-nums">
                              {row.paid_on ? formatDate(row.paid_on) : "—"}
                            </td>
                            <td className="py-2.5 pr-3 text-right tabular-nums">
                              <Money value={row.amount} privacy={privacy} />
                            </td>
                            <td className="py-2.5 text-right">
                              {row.entry_id ? row.entry_id.slice(0, 8) + "…" : it.openItems.noEntry}
                            </td>
                          </tr>
                        ))}
                      </tbody>
                    </table>
                  )}
                </section>
              </>
            )}
            {tab === "payable" && (
              <p className="py-8 text-center text-[13px] text-muted" data-open-items-missing="payable">
                {it.openItems.missing}: {it.openItems.payableNote}
              </p>
            )}
            <section className="mt-6" aria-label={it.openItems.rule}>
              <h2 className="mb-2 text-[13px] font-560">{it.openItems.rule}</h2>
              <p className="text-[12px] leading-relaxed text-muted" data-open-items-rule="1">
                {data?.rule ?? ""}
              </p>
              <p className="mt-2 text-[12px] leading-relaxed text-muted" data-open-items-reconciliation="1">
                {it.openItems.reconciliationNote}
              </p>
              {data && data.missing.length > 0 && (
                <ul className="mt-2 list-disc pl-5 text-[12px] leading-relaxed text-muted">
                  {data.missing.map((line) => (
                    <li key={line} data-open-items-missing-line={line}>
                      {line}
                    </li>
                  ))}
                </ul>
              )}
              <p className="mt-2 flex items-start gap-2 text-[12px] leading-relaxed text-ink-2" data-open-items-banner="1">
                <Icon name="alert" size={14} />
                <span>{it.openItems.banner}</span>
              </p>
            </section>
          </div>
        }
        status={
          <div className="flex flex-wrap items-baseline gap-x-4 gap-y-1">
            <span data-open-items-selected={selected.size}>
              {selected.size === 0
                ? it.openItems.selectedNone
                : tr("{n} partite selezionate", { n: selected.size })}
            </span>
            {totals && (
              <span className="text-muted">
                {it.openItems.totals}: {it.openItems.issued} {totals.issued.text} ·{" "}
                {it.openItems.paid} {totals.paid.text} · {it.openItems.outstanding}{" "}
                {totals.outstanding.text}
              </span>
            )}
          </div>
        }
      />
    </div>
  );
}

/** Pagina live: l'overview arriva dal motore via API/Tauri, `as_of` è il giorno corrente. */
export function OpenItems({ privacy }: ScreenProps) {
  const asOf = todayIso();
  const [data, setData] = useState<OpenItemsOverviewDto | null>(null);
  const [busy, setBusy] = useState(true);
  const [ready, setReady] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [attempt, setAttempt] = useState(0);

  useEffect(() => {
    let cancelled = false;
    setBusy(true);
    runOpenItemsOverview({ as_of: asOf })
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
    <OpenItemsView
      data={data}
      privacy={privacy}
      busy={busy}
      ready={ready}
      error={error}
      asOf={asOf}
      onRetry={() => setAttempt((value) => value + 1)}
    />
  );
}

/** Anteprima su fixture verificata (storie Ladle, test e2e): nessun caricamento. */
export function OpenItemsPreview({
  data,
  privacy = false,
}: {
  data: OpenItemsOverviewDto;
  privacy?: boolean;
}) {
  return <OpenItemsView data={data} privacy={privacy} ready asOf={data.as_of} />;
}

export { OPEN_ITEMS_GOLDEN_A, OPEN_ITEMS_VUOTO };
