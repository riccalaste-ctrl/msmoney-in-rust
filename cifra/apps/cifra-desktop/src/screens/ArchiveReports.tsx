import { useCallback, useEffect, useMemo, useState } from "react";
import type { ScreenProps } from "../App";
import type {
  ArchiveReportDto,
  DeclarationDto,
  NetWorthReportDto,
  ReportDto,
} from "../bindings.specta";
import { Stat } from "../components/Card";
import { Rendiconto } from "../components/EditorialTemplates";
import { Money } from "../components/Money";
import { exportReport, runArchiveReport } from "../lib/backend";
import { formatDate } from "../lib/format";
import { it } from "../lib/i18n";
import {
  ARCHIVE_REPORT_CUSTOM,
  ARCHIVE_REPORT_VUOTO,
} from "./ArchiveReportsFixtures";

export type ArchiveKind =
  | "trimestrale"
  | "annuale"
  | "patrimoniale"
  | "commercialista"
  | "personalizzato";

const KINDS: ArchiveKind[] = [
  "trimestrale",
  "annuale",
  "patrimoniale",
  "commercialista",
  "personalizzato",
];

const SECTION_IDS = [
  "riepilogo",
  "categorie",
  "beneficiari",
  "conti",
  "patrimoniale",
  "commercialista",
] as const;

type SectionId = (typeof SECTION_IDS)[number];

function kindLabel(kind: ArchiveKind): string {
  if (kind === "trimestrale") return it.archiveReports.kindQuarterly;
  if (kind === "annuale") return it.archiveReports.kindYearly;
  if (kind === "patrimoniale") return it.archiveReports.kindNetWorth;
  if (kind === "commercialista") return it.archiveReports.kindDeclaration;
  return it.archiveReports.kindCustom;
}

function sectionLabel(section: SectionId): string {
  if (section === "riepilogo") return it.archiveReports.sectionSummary;
  if (section === "categorie") return it.archiveReports.sectionCategories;
  if (section === "beneficiari") return it.archiveReports.sectionPayees;
  if (section === "conti") return it.archiveReports.sectionAccounts;
  if (section === "patrimoniale") return it.archiveReports.sectionNetWorth;
  return it.archiveReports.sectionDeclaration;
}

function shareText(share: string | null): string {
  if (share === null) return "—";
  return `${share.replace(".", ",")} %`;
}

function percentText(value: string | null, privacy: boolean): string {
  if (privacy) return "•••••";
  if (value === null) return "—";
  return value;
}

function deltaClass(minor: number, invert = false): string {
  if (minor === 0) return "text-muted";
  return (minor > 0) !== invert ? "text-pos" : "text-neg";
}

function downloadFile(fileName: string, contentBase64: string): void {
  const binary = atob(contentBase64);
  const bytes = new Uint8Array(binary.length);
  for (let index = 0; index < binary.length; index += 1) {
    bytes[index] = binary.charCodeAt(index);
  }
  const url = URL.createObjectURL(new Blob([bytes], { type: "application/octet-stream" }));
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = fileName;
  document.body.appendChild(anchor);
  anchor.click();
  anchor.remove();
  window.setTimeout(() => URL.revokeObjectURL(url), 60_000);
}

function isFullYear(start: string, end: string): boolean {
  if (start.length !== 10 || end.length !== 10) return false;
  const [sy, sm, sd] = start.split("-");
  const [ey, em, ed] = end.split("-");
  return sy === ey && sm === "01" && sd === "01" && em === "12" && ed === "31";
}

