import { useEffect, useState } from "react";
import type { MifidLiveDto, MifidReportDto, PortfolioPeriodDto } from "../bindings.specta";
import { runMifidLive, runMifidReport } from "../lib/backend";
import { tr } from "../lib/i18n";
import { Card } from "./Card";
import { Money } from "./Money";

function rate(value: string | null | undefined, privacy: boolean): string {
  return privacy ? "•••••" : value ?? "—";
}

export function MifidReportPanel({
  year,
  fallback,
  privacy,
  asOf,
}: {
  year: number;
  fallback: PortfolioPeriodDto;
  privacy: boolean;
  asOf: string;
}) {
  const [selectedYear, setSelectedYear] = useState(year);
  const [report, setReport] = useState<MifidReportDto | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(true);
  const [live, setLive] = useState<MifidLiveDto | null>(null);
  const [liveBusy, setLiveBusy] = useState(false);
  const [liveError, setLiveError] = useState<string | null>(null);
  const asOfYear = Number(asOf.split("/")[2] ?? asOf.slice(0, 4));

  useEffect(() => {
    let cancelled = false;
    setBusy(true);
    setError(null);
    runMifidReport(selectedYear)
      .then((next) => {
        if (!cancelled) setReport(next);
      })
      .catch((cause) => {
        if (!cancelled) {
          setError(
            cause instanceof Error ? cause.message : tr("Rendiconto annuale non disponibile."),
          );
        }
      })
      .finally(() => {
        if (!cancelled) setBusy(false);
      });
    return () => {
      cancelled = true;
    };
  }, [selectedYear]);

  useEffect(() => {
    if (selectedYear !== asOfYear) {
      setLive(null);
      setLiveError(null);
      return;
    }
    let cancelled = false;
    setLiveBusy(true);
    setLiveError(null);
    runMifidLive(asOf)
      .then((next) => {
        if (!cancelled) setLive(next);
      })
      .catch((cause) => {
        if (!cancelled) {
          setLiveError(
            cause instanceof Error ? cause.message : tr("Proiezione MiFID non disponibile."),
          );
        }
      })
      .finally(() => {
        if (!cancelled) setLiveBusy(false);
      });
    return () => {
      cancelled = true;
    };
  }, [asOf, asOfYear, selectedYear]);

  const performance = report?.period ?? fallback;
  const options = Array.from(
    new Set([
      selectedYear,
      year,
      year - 1,
      year - 2,
      year - 3,
      year - 4,
      year - 5,
      year - 6,
      year - 7,
      year - 8,
    ]),
  ).sort((left, right) => right - left);

  return (
    <Card
      className="col-span-12"
      title={tr("Rendiconto periodico MiFID")}
      hint={tr("Anno {year} · art. 60 Reg. (UE) 2017/565", { year: selectedYear })}
      action={
        <label className="flex items-center gap-2 text-[11px] text-muted">
          <span>{tr("Anno")}</span>
          <select
            className="field h-8 w-[92px]"
            aria-label={tr("Anno del rendiconto MiFID")}
            value={selectedYear}
            onChange={(event) => setSelectedYear(Number(event.target.value))}
          >
            {options.map((option) => (
              <option key={option} value={option}>
                {option}
              </option>
            ))}
          </select>
        </label>
      }
    >
      <div className="mb-3 flex flex-wrap items-center gap-3 text-[11px] text-muted">
        {busy ? <span role="status">{tr("Calcolo del rendiconto annuale…")}</span> : null}
        {error ? (
          <span role="alert" className="text-neg">
            {error}
          </span>
        ) : null}
      </div>

      {selectedYear === asOfYear && (
        <div className="mb-4 rounded-lg border border-hairline bg-brand-soft/20 p-3">
          <div className="flex flex-wrap items-start justify-between gap-2">
            <div>
              <div className="text-[12px] font-semibold">{tr("MiFID in tempo reale")}</div>
              <div className="mt-0.5 text-[11px] text-muted">
                {tr("Dal 1° gennaio al {date} · {days} giorni su {total}", {
                  date: asOf,
                  days: live?.days_elapsed ?? "—",
                  total: live?.days_in_year ?? "—",
                })}
              </div>
            </div>
            {liveBusy ? <span className="text-[11px] text-muted">{tr("Calcolo…")}</span> : null}
          </div>
          {liveError ? (
            <p role="alert" className="mt-2 text-[11px] text-neg">
              {liveError}
            </p>
          ) : null}
          {live ? (
            <>
              <div className="mt-3 grid grid-cols-2 gap-3 md:grid-cols-4">
                <div>
                  <div className="label">{tr("YTD lordo")}</div>
                  <div className="mt-1 text-[15px] font-semibold">
                    {rate(live.ytd.gross_return, privacy)}
                  </div>
                </div>
                <div>
                  <div className="label">{tr("YTD netto")}</div>
                  <div className="mt-1 text-[15px] font-semibold">
                    {rate(live.ytd.net_return, privacy)}
                  </div>
                </div>
                <div>
                  <div className="label">{tr("Proiezione a fine anno · lordo")}</div>
                  <div className="mt-1 text-[15px] font-semibold">
                    {rate(live.projected_gross, privacy)}
                  </div>
                </div>
                <div>
                  <div className="label">{tr("Proiezione a fine anno · netto")}</div>
                  <div className="mt-1 text-[15px] font-semibold">
                    {rate(live.projected_net, privacy)}
                  </div>
                </div>
              </div>
              <p className="mt-2 text-[11px] leading-relaxed text-muted">{tr(live.note)}</p>
            </>
          ) : null}
        </div>
      )}

      <div className="grid grid-cols-2 gap-4 md:grid-cols-4">
        <div>
          <div className="label">{tr("Valore iniziale")}</div>
          <div className="mt-1 text-[18px] font-semibold">
            <Money value={performance.start_value} privacy={privacy} />
          </div>
          <div className="mt-0.5 text-[11px] text-muted">{performance.start}</div>
        </div>
        <div>
          <div className="label">{tr("Valore finale")}</div>
          <div className="mt-1 text-[18px] font-semibold">
            <Money value={performance.end_value} privacy={privacy} />
          </div>
          <div className="mt-0.5 text-[11px] text-muted">{performance.end}</div>
        </div>
        <div>
          <div className="label">{tr("Flusso netto del periodo")}</div>
          <div className="mt-1 text-[18px] font-semibold">
            <Money value={performance.net_flows} privacy={privacy} tone="signed" />
          </div>
          <div className="mt-0.5 text-[11px] text-muted">
            {tr("Versamenti − prelievi")}
          </div>
        </div>
        <div>
          <div className="label">{tr("Costi espliciti")}</div>
          <div className="mt-1 text-[18px] font-semibold text-neg">
            <Money value={performance.fees} privacy={privacy} />
          </div>
          <div className="mt-0.5 text-[11px] text-muted">
            {tr("Solo commissioni delle operazioni, TER escluso")} ·{" "}
            {tr("Impatto costi: {value}", {
              value: rate(performance.cost_impact, privacy),
            })}
          </div>
        </div>
      </div>

      <div className="mt-5 grid grid-cols-2 gap-3 border-t border-line pt-4 md:grid-cols-3 xl:grid-cols-6">
        <div>
          <div className="label">{tr("Rendimento lordo (MWRR)")}</div>
          <div className="mt-1 text-[15px] font-semibold">
            {rate(performance.mwr_gross, privacy)}
          </div>
          <div className="mt-0.5 text-[11px] text-muted">
            {tr("Ante costi, sulla giacenza media")}
          </div>
        </div>
        <div>
          <div className="label">{tr("Rendimento netto (MWRR)")}</div>
          <div className="mt-1 text-[15px] font-semibold">
            {rate(performance.net_return, privacy)}
          </div>
          <div className="mt-0.5 text-[11px] text-muted">
            {tr("Lordo − impatto costi, stessa base")}
          </div>
        </div>
        <div>
          <div className="label">{tr("TWR")}</div>
          <div className="mt-1 text-[15px] font-semibold">{rate(performance.twr, privacy)}</div>
          <div className="mt-0.5 text-[11px] text-muted">{tr("Time-weighted, periodo")}</div>
        </div>
        <div>
          <div className="label">{tr("XIRR netto di controllo")}</div>
          <div className="mt-1 text-[15px] font-semibold">{rate(performance.mwr, privacy)}</div>
          <div className="mt-0.5 text-[11px] text-muted">
            {tr("Money-weighted, commissioni incluse")}
          </div>
        </div>
        <div>
          <div className="label">{tr("Rendimento reale netto")}</div>
          <div className="mt-1 text-[15px] font-semibold">
            {rate(performance.real_return_net ?? performance.real_return, privacy)}
          </div>
          <div className="mt-0.5 text-[11px] text-muted">
            {performance.inflation
              ? tr("Inflazione del periodo: {value}", {
                  value: rate(performance.inflation, privacy),
                })
              : tr("Numeri indice non disponibili")}
          </div>
        </div>
        <div>
          <div className="label">{tr("Giacenza media")}</div>
          <div className="mt-1 text-[15px] font-semibold">
            <Money value={performance.average_balance} privacy={privacy} />
          </div>
          <div className="mt-0.5 text-[11px] text-muted">{tr("Media ponderata per i flussi")}</div>
        </div>
      </div>

      <div className="mt-3 flex flex-wrap gap-x-5 gap-y-1 text-[11px] text-muted">
        <span>
          {tr("Proventi del periodo: {value}", {
            value: privacy ? "•••••" : performance.income.text,
          })}
        </span>
        <span>
          {tr("Rendimento reale lordo: {value}", {
            value: rate(report?.real_return_gross, privacy),
          })}
        </span>
        <span>
          {tr("Rendimento reale netto: {value}", {
            value: rate(report?.real_return_net, privacy),
          })}
        </span>
        <span>{tr("Netto = lordo − impatto costi, stessa giacenza media")}</span>
        <span>{tr("Imposte escluse: nessuna aliquota viene inventata.")}</span>
      </div>

      <div
        className="mt-4 overflow-auto"
        role="region"
        aria-label={tr("Dettaglio trimestrale del rendiconto MiFID")}
        tabIndex={0}
      >
        <table
          className="w-full min-w-[760px] grid text-[12px]"
          aria-label={tr("Dettaglio trimestrale del rendiconto MiFID")}
        >
          <thead>
            <tr>
              <th>{tr("Trimestre")}</th>
              <th className="text-right">{tr("Valore iniziale")}</th>
              <th className="text-right">{tr("Valore finale")}</th>
              <th className="text-right">{tr("Flusso netto del periodo")}</th>
              <th className="text-right">{tr("Costi espliciti")}</th>
              <th className="text-right">{tr("Rendimento lordo MWRR")}</th>
              <th className="text-right">{tr("Rendimento netto")}</th>
              <th className="text-right">{tr("TWR")}</th>
            </tr>
          </thead>
          <tbody>
            {report?.quarters.map((quarter) => (
              <tr key={quarter.quarter}>
                <td>{quarter.label}</td>
                <td className="text-right">
                  <Money value={quarter.performance.start_value} privacy={privacy} />
                </td>
                <td className="text-right">
                  <Money value={quarter.performance.end_value} privacy={privacy} />
                </td>
                <td className="text-right">
                  <Money
                    value={quarter.performance.net_flows}
                    privacy={privacy}
                    tone="signed"
                  />
                </td>
                <td className="text-right">
                  <Money value={quarter.performance.fees} privacy={privacy} />
                </td>
                <td className="text-right">
                  {rate(quarter.performance.mwr_gross_period, privacy)}
                </td>
                <td className="text-right">
                  {rate(quarter.performance.net_return_period, privacy)}
                </td>
                <td className="text-right">{rate(quarter.performance.twr, privacy)}</td>
              </tr>
            ))}
          </tbody>
        </table>
        {!report ? (
          <p className="mt-2 text-[12px] text-muted">{tr("Dettaglio trimestrale in caricamento.")}</p>
        ) : null}
      </div>

      <p className="mt-3 text-[11px] leading-relaxed text-muted">
        {tr(
          "Valori di mercato dai prezzi presenti nell'archivio (Yahoo o manuali); nessun prezzo viene inventato. Il rendiconto usa il perimetro titoli e i proventi collegati agli strumenti. TWR e MWR rispondono a domande diverse: il primo misura la strategia, il secondo il risultato dei versamenti effettivi.",
        )}
      </p>
    </Card>
  );
}
