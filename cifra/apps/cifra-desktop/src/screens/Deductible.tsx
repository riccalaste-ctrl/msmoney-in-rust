import { useEffect, useState } from "react";
import type { ScreenProps } from "../App";
import type { DeductibleDto, DeductibleLineDto } from "../bindings.specta";
import { Icon } from "../components/Icons";
import { Registro } from "../components/EditorialTemplates";
import { runDeductible, runDeductibleClear, runDeductibleSet } from "../lib/backend";
import { formatDate, formatMoney, formatNumber } from "../lib/format";
import { tr } from "../lib/i18n";
import { DEDUCIBILI_PIENO, DEDUCIBILI_VUOTO } from "./DeductibleFixtures";

/** Tag ammessi, nell'ordine del catalogo del motore. */
export const DEDUCTIBLE_TAGS: { key: string; label: string }[] = [
  { key: "health", label: "Spese sanitarie" },
  { key: "mortgage_interest", label: "Interessi mutuo prima casa" },
  { key: "insurance", label: "Premi assicurativi" },
  { key: "pension", label: "Previdenza complementare" },
  { key: "other", label: "Altro onere da verificare" },
];

function todayYear(): number {
  return new Date().getFullYear();
}

function money(minor: number): string {
  return formatMoney(minor, "EUR");
}

function recognized(line: DeductibleLineDto): string {
  if (line.tag === null) return "—";
  if (line.recognized_minor === null) return tr("non stimato");
  return money(line.recognized_minor);
}

/**
 * Spese detraibili e deducibili (FIS-5, template T2 `Registro`).
 *
 * I tag vivono nell'archivio (migrazione v22). Il prospetto lo calcola il
 * motore con le regole verificate di «Regole in vigore»: una regola senza
 * fonte riconosce zero, non un numero inventato.
 */
