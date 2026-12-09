import { useEffect, useState } from "react";

import type { ScreenProps } from "../App";
import type { CategoriesOverviewDto } from "../bindings.specta";
import { Registro } from "../components/EditorialTemplates";
import { Money } from "../components/Money";
import { categoriesOverview, categoryEssential, categoryTag } from "../lib/backend";
import { formatMonthYear, formatNumber } from "../lib/format";
import { it } from "../lib/i18n";

/** Testo dell'errore, senza inventare messaggi che il motore non ha dato. */
function errorText(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

/**
 * CNT-7 — Categorie e tag, template T2.
 *
 * Albero, movimenti, totali per categoria e per tag, suggerimenti e stato
 * essenziale arrivano tutti da `categories/overview`. Assegnazione dei tag e
 * marcatura essenziale passano dal motore; qui non si somma nulla.
 */
export function Categories({ bundle, period, privacy }: ScreenProps) {
  // Come Regole e Beneficiari: si legge tutto l'archivio del motore.
  const archiveStart = bundle.periods[bundle.periods.length - 1]?.start ?? period.start;
  const [data, setData] = useState<CategoriesOverviewDto | null>(null);
  const [query, setQuery] = useState("");
  const [tagName, setTagName] = useState("");
  const [target, setTarget] = useState("");
  const [busy, setBusy] = useState(false);
  const [ready, setReady] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    setBusy(true);
    void categoriesOverview({ start: archiveStart, end: period.end })
      .then((next) => {
        if (cancelled) return;
        setData(next);
        setTarget((current) => current || next.rows[0]?.id || "");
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

  const apply = async (action: () => Promise<CategoriesOverviewDto>, done: string) => {
    setBusy(true);
    setError(null);
    setNotice(null);
    try {
      setData(await action());
      setNotice(done);
    } catch (cause) {
      setError(errorText(cause));
    } finally {
      setBusy(false);
    }
  };

  const toggleEssential = (id: string, name: string, essential: boolean) =>
    apply(
      () =>
        categoryEssential({
          category_id: id,
          essential: !essential,
          start: archiveStart,
          end: period.end,
        }),
      it.categories.essentialSaved
        .replace("{name}", name)
        .replace("{state}", essential ? it.categories.essentialOff : it.categories.essentialOn),
    );

  const assign = () => {
    const name = tagName.trim();
    if (!target || !name) return;
    const category = data?.rows.find((row) => row.id === target);
    void apply(
      () =>
        categoryTag({
          category_id: target,
          tag_name: name,
          assigned: true,
          start: archiveStart,
          end: period.end,
        }),
      it.categories.tagSaved.replace("{tag}", name).replace("{name}", category?.name ?? ""),
    ).then(() => setTagName(""));
  };

  const remove = (categoryId: string, categoryName: string, tag: string) =>
    apply(
      () =>
        categoryTag({
          category_id: categoryId,
          tag_name: tag,
          assigned: false,
          start: archiveStart,
          end: period.end,
        }),
      it.categories.tagRemoved.replace("{tag}", tag).replace("{name}", categoryName),
    );

  const rows = (data?.rows ?? []).filter((row) =>
    row.name.toLowerCase().includes(query.trim().toLowerCase()),
  );
  const tags = data?.tags ?? [];
  const hints = data?.hints ?? [];

  return (
    <Registro
      embedded
      title={it.categories.title}
      question={it.categories.question}
      period={`${formatMonthYear(period.start)} · ${formatNumber(data?.rows.length ?? 0)} ${it.categories.count}`}
      filters={
        <div className="grid gap-3">
          <div className="flex flex-wrap items-center gap-2">
            <input
              className="field min-w-[240px] flex-1"
              aria-label={it.categories.search}
              placeholder={it.categories.search}
              value={query}
              onChange={(event) => setQuery(event.target.value)}
            />
            <span className="text-[11px] text-muted tnum">
              {formatNumber(rows.length)} / {formatNumber(data?.rows.length ?? 0)}
            </span>
          </div>
          <div
            className="rounded-[9px] border border-line px-3 py-2"
            role="group"
            aria-label={it.categories.tagPanel}
          >
            <div className="text-[12px] font-560">{it.categories.tagPanel}</div>
            <div className="mt-2 flex flex-wrap items-end gap-2">
              <label className="text-[11px] text-muted">
                {it.categories.assignCategory}
                <select
                  className="field mt-1 w-full min-w-[180px]"
                  aria-label={it.categories.assignCategory}
                  value={target}
                  onChange={(event) => setTarget(event.target.value)}
                >
                  {(data?.rows ?? []).map((row) => (
                    <option key={row.id} value={row.id}>
                      {row.name}
                    </option>
                  ))}
                </select>
              </label>
              <label className="text-[11px] text-muted">
                {it.categories.tagName}
                <input
                  className="field mt-1 w-full min-w-[160px]"
                  aria-label={it.categories.tagName}
                  placeholder={it.categories.tagHint}
                  value={tagName}
                  onChange={(event) => setTagName(event.target.value)}
                />
              </label>
              <button
                type="button"
                className="btn btn-primary h-8 text-[11px]"
                disabled={busy || !target || tagName.trim().length === 0}
                onClick={assign}
              >
                {it.categories.assign}
              </button>
            </div>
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
          <div className="rounded-[9px] border border-line px-3 py-2" aria-label={it.categories.hintsTitle}>
            <div className="text-[12px] font-560">{it.categories.hintsTitle}</div>
            {hints.length === 0 ? (
              <p className="mt-1 text-[11px] text-muted">{it.categories.hintsNone}</p>
            ) : (
              <ul className="mt-1 grid gap-1">
                {hints.map((hint) => (
                  <li key={`${hint.kind}-${hint.label}`} className="text-[11px] text-muted" data-hint={hint.kind}>
                    {hint.label}
                  </li>
                ))}
              </ul>
            )}
          </div>
          {tags.length > 0 && (
            <div className="rounded-[9px] border border-line px-3 py-2" aria-label={it.categories.summaryTitle}>
              <div className="text-[12px] font-560">{it.categories.summaryTitle}</div>
              <ul className="mt-1 grid gap-1">
                {tags.map((tag) => (
                  <li key={tag.id} className="flex flex-wrap items-center gap-2 text-[11px]" data-tag-total={tag.name}>
                    <span className="font-560">{tag.name}</span>
                    <span className="text-muted tnum">
                      {formatNumber(tag.categories)} {it.categories.tagCategories} ·{" "}
                      {formatNumber(tag.entries)} {it.categories.entries}
                    </span>
                    <span className="tnum ml-auto">
                      <Money value={tag.total} privacy={privacy} />
                    </span>
                  </li>
                ))}
              </ul>
            </div>
          )}
        </div>
      }
      grid={
        <div
          className="h-full min-h-0 overflow-auto"
          role="region"
          aria-label={it.categories.list}
          tabIndex={0}
          data-categories-ready={ready ? "1" : "0"}
        >
          <table className="grid w-full" aria-label={it.categories.list}>
            <thead>
              <tr>
                <th>{it.categories.name}</th>
                <th>{it.categories.kind}</th>
                <th>{it.categories.entries}</th>
                <th>{it.categories.total}</th>
                <th>{it.categories.essential}</th>
                <th>{it.categories.tags}</th>
              </tr>
            </thead>
            <tbody>
              {rows.map((row) => (
                <tr
                  key={row.id}
                  data-category-id={row.id}
                  data-essential={row.essential ? "1" : "0"}
                  data-tags={row.tags.length}
                >
                  <td className="text-[12px] font-560">
                    {row.parent_id ? <span className="text-muted">↳ </span> : null}
                    {row.name}
                  </td>
                  <td className="text-[12px] text-muted">{row.kind_label}</td>
                  <td className="tnum text-[12px]">{formatNumber(row.entries)}</td>
                  <td className="tnum text-[12px]">
                    <Money value={row.total} privacy={privacy} />
                  </td>
                  <td className="text-[12px]">
                    <button
                      type="button"
                      className="btn h-7 text-[11px]"
                      disabled={busy}
                      onClick={() => void toggleEssential(row.id, row.name, row.essential)}
                    >
                      {row.essential ? it.categories.essential : it.categories.discretionary}
                      <span className="sr-only">
                        {" "}
                        {(row.essential
                          ? it.categories.markDiscretionary
                          : it.categories.markEssential
                        ).replace("{name}", row.name)}
                      </span>
                    </button>
                  </td>
                  <td className="text-[12px]">
                    {row.tags.length === 0 ? (
                      <span className="text-muted">{it.categories.noTags}</span>
                    ) : (
                      <span className="flex flex-wrap items-center gap-1">
                        {row.tags.map((tag) => (
                          <span
                            key={tag.id}
                            className="chip inline-flex items-center gap-1"
                            data-tag={tag.name}
                          >
                            {tag.name}
                            <button
                              type="button"
                              disabled={busy}
                              onClick={() => void remove(row.id, row.name, tag.name)}
                            >
                              ×
                              <span className="sr-only">
                                {" "}
                                {it.categories.removeTag
                                  .replace("{tag}", tag.name)
                                  .replace("{name}", row.name)}
                              </span>
                            </button>
                          </span>
                        ))}
                      </span>
                    )}
                  </td>
                </tr>
              ))}
              {ready && rows.length === 0 && (
                <tr>
                  <td colSpan={6} className="text-[12px] text-muted">
                    {query.trim() ? it.categories.noMatch : it.categories.empty}
                  </td>
                </tr>
              )}
            </tbody>
          </table>
        </div>
      }
      status={
        <div className="flex flex-wrap items-center justify-between gap-2 text-[11px] text-muted">
          <span>{it.categories.statusNote}</span>
          <span className="tnum">
            {formatNumber(data?.rows.length ?? 0)} {it.categories.count} ·{" "}
            {formatNumber(tags.length)} {it.categories.tags} · {formatNumber(hints.length)}{" "}
            {hints.length === 1 ? it.categories.hintsOne : it.categories.hintsCount}
          </span>
        </div>
      }
    />
  );
}
