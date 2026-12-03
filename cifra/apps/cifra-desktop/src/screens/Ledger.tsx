import { useEffect, useMemo, useRef, useState } from "react";
import type { ScreenProps } from "../App";
import type { ReconciliationDto } from "../bindings.specta";
import type { ReconciliationRowDto } from "../bindings.specta";
import { Card } from "../components/Card";
import { Icon } from "../components/Icons";
import { Money } from "../components/Money";
import { loadReconciliation, updateReconciliation } from "../lib/backend";
import { formatDate, formatNumber } from "../lib/format";
import { isDesktop } from "../lib/tauri";
import { it, tr } from "../lib/i18n";

function amountText(minor: number): string {
  return formatNumber(minor / 100, undefined, 2);
}

function parseAmount(text: string): number | null | undefined {
  const trimmed = text.trim().replace(/\s/g, "");
  if (!trimmed) return null;
  let normalized = trimmed;
  if (normalized.includes(",")) {
    normalized = normalized.replace(/\./g, "").replace(",", ".");
  } else if ((normalized.match(/\./g) ?? []).length > 1) {
    normalized = normalized.replace(/\./g, "");
  }
  if (!/^-?\d+(\.\d{1,2})?$/.test(normalized)) return undefined;
  const value = Number(normalized);
  return Number.isFinite(value) ? Math.round(value * 100) : undefined;
}

