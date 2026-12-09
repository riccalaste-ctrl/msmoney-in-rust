import { useState } from "react";
import type { ScreenProps } from "../App";
import { Card, Stat } from "../components/Card";
import { CategoryBars, MonthlyBars } from "../components/Charts";
import { InsightList } from "../components/InsightList";
import { MifidAdequacyPanel } from "../components/MifidAdequacyPanel";
import { MifidReportPanel } from "../components/MifidReportPanel";
import { MifidYearsPanel } from "../components/MifidYearsPanel";
import { Money } from "../components/Money";
import { setInsightSilenced } from "../lib/backend";
import { formatMonthShort, formatMonthYear, formatPercentText } from "../lib/format";
import { it, tr } from "../lib/i18n";

export function Analysis({ bundle, period, privacy, section, onBundle }: ScreenProps) {
  const analysis = period.analysis;
  const mifidOnly = section === "mifid";
  const top = analysis.top_expenses.map((category) => ({
    id: category.id,
    name: category.name,
    minor: category.total.minor,
    text: category.total.text,
    currency: category.total.currency,
    share: 0,
  }));
  const [insightBusy, setInsightBusy] = useState(false);
  const [insightError, setInsightError] = useState<string | null>(null);

  async function changeInsight(id: string | null, silenced: boolean) {
    setInsightBusy(true);
    setInsightError(null);
    try {
      onBundle(await setInsightSilenced({ id, silenced }));
    } catch (cause) {
      setInsightError(
        cause instanceof Error
          ? cause.message
          : silenced
            ? it.insight.silenceError
            : it.insight.restoreError,
      );
    } finally {
      setInsightBusy(false);
    }
  }

  if (mifidOnly) {
    return (
      <div className="grid grid-cols-12 gap-4">
        <MifidYearsPanel asOf={period.end} privacy={privacy} />
        <MifidReportPanel
          year={Number(period.end.split("/")[2] ?? period.end.slice(0, 4))}
          fallback={period.performance}
          privacy={privacy}
          asOf={period.end}
        />
        <MifidAdequacyPanel bundle={bundle} period={period} privacy={privacy} />
      </div>
    );
  }

  return (
    <div className="grid grid-cols-12 gap-4">
      <Card
        className="col-span-12 xl:col-span-7"
        title={it.analysis.top}
        hint={formatMonthYear(period.start)}
      >
        {top.length === 0 ? (
          <p className="py-10 text-center text-[13px] text-muted">{it.analysis.empty}</p>
        ) : (
          <>
            <CategoryBars rows={top} privacy={privacy} currency={period.overview.base} />
            <details className="mt-4 rounded-lg border border-hairline px-3 py-2">
              <summary className="cursor-pointer text-[12px] text-ink-2">
                {it.analysis.topTable}
              </summary>
              <table className="mt-2 grid" aria-label={it.analysis.topTable}>
                <thead>
                  <tr>
                    <th>{it.analysis.category}</th>
                    <th className="text-right">{it.analysis.amount}</th>
                  </tr>
                </thead>
                <tbody>
                  {top.map((row) => (
                    <tr key={row.id}>
                      <td className="text-[12px]">{row.name}</td>
                      <td className="text-right">
                        <Money value={row} privacy={privacy} className="text-[12px]" />
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </details>
          </>
        )}
      </Card>

      <Card className="col-span-12 xl:col-span-5" title={it.analysis.savings} hint={tr("Risparmio sul reddito del periodo")}>
        <div className="grid grid-cols-2 gap-6">
          <Stat label={it.analysis.savings} value={<span className="hero-figure">{formatPercentText(analysis.savings_rate)}</span>} />
          <Stat label={it.analysis.average} value={<Money value={analysis.average_monthly_expenses} privacy={privacy} />} />
        </div>
        <div className="hairline mt-5 space-y-3 pt-4">
          <div className="flex items-center justify-between text-[13px]">
            <span className="text-ink-2">{it.analysis.essential}</span>
            <Money value={analysis.essential_monthly} privacy={privacy} />
          </div>
          <div className="flex items-center justify-between text-[13px]">
            <span className="text-ink-2">{tr("Spese totali del periodo")}</span>
            <Money value={period.overview.statement.total_expenses} privacy={privacy} />
          </div>
          <div className="flex items-center justify-between text-[13px]">
            <span className="text-ink-2">{tr("Entrate del periodo")}</span>
            <Money value={period.overview.statement.total_income} privacy={privacy} />
          </div>
        </div>
        <p className="mt-4 text-[11px] leading-relaxed text-muted">
          {tr("Il tasso di risparmio confronta entrate e uscite del periodo scelto; la spesa media è normalizzata a 30 giorni dal motore Rust.")}
        </p>
      </Card>

      <Card className="col-span-12" title={it.analysis.monthly} hint={tr("Ultimi 12 mesi")}>
        <MonthlyBars flows={analysis.monthly} privacy={privacy} />
        <div
          className="mt-4 overflow-auto"
          role="region"
          aria-label={tr("Tabella mensile scorrevole")}
          tabIndex={0}
        >
          <table className="grid" aria-label={tr("Tabella di entrate e uscite mensili")}>
            <thead>
              <tr>
                <th>{tr("Mese")}</th>
                <th className="text-right">{tr("Entrate")}</th>
                <th className="text-right">{tr("Uscite")}</th>
                <th className="text-right">{tr("Saldo")}</th>
              </tr>
            </thead>
            <tbody>
              {analysis.monthly.map((flow) => (
                <tr key={flow.month}>
                  <td className="text-[12px]">{formatMonthShort(flow.month)}</td>
                  <td className="text-right">
                    <Money value={flow.income} privacy={privacy} className="text-[12px] text-pos" />
                  </td>
                  <td className="text-right">
                    <Money value={flow.expenses} privacy={privacy} className="text-[12px] text-neg" />
                  </td>
                  <td className="text-right">
                    <Money value={flow.net} privacy={privacy} tone="signed" className="text-[12px]" />
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </Card>

      <MifidYearsPanel asOf={period.end} privacy={privacy} />

      <MifidReportPanel
        year={Number(period.start.split("/")[2] ?? period.start.slice(0, 4))}
        fallback={period.performance}
        privacy={privacy}
        asOf={period.end}
      />

      <MifidAdequacyPanel bundle={bundle} period={period} privacy={privacy} />

      <Card className="col-span-12" title={it.analysis.insights} hint={tr("Ogni osservazione cita i dati che la sostengono")}>
        <InsightList
          insights={analysis.insights}
          silenced={analysis.silenced_insights}
          privacy={privacy}
          busy={insightBusy}
          error={insightError}
          emptyText={tr("Nessuna anomalia: le categorie sono dentro la variabilità storica.")}
          onSilence={(id) => void changeInsight(id, true)}
          onRestore={() => void changeInsight(null, false)}
        />
      </Card>
    </div>
  );
}
