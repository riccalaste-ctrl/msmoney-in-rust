import { useEffect, useState } from "react";

import type { ScreenProps } from "../App";
import type { ExpensesDto } from "../bindings.specta";
import { Tavola } from "../components/EditorialTemplates";
import { Money } from "../components/Money";
import { expenses } from "../lib/backend";
import { formatMonthYear, formatNumber } from "../lib/format";
import { it } from "../lib/i18n";

function errorText(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

/**
 * FLU-3 — Uscite, template T1.
 *
 * Categorie, essenziali vs discrezionali, fisse vs variabili e beneficiari
 * arrivano da `expenses`; l'interfaccia mostra soltanto.
 */
export function Expenses({ period, privacy }: ScreenProps) {
  const [data, setData] = useState<ExpensesDto | null>(null);
  const [ready, setReady] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    // Finestra di 12 mesi: con un solo mese nessuna spesa può essere «fissa»
    // e la ripartizione fisse/variabili sarebbe sempre zero.
    void expenses({ end: period.end, months: 12 })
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
        setReady(true);
      });
    return () => {
      cancelled = true;
    };
  }, [period.end]);

  const categories = data?.categories ?? [];
  const payees = data?.payees ?? [];
  const summary = data
    ? [
        { key: "essential", label: it.expenses.essentialTotal, value: data.essential_total },
        { key: "discretionary", label: it.expenses.discretionaryTotal, value: data.discretionary_total },
        { key: "fixed", label: it.expenses.fixedTotal, value: data.fixed_total },
        { key: "variable", label: it.expenses.variableTotal, value: data.variable_total },
      ]
    : [];

  return (
    <Tavola
      embedded
      title={it.expenses.title}
      question={it.expenses.question}
      period={`${formatMonthYear(data?.start ?? period.start)} – ${formatMonthYear(data?.end ?? period.end)} · ${formatNumber(categories.length)} ${it.expenses.categories.toLowerCase()}`}
    >
      <div
        data-expenses-ready={ready ? "1" : "0"}
        data-expenses-start={data?.start ?? period.start}
        data-expenses-end={data?.end ?? period.end}
        data-expenses-months={data?.months ?? 12}
        className="grid max-h-[calc(100vh-290px)] content-start gap-5 overflow-auto pr-1"
        role="region"
        aria-label={it.expenses.title}
        tabIndex={0}
      >
        {error && (
          <p role="alert" className="text-[12px] text-neg">
            {error}
          </p>
        )}

        <section aria-label={it.expenses.total} className="grid gap-2">
          <div className="flex flex-wrap items-baseline justify-between gap-2">
            <h2 className="text-[14px] font-560">{it.expenses.total}</h2>
            <span className="tnum text-[13px] font-560">
              {data ? <Money value={data.total} privacy={privacy} /> : "—"}
            </span>
          </div>
          <dl className="grid gap-1 text-[12px] sm:grid-cols-2" data-expenses-summary>
            {summary.map((item) => (
              <div
                key={item.key}
                data-expense-total={item.key}
                className="flex items-baseline justify-between gap-3 border-b border-line/60 py-1"
              >
                <dt className="text-muted">{item.label}</dt>
                <dd className="tnum">
                  <Money value={item.value} privacy={privacy} />
                </dd>
              </div>
            ))}
          </dl>
          {data && (
            <p className="text-[11px] text-muted" data-expenses-rule>
              {it.expenses.rule}: {data.fixed_rule}
            </p>
          )}
        </section>

        <section aria-label={it.expenses.categories} className="grid gap-2">
          <div>
            <h3 className="text-[14px] font-560">{it.expenses.categories}</h3>
            <p className="text-[11px] text-muted">{it.expenses.categoriesHint}</p>
          </div>
          <div className="overflow-auto rounded-[9px] border border-line">
            <table className="grid w-full" aria-label={it.expenses.categories}>
              <thead>
                <tr>
                  <th>{it.expenses.category}</th>
                  <th>{it.expenses.behavior}</th>
                  <th>{it.expenses.essential}</th>
                  <th className="text-right">{it.expenses.entries}</th>
                  <th className="text-right">{it.expenses.total}</th>
                </tr>
              </thead>
              <tbody>
                {categories.map((category) => (
                  <tr
                    key={category.id}
                    data-expense-category={category.id}
                    data-essential={category.essential ? "1" : "0"}
                    data-fixed={category.fixed ? "1" : "0"}
                    data-active={category.active_months}
                  >
                    <td className="text-[12px] font-560">{category.name}</td>
                    <td className="text-[12px]" data-behavior={category.behavior}>
                      {category.behavior_label} · {formatNumber(category.active_months)}/
                      {formatNumber(category.months)}
                    </td>
                    <td className="text-[12px]">
                      {category.essential ? it.expenses.essential : it.expenses.discretionary}
                    </td>
                    <td className="tnum text-right text-[12px]">
                      {formatNumber(category.entries)}
                    </td>
                    <td className="tnum text-right text-[12px]">
                      <Money value={category.total} privacy={privacy} />
                    </td>
                  </tr>
                ))}
                {ready && categories.length === 0 && (
                  <tr>
                    <td colSpan={5} className="text-[12px] text-muted">
                      {it.expenses.empty}
                    </td>
                  </tr>
                )}
              </tbody>
            </table>
          </div>
        </section>

        <section aria-label={it.expenses.payees} className="grid gap-2">
          <div>
            <h3 className="text-[14px] font-560">{it.expenses.payees}</h3>
            <p className="text-[11px] text-muted">{it.expenses.payeesHint}</p>
          </div>
          <div className="overflow-auto rounded-[9px] border border-line">
            <table className="grid w-full" aria-label={it.expenses.payees}>
              <thead>
                <tr>
                  <th>{it.expenses.payee}</th>
                  <th className="text-right">{it.expenses.entries}</th>
                  <th className="text-right">{it.expenses.total}</th>
                </tr>
              </thead>
              <tbody>
                {payees.map((payee) => (
                  <tr key={payee.id} data-expense-payee={payee.id}>
                    <td className="text-[12px] font-560">{payee.name}</td>
                    <td className="tnum text-right text-[12px]">
                      {formatNumber(payee.entries)}
                    </td>
                    <td className="tnum text-right text-[12px]">
                      <Money value={payee.total} privacy={privacy} />
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </section>
      </div>
      <footer className="ed-status">
        <span className="text-[11px] text-muted">{it.expenses.statusNote}</span>
      </footer>
    </Tavola>
  );
}
