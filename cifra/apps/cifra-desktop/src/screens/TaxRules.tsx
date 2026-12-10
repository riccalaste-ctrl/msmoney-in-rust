import { useEffect, useState } from "react";
import type { ScreenProps } from "../App";
import type { TaxRulesDto } from "../bindings.specta";
import { Icon } from "../components/Icons";
import { Rendiconto } from "../components/EditorialTemplates";
import { runTaxRules } from "../lib/backend";
import { formatDate, formatNumber } from "../lib/format";
import { tr } from "../lib/i18n";
import { REGOLE_IN_VIGORE } from "./TaxRulesFixtures";

function todayIso(): string {
  const now = new Date();
  const month = String(now.getMonth() + 1).padStart(2, "0");
  const day = String(now.getDate()).padStart(2, "0");
  return `${now.getFullYear()}-${month}-${day}`;
}

/**
 * Regole in vigore (FIS-7, template T5 `Rendiconto`).
 *
 * Il catalogo arriva dal motore (`cifra-plan::tax_rules`): ogni numero ha la
 * fonte ufficiale e la sua data accanto. La pagina non calcola imposte.
 */
export function TaxRulesView({
  data,
  busy = false,
  ready = true,
  error = null,
  asOf,
  onRetry,
  embedded = true,
}: {
  data: TaxRulesDto | null;
  busy?: boolean;
  ready?: boolean;
  error?: string | null;
  asOf: string;
  onRetry?: () => void;
  embedded?: boolean;
}) {
  const groups = data?.groups ?? [];
  return (
    <div
      data-tax-rules-ready={ready ? "1" : "0"}
      data-tax-rules-busy={busy ? "1" : "0"}
      data-tax-rules-total={String(data?.total ?? 0)}
      data-tax-rules-groups={String(groups.length)}
      data-tax-rules-years={(data?.years ?? []).join(",")}
    >
      <Rendiconto
        embedded={embedded}
        title={tr("Regole in vigore")}
        question={tr("Su quali regole si basano questi numeri?")}
        period={formatDate(asOf)}
        notes={
          <div className="grid gap-3">
            <p className="text-[12px] leading-relaxed text-muted" data-tax-rules-rule="1">
              {data?.rule ?? ""}
            </p>
            {data && data.missing.length > 0 && (
              <ul className="list-disc pl-5 text-[12px] leading-relaxed text-muted">
                {data.missing.map((line) => (
                  <li key={line} data-tax-rules-missing-line={line}>
                    {line}
                  </li>
                ))}
              </ul>
            )}
            <p
              className="flex items-start gap-2 text-[12px] leading-relaxed text-ink-2"
              data-tax-rules-banner="1"
            >
              <Icon name="alert" size={14} />
              <span>
                {tr(
                  "Le fonti sono pagine istituzionali: Cifra le cita e non le scarica. Nessun dato esce dalla macchina.",
                )}
              </span>
            </p>
          </div>
        }
        margin={
          <div className="grid gap-2 text-[12px] text-muted">
            <span data-tax-rules-count="1">
              {tr("{n} regole in catalogo", {
                n: formatNumber(data?.total ?? 0, undefined, 0),
              })}
            </span>
            <span>
              {tr("Anni d'imposta: {years}", {
                years: (data?.years ?? []).join(", "),
              })}
            </span>
            <span>{tr("Verifica: 10/12/2026, sulle pagine degli enti.")}</span>
          </div>
        }
      >
        {error && (
          <p className="mb-4 text-[12px] text-neg" role="alert" data-tax-rules-error={error}>
            {tr("Regole non disponibili: {message}", { message: error })}{" "}
            {onRetry && (
              <button
                type="button"
                className="btn btn-ghost h-7 px-2 text-[11px]"
                onClick={onRetry}
                data-tax-rules-retry="1"
              >
                {tr("Riprova")}
              </button>
            )}
          </p>
        )}
        {busy && !data && (
          <p className="py-8 text-center text-[13px] text-muted" data-tax-rules-loading="1">
            {tr("Lettura del catalogo…")}
          </p>
        )}
        <div className="grid gap-6">
          {groups.map((group) => (
            <section
              key={group.area}
              aria-label={group.label}
              className="grid gap-2"
              data-tax-rules-group={group.area}
              data-tax-rules-group-rows={group.rows.length}
            >
              <h2 className="text-[14px] font-560">
                {tr(group.label)}{" "}
                <span className="tnum text-[12px] text-muted">
                  {formatNumber(group.rows.length, undefined, 0)}
                </span>
              </h2>
              {group.rows.length === 0 ? (
                <p className="text-[12px] text-muted" data-tax-rules-group-empty={group.area}>
                  {tr("Nessuna regola verificata in quest'area: la pagina non la stima.")}
                </p>
              ) : (
                <div className="overflow-auto" role="region" aria-label={group.label} tabIndex={0}>
                  <table className="w-full border-collapse text-[12px]">
                    <caption className="sr-only">{group.label}</caption>
                    <thead>
                      <tr className="text-left text-[10px] uppercase tracking-wide text-muted">
                        <th scope="col" className="py-2 pr-3 font-560">
                          {tr("Regola")}
                        </th>
                        <th scope="col" className="py-2 pr-3 font-560">
                          {tr("Cosa dice")}
                        </th>
                        <th scope="col" className="py-2 pl-3 font-560">
                          {tr("Fonte")}
                        </th>
                      </tr>
                    </thead>
                    <tbody>
                      {group.rows.map((row) => (
                        <tr
                          key={row.title}
                          data-tax-rule={row.title}
                          data-tax-rule-year={row.year}
                        >
                          <th scope="row" className="py-2 pr-3 text-left align-top font-normal">
                            <span className="block">{row.title}</span>
                            <span className="tnum text-[11px] text-muted">{row.year}</span>
                          </th>
                          <td className="py-2 pr-3 align-top text-ink-2">{row.detail}</td>
                          <td className="py-2 pl-3 align-top text-muted">
                            <span className="block" data-tax-rule-source={row.source}>
                              {row.source}
                            </span>
                            <span className="tnum text-[11px]">
                              {tr("fonte consultata il {date}", {
                                date: formatDate(row.source_date),
                              })}
                            </span>
                          </td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              )}
            </section>
          ))}
        </div>
      </Rendiconto>
    </div>
  );
}

/** Pagina live: legge il catalogo dal motore. */
export function TaxRules({ privacy }: ScreenProps) {
  const asOf = todayIso();
  const [data, setData] = useState<TaxRulesDto | null>(null);
  const [busy, setBusy] = useState(false);
  const [ready, setReady] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [attempt, setAttempt] = useState(0);
  void privacy;

  useEffect(() => {
    let cancelled = false;
    setBusy(true);
    runTaxRules({ as_of: asOf })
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
    <TaxRulesView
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
export function TaxRulesPreview({ data, privacy = false }: { data: TaxRulesDto; privacy?: boolean }) {
  void privacy;
  // La storia su fixture non vive dentro la shell: la pagina porta il suo <main>.
  return <TaxRulesView data={data} asOf="10/12/2026" embedded={false} />;
}

export { REGOLE_IN_VIGORE };
