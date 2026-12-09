import type { ScreenProps } from "../App";
import { Tavola } from "../components/EditorialTemplates";
import { Money } from "../components/Money";
import { formatDate } from "../lib/format";
import { tr } from "../lib/i18n";

/** I gruppi della pagina CNT-1. Il totale di gruppo arriverà dal motore. */
const GROUPS = [
  { kind: "asset", title: "Liquidità e risparmio" },
  { kind: "security", title: "Strumenti finanziari" },
  { kind: "liability", title: "Debiti" },
] as const;

export function Accounts({ bundle, period, privacy }: ScreenProps) {
  const overview = period.overview;
  const groups = GROUPS.map((group) => ({
    ...group,
    accounts: bundle.accounts.filter((account) => account.kind === group.kind),
  }));

  return (
    <Tavola
      embedded
      title={tr("Conti")}
      question={tr("Dove sono i miei soldi, conto per conto?")}
      period={`${formatDate(overview.period_start)} – ${formatDate(overview.period_end)}`}
      margin={
        <>
          <h2>{tr("Come si legge")}</h2>
          <p>{tr("Ogni saldo è quello del motore alla fine del periodo scelto, nella valuta del conto.")}</p>
          <p>{tr("La controvalore in {currency} compare solo per i conti in un'altra valuta.", { currency: overview.base })}</p>
          <p>{tr("I conti tecnici di entrate, uscite e patrimonio iniziale restano fuori da questo elenco.")}</p>
        </>
      }
    >
      <section className="ed-story-section">
        <h2>{tr("Patrimonio netto")}</h2>
        <p className="ed-hero tnum">
          <Money value={overview.net_worth.net} privacy={privacy} />
        </p>
        <p>{tr("Attività meno passività, calcolato dal motore sul periodo scelto.")}</p>
      </section>

      {groups.map((group) => (
        <section className="ed-story-section" key={group.kind}>
          <h2>{tr(group.title)}</h2>
          {group.accounts.length === 0 ? (
            <p>{tr("Nessun conto in questo gruppo.")}</p>
          ) : (
            <table className="ed-lines">
              <caption className="sr-only">{tr(group.title)}</caption>
              <thead>
                <tr>
                  <th scope="col">{tr("Conto")}</th>
                  <th scope="col">{tr("Valuta")}</th>
                  <th scope="col">{tr("Saldo")}</th>
                </tr>
              </thead>
              <tbody>
                {group.accounts.map((account) => (
                  <tr key={account.id}>
                    <th scope="row">
                      <span className="ed-leader">{account.name}</span>
                    </th>
                    <td>{account.currency}</td>
                    <td>
                      <Money value={account.balance} privacy={privacy} tone="signed" />
                      {account.converted_balance && account.currency !== overview.base && (
                        <span className="block text-[11px] text-muted">
                          <Money value={account.converted_balance} privacy={privacy} />
                        </span>
                      )}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
        </section>
      ))}
    </Tavola>
  );
}
