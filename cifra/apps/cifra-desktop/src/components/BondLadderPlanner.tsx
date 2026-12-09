import { useEffect, useState } from "react";
import type {
  BondLadderConfigDto,
  BondLadderPlanDto,
  BondLadderPlanRequest,
  DemoBundle,
} from "../bindings.specta";
import {
  loadBondLadderConfig,
  runBondLadderPlan,
  saveBondLadderConfig,
} from "../lib/backend";
import { formatDecimalText, formatPercentText, parseLocalizedNumber } from "../lib/format";
import { tr } from "../lib/i18n";
import { Card, Stat } from "./Card";
import { Icon } from "./Icons";
import { Money } from "./Money";

function majorText(minor: number): string {
  return (minor / 100).toFixed(2).replace(".", ",");
}

function defaults(bundle: DemoBundle): BondLadderPlanRequest {
  return {
    settlement: bundle.portfolio.as_of,
    annual_expenses: majorText(Math.max(0, bundle.planning.annual_expenses.minor)),
    years: 6,
    available_capital: majorText(Math.max(0, bundle.wealth.net_worth.net.minor)),
    inflation_percent: "2",
    equity_share_percent: "60",
    consent: false,
  };
}

function configFrom(form: BondLadderPlanRequest): BondLadderConfigDto {
  return {
    annual_expenses: form.annual_expenses,
    years: form.years,
    available_capital: form.available_capital,
    inflation_percent: form.inflation_percent,
    equity_share_percent: form.equity_share_percent,
    consent: form.consent,
  };
}

function withSavedConfig(
  base: BondLadderPlanRequest,
  saved: BondLadderConfigDto,
): BondLadderPlanRequest {
  return {
    ...base,
    annual_expenses: saved.annual_expenses,
    years: saved.years,
    available_capital: saved.available_capital,
    inflation_percent: saved.inflation_percent,
    equity_share_percent: saved.equity_share_percent,
    consent: saved.consent,
  };
}

function dataIssue(bundle: DemoBundle): string | null {
  if (bundle.planning.annual_expenses.minor <= 0) {
    return tr(
      "L'archivio non ha spese utilizzabili negli ultimi 12 mesi: la scala non parte e nessun valore viene inventato.",
    );
  }
  if (bundle.wealth.net_worth.net.minor <= 0) {
    return tr(
      "Il patrimonio netto dell'archivio non è disponibile: la scala non parte e nessun valore viene inventato.",
    );
  }
  return null;
}

function validate(form: BondLadderPlanRequest): string | null {
  if (!Number.isInteger(form.years) || form.years < 1 || form.years > 50) {
    return tr(
      "L'orizzonte deve essere un numero intero fra 1 e 50 anni. Con 0 anni non esiste una scala da costruire.",
    );
  }
  const expenses = parseLocalizedNumber(form.annual_expenses);
  if (expenses === null || expenses <= 0) {
    return tr("La spesa annua da coprire deve essere un numero positivo.");
  }
  const capital = parseLocalizedNumber(form.available_capital);
  if (capital === null || capital <= 0) {
    return tr("Il capitale disponibile deve essere un numero positivo.");
  }
  const inflation = parseLocalizedNumber(form.inflation_percent);
  if (inflation === null || inflation <= -100) {
    return tr("L'inflazione deve essere maggiore di -100%.");
  }
  const equity = parseLocalizedNumber(form.equity_share_percent);
  if (equity === null || equity < 0 || equity >= 100) {
    return tr(
      "La quota azionaria deve essere minore di 100%: una parte del capitale deve restare alla scala obbligazionaria.",
    );
  }
  return null;
}

