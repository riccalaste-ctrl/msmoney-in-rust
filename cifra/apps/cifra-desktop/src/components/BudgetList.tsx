import type { BudgetLineDto } from "../bindings/BudgetLineDto";
import { formatMoney, formatPercentText } from "../lib/format";
import { tr } from "../lib/i18n";
import { Progress } from "./Charts";
import { Money, signed } from "./Money";

/** Budget del periodo: spesa, disponibilità, riporto e avviso di sforamento. */
export function BudgetList({
  budgets,
  privacy,
  compact = false,
}: {
  budgets: BudgetLineDto[];
  privacy: boolean;
  compact?: boolean;
}) {
  return (
    <ul className={compact ? "space-y-2.5" : "space-y-3.5"}>
      {budgets.map((budget) => {
        const ratio =
          budget.available.minor > 0
            ? Math.min(1, budget.spent.minor / budget.available.minor)
            : budget.spent.minor > 0
              ? 1
              : 0;
        const tone = budget.over ? "neg" : ratio > 0.85 ? "warn" : "brand";
        const remaining = privacy
          ? "•••••"
          : formatMoney(Math.abs(budget.remaining.minor), budget.remaining.currency);
        const alert = budget.over
          ? tr("Sforato di {amount}", { amount: remaining })
          : ratio > 0.85
            ? tr("Vicino al limite: restano {amount}", { amount: remaining })
            : tr("Restano {amount}", { amount: remaining });
        if (compact) {
          return (
            <li key={budget.category_id}>
              <div className="mb-0.5 flex items-baseline justify-between gap-2 text-[12px]">
                <span className="flex min-w-0 items-baseline gap-1.5">
                  <span className="truncate">{budget.name}</span>
                  <span className="shrink-0 text-[10px] text-muted">
                    {budget.months === 1 ? tr("Mensile") : tr("Annuale")}
                  </span>
                </span>
                <span className={`tnum shrink-0 ${budget.over ? "text-neg" : "text-muted"}`}>
                  {privacy ? "•••••" : formatPercentText(budget.usage)}
                </span>
              </div>
              <Progress ratio={ratio} tone={tone} label={`${tr("Budget")} ${budget.name}`} />
              <div className="mt-0.5 flex items-baseline justify-between gap-2 text-[10px] text-muted">
                <span className="tnum">
                  <Money value={budget.spent} privacy={privacy} /> /{" "}
                  <span className="sr-only">{tr("Disponibile")} </span>
                  <Money value={budget.available} privacy={privacy} />
                </span>
                <span
                  className={`shrink-0 ${budget.over ? "text-neg" : ratio > 0.85 ? "text-warn" : "text-muted"}`}
                >
                  {alert}
                </span>
              </div>
              {budget.carry.minor !== 0 && (
                <div className="text-[10px] text-muted">
                  {tr("Riporto")}{" "}
                  <span
                    className={`tnum ${budget.carry.minor > 0 ? "text-pos" : "text-neg"}`}
                  >
                    {signed(budget.carry, privacy)}
                  </span>
                </div>
              )}
            </li>
          );
        }
        return (
          <li key={budget.category_id}>
            <div className="mb-1 flex items-baseline justify-between gap-2 text-[12px]">
              <span className="truncate">{budget.name}</span>
              <span className={`tnum ${budget.over ? "text-neg" : "text-muted"}`}>
                {privacy ? "•••••" : formatPercentText(budget.usage)}
              </span>
            </div>
            <Progress ratio={ratio} tone={tone} label={`${tr("Budget")} ${budget.name}`} />
            <div className="mt-1 flex justify-between text-[10px] text-muted">
              <Money value={budget.spent} privacy={privacy} />
              <span>
                <span className="sr-only">{tr("Disponibile")} </span>
                <Money value={budget.available} privacy={privacy} />
              </span>
            </div>
            <div className="mt-1 flex items-center justify-between gap-2 text-[10px]">
              <span className="chip">{budget.months === 1 ? tr("Mensile") : tr("Annuale")}</span>
              <span
                className={
                  budget.over ? "text-neg" : ratio > 0.85 ? "text-warn" : "text-muted"
                }
              >
                {alert}
              </span>
            </div>
            {budget.carry.minor !== 0 && (
              <div className="mt-0.5 text-[10px] text-muted">
                {tr("Riporto")}{" "}
                <span
                  className={`tnum ${budget.carry.minor > 0 ? "text-pos" : "text-neg"}`}
                >
                  {signed(budget.carry, privacy)}
                </span>
              </div>
            )}
          </li>
        );
      })}
    </ul>
  );
}
