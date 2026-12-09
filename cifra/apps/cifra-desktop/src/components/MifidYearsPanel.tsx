import { useEffect, useMemo, useRef, useState } from "react";
import type { MifidBankHistoryDto, MifidHistoryDto, MifidYearDto } from "../bindings.specta";
import { loadMifidBankHistory, runMifidHistory, saveMifidBankHistory } from "../lib/backend";
import { parseLocalizedNumber } from "../lib/format";
import { tr } from "../lib/i18n";
import { Card } from "./Card";
import { Money } from "./Money";

type BankFigures = {
  gross: string;
  net: string;
  fees: string;
  average: string;
};

const EMPTY_BANK: BankFigures = { gross: "", net: "", fees: "", average: "" };
const BANK_STORAGE_KEY = "cifra.mifid.bank";

function bankFromHistory(history: MifidBankHistoryDto): Record<string, BankFigures> {
  return Object.fromEntries(
    history.years.map((row) => [
      String(row.year),
      { gross: row.gross, net: row.net, fees: row.fees, average: row.average },
    ]),
  );
}

function historyFromBank(bank: Record<string, BankFigures>): MifidBankHistoryDto {
  return {
    years: Object.entries(bank)
      .map(([year, row]) => ({ year: Number(year), ...row }))
      .filter(
        (row) =>
          Number.isInteger(row.year) &&
          [row.gross, row.net, row.fees, row.average].some((value) => value.trim() !== ""),
      )
      .sort((left, right) => right.year - left.year),
  };
}

function readBankFigures(): Record<string, BankFigures> {
  if (typeof localStorage === "undefined") return {};
  try {
    const raw = localStorage.getItem(BANK_STORAGE_KEY);
    if (!raw) return {};
    const parsed = JSON.parse(raw) as Record<string, Partial<BankFigures>>;
    return Object.fromEntries(
      Object.entries(parsed).map(([year, row]) => [year, { ...EMPTY_BANK, ...row }]),
    );
  } catch {
    return {};
  }
}

function writeLocalBank(bank: Record<string, BankFigures>) {
  if (typeof localStorage === "undefined") return;
  try {
    localStorage.setItem(BANK_STORAGE_KEY, JSON.stringify(bank));
  } catch {
    // La copia locale è solo un fallback della preview: il dato autorevole
    // resta quello salvato nell'archivio dal backend.
  }
}

function percentValue(text: string | null | undefined): number | null {
  if (!text) return null;
  return parseLocalizedNumber(text);
}

/** Un anno senza valori di portafoglio non è uno zero: è un anno senza dati. */
function hasYearData(year: MifidYearDto): boolean {
  const period = year.period;
  return (
    period.start_value.minor !== 0 ||
    period.end_value.minor !== 0 ||
    period.net_flows.minor !== 0 ||
    period.fees.minor !== 0 ||
    period.average_balance.minor !== 0
  );
}

/** Solo un anno con un rendimento calcolabile può essere confrontato con la banca. */
function hasYearReturn(year: MifidYearDto): boolean {
  return percentValue(year.period.net_return) !== null;
}

function YearMoney({ year, value, privacy }: {
  year: MifidYearDto;
  value: MifidYearDto["period"]["start_value"];
  privacy: boolean;
}) {
  if (!hasYearData(year)) return <span className="text-muted">—</span>;
  return <Money value={value} privacy={privacy} className="text-[12px]" />;
}

function deltaLabel(delta: number): string {
  const rounded = Math.abs(delta) < 0.005 ? 0 : delta;
  return `${rounded >= 0 ? "+" : "−"}${Math.abs(rounded).toFixed(2).replace(".", ",")} pp`;
}

function deltaTone(delta: number): string {
  const absolute = Math.abs(delta);
  if (absolute <= 0.1) return "text-pos";
  if (absolute <= 0.3) return "text-warn";
  return "text-neg";
}

