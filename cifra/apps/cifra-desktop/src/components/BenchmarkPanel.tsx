import { useEffect, useState } from "react";
import type { PeriodBundle } from "../bindings.specta";
import type {
  BenchmarkComparisonDto,
  BenchmarkDto,
} from "../bindings.specta";
import {
  compareBenchmark,
  importBenchmark,
  importBenchmarkFromYahoo,
  listBenchmarks,
} from "../lib/backend";
import { formatDate } from "../lib/format";
import { it, tr } from "../lib/i18n";
import { Card, Stat } from "./Card";
import { Icon } from "./Icons";
import { Money } from "./Money";

/** Confronto con un indice importato: tutto il calcolo resta nel motore Rust. */
export function BenchmarkPanel({
  period,
  privacy,
}: {
  period: PeriodBundle;
  privacy: boolean;
}) {
  const [benchmarks, setBenchmarks] = useState<BenchmarkDto[]>([]);
  const [selected, setSelected] = useState("");
  const [comparison, setComparison] = useState<BenchmarkComparisonDto | null>(null);
  const [name, setName] = useState("");
  const [currency, setCurrency] = useState("EUR");
  const [csv, setCsv] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [showImport, setShowImport] = useState(false);
  const [yahooSymbol, setYahooSymbol] = useState("^GSPC");
  const [yahooConsent, setYahooConsent] = useState(false);

  useEffect(() => {
    let cancelled = false;
    void listBenchmarks().then((rows) => {
      if (cancelled) return;
      setBenchmarks(rows);
      if (rows.length === 0) setShowImport(true);
      setSelected((current) => {
        if (current && rows.some((row) => row.id === current)) return current;
        return rows[0]?.id ?? "";
      });
    });
    return () => {
      cancelled = true;
    };
  }, []);

  useEffect(() => {
    if (!selected) {
      setComparison(null);
      return;
    }
    let cancelled = false;
    setError(null);
    void compareBenchmark({
      benchmark_id: selected,
      start: period.start,
      end: period.end,
    })
      .then((result) => {
        if (!cancelled) setComparison(result);
      })
      .catch((caught) => {
        if (!cancelled) {
          setComparison(null);
          setError(caught instanceof Error ? caught.message : it.portfolio.benchmarkError);
        }
      });
    return () => {
      cancelled = true;
    };
  }, [selected, period.start, period.end]);

  const importFromYahoo = async () => {
    const symbol = yahooSymbol.trim();
    if (!symbol || !yahooConsent) {
      setError(it.portfolio.benchmarkYahooRequired);
      return;
    }
    setBusy(true);
    setError(null);
    setNotice(null);
    try {
      const imported = await importBenchmarkFromYahoo({ consent: true, symbol });
      const rows = await listBenchmarks();
      setBenchmarks(rows);
      setSelected(imported.id);
      setShowImport(false);
      setYahooConsent(false);
      setNotice(
        tr(it.portfolio.benchmarkYahooImported, {
          name: imported.name,
          points: imported.points,
          last: imported.last_date ? formatDate(imported.last_date) : "—",
        }),
      );
    } catch (caught) {
      setError(caught instanceof Error ? caught.message : it.portfolio.benchmarkYahooError);
    } finally {
      setBusy(false);
    }
  };

  const submit = async () => {
    if (!name.trim() || !csv.trim()) {
      setError(it.portfolio.benchmarkImportRequired);
      return;
    }
    setBusy(true);
    setError(null);
    setNotice(null);
    try {
      const imported = await importBenchmark({ name: name.trim(), currency, text: csv });
      const rows = await listBenchmarks();
      setBenchmarks(rows);
      setSelected(imported.id);
      setName("");
      setCsv("");
      setShowImport(false);
      setNotice(
        tr(it.portfolio.benchmarkImported, {
          name: imported.name,
          points: imported.points,
          last: imported.last_date ? formatDate(imported.last_date) : "—",
        }),
      );
    } catch (caught) {
      setError(caught instanceof Error ? caught.message : it.portfolio.benchmarkImportError);
    } finally {
      setBusy(false);
    }
  };

  const difference = comparison?.difference;
  const differenceTone: "pos" | "neg" | undefined =
    difference && difference.startsWith("-") ? "neg" : difference ? "pos" : undefined;

  return (
    <Card className="col-span-12" title={it.portfolio.benchmarkTitle}>
      <div className="flex flex-wrap items-start justify-between gap-3">
        <div>
          <p className="text-[12px] leading-relaxed text-muted">{it.portfolio.benchmarkHint}</p>
          <p className="mt-1 text-[11px] text-muted">
            {formatDate(period.start)} – {formatDate(period.end)} ·{" "}
            {it.portfolio.benchmarkNoNetwork}
          </p>
        </div>
        <button
          type="button"
          className="btn h-8 text-[12px]"
          onClick={() => setShowImport((value) => !value)}
        >
          <Icon name="download" size={14} />
          {it.portfolio.benchmarkImport}
        </button>
      </div>

      {benchmarks.length > 0 && (
        <div className="mt-4 grid grid-cols-12 items-end gap-2">
          <label className="col-span-12 md:col-span-6">
            <span className="label">{it.portfolio.benchmarkSelect}</span>
            <select
              className="field mt-1 h-8"
              value={selected}
              onChange={(event) => setSelected(event.target.value)}
            >
              {benchmarks.map((benchmark) => (
                <option key={benchmark.id} value={benchmark.id}>
                  {benchmark.name} · {benchmark.points} {it.portfolio.benchmarkPoints}
                </option>
              ))}
            </select>
          </label>
          <span className="col-span-12 text-[11px] text-muted md:col-span-6">
            {it.portfolio.benchmarkSameFlows}
          </span>
        </div>
      )}

      {comparison && (
        <div className="mt-4 grid grid-cols-2 gap-6 md:grid-cols-3 xl:grid-cols-5">
          <Stat
            label={it.portfolio.portfolioReturn}
            value={privacy ? "•••••" : comparison.portfolio_return ?? "—"}
          />
          <Stat
            label={it.portfolio.benchmarkReturn}
            value={privacy ? "•••••" : comparison.benchmark_return ?? "—"}
          />
          <Stat
            label={it.portfolio.benchmarkDifference}
            value={privacy ? "•••••" : comparison.difference ?? "—"}
            tone={differenceTone}
            note={it.portfolio.benchmarkDifferenceHint}
          />
          <Stat
            label={it.portfolio.benchmarkStart}
            value={<Money value={comparison.benchmark_start_value} privacy={privacy} />}
          />
          <Stat
            label={it.portfolio.benchmarkEnd}
            value={<Money value={comparison.benchmark_end_value} privacy={privacy} />}
          />
        </div>
      )}

      {benchmarks.length === 0 && !showImport && (
        <p className="mt-4 text-[12px] text-muted">{it.portfolio.benchmarkEmpty}</p>
      )}

      {showImport && (
        <section className="mt-4 rounded-[8px] border border-line bg-base/40 p-4">
          <div className="text-[13px] font-560">{it.portfolio.benchmarkYahooTitle}</div>
          <p className="mt-1 text-[11px] text-muted">{it.portfolio.benchmarkYahooHint}</p>
          <div className="mt-3 grid grid-cols-12 gap-2">
            <label className="col-span-12 md:col-span-6">
              <span className="label">{it.portfolio.benchmarkYahooSymbol}</span>
              <input
                className="field mt-1 h-8 uppercase"
                value={yahooSymbol}
                onChange={(event) => setYahooSymbol(event.target.value)}
                placeholder={it.portfolio.benchmarkYahooSymbolPlaceholder}
                maxLength={32}
              />
            </label>
            <label className="col-span-12 flex items-end gap-2 text-[11px] leading-snug text-muted md:col-span-4">
              <input
                type="checkbox"
                checked={yahooConsent}
                onChange={(event) => setYahooConsent(event.target.checked)}
              />
              <span>{it.portfolio.benchmarkYahooConsent}</span>
            </label>
            <div className="col-span-12 flex items-end md:col-span-2">
              <button
                type="button"
                className="btn h-8 w-full text-[12px]"
                disabled={busy || !yahooConsent || !yahooSymbol.trim()}
                onClick={() => void importFromYahoo()}
              >
                {busy ? it.portfolio.benchmarkYahooBusy : it.portfolio.benchmarkYahooImport}
              </button>
            </div>
          </div>
          <p className="mt-2 text-[11px] text-muted">{it.portfolio.benchmarkYahooCacheHint}</p>

          <details className="mt-4 border-t border-line pt-3">
            <summary className="cursor-pointer text-[12px] font-560 text-muted">
              {it.portfolio.benchmarkManual}
            </summary>
            <div className="mt-3 grid grid-cols-12 gap-2">
              <label className="col-span-12 md:col-span-6">
                <span className="label">{it.portfolio.benchmarkName}</span>
                <input
                  className="field mt-1 h-8"
                  value={name}
                  onChange={(event) => setName(event.target.value)}
                  placeholder={it.portfolio.benchmarkNamePlaceholder}
                />
              </label>
              <label className="col-span-6 md:col-span-3">
                <span className="label">{it.portfolio.benchmarkCurrency}</span>
                <select
                  className="field mt-1 h-8"
                  value={currency}
                  onChange={(event) => setCurrency(event.target.value)}
                >
                  {["EUR", "USD", "GBP", "CHF", "JPY"].map((code) => (
                    <option key={code} value={code}>
                      {code}
                    </option>
                  ))}
                </select>
              </label>
              <div className="col-span-6 flex items-end md:col-span-3">
                <button
                  type="button"
                  className="btn h-8 w-full text-[12px]"
                  disabled={busy}
                  onClick={() => void submit()}
                >
                  {it.portfolio.benchmarkImportSubmit}
                </button>
              </div>
            </div>
            <label className="mt-3 block" htmlFor="benchmark-csv">
              <span className="label">{it.portfolio.benchmarkCsvLabel}</span>
              <textarea
                id="benchmark-csv"
                className="field mt-1 h-24 w-full resize-y font-mono text-[12px]"
                value={csv}
                onChange={(event) => setCsv(event.target.value)}
                placeholder={it.portfolio.benchmarkCsvPlaceholder}
                spellCheck={false}
              />
            </label>
          </details>
        </section>
      )}

      {notice && (
        <p role="status" className="mt-3 text-[12px] text-pos">
          {notice}
        </p>
      )}
      {error && (
        <p role="alert" className="mt-3 flex items-start gap-1.5 text-[12px] text-neg">
          <Icon name="alert" size={13} />
          {error}
        </p>
      )}
    </Card>
  );
}
