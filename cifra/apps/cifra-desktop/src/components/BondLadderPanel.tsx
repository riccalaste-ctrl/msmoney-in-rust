import { useEffect, useState } from "react";
import type {
  BondLadderDto,
  BondLadderRequest,
  BondPositionInputDto,
  DemoBundle,
} from "../bindings.specta";
import { runBondLadder } from "../lib/backend";
import { formatDate, formatDecimalText, formatPercentText } from "../lib/format";
import { tr } from "../lib/i18n";
import { Card, Stat } from "./Card";
import { Icon } from "./Icons";
import { Money } from "./Money";

function exampleRows(): BondPositionInputDto[] {
  const first = new Date().getUTCFullYear() + 1;
  // Metodo Ongaro: cinque scalini annuali ravvicinati, non tre titoli lunghi.
  // La duration media risultante resta vicina a 3 anni.
  return Array.from({ length: 5 }, (_, index) => {
    const year = first + index;
    return {
      name: `BTP esempio ${year}`,
      isin: null,
      nominal: "10000",
      purchase_price_per_100: (99.8 - index * 0.35).toFixed(2).replace(".", ","),
      coupon_rate_percent: (3 + index * 0.2).toFixed(2).replace(".", ","),
      frequency: 2,
      ytm_percent: (3.1 + index * 0.2).toFixed(2).replace(".", ","),
      maturity: `${year}-06-01`,
    };
  });
}

function durationValue(text: string): number {
  return Number.parseFloat(text.replace(",", ".")) || 0;
}

function monthsUntil(asOf: string, maturity: string): number | null {
  const from = /^(\d{1,2})\/(\d{1,2})\/(\d{4})$/.exec(asOf.trim());
  const to = /^(\d{1,2})\/(\d{1,2})\/(\d{4})$/.exec(maturity.trim());
  if (!from || !to) return null;
  return (
    (Number(to[3]) - Number(from[3])) * 12 +
    (Number(to[2]) - Number(from[2]))
  );
}

