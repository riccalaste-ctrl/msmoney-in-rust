import { useEffect, useState } from "react";

import type { ScreenProps } from "../App";
import type { CategoryRuleDto, RuleInputDto, RuleTestsDto } from "../bindings.specta";
import { Registro } from "../components/EditorialTemplates";
import { Money } from "../components/Money";
import { deleteRule, listRules, parseAmountInput, ruleTests, saveRule } from "../lib/backend";
import { formatDate, formatMonthYear, formatNumber } from "../lib/format";
import { it } from "../lib/i18n";

/** Testo dell'errore, senza inventare messaggi che il motore non ha dato. */
function errorText(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

const KINDS = ["contains", "starts_with", "exact"] as const;

function emptyRule(bundle: ScreenProps["bundle"]): RuleInputDto {
  // Si parte da una categoria di uscita: è il caso normale delle regole.
  const category = bundle.categories.find((item) => item.kind === "expense") ?? bundle.categories[0];
  return {
    id: null,
    priority: 10,
    kind: "contains",
    pattern: "",
    category_id: category?.id ?? "",
    min_minor: null,
    max_minor: null,
    enabled: true,
  };
}

function toInput(rule: CategoryRuleDto): RuleInputDto {
  return {
    id: rule.id,
    priority: rule.priority,
    kind: rule.kind,
    pattern: rule.pattern,
    category_id: rule.category_id,
    min_minor: rule.min_minor,
    max_minor: rule.max_minor,
    enabled: rule.enabled,
  };
}

function amountText(minor: number, currency: string): string {
  return formatNumber(minor / 100, undefined, 2) + ` ${currency}`;
}

/** Limiti della regola, detti come stanno: solo dove il motore li ha messi. */
function bounds(min: number | null, max: number | null, currency: string): string {
  if (min !== null && max !== null) {
    return ` · ${it.rules.between} ${amountText(min, currency)} ${it.rules.and} ${amountText(max, currency)}`;
  }
  if (min !== null) return ` · ${it.rules.from} ${amountText(min, currency)}`;
  if (max !== null) return ` · ${it.rules.upTo} ${amountText(max, currency)}`;
  return "";
}

/**
 * CNT-5 — Regole, template T2.
 *
 * Le regole sono deterministiche e spiegabili: l'elenco, l'ordine di
 * applicazione, l'esito su ogni movimento reale e i conteggi arrivano dal
 * motore (`rules`, `rules/tests`). Qui non si valuta nessuna regola.
 */
export function Rules({ bundle,   period, privacy }: ScreenProps) {
  const currency = bundle.state.base_currency;
  // Il test guarda tutto l'archivio: dal periodo più vecchio che il motore
  // conosce fino alla fine del periodo scelto in testata.
  const archiveStart =
    bundle.periods[bundle.periods.length - 1]?.start ?? period.start;
  const [rules, setRules] = useState<CategoryRuleDto[]>([]);
  const [tests, setTests] = useState<RuleTestsDto | null>(null);
  const [draft, setDraft] = useState<RuleInputDto>(() => emptyRule(bundle));
  const [minText, setMinText] = useState("");
  const [maxText, setMaxText] = useState("");
  const [busy, setBusy] = useState(false);
  // Finché il motore non risponde non si dichiara «nessuna regola».
  const [ready, setReady] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  const resetDraft = () => {
    setDraft(emptyRule(bundle));
    setMinText("");
    setMaxText("");
  };

  // La pagina nasce sui dati dimostrativi e poi riceve l'archivio del motore:
  // una categoria rimasta indietro non deve restare appesa a un id che non c'è.
  useEffect(() => {
    if (bundle.categories.some((category) => category.id === draft.category_id)) return;
    setDraft((current) => ({ ...current, category_id: emptyRule(bundle).category_id }));
  }, [bundle, draft.category_id]);

  useEffect(() => {
    let cancelled = false;
    setBusy(true);
    void Promise.all([
      listRules(),
      ruleTests({ start: archiveStart, end: period.end, limit: 40 }),
    ])
      .then(([nextRules, nextTests]) => {
        if (cancelled) return;
        setRules(nextRules);
        setTests(nextTests);
        setError(null);
      })
      .catch((cause: unknown) => {
        if (cancelled) return;
        setRules([]);
        setTests(null);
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

  const refresh = async () => {
    const [nextRules, nextTests] = await Promise.all([
      listRules(),
      ruleTests({ start: archiveStart, end: period.end, limit: 40 }),
    ]);
    setRules(nextRules);
    setTests(nextTests);
  };

  /** Importi minimo e massimo: li interpreta il motore, non questa pagina. */
  const amountMinor = async (text: string): Promise<number | null> => {
    if (!text.trim()) return null;
    const money = await parseAmountInput({ text, currency });
    return money.minor;
  };

  const submit = async () => {
    setBusy(true);
    setError(null);
    setNotice(null);
    try {
      const min = await amountMinor(minText);
      const max = await amountMinor(maxText);
      await saveRule({ ...draft, min_minor: min, max_minor: max });
      await refresh();
      resetDraft();
      setNotice(draft.id ? it.rules.updated : it.rules.saved);
    } catch (cause) {
      setError(errorText(cause));
    } finally {
      setBusy(false);
    }
  };

  const remove = async (rule: CategoryRuleDto) => {
    setBusy(true);
    setError(null);
    setNotice(null);
    try {
      await deleteRule(rule.id);
      await refresh();
      if (draft.id === rule.id) resetDraft();
      setNotice(it.rules.removed);
    } catch (cause) {
      setError(errorText(cause));
    } finally {
      setBusy(false);
    }
  };

  const startEdit = (rule: CategoryRuleDto) => {
    setDraft(toInput(rule));
    setMinText(rule.min_minor === null ? "" : formatNumber(rule.min_minor / 100, undefined, 2));
    setMaxText(rule.max_minor === null ? "" : formatNumber(rule.max_minor / 100, undefined, 2));
    setNotice(null);
    setError(null);
  };

  const categories = bundle.categories.filter(
    (category) => category.kind === "expense" || category.kind === "income",
  );

  return (
    <Registro
      embedded
      title={it.rules.title}
      question={it.rules.question}
      period={`${formatMonthYear(period.start)} · ${formatNumber(rules.length)} ${it.rules.count}`}
      filters={
        <div className="grid gap-3">
          <div className="grid gap-2 md:grid-cols-[minmax(0,1.6fr)_repeat(2,minmax(0,1fr))_minmax(0,0.7fr)]">
            <label className="block text-[11px] text-muted">
              {it.rules.pattern}
              <input
                className="field mt-1 w-full"
                aria-label={it.rules.pattern}
                value={draft.pattern}
                placeholder={it.rules.patternHint}
                onChange={(event) => setDraft({ ...draft, pattern: event.target.value })}
              />
            </label>
            <label className="block text-[11px] text-muted">
              {it.rules.kind}
              <select
                className="field mt-1 w-full"
                aria-label={it.rules.kind}
                value={draft.kind}
                onChange={(event) => setDraft({ ...draft, kind: event.target.value })}
              >
                {KINDS.map((kind) => (
                  <option key={kind} value={kind}>
                    {it.rules.kinds[kind]}
                  </option>
                ))}
              </select>
            </label>
            <label className="block text-[11px] text-muted">
              {it.rules.category}
              <select
                className="field mt-1 w-full"
                aria-label={it.rules.category}
                value={draft.category_id}
                onChange={(event) => setDraft({ ...draft, category_id: event.target.value })}
              >
                {categories.map((category) => (
                  <option key={category.id} value={category.id}>
                    {category.name}
                  </option>
                ))}
              </select>
            </label>
            <label className="block text-[11px] text-muted">
              {it.rules.priority}
              <input
                className="field mt-1 w-full tnum"
                aria-label={it.rules.priority}
                inputMode="numeric"
                value={String(draft.priority)}
                onChange={(event) => {
                  const next = Number.parseInt(event.target.value.replace(/[^\d-]/g, ""), 10);
                  setDraft({ ...draft, priority: Number.isFinite(next) ? next : 0 });
                }}
              />
            </label>
          </div>
          <div className="flex flex-wrap items-end gap-3">
            <label className="block text-[11px] text-muted">
              {it.rules.min}
              <input
                className="field mt-1 w-[130px] tnum"
                aria-label={it.rules.min}
                inputMode="decimal"
                value={minText}
                placeholder={it.rules.amountHint}
                onChange={(event) => setMinText(event.target.value)}
              />
            </label>
            <label className="block text-[11px] text-muted">
              {it.rules.max}
              <input
                className="field mt-1 w-[130px] tnum"
                aria-label={it.rules.max}
                inputMode="decimal"
                value={maxText}
                placeholder={it.rules.amountHint}
                onChange={(event) => setMaxText(event.target.value)}
              />
            </label>
            <label className="flex items-center gap-2 pb-2 text-[12px]">
              <input
                type="checkbox"
                checked={draft.enabled}
                onChange={(event) => setDraft({ ...draft, enabled: event.target.checked })}
              />
              {it.rules.enabled}
            </label>
            <button
              type="button"
              className="btn btn-primary ml-auto h-9 text-[12px]"
              disabled={busy || !draft.pattern.trim() || !draft.category_id}
              onClick={() => void submit()}
            >
              {draft.id ? it.rules.updateAction : it.rules.saveAction}
            </button>
            <button
              type="button"
              className="btn h-9 text-[12px]"
              onClick={resetDraft}
              disabled={busy}
            >
              {it.rules.cancel}
            </button>
          </div>
          {notice && (
            <p role="status" className="text-[12px] text-pos">
              {notice}
            </p>
          )}
          {error && (
            <p role="alert" className="text-[12px] text-neg">
              {error}
            </p>
          )}
        </div>
      }
      grid={
        <div
          className="grid h-full min-h-0 gap-4 overflow-auto pr-1 lg:grid-cols-[minmax(0,0.9fr)_minmax(0,1.1fr)]"
          data-rules-ready={ready ? "1" : "0"}
          role="region"
          aria-label={it.rules.title}
          tabIndex={0}
        >
          <section className="panel p-4" aria-label={it.rules.list}>
            <h2 className="text-[13px] font-560">{it.rules.list}</h2>
            <p className="mt-1 text-[11px] text-muted">{it.rules.orderHint}</p>
            {!ready ? (
              <p className="mt-3 text-[12px] text-muted">{it.rules.loading}</p>
            ) : rules.length === 0 ? (
              <p className="mt-3 text-[12px] text-muted">{it.rules.listEmpty}</p>
            ) : (
              <ul className="mt-3 divide-y divide-line">
                {rules.map((rule) => (
                  <li
                    key={rule.id}
                    className="flex flex-wrap items-center gap-2 py-2"
                    data-rule-id={rule.id}
                    data-priority={rule.priority}
                  >
                    <span className="chip tnum">{formatNumber(rule.priority)}</span>
                    <div className="min-w-0 flex-1">
                      <div className="truncate text-[12px] font-560">
                        {it.rules.kinds[rule.kind as (typeof KINDS)[number]] ?? rule.kind} «
                        {rule.pattern}»
                      </div>
                      <div className="mt-0.5 text-[11px] text-muted">
                        {it.rules.leads} {rule.category_name}
                        {bounds(rule.min_minor, rule.max_minor, currency)}
                        {rule.enabled ? "" : ` · ${it.rules.disabled}`}
                      </div>
                    </div>
                    <button
                      type="button"
                      className="btn h-7 px-2 text-[11px]"
                      onClick={() => startEdit(rule)}
                      disabled={busy}
                    >
                      {it.rules.edit}
                    </button>
                    <button
                      type="button"
                      className="btn h-7 px-2 text-[11px] text-neg"
                      onClick={() => void remove(rule)}
                      disabled={busy}
                    >
                      {it.rules.remove}
                    </button>
                  </li>
                ))}
              </ul>
            )}
          </section>

          <section className="panel p-4" aria-label={it.rules.testTitle}>
            <h2 className="text-[13px] font-560">{it.rules.testTitle}</h2>
            <p className="mt-1 text-[11px] text-muted">{it.rules.testHint}</p>
            <div
              className="mt-3 grid gap-3 sm:grid-cols-3"
              data-tested={tests?.tested ?? 0}
              data-matched={tests?.matched ?? 0}
              data-unmatched={tests?.unmatched ?? 0}
            >
              <div>
                <div className="text-[11px] uppercase tracking-wide text-muted">
                  {it.rules.tested}
                </div>
                <div className="tnum text-[20px] font-560">{formatNumber(tests?.tested ?? 0)}</div>
              </div>
              <div>
                <div className="text-[11px] uppercase tracking-wide text-muted">
                  {it.rules.matched}
                </div>
                <div className="tnum text-[20px] font-560">{formatNumber(tests?.matched ?? 0)}</div>
              </div>
              <div>
                <div className="text-[11px] uppercase tracking-wide text-muted">
                  {it.rules.unmatched}
                </div>
                <div className="tnum text-[20px] font-560">
                  {formatNumber(tests?.unmatched ?? 0)}
                </div>
              </div>
            </div>

            <div className="mt-4">
              <div className="text-[12px] font-560">{it.rules.hits}</div>
              <div className="mt-2 overflow-auto rounded-[8px] border border-line">
                <table className="grid" aria-label={it.rules.hits}>
                  <thead>
                    <tr>
                      <th>{it.rules.ruleColumn}</th>
                      <th>{it.rules.category}</th>
                      <th>{it.rules.hitColumn}</th>
                    </tr>
                  </thead>
                  <tbody>
                    {(tests?.hits ?? []).map((hit) => (
                      <tr key={hit.rule_id} data-hit-rule={hit.rule_id} data-hits={hit.count}>
                        <td className="max-w-[280px] truncate text-[12px]">{hit.explanation}</td>
                        <td className="text-[12px]">{hit.category_name}</td>
                        <td className="tnum text-[12px]">{formatNumber(hit.count)}</td>
                      </tr>
                    ))}
                    {(tests?.hits.length ?? 0) === 0 && (
                      <tr>
                        <td colSpan={3} className="text-[12px] text-muted">
                          {it.rules.hitsEmpty}
                        </td>
                      </tr>
                    )}
                  </tbody>
                </table>
              </div>
            </div>

            <div className="mt-4">
              <div className="text-[12px] font-560">{it.rules.rows}</div>
              <div className="mt-2 overflow-auto rounded-[8px] border border-line">
                <table className="grid" aria-label={it.rules.rows}>
                  <thead>
                    <tr>
                      <th>{it.rules.date}</th>
                      <th>{it.rules.description}</th>
                      <th>{it.rules.amount}</th>
                      <th>{it.rules.currentCategory}</th>
                      <th>{it.rules.reason}</th>
                    </tr>
                  </thead>
                  <tbody>
                    {(tests?.rows ?? []).map((row) => (
                      <tr key={row.entry_id} data-entry-id={row.entry_id}>
                        <td className="tnum text-[12px] text-muted">{formatDate(row.date)}</td>
                        <td className="max-w-[220px] truncate text-[12px]">{row.description}</td>
                        <td className="tnum text-[12px]">
                          <Money value={row.amount} privacy={privacy} tone="signed" />
                        </td>
                        <td className="text-[12px]">{row.category}</td>
                        <td className="text-[12px]">
                          {row.explanation ? (
                            <>
                              {row.explanation} · {it.rules.proposes} {row.suggested_category}
                            </>
                          ) : (
                            <span className="text-muted">{it.rules.noRule}</span>
                          )}
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            </div>
          </section>
        </div>
      }
      status={
        <div className="flex flex-wrap items-center justify-between gap-2 text-[11px] text-muted">
          <span>{it.rules.statusNote}</span>
          <span className="tnum">
            {formatNumber(tests?.tested ?? 0)} {it.rules.tested.toLowerCase()}
          </span>
        </div>
      }
    />
  );
}
