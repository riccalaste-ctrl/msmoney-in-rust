import { useState } from "react";
import type { DemoBundle } from "../bindings.specta";
import { importSecurityPrices, saveSecurityPrice } from "../lib/backend";
import { it, tr } from "../lib/i18n";
import { Card } from "./Card";
import { Icon } from "./Icons";

function todayIso(): string {
  const now = new Date();
  const month = String(now.getMonth() + 1).padStart(2, "0");
  const day = String(now.getDate()).padStart(2, "0");
  return `${now.getFullYear()}-${month}-${day}`;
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
  const activeId = securityId || securities[0]?.id || "";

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
