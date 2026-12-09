import { useState } from "react";
import type { DemoBundle } from "../bindings.specta";
import { importSecurityPrices, importYahooPrices, saveSecurityPrice } from "../lib/backend";
import { formatDate } from "../lib/format";
import { it, tr } from "../lib/i18n";
import { Card } from "./Card";
import { Icon } from "./Icons";

function todayIso(): string {
  const now = new Date();
  const month = String(now.getMonth() + 1).padStart(2, "0");
  const day = String(now.getDate()).padStart(2, "0");
  return `${now.getFullYear()}-${month}-${day}`;
}

function oneYearAgoIso(): string {
  const date = new Date();
  date.setFullYear(date.getFullYear() - 1);
  const month = String(date.getMonth() + 1).padStart(2, "0");
  const day = String(date.getDate()).padStart(2, "0");
  return `${date.getFullYear()}-${month}-${day}`;
}

function symbolOf(security: DemoBundle["portfolio"]["securities"][number]): string {
  return security.ticker ?? security.isin ?? security.name;
}

/** Prezzi manuali e CSV: nessun calcolo finanziario in TypeScript. */
export function SecurityPrices({
  bundle,
  onBundle,
}: {
  bundle: DemoBundle;
  onBundle: (bundle: DemoBundle) => void;
}) {
  const securities = bundle.portfolio.securities;
  const [securityId, setSecurityId] = useState("");
  const [date, setDate] = useState(todayIso);
  const [value, setValue] = useState("");
  const [csv, setCsv] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [csvErrors, setCsvErrors] = useState<string[]>([]);
  const [yahooFrom, setYahooFrom] = useState(oneYearAgoIso);
  const [yahooTo, setYahooTo] = useState(todayIso);
  const [yahooConsent, setYahooConsent] = useState(false);
  const [yahooBusy, setYahooBusy] = useState(false);
  const [yahooError, setYahooError] = useState<string | null>(null);
  const [yahooNotice, setYahooNotice] = useState<string | null>(null);
  const [yahooWarning, setYahooWarning] = useState<string | null>(null);
  const activeId = securityId || securities[0]?.id || "";
  const activeSecurity = securities.find((security) => security.id === activeId);
  const yahooTicker = activeSecurity?.ticker?.trim() ?? "";

  const save = async () => {
    if (!activeId || !value.trim()) {
      setError(tr("Scegli lo strumento e inserisci un prezzo."));
      return;
    }
    setBusy(true);
    setError(null);
    setNotice(null);
    setCsvErrors([]);
    try {
      const updated = await saveSecurityPrice({
        security_id: activeId,
        date,
        value: value.trim(),
      });
      onBundle(updated);
      setValue("");
      setNotice(it.portfolio.priceSaved);
    } catch (caught) {
      setError(caught instanceof Error ? caught.message : it.portfolio.operationFailed);
    } finally {
      setBusy(false);
    }
  };

  const importYahoo = async () => {
    if (!activeId || !yahooTicker) {
      setYahooError(tr("Questo strumento non ha un ticker: lo storico Yahoo non è disponibile."));
      return;
    }
    if (!yahooConsent) {
      setYahooError(tr("Serve il consenso esplicito prima di contattare Yahoo Finance."));
      return;
    }
    setYahooBusy(true);
    setYahooError(null);
    setYahooNotice(null);
    setYahooWarning(null);
    try {
      const result = await importYahooPrices({
        consent: true,
        security_id: activeId,
        from: yahooFrom,
        to: yahooTo,
      });
      onBundle(result.bundle);
      setYahooNotice(
        tr("Importate {count} chiusure da Yahoo Finance per {symbol} ({from} – {to}).", {
          count: result.imported,
          symbol: result.symbol,
          from: formatDate(result.from),
          to: formatDate(result.to),
        }),
      );
      setYahooWarning(result.warning);
    } catch (caught) {
      setYahooError(caught instanceof Error ? caught.message : tr("Serie Yahoo non disponibile."));
    } finally {
      setYahooBusy(false);
    }
  };

  const importCsv = async () => {
    if (!csv.trim()) {
      setError(tr("Incolla un CSV prezzi da importare."));
      return;
    }
    setBusy(true);
    setError(null);
    setNotice(null);
    setCsvErrors([]);
    try {
      const outcome = await importSecurityPrices({ text: csv });
      onBundle(outcome.bundle);
      setNotice(
        tr(it.portfolio.priceCsvDone, {
          imported: outcome.imported,
          skipped: outcome.skipped,
        }),
      );
      setCsvErrors(outcome.errors);
      setCsv("");
    } catch (caught) {
      setError(caught instanceof Error ? caught.message : it.portfolio.operationFailed);
    } finally {
      setBusy(false);
    }
  };

  return (
    <Card className="col-span-12" title={it.portfolio.pricesTitle}>
      <p className="text-[12px] leading-relaxed text-muted">{it.portfolio.pricesHint}</p>
      {securities.length === 0 ? (
        <p className="py-6 text-center text-[13px] text-muted">
          {it.portfolio.priceNoSecurities}
        </p>
      ) : (
        <>
          <div className="mt-3 grid grid-cols-12 gap-2">
            <label className="col-span-5">
              <span className="label">{it.portfolio.priceSecurity}</span>
              <select
                className="field mt-1 h-8"
                value={activeId}
                onChange={(event) => setSecurityId(event.target.value)}
              >
                {securities.map((security) => (
                  <option key={security.id} value={security.id}>
                    {security.name} · {symbolOf(security)}
                  </option>
                ))}
              </select>
            </label>
            <label className="col-span-3">
              <span className="label">{it.portfolio.priceDate}</span>
              <input
                type="date"
                className="field mt-1 h-8"
                value={date}
                onChange={(event) => setDate(event.target.value)}
              />
            </label>
            <label className="col-span-2">
              <span className="label">{it.portfolio.priceValue}</span>
              <input
                className="field mt-1 h-8 text-right"
                inputMode="decimal"
                value={value}
                onChange={(event) => setValue(event.target.value)}
                placeholder={it.portfolio.priceValuePlaceholder}
              />
            </label>
            <div className="col-span-2 flex items-end">
              <button
                type="button"
                className="btn h-8 w-full text-[12px]"
                disabled={busy}
                onClick={() => void save()}
              >
                {it.portfolio.priceSave}
              </button>
            </div>
          </div>

          <div className="mt-5 border-t border-line pt-4">
            <div className="text-[12px] font-560">{tr("Storico Yahoo per lo strumento")}</div>
            <p className="mt-1 text-[11px] leading-relaxed text-muted">
              {tr(
                "Scarica le chiusure giornaliere dal ticker dello strumento. I prezzi manuali o CSV alla stessa data restano prioritari.",
              )}
            </p>
            <div className="mt-3 grid grid-cols-12 gap-2">
              <label className="col-span-3">
                <span className="label">{tr("Dal")}</span>
                <input
                  type="date"
                  className="field mt-1 h-8"
                  value={yahooFrom}
                  onChange={(event) => setYahooFrom(event.target.value)}
                />
              </label>
              <label className="col-span-3">
                <span className="label">{tr("Al")}</span>
                <input
                  type="date"
                  className="field mt-1 h-8"
                  value={yahooTo}
                  onChange={(event) => setYahooTo(event.target.value)}
                />
              </label>
              <label className="col-span-4 flex items-end gap-2 text-[11px] leading-snug text-muted">
                <input
                  type="checkbox"
                  checked={yahooConsent}
                  onChange={(event) => setYahooConsent(event.target.checked)}
                />
                <span>{tr("Consento la richiesta a Yahoo Finance per questo strumento.")}</span>
              </label>
              <div className="col-span-2 flex items-end">
                <button
                  type="button"
                  className="btn h-8 w-full text-[12px]"
                  disabled={yahooBusy || !yahooConsent || !yahooTicker}
                  onClick={() => void importYahoo()}
                >
                  {yahooBusy ? tr("Scaricamento…") : tr("Scarica storico")}
                </button>
              </div>
            </div>
            {!yahooTicker && (
              <p className="mt-2 text-[11px] text-muted">
                {tr("Questo strumento non ha un ticker: lo storico Yahoo non è disponibile.")}
              </p>
            )}
            {yahooNotice && (
              <p role="status" className="mt-2 text-[12px] text-pos">
                {yahooNotice}
              </p>
            )}
            {yahooWarning && (
              <p className="mt-2 rounded-[8px] border border-line bg-base/40 p-3 text-[11px] text-warn">
                {yahooWarning}
              </p>
            )}
            {yahooError && (
              <p role="alert" className="mt-2 text-[12px] text-neg">
                {yahooError}
              </p>
            )}
          </div>

          <div className="mt-4">
            <label className="label" htmlFor="price-csv">
              {it.portfolio.priceCsvLabel}
            </label>
            <textarea
              id="price-csv"
              className="field mt-1 h-24 w-full resize-y font-mono text-[12px]"
              value={csv}
              onChange={(event) => setCsv(event.target.value)}
              placeholder={it.portfolio.priceCsvPlaceholder}
              spellCheck={false}
            />
            <div className="mt-2 flex items-center gap-2">
              <button
                type="button"
                className="btn h-8 text-[12px]"
                disabled={busy}
                onClick={() => void importCsv()}
              >
                <Icon name="download" size={14} />
                {it.portfolio.priceCsvImport}
              </button>
              <span className="text-[11px] text-muted">{it.portfolio.priceOffline}</span>
            </div>
          </div>

          {notice && (
            <p role="status" className="mt-3 text-[12px] text-pos">
              {notice}
            </p>
          )}
          {error && (
            <p className="mt-3 flex items-start gap-1.5 text-[12px] text-neg" role="alert">
              <Icon name="alert" size={13} />
              {error}
            </p>
          )}
          {csvErrors.length > 0 && (
            <div className="mt-2 text-[11px] text-muted">
              <div>{it.portfolio.priceCsvErrors}</div>
              <ul className="mt-1 list-disc pl-4">
                {csvErrors.map((row) => (
                  <li key={row}>{row}</li>
                ))}
              </ul>
            </div>
          )}

          <p className="mt-3 text-[11px] text-muted">
            {it.portfolio.priceSymbols}:{" "}
            {securities.map((security) => symbolOf(security)).join(" · ")}
          </p>
        </>
      )}
    </Card>
  );
}