function BankCell({
  year,
  bank,
  privacy,
}: {
  year: MifidYearDto;
  bank: BankFigures | undefined;
  privacy: boolean;
}) {
  const appNet = percentValue(year.period.net_return);
  const bankNet = percentValue(bank?.net);
  if (bankNet === null) {
    return <span className="text-muted">—</span>;
  }
  return (
    <div className="text-right">
      <div className="tnum text-[12px]">{privacy ? "•••••" : `${bank?.net}%`}</div>
      {appNet !== null ? (
        <div className={`tnum text-[10px] ${deltaTone(appNet - bankNet)}`}>
          {deltaLabel(appNet - bankNet)}
        </div>
      ) : null}
    </div>
  );
}

/**
 * Vista MiFID pluriennale: un anno per riga, con il confronto rispetto ai
 * valori dichiarati dalla banca. Il confronto è volutamente esplicito: la
 * banca parte dalla giacenza media e include i costi impliciti, mentre
 * l'archivio conosce i costi espliciti e il perimetro degli strumenti.
 */
export function MifidYearsPanel({
  asOf,
  privacy,
}: {
  asOf: string;
  privacy: boolean;
}) {
  const [history, setHistory] = useState<MifidHistoryDto | null>(null);
  const [busy, setBusy] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [bank, setBank] = useState<Record<string, BankFigures>>(readBankFigures);
  const [bankStatus, setBankStatus] = useState<"loading" | "saving" | "saved" | "error">("loading");
  const [bankError, setBankError] = useState<string | null>(null);
  const bankSaveQueue = useRef<Promise<unknown>>(Promise.resolve());
  const [compareYear, setCompareYear] = useState<number | null>(null);
  const asOfYear = Number(asOf.split("/")[2] ?? asOf.slice(0, 4));

  // Il confronto banca vive nell'archivio cifrato, non nel webview: così
  // sopravvive alla chiusura dell'app e a un eventuale cambio di macchina.
  useEffect(() => {
    let cancelled = false;
    loadMifidBankHistory()
      .then((history) => {
        if (cancelled) return;
        const local = readBankFigures();
        if (history && history.years.length > 0) {
          const next = bankFromHistory(history);
          setBank(next);
          writeLocalBank(next);
          setBankStatus("saved");
        } else if (Object.keys(local).length > 0) {
          // Migrazione una volta sola dai valori rimasti nel webview.
          void saveMifidBankHistory(historyFromBank(local))
            .then(() => setBankStatus("saved"))
            .catch((cause) => {
              setBankStatus("error");
              setBankError(cause instanceof Error ? cause.message : tr("Salvataggio del confronto non riuscito."));
            });
        } else {
          setBankStatus("saved");
        }
      })
      .catch((cause) => {
        if (cancelled) return;
        setBankStatus("error");
        setBankError(cause instanceof Error ? cause.message : tr("Confronto banca non disponibile."));
      });
    return () => {
      cancelled = true;
    };
  }, []);

  useEffect(() => {
    let cancelled = false;
    setBusy(true);
    setError(null);
    runMifidHistory(asOf)
      .then((next) => {
        if (cancelled) return;
        setHistory(next);
        setCompareYear((current) => {
          if (current !== null && next.years.some((row) => row.year === current)) {
            return current;
          }
          return (
            next.years.find((row) => row.year < asOfYear && hasYearReturn(row))?.year ??
            next.years.find((row) => hasYearReturn(row))?.year ??
            next.years.find((row) => hasYearData(row))?.year ??
            next.years[0]?.year ??
            null
          );
        });
      })
      .catch((cause) => {
        if (!cancelled) {
          setError(
            cause instanceof Error
              ? cause.message
              : tr("Storico MiFID non disponibile."),
          );
        }
      })
      .finally(() => {
        if (!cancelled) setBusy(false);
      });
    return () => {
      cancelled = true;
    };
  }, [asOf, asOfYear]);

  const rows = history?.years ?? [];
  const selected = useMemo(
    () => rows.find((row) => row.year === compareYear) ?? null,
    [compareYear, rows],
  );
  const selectedBank = compareYear === null ? undefined : bank[String(compareYear)];
  const appNet = percentValue(selected?.period.net_return);
  const bankNet = percentValue(selectedBank?.net);
  const delta = appNet !== null && bankNet !== null ? appNet - bankNet : null;
  const appGross = percentValue(selected?.period.mwr_gross);
  const bankGross = percentValue(selectedBank?.gross);
  const grossDelta = appGross !== null && bankGross !== null ? appGross - bankGross : null;

  function updateBank(key: keyof BankFigures, value: string) {
    if (compareYear === null) return;
    const yearKey = String(compareYear);
    const next = {
      ...bank,
      [yearKey]: { ...(bank[yearKey] ?? EMPTY_BANK), [key]: value },
    };
    setBank(next);
    writeLocalBank(next);
    setBankStatus("saving");
    setBankError(null);
    // Le scritture sono serializzate: un carattere digitato dopo non può
    // essere sovrascritto dalla risposta di una richiesta precedente.
    bankSaveQueue.current = bankSaveQueue.current
      .catch(() => undefined)
      .then(() => saveMifidBankHistory(historyFromBank(next)))
      .then(() => setBankStatus("saved"))
      .catch((cause) => {
        setBankStatus("error");
        setBankError(cause instanceof Error ? cause.message : tr("Salvataggio del confronto non riuscito."));
      });
  }

  return (
    <Card
      className="col-span-12"
      title={tr("MiFID negli anni")}
      hint={tr(
        "Un anno per riga, stesso motore del rendiconto annuale. Il confronto con la banca è esplicito e sovrascrivibile.",
      )}
    >
      <div className="mb-3 flex flex-wrap items-center gap-3 text-[11px] text-muted">
        {busy ? <span role="status">{tr("Calcolo dello storico MiFID…")}</span> : null}
        {error ? (
          <span role="alert" className="text-neg">
            {error}
          </span>
        ) : null}
        {history ? (
          <span>
            {tr("Anni nell'archivio: {first}–{last}", {
              first: history.first_year,
              last: history.last_year,
            })}
          </span>
        ) : null}
        {bankStatus === "saving" ? <span role="status">{tr("Salvataggio del confronto…")}</span> : null}
        {bankStatus === "saved" ? <span role="status">{tr("Confronto salvato nell'archivio")}</span> : null}
        {bankError ? (
          <span role="alert" className="text-neg">
            {bankError}
          </span>
        ) : null}
      </div>

      <div className="overflow-auto" role="region" aria-label={tr("Storico MiFID annuale")} tabIndex={0}>
        <table className="grid min-w-[1180px]" aria-label={tr("Storico MiFID annuale")}>
          <thead>
            <tr>
              <th>{tr("Anno")}</th>
              <th className="text-right">{tr("Valore iniziale")}</th>
              <th className="text-right">{tr("Valore finale")}</th>
              <th className="text-right">{tr("Flusso netto del periodo")}</th>
              <th className="text-right">{tr("Costi espliciti")}</th>
              <th className="text-right">{tr("MWRR lordo")}</th>
              <th className="text-right">{tr("MWRR netto")}</th>
              <th className="text-right">{tr("TWR")}</th>
              <th className="text-right">{tr("Reale netto")}</th>
              <th className="text-right">{tr("Giacenza media")}</th>
              <th className="text-right">{tr("Banca · netto")}</th>
            </tr>
          </thead>
          <tbody>
            {rows.map((row) => (
              <tr key={row.year}>
                <td>
                  <button
                    type="button"
                    className="btn btn-ghost h-7 px-2 text-[12px]"
                    onClick={() => setCompareYear(row.year)}
                    aria-label={tr("Confronta l'anno {year}", { year: row.year })}
                  >
                    {row.year}
                  </button>
                  {row.year === asOfYear ? (
                    <div className="text-[10px] text-muted">{tr("in corso")}</div>
                  ) : null}
                  {!hasYearData(row) ? (
                    <div className="text-[10px] text-muted">{tr("nessun dato")}</div>
                  ) : null}
                </td>
                <td className="text-right">
                  <YearMoney year={row} value={row.period.start_value} privacy={privacy} />
                </td>
                <td className="text-right">
                  <YearMoney year={row} value={row.period.end_value} privacy={privacy} />
                </td>
                <td className="text-right">
                  {hasYearData(row) ? (
                    <Money
                      value={row.period.net_flows}
                      privacy={privacy}
                      tone="signed"
                      className="text-[12px]"
                    />
                  ) : (
                    <span className="text-muted">—</span>
                  )}
                </td>
                <td className="text-right">
                  <YearMoney year={row} value={row.period.fees} privacy={privacy} />
                </td>
                <td className="tnum text-right text-[12px]">
                  {privacy ? "•••••" : row.period.mwr_gross ?? "—"}
                </td>
                <td className="tnum text-right text-[12px]">
                  {privacy ? "•••••" : row.period.net_return ?? "—"}
                </td>
                <td className="tnum text-right text-[12px]">
                  {privacy ? "•••••" : row.period.twr ?? "—"}
                </td>
                <td className="tnum text-right text-[12px]">
                  {privacy ? "•••••" : row.real_return_net ?? "—"}
                </td>
                <td className="text-right">
                  <YearMoney year={row} value={row.period.average_balance} privacy={privacy} />
                </td>
                <td>
                  <BankCell
                    year={row}
                    bank={bank[String(row.year)]}
                    privacy={privacy}
                  />
                </td>
              </tr>
            ))}
          </tbody>
        </table>
        {!busy && rows.length === 0 ? (
          <p className="mt-2 text-[12px] text-muted">
            {tr("Nessun anno disponibile: importa almeno un rendiconto.")}
          </p>
        ) : null}
      </div>

      <div className="mt-5 rounded-lg border border-hairline bg-brand-soft/20 p-3">
        <div className="flex flex-wrap items-end justify-between gap-3">
          <div>
            <h3 className="text-[13px] font-semibold">{tr("Confronto con il rendiconto della banca")}</h3>
            <p className="mt-1 max-w-3xl text-[11px] leading-relaxed text-muted">
              {tr(
                "Copia dal PDF della banca il rendimento lordo, il netto, i costi espliciti e la giacenza media. I valori restano su questo computer e sono sovrascrivibili anno per anno.",
              )}
            </p>
          </div>
          <label className="text-[11px] text-muted">
            <span className="label">{tr("Anno da confrontare")}</span>
            <select
              className="field mt-1 h-8 w-[104px]"
              aria-label={tr("Anno da confrontare")}
              value={compareYear ?? ""}
              onChange={(event) => setCompareYear(Number(event.target.value))}
            >
              {rows.map((row) => (
                <option key={row.year} value={row.year}>
                  {row.year}
                </option>
              ))}
            </select>
          </label>
        </div>

        {selected && !hasYearReturn(selected) ? (
          <p className="mt-3 text-[12px] text-muted">
            {tr("L'archivio non ha valori di portafoglio per questo anno: non ci sono rendimenti da confrontare.")}
          </p>
        ) : null}

        {selected ? (
          <>
            <div className="mt-3 grid grid-cols-2 gap-3 md:grid-cols-4">
              <label>
                <span className="label">{tr("Lordo banca %")}</span>
                <input
                  className="field mt-1 h-8 text-right"
                  inputMode="decimal"
                  value={selectedBank?.gross ?? ""}
                  onChange={(event) => updateBank("gross", event.target.value)}
                />
              </label>
              <label>
                <span className="label">{tr("Netto banca %")}</span>
                <input
                  className="field mt-1 h-8 text-right"
                  inputMode="decimal"
                  value={selectedBank?.net ?? ""}
                  onChange={(event) => updateBank("net", event.target.value)}
                />
              </label>
              <label>
                <span className="label">{tr("Costi espliciti banca €")}</span>
                <input
                  className="field mt-1 h-8 text-right"
                  inputMode="decimal"
                  value={selectedBank?.fees ?? ""}
                  onChange={(event) => updateBank("fees", event.target.value)}
                />
              </label>
              <label>
                <span className="label">{tr("Giacenza media banca €")}</span>
                <input
                  className="field mt-1 h-8 text-right"
                  inputMode="decimal"
                  value={selectedBank?.average ?? ""}
                  onChange={(event) => updateBank("average", event.target.value)}
                />
              </label>
            </div>

            <div className="mt-3 grid gap-3 md:grid-cols-2">
              <div className="rounded-lg border border-hairline bg-panel p-3">
                <div className="label">{tr("App · anno {year}", { year: selected.year })}</div>
                <div className="mt-2 grid grid-cols-2 gap-2 text-[12px]">
                  <span className="text-muted">{tr("MWRR lordo")}</span>
                  <span className="tnum text-right">{selected.period.mwr_gross ?? "—"}</span>
                  <span className="text-muted">{tr("MWRR netto")}</span>
                  <span className="tnum text-right">{selected.period.net_return ?? "—"}</span>
                  <span className="text-muted">{tr("Costi espliciti")}</span>
                  <span className="text-right">
                    <Money value={selected.period.fees} privacy={privacy} />
                  </span>
                  <span className="text-muted">{tr("Giacenza media")}</span>
                  <span className="text-right">
                    <Money value={selected.period.average_balance} privacy={privacy} />
                  </span>
                </div>
              </div>
              <div className="rounded-lg border border-hairline bg-panel p-3">
                <div className="label">{tr("Verdetto")}</div>
                {delta === null ? (
                  <p className="mt-2 text-[12px] text-muted">
                    {bankNet === null
                      ? tr("Inserisci almeno il netto dichiarato dalla banca per calcolare lo scostamento.")
                      : tr("La banca è inserita, ma l'archivio non ha un rendimento calcolabile per questo anno.")}
                  </p>
                ) : (
                  <>
                    <p className={`mt-2 text-[13px] font-semibold ${deltaTone(delta)}`}>
                      {Math.abs(delta) <= 0.1
                        ? tr("Coerente con la banca")
                        : Math.abs(delta) <= 0.3
                          ? tr("Vicino, ma da verificare")
                          : tr("Differente: controlla il perimetro")}
                    </p>
                    <p className="mt-1 text-[12px] text-muted">
                      {tr("Netto: app {app} · banca {bank} · delta {delta}", {
                        app: selected.period.net_return ?? "—",
                        bank: selectedBank?.net ? `${selectedBank.net}%` : "—",
                        delta: deltaLabel(delta),
                      })}
                    </p>
                    {grossDelta !== null ? (
                      <p className="mt-1 text-[11px] text-muted">
                        {tr("Lordo: delta {delta}", { delta: deltaLabel(grossDelta) })}
                      </p>
                    ) : null}
                    {Math.abs(delta) > 0.1 ? (
                      <p className="mt-2 text-[11px] leading-relaxed text-muted">
                        {tr(
                          "La banca calcola il MWRR sulla giacenza media e include i costi impliciti; l'app usa lo stesso MWRR ma solo i costi espliciti dell'archivio. Se il delta supera 0,30 pp, controlla conti esclusi, fondi e imposte.",
                        )}
                      </p>
                    ) : null}
                  </>
                )}
              </div>
            </div>
          </>
        ) : null}
      </div>

      <p className="mt-3 text-[11px] leading-relaxed text-muted">
        {tr(
          "Il confronto non modifica i calcoli: serve a dire se il rendiconto dell'app è coerente con quello della banca. Per una verifica puntuale apri l'anno dal selettore del rendiconto annuale qui sotto.",
        )}
      </p>
    </Card>
  );
}
