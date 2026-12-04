import type { InvoiceDto } from "../bindings.specta";
import { formatDate } from "../lib/format";
import { it, tr } from "../lib/i18n";
import { Money } from "./Money";

/** Partite di fatturazione: stato derivato dal motore, importi e incasso. */
export function InvoiceTable({
  invoices,
  privacy,
  onPay,
  disabled = false,
}: {
  invoices: InvoiceDto[];
  privacy: boolean;
  onPay?: (id: string) => void;
  disabled?: boolean;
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
              <th scope="col" className="py-2 pr-3 font-560">
                {it.billing.status}
              </th>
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
              return (
                <tr key={invoice.id} className="hairline align-top">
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
                  <td className="whitespace-nowrap py-2.5 pr-3">
                    <span className={`font-560 ${tone}`}>{badge}</span>
                    {invoice.status === "overdue" && (
                      <span className="block text-[10px] text-muted">
                        {tr("{n} giorni di ritardo", { n: invoice.days_overdue })}
                      </span>
                    )}
                  </td>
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