export function BondLadderPlanner({
  bundle,
  privacy,
}: {
  bundle: DemoBundle;
  privacy: boolean;
}) {
  const unavailableReason = dataIssue(bundle);
  const [form, setForm] = useState<BondLadderPlanRequest>(() => defaults(bundle));
  const [result, setResult] = useState<BondLadderPlanDto | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [savedNotice, setSavedNotice] = useState(false);

  function update<K extends keyof BondLadderPlanRequest>(
    key: K,
    value: BondLadderPlanRequest[K],
  ) {
    setForm((current) => ({ ...current, [key]: value }));
  }

  async function execute(request: BondLadderPlanRequest, persist: boolean) {
    if (unavailableReason) {
      setResult(null);
      setError(unavailableReason);
      return;
    }
    const issue = validate(request);
    if (issue) {
      setResult(null);
      setSavedNotice(false);
      setError(issue);
      return;
    }
    if (!request.consent) {
      setResult(null);
      setError(
        tr(
          "Serve il consenso esplicito alle richieste di rete per recuperare MEF, Yahoo Finance e Borsa Italiana.",
        ),
      );
      return;
    }
    setBusy(true);
    setError(null);
    setSavedNotice(false);
    try {
      const next = await runBondLadderPlan(request);
      setResult(next);
      if (persist) {
        try {
          await saveBondLadderConfig(configFrom(request));
          setSavedNotice(true);
        } catch (cause) {
          setError(
            tr("Scala calcolata, ma la configurazione non è stata salvata: {reason}", {
              reason:
                cause instanceof Error ? cause.message : tr("errore di archiviazione"),
            }),
          );
        }
      }
    } catch (cause) {
      setResult(null);
      const attemptedAt = new Date().toLocaleString("it-IT", {
        dateStyle: "short",
        timeStyle: "medium",
      });
      setError(
        tr(
          "Recupero non riuscito alle {time}: {reason}. La schermata resta utilizzabile e nessun dato di mercato è stato inventato; puoi correggere i parametri e riprovare.",
          {
            time: attemptedAt,
            reason:
              cause instanceof Error ? cause.message : tr("Costruzione della scala non riuscita."),
          },
        ),
      );
    } finally {
      setBusy(false);
    }
  }

  useEffect(() => {
    if (unavailableReason) {
      setError(unavailableReason);
      return;
    }
    let cancelled = false;
    async function boot() {
      let next = defaults(bundle);
      try {
        const saved = await loadBondLadderConfig();
        if (saved) next = withSavedConfig(next, saved);
      } catch {
        // Configurazione assente o illeggibile: si parte dai valori del vault.
      }
      if (cancelled) return;
      setForm(next);
      // Con il consenso salvato la scala si ricostruisce a ogni apertura,
      // riusando la cache Rust quando la richiesta è identica.
      if (next.consent) await execute(next, false);
    }
    void boot();
    return () => {
      cancelled = true;
    };
    // La scala parte una volta con i dati dell'archivio; i successivi cambi
    // sono espliciti e non devono innescare richieste di rete a ogni tasto.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const totalRungExpenses = result?.rungs.reduce((total, rung) => total + rung.expense.minor, 0) ?? 0;

  return (
    <Card
      className="col-span-12"
      title={tr("Bond ladder automatica")}
      hint={tr(
        "Spese reali del vault, titoli MEF e prezzi Borsa Italiana; la curva di rendimento ETF BTP arriva da Yahoo Finance a runtime.",
      )}
    >
      <div data-testid="bond-ladder">
        <p className="mb-4 rounded-lg border border-hairline bg-brand-soft/20 p-3 text-[11px] leading-relaxed text-muted">
          {tr(
            "La scala copre anno per anno le spese medie reali del vault. La spesa annua predefinita è quella degli ultimi 12 mesi usata da FIRE e Rendiconti; il capitale non investito in obbligazioni resta destinato ad azioni o liquidità secondo la quota scelta.",
          )}
        </p>

        {unavailableReason ? (
          <p role="alert" className="flex items-start gap-1.5 text-[12px] text-neg">
            <Icon name="alert" size={13} />
            {unavailableReason}
          </p>
        ) : (
          <p className="mb-4 text-[11px] leading-relaxed text-muted">
            {tr("Base reale: {annual} di spese negli ultimi 12 mesi ({monthly} al mese).", {
              annual: privacy ? "•••••" : bundle.planning.annual_expenses.text,
              monthly: privacy ? "•••••" : bundle.planning.average_monthly_expenses.text,
            })}
          </p>
        )}

        <div className="grid grid-cols-2 gap-3 md:grid-cols-4 xl:grid-cols-6">
          <label>
            <span className="label">{tr("Spese annue da coprire")}</span>
            <input
              aria-label={tr("Spese annue da coprire")}
              className="field mt-1 h-8 text-right"
              inputMode="decimal"
              value={form.annual_expenses}
              onChange={(event) => update("annual_expenses", event.target.value)}
            />
          </label>
          <label>
            <span className="label">{tr("Orizzonte (anni)")}</span>
            <input
              aria-label={tr("Orizzonte (anni)")}
              className="field mt-1 h-8 text-right"
              inputMode="numeric"
              value={form.years}
              onChange={(event) => update("years", Number(event.target.value) || 0)}
            />
          </label>
          <label>
            <span className="label">{tr("Capitale disponibile")}</span>
            <input
              aria-label={tr("Capitale disponibile")}
              className="field mt-1 h-8 text-right"
              inputMode="decimal"
              value={form.available_capital}
              onChange={(event) => update("available_capital", event.target.value)}
            />
          </label>
          <label>
            <span className="label">{tr("Inflazione annua %")}</span>
            <input
              aria-label={tr("Inflazione annua %")}
              className="field mt-1 h-8 text-right"
              inputMode="decimal"
              value={form.inflation_percent}
              onChange={(event) => update("inflation_percent", event.target.value)}
            />
          </label>
          <label>
            <span className="label">{tr("Quota azionaria %")}</span>
            <input
              aria-label={tr("Quota azionaria %")}
              className="field mt-1 h-8 text-right"
              inputMode="decimal"
              value={form.equity_share_percent}
              onChange={(event) => update("equity_share_percent", event.target.value)}
            />
          </label>
          <div className="flex items-end">
            <button
              type="button"
              className="btn h-8 w-full text-[12px]"
              disabled={busy || !form.consent || unavailableReason !== null}
              onClick={() => void execute(form, true)}
            >
              {busy
                ? tr("Recupero dati e costruzione…")
                : tr("Costruisci e salva scala")}
            </button>
          </div>
        </div>

        <label className="mt-3 flex items-start gap-2 text-[11px] leading-relaxed text-muted">
          <input
            type="checkbox"
            checked={form.consent}
            onChange={(event) => update("consent", event.target.checked)}
          />
          <span>
            {tr(
              "Consento le richieste di rete al CSV MEF, a Yahoo Finance (curva ETF BTP) e all'API JSON di Borsa Italiana per i prezzi. Vengono inviati solo ISIN, simboli e date; nessun dato personale.",
            )}
          </span>
        </label>

        {!form.consent && (
          <p className="mt-2 text-[11px] text-muted">
            {tr("La scala reale parte solo dopo il consenso: nessuna richiesta viene fatta prima.")}
          </p>
        )}

        {savedNotice && (
          <p role="status" className="mt-3 text-[11px] text-pos">
            {tr("Configurazione della scala salvata nell'archivio.")}
          </p>
        )}

        {error && (
          <p role="alert" className="mt-3 flex items-start gap-1.5 text-[12px] text-neg">
            <Icon name="alert" size={13} />
            {error}
          </p>
        )}

        {busy && (
          <p role="status" className="mt-3 text-[12px] text-muted">
            {tr(
              "Recupero MEF, Yahoo Finance e Borsa Italiana in corso: la finestra resta utilizzabile.",
            )}
          </p>
        )}

        {result && (
          <div className="mt-5 border-t border-line pt-4">
            <div className="grid grid-cols-2 gap-5 md:grid-cols-3 xl:grid-cols-6">
              <Stat
                label={tr("Spesa da coprire nell'orizzonte")}
                value={<Money value={result.total_expenses} privacy={privacy} />}
                note={tr("{years} anni, inflazione {rate}", {
                  years: result.years,
                  rate: privacy ? "•••••" : formatPercentText(result.inflation),
                })}
              />
              <Stat
                label={tr("Investito in obbligazioni")}
                value={<Money value={result.total_invested} privacy={privacy} />}
                note={tr("Budget obbligazionario scelto: {value}", {
                  value: privacy ? "•••••" : result.bond_budget_target.text,
                })}
                tone={result.full_coverage ? "pos" : "warn"}
              />
              <Stat
                label={tr("Copertura delle spese")}
                value={privacy ? "•••••" : formatPercentText(result.coverage)}
                note={tr("Spese coperte: {value}", {
                  value: privacy ? "•••••" : result.covered_expenses.text,
                })}
                tone={result.full_coverage ? "pos" : "warn"}
              />
              <Stat
                label={tr("Interessi stimati Yahoo")}
                value={<Money value={result.total_expected_interest} privacy={privacy} />}
                note={tr("YTM ponderato titoli: {value}", {
                  value: privacy ? "•••••" : formatPercentText(result.weighted_yield),
                })}
              />
              <Stat
                label={tr("Cedole effettive")}
                value={<Money value={result.total_coupon_income} privacy={privacy} />}
                note={tr("Flussi del titolo, distinti dalla stima")}
              />
              <Stat
                label={tr("Patrimonio residuo per azioni")}
                value={<Money value={result.equity_budget} privacy={privacy} />}
                note={tr("Quota azionaria effettiva: {value}", {
                  value: privacy ? "•••••" : formatPercentText(result.equity_share_actual),
                })}
              />
            </div>

            <div className="mt-4 grid gap-3 rounded-lg border border-hairline bg-brand-soft/20 p-3 text-[11px] leading-relaxed text-muted md:grid-cols-2">
              <p>
                <strong>{tr("Ripartizione trasparente")}</strong>{" "}
                {tr("capitale disponibile {capital}; obbligazioni {bond}; azioni/liquidità {equity}.", {
                  capital: privacy ? "•••••" : result.available_capital.text,
                  bond: privacy ? "•••••" : result.total_invested.text,
                  equity: privacy ? "•••••" : result.equity_budget.text,
                })}
              </p>
              <p>
                <strong>{tr("Convenzione interessi")}</strong> {result.interest_convention}
              </p>
              <p>
                <strong>{tr("Somma degli scalini")}</strong>{" "}
                {tr("{sum} = spesa da coprire {total}.", {
                  sum: privacy ? "•••••" : `${formatDecimalText(String(totalRungExpenses / 100), undefined, 2)} €`,
                  total: privacy ? "•••••" : result.total_expenses.text,
                })}
              </p>
              <p>
                <strong>{tr("Fonte mercato")}</strong> {result.market_yield_source}
                {result.market_yield_as_of
                  ? ` · ${tr("dato del {date}", { date: result.market_yield_as_of })}`
                  : ""}
              </p>
            </div>

            <div className="mt-3 flex flex-wrap gap-x-4 gap-y-1 text-[11px] text-muted">
              <span>{tr("Fonte: {source}", { source: result.data_source })}</span>
              <span>{tr("Recupero: {timestamp}", { timestamp: result.fetched_at })}</span>
              <span>
                {tr("Stato: {status}", {
                  status:
                    result.cache_status === "cache"
                      ? tr("cache della stessa richiesta")
                      : result.source_status === "live"
                        ? tr("dati live")
                        : tr("dati parzialmente stimati"),
                })}
              </span>
            </div>

            {result.fallback_reason && (
              <p className="mt-3 flex items-start gap-1.5 rounded-lg border border-warn/40 bg-warn-soft/20 p-2 text-[11px] text-warn">
                <Icon name="alert" size={13} />
                {result.fallback_reason}
              </p>
            )}

            {result.market_yields.length > 0 && (
              <div className="mt-3 flex flex-wrap gap-x-4 gap-y-1 text-[11px] text-muted">
                {result.market_yields.map((marketYield) => (
                  <span key={marketYield.symbol}>
                    {marketYield.symbol}: {marketYield.yield_percent} · {marketYield.as_of}
                  </span>
                ))}
              </div>
            )}

            <details className="mt-3 rounded-lg border border-hairline px-3 py-2" open>
              <summary className="cursor-pointer text-[12px] text-ink-2">
                {tr("Scalini annuali: titolo, scadenza, rendimento e interessi")}
              </summary>
              <div className="mt-2 overflow-auto" role="region" aria-label={tr("Scalini della scala")} tabIndex={0}>
                <table className="grid min-w-[1450px]" aria-label={tr("Scalini della scala")}>
                  <thead>
                    <tr>
                      <th>{tr("Anno")}</th>
                      <th className="text-right">{tr("Spesa da coprire")}</th>
                      <th>{tr("Titolo")}</th>
                      <th className="text-right">{tr("Scadenza")}</th>
                      <th className="text-right">{tr("Prezzo")}</th>
                      <th className="text-right">{tr("YTM titolo")}</th>
                      <th className="text-right">{tr("Yahoo")}</th>
                      <th className="text-right">{tr("Anni")}</th>
                      <th className="text-right">{tr("Lotti 1.000 €")}</th>
                      <th className="text-right">{tr("Investito")}</th>
                      <th className="text-right">{tr("Interessi stimati")}</th>
                      <th className="text-right">{tr("Cedole effettive")}</th>
                      <th className="text-right">{tr("Copertura")}</th>
                      <th className="text-right">{tr("Residuo")}</th>
                    </tr>
                  </thead>
                  <tbody>
                    {result.rungs.map((rung) => (
                      <tr key={`${rung.year}-${rung.isin ?? "missing"}`}>
                        <td className="tnum text-[12px]">{rung.year}</td>
                        <td className="text-right">
                          <Money value={rung.expense} privacy={privacy} className="text-[12px]" />
                        </td>
                        <td className="text-[11px]">
                          <div className="font-medium">{rung.isin ?? tr("Nessun titolo")}</div>
                          <div className="text-muted">
                            {rung.kind}
                            {rung.price_estimated ? ` · ${tr("prezzo stimato")}` : ""}
                            {rung.market_yield_symbol ? ` · ${rung.market_yield_symbol}` : ""}
                          </div>
                        </td>
                        <td className="tnum text-right text-[12px]">{rung.maturity ?? "—"}</td>
                        <td className="tnum text-right text-[12px]">{rung.price ?? "—"}</td>
                        <td className="tnum text-right text-[12px]">{rung.yield_to_maturity ?? "—"}</td>
                        <td className="tnum text-right text-[12px]">{rung.market_yield ?? "—"}</td>
                        <td className="tnum text-right text-[12px]">{rung.years_to_maturity}</td>
                        <td className="tnum text-right text-[12px]">{rung.quantity}</td>
                        <td className="text-right">
                          <Money value={rung.present_value} privacy={privacy} className="text-[12px]" />
                        </td>
                        <td className="text-right">
                          <Money value={rung.expected_interest} privacy={privacy} className="text-[12px]" />
                        </td>
                        <td className="text-right">
                          <Money value={rung.coupon_income} privacy={privacy} className="text-[12px]" />
                        </td>
                        <td className="tnum text-right text-[12px]">
                          {privacy ? "•••••" : formatPercentText(rung.coverage)}
                        </td>
                        <td className="text-right">
                          <Money value={rung.uncovered} privacy={privacy} className="text-[12px]" />
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            </details>

            <details className="mt-3 rounded-lg border border-hairline px-3 py-2">
              <summary className="cursor-pointer text-[12px] text-ink-2">
                {tr("Chiamate di rete e risposte")}
              </summary>
              <div className="mt-2 overflow-auto" role="region" aria-label={tr("Chiamate di rete")} tabIndex={0}>
                <table className="grid min-w-[780px]" aria-label={tr("Chiamate di rete")}>
                  <thead>
                    <tr>
                      <th>{tr("Provider")}</th>
                      <th>{tr("Esito")}</th>
                      <th>{tr("URL")}</th>
                      <th>{tr("Dettaglio")}</th>
                    </tr>
                  </thead>
                  <tbody>
                    {result.source_calls.map((call, index) => (
                      <tr key={`${call.provider}-${index}`}>
                        <td className="text-[11px]">{call.provider}</td>
                        <td className="text-[11px]">{call.outcome}</td>
                        <td className="max-w-[520px] truncate text-[10px] text-muted" title={call.url}>
                          {call.url}
                        </td>
                        <td className="text-[11px]">{call.detail}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            </details>

            <div className="mt-4 rounded-lg border border-hairline bg-brand-soft/20 p-3">
              <p className="flex items-start gap-1.5 text-[11px] leading-relaxed text-muted">
                <Icon name="alert" size={13} />
                {result.warnings[0] ?? tr("Nessun titolo inventato: la provenienza è nelle chiamate di rete.")}
              </p>
              {result.warnings.length > 1 && (
                <ul className="mt-2 list-disc pl-5 text-[10px] leading-relaxed text-muted">
                  {result.warnings.slice(1).map((warning) => (
                    <li key={warning}>{warning}</li>
                  ))}
                </ul>
              )}
            </div>
          </div>
        )}
      </div>
    </Card>
  );
}