function StatementSection({
  report,
  privacy,
}: {
  report: ReportDto;
  privacy: boolean;
}) {
  const statement = report.statement;
  const comparison = report.comparison;
  const incomeRows = statement.income.filter((row) => row.total.minor !== 0);
  const expenseRows = statement.expenses.filter((row) => row.total.minor !== 0);
  return (
    <div className="grid grid-cols-12 gap-4">
      <div className="col-span-12 md:col-span-4">
        <Stat
          label={it.archiveReports.income}
          value={<Money value={statement.total_income} privacy={privacy} />}
          note={
            <span className="flex flex-wrap items-center gap-1.5">
              <Money
                value={comparison.income_delta}
                privacy={privacy}
                className={`text-[12px] ${deltaClass(comparison.income_delta.minor)}`}
              />
              <span className={deltaClass(comparison.income_delta.minor)}>
                {percentText(comparison.income_change, privacy)}
              </span>
            </span>
          }
        />
      </div>
      <div className="col-span-12 md:col-span-4">
        <Stat
          label={it.archiveReports.expenses}
          value={<Money value={statement.total_expenses} privacy={privacy} />}
          note={
            <span className="flex flex-wrap items-center gap-1.5">
              <Money
                value={comparison.expenses_delta}
                privacy={privacy}
                className={`text-[12px] ${deltaClass(comparison.expenses_delta.minor, true)}`}
              />
              <span className={deltaClass(comparison.expenses_delta.minor, true)}>
                {percentText(comparison.expenses_change, privacy)}
              </span>
            </span>
          }
        />
      </div>
      <div className="col-span-12 md:col-span-4">
        <Stat
          label={it.archiveReports.net}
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
                {percentText(comparison.net_change, privacy)}
              </span>
            </span>
          }
        />
      </div>
      <p className="col-span-12 text-[12px] text-muted">
        {it.archiveReports.comparison}: {comparison.label} —{" "}
        {it.archiveReports.savingsRate}: {percentText(statement.savings_rate, privacy)}
      </p>
      {comparison.categories.length > 0 && (
        <div
          className="col-span-12 max-h-[420px] overflow-auto rounded-[8px] border border-line"
          tabIndex={0}
          role="region"
          aria-label={it.archiveReports.categoriesTable}
        >
          <table className="grid min-w-[640px]">
            <caption className="sr-only">{it.archiveReports.categoriesTable}</caption>
            <thead>
              <tr>
                <th scope="col">{it.archiveReports.category}</th>
                <th scope="col">{it.archiveReports.kind}</th>
                <th scope="col" className="text-right">
                  {it.archiveReports.current}
                </th>
                <th scope="col" className="text-right">
                  {it.archiveReports.previous}
                </th>
                <th scope="col" className="text-right">
                  {it.archiveReports.variation}
                </th>
                <th scope="col" className="text-right">
                  {it.archiveReports.change}
                </th>
              </tr>
            </thead>
            <tbody>
              {comparison.categories.map((row) => (
                <tr key={`${row.kind}-${row.id}`}>
                  <th scope="row" className="text-left text-[12px]">
                    {row.name}
                  </th>
                  <td>{row.kind === "income" ? it.archiveReports.income : it.archiveReports.expenses}</td>
                  <td className="text-right">
                    <Money value={row.current} privacy={privacy} className="text-[12px]" />
                  </td>
                  <td className="text-right">
                    <Money value={row.previous} privacy={privacy} className="text-[12px]" />
                  </td>
                  <td className="text-right">
                    <Money
                      value={row.delta}
                      privacy={privacy}
                      tone="signed"
                      className={`text-[12px] ${deltaClass(row.delta.minor)}`}
                    />
                  </td>
                  <td className="text-right">{percentText(row.change, privacy)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
      {incomeRows.length + expenseRows.length === 0 && (
        <p className="col-span-12 py-8 text-center text-[13px] text-muted">
          {it.archiveReports.noCategories}
        </p>
      )}
      {report.payees.length > 0 && (
        <div
          className="col-span-12 max-h-[320px] overflow-auto rounded-[8px] border border-line"
          tabIndex={0}
          role="region"
          aria-label={it.archiveReports.payeesTable}
        >
          <table className="grid min-w-[480px]">
            <caption className="sr-only">{it.archiveReports.payeesTable}</caption>
            <thead>
              <tr>
                <th scope="col">{it.archiveReports.payee}</th>
                <th scope="col">{it.archiveReports.kind}</th>
                <th scope="col" className="text-right">
                  {it.archiveReports.amount}
                </th>
                <th scope="col" className="text-right">
                  {it.archiveReports.share}
                </th>
              </tr>
            </thead>
            <tbody>
              {report.payees.map((row) => (
                <tr key={`${row.kind}-${row.name ?? "—"}`}>
                  <th scope="row" className="text-left text-[12px]">
                    {row.name ?? it.archiveReports.noPayee}
                  </th>
                  <td>{row.kind === "income" ? it.archiveReports.income : it.archiveReports.expenses}</td>
                  <td className="text-right">
                    <Money value={row.total} privacy={privacy} className="text-[12px]" />
                  </td>
                  <td className="text-right">{shareText(row.share)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
      {report.accounts.length > 0 && (
        <div
          className="col-span-12 max-h-[320px] overflow-auto rounded-[8px] border border-line"
          tabIndex={0}
          role="region"
          aria-label={it.archiveReports.accountsTable}
        >
          <table className="grid min-w-[480px]">
            <caption className="sr-only">{it.archiveReports.accountsTable}</caption>
            <thead>
              <tr>
                <th scope="col">{it.archiveReports.account}</th>
                <th scope="col" className="text-right">
                  {it.archiveReports.income}
                </th>
                <th scope="col" className="text-right">
                  {it.archiveReports.expenses}
                </th>
                <th scope="col" className="text-right">
                  {it.archiveReports.net}
                </th>
              </tr>
            </thead>
            <tbody>
              {report.accounts.map((row) => (
                <tr key={row.name ?? "—"}>
                  <th scope="row" className="text-left text-[12px]">
                    {row.name ?? it.archiveReports.noAccount}
                  </th>
                  <td className="text-right">
                    <Money value={row.income} privacy={privacy} className="text-[12px]" />
                  </td>
                  <td className="text-right">
                    <Money value={row.expenses} privacy={privacy} className="text-[12px]" />
                  </td>
                  <td className="text-right">
                    <Money value={row.net} privacy={privacy} tone="signed" className="text-[12px]" />
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </div>
  );
}

function NetWorthSection({
  report,
  privacy,
}: {
  report: NetWorthReportDto;
  privacy: boolean;
}) {
  const current = report.current;
  const previous = report.previous;
  const prevBreakdownKnown =
    previous.liquid.minor + previous.invested.minor + previous.other_assets.minor ===
    previous.assets.minor;
  const rows = [
    {
      label: it.archiveReports.liquid,
      value: current.liquid,
      share: report.liquid_share,
      prev: prevBreakdownKnown ? previous.liquid : null,
    },
    {
      label: it.archiveReports.invested,
      value: current.invested,
      share: report.invested_share,
      prev: prevBreakdownKnown ? previous.invested : null,
    },
    {
      label: it.archiveReports.otherAssets,
      value: current.other_assets,
      share: report.other_share,
      prev: prevBreakdownKnown ? previous.other_assets : null,
    },
  ];
  return (
    <div>
      <div
        className="max-h-[420px] overflow-auto rounded-[8px] border border-line"
        tabIndex={0}
        role="region"
        aria-label={it.archiveReports.netWorthTable}
      >
        <table className="grid min-w-[640px]">
          <caption className="sr-only">{it.archiveReports.netWorthTable}</caption>
          <thead>
            <tr>
              <th scope="col">{it.archiveReports.item}</th>
              <th scope="col" className="text-right">
                {it.archiveReports.amount}
              </th>
              <th scope="col" className="text-right">
                {it.archiveReports.share}
              </th>
              <th scope="col" className="text-right">
                {it.archiveReports.previous}
              </th>
              <th scope="col" className="text-right">
                {it.archiveReports.variation}
              </th>
            </tr>
          </thead>
          <tbody>
            {rows.map((row) => (
              <tr key={row.label}>
                <th scope="row" className="text-left text-[12px]">
                  {row.label}
                </th>
                <td className="text-right">
                  <Money value={row.value} privacy={privacy} className="text-[12px]" />
                </td>
                <td className="text-right">{privacy ? "•••••" : shareText(row.share)}</td>
                <td className="text-right">
                  {row.prev === null ? (
                    "—"
                  ) : (
                    <Money value={row.prev} privacy={privacy} className="text-[12px]" />
                  )}
                </td>
                <td className="text-right">—</td>
              </tr>
            ))}
            <tr>
              <th scope="row" className="text-left text-[12px]">
                {it.archiveReports.assets}
              </th>
              <td className="text-right">
                <Money value={current.assets} privacy={privacy} className="text-[12px]" />
              </td>
              <td className="text-right">100,00 %</td>
              <td className="text-right">
                <Money value={previous.assets} privacy={privacy} className="text-[12px]" />
              </td>
              <td className="text-right">—</td>
            </tr>
            <tr>
              <th scope="row" className="text-left text-[12px]">
                {it.archiveReports.liabilities}
              </th>
              <td className="text-right">
                <Money value={current.liabilities} privacy={privacy} className="text-[12px]" />
              </td>
              <td className="text-right">—</td>
              <td className="text-right">
                <Money value={previous.liabilities} privacy={privacy} className="text-[12px]" />
              </td>
              <td className="text-right">—</td>
            </tr>
            <tr>
              <th scope="row" className="text-left text-[12px]">
                {it.archiveReports.netWorth}
              </th>
              <td className="text-right">
                <Money value={current.net} privacy={privacy} className="text-[12px]" />
              </td>
              <td className="text-right">—</td>
              <td className="text-right">
                <Money value={previous.net} privacy={privacy} className="text-[12px]" />
              </td>
              <td className="text-right">
                <Money
                  value={report.net_delta}
                  privacy={privacy}
                  tone="signed"
                  className={`text-[12px] ${deltaClass(report.net_delta.minor)}`}
                />{" "}
                <span className={deltaClass(report.net_delta.minor)}>
                  {privacy ? "•••••" : shareText(report.net_delta_pct)}
                </span>
              </td>
            </tr>
          </tbody>
        </table>
      </div>
      <p className="mt-3 text-[11px] leading-relaxed text-muted">
        {it.archiveReports.netWorthNote}
      </p>
    </div>
  );
}

function DeclarationSection({
  declaration,
  privacy,
}: {
  declaration: DeclarationDto;
  privacy: boolean;
}) {
  return (
    <div>
      <div
        className="max-h-[420px] overflow-auto rounded-[8px] border border-line"
        tabIndex={0}
        role="region"
        aria-label={it.archiveReports.declarationTable}
      >
        <table className="grid min-w-[640px]">
          <caption className="sr-only">{it.archiveReports.declarationTable}</caption>
          <thead>
            <tr>
              <th scope="col">{it.archiveReports.frame}</th>
              <th scope="col">{it.archiveReports.item}</th>
              <th scope="col" className="text-right">
                {it.archiveReports.amount}
              </th>
              <th scope="col">{it.archiveReports.note}</th>
            </tr>
          </thead>
          <tbody>
            {declaration.rows.map((row) => (
              <tr key={`${row.quadro}-${row.label}`}>
                <th scope="row" className="text-left text-[12px]">
                  {row.quadro}
                </th>
                <td>{row.label}</td>
                <td className="text-right">
                  {row.amount === null ? (
                    "—"
                  ) : (
                    <Money value={row.amount} privacy={privacy} className="text-[12px]" />
                  )}
                </td>
                <td>{row.note ?? "—"}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      {declaration.carry.length > 0 && (
        <p className="mt-3 text-[12px] leading-relaxed text-muted">
          {declaration.carry
            .map((item) =>
              it.archiveReports.carry
                .replace("{year}", String(item.year))
                .replace("{amount}", item.amount.text)
                .replace(
                  "{expiry}",
                  item.expiry_year === null
                    ? it.archiveReports.noExpiry
                    : String(item.expiry_year),
                ),
            )
            .join(" ")}
        </p>
      )}
      <p className="mt-3 rounded-[8px] border border-line bg-surface-muted px-3 py-2 text-[12px] leading-relaxed">
        {it.archiveReports.declarationBanner}
      </p>
    </div>
  );
}

/**
 * Anteprima tabellare di un report dell'Archivio (ARC-1, template T5
 * `Rendiconto`): la stessa struttura del documento PDF/XLSX esportato,
 * senza il download. Nessun calcolo in TypeScript: totali, quote, delta e
 * variazioni arrivano dal motore.
 */
export function ArchiveReportsPreview({
  data,
  privacy = false,
}: {
  data: ArchiveReportDto;
  privacy?: boolean;
}) {
  return (
    <div className="grid grid-cols-12 gap-4">
      {data.statement && (
        <div className="col-span-12">
          <h2 className="mb-3 font-serif text-[18px] font-medium">
            {it.archiveReports.flowsTitle}
          </h2>
          <StatementSection report={data.statement} privacy={privacy} />
        </div>
      )}
      {data.net_worth && (
        <div className="col-span-12">
          <h2 className="mb-3 font-serif text-[18px] font-medium">
            {it.archiveReports.netWorthTitle}
          </h2>
          <NetWorthSection report={data.net_worth} privacy={privacy} />
        </div>
      )}
      {data.declaration && (
        <div className="col-span-12">
          <h2 className="mb-3 font-serif text-[18px] font-medium">
            {it.archiveReports.declarationTitle}
          </h2>
          <DeclarationSection declaration={data.declaration} privacy={privacy} />
        </div>
      )}
      {data.empty && (
        <p className="col-span-12 py-8 text-center text-[13px] text-muted">
          {it.archiveReports.empty}
        </p>
      )}
    </div>
  );
}

/**
 * Report dell'Archivio (ARC-1): cinque tipi di report in una sola pagina —
 * trimestrale, annuale, patrimoniale, per il commercialista, personalizzato
 * — con anteprima tabellare e download PDF/XLSX. Il motore è lo stesso
 * dell'export (`export_report`); l'anteprima è `archive_report`.
 *
 * La variazione del patrimonio non è il saldo dei flussi: il patrimonio
 * cambia anche per conferimenti, rivalutazioni e movimenti di capitale. La
 * pagina non forza mai l'uguaglianza (R3).
 */
export function ArchiveReports({ privacy, onNavigate }: ScreenProps) {
  const [kind, setKind] = useState<ArchiveKind>("trimestrale");
  const [asOf, setAsOf] = useState("2026-12-31");
  const [year, setYear] = useState("2026");
  const [quarter, setQuarter] = useState("4");
  const [start, setStart] = useState("2026-11-15");
  const [end, setEnd] = useState("2026-12-15");
  const [sections, setSections] = useState<SectionId[]>([
    "riepilogo",
    "categorie",
    "beneficiari",
    "conti",
  ]);
  const [data, setData] = useState<ArchiveReportDto | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [exporting, setExporting] = useState(false);
  const [exportNotice, setExportNotice] = useState<string | null>(null);
  const [exportError, setExportError] = useState<string | null>(null);

  const requestPeriod = useMemo(() => {
    if (kind === "trimestrale") return `${year}-Q${quarter}`;
    if (kind === "annuale" || kind === "commercialista") return year;
    if (kind === "patrimoniale") return year;
    return `${start}..${end}`;
  }, [kind, year, quarter, start, end]);

  const declarationAllowed = isFullYear(start, end);

  const load = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const result = await runArchiveReport({
        kind,
        period: requestPeriod,
        as_of: kind === "patrimoniale" ? asOf : null,
        sections: kind === "personalizzato" ? sections : null,
      });
      setData(result);
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : it.archiveReports.failed);
    } finally {
      setLoading(false);
    }
  }, [kind, requestPeriod, asOf, sections]);

  useEffect(() => {
    void load();
  }, [load]);

  function changeKind(next: ArchiveKind) {
    setKind(next);
    if (next === "patrimoniale") setAsOf("2026-12-31");
    if (next === "personalizzato") {
      setSections(["riepilogo", "categorie", "beneficiari", "conti"]);
    }
  }

  function toggleSection(section: SectionId) {
    setSections((current) => {
      if (current.includes(section)) {
        return current.filter((item) => item !== section);
      }
      return [...current, section];
    });
  }

  async function save(format: "pdf" | "xlsx") {
    setExporting(true);
    setExportNotice(null);
    setExportError(null);
    try {
      const file = await exportReport({
        period: requestPeriod,
        format,
        kind,
        as_of: kind === "patrimoniale" ? asOf : null,
        sections: kind === "personalizzato" ? sections : null,
      });
      downloadFile(file.file_name, file.content_base64);
      setExportNotice(
        it.archiveReports.fileReady.replace("{name}", file.file_name),
      );
    } catch (cause) {
      setExportError(
        cause instanceof Error ? cause.message : it.archiveReports.exportFailed,
      );
    } finally {
      setExporting(false);
    }
  }

  const ready = !loading && data !== null && error === null;
  const incomeMinor = data?.statement?.statement.total_income.minor ?? 0;
  const expensesMinor = data?.statement?.statement.total_expenses.minor ?? 0;
  const netMinor = data?.statement?.statement.net.minor ?? 0;

  return (
    <div
      data-archive-ready={ready ? "1" : "0"}
      data-archive-kind={kind}
      data-archive-income-minor={String(incomeMinor)}
      data-archive-expenses-minor={String(expensesMinor)}
      data-archive-net-minor={String(netMinor)}
      data-archive-net-worth-minor={
        data?.net_worth ? String(data.net_worth.current.net.minor) : ""
      }
      data-archive-empty={data?.empty ? "1" : "0"}
    >
      <Rendiconto
        embedded
        title={it.archiveReports.title}
        question={it.archiveReports.question}
        margin={it.archiveReports.margin}
        notes={
          <p>
            {data?.declaration
              ? it.archiveReports.declarationBanner
              : it.archiveReports.banner}
          </p>
        }
      >
      <div className="grid grid-cols-12 gap-4">
        <div className="col-span-12 flex flex-wrap items-end gap-3">
          <label>
            <span className="label">{it.archiveReports.kindLabel}</span>
            <select
              className="field mt-1 h-8"
              aria-label={it.archiveReports.kindLabel}
              value={kind}
              onChange={(event) => changeKind(event.target.value as ArchiveKind)}
              data-archive-kind-select="1"
            >
              {KINDS.map((item) => (
                <option key={item} value={item}>
                  {kindLabel(item)}
                </option>
              ))}
            </select>
          </label>
          {kind === "trimestrale" && (
            <>
              <label>
                <span className="label">{it.archiveReports.year}</span>
                <input
                  className="field mt-1 h-8 w-24"
                  aria-label={it.archiveReports.year}
                  type="number"
                  min="2000"
                  max="2100"
                  value={year}
                  onChange={(event) => setYear(event.target.value)}
                />
              </label>
              <label>
                <span className="label">{it.archiveReports.quarter}</span>
                <select
                  className="field mt-1 h-8"
                  aria-label={it.archiveReports.quarter}
                  value={quarter}
                  onChange={(event) => setQuarter(event.target.value)}
                >
                  <option value="1">Q1</option>
                  <option value="2">Q2</option>
                  <option value="3">Q3</option>
                  <option value="4">Q4</option>
                </select>
              </label>
            </>
          )}
          {(kind === "annuale" || kind === "commercialista") && (
            <label>
              <span className="label">{it.archiveReports.year}</span>
              <input
                className="field mt-1 h-8 w-24"
                aria-label={it.archiveReports.year}
                type="number"
                min="2000"
                max="2100"
                value={year}
                onChange={(event) => setYear(event.target.value)}
              />
            </label>
          )}
          {kind === "patrimoniale" && (
            <label>
              <span className="label">{it.archiveReports.asOf}</span>
              <input
                className="field mt-1 h-8"
                aria-label={it.archiveReports.asOf}
                type="date"
                value={asOf}
                onChange={(event) => setAsOf(event.target.value)}
              />
            </label>
          )}
          {kind === "personalizzato" && (
            <>
              <label>
                <span className="label">{it.archiveReports.start}</span>
                <input
                  className="field mt-1 h-8"
                  aria-label={it.archiveReports.start}
                  type="date"
                  value={start}
                  onChange={(event) => setStart(event.target.value)}
                />
              </label>
              <label>
                <span className="label">{it.archiveReports.end}</span>
                <input
                  className="field mt-1 h-8"
                  aria-label={it.archiveReports.end}
                  type="date"
                  value={end}
                  onChange={(event) => setEnd(event.target.value)}
                />
              </label>
            </>
          )}
          <button
            type="button"
            className="btn h-8 text-[12px]"
            disabled={loading}
            onClick={() => void load()}
          >
            {it.archiveReports.refresh}
          </button>
        </div>

        {kind === "personalizzato" && (
          <fieldset className="col-span-12 rounded-[8px] border border-line px-3 py-2">
            <legend className="text-[12px] text-muted">
              {it.archiveReports.sectionsLabel}
            </legend>
            <div className="flex flex-wrap gap-4">
              {SECTION_IDS.map((section) => {
                const disabled =
                  section === "commercialista" && !declarationAllowed;
                return (
                  <label key={section} className="flex items-center gap-1.5 text-[13px]">
                    <input
                      type="checkbox"
                      checked={sections.includes(section)}
                      disabled={disabled}
                      onChange={() => toggleSection(section)}
                    />
                    {sectionLabel(section)}
                    {disabled && (
                      <span className="text-[11px] text-muted">
                        {it.archiveReports.declarationOnlyFullYear}
                      </span>
                    )}
                  </label>
                );
              })}
            </div>
          </fieldset>
        )}

        {loading && (
          <p className="col-span-12 py-8 text-center text-[13px] text-muted">
            {it.archiveReports.loading}
          </p>
        )}
        {error !== null && (
          <div className="col-span-12">
            <p role="alert" className="text-[13px] text-neg">
              {it.archiveReports.failed.replace("{message}", error)}
            </p>
            <button
              type="button"
              className="btn mt-2 h-8 text-[12px]"
              onClick={() => void load()}
            >
              {it.archiveReports.retry}
            </button>
          </div>
        )}
        {data !== null && !loading && (
          <div className="col-span-12">
            <p className="mb-4 text-[12px] text-muted">
              {data.period_label}
              {data.statement && ` — ${formatDate(data.statement.start)} – ${formatDate(data.statement.end)}`}
            </p>
            <ArchiveReportsPreview data={data} privacy={privacy} />
          </div>
        )}

        <div className="col-span-12 rounded-[8px] border border-line px-3 py-3">
          <h3 className="font-serif text-[16px] font-medium">
            {it.archiveReports.exportTitle}
          </h3>
          <p className="mt-1 text-[12px] text-muted">{it.archiveReports.exportHint}</p>
          <div className="mt-3 flex flex-wrap items-center gap-3">
            <button
              type="button"
              className="btn h-8 text-[12px]"
              disabled={exporting || privacy || !ready}
              onClick={() => void save("pdf")}
            >
              {it.archiveReports.pdf}
            </button>
            <button
              type="button"
              className="btn h-8 text-[12px]"
              disabled={exporting || privacy || !ready}
              onClick={() => void save("xlsx")}
            >
              {it.archiveReports.xlsx}
            </button>
            {privacy && (
              <span className="text-[12px] text-muted">
                {it.archiveReports.exportDisabledPrivacy}
              </span>
            )}
            {exportNotice && (
              <p role="status" className="text-[12px] text-pos">
                {exportNotice}
              </p>
            )}
            {exportError && (
              <p role="alert" className="text-[12px] text-neg">
                {exportError}
              </p>
            )}
          </div>
        </div>

        <div className="col-span-12">
          <p className="text-[12px] leading-relaxed text-muted">
            {it.archiveReports.rule}
          </p>
          {data !== null && data.missing.length > 0 && (
            <p className="mt-2 text-[12px] leading-relaxed text-muted">
              {it.archiveReports.missing}: {data.missing.join(" ")}
            </p>
          )}
          <p className="mt-2 text-[12px] leading-relaxed">
            <button
              type="button"
              className="link"
              onClick={() => onNavigate("analysis")}
            >
              {it.archiveReports.mifidLink}
            </button>
          </p>
        </div>
      </div>
      </Rendiconto>
    </div>
  );
}

export function ArchiveReportsPieno({ privacy = false }: { privacy?: boolean }) {
  return (
    <div
      data-archive-ready="1"
      data-archive-kind="personalizzato"
      data-archive-income-minor={String(
        ARCHIVE_REPORT_CUSTOM.statement?.statement.total_income.minor ?? 0,
      )}
      data-archive-expenses-minor={String(
        ARCHIVE_REPORT_CUSTOM.statement?.statement.total_expenses.minor ?? 0,
      )}
      data-archive-net-minor={String(
        ARCHIVE_REPORT_CUSTOM.statement?.statement.net.minor ?? 0,
      )}
      data-archive-net-worth-minor={String(
        ARCHIVE_REPORT_CUSTOM.net_worth?.current.net.minor ?? "",
      )}
      data-archive-empty="0"
    >
      <Rendiconto
        embedded
        title={it.archiveReports.title}
        question={it.archiveReports.question}
        margin={it.archiveReports.margin}
        notes={<p>{it.archiveReports.declarationBanner}</p>}
      >
        <ArchiveReportsPreview data={ARCHIVE_REPORT_CUSTOM} privacy={privacy} />
      </Rendiconto>
    </div>
  );
}

export function ArchiveReportsVuoto({ privacy = false }: { privacy?: boolean }) {
  return (
    <div
      data-archive-ready="1"
      data-archive-kind="personalizzato"
      data-archive-income-minor="0"
      data-archive-expenses-minor="0"
      data-archive-net-minor="0"
      data-archive-net-worth-minor=""
      data-archive-empty="1"
    >
      <Rendiconto
        embedded
        title={it.archiveReports.title}
        question={it.archiveReports.question}
        margin={it.archiveReports.margin}
        notes={<p>{it.archiveReports.banner}</p>}
      >
        <ArchiveReportsPreview data={ARCHIVE_REPORT_VUOTO} privacy={privacy} />
      </Rendiconto>
    </div>
  );
}
