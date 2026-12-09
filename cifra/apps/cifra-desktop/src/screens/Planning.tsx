import type { ScreenProps } from "../App";
import { Card, Stat } from "../components/Card";
import { Progress } from "../components/Charts";
import { Icon } from "../components/Icons";
import { Money } from "../components/Money";
import { MonteCarloPanel } from "../components/MonteCarloPanel";
import { formatDate, formatPercentText } from "../lib/format";
import { it, tr } from "../lib/i18n";

export function Planning({ bundle, privacy }: ScreenProps) {
  const planning = bundle.planning;

  return (
    <div className="grid grid-cols-12 gap-4">
      <Card className="col-span-12 xl:col-span-7" title={it.planning.fire} hint={it.planning.fireHint}>
        <div className="flex flex-wrap items-end gap-10">
          <Stat label={it.planning.target} value={<Money value={planning.fire_number} privacy={privacy} />} />
          <Stat label={it.planning.fireProgress} value={<span className="hero-figure">{formatPercentText(planning.fire_progress)}</span>} />
        </div>
        <div className="mt-5">
          <Progress
            ratio={Number(planning.fire_progress.replace(",", ".").replace("%", "")) / 100}
            label={tr("Copertura del numero FIRE")}
          />
        </div>
        <div className="hairline mt-5 grid grid-cols-2 gap-6 pt-4">
          <div>
            <div className="label">{it.planning.emergency}</div>
            <div className="hero-figure mt-1 text-[28px]">
              {planning.emergency_months} <span className="text-[16px] text-muted">{it.planning.months}</span>
            </div>
            <p className="mt-1 text-[11px] text-muted">{it.planning.emergencyHint}</p>
          </div>
          <div>
            <div className="label">{tr("Riserva consigliata (6 mesi)")}</div>
            <div className="mt-2">
              <Money value={planning.emergency_target} privacy={privacy} className="text-[15px]" />
            </div>
            <p className="mt-1 text-[11px] text-muted">{tr("Sei mesi di spese essenziali, calcolati dal motore.")}</p>
          </div>
        </div>
        <p className="mt-5 flex items-start gap-1.5 text-[11px] leading-relaxed text-muted">
          <Icon name="alert" size={13} />
          {it.planning.disclaimer}
        </p>
      </Card>

      <Card className="col-span-12 xl:col-span-5" title={it.planning.goals}>
        {planning.goals.length === 0 ? (
          <p className="py-8 text-center text-[13px] text-muted">{tr("Nessun obiettivo registrato.")}</p>
        ) : (
          <ul className="space-y-5">
            {planning.goals.map((goal) => (
              <li key={goal.id}>
                <div className="flex items-baseline justify-between gap-3">
                  <span className="text-[13px] font-560">{goal.name}</span>
                  <span className="tnum text-[12px] text-muted">{privacy ? "•••••" : formatPercentText(goal.progress)}</span>
                </div>
                <div className="mt-1.5">
                  <Progress
                    ratio={Number(goal.progress.replace(",", ".").replace("%", "")) / 100}
                    label={`${tr("Avanzamento {name}", { name: goal.name })}`}
                  />
                </div>
                <div className="mt-1.5 flex flex-wrap items-baseline justify-between gapx-3 gap-y-1 text-[11px] text-muted">
                  <span>
                    <Money value={goal.allocated} privacy={privacy} /> / <Money value={goal.target} privacy={privacy} />
                  </span>
                  <span>
                    {it.planning.gap}: <Money value={goal.gap} privacy={privacy} />
                  </span>
                </div>
                <div className="mt-1 flex justify-between text-[11px] text-muted">
                  <span>
                    {it.planning.monthlySaving}: <Money value={goal.monthly} privacy={privacy} />
                  </span>
                  <span>
                    {it.planning.dueOn} {formatDate(goal.target_on)} ·{" "}
                    {goal.months_left === 1
                      ? tr("1 mese")
                      : tr("{n} mesi", { n: goal.months_left })}
                  </span>
                </div>
              </li>
            ))}
          </ul>
        )}
      </Card>

      <Card className="col-span-12" title={it.planning.loans} hint={tr("Ammortamento alla francese, ricalcolato dal motore")}>
        {planning.loans.length === 0 ? (
          <p className="py-8 text-center text-[13px] text-muted">{it.planning.noLoans}</p>
        ) : (
          <div className="space-y-8">
            {planning.loans.map((loan) => (
              <div key={loan.id}>
                <div className="flex flex-wrap items-end justify-between gap-4">
                  <div>
                    <h3 className="text-[15px] font-semibold">{loan.name}</h3>
                    <p className="text-[12px] text-muted">
                      {tr(loan.kind_label)} ·{" "}
                      {loan.months === 1 ? tr("1 rata") : tr("{n} rate", { n: loan.months })}
                    </p>
                  </div>
                  <div className="flex flex-wrap gap-8">
                    <div>
                      <div className="label">{it.planning.payment}</div>
                      <div className="tnum mt-1 text-[15px]">
                        <Money value={loan.payment} privacy={privacy} />
                      </div>
                    </div>
                    <div>
                      <div className="label">{it.planning.rate}</div>
                      <div className="tnum mt-1 text-[15px]">{loan.rate}</div>
                    </div>
                    <div>
                      <div className="label">{it.planning.residual}</div>
                      <div className="tnum mt-1 text-[15px]">
                        <Money value={loan.remaining_balance} privacy={privacy} />
                      </div>
                    </div>
                    <div>
                      <div className="label">{tr("Interessi totali")}</div>
                      <div className="tnum mt-1 text-[15px]">
                        <Money value={loan.total_interest} privacy={privacy} />
                      </div>
                    </div>
                  </div>
                </div>
                <div className="mt-4">
                  <div className="mb-2 flex items-center justify-between text-[11px] text-muted">
                    <span>
                      {tr("Rate pagate: {paid} / {total}", {
                        paid: loan.paid_installments,
                        total: loan.months,
                      })}
                    </span>
                    <span>{it.planning.installments}</span>
                  </div>
                  <table className="grid" aria-label={tr("Prime rate di {name}", { name: loan.name })}>
                    <thead>
                      <tr>
                        <th>#</th>
                        <th>{tr("Scadenza")}</th>
                        <th className="text-right">{tr("Rata")}</th>
                        <th className="text-right">{tr("Interessi")}</th>
                        <th className="text-right">{tr("Capitale")}</th>
                        <th className="text-right">{tr("Debito residuo")}</th>
                      </tr>
                    </thead>
                    <tbody>
                      {loan.first_installments.map((installment) => (
                        <tr key={installment.index}>
                          <td className="tnum text-[12px] text-muted">{installment.index}</td>
                          <td className="tnum text-[12px]">{formatDate(installment.due_on)}</td>
                          <td className="text-right">
                            <Money value={installment.payment} privacy={privacy} className="text-[12px]" />
                          </td>
                          <td className="text-right">
                            <Money value={installment.interest} privacy={privacy} className="text-[12px] text-ink-2" />
                          </td>
                          <td className="text-right">
                            <Money value={installment.principal} privacy={privacy} className="text-[12px] text-ink-2" />
                          </td>
                          <td className="text-right">
                            <Money value={installment.balance} privacy={privacy} className="text-[12px]" />
                          </td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              </div>
            ))}
          </div>
        )}
      </Card>

      <MonteCarloPanel bundle={bundle} privacy={privacy} />
    </div>
  );
}