export function DeductibleView({
  data,
  year,
  busy = false,
  ready = true,
  error = null,
  asOf,
  onYear,
  onTag,
  onClear,
  onRetry,
  embedded = true,
}: {
  data: DeductibleDto | null;
  year: number;
  busy?: boolean;
  ready?: boolean;
  error?: string | null;
  asOf: string;
  onYear?: (next: number) => void;
  onTag?: (entryId: string, tag: string) => void;
  onClear?: (entryId: string) => void;
  onRetry?: () => void;
  embedded?: boolean;
}) {
  const lines = data?.lines ?? [];
  const groups = data?.groups ?? [];
  const years = data && data.years.length > 0 ? data.years : [year];
  return (
    <div
      data-deductible-ready={ready ? "1" : "0"}
      data-deductible-busy={busy ? "1" : "0"}
      data-deductible-year={String(data?.year ?? year)}
      data-deductible-lines={String(lines.length)}
      data-deductible-tagged={String(data?.tagged_count ?? 0)}
      data-deductible-untagged={String(data?.untagged_count ?? 0)}
      data-deductible-spent={String(data?.spent_total_minor ?? 0)}
      data-deductible-recognized={String(data?.recognized_total_minor ?? 0)}
      data-deductible-groups={String(groups.length)}
    >
      <Registro
        embedded={embedded}
        title={tr("Spese detraibili e deducibili")}
        question={tr("Sto tenendo traccia di ciò che posso detrarre?")}
        period={formatDate(asOf)}
        filters={
          <div className="flex flex-wrap items-center gap-2 text-[12px] text-muted">
            <label className="flex items-center gap-2">
              <span>{tr("Anno d'imposta")}</span>
              <select
                className="field h-8 text-[12px]"
                value={String(data?.year ?? year)}
                onChange={(event) => onYear?.(Number(event.target.value))}
                aria-label={tr("Anno d'imposta")}
                data-deductible-year-select={String(data?.year ?? year)}
              >
                {years.map((value) => (
                  <option key={value} value={String(value)}>
                    {value}
                  </option>
                ))}
              </select>
            </label>
            <span data-deductible-tagged-filter="1">
              {tr("{tagged} taggati · {untagged} senza tag", {
                tagged: formatNumber(data?.tagged_count ?? 0, undefined, 0),
                untagged: formatNumber(data?.untagged_count ?? 0, undefined, 0),
              })}
            </span>
          </div>
        }
        grid={
          <div className="grid gap-6">
            {error && (
              <p className="text-[12px] text-neg" role="alert" data-deductible-error={error}>
                {tr("Prospetto non disponibile: {message}", { message: error })}{" "}
                {onRetry && (
                  <button
                    type="button"
                    className="btn btn-ghost h-7 px-2 text-[11px]"
                    onClick={onRetry}
                    data-deductible-retry="1"
                  >
                    {tr("Riprova")}
                  </button>
                )}
              </p>
            )}
            {busy && !data && (
              <p className="py-8 text-center text-[13px] text-muted" data-deductible-loading="1">
                {tr("Lettura dei movimenti…")}
              </p>
            )}

            {data && lines.length === 0 ? (
              <p className="py-6 text-center text-[13px] text-muted" data-deductible-empty="1">
                {tr(
                  "Nessun movimento registrato nel {year}: senza movimenti non c'è niente da taggare.",
                  { year: String(data.year) },
                )}
              </p>
            ) : (
              <section aria-label={tr("Movimenti dell'anno")} className="grid gap-2">
                <h2 className="text-[14px] font-560">{tr("Movimenti dell'anno")}</h2>
                <div
                  className="overflow-auto"
                  role="region"
                  aria-label={tr("Movimenti dell'anno")}
                  tabIndex={0}
                >
                  <table className="w-full border-collapse text-[12px]">
                    <caption className="sr-only">{tr("Movimenti dell'anno")}</caption>
                    <thead>
                      <tr className="text-left text-[10px] uppercase tracking-wide text-muted">
                        <th scope="col" className="py-2 pr-3 font-560">
                          {tr("Data")}
                        </th>
                        <th scope="col" className="py-2 pr-3 font-560">
                          {tr("Movimento")}
                        </th>
                        <th scope="col" className="py-2 pr-3 text-right font-560">
                          {tr("Importo")}
                        </th>
                        <th scope="col" className="py-2 pr-3 font-560">
                          {tr("Tag")}
                        </th>
                        <th scope="col" className="py-2 pl-3 text-right font-560">
                          {tr("Importo riconosciuto")}
                        </th>
                      </tr>
                    </thead>
                    <tbody>
                      {lines.map((line) => (
                        <tr
                          key={line.entry_id}
                          data-deductible-line={line.entry_id}
                          data-deductible-line-tag={line.tag ?? ""}
                          data-deductible-line-recognized={String(line.recognized_minor ?? "")}
                        >
                          <td className="tnum py-2 pr-3 align-top">{line.date}</td>
                          <th scope="row" className="py-2 pr-3 text-left font-normal">
                            {line.title}
                          </th>
                          <td className="tnum py-2 pr-3 text-right align-top">
                            {money(line.amount_minor)}
                          </td>
                          <td className="py-2 pr-3 align-top">
                            <div className="w-[190px]">
                            <select
                              className="field h-7 text-[11px]"
                              value={line.tag ?? ""}
                              aria-label={tr("Tag di «{title}»", { title: line.title })}
                              data-deductible-select={line.entry_id}
                              onChange={(event) => {
                                const next = event.target.value;
                                if (next === "") onClear?.(line.entry_id);
                                else onTag?.(line.entry_id, next);
                              }}
                            >
                              <option value="">{tr("Senza tag")}</option>
                              {DEDUCTIBLE_TAGS.map((tag) => (
                                <option key={tag.key} value={tag.key}>
                                  {tr(tag.label)}
                                </option>
                              ))}
                            </select>
                            </div>
                          </td>
                          <td className="tnum py-2 pl-3 text-right align-top">
                            {recognized(line)}
                          </td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              </section>
            )}

            <section aria-label={tr("Prospetto per la dichiarazione")} className="grid gap-2 border-t border-line pt-4">
              <h2 className="text-[14px] font-560">{tr("Prospetto per la dichiarazione")}</h2>
              {groups.length === 0 ? (
                <p className="text-[12px] text-muted" data-deductible-no-groups="1">
                  {tr("Nessun movimento ha un tag: scegline uno nella colonna «Tag».")}
                </p>
              ) : (
                <div
                  className="overflow-auto"
                  role="region"
                  aria-label={tr("Prospetto per la dichiarazione")}
                  tabIndex={0}
                >
                  <table className="w-full border-collapse text-[12px]">
                    <caption className="sr-only">{tr("Prospetto per la dichiarazione")}</caption>
                    <thead>
                      <tr className="text-left text-[10px] uppercase tracking-wide text-muted">
                        <th scope="col" className="py-2 pr-3 font-560">
                          {tr("Voce")}
                        </th>
                        <th scope="col" className="py-2 pr-3 text-right font-560">
                          {tr("Speso")}
                        </th>
                        <th scope="col" className="py-2 pr-3 font-560">
                          {tr("Regola")}
                        </th>
                        <th scope="col" className="py-2 pr-3 text-right font-560">
                          {tr("Riconosciuto")}
                        </th>
                        <th scope="col" className="py-2 pl-3 font-560">
                          {tr("Fonte")}
                        </th>
                      </tr>
                    </thead>
                    <tbody>
                      {groups.map((group) => (
                        <tr
                          key={group.tag}
                          data-deductible-group={group.tag}
                          data-deductible-group-kind={group.kind}
                          data-deductible-group-recognized={String(group.recognized_minor ?? "")}
                        >
                          <th scope="row" className="py-2 pr-3 text-left font-normal">
                            <span className="block">{tr(group.label)}</span>
                            <span className="tnum text-[11px] text-muted">
                              {tr("{n} movimenti", { n: formatNumber(group.count, undefined, 0) })}
                              {group.rigo ? ` · ${tr("rigo {rigo}", { rigo: group.rigo })}` : ""}
                            </span>
                          </th>
                          <td className="tnum py-2 pr-3 text-right align-top">
                            {money(group.spent_minor)}
                          </td>
                          <td className="py-2 pr-3 align-top text-muted">{tr(group.rule_label)}</td>
                          <td className="tnum py-2 pr-3 text-right align-top">
                            {group.recognized_minor === null
                              ? tr("non stimato")
                              : money(group.recognized_minor)}
                          </td>
                          <td className="py-2 pl-3 align-top text-[11px] text-muted">
                            {group.source}
                          </td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              )}
            </section>

            <section aria-label={tr("Come si legge")} className="grid gap-2 border-t border-line pt-4">
              <h2 className="text-[14px] font-560">{tr("Come si legge")}</h2>
              <p className="text-[12px] leading-relaxed text-muted" data-deductible-rule="1">
                {data?.rule ?? ""}
              </p>
              {data && data.missing.length > 0 && (
                <ul className="list-disc pl-5 text-[12px] leading-relaxed text-muted">
                  {data.missing.map((line) => (
                    <li key={line} data-deductible-missing-line={line}>
                      {line}
                    </li>
                  ))}
                </ul>
              )}
              <p
                className="flex items-start gap-2 text-[12px] leading-relaxed text-ink-2"
                data-deductible-banner="1"
              >
                <Icon name="alert" size={14} />
                <span>
                  {tr(
                    "Il tag resta nell'archivio locale e finisce nel registro delle modifiche: nessun dato esce dalla macchina.",
                  )}
                </span>
              </p>
            </section>
          </div>
        }
        status={
          <div className="flex flex-wrap items-baseline gap-x-4 gap-y-1 text-[11px] text-muted">
            <span data-deductible-total-spent="1">
              {tr("Speso con tag: {amount}", { amount: money(data?.spent_total_minor ?? 0) })}
            </span>
            <span data-deductible-total-recognized="1">
              {tr("Riconosciuto dalle regole: {amount}", {
                amount: money(data?.recognized_total_minor ?? 0),
              })}
            </span>
            <span>{tr("Le deduzioni non sono detrazioni: il prospetto non calcola il risparmio.")}</span>
          </div>
        }
      />
    </div>
  );
}

/** Pagina live: legge e scrive i tag dell'archivio. */
export function Deductible({ privacy }: ScreenProps) {
  const asOf = new Date().toISOString().slice(0, 10);
  const [year, setYear] = useState(todayYear());
  const [data, setData] = useState<DeductibleDto | null>(null);
  const [busy, setBusy] = useState(false);
  const [ready, setReady] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [attempt, setAttempt] = useState(0);
  void privacy;

  useEffect(() => {
    let cancelled = false;
    setBusy(true);
    runDeductible({ year })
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
  }, [year, attempt]);

  const apply = (action: Promise<DeductibleDto>) => {
    setBusy(true);
    action
      .then((report) => {
        setData(report);
        setError(null);
        setReady(true);
        if (report.years.length > 0 && !report.years.includes(year)) setYear(report.years[0]!);
      })
      .catch((cause: unknown) => {
        setError(cause instanceof Error ? cause.message : tr("Operazione non riuscita."));
      })
      .finally(() => setBusy(false));
  };

  return (
    <DeductibleView
      data={data}
      year={year}
      busy={busy}
      ready={ready}
      error={error}
      asOf={asOf}
      onYear={setYear}
      onTag={(entryId, tag) => apply(runDeductibleSet({ year, entry_id: entryId, tag, note: "" }))}
      onClear={(entryId) => apply(runDeductibleClear({ year, entry_id: entryId }))}
      onRetry={() => setAttempt((value) => value + 1)}
    />
  );
}

/** Anteprima su fixture (storie Ladle, test SSR, matrice visiva). */
export function DeductiblePreview({
  data,
  privacy = false,
}: {
  data: DeductibleDto;
  privacy?: boolean;
}) {
  void privacy;
  return (
    <DeductibleView
      data={data}
      year={data.year}
      asOf="10/12/2026"
      embedded={false}
      onYear={() => undefined}
      onTag={() => undefined}
      onClear={() => undefined}
    />
  );
}

export { DEDUCIBILI_PIENO, DEDUCIBILI_VUOTO };
