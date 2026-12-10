import type { InvoiceDto, MoneyDto } from "../bindings.specta";
import { formatDate } from "../lib/format";
import { it, tr } from "../lib/i18n";
import { Money } from "./Money";

/**
 * Riga di fatturazione. I campi opzionali arrivano dal motore quando la
 * tabella è usata dal registro Documenti: `paid_amount` e `residual` sono
 * valori calcolati in Rust, mai somme in TypeScript; `activity` è il flag
 * di appartenenza all'attività.
 */
export type InvoiceRow = InvoiceDto & {
  paid_amount?: MoneyDto;
  residual?: MoneyDto;
  activity?: boolean;
};

/** Partite di fatturazione: stato derivato dal motore, importi e incasso. */
export function InvoiceTable({
  invoices,
  privacy,
  onPay,
  disabled = false,
  showAmounts = false,
  showActivity = false,
  selected,
  onToggleSelect,
  rowAttributes,
}: {
  invoices: InvoiceRow[];
  privacy: boolean;
  onPay?: (id: string) => void;
  disabled?: boolean;
  /** Mostra le colonne Incassato e Residuo (valori del motore). */
  showAmounts?: boolean;
  /** Mostra la colonna Attività (flag del motore). */
  showActivity?: boolean;
  /** ID delle righe selezionate (selezione per conteggio, mai per somme). */
  selected?: ReadonlySet<string>;
  onToggleSelect?: (id: string) => void;
  /** Attributi data-* per riga, per i test (id → attributi). */
  rowAttributes?: (invoice: InvoiceRow) => Record<string, string>;
}) {
  if (invoices.length === 0) {
    return <p className="py-8 text-center text-[13px] text-muted">{it.billing.empty}</p>;
  }
  return (
    <div className="scroll-contained overflow-x-clip">
      <div
        className="min-w-0 overflow-x-auto"
        role="region"
        aria-label={it.billing.invoices}
        tabIndex={0}
      >
        <table className="w-full border-collapse text-[12px]">
          <caption className="sr-only">{it.billing.invoices}</caption>
          <thead>
            <tr className="text-left text-[10px] uppercase tracking-wide text-muted">
              {onToggleSelect && (
                <th scope="col" className="py-2 pr-3 font-560">
                  <span className="sr-only">{it.documents.actions}</span>
                </th>
              )}
              <th scope="col" className="py-2 pr-3 font-560">
                {it.billing.number}
              </th>
              <th scope="col" className="py-2 pr-3 font-560">
                {it.billing.customer}
              </th>
              <th scope="col" className="py-2 pr-3 font-560">
                {it.billing.description}
              </th>
              <th scope="col" className="py-2 pr-3 font-560">
                {it.billing.issuedOn}
              </th>
              <th scope="col" className="py-2 pr-3 font-560">
                {it.billing.dueOn}
              </th>
              <th scope="col" className="py-2 pr-3 text-right font-560">
                {it.billing.amount}
              </th>
              {showAmounts && (
                <>
                  <th scope="col" className="py-2 pr-3 text-right font-560">
                    {it.documents.collected}
                  </th>
                  <th scope="col" className="py-2 pr-3 text-right font-560">
                    {it.documents.residual}
                  </th>
                </>
              )}
              <th scope="col" className="py-2 pr-3 font-560">
                {it.billing.status}
              </th>
              {showActivity && (
                <th scope="col" className="py-2 pr-3 font-560">
                  {it.documents.activity}
                </th>
              )}
              <th scope="col" className="py-2 text-right font-560">
                <span className="sr-only">{it.billing.actions}</span>
              </th>
            </tr>
          </thead>
          <tbody>
            {invoices.map((invoice) => {
              const badge =
                invoice.status === "paid"
                  ? it.billing.statusPaid
                  : invoice.status === "overdue"
                    ? it.billing.statusOverdue
                    : it.billing.statusOpen;
              const tone =
                invoice.status === "paid"
                  ? "text-pos"
                  : invoice.status === "overdue"
                    ? "text-neg"
                    : "text-ink-2";
              const attrs = rowAttributes?.(invoice) ?? {};
              return (
                <tr key={invoice.id} className="hairline align-top" {...attrs}>
                  {onToggleSelect && (
                    <td className="py-2.5 pr-3">
                      <input
                        type="checkbox"
                        checked={selected?.has(invoice.id) ?? false}
                        onChange={() => onToggleSelect(invoice.id)}
                        aria-label={tr("Seleziona la fattura {number}", {
                          number: invoice.number,
                        })}
                      />
                    </td>
                  )}
                  <td className="tnum whitespace-nowrap py-2.5 pr-3">{invoice.number}</td>
                  <td className="py-2.5 pr-3">{invoice.customer}</td>
                  <td className="py-2.5 pr-3 text-muted">{invoice.description}</td>
                  <td className="tnum whitespace-nowrap py-2.5 pr-3">
                    {formatDate(invoice.issued_on)}
                  </td>
                  <td className="tnum whitespace-nowrap py-2.5 pr-3">
                    {formatDate(invoice.due_on)}
                  </td>
                  <td className="tnum whitespace-nowrap py-2.5 pr-3 text-right">
                    <Money value={invoice.amount} privacy={privacy} />
                  </td>
                  {showAmounts && (
                    <>
                      <td className="tnum whitespace-nowrap py-2.5 pr-3 text-right">
                        <Money
                          value={invoice.paid_amount ?? { ...invoice.amount, minor: 0, text: "" }}
                          privacy={privacy}
                        />
                      </td>
                      <td className="tnum whitespace-nowrap py-2.5 pr-3 text-right">
                        <Money
                          value={invoice.residual ?? invoice.amount}
                          privacy={privacy}
                        />
                      </td>
                    </>
                  )}
                  <td className="whitespace-nowrap py-2.5 pr-3">
                    <span className={`font-560 ${tone}`}>{badge}</span>
                    {invoice.status === "overdue" && (
                      <span className="block text-[10px] text-muted">
                        {tr("{n} giorni di ritardo", { n: invoice.days_overdue })}
                      </span>
                    )}
                  </td>
                  {showActivity && (
                    <td className="whitespace-nowrap py-2.5 pr-3">
                      {invoice.activity ? it.documents.activityYes : it.documents.activityPersonal}
                    </td>
                  )}
                  <td className="whitespace-nowrap py-2.5 text-right">
                    {invoice.status !== "paid" && onPay && (
                      <button
                        type="button"
                        className="btn btn-ghost h-7 whitespace-nowrap px-2 text-[11px] text-brand"
                        onClick={() => onPay(invoice.id)}
                        disabled={disabled}
                      >
                        {it.billing.collect}
                      </button>
                    )}
                  </td>
                </tr>
              );
            })}
          </tbody>
        </table>
      </div>
    </div>
  );
}
