import { useState } from "react";
import type { YahooSeriesDto } from "../bindings.specta";
import { runYahooSeries } from "../lib/backend";
import {
  formatDate,
  formatDecimalText,
  formatNumber,
  formatPercentText,
} from "../lib/format";
import { tr } from "../lib/i18n";
import { Card, Stat } from "./Card";

const CACHE_LABELS: Record<string, string> = {
  hit: "Cache: riuso",
  miss: "Cache: nuova richiesta",
  refreshed: "Cache: aggiornata",
  stale: "Cache: scaduta, dati non aggiornati",
};

const RANGES = ["1mo", "3mo", "6mo", "1y", "2y", "5y", "10y", "ytd", "max"];
const INTERVALS = ["1d", "1wk", "1mo"];

/** Consuma la serie reale dal motore Rust: il browser non fa richieste a Yahoo. */
export function YahooSeriesPanel({ privacy }: { privacy: boolean }) {
  const [symbol, setSymbol] = useState("SPY");
  const [range, setRange] = useState("1y");
  const [interval, setInterval] = useState("1d");
  const [consent, setConsent] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [series, setSeries] = useState<YahooSeriesDto | null>(null);

  async function load() {
    if (!consent) return;
    setBusy(true);
    setError(null);
    try {
      setSeries(
        await runYahooSeries({
          consent: true,
          symbol: symbol.trim(),
          range,
          interval,
          ttl_seconds: null,
        }),
      );
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : tr("Serie non disponibile."));
    } finally {
      setBusy(false);
    }
  }

  const rows = series ? series.bars.slice(-30) : [];

  return (
    <Card
      className="col-span-12"
      title={tr("Serie storica di mercato")}
      hint={tr("Yahoo Finance · dati pubblici, nessun dato personale inviato")}
    >
      <div className="grid grid-cols-12 gap-3">
        <label className="col-span-12 md:col-span-3">
          <span className="label">{tr("Simbolo")}</span>
          <input
            className="field mt-1 h-8 uppercase"
            value={symbol}
            onChange={(event) => setSymbol(event.target.value)}
            placeholder={tr("es. SPY")}
            maxLength={32}
          />
        </label>
        <label className="col-span-6 md:col-span-2">
          <span className="label">{tr("Periodo")}</span>
          <select
            className="field mt-1 h-8"
            value={range}
            onChange={(event) => setRange(event.target.value)}
          >
            {RANGES.map((value) => (
              <option key={value} value={value}>
                {value}
              </option>
            ))}
          </select>
        </label>
        <label className="col-span-6 md:col-span-2">
          <span className="label">{tr("Intervallo barre")}</span>
          <select
            className="field mt-1 h-8"
            value={interval}
            onChange={(event) => setInterval(event.target.value)}
          >
            {INTERVALS.map((value) => (
              <option key={value} value={value}>
                {value}
              </option>
            ))}
          </select>
        </label>
        <label className="col-span-12 flex items-end gap-2 text-[11px] leading-snug text-muted md:col-span-3">
          <input
            type="checkbox"
            checked={consent}
            onChange={(event) => setConsent(event.target.checked)}
          />
          <span>{tr("Consento la richiesta a Yahoo Finance per questo simbolo.")}</span>
        </label>
        <div className="col-span-12 flex items-end md:col-span-2">
          <button
            type="button"
            className="btn h-8 w-full text-[12px]"
            disabled={busy || !consent || !symbol.trim()}
            onClick={() => void load()}
          >
            {busy ? tr("Caricamento…") : tr("Carica serie")}
          </button>
        </div>
      </div>

      <p className="mt-2 text-[11px] leading-relaxed text-muted">
        {tr(
          "Cache locale in app-data con TTL di 15 minuti; se la rete non risponde viene usata la copia precedente con la data di aggiornamento.",
        )}
      </p>

      {error && (
        <p className="mt-3 rounded-[8px] border border-line bg-base/40 p-3 text-[12px] text-neg">
          {error}
        </p>
      )}

      {series && (
        <div className="mt-4 border-t border-line pt-4">
          <div className="flex flex-wrap items-baseline justify-between gap-2">
            <div>
              <div className="text-[13px] font-560">
                {series.symbol}
                {series.currency ? ` · ${series.currency}` : ""}
              </div>
              <p className="mt-0.5 text-[11px] text-muted">
                {tr("Fonte")}: {series.source} · {tr("Aggiornata il")}{" "}
                {formatDate(series.updated_on)} · {tr(CACHE_LABELS[series.cache_status] ?? "Cache")}
              </p>
            </div>
            <div className="text-[11px] text-muted">
              {series.count} {tr("Barre")}
            </div>
          </div>

          {series.warning && (
            <p className="mt-2 rounded-[8px] border border-line bg-base/40 p-3 text-[11px] text-warn">
              {series.warning}
            </p>
          )}

          <div className="mt-4 grid grid-cols-2 gap-4 md:grid-cols-3 xl:grid-cols-6">
            <Stat
              label={tr("Prima chiusura")}
              value={privacy ? "•••••" : formatDecimalText(series.first_close)}
              note={formatDate(series.first_date)}
            />
            <Stat
              label={tr("Ultima chiusura")}
              value={privacy ? "•••••" : formatDecimalText(series.last_close)}
              note={formatDate(series.last_date)}
            />
            <Stat
              label={tr("Variazione del periodo")}
              value={privacy ? "•••••" : formatPercentText(series.change_percent)}
              tone={series.change_percent.startsWith("-") ? "neg" : "pos"}
            />
            <Stat
              label={tr("Minimo")}
              value={privacy ? "•••••" : formatDecimalText(series.min_close)}
            />
            <Stat
              label={tr("Massimo")}
              value={privacy ? "•••••" : formatDecimalText(series.max_close)}
            />
            <Stat
              label={tr("Barre")}
              value={String(series.count)}
              note={tr("Ultime 30 mostrate")}
            />
          </div>

          <div className="mt-4 overflow-auto" role="region" aria-label={tr("Barre della serie")} tabIndex={0}>
            {rows.length === 0 ? (
              <p className="py-6 text-center text-[12px] text-muted">
                {tr("Nessuna barra disponibile.")}
              </p>
            ) : (
              <table className="grid" aria-label={tr("Barre della serie")}>
                <thead>
                  <tr>
                    <th>{tr("Data")}</th>
                    <th className="text-right">{tr("Apertura")}</th>
                    <th className="text-right">{tr("Massimo")}</th>
                    <th className="text-right">{tr("Minimo")}</th>
                    <th className="text-right">{tr("Chiusura")}</th>
                    <th className="text-right">{tr("Volume")}</th>
                  </tr>
                </thead>
                <tbody>
                  {rows.map((bar) => (
                    <tr key={bar.date}>
                      <td>{formatDate(bar.date)}</td>
                      <td className="text-right">
                        {privacy ? "•••••" : bar.open ? formatDecimalText(bar.open) : "—"}
                      </td>
                      <td className="text-right">
                        {privacy ? "•••••" : bar.high ? formatDecimalText(bar.high) : "—"}
                      </td>
                      <td className="text-right">
                        {privacy ? "•••••" : bar.low ? formatDecimalText(bar.low) : "—"}
                      </td>
                      <td className="text-right">
                        {privacy ? "•••••" : formatDecimalText(bar.close)}
                      </td>
                      <td className="text-right">
                        {privacy
                          ? "•••••"
                          : bar.volume === null
                            ? "—"
                            : formatNumber(bar.volume, undefined, 0)}
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            )}
          </div>
        </div>
      )}
    </Card>
  );
}