export function Ledger({
  bundle,
  period,
  privacy,
  query,
  onQuery,
}: ScreenProps & { query: string; onQuery: (value: string) => void }) {
  const [kind, setKind] = useState<"all" | "expense" | "income">("all");
  const [selected, setSelected] = useState<string | null>(null);
  const [cursor, setCursor] = useState(0);
  const [reconcileOpen, setReconcileOpen] = useState(false);
  const [reconcileAccount, setReconcileAccount] = useState(() => {
    const preferred = bundle.accounts.find((account) => account.name === "Conto corrente");
    return preferred?.id ?? bundle.accounts.find((account) => account.kind === "asset")?.id ?? "";
  });
  const [statement, setStatement] = useState("");
  const [reconciliation, setReconciliation] = useState<ReconciliationDto | null>(null);
  const [statusOverrides, setStatusOverrides] = useState<Record<string, string>>({});
  const [reconcileBusy, setReconcileBusy] = useState(false);
  const [reconcileError, setReconcileError] = useState<string | null>(null);
  const listRef = useRef<HTMLDivElement>(null);

  const reconcileAccounts = bundle.accounts.filter(
    (account) => account.kind === "asset" || account.kind === "liability",
  );

  const applyReconciliation = (data: ReconciliationDto) => {
    setReconciliation(data);
    setStatement(amountText(data.statement.minor));
    setStatusOverrides((current) => {
      const next = { ...current };
      for (const row of data.rows) next[row.posting_id] = row.status;
      return next;
    });
  };

  const fetchReconciliation = async (accountId: string, statementMinor: number | null) => {
    setReconcileBusy(true);
    setReconcileError(null);
    try {
      applyReconciliation(
        await loadReconciliation({
          account_id: accountId,
          start: period.start,
          end: period.end,
          statement_minor: statementMinor,
        }),
      );
    } catch (error) {
      setReconcileError(error instanceof Error ? error.message : it.ledger.reconcileError);
    } finally {
      setReconcileBusy(false);
    }
  };

  const openReconciliation = () => {
    setReconcileOpen(true);
    setReconciliation(null);
    if (reconcileAccount) void fetchReconciliation(reconcileAccount, null);
  };

  const changeReconcileAccount = (accountId: string) => {
    setReconcileAccount(accountId);
    void fetchReconciliation(accountId, null);
  };

  const refreshReconciliation = () => {
    const minor = parseAmount(statement);
    if (minor === undefined) {
      setReconcileError(tr("Importo non valido: usa per esempio 9.363,44."));
      return;
    }
    void fetchReconciliation(reconcileAccount, minor);
  };

  const setRowsReconciled = async (rows: ReconciliationRowDto[], reconciled: boolean) => {
    if (!reconciliation || rows.length === 0) return;
    const minor = parseAmount(statement);
    if (minor === undefined) {
      setReconcileError(tr("Importo non valido: usa per esempio 9.363,44."));
      return;
    }
    setReconcileBusy(true);
    setReconcileError(null);
    try {
      applyReconciliation(
        await updateReconciliation({
          account_id: reconciliation.account_id,
          start: reconciliation.start,
          end: reconciliation.end,
          statement_minor: minor,
          entry_ids: rows.map((row) => row.id),
          reconciled,
        }),
      );
    } catch (error) {
      setReconcileError(error instanceof Error ? error.message : it.ledger.reconcileError);
    } finally {
      setReconcileBusy(false);
    }
  };

  const rows = useMemo(() => {
    const needle = query.toLowerCase().trim();
    return period.ledger.filter((row) => {
      // I conti tecnici di conversione non sono movimenti dell'utente.
      if (row.kind === "equity") return false;
      if (kind === "expense" && row.amount.minor >= 0) return false;
      if (kind === "income" && row.amount.minor <= 0) return false;
      if (!needle) return true;
      return `${row.memo} ${row.category} ${row.payee} ${row.account}`.toLowerCase().includes(needle);
    });
  }, [period.ledger, query, kind]);

  useEffect(() => {
    setCursor(0);
    setSelected(null);
  }, [query, kind, period.start]);

  const active = rows[cursor];

  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      const target = event.target as HTMLElement | null;
      if (target && ["INPUT", "TEXTAREA", "SELECT"].includes(target.tagName)) return;
      if (event.key === "ArrowDown") {
        event.preventDefault();
        setCursor((current) => Math.min(rows.length - 1, current + 1));
      }
      if (event.key === "ArrowUp") {
        event.preventDefault();
        setCursor((current) => Math.max(0, current - 1));
      }
      if (event.key === "Enter" && active) {
        event.preventDefault();
        setSelected(active.id);
      }
      if (event.key === "Escape") setSelected(null);
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [rows.length, active]);

  const detail = rows.find((row) => row.id === selected) ?? null;

  return (
    <div className="grid grid-cols-12 gap-4">
      <Card className="col-span-12" title={`${it.ledger.title} · ${formatNumber(rows.length)} ${it.ledger.count}`} hint={it.ledger.hint}>
        <div className="mb-3 flex flex-wrap items-center gap-2">
          <div className="relative min-w-[240px] flex-1">
            <span className="pointer-events-none absolute left-3 top-1/2 -translate-y-1/2 text-muted">
              <Icon name="search" size={15} />
            </span>
            <input
              className="field pl-9"
              placeholder={it.ledger.search}
              value={query}
              onChange={(event) => onQuery(event.target.value)}
              aria-label={it.ledger.search}
            />
          </div>
          <div className="flex gap-1.5" role="group" aria-label={tr("Filtra per tipo")}>
            {(["all", "expense", "income"] as const).map((value) => (
              <button
                key={value}
                type="button"
                className={`chip ${kind === value ? "chip-active" : ""}`}
                onClick={() => setKind(value)}
                aria-pressed={kind === value}
              >
                {value === "all" ? it.actions.all : value === "expense" ? it.actions.expenses : it.actions.income}
              </button>
            ))}
          </div>
          <button
            type="button"
            className="btn h-8 text-[12px]"
            onClick={() => void copyCsv(period)}
            title={isDesktop() ? it.actions.exportCsv : it.ledger.addUnavailable}
          >
            <Icon name="download" size={14} />
            {it.actions.exportCsv}
          </button>
          <button
            type="button"
            className={`btn h-8 text-[12px] ${reconcileOpen ? "bg-brand-soft text-brand-strong" : ""}`}
            onClick={() => (reconcileOpen ? setReconcileOpen(false) : openReconciliation())}
            aria-pressed={reconcileOpen}
          >
            <Icon name="check" size={14} />
            {it.ledger.reconcile}
          </button>
        </div>

        <div
          ref={listRef}
          className="max-h-[62vh] overflow-auto rounded-[8px] border border-line"
          role="region"
          aria-label={tr("Movimenti del periodo")}
          tabIndex={0}
        >
          <table className="grid" aria-label={tr("Movimenti del periodo")}>
            <thead>
              <tr>
                <th style={{ width: 96 }}>{it.ledger.date}</th>
                <th>{it.ledger.payee}</th>
                <th>{it.ledger.category}</th>
                <th>{it.ledger.memo}</th>
                <th>{it.ledger.account}</th>
                <th className="text-right">{it.ledger.amount}</th>
              </tr>
            </thead>
            <tbody>
              {rows.length === 0 && (
                <tr>
                  <td colSpan={6} className="py-10 text-center text-[13px] text-muted">
                    {it.ledger.empty}
                  </td>
                </tr>
              )}
              {rows.map((row, index) => (
                <tr
                  key={row.id}
                  aria-selected={index === cursor}
                  className={`cursor-pointer ${index === cursor ? "bg-brand-soft/70" : ""}`}
                  onClick={() => {
                    setCursor(index);
                    setSelected(row.id);
                  }}
                >
                  <td className="tnum text-[12px] text-ink-2">{formatDate(row.date)}</td>
                  <td className="max-w-[190px] truncate text-[13px]">{row.payee || "—"}</td>
                  <td className="text-[12px] text-ink-2">{row.category}</td>
                  <td className="max-w-[260px] truncate text-[12px] text-muted">{row.memo}</td>
                  <td className="text-[12px] text-ink-2">{row.account}</td>
                  <td className="text-right">
                    <Money value={row.amount} privacy={privacy} tone="signed" className="text-[13px]" />
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
        <p className="mt-3 flex items-center gap-1.5 text-[11px] text-muted">
          <Icon name="alert" size={13} />
          {it.ledger.addUnavailable}
        </p>
      </Card>

      {reconcileOpen && (
        <Card
          className="col-span-12"
          title={it.ledger.reconcileTitle}
          hint={it.ledger.reconcileHint}
          action={
            <button
              type="button"
              className="btn btn-ghost h-7 px-2"
              onClick={() => setReconcileOpen(false)}
              aria-label={it.actions.close}
            >
              <Icon name="close" size={14} />
            </button>
          }
        >
          <div className="flex flex-wrap items-end gap-3">
            <label className="min-w-[220px] flex-1">
              <span className="label">{it.ledger.reconcileAccount}</span>
              <select
                className="field mt-1 h-8"
                value={reconcileAccount}
                onChange={(event) => changeReconcileAccount(event.target.value)}
                disabled={reconcileBusy}
              >
                {reconcileAccounts.map((account) => (
                  <option key={account.id} value={account.id}>
                    {account.name}
                  </option>
                ))}
              </select>
            </label>
            <label className="min-w-[190px]">
              <span className="label">{it.ledger.reconcileStatement}</span>
              <input
                className="field mt-1 h-8 tnum"
                value={statement}
                onChange={(event) => setStatement(event.target.value)}
                inputMode="decimal"
                aria-label={it.ledger.reconcileStatement}
              />
            </label>
            <button type="button" className="btn h-8 text-[12px]" onClick={refreshReconciliation} disabled={reconcileBusy}>
              {it.ledger.reconcileUpdate}
            </button>
          </div>
          <p className="mt-2 text-[11px] text-muted">{it.ledger.reconcileBookHint}</p>

          {reconcileError && (
            <p className="mt-3 rounded-[6px] border border-neg/30 bg-neg-soft px-3 py-2 text-[12px] text-neg" role="alert">
              {it.ledger.reconcileError}: {reconcileError}
            </p>
          )}

          {reconcileBusy && !reconciliation && (
            <p className="mt-3 text-[12px] text-muted">{it.ledger.reconcileLoading}</p>
          )}

          {reconciliation && (
            <>
              <dl className="mt-4 grid gap-2 sm:grid-cols-2 xl:grid-cols-6">
                {[
                  { label: it.ledger.reconcileOpening, value: reconciliation.opening },
                  { label: it.ledger.reconcileMovements, value: reconciliation.movements },
                  { label: it.ledger.reconcileBook, value: reconciliation.book_balance },
                  { label: it.ledger.reconcileReconciled, value: reconciliation.reconciled },
                  { label: it.ledger.reconcileStatementShort, value: reconciliation.statement },
                ].map((stat) => (
                  <div key={stat.label} className="rounded-[7px] border border-line bg-base/50 px-3 py-2">
                    <dt className="label">{stat.label}</dt>
                    <dd className="mt-1">
                      <Money value={stat.value} privacy={privacy} tone="signed" className="text-[13px]" />
                    </dd>
                  </div>
                ))}
                <div
                  className={`rounded-[7px] border px-3 py-2 ${
                    reconciliation.difference.minor === 0
                      ? "border-pos/30 bg-pos-soft"
                      : "border-neg/30 bg-neg-soft"
                  }`}
                >
                  <dt className="label">{it.ledger.reconcileDifference}</dt>
                  <dd className="mt-1">
                    <Money value={reconciliation.difference} privacy={privacy} tone="signed" className="text-[13px] font-560" />
                  </dd>
                </div>
              </dl>

              <div className="mt-3 flex flex-wrap items-center justify-between gap-2">
                <div className="text-[12px] text-ink-2">
                  {it.ledger.reconcileRows} · {formatNumber(reconciliation.reconciled_count)}/{formatNumber(reconciliation.rows.length)}{" "}
                  {it.ledger.reconcileCount}
                </div>
                <div className="flex gap-1.5">
                  <button
                    type="button"
                    className="btn h-7 text-[11px]"
                    onClick={() => void setRowsReconciled(reconciliation.rows, true)}
                    disabled={reconcileBusy || reconciliation.rows.length === 0}
                  >
                    {it.ledger.reconcileAll}
                  </button>
                  <button
                    type="button"
                    className="btn h-7 text-[11px]"
                    onClick={() => void setRowsReconciled(reconciliation.rows, false)}
                    disabled={reconcileBusy || reconciliation.reconciled_count === 0}
                  >
                    {it.ledger.reconcileNone}
                  </button>
                </div>
              </div>

              <div className="mt-2 max-h-[38vh] overflow-auto rounded-[8px] border border-line">
                <table className="grid" aria-label={it.ledger.reconcileRows}>
                  <thead>
                    <tr>
                      <th style={{ width: 46 }} aria-label={it.ledger.reconcile} />
                      <th style={{ width: 92 }}>{it.ledger.date}</th>
                      <th>{it.ledger.memo}</th>
                      <th>{it.ledger.payee}</th>
                      <th>{it.ledger.category}</th>
                      <th className="text-right">{it.ledger.amount}</th>
                    </tr>
                  </thead>
                  <tbody>
                    {reconciliation.rows.length === 0 && (
                      <tr>
                        <td colSpan={6} className="py-8 text-center text-[12px] text-muted">
                          {it.ledger.reconcileNoRows}
                        </td>
                      </tr>
                    )}
                    {reconciliation.rows.map((row) => {
                      const checked = row.status === "reconciled";
                      return (
                        <tr key={row.posting_id} className={checked ? "bg-pos-soft/40" : ""}>
                          <td>
                            <input
                              type="checkbox"
                              checked={checked}
                              onChange={() => void setRowsReconciled([row], !checked)}
                              disabled={reconcileBusy}
                              aria-label={`${it.ledger.reconcileRowLabel} ${formatDate(row.date)}`}
                            />
                          </td>
                          <td className="tnum text-[12px] text-ink-2">{formatDate(row.date)}</td>
                          <td className="max-w-[300px] truncate text-[12px]">{row.memo}</td>
                          <td className="max-w-[150px] truncate text-[12px] text-ink-2">{row.payee || "—"}</td>
                          <td className="text-[12px] text-ink-2">{row.category}</td>
                          <td className="text-right">
                            <Money value={row.amount} privacy={privacy} tone="signed" className="text-[12px]" />
                          </td>
                        </tr>
                      );
                    })}
                  </tbody>
                </table>
              </div>
            </>
          )}
        </Card>
      )}

      {detail && (
        <Card
          className="col-span-12 xl:col-span-6"
          title={it.ledger.detail}
          action={
            <button type="button" className="btn btn-ghost h-7 px-2" onClick={() => setSelected(null)} aria-label={it.actions.close}>
              <Icon name="close" size={14} />
            </button>
          }
        >
          <dl className="grid grid-cols-2 gap-x-6 gap-y-3 text-[13px]">
            <div>
              <dt className="label">{it.ledger.date}</dt>
              <dd className="tnum mt-1">{formatDate(detail.date)}</dd>
            </div>
            <div>
              <dt className="label">{it.ledger.amount}</dt>
              <dd className="mt-1">
                <Money value={detail.amount} privacy={privacy} tone="signed" />
              </dd>
            </div>
            <div>
              <dt className="label">{it.ledger.payee}</dt>
              <dd className="mt-1">{detail.payee || "—"}</dd>
            </div>
            <div>
              <dt className="label">{it.ledger.category}</dt>
              <dd className="mt-1">{detail.category}</dd>
            </div>
            <div>
              <dt className="label">{it.ledger.account}</dt>
              <dd className="mt-1">{detail.account}</dd>
            </div>
            <div>
              <dt className="label">{it.ledger.status}</dt>
              <dd className="mt-1">
                {(statusOverrides[detail.id] ?? detail.status) === "reconciled"
                  ? it.ledger.statusReconciled
                  : (statusOverrides[detail.id] ?? detail.status) === "pending"
                    ? it.ledger.statusPending
                    : it.ledger.statusCleared}
              </dd>
            </div>
            <div className="col-span-2">
              <dt className="label">{it.ledger.memo}</dt>
              <dd className="mt-1 text-ink-2">{detail.memo || "—"}</dd>
            </div>
          </dl>
        </Card>
      )}
    </div>
  );
}

async function copyCsv(period: { label: string; ledger: { date: string; account: string; category: string; payee: string; memo: string; amount: { text: string } }[] }) {
  if (!isDesktop()) return;
  const { desktop } = await import("../lib/tauri");
  await desktop.exportCsv(period.label);
}
