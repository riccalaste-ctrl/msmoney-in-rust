import type { ReportDto } from "../bindings/ReportDto";
import { Card, Stat } from "../components/Card";
import { CategoryBars } from "../components/Charts";
import { Money } from "../components/Money";
import { formatDate, formatMonthYear, formatPercentText } from "../lib/format";
import { it } from "../lib/i18n";

function changeText(value: string | null, privacy: boolean): string {
  if (privacy) return "•••••";
  return value === null ? it.reports.noBaseline : formatPercentText(value);
}

function deltaClass(minor: number, invert = false): string {
  if (minor === 0) return "text-muted";
  return (minor > 0) !== invert ? "text-pos" : "text-neg";
}

function kindLabel(kind: string): string {
  return kind === "income" ? it.reports.income : it.reports.expenses;
}

export function Reports({ report, privacy }: { report: ReportDto; privacy: boolean }) {
  const statement = report.statement;
  const comparison = report.comparison;
  const top = statement.expenses
    .filter((row) => row.total.minor > 0)
    .slice(0, 8)
    .map((row) => ({
      id: row.id,
      name: row.name,
      minor: row.total.minor,
      text: row.total.text,
      share: 0,
    }));

  return (
    <div className="grid grid-cols-12 gap-4">
      <p className="col-span-12 text-[12px] text-muted">
        {it.reports.comparison}: {formatMonthYear(comparison.start)} – {formatDate(comparison.end)}
      </p>

      <Card className="col-span-12 md:col-span-4">
        <Stat
          label={it.reports.income}
          value={<Money value={statement.total_income} privacy={privacy} />}
          note={
            <span className="flex flex-wrap items-center gap-1.5">
              <Money
                value={comparison.income_delta}
                privacy={privacy}
                className={`text-[12px] ${deltaClass(comparison.income_delta.minor)}`}
              />
              <span className={deltaClass(comparison.income_delta.minor)}>
                {changeText(comparison.income_change, privacy)}
              </span>
            </span>
          }
        />
      </Card>

      <Card className="col-span-12 md:col-span-4">
        <Stat
          label={it.reports.expenses}
          value={<Money value={statement.total_expenses} privacy={privacy} />}
          note={
            <span className="flex flex-wrap items-center gap-1.5">
              <Money
                value={comparison.expenses_delta}
                privacy={privacy}
                className={`text-[12px] ${deltaClass(comparison.expenses_delta.minor, true)}`}
              />
              <span className={deltaClass(comparison.expenses_delta.minor, true)}>
                {changeText(comparison.expenses_change, privacy)}
              </span>
            </span>
          }
        />
      </Card>

      <Card className="col-span-12 md:col-span-4">
        <Stat
          label={it.reports.net}
          value={<Money value={statement.net} privacy={privacy} tone="signed" />}
          note={
            <span className="flex flex-wrap items-center gap-1.5">
              <Money
                value={comparison.net_delta}
                privacy={privacy}
                tone="signed"
                className="text-[12px]"
              />
              <span className={deltaClass(comparison.net_delta.minor)}>
                {changeText(comparison.net_change, privacy)}
              </span>
            </span>
          }
        />
      </Card>

      <Card
        className="col-span-12 xl:col-span-7"
        title={it.reports.categories}
        hint={it.reports.categoriesHint}
      >
        {top.length === 0 ? (
          <p className="py-8 text-center text-[13px] text-muted">{it.reports.empty}</p>
        ) : (
          <CategoryBars
            rows={top}
            privacy={privacy}
            currency={statement.total_expenses.currency}
          />
        )}

        {comparison.categories.length > 0 && (
          <div
            className="mt-5 max-h-[380px] overflow-auto rounded-[8px] border border-line"
            tabIndex={0}
            role="region"
            aria-label={it.reports.categoryTable}
          >
            <table className="grid min-w-[620px]">
            <caption className="sr-only">{it.reports.categoryTable}</caption>
            <thead>
              <tr>
                <th scope="col">{it.reports.category}</th>
                <th scope="col">{it.reports.kind}</th>
                <th scope="col" className="text-right">
                  {it.reports.current}
                </th>
                <th scope="col" className="text-right">
                  {it.reports.previous}
                </th>
                <th scope="col" className="text-right">
                  {it.reports.delta}
                </th>
                <th scope="col" className="text-right">
                  {it.reports.change}
                </th>
              </tr>
            </thead>
            <tbody>
              {comparison.categories.map((row) => (
                <tr key={`${row.kind}:${row.id}`}>
                  <td className="text-[13px]">{row.name}</td>
                  <td className="text-[12px] text-ink-2">{kindLabel(row.kind)}</td>
                  <td className="text-right">
                    <Money value={row.current} privacy={privacy} className="text-[12px]" />
                  </td>
                  <td className="text-right">
                    <Money value={row.previous} privacy={privacy} className="text-[12px] text-muted" />
                  </td>
                  <td className="text-right">
                    <Money
                      value={row.delta}
                      privacy={privacy}
                      tone="signed"
                      className="text-[12px]"
                    />
                  </td>
                  <td className={`text-right text-[12px] ${deltaClass(row.delta.minor, row.kind === "expense")}`}>
                    {changeText(row.change, privacy)}
                  </td>
                </tr>
              ))}
              </tbody>
            </table>
          </div>
        )}
      </Card>

      <Card
        className="col-span-12 xl:col-span-5"
        title={it.reports.payees}
        hint={it.reports.payeesHint}
      >
        {report.payees.length === 0 ? (
          <p className="py-8 text-center text-[13px] text-muted">{it.reports.empty}</p>
        ) : (
          <div
            className="max-h-[420px] overflow-auto rounded-[8px] border border-line"
            tabIndex={0}
            role="region"
            aria-label={it.reports.payeeTable}
          >
            <table className="grid min-w-[440px]">
              <caption className="sr-only">{it.reports.payeeTable}</caption>
              <thead>
                <tr>
                  <th scope="col">{it.reports.payee}</th>
                  <th scope="col">{it.reports.kind}</th>
                  <th scope="col" className="text-right">
                    {it.reports.amount}
                  </th>
                  <th scope="col" className="text-right">
                    {it.reports.share}
                  </th>
                  <th scope="col" className="text-right">
                    {it.reports.movements}
                  </th>
                </tr>
              </thead>
              <tbody>
                {report.payees.map((row) => (
                  <tr key={`${row.kind}:${row.name ?? ""}`}>
                    <td className="max-w-[180px] truncate text-[13px]">
                      {row.name ?? it.reports.noPayee}
                    </td>
                    <td className="text-[12px] text-ink-2">{kindLabel(row.kind)}</td>
                    <td className="text-right">
                      <Money value={row.total} privacy={privacy} className="text-[12px]" />
                    </td>
                    <td className="text-right text-[12px] text-ink-2">
                      {privacy ? "•••••" : formatPercentText(row.share)}
                    </td>
                    <td className="text-right text-[12px] text-muted">{row.count}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </Card>

      <Card
        className="col-span-12"
        title={it.reports.accounts}
        hint={it.reports.accountsHint}
      >
        {report.accounts.length === 0 ? (
          <p className="py-8 text-center text-[13px] text-muted">{it.reports.empty}</p>
        ) : (
          <div
            className="overflow-auto rounded-[8px] border border-line"
            tabIndex={0}
            role="region"
            aria-label={it.reports.accountTable}
          >
            <table className="grid min-w-[620px]">
              <caption className="sr-only">{it.reports.accountTable}</caption>
              <thead>
                <tr>
                  <th scope="col">{it.reports.account}</th>
                  <th scope="col" className="text-right">
                    {it.reports.income}
                  </th>
                  <th scope="col" className="text-right">
                    {it.reports.expenses}
                  </th>
                  <th scope="col" className="text-right">
                    {it.reports.net}
                  </th>
                  <th scope="col" className="text-right">
                    {it.reports.movements}
                  </th>
                </tr>
              </thead>
              <tbody>
                {report.accounts.map((row) => (
                  <tr key={row.name ?? ""}>
                    <td className="text-[13px]">{row.name ?? it.reports.noAccount}</td>
                    <td className="text-right">
                      <Money value={row.income} privacy={privacy} className="text-[12px] text-pos" />
                    </td>
                    <td className="text-right">
                      <Money value={row.expenses} privacy={privacy} className="text-[12px] text-neg" />
                    </td>
                    <td className="text-right">
                      <Money value={row.net} privacy={privacy} tone="signed" className="text-[12px]" />
                    </td>
                    <td className="text-right text-[12px] text-muted">{row.count}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}

        <p className="mt-3 text-[11px] leading-relaxed text-muted">{it.reports.note}</p>
      </Card>
    </div>
  );
}
