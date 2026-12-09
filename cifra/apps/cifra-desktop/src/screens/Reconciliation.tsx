import { useEffect, useState } from "react";

import type { ScreenProps } from "../App";
import type { ReconciliationDto } from "../bindings.specta";
import { Procedura } from "../components/EditorialTemplates";
import { Money } from "../components/Money";
import { loadReconciliation, parseAmountInput, updateReconciliation } from "../lib/backend";
import { formatDate } from "../lib/format";
import { it } from "../lib/i18n";

/** Testo dell'errore, senza inventare messaggi che il motore non ha dato. */
function errorText(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

/**
 * CNT-3 — Riconciliazione, template T6.
 *
 * Tre passi: conto ed estratto conto, spunta dei movimenti, chiusura. Saldi e
 * differenza arrivano dal motore a ogni spunta: qui non si somma nulla.
 */
export function Reconciliation({ bundle, period, privacy }: ScreenProps) {
  const accounts = bundle.accounts.filter(
    (account) => account.kind === "asset" || account.kind === "liability",
  );
  // Si parte dal conto corrente quando c'è: è quello che si riconcilia davvero.
  const [accountId, setAccountId] = useState(() => {
    const preferred = accounts.find((entry) => entry.name === "Conto corrente");
    return preferred?.id ?? accounts[0]?.id ?? "";
  });
  const account = accounts.find((entry) => entry.id === accountId) ?? null;

  // La pagina nasce sui dati dimostrativi e poi riceve l'archivio del motore:
  // un id rimasto indietro non deve restare appeso a un conto che non esiste.
  useEffect(() => {
    if (accounts.some((entry) => entry.id === accountId)) return;
    const preferred = accounts.find((entry) => entry.name === "Conto corrente");
    setAccountId(preferred?.id ?? accounts[0]?.id ?? "");
  }, [accounts, accountId]);
  const [statementText, setStatementText] = useState("");
  const [statementMinor, setStatementMinor] = useState<number | null>(null);
  const [data, setData] = useState<ReconciliationDto | null>(null);
  const [step, setStep] = useState(0);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!accountId) {
      setData(null);
      return;
    }
    let cancelled = false;
    setBusy(true);
    void loadReconciliation({
      account_id: accountId,
      start: period.start,
      end: period.end,
      statement_minor: statementMinor,
    })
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
        if (!cancelled) setBusy(false);
      });
    return () => {
      cancelled = true;
    };
  }, [accountId, period.start, period.end, statementMinor]);

  const applyStatement = async () => {
    const text = statementText.trim();
    if (text.length === 0) {
      setStatementMinor(null);
      setStep(1);
      return;
    }
    try {
      const money = await parseAmountInput({ text, currency: account?.currency ?? "EUR" });
      setStatementMinor(money.minor);
      setError(null);
    } catch (cause) {
      setError(errorText(cause));
      return;
    }
    setStep(1);
  };

  const mark = async (entryIds: string[], reconciled: boolean) => {
    if (!data || entryIds.length === 0) return;
    setBusy(true);
    try {
      const next = await updateReconciliation({
        account_id: accountId,
        start: period.start,
        end: period.end,
        statement_minor: statementMinor,
        entry_ids: entryIds,
        reconciled,
      });
      setData(next);
      setError(null);
    } catch (cause) {
      setError(errorText(cause));
    } finally {
      setBusy(false);
    }
  };

  const squared = data !== null && data.difference.minor === 0;
  const steps = it.reconciliation.steps;

  return (
    <Procedura
      embedded
      title={it.reconciliation.title}
      question={it.reconciliation.question}
      steps={steps}
      current={step}
      onBack={() => setStep((value) => Math.max(0, value - 1))}
      onContinue={() => {
        if (step === 0) {
          void applyStatement();
          return;
        }
        setStep((value) => Math.min(steps.length - 1, value + 1));
      }}
    >
      {error && (
        <p className="mb-4 border border-neg/30 bg-neg-soft px-3 py-2 text-[12px] text-neg" role="alert">
          {it.reconciliation.error}: {error}
        </p>
      )}

      {step === 0 && (
        <div className="grid gap-4">
          <label className="block">
            <span className="label">{it.reconciliation.account}</span>
            <select
              className="field mt-1"
              aria-label={it.reconciliation.account}
              value={accountId}
              disabled={busy || accounts.length === 0}
              onChange={(event) => {
                setAccountId(event.target.value);
                setStatementMinor(null);
                setStatementText("");
              }}
            >
              {accounts.map((entry) => (
                <option key={entry.id} value={entry.id}>
                  {entry.name}
                </option>
              ))}
            </select>
          </label>
          <label className="block">
            <span className="label">{it.reconciliation.statement}</span>
            <input
              className="field mt-1 tnum"
              aria-label={it.reconciliation.statement}
              value={statementText}
              inputMode="decimal"
              disabled={busy}
              onChange={(event) => setStatementText(event.target.value)}
              aria-describedby="reconciliation-statement-hint"
            />
          </label>
          <p id="reconciliation-statement-hint" className="text-[12px] text-muted">
            {it.reconciliation.statementHint}
          </p>
          {data && (
            <p className="flex items-baseline gap-2 text-[13px]" data-reconciliation-ready="1">
              <span className="text-muted">{it.reconciliation.book}</span>
              <Money value={data.book_balance} privacy={privacy} tone="signed" />
            </p>
          )}
          {busy && !data && <p className="text-[12px] text-muted">{it.reconciliation.loading}</p>}
        </div>
      )}

      {step === 1 && (
        <div>
          {busy && <p className="mb-3 text-[12px] text-muted">{it.reconciliation.loading}</p>}
          {data && (
            <>
              <dl className="mb-4 grid gap-3 sm:grid-cols-2 xl:grid-cols-4">
                {[
                  { key: it.reconciliation.opening, value: data.opening },
                  { key: it.reconciliation.movements, value: data.movements },
                  { key: it.reconciliation.reconciled, value: data.reconciled },
                  { key: it.reconciliation.statementShort, value: data.statement },
                ].map((entry) => (
                  <div key={entry.key} className="border-t border-line pt-2">
                    <dt className="label">{entry.key}</dt>
                    <dd className="mt-1">
                      <Money value={entry.value} privacy={privacy} tone="signed" />
                    </dd>
                  </div>
                ))}
              </dl>
              <p
                className="mb-4 flex flex-wrap items-baseline gap-2"
                data-difference={privacy ? undefined : data.difference.text}
              >
                <span className="label">{it.reconciliation.difference}</span>
                <Money
                  value={data.difference}
                  privacy={privacy}
                  tone="signed"
                  className="font-serif text-[20px]"
                />
                <span className="text-[12px] text-muted">
                  {squared ? it.reconciliation.squared : it.reconciliation.remaining}
                </span>
              </p>

              {data.rows.length === 0 ? (
                <p className="text-[13px] text-muted">{it.reconciliation.empty}</p>
              ) : (
                <>
                  <div className="mb-2 flex flex-wrap gap-2">
                    <button
                      type="button"
                      className="btn h-8 text-[12px]"
                      disabled={busy}
                      onClick={() => void mark(data.rows.map((row) => row.id), true)}
                    >
                      {it.reconciliation.markAll}
                    </button>
                    <button
                      type="button"
                      className="btn h-8 text-[12px]"
                      disabled={busy}
                      onClick={() => void mark(data.rows.map((row) => row.id), false)}
                    >
                      {it.reconciliation.clearAll}
                    </button>
                  </div>
                  <table className="grid" aria-label={it.reconciliation.rows}>
                    <thead>
                      <tr>
                        <th style={{ width: 64 }}>{it.reconciliation.mark}</th>
                        <th>{it.reconciliation.date}</th>
                        <th>{it.reconciliation.payee}</th>
                        <th>{it.reconciliation.memo}</th>
                        <th className="text-right">{it.reconciliation.amount}</th>
                      </tr>
                    </thead>
                    <tbody>
                      {data.rows.map((row) => (
                        <tr key={row.posting_id}>
                          <td>
                            <input
                              type="checkbox"
                              checked={row.status === "reconciled"}
                              disabled={busy}
                              aria-label={`${it.reconciliation.markAria}: ${row.payee || row.memo || row.date}`}
                              onChange={(event) => void mark([row.id], event.target.checked)}
                            />
                          </td>
                          <td className="tnum text-[12px] text-ink-2">{formatDate(row.date)}</td>
                          <td className="max-w-[190px] truncate text-[13px]">{row.payee || "—"}</td>
                          <td className="max-w-[260px] truncate text-[12px] text-muted">
                            {row.memo}
                          </td>
                          <td className="text-right">
                            <Money
                              value={row.amount}
                              privacy={privacy}
                              tone="signed"
                              className="text-[13px]"
                            />
                          </td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </>
              )}
            </>
          )}
        </div>
      )}

      {step === 2 && (
        <div className="grid gap-4">
          <p className="flex flex-wrap items-baseline gap-2">
            <span className="label">{it.reconciliation.difference}</span>
            {data && (
              <Money
                value={data.difference}
                privacy={privacy}
                tone="signed"
                className="font-serif text-[32px]"
              />
            )}
          </p>
          <p className="text-[14px]">
            {squared ? it.reconciliation.squared : it.reconciliation.remaining}
          </p>
          <p className="text-[12px] text-muted">{it.reconciliation.closingHint}</p>
          {data && (
            <dl className="grid gap-3 sm:grid-cols-2 xl:grid-cols-3">
              {[
                { key: it.reconciliation.book, value: data.book_balance },
                { key: it.reconciliation.statementShort, value: data.statement },
                { key: it.reconciliation.reconciled, value: data.reconciled },
              ].map((entry) => (
                <div key={entry.key} className="border-t border-line pt-2">
                  <dt className="label">{entry.key}</dt>
                  <dd className="mt-1">
                    <Money value={entry.value} privacy={privacy} tone="signed" />
                  </dd>
                </div>
              ))}
            </dl>
          )}
        </div>
      )}
    </Procedura>
  );
}