export function BondLadderPanel({
  bundle,
  privacy,
}: {
  bundle: DemoBundle;
  privacy: boolean;
}) {
  const [rows, setRows] = useState<BondPositionInputDto[]>(exampleRows);
  const [result, setResult] = useState<BondLadderDto | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  function update(index: number, key: keyof BondPositionInputDto, value: string | number | null) {
    setRows((current) =>
      current.map((row, position) => (position === index ? { ...row, [key]: value } : row)),
    );
  }

  async function calculate() {
    setBusy(true);
    setError(null);
    const request: BondLadderRequest = {
      settlement: bundle.portfolio.as_of,
      positions: rows,
      shock_bp: 100,
    };
    try {
      setResult(await runBondLadder(request));
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : tr("Calcolo della scala non riuscito."));
    } finally {
      setBusy(false);
    }
  }

  useEffect(() => {
    void calculate();
    // Il calcolo iniziale usa la data del portafoglio; gli aggiornamenti sono espliciti.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  return (
    <Card
      className="col-span-12"
      title={tr("Verifica la scala esistente")}
      hint={tr(
        "Titoli inseriti a mano: la scala di esempio ha scadenze annuali ravvicinate e duration media ~3 anni, come nel metodo Ongaro.",
      )}
    >
      <p className="mb-3 rounded-lg border border-hairline bg-brand-soft/20 p-3 text-[11px] leading-relaxed text-muted">
        {tr(
          "Questa vista controlla una scala già costruita: duration, scadenze e liquidità disponibile anno per anno. Per costruirla dai BTP reali usa la scala automatica qui sopra.",
        )}
      </p>
      <div className="overflow-auto" role="region" aria-label={tr("Titoli della scala")} tabIndex={0}>
        <table className="grid min-w-[980px]" aria-label={tr("Titoli della scala")}>
          <thead>
            <tr>
              <th>{tr("Titolo")}</th>
              <th className="text-right">{tr("Nominale")}</th>
              <th className="text-right">{tr("Prezzo carico")}</th>
              <th className="text-right">{tr("Cedola %")}</th>
              <th>{tr("Frequenza")}</th>
              <th className="text-right">{tr("Rendimento %")}</th>
              <th>{tr("Scadenza")}</th>
              <th />
            </tr>
          </thead>
          <tbody>
            {rows.map((row, index) => (
              <tr key={index}>
                <td>
                  <input
                    className="field h-8 w-full min-w-[150px]"
                    aria-label={tr("Nome del titolo {n}", { n: index + 1 })}
                    value={row.name}
                    onChange={(event) => update(index, "name", event.target.value)}
                  />
                </td>
                <td>
                  <input
                    className="field h-8 w-[110px] text-right"
                    inputMode="decimal"
                    aria-label={tr("Nominale del titolo {n}", { n: index + 1 })}
                    value={row.nominal}
                    onChange={(event) => update(index, "nominal", event.target.value)}
                  />
                </td>
                <td>
                  <input
                    className="field h-8 w-[105px] text-right"
                    inputMode="decimal"
                    aria-label={tr("Prezzo di carico del titolo {n}", { n: index + 1 })}
                    value={row.purchase_price_per_100}
                    onChange={(event) =>
                      update(index, "purchase_price_per_100", event.target.value)
                    }
                  />
                </td>
                <td>
                  <input
                    className="field h-8 w-[90px] text-right"
                    inputMode="decimal"
                    aria-label={tr("Cedola del titolo {n}", { n: index + 1 })}
                    value={row.coupon_rate_percent}
                    onChange={(event) =>
                      update(index, "coupon_rate_percent", event.target.value)
                    }
                  />
                </td>
                <td>
                  <select
                    className="field h-8 w-[90px]"
                    aria-label={tr("Frequenza del titolo {n}", { n: index + 1 })}
                    value={row.frequency}
                    onChange={(event) => update(index, "frequency", Number(event.target.value))}
                  >
                    <option value={1}>{tr("Annua")}</option>
                    <option value={2}>{tr("Semestrale")}</option>
                    <option value={4}>{tr("Trimestrale")}</option>
                    <option value={0}>{tr("Zero coupon")}</option>
                  </select>
                </td>
                <td>
                  <input
                    className="field h-8 w-[105px] text-right"
                    inputMode="decimal"
                    aria-label={tr("Rendimento del titolo {n}", { n: index + 1 })}
                    value={row.ytm_percent}
                    onChange={(event) => update(index, "ytm_percent", event.target.value)}
                  />
                </td>
                <td>
                  <input
                    type="date"
                    className="field h-8 w-[145px]"
                    aria-label={tr("Scadenza del titolo {n}", { n: index + 1 })}
                    value={row.maturity}
                    onChange={(event) => update(index, "maturity", event.target.value)}
                  />
                </td>
                <td>
                  <button
                    type="button"
                    className="btn btn-ghost h-8 px-2 text-[12px]"
                    aria-label={tr("Rimuovi il titolo {n}", { n: index + 1 })}
                    onClick={() => setRows((current) => current.filter((_, at) => at !== index))}
                  >
                    {tr("Rimuovi")}
                  </button>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>

      <div className="mt-3 flex flex-wrap items-center gap-2">
        <button
          type="button"
          className="btn h-8 text-[12px]"
          onClick={() =>
            setRows((current) => [
              ...current,
              {
                name: tr("Nuovo titolo"),
                isin: null,
                nominal: "10000",
                purchase_price_per_100: "100",
                coupon_rate_percent: "3",
                frequency: 2,
                ytm_percent: "3",
                maturity: `${new Date().getUTCFullYear() + 5}-01-01`,
              },
            ])
          }
        >
          {tr("Aggiungi titolo")}
        </button>
        <button
          type="button"
          className="btn h-8 text-[12px]"
          disabled={busy}
          onClick={() => void calculate()}
        >
          {busy ? tr("Calcolo…") : tr("Calcola scala")}
        </button>
        <span className="text-[11px] text-muted">
          {tr("Shock di +100 punti base; imposte escluse.")}
        </span>
      </div>

      {error && (
        <p role="alert" className="mt-3 flex items-start gap-1.5 text-[12px] text-neg">
          <Icon name="alert" size={13} />
          {error}
        </p>
      )}

      {result && (
        <>
          <div className="mt-5 grid grid-cols-2 gap-5 border-t border-line pt-4 md:grid-cols-3 xl:grid-cols-6">
            <Stat
              label={tr("Nominale")}
              value={<Money value={result.nominal_total} privacy={privacy} />}
            />
            <Stat
              label={tr("Valore di mercato")}
              value={<Money value={result.market_value_total} privacy={privacy} />}
            />
            <Stat
              label={tr("Cedola annua forward")}
              value={<Money value={result.forward_annual_coupon_income} privacy={privacy} />}
              note={tr("Al lordo delle imposte")}
            />
            <Stat
              label={tr("Duration modificata")}
              value={privacy ? "•••••" : formatDecimalText(result.weighted_modified_duration, undefined, 3)}
            />
            <Stat
              label={tr("Convexity")}
              value={privacy ? "•••••" : formatDecimalText(result.weighted_convexity, undefined, 3)}
            />
            <Stat
              label={tr("DV01")}
              value={<Money value={result.dv01} privacy={privacy} />}
              note={tr("Variazione per +1 pb")}
            />
          </div>

          {result.rows.length === 0 ? (
            <p className="py-8 text-center text-[13px] text-muted">{tr("Nessun titolo in scala.")}</p>
          ) : (
            <div className="mt-5 overflow-auto" role="region" aria-label={tr("Risultati della scala")}>
              <table className="grid" aria-label={tr("Risultati della scala")}>
                <thead>
                  <tr>
                    <th>{tr("Titolo")}</th>
                    <th>{tr("Scadenza")}</th>
                    <th className="text-right">{tr("Nominale")}</th>
                    <th className="text-right">{tr("Tel quel")}</th>
                    <th className="text-right">{tr("Rateo")}</th>
                    <th className="text-right">{tr("P/L vs carico")}</th>
                    <th className="text-right">{tr("Duration mod.")}</th>
                    <th className="text-right">{tr("Shock +100 pb")}</th>
                  </tr>
                </thead>
                <tbody>
                  {result.rows.map((row, index) => (
                    <tr key={`${row.name}-${index}`}>
                      <td className="text-[12px]">{row.name}</td>
                      <td className="text-[12px]">{formatDate(row.maturity)}</td>
                      <td className="text-right">
                        <Money value={row.nominal} privacy={privacy} className="text-[12px]" />
                      </td>
                      <td className="text-right">
                        <Money value={row.market_value} privacy={privacy} className="text-[12px]" />
                      </td>
                      <td className="text-right">
                        <Money
                          value={row.accrued_interest}
                          privacy={privacy}
                          className="text-[12px]"
                        />
                      </td>
                      <td className="text-right">
                        <Money
                          value={row.pnl_vs_book}
                          privacy={privacy}
                          tone="signed"
                          className="text-[12px]"
                        />
                        <div className="text-[11px] text-muted">
                          {privacy ? "•••••" : formatPercentText(row.pnl_vs_book_percent)}
                        </div>
                      </td>
                      <td className="tnum text-right text-[12px]">
                        {privacy ? "•••••" : formatDecimalText(row.modified_duration, undefined, 3)}
                      </td>
                      <td className="tnum text-right text-[12px]">
                        {privacy ? "•••••" : formatPercentText(row.shock_change_percent)}
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}

          <div className="mt-5 border-t border-line pt-4">
            <h3 className="text-[13px] font-semibold">{tr("Liquidità per orizzonte")}</h3>
            <p className="mt-1 text-[11px] leading-relaxed text-muted">
              {tr(
                "Quota di valore che arriva a scadenza entro 12, 24 e 36 mesi: è il capitale disponibile senza vendere in perdita se i tassi salgono.",
              )}
            </p>
            <div className="mt-3 grid grid-cols-3 gap-4">
              {[12, 24, 36].map((months) => {
                const total = result.rows.reduce((sum, row) => sum + row.market_value.minor, 0);
                const near = result.rows
                  .filter((row) => {
                    const until = monthsUntil(bundle.portfolio.as_of, row.maturity);
                    return until !== null && until <= months;
                  })
                  .reduce((sum, row) => sum + row.market_value.minor, 0);
                const share = total > 0 ? (near / total) * 100 : 0;
                return (
                  <Stat
                    key={months}
                    label={tr("Entro {months} mesi", { months })}
                    value={privacy ? "•••••" : formatPercentText(share.toFixed(1))}
                    note={<Money value={{ ...result.market_value_total, minor: near }} privacy={privacy} />}
                  />
                );
              })}
            </div>
          </div>

          <div className="mt-5 border-t border-line pt-4">
            <h3 className="text-[13px] font-semibold">{tr("Diagnostica della scala")}</h3>
            <div className="mt-2 flex flex-wrap gap-x-6 gap-y-2 text-[12px] text-ink-2">
              <span>
                {tr("Scalini: {n}", { n: result.diagnostics.rungs.length })} ·{" "}
                {result.diagnostics.first_maturity_year ?? "—"}–{result.diagnostics.last_maturity_year ?? "—"}
              </span>
              <span>
                {tr("Uniformità: {value}", {
                  value: privacy ? "•••••" : formatPercentText(result.diagnostics.uniformity),
                })}
              </span>
              <span>
                {tr("Spaziatura media: {value}", {
                  value: result.diagnostics.average_spacing_months
                    ? tr("{n} mesi", {
                        n: formatDecimalText(result.diagnostics.average_spacing_months),
                      })
                    : "—",
                })}
              </span>
              <span>
                {tr("Titoli scaduti: {n}", { n: result.diagnostics.matured_positions })}
              </span>
              <span className={durationValue(result.weighted_modified_duration) <= 4 ? "text-pos" : "text-warn"}>
                {tr("Duration media {value} anni · riferimento Ongaro ~3", {
                  value: privacy
                    ? "•••••"
                    : formatDecimalText(result.weighted_modified_duration, undefined, 2),
                })}
              </span>
            </div>
            {result.diagnostics.warnings.length > 0 ? (
              <ul className="mt-3 space-y-1.5">
                {result.diagnostics.warnings.map((warning) => (
                  <li key={warning} className="flex items-start gap-1.5 text-[12px] text-warn">
                    <Icon name="alert" size={13} />
                    {tr(warning)}
                  </li>
                ))}
              </ul>
            ) : (
              <p className="mt-3 text-[12px] text-pos">{tr("Struttura regolare: nessuna anomalia rilevata.")}</p>
            )}
          </div>

          <p className="mt-4 flex items-start gap-1.5 text-[11px] leading-relaxed text-muted">
            <Icon name="alert" size={13} />
            {tr("Prezzi tel quel al netto del rateo. Le metriche usano il rendimento inserito, non una quotazione di mercato; imposte e commissioni sono escluse.")}
          </p>
        </>
      )}
    </Card>
  );
}
